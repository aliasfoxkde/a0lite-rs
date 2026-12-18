use std::process::{Command, Output};
use std::time::{SystemTime, UNIX_EPOCH};

struct TempHome(std::path::PathBuf);

impl Drop for TempHome {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn run_pair(args: &[&str]) -> Result<(Output, Output), Box<dyn std::error::Error>> {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let home = TempHome(std::env::temp_dir().join(format!(
        "a0lite-rust-parity-{}-{}",
        std::process::id(),
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos()
    )));
    std::fs::create_dir_all(&home.0)?;

    let mut reference = Command::new("python3");
    reference.arg("-B").arg(root.join("a0lite/__main__.py"));
    reference.args(args).current_dir(&home.0);
    let mut native = Command::new(env!("CARGO_BIN_EXE_caffeine"));
    native.args(args).current_dir(&home.0);

    reference
        .env("HOME", &home.0)
        .env("A0LITE_HOME", home.0.join(".a0lite"))
        .env_remove("A0LITE_SESSION");
    native
        .env("HOME", &home.0)
        .env("CAFFEINE_HOME", home.0.join(".caffeine-cli"))
        .env_remove("A0LITE_SESSION");

    Ok((reference.output()?, native.output()?))
}

#[test]
fn launch_validation_matches_python_stdout_stderr_and_exit_code()
-> Result<(), Box<dyn std::error::Error>> {
    for args in [
        &["--config"][..],
        &["--config=[]"],
        &["--session=abc", "--isolated", "model"],
        &["--session=abc", "--config={}", "model"],
    ] {
        let (reference, native) = run_pair(args)?;
        assert_eq!(
            native.status.code(),
            reference.status.code(),
            "args: {args:?}"
        );
        assert_eq!(native.stdout, reference.stdout, "args: {args:?}");
        assert_eq!(native.stderr, reference.stderr, "args: {args:?}");
    }
    Ok(())
}

#[test]
fn pipe_health_check_matches_python_stdout_stderr_and_exit_code()
-> Result<(), Box<dyn std::error::Error>> {
    let (reference, native) = run_pair(&["--session=", "pipe", "--check"])?;
    assert_eq!(native.status.code(), reference.status.code());
    assert_eq!(native.stdout, reference.stdout);
    assert_eq!(native.stderr, reference.stderr);
    Ok(())
}

#[test]
fn help_json_lists_only_supported_commands_and_states_limits()
-> Result<(), Box<dyn std::error::Error>> {
    let output = Command::new(env!("CARGO_BIN_EXE_caffeine"))
        .args(["help", "--json"])
        .output()?;
    assert!(output.status.success());
    assert!(output.stderr.is_empty());
    let document: serde_json::Value = serde_json::from_slice(&output.stdout)?;
    assert_eq!(document["name"], "caffeine");
    assert_eq!(document["status"], "prototype");
    let commands = document["commands"].as_array().unwrap();
    assert_eq!(commands.len(), 4);
    assert!(
        commands
            .iter()
            .all(|command| command["status"] == "implemented")
    );
    assert!(commands.iter().any(|command| command["name"] == "pipe"));
    assert!(commands.iter().any(|command| command["name"] == "models"));
    assert!(commands.iter().any(|command| command["name"] == "ask"));
    assert!(
        document["launch_options"]
            .as_array()
            .unwrap()
            .iter()
            .any(|option| option["name"] == "--session=<id>"
                && option["behavior"] == "Parsed only; session forwarding is not implemented.")
    );
    Ok(())
}

#[test]
fn ask_command_streams_bounded_machine_events_and_uses_the_python_prompt_contract()
-> Result<(), Box<dyn std::error::Error>> {
    use std::io::{Read, Write};
    use std::net::TcpListener;

    let home = TempHome(std::env::temp_dir().join(format!(
        "caffeine-ask-command-{}-{}",
        std::process::id(),
        SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_nanos()
    )));
    let state_home = home.0.join(".caffeine-cli");
    let global = state_home.join("config/.a0lite");
    std::fs::create_dir_all(global.join("prompts"))?;

    let listener = TcpListener::bind("127.0.0.1:0")?;
    let endpoint = format!("http://{}/v1", listener.local_addr()?);
    std::fs::write(
        global.join("config.json"),
        serde_json::to_vec(&serde_json::json!({
            "provider": "fixture",
            "model": "test-model",
            "providers": {"fixture": {
                "url": endpoint,
                "key": "$MODEL_API_KEY",
                "body": {"temperature": 0.7, "stop": ["x"]},
                "models": {"test-model": {"body": {"temperature": 0.2, "stop": null}}}
            }}
        }))?,
    )?;
    std::fs::write(global.join("prompts/system.md"), "Test system prompt")?;

    let server = std::thread::spawn(move || -> std::io::Result<(String, String)> {
        let (mut stream, _) = listener.accept()?;
        let mut request = Vec::new();
        let mut buffer = [0_u8; 2048];
        let body_start;
        loop {
            let count = stream.read(&mut buffer)?;
            if count == 0 {
                return Err(std::io::Error::new(
                    std::io::ErrorKind::UnexpectedEof,
                    "request ended early",
                ));
            }
            request.extend_from_slice(&buffer[..count]);
            if let Some(index) = request.windows(4).position(|window| window == b"\r\n\r\n") {
                body_start = index + 4;
                break;
            }
        }
        let headers = String::from_utf8_lossy(&request[..body_start]).to_ascii_lowercase();
        let content_length = headers
            .lines()
            .find_map(|line| {
                line.strip_prefix("content-length:")
                    .and_then(|value| value.trim().parse::<usize>().ok())
            })
            .unwrap_or(0);
        while request.len() < body_start + content_length {
            let count = stream.read(&mut buffer)?;
            if count == 0 {
                break;
            }
            request.extend_from_slice(&buffer[..count]);
        }
        let body = String::from_utf8_lossy(&request[body_start..]).into_owned();
        let response = concat!(
            "data: {\"choices\":[{\"delta\":{\"content\":\"hello\",\"reasoning_content\":\"private reasoning\"}}]}\n\n",
            "data: {\"choices\":[{\"delta\":{\"content\":\" world\"}}],\"usage\":{\"prompt_tokens\":3,\"completion_tokens\":2,\"total_tokens\":5}}\n\n",
            "data: [DONE]\n\n"
        );
        write!(
            stream,
            "HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
            response.len(),
            response
        )?;
        Ok((headers, body))
    });

    let output = Command::new(env!("CARGO_BIN_EXE_caffeine"))
        .args(["ask", "--jsonl", "summarize", "the", "fixture"])
        .current_dir(&home.0)
        .env("HOME", &home.0)
        .env("CAFFEINE_HOME", &state_home)
        .env("MODEL_API_KEY", "fixture-secret")
        .output()?;
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(output.stderr.is_empty());
    assert!(!String::from_utf8_lossy(&output.stdout).contains("private reasoning"));
    let events = String::from_utf8(output.stdout)?
        .lines()
        .map(serde_json::from_str::<serde_json::Value>)
        .collect::<Result<Vec<_>, _>>()?;
    assert_eq!(
        events[0],
        serde_json::json!({"type":"text_delta","text":"hello"})
    );
    assert_eq!(
        events[1],
        serde_json::json!({"type":"text_delta","text":" world"})
    );
    assert_eq!(events[2]["type"], "completed");
    assert_eq!(events[2]["usage"]["total_tokens"], 5);
    let (headers, body) = server.join().expect("fixture server panicked")?;
    assert!(headers.contains("authorization: bearer fixture-secret"));
    let request: serde_json::Value = serde_json::from_str(&body)?;
    assert_eq!(request["model"], "test-model");
    assert_eq!(
        request["messages"][0]["content"]
            .as_str()
            .unwrap()
            .split("\n\n<cwd>")
            .next(),
        Some("Test system prompt")
    );
    assert_eq!(request["messages"][1]["content"], "summarize the fixture");
    assert_eq!(request["temperature"], 0.2);
    assert!(request.get("stop").is_none());
    assert_eq!(request["stream"], true);
    assert!(request.get("tools").is_none());
    Ok(())
}

#[test]
fn models_command_uses_the_native_snapshot_and_process_environment_precedence()
-> Result<(), Box<dyn std::error::Error>> {
    use std::io::{Read, Write};
    use std::net::TcpListener;

    let home = TempHome(std::env::temp_dir().join(format!(
        "caffeine-models-command-{}-{}",
        std::process::id(),
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos()
    )));
    std::fs::create_dir_all(&home.0)?;
    let state_home = home.0.join(".caffeine-cli");
    let global = state_home.join("config/.a0lite");
    std::fs::create_dir_all(&global)?;

    let listener = TcpListener::bind("127.0.0.1:0")?;
    let endpoint = format!("http://{}/v1", listener.local_addr()?);
    std::fs::write(
        global.join("config.json"),
        serde_json::to_vec(&serde_json::json!({
            "provider": "fixture",
            "providers": {"fixture": {
                "url": endpoint,
                "key": "$MODEL_API_KEY",
                "headers": {"X-Fixture": "$EXTRA_HEADER"}
            }}
        }))?,
    )?;
    std::fs::write(
        global.join(".env"),
        "MODEL_API_KEY=file-token\nEXTRA_HEADER=file-header\n",
    )?;

    let server = std::thread::spawn(move || -> std::io::Result<String> {
        let (mut stream, _) = listener.accept()?;
        let mut request = Vec::new();
        let mut buffer = [0_u8; 2048];
        loop {
            let count = stream.read(&mut buffer)?;
            if count == 0 {
                break;
            }
            request.extend_from_slice(&buffer[..count]);
            if request.windows(4).any(|window| window == b"\r\n\r\n") {
                break;
            }
        }
        let response_body = r#"{"data":[{"id":"b"},{"id":"a"}]}"#;
        write!(
            stream,
            "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
            response_body.len(),
            response_body
        )?;
        Ok(String::from_utf8_lossy(&request).into_owned())
    });

    let output = Command::new(env!("CARGO_BIN_EXE_caffeine"))
        .args(["models", "--json"])
        .current_dir(&home.0)
        .env("HOME", &home.0)
        .env("CAFFEINE_HOME", &state_home)
        .env("MODEL_API_KEY", "process-token")
        .env("EXTRA_HEADER", "process-header")
        .output()?;
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(output.stderr.is_empty());
    let document: serde_json::Value = serde_json::from_slice(&output.stdout)?;
    assert_eq!(document["provider"], "fixture");
    assert_eq!(document["models"], serde_json::json!(["a", "b"]));
    let request = server.join().expect("fixture server panicked")?;
    let request = request.to_ascii_lowercase();
    assert!(request.starts_with("get /v1/models http/1.1"));
    assert!(request.contains("authorization: bearer process-token"));
    assert!(request.contains("x-fixture: process-header"));
    Ok(())
}

#[cfg(unix)]
#[test]
fn interactive_start_uses_the_installed_compatibility_runtime()
-> Result<(), Box<dyn std::error::Error>> {
    use std::os::unix::fs::PermissionsExt;

    let home = TempHome(std::env::temp_dir().join(format!(
        "caffeine-compat-launch-{}-{}",
        std::process::id(),
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos()
    )));
    let bin = home.0.join("bin");
    std::fs::create_dir_all(&bin)?;
    let compatibility = bin.join("a0lite");
    std::fs::write(
        &compatibility,
        "#!/bin/sh\nprintf 'compatibility-runtime-started\\n'\nprintf 'argument-count=%s\\n' \"$#\"\nfor argument do printf 'argument=%s\\n' \"$argument\"; done\nexit 23\n",
    )?;
    std::fs::set_permissions(&compatibility, std::fs::Permissions::from_mode(0o755))?;

    let output = Command::new(env!("CARGO_BIN_EXE_caffeine"))
        .env("PATH", &bin)
        .env("HOME", &home.0)
        .env("CAFFEINE_HOME", home.0.join(".caffeine-cli"))
        .current_dir(&home.0)
        .output()?;

    assert_eq!(output.status.code(), Some(23));
    assert_eq!(
        output.stdout,
        b"compatibility-runtime-started\nargument-count=1\nargument=--isolated\n"
    );
    Ok(())
}

#[cfg(unix)]
#[test]
fn unsupported_commands_keep_their_arguments_in_compatibility_mode()
-> Result<(), Box<dyn std::error::Error>> {
    use std::os::unix::fs::PermissionsExt;

    let home = TempHome(std::env::temp_dir().join(format!(
        "caffeine-compat-command-{}-{}",
        std::process::id(),
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos()
    )));
    let bin = home.0.join("bin");
    std::fs::create_dir_all(&bin)?;
    let compatibility = bin.join("a0lite");
    std::fs::write(
        &compatibility,
        "#!/bin/sh\nfor argument do printf 'argument=%s\\n' \"$argument\"; done\nexit 23\n",
    )?;
    std::fs::set_permissions(&compatibility, std::fs::Permissions::from_mode(0o755))?;

    let output = Command::new(env!("CARGO_BIN_EXE_caffeine"))
        .args(["model", "fixture-model"])
        .env("PATH", &bin)
        .env("HOME", &home.0)
        .env("CAFFEINE_HOME", home.0.join(".caffeine-cli"))
        .current_dir(&home.0)
        .output()?;

    assert_eq!(output.status.code(), Some(23));
    assert_eq!(output.stdout, b"argument=model\nargument=fixture-model\n");
    Ok(())
}

#[cfg(unix)]
#[test]
fn models_command_forwards_nonlocal_session_targets() -> Result<(), Box<dyn std::error::Error>> {
    use std::os::unix::fs::PermissionsExt;

    let home = TempHome(std::env::temp_dir().join(format!(
        "caffeine-models-session-{}-{}",
        std::process::id(),
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos()
    )));
    let bin = home.0.join("bin");
    std::fs::create_dir_all(&bin)?;
    let compatibility = bin.join("a0lite");
    std::fs::write(
        &compatibility,
        "#!/bin/sh\nfor argument do printf 'argument=%s\\n' \"$argument\"; done\nexit 23\n",
    )?;
    std::fs::set_permissions(&compatibility, std::fs::Permissions::from_mode(0o755))?;

    let output = Command::new(env!("CARGO_BIN_EXE_caffeine"))
        .args(["--session=existing", "models", "--json"])
        .env("PATH", &bin)
        .env("HOME", &home.0)
        .env("CAFFEINE_HOME", home.0.join(".caffeine-cli"))
        .current_dir(&home.0)
        .output()?;

    assert_eq!(output.status.code(), Some(23));
    assert_eq!(
        output.stdout,
        b"argument=--session=existing\nargument=models\nargument=--json\n"
    );
    Ok(())
}

#[cfg(unix)]
#[test]
fn interactive_start_reports_a_missing_compatibility_runtime()
-> Result<(), Box<dyn std::error::Error>> {
    let home = TempHome(std::env::temp_dir().join(format!(
        "caffeine-compat-missing-{}-{}",
        std::process::id(),
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos()
    )));
    let empty_path = home.0.join("empty-path");
    std::fs::create_dir_all(&empty_path)?;

    let output = Command::new(env!("CARGO_BIN_EXE_caffeine"))
        .env("PATH", &empty_path)
        .env("HOME", &home.0)
        .env("CAFFEINE_HOME", home.0.join(".caffeine-cli"))
        .current_dir(&home.0)
        .output()?;

    assert_eq!(output.status.code(), Some(127));
    assert!(
        String::from_utf8_lossy(&output.stderr)
            .contains("Could not start the A0 Lite compatibility runtime")
    );
    Ok(())
}

#[cfg(unix)]
#[test]
fn amortyx_compatibility_mode_uses_the_credential_aware_launcher()
-> Result<(), Box<dyn std::error::Error>> {
    use std::os::unix::fs::PermissionsExt;

    let home = TempHome(std::env::temp_dir().join(format!(
        "caffeine-amortyx-compat-{}-{}",
        std::process::id(),
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos()
    )));
    let bin = home.0.join("bin");
    std::fs::create_dir_all(&bin)?;
    let compatibility = bin.join("a0lite-amortyx");
    std::fs::write(
        &compatibility,
        "#!/bin/sh\nprintf 'amortyx-runtime-started\\n'\nprintf 'argument-count=%s\\n' \"$#\"\nfor argument do printf 'argument=%s\\n' \"$argument\"; done\nexit 23\n",
    )?;
    std::fs::set_permissions(&compatibility, std::fs::Permissions::from_mode(0o755))?;

    let output = Command::new(env!("CARGO_BIN_EXE_caffeine"))
        .env("PATH", &bin)
        .env("HOME", &home.0)
        .env("CAFFEINE_HOME", home.0.join(".caffeine-amortyx"))
        .env("CAFFEINE_COMPAT_PROVIDER", "amortyx")
        .current_dir(&home.0)
        .output()?;

    assert_eq!(output.status.code(), Some(23));
    assert_eq!(
        output.stdout,
        b"amortyx-runtime-started\nargument-count=1\nargument=--isolated\n"
    );
    Ok(())
}

#[cfg(unix)]
#[test]
fn amortyx_wrapper_marks_the_credential_aware_handoff() -> Result<(), Box<dyn std::error::Error>> {
    use std::os::unix::fs::PermissionsExt;

    let home = TempHome(std::env::temp_dir().join(format!(
        "caffeine-amortyx-wrapper-{}-{}",
        std::process::id(),
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos()
    )));
    let bin = home.0.join("bin");
    std::fs::create_dir_all(&bin)?;
    let caffeine = bin.join("caffeine");
    std::fs::write(
        &caffeine,
        "#!/bin/sh\nprintf 'provider=%s\\n' \"${CAFFEINE_COMPAT_PROVIDER:-unset}\"\nfor argument do printf 'argument=%s\\n' \"$argument\"; done\n",
    )?;
    std::fs::set_permissions(&caffeine, std::fs::Permissions::from_mode(0o755))?;

    let wrapper = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("bin/caffeine-amortyx");
    let output = Command::new(wrapper)
        .args(["pipe", "--check"])
        .env("PATH", &bin)
        .env("HOME", &home.0)
        .env("CAFFEINE_AMORTYX_HOME", home.0.join("isolated-amortyx"))
        .output()?;

    assert!(output.status.success());
    assert_eq!(
        output.stdout,
        b"provider=amortyx\nargument=--config={\"provider\":\"amortyx\",\"model\":\"amortyx-agent\"}\nargument=pipe\nargument=--check\n"
    );
    Ok(())
}

#[test]
fn config_roots_match_python_precedence_and_project_trust() -> Result<(), Box<dyn std::error::Error>>
{
    let repository = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let home = TempHome(std::env::temp_dir().join(format!(
        "a0lite-roots-parity-{}-{}",
        std::process::id(),
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos()
    )));
    let state_home = home.0.join(".a0lite");
    let work = home.0.join("work");
    let project = work.join("project with spaces");
    let shared_project = project.join(".a0lite");
    let shared_parent = work.join(".a0lite");
    let personal_project = state_home.join("config/work/project with spaces/.a0lite");
    let global = state_home.join("config/.a0lite");
    for folder in [
        &project,
        &shared_project,
        &shared_parent,
        &personal_project,
        &global,
        &repository.join("a0lite"),
    ] {
        std::fs::create_dir_all(folder)?;
    }
    std::fs::write(
        shared_project.join("config.json"),
        r#"{"model":"project","params":{"temperature":0.2}}"#,
    )?;
    std::fs::write(
        personal_project.join("config.json"),
        r#"{"model":"personal","params":{"top_p":0.8}}"#,
    )?;
    std::fs::write(
        shared_project.join(".env"),
        "export API_KEY=\"project secret\"\n",
    )?;
    std::fs::write(personal_project.join(".env"), "API_KEY=personal-secret\n")?;
    std::fs::write(project.join("AGENTS.md"), "")?;

    let mut trust = serde_json::Map::new();
    trust.insert(
        project.to_string_lossy().into_owned(),
        serde_json::Value::Bool(true),
    );
    trust.insert(
        work.to_string_lossy().into_owned(),
        serde_json::Value::Bool(true),
    );
    std::fs::write(
        state_home.join("trust.json"),
        serde_json::Value::Object(trust.clone()).to_string(),
    )?;

    let native_paths = caffeine_cli::paths::Paths::new(
        home.0.clone(),
        state_home.clone(),
        repository.join("a0lite"),
    );
    let native_roots = native_paths.roots(&project, &trust, false)?;
    let native_config = caffeine_cli::config::load(&native_roots)?;

    let python_path = serde_json::to_string(&repository.join("a0lite").to_string_lossy())?;
    let script = format!(
        "import json,sys; sys.path.insert(0,{python_path}); from core import paths,config; config.update(); print(json.dumps({{'roots':[str(path) for path in paths.roots()],'settings':config.load(),'env':config.env()}}))"
    );
    let reference = Command::new("python3")
        .args(["-B", "-c", &script])
        .current_dir(&project)
        .env("HOME", &home.0)
        .env("A0LITE_HOME", &state_home)
        .env_remove("A0LITE_SESSION")
        .output()?;
    assert!(
        reference.status.success(),
        "{}",
        String::from_utf8_lossy(&reference.stderr)
    );
    let reference_result: serde_json::Value = serde_json::from_slice(&reference.stdout)?;
    let reference_roots: Vec<String> = reference_result["roots"]
        .as_array()
        .unwrap()
        .iter()
        .map(|path| path.as_str().unwrap().to_owned())
        .collect();
    let native_roots_text: Vec<String> = native_roots
        .iter()
        .map(|path| path.to_string_lossy().into_owned())
        .collect();

    assert_eq!(native_roots_text, reference_roots);
    assert_eq!(
        serde_json::Value::Object(native_config.settings),
        reference_result["settings"]
    );
    assert_eq!(
        serde_json::to_value(native_config.environment)?,
        reference_result["env"]
    );
    Ok(())
}
