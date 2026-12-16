# Provider canister (Phase 7 Completion)

**Status:** separate `kokonut_provider` canister + core-delegated authorization +
owner-configurable provider configs, typed requests, deterministic sandbox
receipts, reconciliation, independent human disposition, idempotency, audit,
paging, upgrade tests, and Control Plane `/ops/providers` client workflow.
**No live provider, network call, arbitrary URL or headers, credential value,
external effect, or production claim.**

## Boundary and authority

- `kokonut_core` remains the identity/organization/membership authority.
  `configure_integration_canister(Provider, principal)` is controller-only;
  `integration_authorize(Provider, organization_id, location_id, principal)` is
  callable only by the configured provider canister. The closed `Provider`
  variant was appended to core `IntegrationDomain`; core's existing workflow
  outbox is unchanged.
- `kokonut_provider` stores the core principal in stable ID **0** and is
  configured with `provider_configure_core_canister`.
- Every protected read/write calls core as an inter-canister **update** and
  treats the role as point-in-time. Registered agents are rejected by core
  delegation.
- `ManageGovernance` protects configuration registration/update and provider
  request recording; `ReadGovernance` protects reads; `ReviewGovernance`
  protects independent human disposition.
- Clients read core outbox state through existing core methods, submit typed
  provider requests here with stable idempotency keys, and record
  receipts/reconciliation through the human-gated path. The provider canister
  never polls or mutates core outbox state by implied authority. No distributed
  atomicity or exactly-once delivery is claimed.

## Deterministic sandbox only

Only `kokonut-workflow`'s `DeterministicSandbox` transport is wired. It takes a
typed `ProviderRequest` + `ProviderRequestSpec` (relative path, bounded unique
header names, body digest) and a closed `AdapterDeliveryState` outcome, verifies
the response, and records `sandbox://` external references. No network call,
arbitrary URL/header/credential value, provider adapter, or external effect is
present.

Human disposition is recorded only for outcomes whose sandbox response requires
human review (`human_disposition` not `NotRequired`). The recorder must be a
different principal from the request recorder (`recorded_by`). Allowed final
dispositions are `ApprovedReplay` (only for `RetryableFailure`/retry decision),
`Rejected`, `Discarded`, or `HumanIntervention`; a record accepts one final
disposition. `ReconciliationResult` and `HumanDisposition` from the sandbox
response remain stored with the receipt and disposition record.

## Stable state

| ID | Contents |
|---:|---|
| 0 | configured core canister principal |
| 1 | provider config records (organization/location/provider scoped) |
| 2 | typed request + sandbox response/receipt records |
| 3 | idempotency receipts |
| 4 | append-only audit events |
| 5 | audit sequence counter |

All records use `kokonut-storage` versioned CBOR envelopes. IDs are append-only;
no production state migration is claimed. The stable record bound is checked
before insertion.

## Candid surface

- `provider_configure_core_canister(principal)` /
  `provider_core_canister()`: controller-only core trust configuration.
- `provider_register_config(input, idempotency_key)` /
  `provider_update_config(input, idempotency_key)`: owner-only provider
  configuration (`ProviderConfig::checked`); exact replay returns the original,
  changed input conflicts, duplicate provider ids reject.
- `provider_get_config` / `provider_list_configs`: bounded scoped reads with
  provider-id cursor paging.
- `provider_submit_request(input, idempotency_key)`: owner-only typed request
  execution through the deterministic sandbox with stable request idempotency
  key; exact replay returns the original record, changed input conflicts, and a
  duplicate request key with identical request/outcome returns the existing
  receipt. Source/credential allowlist bounds and tenant scope are checked.
- `provider_get_request` / `provider_list_requests`: bounded scoped reads with
  request-key cursor paging.
- `provider_record_disposition(input, idempotency_key)`: independent
  `ReviewGovernance` disposition for a request requiring human review; exact
  replay returns the original, changed input conflicts, self-review and repeat
  disposition are rejected.
- `provider_list_audit(after_sequence, limit)`: controller-only audit.
- `provider_storage_state()`: record version bounds.

## Control-plane route

- `/ops/providers` is registered in General Operations. It lists provider
  configs, deterministic sandbox requests/receipts and recorded human
  dispositions, and core workflow outbox events; it exposes owner config
  register/update, sandbox request submission, independent reviewer
  disposition, and explicit outbox claim/delivered/failed/poisoned/
  requires-human/reclaim/discard/replay/deterministic-dispatch actions.
- `VITE_KOKONUT_PROVIDER_CANISTER_ID` configures the provider canister. The
  page reuses the authenticated core agent for the provider actor; there is no
  second identity or session.
- Credential and endpoint fields are references only; the page never fetches a
  URL, opens a network call, stores a credential value, or mutates core outbox
  state from provider records. Outbox reconciliation is client-mediated with
  current core governance authorization and independent reviewer separation.
- `providerOutboxData.test.ts` covers typed pagination/routing/outbox actions
  and `ProviderOutboxPage.test.tsx` covers rendered role boundaries,
  sandbox-only labels, configs, receipts, independent disposition, outbox
  transitions, deterministic dispatch, and route registration. Full frontend
  typecheck/lint/test/build gates the slice. Signed-in browser screenshots are
  not claimed here.

## Evidence

- Manifest artifact: `kokonut_provider` **856.0 KiB < 4096 KiB**; raw
  **923.4 KiB**, shrink-only **850.8 KiB**. SHA-256:
  `fef6f67ae57a152cba759245d74726dfbf87fc2536a73a3d78214d335ad7d790`.
- Contract check: **12 service methods** match the Candid source and manifest
  artifact.
- Core integration domain change: `kokonut_core` manifest **4085.0 KiB**,
  **11.0 KiB** headroom at this change (within the unchanged 4096 KiB budget).
  SHA-256:
  `bb44ef5548bd3b1064365e96a072ce0770a6957ed5f417d56612cd4ecfe53b33`.
- PocketIC installs core + provider, configures both trust directions, creates
  organization/location/member/outsider/second-tenant organization, and proves:
  - controller-only core trust configuration and controller-only audit read;
  - provider config register/update/replay/conflict/duplicate/paging/read and
    aggregate cross-tenant denial;
  - allowlist and tenant-scope validation, disabled-provider refusal;
  - deterministic confirmed, retryable, and requires-human outcomes with
    response verification, retry decision, reconciliation result, and
    `sandbox://` reference;
  - stable request-key replay across transport keys, changed-input/outcome
    conflict, and exact method-key replay;
  - independent human disposition, self-review denial, invalid-disposition
    denial, repeat-disposition denial, replay/conflict, outsider denial;
  - audit actions/paging, upgrade persistence of configs, requests, receipts,
    and dispositions, revoked-member denial, and re-authorized replay.
- `scripts/ci-icp-pocket-ic.sh` builds, shrinks, metadata-wraps, endpoint
  checks, contract-checks, and tests the provider artifact.

## Limits

- No live provider, network, arbitrary URL/header/credential, external effect,
  or provider credential storage. Live provider remains a separate owner gate:
  provider + endpoint + credential store + sandbox + data
  processing/jurisdiction + reconciliation + human disposition + budget +
  incident + security review.
- No frontend browser screenshot or signed-in Orca capture claim yet; the
  `/ops/providers` route has rendered/data tests only. Phase 7 browser evidence
  remains partial and signed-in Orca capture is still required.
- No production acceptance, production deployment, or legacy retirement.
