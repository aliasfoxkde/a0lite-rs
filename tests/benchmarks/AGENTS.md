# Benchmarks

## Purpose

Reproduce the README comparison in disposable Docker containers. Live runs are opt-in and separate from unit tests.

## Ownership

This directory owns task fixtures, graders, Docker images, token and RAM measurements, installation and source comparisons, runtime measurements, and [report](REPORT.md).

## Local Contracts

- Compare both agents on identical tasks and models. Keep their native prompts and tools.
- Count first-request system text, default skill listings and tool definitions with the same tokenizer. Keep this separate from provider-reported task usage.
- Measure full installs in the `installed` Docker stage, including shipped assets, dependencies, runtimes and package managers. Keep the release file list in `Dockerfile.dockerignore` current.
- Count A0 Lite's `@extensible` functions and Pi's named `ExtensionAPI.on` events separately.
- Keep credentials, raw runs and screenshots outside the repository. Never put credentials into build contexts, images or command arguments.
- Score one completed run per agent, task and model. Keep incorrect answers. Only fill missing records or runs without usage. Keep the originals outside the checkout and explain the selection method.
- Measure RAM in fresh installs at the signed-in prompt, during the same task and after it. Keep the full process tree and sampling window consistent.
- Use `runtime.py` for paired one-shot latency and sampled process-tree RSS. Run identical arguments, working directory, rounds, and sampling interval; alternate which implementation runs first. Keep raw JSON outside the checkout. The sampler filters secret-bearing environment variables and records output hashes, not output text.
- Record the sampling interval with RSS results; short-lived peaks between samples can be missed. Process-tree RSS sums shared pages and is not PSS.

## Work Guidance

Use the report's commands from the repository root. Update the report and README together when the task comparison results change. Keep Rust port smoke comparisons in the report until representative agent tasks pass parity. Show peak RAM and rounded token savings in the README. Keep the full measurements in the report.

## Verification

Run `python3 tests/benchmarks/run.py validate` after building the task image. Check the complete run matrix with `summarize.py`. Use the report's offline `prompt.py` capture and installation commands to verify the README figures. For a Python startup baseline, run `python3 tests/benchmarks/runtime.py --reference-command '["python3","-B","-m","a0lite","help"]' --rounds 11 --output /var/tmp/a0lite-python-runtime.json`; repeat with the Rust command after it supports the same path. The separate `idle.py` run checks startup and the expected task answer before reporting RAM.
