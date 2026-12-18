# Caffeine-cli Rust Runtime

## Purpose

Native Caffeine-cli runtime, developed alongside the retained Python A0 Lite behavioral reference.

## Ownership

- `lib.rs` exposes Rust runtime modules. The Cargo package is `caffeine-cli`, library crate `caffeine_cli`, executable `caffeine`.
- `cli.rs` owns launch argument parsing, session target selection and launch configuration.
- `commands.rs` owns the current bounded command catalog and human/JSON help, including native provider model discovery. Entries describe supported behavior only; a future trusted extension loader may add entries.
- `config.rs` owns nested JSON merge, bounded `.env` syntax parsing and variable resolution.
- `paths.rs` owns config-root resolution, project trust filtering and personal-root mapping.
- `plugins.rs` owns read-only plugin discovery, bounded manifest parsing, capability validation, and unknown-field preservation.
- `provider.rs` owns the OpenAI-compatible HTTP client contract: config decoding, resolved headers, model listing, streamed chat-completion events, and typed retryability.
- `agent.rs` owns trusted prompt assembly, bounded provider/tool turn orchestration, tool-call decoding, and structured turn events.
- `terminal.rs` owns the opt-in local shell process boundary, fixed cwd, process-group timeout, and bounded stdout/stderr capture.
- `main.rs` owns native command dispatch, capability reporting and stable CLI/JSONL error codes. It never launches the Python reference.
- `Cargo.toml` owns Rust dependencies and release profile.
- `PLUGIN_CONTRACT.md` owns the Rust plugin package, trust, isolation, and Python conversion contract.
- `STACK_ADAPTERS.md` owns the OpenCodifier, Amortyx, and frontend adapter boundaries.

## Local Contracts

- Keep the Python implementation in `a0lite/` as a reference oracle until each Rust behavior is verified. Inspect later reference fixes through the procedure in `docs/UPSTREAM_AUDIT.md`; do not merge the source wholesale.
- Add dependencies only for a concrete runtime need; lock them and verify the release artifact's runtime linkage.
- Preserve the CLI contract before changing user-visible behavior. Compare reference and Rust outputs with isolated state.
- Keep front ends transport-independent. CLI and ACP are clients of the same request/event model; remote access must be authenticated and deny capabilities by default.
- Use OpenCodifier only for typed decisions and preserve its verify/abstain outcomes; use Amortyx through the normal chat-completions provider contract.
- Third-party extensions use a versioned declarative manifest and, for code, a constrained worker process. Never load arbitrary native libraries into the agent process.
- Plugin approval is bound to an immutable source revision and content hash; requested capabilities are separately granted by the user and default to denied.
- Keep model prompts unchanged until task-quality and token measurements show a safe improvement.
- Keep local Python reference state and Caffeine-cli state separate; the native default home must never alias `~/.a0lite`.
- Bare `caffeine` returns `interactive_not_implemented`; unsupported commands return `unsupported_command`. Neither path launches Python. The retained Python executable is run explicitly as `a0lite` and is used as a test oracle.
- `CAFFEINE_HOME` overrides native state; otherwise it is `$HOME/.caffeine-cli`. Native commands do not read or inherit `A0LITE_HOME` as a state override.
- Startup loads trusted config roots once and overlays `--config` into the process snapshot. `.env` values remain in the snapshot and are never printed.
- The native `models` command overlays inherited process variables over merged `.env` values before resolving provider keys and headers; process environment precedence matches the Python reference. It lists only the configured chat-completions provider. Nonlocal session targets fail with `session_routing_not_implemented`.
- The native `ask` command sends a system and user message, streams text or compact JSONL events, keeps reasoning private, and reports cumulative provider usage. It applies configured per-model body fields. Local shell execution is disabled by default and requires explicit `ask --tools`; this grants the provider's `terminal` tool the current user's OS permissions in the current working directory. Each command has a 64 KiB input cap, 64 KiB stdout/stderr caps, a 120 second deadline, and process-tree termination on timeout. Tool rounds and calls are bounded. Chat history, interactive sessions, and cancellation are not implemented. JSONL failures are explicit error events with stable codes and retryability; provider retries are not automatic because a stream may already have emitted partial output.
- `status [--json]` reports implemented and unavailable capabilities without probing the network or exposing configuration values.
- The provider client is blocking and must run off an async executor. It reuses one pooled HTTP client, performs no automatic retries, caps error bodies at 500 bytes and model bodies/SSE lines at 8 MiB, and redacts configured secrets from provider error text.
- AI/automation adapters use bounded machine-readable events and the shared runtime; do not add unbounded transcript dumps to default responses.
- Gate platform claims on the actual capability matrix. Mobile/WASM clients do not claim local shell parity.

## Work Guidance

Build in parity slices: launch/config, commands and agent loop, tools, persisted chats, session/ACP transports, then plugin migration. Record/replay the Python oracle against Rust fixtures; never use runtime fallback to mask a missing port.

## Verification

- `cargo fmt --all -- --check`
- `cargo test --workspace --locked`
- `cargo clippy --workspace --all-targets --all-features --locked -- -D warnings`

## Child DOX Index

None. `PLUGIN_CONTRACT.md` is a file-level contract owned here.
