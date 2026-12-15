# Provider sandbox adapters (Phase 7 PR8)

**Status:** pure `kokonut-workflow::provider_sandbox` + deterministic transport
double + tests. **No live provider, network, arbitrary URL/headers/credential,
secret, production, or external effect.** Live provider requires separate
owner-selected adapter + credential store + reconciliation + human approval.

## Contract

- `ProviderRequestSpec` `HttpMethod` `Get`/`Post`, relative path, bounded
  unique header names, body digest. Rejects `://`, `..`, query, fragment,
  duplicate headers, malformed digest. **No URL fetch, no header values, no
  credential.**
- `SandboxResponse` `http_status`, `body_digest`, `ProviderResponse`. Verifies
  status range + body digest against request spec + response identity.
- `ProviderRetryDecision` `Retry`, `NoRetry`, `Human` from delivery state:
  `Confirmed` no retry; `RetryableFailure` retry; all other states human.
- `SandboxProviderTransport` trait + `DeterministicSandbox`. Produces
  `sandbox://` external references, no network. Deterministic outcomes:
  confirmed, retryable, permanent, poison, requires-human, unknown.
- Existing `ProviderAllowlist`, `ProviderRequest`, `ProviderResponse`,
  `AdapterDeliveryState`, `ReconciliationResult`, `HumanDisposition` from
  Phase 6 provider adapter. Credential + source + allowlist + payload bounds.

## Tests

- Path/URL/query/fragment/traversal/header/digest rejection.
- Sandbox outcomes + response verification + retry decisions.
- `cargo test -p kokonut-workflow`; Clippy; fmt; secrets + diff.

## Live provider gate

Owner must select provider + endpoint + credential store + sandbox + data
processing/jurisdiction + reconciliation + human disposition + budget +
incident + security review. No live adapter is present. No arbitrary HTTP,
canister, JSON-RPC, provider, tool, code, or credential execution.

## Links

- [Phase 7 plan](phase-7-plan.md)
- [Provider canister](provider-canister.md)
- [Provider boundary measurement](provider-boundary-measurement.md)
- [Phase 6 provider adapters](../../../rust/crates/kokonut-workflow/src/provider.rs)
