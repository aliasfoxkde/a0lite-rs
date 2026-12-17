# Quality audit and delivery plan

Audit baseline: 2026-12-17. Repository: `a0lite-rs`, branch `codex/rust-parity`.

## Current assessment

- Python is the behavioral reference. Rust is a small comparison prototype: current command paths are version/help, launch validation, and pipe health; it is not yet an agent runtime.
- Existing Python contract tests and Rust tests are present, but there is no pull request CI workflow. Release automation is separate and runs on `main`.
- Root guidance names Harness profiles `a0lite-python-tests`, `a0lite-rust-tests`, `a0lite-rust-fmt`, and `a0lite-rust-clippy`; current managed profile discovery did not find those names. GitForge’s local check reached a host admission block for Cargo commands, and its hosted pipeline listing returned 401. Aegis direct scan also requires managed admission. These are infrastructure gaps, not successful validations.
- Rust parity tests currently cover launch argument handling and pipe health. Agent turns, model requests, cancellation, config hierarchy, plugin execution, persistence, ACP, and interactive terminal behavior do not have native end-to-end parity coverage because those runtime paths are not implemented.
- No browser frontend is in scope. WCAG 2.1 AAA conformance is therefore not applicable as a conformance claim. Terminal accessibility still needs explicit keyboard, screen-reader, contrast, resize, and reduced-color review. WCAG 2.1 AAA includes keyboard-without-exception and enhanced contrast criteria.
- A Python terminal startup race was reproduced and fixed: a startup timeout could mark a shell ready and lose the first command. Startup now has a separate 10 second deadline, reports when a command was not run, and leaves the shell available for startup retry.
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
- [ ] Capture a stable Python line/branch coverage baseline and identify untested contracts without counting generated or temporary fixtures.
- [ ] Run the existing full Python and Rust checks after fixes; record toolchain versions and exact results.

### Phase 1 — Fix current defects and close local quality gaps

- [x] Keep a shell uninitialized until its first prompt is observed.
- [x] Add an independent startup wait deadline and clear command-not-issued feedback.
- [x] Add deterministic regression coverage and update the terminal contract.
- [ ] Run the complete Python suite repeatedly to determine whether any timing-sensitive tests remain flaky.
- [ ] Review current Rust modules and manifests for correctness, parser boundaries, error handling, and claims that exceed implementation.
- [ ] Identify stale or ambiguous README, benchmark, plugin-contract, and adapter claims; update docs to distinguish current behavior from proposals.
- [ ] Run formatting, lint, and dependency hygiene checks; fix confirmed findings and document intentionally unsupported tools.

### Phase 2 — Make verification reproducible locally and in CI

- [ ] Add pull request and main-branch CI for Python supported versions, Rust formatting, locked tests, locked Clippy with warnings denied, and Rust docs with broken links denied.
- [ ] Give workflows minimal explicit token permissions, concurrency cancellation where safe, bounded timeouts, caches keyed by lock files, and full-SHA-pinned third-party actions.
- [ ] Validate workflow syntax and security patterns locally; make release jobs depend on the appropriate checks without broadening release triggers.
- [ ] Reconcile documented Harness profile names with actual managed profile discovery. Add narrowly scoped profiles and tests in the global harness only where their contracts and output bounds are clear.
- [ ] Add or repair a GitForge pipeline definition and authenticate the local integration; validate the same checks through GitForge after managed admission permits them.
- [ ] Add an Aegis repository scan to managed admission with findings triaged by severity; do not bypass host policy to run it.
- [ ] Audit release workflow permissions, action pinning, tag/version checks, artifact provenance, and PyPI trusted publishing independently from PR CI.

### Phase 3 — Measure and ratchet coverage

- [ ] Establish separate line and branch coverage baselines for Python and Rust with generated code, fixtures, and irrelevant glue explicitly excluded.
- [ ] Build a behavior-to-test matrix for Python reference contracts and supported Rust parity slices.
- [ ] Add tests for high-risk untested error paths and state transitions before setting per-module thresholds.
- [ ] Set a 99% goal only for meaningful executable production code where the measurement is stable; do not pad coverage with trivial tests or claim docs coverage as a code metric.
- [ ] Define documentation coverage as a traceability matrix: each implemented command, config contract, plugin boundary, and lifecycle rule links to an owning doc and verification.
- [ ] Add coverage reporting and ratcheting to CI once the baseline is reproducible.

### Phase 4 — Rust parity and end-to-end confidence

- [ ] Agree on the smallest parity slice and its observable Python contract before implementation.
- [ ] Add differential fixtures comparing stdout, stderr, exit status, filesystem effects, and failure behavior under isolated HOME/A0LITE_HOME.
- [ ] Implement in order: launch/config, command dispatch, model request loop, terminal tool lifecycle, chat persistence, sessions/transports, then declarative plugin worker boundary.
- [ ] For every slice, add unit, differential, and process-level end-to-end tests, including interruption, restart, malformed input, and resource cleanup.
- [ ] Measure startup latency, peak RSS, binary size, and runtime linkage against the documented baseline; preserve reproducible benchmark commands and environment details.
- [ ] Keep Rust marked prototype until every supported path has a passing differential suite and operational docs.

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
- [Cargo continuous integration guide](https://doc.rust-lang.org/cargo/guide/continuous-integration.html): use locked builds for reproducibility, Clippy for linting, and treat warning policy/toolchain updates deliberately.
- [Cargo `--locked` documentation](https://doc.rust-lang.org/cargo/commands/cargo.html#manifest-options): fails if dependency resolution would alter the checked-in lockfile.
- [W3C WCAG 2.1 Recommendation](https://www.w3.org/TR/WCAG21/): AAA includes keyboard access without exceptions and enhanced contrast; conformance applies to web content, not a terminal CLI by itself.

