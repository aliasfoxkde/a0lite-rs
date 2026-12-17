# GitHub automation

## Purpose

Own Caffeine-cli CI and tagged Linux x86_64 prereleases under `.github/workflows/`.

## Local Contracts

- Keep CI read-only, with explicit minimal token permissions and immutable action references.
- Keep CI read-only. The tag release job alone may write release artifacts.
- Do not restore the inherited A0 Lite/PyPI release workflow. Rust binary releases are GitHub prereleases until parity and platform gates pass.
- Tags are `v<crate-semver>.<full-commit-hash>` and the workflow verifies the tag matches the checked-out source.
- Run the workflow checks locally or through the managed Harness before changing required checks.

## Work Guidance


## Verification

- `actionlint .github/workflows/*.yml` when `actionlint` is installed.
- Run the commands represented by changed jobs locally or through the managed Harness.

## Child DOX Index

None.
