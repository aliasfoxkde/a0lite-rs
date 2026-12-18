# Caffeine-cli

Caffeine-cli is a Rust agent runtime in development. The retained Python A0 Lite source is its behavior reference, not the product runtime.

## Current release

The [official Linux x86_64 release](https://github.com/aliasfoxkde/caffeine-cli/releases) is an early prototype for evaluation. Download `caffeine-linux-x86_64`, `caffeine-amortyx`, and `SHA256SUMS` from the newest `v0.1.0.<commit-hash>` release. Native Rust paths include `caffeine --version`, `caffeine help [--json]`, launch validation, `caffeine models [--json]` for configured OpenAI-compatible providers, and `caffeine pipe --check`. Bare `caffeine` starts the installed `a0lite` compatibility runtime in an isolated chat; commands not yet ported to Rust are forwarded to that runtime. The compatibility path requires A0 Lite to be installed and still uses its configuration and chat store. It keeps the CLI usable during the port, but is not Rust feature parity.

Verify the downloaded assets and install both commands on `PATH`:

```sh
sha256sum --check SHA256SUMS
install -m 0755 caffeine-linux-x86_64 ~/.local/bin/caffeine
install -m 0755 caffeine-amortyx ~/.local/bin/caffeine-amortyx
caffeine --version
caffeine pipe --check
caffeine
```

Bare `caffeine` opens an interactive session through the installed A0 Lite compatibility runtime.

Native Rust state uses a separate `$HOME/.caffeine-cli` directory. `caffeine models` reads `$CAFFEINE_HOME/config/.a0lite/config.json` and its `.env`; process environment values take precedence. The Amortyx wrapper keeps agent work on the credential-aware `a0lite-amortyx` compatibility path until native credential handoff is implemented. Neither launcher replaces `a0lite` or `a0`.

## Build and verify

```sh
cargo build --release --locked
./target/release/caffeine --version
uv run python -m unittest discover -t . tests
```

Run Rust format, tests, Clippy, and release builds through the backend-fixed Harness profiles `cargo-fmt`, `cargo-test`, `cargo-clippy`, and `cargo-build-release`.

## Measured smoke path

On Linux x86_64, the current release's `pipe --check` matched Python stdout, stderr and exit status across 11 interleaved runs. Rust measured 2.062 ms median / 2.682 ms p95 and 364 KiB median sampled RSS; Python measured 159.286 ms / 168.809 ms and 29,616 KiB. This is a process-start health check, not an agent-turn or task-quality result. The 5 ms sampler can miss short-lived peaks. See [full measurements](tests/benchmarks/REPORT.md).

## Project map

- [Quality plan](docs/QUALITY_PLAN.md) — implementation status and parity gates.
- [AI workflow](docs/AI_WORKFLOW.md) — repository workflow for agents.
- [Architecture and stack adapters](src/STACK_ADAPTERS.md) — Amortyx, OpenCodifier, and `llm.asm`.
- [Plugin safety contract](src/PLUGIN_CONTRACT.md) — extension trust and isolation.
- [Upstream audit](docs/UPSTREAM_AUDIT.md) — fixes to translate from the original A0 Lite source.
- [Wiki](https://github.com/aliasfoxkde/caffeine-cli/wiki) — usage and operations reference.
