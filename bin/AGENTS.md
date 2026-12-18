# Launchers

## Purpose

Own small command wrappers installed beside the native Caffeine binary.

## Ownership

- `caffeine-amortyx` sets an isolated native state home, preselects the Amortyx provider/model, and marks compatibility handoff so the credential-aware `a0lite-amortyx` launcher is used.
- `a0lite-amortyx` is the retained Python reference launcher; its implementation and credential behavior remain documented under `.a0lite/AGENTS.md`.

## Local Contracts

- Keep wrappers thin; provider transport and credential resolution belong to the runtime.
- Do not source credential files or print secrets from the native wrapper.
- Rust-native provider support remains incomplete. The compatibility wrapper uses the installed `a0lite-amortyx` launcher, which owns legacy credential loading; Caffeine must not read or source those credentials itself.

## Work Guidance


## Verification

- Run `sh -n bin/caffeine-amortyx`.
- With `caffeine` on `PATH`, verify `caffeine-amortyx --version` and `caffeine-amortyx pipe --check`.

## Child DOX Index

None.
