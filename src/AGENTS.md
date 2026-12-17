# Rust Runtime

## Purpose

Native implementation of A0 Lite, developed alongside the Python reference.

## Ownership

- `lib.rs` exposes Rust runtime modules.
- `cli.rs` owns launch argument parsing, session target selection and launch configuration.
- `config.rs` owns nested JSON merge, bounded `.env` syntax parsing and variable resolution.
- `paths.rs` owns config-root resolution, project trust filtering and personal-root mapping.
- `plugins.rs` owns read-only plugin discovery, bounded manifest parsing, capability validation, and unknown-field preservation.
- `main.rs` owns the native binary entry point and currently migrated one-shot commands.
- `Cargo.toml` owns Rust dependencies and release profile.
- `PLUGIN_CONTRACT.md` owns the Rust plugin package, trust, isolation, and Python conversion contract.
- `STACK_ADAPTERS.md` owns the OpenCodifier, Amortyx, and frontend adapter boundaries.

## Local Contracts

- Keep the Python implementation in `a0lite/` as the behavioral oracle until Rust parity is verified.
- Add dependencies only for a concrete runtime need; lock them and verify the release artifact's runtime linkage.
- Preserve the CLI contract before changing user-visible behavior. Compare reference and Rust outputs with isolated state.
- Keep front ends transport-independent. CLI and ACP are clients of the same request/event model; remote access must be authenticated and deny capabilities by default.
- Use OpenCodifier only for typed decisions and preserve its verify/abstain outcomes; use Amortyx through the normal chat-completions provider contract.
- Third-party extensions use a versioned declarative manifest and, for code, a constrained worker process. Never load arbitrary native libraries into the agent process.
- Plugin approval is bound to an immutable source revision and content hash; requested capabilities are separately granted by the user and default to denied.
- Keep model prompts unchanged until task-quality and token measurements show a safe improvement.

## Work Guidance

Build in parity slices: launch/config, commands and agent loop, tools, persisted chats, session/ACP transports, then plugin migration. Add differential fixtures before replacing each Python path.

## Verification

- `cargo fmt --all -- --check`
- `cargo test --workspace --locked`
- `cargo clippy --workspace --all-targets --all-features --locked -- -D warnings`

## Child DOX Index

None. `PLUGIN_CONTRACT.md` is a file-level contract owned here.
