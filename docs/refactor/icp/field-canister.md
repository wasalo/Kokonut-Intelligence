# Field protocol canister (Phase 7 Completion)

**Status:** separate `kokonut_field` canister + device registration/approval/
revocation + participant consent + offline captures + deterministic sync
receipts + evidence manifests/provider allowlists + edge-ingestion receipts +
core-delegated authorization + PocketIC tests + typed field protocol route.
**No observation writes, binary media, network listener, persistent
MQTT/WebSocket, provider execution, chain write, production, or autonomous
agent.**

## Boundary and authority

- `kokonut_core` remains the identity/organization/membership authority.
  `configure_integration_canister(Field, principal)` is controller-only;
  `integration_authorize(Field, organization_id, location_id, principal)` is
  callable only by the configured field canister.
- `kokonut_field` stores the core principal in stable ID **0**.
  `field_configure_core_canister` sets it.
- Every protected read/write calls core as an inter-canister **update** and
  treats the role as point-in-time. Registered agents are rejected by core
  delegation.
- Device registration requires `ReadRegistry`; approval/revocation requires
  `ManageRegistry`. The device requester cannot approve itself.
- Consent is participant-scoped: only the participant can grant or withdraw
  their own consent. The field canister does not let an owner forge consent.
- Sync requires `ReadRegistry`, an active in-scope device, and valid consent at
  the capture timestamp. Captures are accepted into field storage only; the
  authenticated participant's client submits any core observation separately
  with the same stable idempotency key.
- No cross-canister atomicity is claimed. Sync receipts are the field-side
  record; core observation reconciliation is a client workflow.

## Stable state

| ID | Contents |
|---:|---|
| 0 | configured core canister principal |
| 1 | device registrations |
| 2 | participant consent records |
| 3 | offline captures |
| 4 | sync receipts |
| 5 | evidence record envelopes |
| 6 | idempotency receipts |
| 7 | append-only audit events |
| 8 | audit sequence counter |
| 9 | per-device sequence high-water marks |
| 10 | storage-provider allowlist records |
| 11 | edge-ingestion receipts |

All records use `kokonut-storage` versioned CBOR envelopes. Stable IDs are
append-only; no production state migration is claimed.

## Candid surface

- `field_configure_core_canister(principal)` / `field_core_canister()`:
  controller-only core trust configuration.
- `field_register_device(input, idempotency_key)`: member/owner request;
  `field_approve_device` / `field_revoke_device`: owner-only decisions.
- `field_get_device` / `field_list_devices`: bounded scoped reads.
- `field_create_consent`: participant grants own consent; `field_revoke_consent`:
  participant withdraws; `field_list_consents`: participant reads own records.
- `field_sync_batch(batch, idempotency_key)`: validates device, consent, scope,
  and sequence; returns accepted/duplicate/conflict receipts. Exact replay
  returns the original receipts; changed input under the same key conflicts.
- `field_list_sync_receipts` / `field_list_captures`: bounded scoped reads.
- `field_configure_storage_provider` / `field_get_storage_provider` /
  `field_list_storage_providers`: controller-only opaque provider allowlist;
  no endpoint or credential is resolved.
- `field_create_evidence` / `field_get_evidence` / `field_list_evidence`:
  evidence manifests bound to an allowlisted provider and retention policy.
  The canister stores the caller-supplied manifest commitment; it does not
  receive ciphertext chunks or claim to verify them.
- `field_evidence_prune_decision`: reports `BlockedLegalHold`,
  `BlockedRetention`, or `Eligible`; it never deletes.
- `field_ingest_edge` / `field_list_edge_receipts`: authenticated device
  envelopes with stable event IDs, accepted/duplicate/conflict receipts, and
  no network listener or device command.
- `field_list_audit(after_sequence, limit)`: controller-only audit.
- `field_storage_state()`: record version bounds.

## Control-plane route

- `/field/protocol` is registered in Field Operations.
- `VITE_KOKONUT_FIELD_CANISTER_ID` configures the field canister. The page
  reuses the authenticated core agent; there is no second identity.
- The page requests devices, lets another owner approve/revoke them, grants
  and withdraws participant-scoped consent, queues capture metadata
  (IDs/sequences/digests only), and syncs deterministic batches with a
  persisted idempotency key. Accepted, duplicate, conflict, and rejected
  receipts are rendered. A pending batch retries exactly.
- The existing `/field/capture` encrypted queue remains the private-payload
  path. The protocol page links to it; a user reconciles the core observation
  id in the field capture metadata. There is no distributed transaction or
  automatic authority switch.
- Frontend evidence: field data-mapping/cursor/digest/idempotency tests,
  rendered role/consent/receipt tests, and bigint-safe local queue round-trip;
  full frontend typecheck, lint, **216 tests**, and production build. Orca
  Internal Browser acceptance remains an aggregate Phase 7 gate; no screenshot
  claim is made.

## Evidence

- Manifest artifact: `kokonut_field` **1078.9 KiB < 4096 KiB**; raw
  **1161.7 KiB**, shrink-only **1070.6 KiB**.
- Contract check: **24 service methods** match the Candid source and manifest
  artifact.
- PocketIC installs core + field, configures both trust directions, creates
  organization/location/member, and proves:
  - member device request, self-approval denial, owner approval, and scoped
    reads;
  - participant consent grant/list and owner-on-behalf denial;
  - accepted sync, exact replay, duplicate under a new key, and conflict under
    a changed payload;
  - sync/capture receipt reads and controller-only audit;
  - upgrade persistence;
  - revoked member replay denial and exact replay after re-grant;
  - owner device revocation blocks later sync; participant consent withdrawal;
  - storage-provider allowlist, evidence manifest creation/read/replay, legal
    hold prune decision, and revoked-member evidence replay denial;
  - edge envelope accepted/duplicate/conflict receipts, scoped reads, and
    revoked-device denial.
- `scripts/ci-icp-pocket-ic.sh` builds, shrinks, metadata-wraps, endpoint
  checks, contract-checks, and tests the field artifact.

## Limits

- Evidence manifests are caller-supplied commitments: ciphertext chunks are
  not uploaded or verified by the canister, and prune decisions never delete.
  Edge ingestion has no network listener, persistent connection, or device
  command.
- No observation write to core, binary media, camera/GPS/sensor stream,
  persistent MQTT/WebSocket, network listener, device command, provider, chain
  write, production deployment, or owner acceptance. The local protocol queue
  stores metadata only; no private payload or plaintext secret is persisted.
- No cross-canister atomicity claim. The browser/client must reconcile accepted
  field captures with core observations using stable idempotency keys.