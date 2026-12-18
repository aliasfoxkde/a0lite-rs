use std::ffi::OsString;
use std::process::{Command, ExitCode};

fn load_snapshot(
    launch: &caffeine_cli::cli::Launch,
) -> Result<caffeine_cli::config::Snapshot, String> {
    let cwd = std::env::current_dir().map_err(|error| error.to_string())?;
    let paths = caffeine_cli::paths::Paths::from_environment(
        std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("a0lite"),
    )?;
    let roots = paths.roots(&cwd, &paths.trust_answers(), false)?;
    let mut snapshot = caffeine_cli::config::load(&roots)?;
    caffeine_cli::config::apply_launch_overrides(&mut snapshot, launch.config.as_ref());
    snapshot.environment.extend(
        std::env::vars_os()
            .filter_map(|(key, value)| Some((key.into_string().ok()?, value.into_string().ok()?))),
    );
    Ok(snapshot)
}

fn list_models(snapshot: &caffeine_cli::config::Snapshot, json: bool) -> ExitCode {
    let settings = serde_json::Value::Object(snapshot.settings.clone());
    let provider = match caffeine_cli::provider::current(&settings) {
        Ok(provider) => provider,
        Err(error) => {
            eprintln!("Error: {error}");
            return ExitCode::FAILURE;
        }
    };
    let amortyx_compatibility = std::env::var_os("CAFFEINE_COMPAT_PROVIDER").as_deref()
        == Some(std::ffi::OsStr::new("amortyx"));
    let missing_amortyx_key = provider
        .key
        .strip_prefix('$')
        .is_some_and(|name| snapshot.environment.get(name).is_none_or(String::is_empty));
    if amortyx_compatibility && missing_amortyx_key {
        eprintln!(
            "Error: native Amortyx model discovery needs the key in Caffeine's process environment; run caffeine-amortyx without a command to use the credential-aware compatibility runtime."
        );
        return ExitCode::FAILURE;
    }
    let models = match provider.models(&snapshot.environment) {
        Ok(models) => models,
        Err(error) => {
            eprintln!("Error: {error}");
            return ExitCode::FAILURE;
        }
    };
    if json {
        println!(
            "{}",
            serde_json::json!({"provider": provider.name, "models": models})
        );
    } else {
        for model in models {
            println!("{model}");
        }
    }
    ExitCode::SUCCESS
}

fn compatibility_runtime(args: &[OsString], isolated: bool) -> ExitCode {
    eprintln!(
        "Caffeine's native agent runtime is still being ported; starting the installed A0 Lite compatibility runtime."
    );
    let (runtime, label) = if std::env::var_os("CAFFEINE_COMPAT_PROVIDER").as_deref()
        == Some(std::ffi::OsStr::new("amortyx"))
    {
        ("a0lite-amortyx", "Amortyx compatibility runtime")
    } else {
        ("a0lite", "A0 Lite compatibility runtime")
    };
    let mut command = Command::new(runtime);
    if isolated {
        command.arg("--isolated");
    }
    match command.args(args).status() {
        Ok(status) => status
            .code()
            .map(|code| ExitCode::from(code.clamp(0, 255) as u8))
            .unwrap_or(ExitCode::FAILURE),
        Err(error) => {
            eprintln!("Could not start the {label} (`{runtime}`): {error}");
            ExitCode::from(127)
        }
    }
}

fn main() -> ExitCode {
    let original_args: Vec<OsString> = std::env::args_os().skip(1).collect();
    let args: Vec<String> = original_args
        .iter()
        .map(|argument| argument.to_string_lossy().into_owned())
        .collect();
    if args.len() == 1 && args[0] == "--version" {
        println!("caffeine {}", env!("CARGO_PKG_VERSION"));
        return ExitCode::SUCCESS;
    }

    let launch = match caffeine_cli::cli::parse_args(args) {
        Ok(launch) => launch,
        Err(error) => {
            eprintln!("Error: {error}");
            return ExitCode::FAILURE;
        }
    };
    if launch.command.is_empty() {
        return compatibility_runtime(&original_args, true);
    }

    if launch
        .command
        .first()
        .is_some_and(|command| command == "help")
    {
        let json = match launch.command.as_slice() {
            [_, option] if option == "--json" => true,
            [_] => false,
            _ => {
                eprintln!("Usage: caffeine help [--json]");
                return ExitCode::from(2);
            }
        };
        match caffeine_cli::commands::render(json) {
            Ok(output) => {
                println!("{output}");
                return ExitCode::SUCCESS;
            }
            Err(error) => {
                eprintln!("Error: {error}");
                return ExitCode::FAILURE;
            }
        }
    }

    if launch.command == ["--help"] {
        match caffeine_cli::commands::render(false) {
            Ok(output) => {
                println!("{output}");
                return ExitCode::SUCCESS;
            }
            Err(error) => {
                eprintln!("Error: {error}");
                return ExitCode::FAILURE;
            }
        }
    }

    let models_command = launch
        .command
        .first()
        .is_some_and(|command| command == "models");
    let models_json = match launch.command.as_slice() {
        [command] if command == "models" => false,
        [command, option] if command == "models" && option == "--json" => true,
        _ => {
            if models_command {
                eprintln!("Usage: caffeine models [--json]");
                return ExitCode::from(2);
            }
            false
        }
    };
    let pipe_check = launch.command == ["pipe", "--check"];
    if !models_command && !pipe_check {
        return compatibility_runtime(&original_args, false);
    }

    let inherited_session = std::env::var("A0LITE_SESSION").ok();
    let local_session = caffeine_cli::cli::targets_local_session(
        launch.session.as_deref(),
        inherited_session.as_deref(),
    );
    if models_command && !local_session {
        return compatibility_runtime(&original_args, false);
    }

    let snapshot = match load_snapshot(&launch) {
        Ok(config) => config,
        Err(error) => {
            eprintln!("Error: {error}");
            return ExitCode::FAILURE;
        }
    };
    if models_command {
        return list_models(&snapshot, models_json);
    }

    if pipe_check && local_session {
        println!("a0lite pipe 1");
        return ExitCode::SUCCESS;
    }

    compatibility_runtime(&original_args, false)
}
