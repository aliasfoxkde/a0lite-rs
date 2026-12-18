# Tests DOX

## Purpose

Contract tests for the Python reference and the Rust parity boundary. Python test modules cover kernel dispatch, UI, chats, commands, tools, plugins, skills, config, model APIs, ACP and updates. `rust_parity.rs` compares native launch validation and the pipe health check with the Python CLI, including stdout, stderr and exit code; Caffeine's bounded JSON help, capability status, native provider model probe, one-shot ask stream, bare chat startup without Python fallback, multi-turn chat persistence/resume over loopback HTTP, explicit unsupported/session errors, and the local Amortyx wrapper's provider selection also have process contracts. Rust unit tests cover private chat storage, ID/symlink validation, prompt assembly with trusted project instructions, session routing, config-root precedence and trust filtering, bounded plugin manifest parsing, legacy metadata, capability denial, provider headers/model ordering/stream events/error classes over loopback HTTP, nearest-root discovery and oversized-file rejection.

## Local Contracts

- Python contract tests use standard library `unittest` and never reach the network. Rust provider tests may use a loopback-only HTTP fixture; no test contacts an external service. Keep the opt-in Docker benchmarks outside test discovery.
- Rust unit and parity tests run through the Cargo Harness profiles; parity subprocesses use a temporary `HOME` and `A0LITE_HOME` and make no network requests.
- Set `HOME` to the temporary home when testing shared skills so `~/.agents/skills` stays isolated.
- `tests/__init__.py` puts `a0lite/` on the import path, so the tests import `core` and `extensions` as A0 Lite does; they are therefore run from the repository with `-t .`.
- Tests that register extensions clear `core.extensions._before`, `_after` and `_wrap` afterwards; tests that call `load()` restore `sys.modules` and run in a temporary home. A test that uses a project's `.a0lite` or `AGENTS.md` trusts the folder first, with `core.paths.set_trust`. The global config of a test is `paths.personal()` in its temporary home. Every test starts as a process that has read no config (`core.config.layers` is `None`); one that writes a `config.json` by hand after the config was read sets it to `None` again, as a restart.

## Verification

- `uv run python -m unittest discover -t . tests`, from the repository
- Python: `uv run python -m unittest discover -t . tests`
- Managed Rust Harness profiles: `cargo-fmt`, `cargo-test`, and `cargo-clippy`.

## Child DOX Index

- [benchmarks/AGENTS.md](benchmarks/AGENTS.md) owns the README comparison, fixtures, Docker runs and measurements. Contract tests stay here.
