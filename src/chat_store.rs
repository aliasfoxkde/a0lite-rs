use serde_json::{Value, json};
#[cfg(unix)]
use std::fs::File;
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

const ID_LIMIT: usize = 32;
const CHAT_FILE_LIMIT: u64 = 16 * 1024 * 1024;
const MESSAGE_LIMIT: usize = 10_000;
static TEMP_SEQUENCE: AtomicU64 = AtomicU64::new(0);

#[derive(Debug)]
pub struct Chat {
    pub id: String,
    pub messages: Vec<Value>,
    folder: PathBuf,
}

impl Chat {
    pub fn create(state_home: &Path, cwd: &Path) -> Result<Self, String> {
        match fs::symlink_metadata(state_home) {
            Ok(metadata) if metadata.file_type().is_symlink() || !metadata.is_dir() => {
                return Err("CAFFEINE_HOME must be a real directory, not a symlink".to_owned());
            }
            Ok(_) => {}
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                fs::create_dir_all(state_home)
                    .map_err(|error| format!("{}: {error}", state_home.display()))?;
            }
            Err(error) => return Err(format!("{}: {error}", state_home.display())),
        }
        let root = chat_root(state_home)?;
        match fs::symlink_metadata(&root) {
            Ok(metadata) if metadata.file_type().is_symlink() || !metadata.is_dir() => {
                return Err("chat storage root must be a real directory".to_owned());
            }
            Ok(_) => {}
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                fs::create_dir(&root).map_err(|error| format!("{}: {error}", root.display()))?;
            }
            Err(error) => return Err(format!("{}: {error}", root.display())),
        }
        set_private_dir(&root)?;
        for _ in 0..8 {
            let id = new_id();
            let folder = root.join(&id);
            match fs::create_dir(&folder) {
                Ok(()) => {
                    set_private_dir(&folder)?;
                    let created = SystemTime::now()
                        .duration_since(UNIX_EPOCH)
                        .unwrap_or_default()
                        .as_secs();
                    let metadata = json!({"version":1,"id":id,"created_at":created,"cwd":cwd.to_string_lossy()});
                    write_atomic(
                        &folder.join("meta.json"),
                        &serde_json::to_vec(&metadata).map_err(|error| error.to_string())?,
                    )?;
                    return Ok(Self {
                        id,
                        messages: Vec::new(),
                        folder,
                    });
                }
                Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => continue,
                Err(error) => return Err(format!("{}: {error}", folder.display())),
            }
        }
        Err("could not allocate a unique chat ID".to_owned())
    }

    pub fn open(state_home: &Path, id: &str) -> Result<Self, String> {
        if !valid_id(id) {
            return Err("chat ID must contain 1 to 32 ASCII letters or digits".to_owned());
        }
        let root = chat_root(state_home)?;
        reject_symlink(&root)?;
        let folder = root.join(id);
        reject_symlink(&folder)?;
        if !fs::symlink_metadata(&folder)
            .map_err(|error| format!("{}: {error}", folder.display()))?
            .is_dir()
        {
            return Err("chat path must be a directory".to_owned());
        }
        let metadata_file = folder.join("meta.json");
        reject_symlink(&metadata_file)?;
        let metadata = read_limited(&metadata_file)?;
        let metadata: Value = serde_json::from_slice(&metadata)
            .map_err(|error| format!("invalid chat metadata: {error}"))?;
        if metadata.get("version").and_then(Value::as_u64) != Some(1)
            || metadata.get("id").and_then(Value::as_str) != Some(id)
        {
            return Err("chat metadata does not match its ID or supported version".to_owned());
        }
        let messages_file = folder.join("messages.jsonl");
        match fs::symlink_metadata(&messages_file) {
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                return Ok(Self {
                    id: id.to_owned(),
                    messages: Vec::new(),
                    folder,
                });
            }
            Err(error) => return Err(format!("{}: {error}", messages_file.display())),
            Ok(metadata) if metadata.file_type().is_symlink() || !metadata.is_file() => {
                return Err("chat history must be a regular file".to_owned());
            }
            Ok(_) => {}
        }
        let contents = read_limited(&messages_file)?;
        let contents = std::str::from_utf8(&contents)
            .map_err(|error| format!("chat history is not UTF-8: {error}"))?;
        let mut messages = Vec::new();
        for line in contents.split_terminator('\n') {
            if line.is_empty() || messages.len() >= MESSAGE_LIMIT {
                return Err("chat history is empty-lined or exceeds the message limit".to_owned());
            }
            let message: Value = serde_json::from_str(line)
                .map_err(|error| format!("invalid chat history: {error}"))?;
            if !message.is_object() || message.get("role").and_then(Value::as_str).is_none() {
                return Err("chat history contains an invalid message".to_owned());
            }
            messages.push(message);
        }
        Ok(Self {
            id: id.to_owned(),
            messages,
            folder,
        })
    }

    pub fn save(&self) -> Result<(), String> {
        if self.messages.len() > MESSAGE_LIMIT {
            return Err("chat history exceeds the 10,000 message limit".to_owned());
        }
        let mut contents = Vec::new();
        for message in &self.messages {
            if !message.is_object() || message.get("role").and_then(Value::as_str).is_none() {
                return Err("refusing to persist an invalid chat message".to_owned());
            }
            serde_json::to_writer(&mut contents, message).map_err(|error| error.to_string())?;
            contents.push(b'\n');
            if contents.len() as u64 > CHAT_FILE_LIMIT {
                return Err("chat history exceeds the 16 MiB limit".to_owned());
            }
        }
        write_atomic(&self.folder.join("messages.jsonl"), &contents)
    }
}

fn chat_root(state_home: &Path) -> Result<PathBuf, String> {
    let state = fs::symlink_metadata(state_home)
        .map_err(|error| format!("{}: {error}", state_home.display()))?;
    if state.file_type().is_symlink() || !state.is_dir() {
        return Err("CAFFEINE_HOME must be a real directory, not a symlink".to_owned());
    }
    Ok(state_home.join("chats"))
}

fn new_id() -> String {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos();
    let sequence = TEMP_SEQUENCE.fetch_add(1, Ordering::Relaxed);
    format!("{:x}{:x}{:x}", nanos, std::process::id(), sequence)
}

fn valid_id(id: &str) -> bool {
    !id.is_empty() && id.len() <= ID_LIMIT && id.bytes().all(|byte| byte.is_ascii_alphanumeric())
}

fn read_limited(path: &Path) -> Result<Vec<u8>, String> {
    let metadata =
        fs::symlink_metadata(path).map_err(|error| format!("{}: {error}", path.display()))?;
    if metadata.file_type().is_symlink() || !metadata.is_file() {
        return Err(format!("{} must be a regular file", path.display()));
    }
    if metadata.len() > CHAT_FILE_LIMIT {
        return Err(format!("{} exceeds the 16 MiB limit", path.display()));
    }
    fs::read(path).map_err(|error| format!("{}: {error}", path.display()))
}

fn reject_symlink(path: &Path) -> Result<(), String> {
    match fs::symlink_metadata(path) {
        Ok(metadata) if metadata.file_type().is_symlink() => {
            Err(format!("{} must not be a symlink", path.display()))
        }
        Ok(_) => Ok(()),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(format!("{}: {error}", path.display())),
    }
}

fn write_atomic(path: &Path, contents: &[u8]) -> Result<(), String> {
    let sequence = TEMP_SEQUENCE.fetch_add(1, Ordering::Relaxed);
    let temp = path.with_extension(format!("tmp-{}-{sequence}", std::process::id()));
    let mut options = OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    let mut file = options
        .open(&temp)
        .map_err(|error| format!("{}: {error}", temp.display()))?;
    let result = (|| {
        file.write_all(contents)?;
        file.sync_all()?;
        fs::rename(&temp, path)?;
        sync_directory(path.parent().expect("chat files have a parent"))?;
        Ok::<(), std::io::Error>(())
    })();
    if result.is_err() {
        let _ = fs::remove_file(&temp);
    }
    result.map_err(|error| format!("{}: {error}", path.display()))
}

#[cfg(unix)]
fn set_private_dir(path: &Path) -> Result<(), String> {
    use std::os::unix::fs::PermissionsExt;
    fs::set_permissions(path, fs::Permissions::from_mode(0o700))
        .map_err(|error| format!("{}: {error}", path.display()))
}

#[cfg(not(unix))]
fn set_private_dir(_: &Path) -> Result<(), String> {
    Ok(())
}

#[cfg(unix)]
fn sync_directory(path: &Path) -> Result<(), std::io::Error> {
    File::open(path)?.sync_all()
}

#[cfg(not(unix))]
fn sync_directory(_: &Path) -> Result<(), std::io::Error> {
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::Chat;
    use serde_json::json;
    use std::fs;
    use std::time::{SystemTime, UNIX_EPOCH};

    struct TempDir(std::path::PathBuf);

    impl TempDir {
        fn new() -> Self {
            let nanos = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap_or_default()
                .as_nanos();
            let path = std::env::temp_dir().join(format!(
                "caffeine-chat-store-{}-{nanos}",
                std::process::id()
            ));
            fs::create_dir_all(&path).unwrap();
            Self(path)
        }
    }

    impl Drop for TempDir {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn chat_messages_round_trip_as_private_jsonl() {
        let temp = TempDir::new();
        let cwd = temp.0.join("work");
        fs::create_dir(&cwd).unwrap();
        let mut chat = Chat::create(&temp.0.join("state"), &cwd).unwrap();
        chat.messages
            .push(json!({"role":"system","content":"private prompt"}));
        chat.messages.push(json!({"role":"user","content":"hello"}));
        chat.save().unwrap();
        let loaded = Chat::open(&temp.0.join("state"), &chat.id).unwrap();
        assert_eq!(loaded.messages, chat.messages);
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            assert_eq!(
                fs::metadata(&loaded.folder).unwrap().permissions().mode() & 0o777,
                0o700
            );
            assert_eq!(
                fs::metadata(loaded.folder.join("messages.jsonl"))
                    .unwrap()
                    .permissions()
                    .mode()
                    & 0o777,
                0o600
            );
        }
    }

    #[test]
    fn chat_open_rejects_invalid_ids_and_symlinked_chat_directories() {
        let temp = TempDir::new();
        assert!(Chat::open(&temp.0, "../outside").is_err());
        let outside = temp.0.join("outside");
        fs::create_dir(&outside).unwrap();
        let root = temp.0.join("chats");
        fs::create_dir(&root).unwrap();
        #[cfg(unix)]
        std::os::unix::fs::symlink(&outside, root.join("aaaaaaaaaa")).unwrap();
        #[cfg(unix)]
        assert!(
            Chat::open(&temp.0, "aaaaaaaaaa")
                .unwrap_err()
                .contains("symlink")
        );
    }
}
