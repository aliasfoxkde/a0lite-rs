use std::process::ExitCode;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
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
        eprintln!(
            "caffeine is an in-progress native runtime; use the Python reference for agent work."
        );
        return ExitCode::from(2);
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

    let cwd = match std::env::current_dir() {
        Ok(cwd) => cwd,
        Err(error) => {
            eprintln!("Error: {error}");
            return ExitCode::FAILURE;
        }
    };
    let paths = match caffeine_cli::paths::Paths::from_environment(
        std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("a0lite"),
    ) {
        Ok(paths) => paths,
        Err(error) => {
            eprintln!("Error: {error}");
            return ExitCode::FAILURE;
        }
    };
    let trust = paths.trust_answers();
    let roots = match paths.roots(&cwd, &trust, false) {
        Ok(roots) => roots,
        Err(error) => {
            eprintln!("Error: {error}");
            return ExitCode::FAILURE;
        }
    };
    let mut config = match caffeine_cli::config::load(&roots) {
        Ok(config) => config,
        Err(error) => {
            eprintln!("Error: {error}");
            return ExitCode::FAILURE;
        }
    };
    caffeine_cli::config::apply_launch_overrides(&mut config, launch.config.as_ref());

    let inherited_session = std::env::var("A0LITE_SESSION").ok();
    if launch.command == ["pipe", "--check"]
        && caffeine_cli::cli::targets_local_session(
            launch.session.as_deref(),
            inherited_session.as_deref(),
        )
    {
        println!("a0lite pipe 1");
        return ExitCode::SUCCESS;
    }

    eprintln!("caffeine command support is in progress; use the Python reference for agent work.");
    ExitCode::from(2)
}
