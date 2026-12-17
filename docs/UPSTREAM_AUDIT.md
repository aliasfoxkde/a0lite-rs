# A0 Lite reference audit

## Purpose

Keep useful fixes from the original A0 Lite source visible without reconnecting this repository to its fork network or copying Python behavior blindly. Translate applicable changes into Caffeine-cli Rust contracts. Defer features that do not improve AI operation, reliability, safety, or maintainability.

## Audit record

Checked 2026-12-17 against [`agent0ai/a0lite`](https://github.com/agent0ai/a0lite), main through commit [`601a7d3`](https://github.com/agent0ai/a0lite/commit/601a7d3), release 0.14.0. The Python snapshot in this repository is based on v0.13.0 at `9d77d6eb05fd9c4450f6717faa139e8dc074293f`. No persistent Git remote is configured for the original repository; compare the public source URL or fetch a one-time `FETCH_HEAD` for audits.

### Changes after the reference point

| Commit | Change | Decision |
|---|---|---|
| `0ba5490` | Normalize terminal tool session numbers and boolean-like flags. | Relevant reliability fix. Translate into typed Rust tool input validation and differential tests. [Issue #1](https://github.com/aliasfoxkde/caffeine-cli/issues/1). |
| `5690bbb` | Let plugins replace POSIX locks, keyboard, terminal shell and session backends. | Relevant to portability and modular runtime seams. Use backend traits; interactive keyboard remains optional for AI-first operation. [Issue #2](https://github.com/aliasfoxkde/caffeine-cli/issues/2). |
| `185623b` | Document browsing and publishing community plugins through an index. | Deferred. A public index is not required for useful AI operation and would add supply-chain surface. Revisit only with pinned-source review, capability approvals and a clear maintainer workflow. |
| `601a7d3` | Bump Python reference version to 0.14.0. | Keep the local Python oracle at its current commit until parity work schedules a deliberate reference refresh; Rust's package version is independent. |

The audit did not merge upstream code or alter the Python reference. After the runtime reaches parity, repeat this audit against the current original repository and update issues for fixes that remain applicable.

## Recurring audit checklist

1. Read upstream release notes and commit history since the recorded source commit.
2. Inspect diffs in core, extensions, plugins, prompts and tests; run focused Python tests when behavior is unclear.
3. Classify each change as port, simplify/drop with a reason, defer, or irrelevant.
4. Open or update a Caffeine-cli issue for applicable Rust work. Include the source commit, behavior, regression fixture and acceptance gate.
5. Never re-add a persistent `upstream` remote or merge upstream wholesale. Update the reference snapshot only as a reviewed, separately tested change.
