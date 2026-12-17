use std::process::ExitCode;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.len() == 1 && args[0] == "--version" {
        println!("a0lite-rs {}", env!("CARGO_PKG_VERSION"));
        return ExitCode::SUCCESS;
    }

    let launch = match a0lite_rs::cli::parse_args(args) {
        Ok(launch) => launch,
        Err(error) => {
            eprintln!("Error: {error}");
            return ExitCode::FAILURE;
        }
    };
    if launch.command.is_empty() {
        eprintln!(
            "a0lite-rs is an in-progress native port; use the Python reference for agent work."
        );
        return ExitCode::from(2);
    }

    let inherited_session = std::env::var("A0LITE_SESSION").ok();
    if launch.command == ["pipe", "--check"]
        && a0lite_rs::cli::targets_local_session(
            launch.session.as_deref(),
            inherited_session.as_deref(),
        )
    {
        println!("a0lite pipe 1");
        return ExitCode::SUCCESS;
    }

    eprintln!("a0lite-rs command support is in progress; use the Python reference for agent work.");
    ExitCode::from(2)
}
