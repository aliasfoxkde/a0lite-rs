# Agent workflow

Use this checklist for every code change:

1. **Orient:** read `AGENTS.md`, the nearest child contract, [Project structure](PROJECT_STRUCTURE.md), and this file. Confirm branch and `git status`; preserve existing user changes.
2. **Trace:** find the owning Python reference function and its tests. Check the upstream audit for newer fixes. Separate required AI/runtime behavior from optional human-only behavior.
3. **Specify:** state inputs, outputs, errors, side effects, resource limits and security boundary. Add the parity fixture before calling behavior complete.
4. **Implement:** make the smallest change in the owning Rust module. Keep protocol/CLI adapters thin. Avoid ambient state and unbounded buffers.
5. **Verify:** use backend-fixed Harness profiles `a0lite-rust-fmt`, `a0lite-rust-tests`, and `a0lite-rust-clippy` for Rust, plus `cargo-build-release` for a release build. Run Python tests for oracle regressions. Use isolated homes and local provider stubs. Run live provider checks only when they are explicitly part of the integration claim.
6. **Measure:** benchmark the same operation and task on Python and Rust. Separate cold start, ready time, local orchestration, provider wait, memory, tokens and task success.
7. **Document:** update the owning `AGENTS.md`, project docs and [quality plan](QUALITY_PLAN.md). Record upstream decisions in [the audit](UPSTREAM_AUDIT.md).
8. **Close:** inspect the complete diff, check for secrets, verify generated outputs and report exact checks plus limitations. Commit or publish only when requested by the task.

## Status words

- **Implemented:** runtime path exists and has direct tests.
- **Partial:** a library primitive or one success path exists; integration/parity remains.
- **Planned:** design is documented but code is absent.
- **Deferred:** considered and intentionally scheduled later.
- **Blocked:** exact external dependency or permission is missing; include evidence and workaround.

Do not infer completion from a struct, manifest parser, health check, mock provider, compile-only target or passing unit test when the user-visible path has not been exercised.
