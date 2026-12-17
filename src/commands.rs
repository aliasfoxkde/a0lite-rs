use serde::Serialize;

#[derive(Serialize)]
struct CommandInfo {
    name: &'static str,
    arguments: &'static [&'static str],
    summary: &'static str,
    status: &'static str,
}

#[derive(Serialize)]
struct OptionInfo {
    name: &'static str,
    behavior: &'static str,
}

#[derive(Serialize)]
struct HelpDocument {
    name: &'static str,
    version: &'static str,
    status: &'static str,
    commands: &'static [CommandInfo],
    launch_options: &'static [OptionInfo],
}

const COMMANDS: &[CommandInfo] = &[
    CommandInfo {
        name: "help",
        arguments: &["--json"],
        summary: "Show the supported command surface.",
        status: "implemented",
    },
    CommandInfo {
        name: "pipe",
        arguments: &["--check"],
        summary: "Report the pipe protocol version without starting a session.",
        status: "implemented",
    },
];

const LAUNCH_OPTIONS: &[OptionInfo] = &[
    OptionInfo {
        name: "--version",
        behavior: "Print the executable version.",
    },
    OptionInfo {
        name: "--config=<json-object>",
        behavior: "Load process-local config overrides; no current command consumes settings.",
    },
    OptionInfo {
        name: "--isolated",
        behavior: "Parsed only; isolated chat settings are not implemented.",
    },
    OptionInfo {
        name: "--session=<id>",
        behavior: "Parsed only; session forwarding is not implemented.",
    },
];

pub fn render(json: bool) -> Result<String, serde_json::Error> {
    if json {
        return serde_json::to_string(&HelpDocument {
            name: "caffeine",
            version: env!("CARGO_PKG_VERSION"),
            status: "prototype",
            commands: COMMANDS,
            launch_options: LAUNCH_OPTIONS,
        });
    }

    let mut lines = vec![
        format!("caffeine {} (prototype)", env!("CARGO_PKG_VERSION")),
        "Commands:".to_owned(),
    ];
    for command in COMMANDS {
        let arguments = if command.arguments.is_empty() {
            String::new()
        } else {
            format!(" {}", command.arguments.join(" "))
        };
        lines.push(format!(
            "  {}{arguments}  {}",
            command.name, command.summary
        ));
    }
    lines.push("Launch options:".to_owned());
    for option in LAUNCH_OPTIONS {
        lines.push(format!("  {}  {}", option.name, option.behavior));
    }
    Ok(lines.join("\n"))
}
