# Conventions

## Names and boundaries

- Product: Caffeine-cli. Cargo package: `caffeine-cli`; executable: `caffeine`; Rust library: `caffeine_cli`.
- Rust modules use `snake_case.rs`; Cargo packages use kebab-case.
- Keep ownership in the narrowest module: config, path resolution, provider transport, agent state, process tools, persistence, plugins, and protocol adapters each own their contract.
- CLI, API, MCP and ACP are adapters over one runtime. Keep protocol stdout pure; diagnostics go to stderr or the structured log sink.
- The Python package/module name `a0lite` exists only for the reference implementation and its tests.

## Change workflow

- Read root and nearest child `AGENTS.md`; then consult [Project structure](PROJECT_STRUCTURE.md), [AI workflow](AI_WORKFLOW.md), and [Quality plan](QUALITY_PLAN.md).
- Port one observable contract at a time. Keep isolated Python/Rust differential fixtures next to the process boundary.
- For cross-language slices, use [Rust Anything](https://github.com/erkamyaman/rust-anything)'s record/diff/gate workflow as an optional developer aid: compare recorded outputs, errors and side effects against Rust, then report unmatched cases. Keep it out of the shipped runtime. Record only synthetic or redacted inputs; do not use its live front-door forwarding as a substitute for a completed native path.
- Measure before optimizing. Record compiler/toolchain, target, command, input, warm/cold state, repetitions, p50/p95, RSS, binary size and linked libraries.
- Rust release target: at least 10x faster local dispatch/routing/serialization where measurable, while preserving task success and reliability. Do not attribute remote inference wait to local code.
- Add a dependency only for a concrete runtime need; pin it in `Cargo.lock`, audit its features and measure release size/runtime linkage.
- Preserve provider prompts during the first parity pass. Prompt optimization requires same-task quality and token tests.

## Tests and docs

- Python contract suite: `uv run python -m unittest discover -t . tests`.
- Rust format, tests and Clippy: managed Harness profiles `a0lite-rust-fmt`, `a0lite-rust-tests`, and `a0lite-rust-clippy`; release build profile `cargo-build-release`.
- A test must isolate `HOME`, `CAFFEINE_HOME` and all temp files; never use the installed A0 Lite home.
- Update the owning `AGENTS.md`, docs map and acceptance plan whenever a stable contract changes. Keep implementation status explicit: implemented, partial, planned, deferred or blocked.
- GitHub releases use `v<semver>.<commit-hash>`; Cargo versions remain valid three-part SemVer.
