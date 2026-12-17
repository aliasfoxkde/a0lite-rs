# Quality audit and delivery plan

Audit baseline: 2026-12-17. Repository: `a0lite-rs`, branch `codex/rust-parity`.

## Current assessment

- Python is the behavioral reference. Rust is still a prototype: it supports `--version`, launch validation, and `pipe --check`; it is not yet an agent runtime and does not implement `/help`.
- Rust currently has read-only plugin manifest parsing and trusted-root discovery. This is not plugin execution: no worker starts, no capability is granted, and the discovery module is not yet wired into main startup.
- The isolated Python registry inventory contains 34 built-in/bundled command names, including aliases and option descriptions. It is recorded as the command-port source list; command dispatch in Rust remains unimplemented beyond `pipe --check`.
- The Rust smoke benchmark is limited to `pipe --check`: 31 interleaved runs had identical stdout, stderr, and exit status. Median time was 185.422 ms in Python and 1.668 ms in the release binary; sampled RSS medians were 27,820 KiB and 468 KiB at a 5 ms interval. These are process-start numbers for a no-model health command, not end-to-end agent evidence.
- The external CLI campaign is a separate baseline from the upstream A0 Lite report: its existing result ranks Python A0 Lite second, one point behind the leader, with about 2x lower end-to-end time and 15-20x fewer tokens than the comparison tools. Rust has not yet run a parity-level task campaign, so these results do not imply a Rust speedup.
- Existing Python contract tests and Rust tests are present. Pull request CI now runs those suites; release automation remains separate and is limited to `main`.
- Initial root guidance referenced nonexistent A0Lite-specific Harness profiles; it now names the available generic Rust profiles. GitForge’s local check reached a host admission block for Cargo commands, and its hosted pipeline listing returned 401. Aegis direct scan also requires managed admission. These are infrastructure gaps, not successful validations.
- Rust parity tests currently cover launch argument handling and pipe health. Agent turns, model requests, cancellation, config hierarchy, plugin execution, persistence, ACP, and interactive terminal behavior do not have native end-to-end parity coverage because those runtime paths are not implemented.
- No browser frontend is in scope. WCAG 2.1 AAA conformance is therefore not applicable as a conformance claim. Terminal accessibility still needs explicit keyboard, screen-reader, contrast, resize, and reduced-color review. WCAG 2.1 AAA includes keyboard-without-exception and enhanced contrast criteria.
- A Python terminal startup race was reproduced and fixed: a startup timeout could mark a shell ready and lose the first command. Startup now has a separate 10 second deadline, reports when a command was not run, and leaves the shell available for startup retry.
- Python verification passed all 100 tests on Python 3.12 and 3.13; a full coverage run also passed all 100 tests on Python 3.13. Scoped coverage (`a0lite/*`) is 80.95% line (3,931/4,681) and 70.93% branch (1,003/1,414); generated temporary extension sources required `--ignore-errors` during report generation and were excluded from the scoped report.
- CI was added for Python 3.12/3.13 and Rust stable format, test, Clippy, and rustdoc checks. `actionlint` passes. The pinned checkout and setup-uv SHAs were resolved from their upstream v6 tags on 2026-12-17. Release workflow action references are pinned and write permission is scoped to the release job.
- README and Rust plugin/adapter documents now label inherited Python marketing and proposed Rust contracts so current capabilities are not overstated.
- Managed generic Harness profiles `cargo-test`, `cargo-clippy`, and `cargo-fmt` pass for this checkout: 15 Rust unit tests and 3 Python/Rust differential tests pass, including config-root, merged JSON and `.env` precedence. The full Python suite passes 100 tests under the current `uv` interpreter; the recorded Python 3.12/3.13 CI baselines also pass. A release build passes. The GitForge CLI reports unauthenticated; the hosted pipeline list returned 401, so GitForge validation cannot complete from this machine state. GitForge local `check` also hit host command admission for Cargo. Aegis direct scanning is subject to managed admission, and no A0Lite-specific scan profile is currently registered.
- No prior Claude session transcript for this checkout was found in the local transcript search; Git history and current docs were used as the handoff baseline.
- No release or deployment is appropriate during this audit: this is an explicit parity prototype, the current branch is not `main`, and the Rust runtime is incomplete.

## Transparent task list

Status: `[x]` complete, `[~]` active, `[ ]` pending, `[!]` blocked, `[-]` not applicable.

### Phase 0 — Baseline and reproducibility

- [x] Confirm branch, clean starting tree, remote, and latest pushed checkpoint.
- [x] Read root and relevant child DOX contracts before edits.
- [x] Search for the previous Claude handoff; record that no checkout-specific transcript was available.
- [x] Reproduce the terminal startup race with a focused test before fixing it.
- [x] Record Python, Rust, CI, GitForge, Aegis, and accessibility audit findings here.
- [x] Capture a scoped Python line/branch coverage baseline and identify untested contracts without counting generated or temporary fixtures.
- [x] Run the full Python suite on Python 3.12 and 3.13 (100 tests each), plus a full coverage run; Rust test/Clippy jobs remain queued behind the host lease.

### Phase 1 — Fix current defects and close local quality gaps

- [x] Keep a shell uninitialized until its first prompt is observed.
- [x] Add an independent startup wait deadline and clear command-not-issued feedback.
- [x] Add deterministic regression coverage and update the terminal contract.
- [x] Run the complete Python suite repeatedly; both supported CI versions and the coverage run passed.
- [x] Review current Rust modules and manifests for correctness, parser bounds, root precedence, capability requests, and error handling.
- [x] Identify stale or ambiguous README, plugin-contract, and adapter claims; label implemented behavior separately from proposals.
- [x] Run formatting and lint through the generic managed Harness profiles; dependency hygiene beyond the locked release build remains pending.

### Phase 2 — Make verification reproducible locally and in CI

- [x] Add pull request and main-branch CI for Python 3.12/3.13, Rust formatting, locked tests, locked Clippy with warnings denied, and Rust docs with warnings denied.
- [x] Give workflows minimal explicit token permissions, concurrency cancellation where safe, bounded timeouts, and full-SHA-pinned third-party actions. Caches were omitted because this small crate has no measured cache need.
- [x] Validate workflow syntax with `actionlint`; release stays limited to a version increase pushed to `main`.
- [x] Reconcile documented Harness profile names with actual discovery: this checkout uses generic `cargo-fmt`, `cargo-test`, and `cargo-clippy` profiles; the previously documented A0Lite-specific profile names do not exist.
- [!] Add or repair a GitForge pipeline definition and validate it through the service. GitForge reports no authenticated token and hosted listing returned 401; do not invent or expose credentials.
- [!] Add an Aegis repository scan to managed admission with findings triaged by severity. Existing profiles are scoped to other projects and the direct scan was rejected by host admission.
- [x] Audit release workflow permissions, action pinning, version checks, and PyPI trusted publishing; workflow-wide write access was reduced to the release job. Artifact provenance remains pending.

### Phase 3 — Measure and ratchet coverage

- [x] Establish Python line and branch coverage baselines: 80.95%/70.93%, scoped to `a0lite/*`.
- [ ] Establish Rust coverage with an available managed instrumentation profile; the current Harness test, Clippy, and format profiles pass but do not report coverage.
- [ ] Build a behavior-to-test matrix for Python reference contracts and supported Rust parity slices.
- [ ] Add tests for high-risk untested error paths and state transitions before setting per-module thresholds.
- [ ] Set a 99% goal only for meaningful executable production code where the measurement is stable; do not pad coverage with trivial tests or claim docs coverage as a code metric.
- [ ] Define documentation coverage as a traceability matrix: each implemented command, config contract, plugin boundary, and lifecycle rule links to an owning doc and verification.
- [ ] Add coverage reporting and ratcheting to CI once the baseline is reproducible.

### Phase 4 — Rust parity and end-to-end confidence

- [x] Establish the first parity seam: launch argument validation and `pipe --check`, including exact output and exit status under isolated homes.
- [x] Add bounded, read-only plugin manifest parsing and nearest-root discovery tests. Keep this separate from executing plugins.
- [x] Capture a reproducible microbenchmark for the pipe health command. It is not a performance claim for agent turns.
- [~] Port the config and path layer. Implemented so far: injected root ordering, trust filtering, personal-root mapping, nested JSON merge, `.env` precedence, and `$NAME` resolution. The roots/config/environment differential fixture passes against Python. Still required: environment joining with process precedence, launch-only config layering, isolated-chat settings, config writes/forget semantics, and error/mode parity. Use `a0lite/core/AGENTS.md`, `a0lite/core/paths.py`, and `a0lite/core/config.py` as the source contract.
- [ ] Port boot and command dispatch: load the enabled feature set once, preserve command names/aliases/options and exit behavior, and match `/help` and unknown-command output. Keep command implementations out of the kernel.
- [ ] Port one OpenAI-compatible chat-completions provider and a single agent turn behind transport-independent `ModelProvider`, `DecisionProvider`, and event interfaces. Preserve the existing prompt byte-for-byte for the first parity run.
- [ ] Port the persistent terminal lifecycle: startup marker, command boundaries, streaming output, timeouts, interruption, cleanup, and bounded structured operational logs. Keep protocol stdout separate from diagnostics.
- [ ] Port chat history and lifecycle: message shape and `_extras`, atomic persistence, resume/clear/new, isolated settings, and restart behavior.
- [ ] Port session routing, the existing JSONL pipe contract, and ACP as adapters over the same request/event interface. Test one-chat-per-process, cancellation, restart, malformed frames, output limits, and socket cleanup.
- [ ] Finish native plugins after the runtime seam exists: declarative config/format rules first; then a versioned JSONL worker protocol, immutable source/tree identity, separate capability grants, resource limits, and an enforceable OS sandbox. Refuse code plugins when the platform cannot enforce isolation.
- [ ] Add a static Python-plugin converter that never imports or runs source. Emit a conversion report for every unsupported hook; allow a temporary Python sidecar only behind an explicit trust decision and the same sandbox.
- [ ] Keep CLI and ACP as the first frontends. Design a local GUI and any remote endpoint only on the stable request/event interface; remote access stays disabled until authenticated transport, session authorization, and capability checks pass.
- [ ] Add unit and differential tests per slice for stdout, stderr, exit status, provider requests, filesystem state, errors, interruption, restart, malformed input, and resource cleanup. Run the Python oracle and Rust candidate from isolated HOME/A0LITE_HOME.
- [ ] Before porting each hot path, measure Python startup, session-ready time, first model request, tool round trip, persistence, and end-to-end time. Use a stub backend for orchestration attribution, then the same live backend for user-visible latency.
- [ ] Add Rust to the shared CLI task campaign only after it passes the same task contract. Reuse its tasks, graders, meter, model, limits, and isolated workspaces. Pair and alternate Python/Rust runs; report first-ready, p50/p95 latency, requests, tokens, tool calls, score, and peak RSS. Keep solo latency separate from concurrent throughput.
- [ ] Test prompt shortening only after full task parity. Change one prompt rule at a time, compare token count and task success on the same fixtures/models, inspect transcripts for changed decisions, and reject any reduction that changes safety or task quality.
- [ ] Evaluate OpenCodifier as an optional structured `DecisionProvider`: schema negotiation, validation, latency, accuracy, cache hits, `verify`, and `abstain` all need fixture coverage. Evaluate Amortyx through the ordinary configured chat-completions provider, with health checks and the configured fallback policy.
- [ ] Decide whether to continue optimizing from measured end-to-end attribution. Target at least 20% lower median end-to-end time or 2× faster interactive readiness while preserving task success, tokens, reliability, and tool behavior. If orchestration is a small share of task time, optimize the measured bottleneck first.
- [ ] Keep Rust labeled prototype until every supported path has passing differential coverage, operational docs, and a successful shared CLI campaign.

#### Slice contracts and completion gates

| Slice | Python contract to port | Rust deliverable | Parity gate |
|---|---|---|---|
| Config and trust | `core.paths`, `core.config`, `extensions.session.launch`, config-root rules in root `AGENTS.md` | Injected `Paths` and immutable per-process `Settings`; no hidden reads from the caller's home | Compare roots, merged JSON, `.env`, variable expansion, trust filtering, launch overrides and isolated settings. Verify file contents and permissions after writes. |
| Boot and commands | `core.extensions.load`, `core.commands`, `core.kernel.run`, command registrations in extensions/plugins | One startup loader, command registry, aliases/options, and one dispatcher | Compare command inventory, help text, unknown-command diagnostics, stdout/stderr, exit code, plugin enablement and failure handling. |
| Agent and model | `extensions.agent`, `extensions.llm`, prompt files, provider plugin contracts | Transport-independent turn state, provider traits, streaming events, cancellation and bounded history | Against a local HTTP stub compare request JSON/headers, event order, tool-call decoding, usage counts, retry/error behavior and final transcript. Then compare identical real-provider tasks. |
| Terminal tools and logs | `extensions.tools`, `extensions.terminal`, `extensions.background`, `extensions.progress` | Persistent shell adapter, bounded tool results, structured event sink and human/JSONL renderers | Compare shell reuse, first-prompt readiness, command markers, stdout/stderr capture, timeout/interrupt, cleanup and output limits. Assert secrets and hidden reasoning never enter logs. |
| Chat state | `extensions.chat`, `extensions.compact`, `extensions.title`, JSONL record contracts | Atomic chat store, resume/new/clear, compaction and isolated config snapshots | Compare serialized messages, metadata, timestamps, errors and filesystem effects over create/write/restart/resume/clear cycles. |
| Sessions and transports | `extensions.session`, bundled `pipe` and `acp` plugins | Private session socket plus JSONL pipe and ACP adapters over the shared turn interface | Compare protocol frames, stdout purity, cancellation, one-chat-per-process, reconnect/restart, malformed frames, size limits and socket cleanup. |
| Native plugins | `core.plugins`, plugin manifests, `extensions.plugins`, Python extension hooks | Declarative config/format rules and isolated versioned JSONL workers; static conversion report for legacy Python | Test closest-root replacement, immutable revision/hash approvals, separate capability grants, sandbox refusal, worker time/memory/message limits, crash handling and conversion coverage. No plugin code runs in-process. |
| Frontends and stack adapters | CLI/ACP behavior; OpenCodifier and Amortyx contracts in `src/STACK_ADAPTERS.md` | CLI/ACP first, optional local GUI later; typed `DecisionProvider` and normal `ModelProvider` adapters | Verify request authorization and session isolation. OpenCodifier must validate schemas and preserve `verify`/`abstain`; Amortyx must use configured credentials, health state and fallback. Remote access remains disabled until authenticated. |

Every slice closes only when its Python source contract is listed, the Python oracle and Rust candidate use the same isolated fixture, unit and process-level tests pass through the shared Harness, and the owning `AGENTS.md` is current. Keep the Python command runnable through the parity period. Promote a command to supported only after its success and failure cases pass; remove the Python reference only after the whole supported matrix and task campaign pass.

#### Immediate next work package

1. Finish the config layer: immutable startup snapshot, process-environment precedence, launch-only `--config`, isolated-chat layer selection, save/forget, and atomic config/secret writes with matching permissions.
2. Extend the Python/Rust differential matrix to cover malformed JSON, missing files, empty and quoted `.env` values, invalid NUL bytes, inherited environment variables, precedence, and exact persisted file bytes/modes. Keep fixtures under temporary homes.
3. Add symlink, missing-root, root `/`, relative `A0LITE_HOME`, and path-with-spaces cases to the path matrix; verify the platform-specific trust behavior explicitly.
4. Run `cargo-fmt`, `cargo-test`, and `cargo-clippy` through backend-fixed Harness and the full Python suite; record job IDs and outputs before command-dispatch work.
5. Extend the 34-command registry inventory with one-shot exit/stdout/stderr contracts and enabled-plugin variants. Port the registry before command bodies; plugin-provided entries must come from only the trusted, enabled set.
6. Implement `/help`, aliases, unknown-command behavior, and normalization first; differential-test shell and session spellings, then port commands by dependency order and add each to the matrix.

### Phase 5 — Documentation, accessibility, and release readiness

- [ ] Review root/child DOX indexes and every user-facing setup, security, plugin, release, and developer workflow claim for consistency.
- [ ] Remove stale or duplicate material; give each durable domain a clear owning file and keep planned architecture visibly separate from shipped contracts.
- [ ] Check terminal operation without mouse interaction, with narrow/resized windows, high contrast/no color, and screen-reader-friendly output where supported.
- [ ] If a web frontend is added, scope WCAG 2.1 conformance and test all applicable A, AA, and AAA criteria; do not claim AAA for a terminal-only product.
- [ ] Release only after parity gates, CI, security review, docs, and maintainer checklist pass on the release branch; deployment is currently not applicable.

## Acceptance gates

1. Every checked-in verification command is available, documented, and passes locally or through the managed runner.
2. CI runs on pull requests with least privilege and immutable action references; release and package publishing remain gated to the release path.
3. No security-critical Aegis finding remains unresolved; all other findings have a linked fix or explicit rationale.
4. Every Rust supported path has a documented Python comparison contract and differential test before it is called parity.
5. Coverage reports are reproducible, scoped, and ratcheted; thresholds reflect meaningful code rather than generated or trivial paths.
6. All implemented commands, config, plugin boundaries, lifecycle rules, and recovery behavior have a current owning document and verification pointer.

## Research references

Checked 2026-12-17:

- [GitHub Actions secure use reference](https://docs.github.com/en/actions/reference/security/secure-use): full-length commit SHA is the immutable action reference; minimize workflow permissions and restrict untrusted contexts.
- [BurntSushi/ripgrep CI](https://raw.githubusercontent.com/BurntSushi/ripgrep/master/.github/workflows/ci.yml): explicit read-only workflow permissions and separate CI triggers.
- [Astral uv CI](https://raw.githubusercontent.com/astral-sh/uv/main/.github/workflows/ci.yml): explicit permissions and concurrency scoped to the workflow/ref.
- [Cargo continuous integration guide](https://doc.rust-lang.org/cargo/guide/continuous-integration.html): use locked builds for reproducibility, Clippy for linting, and treat warning policy/toolchain updates deliberately.
- [Cargo `--locked` documentation](https://doc.rust-lang.org/cargo/commands/cargo.html#manifest-options): fails if dependency resolution would alter the checked-in lockfile.
- [W3C WCAG 2.1 Recommendation](https://www.w3.org/TR/WCAG21/): AAA includes keyboard access without exceptions and enhanced contrast; conformance applies to web content, not a terminal CLI by itself.

