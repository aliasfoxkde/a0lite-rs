# Launchers

## Purpose

Own small command wrappers installed beside the native Caffeine binary.

## Ownership

- `caffeine-amortyx` sets an isolated native state home and preselects the Amortyx provider/model in launch config.
- `a0lite-amortyx` is the retained Python reference launcher; its implementation and credential behavior remain documented under `.a0lite/AGENTS.md`.

## Local Contracts

- Keep wrappers thin; provider transport and credential resolution belong to the runtime.
- Do not source credential files or print secrets from the native wrapper.
- The Amortyx wrapper does not imply provider support until Rust sends and validates requests.

## Work Guidance


## Verification

- Run `sh -n bin/caffeine-amortyx`.
- With `caffeine` on `PATH`, verify `caffeine-amortyx --version` and `caffeine-amortyx pipe --check`.

## Child DOX Index

None.
