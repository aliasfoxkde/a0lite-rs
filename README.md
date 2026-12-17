# Caffeine-cli

Caffeine-cli is a Rust agent runtime in development. The retained Python A0 Lite source is its behavior reference, not the product runtime.

## Current release

The [official Linux x86_64 release](https://github.com/aliasfoxkde/caffeine-cli/releases) is an early prototype for evaluation. Download `caffeine-linux-x86_64`, `caffeine-amortyx`, and `SHA256SUMS` from the newest `v0.1.0.<commit-hash>` release. It supports `caffeine --version`, `caffeine help [--json]`, launch-option validation, and `caffeine pipe --check`. Agent turns, model requests, terminal tools, persistence, API/MCP, and plugin execution are not implemented yet. The release is official; feature parity is still in progress.

Verify the downloaded assets and install both commands on `PATH`:

```sh
sha256sum --check SHA256SUMS
install -m 0755 caffeine-linux-x86_64 ~/.local/bin/caffeine
install -m 0755 caffeine-amortyx ~/.local/bin/caffeine-amortyx
caffeine --version
caffeine pipe --check
```

The binary uses a separate `$HOME/.caffeine-cli` state directory. It does not replace `a0lite` or `a0`. `caffeine-amortyx` selects an Amortyx config and isolated state home; it cannot send provider requests until that runtime is implemented.

## Build and verify

```sh
cargo build --release --locked
./target/release/caffeine --version
uv run python -m unittest discover -t . tests
```

Run Rust format, tests, Clippy, and release builds through the backend-fixed Harness profiles `cargo-fmt`, `cargo-test`, `cargo-clippy`, and `cargo-build-release`.

## Measured smoke path

On Linux x86_64, `pipe --check` matched Python output across 11 interleaved runs. Rust measured 1.493 ms median / 1.974 ms p95 and 472 KiB sampled RSS; Python measured 124.170 ms / 136.927 ms and 27,920 KiB. This is a process-start health check, not an agent-turn or task-quality result. See [full measurements](tests/benchmarks/REPORT.md).

## Project map

- [Quality plan](docs/QUALITY_PLAN.md) — implementation status and parity gates.
- [AI workflow](docs/AI_WORKFLOW.md) — repository workflow for agents.
- [Architecture and stack adapters](src/STACK_ADAPTERS.md) — Amortyx, OpenCodifier, and `llm.asm`.
- [Plugin safety contract](src/PLUGIN_CONTRACT.md) — extension trust and isolation.
- [Upstream audit](docs/UPSTREAM_AUDIT.md) — fixes to translate from the original A0 Lite source.
- [Wiki](https://github.com/aliasfoxkde/caffeine-cli/wiki) — usage and operations reference.
