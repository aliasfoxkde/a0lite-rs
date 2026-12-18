# Launchers

## Purpose

Own small command wrappers installed beside the native Caffeine binary.

## Ownership

- `caffeine-amortyx` sets an isolated native state home and preselects the Amortyx provider/model. It does not load credentials or hand execution to Python.
- `a0lite-amortyx` is the retained Python reference launcher; its implementation and credential behavior remain documented under `.a0lite/AGENTS.md`.

## Local Contracts

- Keep wrappers thin; provider transport and credential resolution belong to the runtime.
- Do not source credential files or print secrets from the native wrapper.
- The wrapper must remain thin and must not read, source, print, or copy provider credentials. Native credential resolution stays in the Rust provider module.

## Work Guidance


## Verification

- Run `sh -n bin/caffeine-amortyx`.
- With `caffeine` on `PATH`, verify `caffeine-amortyx --version` and `caffeine-amortyx pipe --check`.

## Child DOX Index

None.
