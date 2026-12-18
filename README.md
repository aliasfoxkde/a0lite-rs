# Caffeine-cli

Caffeine-cli is a Rust agent runtime in development. The retained Python A0 Lite source is its behavior reference, not the product runtime.

## Current release

The [official release page](https://github.com/aliasfoxkde/caffeine-cli/releases) contains Linux x86_64 prototype releases. Download `caffeine-linux-x86_64` and `SHA256SUMS` from the newest `v0.1.0.<commit-hash>` release. Verify that binary with `grep 'caffeine-linux-x86_64$' SHA256SUMS | sha256sum --check -` before installing it. Native Rust paths include `caffeine --version`, bounded help, launch validation, `caffeine models [--json]` for configured OpenAI-compatible providers, one-shot `caffeine ask [--jsonl] <text>`, and `caffeine pipe --check`. `ask` streams one response and does not run tools or save chat history. Bare `caffeine` starts the installed `a0lite` compatibility runtime in an isolated chat; commands not yet ported to Rust are forwarded to that runtime. The compatibility path requires A0 Lite to be installed and still uses its configuration and chat store. It keeps the CLI usable during the port, but is not Rust feature parity.

Verify the downloaded assets and install both commands on `PATH`:

```sh
grep 'caffeine-linux-x86_64$' SHA256SUMS | sha256sum --check -
install -m 0755 caffeine-linux-x86_64 ~/.local/bin/caffeine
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

Run Rust format, tests, Clippy, and release builds through the backend-fixed Harness profiles `cargo-fmt`, `cargo-test`, `cargo-clippy`, and `cargo-build-release`. The tagged release workflow stages a draft with Linux x86_64 binary and `.deb`, Windows x86_64, macOS Intel, macOS Apple Silicon, and checksums after all builds succeed. Review the draft, enable immutable releases, then publish it. Published immutable releases still contain the legacy `caffeine-amortyx` asset; new releases omit it.

## Measured smoke path

On Linux x86_64, the current release's `pipe --check` matched Python stdout, stderr and exit status across 11 interleaved runs. Rust measured 2.062 ms median / 2.682 ms p95 and 364 KiB median sampled RSS; Python measured 159.286 ms / 168.809 ms and 29,616 KiB. This is a process-start health check, not an agent-turn or task-quality result. The 5 ms sampler can miss short-lived peaks. See [full measurements](tests/benchmarks/REPORT.md).

## Project map

- [Quality plan](docs/QUALITY_PLAN.md) — implementation status and parity gates.
- [AI workflow](docs/AI_WORKFLOW.md) — repository workflow for agents.
- [Architecture and stack adapters](src/STACK_ADAPTERS.md) — Amortyx, OpenCodifier, and `llm.asm`.
- [Plugin safety contract](src/PLUGIN_CONTRACT.md) — extension trust and isolation.
- [Upstream audit](docs/UPSTREAM_AUDIT.md) — fixes to translate from the original A0 Lite source.
- [Security policy](SECURITY.md) — private vulnerability reporting and supported versions.
- [Security model](docs/SECURITY_MODEL.md) — current runtime, extension, secret, CI and release boundaries.
- [Wiki](https://github.com/aliasfoxkde/caffeine-cli/wiki) — usage and operations reference.
