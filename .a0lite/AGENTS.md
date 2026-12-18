# Repo A0 Lite Setup

## Purpose

Repo-backed A0 Lite provider defaults and the `a0lite-amortyx` launcher.

## Ownership

- `config.json` owns provider URLs, labels and default model selection.
- `../bin/a0lite-amortyx` is the Python reference launcher. Its credential handling is owned by [`../bin/AGENTS.md`](../bin/AGENTS.md).
- `.env` holds local secrets and stays untracked.

## Local Contracts

- The installed A0 Lite remains independent. These settings apply when its working directory is this checkout and the checkout is trusted.
- Amortyx credentials come from `~/.config/amortyx/claude-amortyx.env` at launch; never copy them into tracked files.
- These settings belong to the retained Python reference and are not read by native Rust. The local Rust wrapper owns its separate `CAFFEINE_HOME`; see [`../bin/AGENTS.md`](../bin/AGENTS.md).
- Fedora and T5500 entries use the user supplied `192.168.0.x:8082/v1` endpoints. They are not assumed live until an API request succeeds.
- MiniMax uses the installed `MINIMAX_API_KEY` environment variable and the bundled MiniMax provider preset.

## Work Guidance

Keep machine-specific endpoints in this config and secrets outside Git.

## Verification

Probe each provider's `/models` endpoint before claiming it is usable.

## Child DOX Index

None.
