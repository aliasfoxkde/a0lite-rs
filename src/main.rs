use std::io::{self, Write};
use std::process::ExitCode;

#[derive(Clone, Copy)]
enum ErrorOutput {
    Human,
    Json,
    JsonLines,
}

fn fail(code: &str, message: &str, retryable: bool, output: ErrorOutput, status: u8) -> ExitCode {
    match output {
        ErrorOutput::Human => eprintln!("Error[{code}]: {message}"),
        ErrorOutput::Json => println!(
            "{}",
            serde_json::json!({"error":{"code":code,"message":message,"retryable":retryable}})
        ),
        ErrorOutput::JsonLines => println!(
            "{}",
            serde_json::json!({"type":"error","code":code,"message":message,"retryable":retryable})
        ),
    }
    ExitCode::from(status)
}

fn provider_failure(error: caffeine_cli::provider::ProviderError, output: ErrorOutput) -> ExitCode {
    let retryable = error.kind == caffeine_cli::provider::FailureKind::Retryable;
    fail(
        if retryable {
            "provider_retryable"
        } else {
            "provider_error"
        },
        &error.message,
        retryable,
        output,
        1,
    )
}

fn missing_credential<'a>(
    provider: &'a caffeine_cli::provider::Provider,
    snapshot: &caffeine_cli::config::Snapshot,
) -> Option<&'a str> {
    provider
        .key
        .strip_prefix('$')
        .filter(|name| snapshot.environment.get(*name).is_none_or(String::is_empty))
}

fn status(json: bool) -> ExitCode {
    let value = serde_json::json!({
        "runtime": "caffeine",
        "version": env!("CARGO_PKG_VERSION"),
        "runtime_status": "ready",
        "commands": ["ask", "help", "models", "pipe", "status"],
        "capabilities": {
            "one_shot_chat": true,
            "interactive_chat": false,
            "tool_execution": true,
            "tool_execution_requires_ask_tools": true,
            "chat_history": false,
            "session_routing": false,
            "api": false,
            "mcp": false,
            "acp": false,
            "plugin_execution": false,
            "process_handoff": false
        }
    });
    if json {
        println!("{value}");
    } else {
        println!("Caffeine runtime: ready");
        println!("Native commands: ask, help, models, pipe, status");
        println!(
            "Shell tools require `ask --tools`; interactive turns, history, sessions, API/MCP/ACP, and plugins are unavailable."
        );
    }
    ExitCode::SUCCESS
}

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
    let error_output = if json {
        ErrorOutput::Json
    } else {
        ErrorOutput::Human
    };
    let settings = serde_json::Value::Object(snapshot.settings.clone());
    let provider = match caffeine_cli::provider::current(&settings) {
        Ok(provider) => provider,
        Err(error) => return provider_failure(error, error_output),
    };
    if let Some(variable) = missing_credential(&provider, snapshot) {
        return fail(
            "missing_credential",
            &format!("set the configured provider credential variable `{variable}`"),
            false,
            error_output,
            1,
        );
    }
    let models = match provider.models(&snapshot.environment) {
        Ok(models) => models,
        Err(error) => return provider_failure(error, error_output),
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

fn ask(snapshot: &caffeine_cli::config::Snapshot, args: &[String]) -> ExitCode {
    let mut jsonl = false;
    let mut allow_tools = false;
    let mut index = 0;
    while let Some(option) = args.get(index).map(String::as_str) {
        match option {
            "--jsonl" if !jsonl => jsonl = true,
            "--tools" if !allow_tools => allow_tools = true,
            value if value.starts_with("--") => {
                let output = if jsonl {
                    ErrorOutput::JsonLines
                } else {
                    ErrorOutput::Human
                };
                return fail(
                    "invalid_arguments",
                    &format!("unknown ask option: {value}"),
                    false,
                    output,
                    2,
                );
            }
            _ => break,
        }
        index += 1;
    }
    let words = &args[index..];
    let error_output = if jsonl {
        ErrorOutput::JsonLines
    } else {
        ErrorOutput::Human
    };
    if words.is_empty() {
        return fail(
            "invalid_arguments",
            "usage: caffeine ask [--tools] [--jsonl] <text...>",
            false,
            error_output,
            2,
        );
    }
    let input = words.join(" ");
    let cwd = match std::env::current_dir() {
        Ok(cwd) => cwd,
        Err(error) => return fail("runtime_error", &error.to_string(), false, error_output, 1),
    };
    let prompt = match caffeine_cli::agent::system_prompt(snapshot, &cwd) {
        Ok(prompt) => prompt,
        Err(error) => return fail("prompt_error", &error, false, error_output, 1),
    };
    let settings = serde_json::Value::Object(snapshot.settings.clone());
    let (provider, model) = match caffeine_cli::provider::selected(&settings) {
        Ok(selected) => selected,
        Err(error) => return provider_failure(error, error_output),
    };
    if let Some(variable) = missing_credential(&provider, snapshot) {
        return fail(
            "missing_credential",
            &format!("set the configured provider credential variable `{variable}`"),
            false,
            error_output,
            1,
        );
    }
    let mut stdout = io::stdout().lock();
    let result = caffeine_cli::agent::run_turn(
        &provider,
        &model,
        snapshot,
        prompt,
        &input,
        allow_tools,
        |event| {
            let completed = matches!(&event, caffeine_cli::agent::TurnEvent::Completed { .. });
            let rendered = match event {
                caffeine_cli::agent::TurnEvent::TextDelta(text) if jsonl => {
                    serde_json::json!({"type":"text_delta","text":text}).to_string()
                }
                caffeine_cli::agent::TurnEvent::Completed { provider, model, usage } if jsonl => {
                    serde_json::json!({"type":"completed","provider":provider,"model":model,"usage":usage}).to_string()
                }
                caffeine_cli::agent::TurnEvent::ToolStart { id, name } if jsonl => {
                    serde_json::json!({"type":"tool_start","id":id,"name":name}).to_string()
                }
                caffeine_cli::agent::TurnEvent::ToolResult { id, name, result } if jsonl => {
                    serde_json::json!({"type":"tool_result","id":id,"name":name,"result":result}).to_string()
                }
                caffeine_cli::agent::TurnEvent::ToolStart { id: _, name } => {
                    eprintln!("[tool start: {name}]");
                    return;
                }
                caffeine_cli::agent::TurnEvent::ToolResult { id: _, name, result } => {
                    eprintln!("[tool result: {name}]\n{result}");
                    return;
                }
                caffeine_cli::agent::TurnEvent::TextDelta(text) => text,
                caffeine_cli::agent::TurnEvent::Completed { .. } => return,
            };
            let _ = stdout.write_all(rendered.as_bytes());
            if jsonl || completed {
                let _ = stdout.write_all(b"\n");
            }
            let _ = stdout.flush();
        },
    );
    match result {
        Ok(_) => {
            if !jsonl {
                let _ = stdout.write_all(b"\n");
                let _ = stdout.flush();
            }
            ExitCode::SUCCESS
        }
        Err(error) => provider_failure(error, error_output),
    }
}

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
        return fail(
            "interactive_not_implemented",
            "interactive agent turns are not implemented yet; use `caffeine ask <text>` or `caffeine help`",
            false,
            ErrorOutput::Human,
            2,
        );
    }
    if launch.isolated {
        return fail(
            "isolated_sessions_not_implemented",
            "isolated chat state is not implemented in the native runtime",
            false,
            ErrorOutput::Human,
            2,
        );
    }
    if launch
        .session
        .as_deref()
        .is_some_and(|session| !session.is_empty())
    {
        return fail(
            "session_routing_not_implemented",
            "session routing is not implemented in the native runtime",
            false,
            ErrorOutput::Human,
            2,
        );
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
                return fail(
                    "invalid_arguments",
                    "usage: caffeine help [--json]",
                    false,
                    ErrorOutput::Human,
                    2,
                );
            }
        };
        match caffeine_cli::commands::render(json) {
            Ok(output) => {
                println!("{output}");
                return ExitCode::SUCCESS;
            }
            Err(error) => {
                return fail(
                    "runtime_error",
                    &error.to_string(),
                    false,
                    ErrorOutput::Human,
                    1,
                );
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
                return fail(
                    "runtime_error",
                    &error.to_string(),
                    false,
                    ErrorOutput::Human,
                    1,
                );
            }
        }
    }

    let models_command = launch
        .command
        .first()
        .is_some_and(|command| command == "models");
    let ask_command = launch
        .command
        .first()
        .is_some_and(|command| command == "ask");
    let status_command = launch
        .command
        .first()
        .is_some_and(|command| command == "status");
    let models_json = match launch.command.as_slice() {
        [command] if command == "models" => false,
        [command, option] if command == "models" && option == "--json" => true,
        _ => {
            if models_command {
                return fail(
                    "invalid_arguments",
                    "usage: caffeine models [--json]",
                    false,
                    ErrorOutput::Human,
                    2,
                );
            }
            false
        }
    };
    let pipe_check = launch.command == ["pipe", "--check"];
    let status_json = match launch.command.as_slice() {
        [command] if command == "status" => false,
        [command, option] if command == "status" && option == "--json" => true,
        _ => {
            if status_command {
                return fail(
                    "invalid_arguments",
                    "usage: caffeine status [--json]",
                    false,
                    ErrorOutput::Human,
                    2,
                );
            }
            false
        }
    };
    if !models_command && !ask_command && !pipe_check && !status_command {
        return fail(
            "unsupported_command",
            "this command is not available in the native runtime; run `caffeine help --json` to inspect supported commands",
            false,
            ErrorOutput::Human,
            2,
        );
    }

    if launch.config.is_some() && !models_command && !ask_command {
        return fail(
            "unsupported_launch_option",
            "--config overrides are currently supported only by `ask` and `models`",
            false,
            ErrorOutput::Human,
            2,
        );
    }

    if status_command {
        return status(status_json);
    }

    if ask_command {
        let error_output = if launch.command.get(1).is_some_and(|arg| arg == "--jsonl") {
            ErrorOutput::JsonLines
        } else {
            ErrorOutput::Human
        };
        return ask(
            &match load_snapshot(&launch) {
                Ok(snapshot) => snapshot,
                Err(error) => return fail("config_error", &error, false, error_output, 1),
            },
            &launch.command[1..],
        );
    }

    let snapshot = match load_snapshot(&launch) {
        Ok(config) => config,
        Err(error) => {
            return fail(
                "config_error",
                &error,
                false,
                if models_json {
                    ErrorOutput::Json
                } else {
                    ErrorOutput::Human
                },
                1,
            );
        }
    };
    if models_command {
        return list_models(&snapshot, models_json);
    }

    if pipe_check {
        println!("a0lite pipe 1");
        return ExitCode::SUCCESS;
    }

    fail(
        "unsupported_command",
        "this command is not available in the native runtime",
        false,
        ErrorOutput::Human,
        2,
    )
}
