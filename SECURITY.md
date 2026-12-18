# Security policy

## Supported versions

Security fixes are made against the latest release and `main`. Older prototype releases may contain known defects; update to the newest release before reporting a vulnerability.

## Report a vulnerability

Use [GitHub's private vulnerability reporting](https://github.com/aliasfoxkde/caffeine-cli/security/advisories/new). Do not report vulnerabilities in public issues, discussions, pull requests, or chat logs. Private reporting is enabled for this repository.

Include the affected release or commit, platform, impact, and a minimal reproduction. Redact API keys, personal data, prompts, and provider responses. If the report includes a proof of concept, make it non-destructive and avoid third-party systems.

Maintainers will acknowledge reports within five business days and coordinate severity, a fix, and disclosure timing with the reporter. There is no bug bounty. Do not publish details until a fix or agreed disclosure date is available.

## Scope

Reports are in scope when they affect Caffeine-cli source, its release artifacts or workflows, or a security boundary documented by the project. The Python A0 Lite compatibility runtime is in scope when the Caffeine wrapper or this repository's changes introduce the issue. Vulnerabilities in user projects, configured providers, Amortyx/OpenCodifier services, and unrelated upstream A0 Lite code should be reported to their maintainers.

See [the security model](docs/SECURITY_MODEL.md) for current boundaries and known limitations.
