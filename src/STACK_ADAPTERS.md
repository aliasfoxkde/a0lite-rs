# Stack Adapter Design

These are proposed adapter boundaries. The Rust prototype does not yet define or implement `ModelProvider`, `DecisionProvider`, or the shared agent runtime described below.

Keep decision support and language generation as separate, optional interfaces when those runtime contracts are implemented.

## OpenCodifier

- Implement an optional `DecisionProvider` for OpenCodifier's typed `/v1/decide` API. It handles structured routing, classification, and bounded choice questions; it does not replace chat completions.
- Check `/v1/healthz` and `/v1/capabilities` at startup or first use. Validate the negotiated schema/version before sending requests.
- Accept only schema-valid responses. Preserve decision trace and metrics in structured logs, but do not expose hidden reasoning. `verify` and `abstain` return control to the normal model or user-confirmation path; they never trigger an irreversible action.
- Keep deterministic local rules first when they are cheaper and equally reliable. Measure latency, cache hit rate, accept/verify/abstain rates, and task accuracy against the same fixtures before enabling a route by default.

## Amortyx

- Use the configured OpenAI-compatible chat-completions endpoint through the normal `ModelProvider` interface. Preserve the selected provider, model, headers, timeouts, streaming, and error behavior.
- Do not hard-code machine addresses, tokens, or internal route names in the binary. Keep endpoints in config and secrets in the secret store.
- Treat local availability and advertised models as runtime facts: probe health or models before reporting a route as ready. Fall back only according to the user's configured policy.

## Shared runtime

Front ends depend on `ModelProvider` and `DecisionProvider` traits, not network clients. CLI, ACP, local GUI clients, and a future authenticated remote frontend share one agent/request/event layer. A remote listener is off by default; enabling one requires authenticated transport and explicit session authorization.
