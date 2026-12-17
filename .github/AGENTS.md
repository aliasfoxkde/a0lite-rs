# GitHub automation

## Purpose

Own CI and future Caffeine-cli release workflows under `.github/workflows/`.

## Local Contracts

- Keep CI read-only, with explicit minimal token permissions and immutable action references.
- Keep publishing limited to the release workflow and its trusted publishing environment.
- Do not restore the inherited A0 Lite/PyPI release workflow. Caffeine release automation stays absent until Rust release artifacts and platform gates exist.
- Run the workflow checks locally or through the managed Harness before changing required checks.

## Work Guidance


## Verification

- `actionlint .github/workflows/*.yml` when `actionlint` is installed.
- Run the commands represented by changed jobs locally or through the managed Harness.

## Child DOX Index

None.
