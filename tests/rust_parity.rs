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
    let mut native = Command::new(env!("CARGO_BIN_EXE_a0lite-rs"));
    native.args(args).current_dir(&home.0);

    let set_home = |command: &mut Command| {
        command
            .env("HOME", &home.0)
            .env("A0LITE_HOME", home.0.join(".a0lite"))
            .env_remove("A0LITE_SESSION");
    };
    set_home(&mut reference);
    set_home(&mut native);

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
