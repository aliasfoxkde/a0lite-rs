# Contributing

Caffeine-cli is developed in the open. Changes should stay small, measured and easy for a new agent to verify.

## Start with the contract

1. Read the root and nearest child `AGENTS.md` files before editing.
2. Read the owning Python reference source and tests for behavior being ported.
3. Check [the quality plan](docs/QUALITY_PLAN.md) and [upstream audit](docs/UPSTREAM_AUDIT.md) for existing gates and known work.
4. Keep Python and Rust state isolated. Never use the installed A0 Lite home as a test fixture.

## Implement a parity slice

- Add a Python/Rust differential fixture before marking behavior complete.
- Compare outputs, errors, exit status, persisted files, protocols and cleanup—not only successful return values.
- Keep prompts and model inputs byte-for-byte stable for the first port.
- Add dependencies only for a concrete need. Keep them locked and measure artifact size and runtime linkage.
- Keep credentials out of source, logs, issues and test output.
- Keep provider/network calls out of deterministic unit tests; use local stubs, then separately qualify a live route.

## Verify

```sh
uv run python -m unittest discover -t . tests
```

Use backend-fixed Harness profiles `cargo-fmt`, `cargo-test` and `cargo-clippy` for Rust. Run `actionlint` for workflow changes. Do not report a platform, provider, performance or parity claim without its target-specific evidence.

## Review and releases

PRs should name the source contract, behavior changed, tests and any remaining limits. Rust release tags use `v<semver>.<commit-hash>`; see [Platforms and releases](https://github.com/aliasfoxkde/caffeine-cli/wiki/Platforms-and-Releases). The original A0 Lite Python code is retained as a reference and remains attributed under its included license.
