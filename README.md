# Caffeine-cli

Caffeine-cli is an AI-first, local agent runtime under active Rust development. It is designed for compact machine control, reliable tool execution, dynamic policy routing, and deployment as a standalone binary. CLI, API, MCP, ACP and GUI clients will share one runtime and authorization path.

The Python A0 Lite source remains in this repository only as a behavioral reference during the rewrite. Caffeine-cli is a separate project and is not an official A0 Lite release.

> **Current status:** early prototype. The Rust executable supports version output, launch-option validation and `pipe --check`. Startup loads trusted config roots and applies process-local `--config` overrides, but no command consumes those settings yet. Provider requests, agent turns, terminal execution, chat persistence, general command dispatch, API/MCP servers and script plugins are not implemented. Linux x86_64 prereleases provide a test binary, not a feature-complete agent.

## Build and check

Install stable Rust and Cargo, then:

```sh
cargo build --release --locked
./target/release/caffeine --version
./target/release/caffeine pipe --check
```

Run the Python reference suite and Rust Harness checks:

```sh
uv run python -m unittest discover -t . tests
```

Rust format, tests and Clippy run through the managed backend-fixed Harness profiles `cargo-fmt`, `cargo-test` and `cargo-clippy`. See [AGENTS.md](AGENTS.md) for isolated development and verification instructions.

## Linux preview

GitHub prereleases attach a standalone Linux x86_64 binary and SHA-256 checksum. Install it as `caffeine`; it has a separate `$HOME/.caffeine-cli` state directory and does not replace `a0lite` or `a0`. `caffeine-amortyx` uses a separate state home for integration testing. The preview currently supports `--version`, launch validation and `pipe --check` only; provider routing is not implemented yet.

## Design goals

- One Rust runtime behind CLI, local API, MCP, ACP and GUI adapters.
- Headless-first requests and bounded JSON/JSONL events; human scrollback is optional.
- OpenAI-compatible providers, with Amortyx as an optional route and OpenCodifier as a typed decision engine.
- Dynamic, reviewed extensions that do not require recompiling Caffeine-cli.
- Least-privilege plugins, explicit capability grants, bounded resource use and safe failure behavior.
- Standalone release binaries for supported desktop/server targets. Mobile and browser clients connect to the authenticated service instead of claiming local shell access.
- Paired Python/Rust tests and benchmarks before parity claims.

These are goals, not current capabilities. Track progress and acceptance tests in the [quality plan](docs/QUALITY_PLAN.md).

## Performance

The current no-model `pipe --check` smoke comparison is 83× faster at median startup and uses 59× less sampled RSS in Rust. It does not establish agent-turn speed, task quality, or inference latency. The performance target is 10x faster local orchestration paths where measurable, with lower ready-time and memory use and unchanged task success. Remote model latency is reported separately. See [full measurements](tests/benchmarks/REPORT.md).

## Reference and provenance

The retained Python source is based on A0 Lite v0.13.0 and remains available for differential checks. Review relevant later fixes in [the upstream audit](docs/UPSTREAM_AUDIT.md); translate applicable changes instead of merging upstream wholesale. The reference source retains its original license and attribution in [LICENSE](LICENSE).

## Project documents

- [Wiki](https://github.com/aliasfoxkde/caffeine-cli/wiki)
- [Architecture and stack adapters](src/STACK_ADAPTERS.md)
- [Plugin safety contract](src/PLUGIN_CONTRACT.md)
- [Upstream audit](docs/UPSTREAM_AUDIT.md)
- [Quality plan](docs/QUALITY_PLAN.md)
- [Contributing and agent workflow](CONTRIBUTING.md)
