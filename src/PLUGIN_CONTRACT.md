# Rust Plugin Design Contract

This file describes the proposed Rust plugin boundary. It is not an implemented runtime contract.

## Implemented today

- Parse bounded legacy and version 1 JSON manifests, reject unknown capabilities, and preserve unknown fields under `_extras`.
- Discover plugin manifests under trusted roots, reject symlinked entries, apply nearest-root precedence and boolean enable switches.
- Do not execute plugins, grant capabilities, install packages, verify source hashes, or create worker processes.

The sections below are design requirements for future implementation. Keep this status section current as each piece is delivered.

## Package

Each plugin has a versioned `plugin.json` with an immutable source revision, content hash, compatibility range, configuration schema, prompt/format rules, commands, and requested capabilities. Unknown fields survive read/write under `_extras`. Config and formatting rules are data: no expression evaluation, shell interpolation, or arbitrary templates. Bound rule count, input size, regex work, and output size.

The Rust parser accepts legacy A0 Lite metadata while native loading is phased in. Manifests are limited to 1 MiB, 64 requested capabilities, and 256 formatting rules or commands. Version 1 manifests validate the plugin name and version; unknown capabilities fail closed. Unknown metadata is retained under `_extras` for migration and round trips.

Native discovery takes already trusted config roots in closest-first order. It reads direct `plugins/<author>/<repo>/plugin.json` files as data, rejects symlinked plugin folders and manifests, and chooses the closest folder even when its manifest is invalid. A boolean config switch overrides the manifest's `disabled` flag. Discovery never grants capabilities or runs plugin code.

## Execution

- Declarative plugins run inside the host's reviewed rule engine.
- Code plugins use a versioned JSONL worker protocol over stdin/stdout. Each message has a request ID, method, bounded payload, and schema version. Diagnostics go to stderr.
- Workers receive no inherited secrets, ambient network, or project write access. The host brokers explicit capabilities. Deny by default; grants live in host config, separate from downloaded plugin files.
- Run each worker in its own restricted process with a private working directory, minimal environment, read-only plugin files, message and output limits, deadline, and restart policy. If the platform cannot enforce the requested isolation, refuse the worker.
- A worker crash, timeout, malformed response, or protocol mismatch disables that worker for the current process and emits a bounded structured event.

## Install and trust

- Resolve Git sources to an immutable commit and record the tree hash; never install a moving branch or silently update a dependency.
- Inspect the manifest, requested capabilities, source, and dependency revisions before installation. Scan the exact pinned tree. The user approves each install and capability grant.
- A hash change revokes the prior approval. Signatures add provenance when available; a signature does not grant capabilities.
- Project-local plugins require project trust and cannot grant themselves user-level permissions.

## Python migration

`plugins convert <path>` parses legacy Python without importing or executing it. It converts supported metadata, schemas, and formatting rules, then writes a conversion report listing every hook or behavior that needs review. Unsupported hooks are not guessed or silently dropped. A legacy Python worker is an explicit temporary adapter: require a separate trust decision and the same process isolation and capability broker as other code plugins.

## Compatibility

Protocol versions are negotiated at startup. Minor versions may add optional fields; unknown fields are preserved. Breaking changes require a new major protocol version and a migration tool. The runtime loads the enabled plugin set once per process; changes take effect after restart.
