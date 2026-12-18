struct CommandInfo {
    name: &'static str,
    arguments: &'static [&'static str],
    summary: &'static str,
    status: &'static str,
}

const COMMANDS: &[CommandInfo] = &[
    CommandInfo {
        name: "help",
        arguments: &["--json"],
        summary: "Show the supported command surface.",
        status: "implemented",
    },
    CommandInfo {
        name: "ask",
        arguments: &["--tools", "--jsonl", "<text...>"],
        summary: "Send a prompt through the configured model; local shell access requires --tools.",
        status: "implemented",
    },
    CommandInfo {
        name: "chat",
        arguments: &[
            "new [--tools] [--jsonl]",
            "list [--json]",
            "resume <id> [--tools] [--jsonl]",
            "clear <id>",
            "export <id> [--jsonl]",
        ],
        summary: "Create, resume, list, clear, or export a persistent chat.",
        status: "implemented",
    },
    CommandInfo {
        name: "models",
        arguments: &["--json"],
        summary: "List models from the configured OpenAI-compatible provider.",
        status: "implemented",
    },
    CommandInfo {
        name: "pipe",
        arguments: &["--check"],
        summary: "Report the pipe protocol version without starting a session.",
        status: "implemented",
    },
    CommandInfo {
        name: "status",
        arguments: &["--json"],
        summary: "Report implemented and unavailable native capabilities.",
        status: "implemented",
    },
];

struct OptionInfo {
    name: &'static str,
    behavior: &'static str,
}

const LAUNCH_OPTIONS: &[OptionInfo] = &[
    OptionInfo {
        name: "--version",
        behavior: "Print the executable version.",
    },
    OptionInfo {
        name: "--config=<json-object>",
        behavior: "Load process-local config overrides; ask and models read provider settings.",
    },
    OptionInfo {
        name: "--isolated",
        behavior: "Rejected with an explicit error; isolated chat settings are not implemented.",
    },
    OptionInfo {
        name: "--session=<id>",
        behavior: "Rejected with an explicit error; session routing is not implemented.",
    },
];

pub fn render(json: bool) -> Result<String, serde_json::Error> {
    if json {
        let commands = COMMANDS
            .iter()
            .map(|command| {
                serde_json::json!({
                    "name": command.name,
                    "arguments": command.arguments,
                    "summary": command.summary,
                    "status": command.status,
                })
            })
            .collect::<Vec<_>>();
        let launch_options = LAUNCH_OPTIONS
            .iter()
            .map(|option| {
                serde_json::json!({
                    "name": option.name,
                    "behavior": option.behavior,
                })
            })
            .collect::<Vec<_>>();
        return serde_json::to_string(&serde_json::json!({
            "name": "caffeine",
            "version": env!("CARGO_PKG_VERSION"),
            "status": "ready",
            "commands": commands,
            "launch_options": launch_options,
        }));
    }

    let mut lines = vec![
        format!("caffeine {}", env!("CARGO_PKG_VERSION")),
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
