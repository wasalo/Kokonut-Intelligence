# Phase 2 plan — Adelphi field observation and evidence lifecycle

**Status:** Observation/review, offline metadata capture with encrypted local
storage, encrypted-source prototype, rework, controller-governed vetKey policy
and controller-attested recovery slices implemented 6 December 2026. Phase 2
acceptance remains open: independent cryptographic review, production
key/cycles approval, ownership-recovery policy approval, binary media and
mainnet/device acceptance are not complete.

## Decisions

The owner approved three boundaries before implementation:

| Question | Decision |
|---|---|
| Review authority | A new `ReviewEvidence` capability granted to both `Owner` and `Member`; creating and submitting remain on `ManageRegistry`. |
| Public lifecycle gate | `Verified` + explicit `public_consent` + non-empty `public_summary`. No `Published` state in this slice. |
| Public UI | Include a public projection card on the observation screen, not only the owner-facing review view. |

A fourth rule follows from independent review: the creator cannot verify or
reject its own observation. A granted member can review an owner-created
observation, which proves separation of duties without inventing a second
owner role.

## First vertical slice

One observation can be created, submitted, reviewed, read privately and
projected publicly, with its evidence digest intact:

1. `create_observation` creates a `Draft` with organization, location, farm,
   source, capture time, consent and optional public summary.
2. `submit_observation` moves `Draft` to `Submitted`.
3. `verify_observation` or `reject_observation` moves `Submitted` to `Verified`
   or `Rejected`. The reviewer must be a different principal and must supply a
   non-empty reason.
4. `get_my_observation` and `list_my_observations` are caller-scoped update
   reads. `get_public_observation` is an anonymous query returning a separate
   allowlisted type.
5. `observationData.ts` owns Candid calls and maps them to UI-ready records
   with nullable lifecycle fields, `bigint` timestamps and a lowercase
   lifecycle-state union. Components do not handle Candid option tuples or
   result variants.
6. `/ops/observations` creates and submits drafts, lists lifecycle detail,
   shows independent review controls, and displays the public projection.

## Offline capture and sync receipts

The second slice moves the offline exit criterion for metadata-only captures:

- `/field/capture` saves a capture to an IndexedDB queue before any network
  call. Queue records are keyed by `[principal, localId]`, so a different
  Internet Identity principal in the same browser cannot list or sync them.
- The queue stores the complete create/submit intent and its
  `field-create-<uuid>` and `field-submit-<uuid>` keys. A reload or ambiguous
  failure therefore resumes with the same keys rather than inventing a new
  identity for the record.
- Sync is explicit about its boundary: `pending-create` retries the create;
  `pending-submit` means the create succeeded but submit did not complete;
  `submitted` makes no further calls. Attempts, last error, observation id and
  timestamps remain as a sync receipt.
- A failed final local receipt write leaves the record `pending-submit`, so the
  retry reuses the same submit key. Only synced receipts can be removed.
- Organization, location and farm choices are cached per principal for offline
  use. The cache contains only JSON-safe ID/name fields plus the recorded owner
  principal text, not raw Candid records with `bigint` timestamps or Principal
  objects.
- Only the recorded owner sees the capture form, matching `ManageRegistry`.
  Review-only members keep receipt and sync controls but are not offered a
  write that the canister will reject.

### Encrypted local queue

The offline queue protects its private fields at rest without changing the
observation Candid contract:

- A per-principal passphrase vault stores only a random salt, PBKDF2 parameters
  and an encrypted verifier in `localStorage`. PBKDF2-SHA-256 (250,000
  iterations) derives a non-exportable AES-256-GCM key. The passphrase and key
  are never persisted.
- The verifier is checked before the queue is considered unlocked, so a wrong
  passphrase cannot appear to succeed on an empty queue and then encrypt new
  captures under an unrecoverable key.
- The source and public summary are encrypted together in IndexedDB with a
  fresh 96-bit IV. Associated data binds the ciphertext to principal, local
  capture id, organization, location, farm, capture time and public-consent
  flag. A SHA-256 plaintext digest is checked after decryption; the digest is
  inside the encrypted envelope, not beside the ciphertext where it would be an
  offline dictionary oracle for low-entropy field notes.
- The key lives in memory only. Reload, sign-out and the explicit **Lock
  queue** action remove it; auto-sync and manual sync require an unlocked
  queue. Legacy plaintext records are encrypted in place on the first
  successful unlock. A capture saved during an in-flight sync requests another
  pass rather than waiting for the next online event.
- Sync decrypts locally and creates a standard ICP observation. This is
  encrypted *offline storage*, not the vetKeys encrypted-evidence path: after
  sync the standard observation source is visible to callers authorized by the
  canister. Confidential canister evidence still belongs on the encrypted
  observation path.
- Binary media is not captured or stored in the queue. Phase 2 keeps the
  ADR-ICP-006 boundary: metadata/digests only until a reviewed
  `EvidenceBlobStore` provider, encryption and retention design exists.

## Encrypted evidence and rework

The prototype adds a separate encrypted payload path rather than changing the
existing `Observation` layout:

- `create_encrypted_observation` stores ciphertext in appended payload maps.
  `source` becomes `enc:v1:<ciphertext digest>`, so the existing evidence
  digest binds the ciphertext while the private source stays out of canister
  state.
- `get_my_encrypted_observation_payload`,
  `derive_observation_payload_key_for_upload` and
  `derive_observation_payload_key` are separate methods. Upload keys require
  `ManageRegistry`; read keys require current `ReadRegistry` and a stored
  payload. Only transport-encrypted keys leave the canister.
- The browser uses `@icp-sdk/vetkeys`, a fresh transport key per operation, a
  non-exportable AES-GCM key and associated data bound to organization, payload
  id, plaintext digest and schema version. Decryption re-checks the plaintext
  digest before returning the source.
- `test_key_1` is the only configured key name. The ADR records the remaining
  cryptographic, production-key and recovery gates.

The lifecycle now includes `Rework`:

- A creator reworks a rejected observation with a reason. The previous
  reviewer and reason are preserved in `get_my_observation_rework`.
- Plaintext rework supplies a revised source. Encrypted rework requires a
  fresh payload id and ciphertext; old payload ids remain reserved so key
  material is never reused.
- Submit accepts `Draft` or `Rework`. The revised record returns to `Submitted`
  and must be reviewed again by a different principal.
- Rework receipts cover content and reason, so changing either under the same
  key is an idempotency conflict.
- Plaintext create and plaintext rework reject the reserved `enc:v1:` marker.
  Encrypted rework requires an existing encrypted payload, so an encrypted
  observation cannot be downgraded to a plaintext source by a direct call.

## Production vetKey policy and owner-loss recovery

The production-policy slice is source-complete but not production-approved:

- `configure_vetkey_policy` is controller-only. It accepts `test_key_1`,
  `dfx_test_key` or `key_1`; `production_mode=true` requires `key_1`.
- The controller configures per-derivation and rolling-window cycle budgets.
  The canister prices each derivation with `cost_vetkd_derive_key`, reserves
  cycles before calling `vetkd_derive_key`, and rejects calls that exceed the
  per-call or window budget. Usage is exposed by `get_vetkey_policy`.
- Key configuration and usage live in appended stable-memory IDs 20 and 21.
  Changing the policy resets the accounting window, and an upgrade preserves
  both policy and usage.

Recovery is explicit and controller-attested; it is not a decentralized or
social recovery scheme:

- `configure_recovery_policy` records one recovery principal per organization
  and the SHA-256 digest of an off-chain recovery case. The private case file
  is not stored in canister state.
- While the policy is active, that principal can list and read observations
  (including plaintext source where present), read encrypted payloads and
  release payload keys for that organization only. It cannot submit, review,
  rework or grant memberships. Clearing the policy removes access on the next
  call.
- `recover_organization_owner` is a separate controller action. The new owner
  must already have a Kokonut profile; an existing membership is corrected to
  `Owner` without resetting its history. The previous owner's membership is
  removed, the recovery policy is cleared, and
  `organization_owner_recovered` is audited.
- Ownership recovery does not rewrite observation creator attribution. The
  creator-only rework rule remains bound to the original creator, so the new
  owner cannot revise a lost owner's rejected draft.
- Recovery policies use appended stable-memory ID 22 and survive upgrades.
  Tests cover controller-only configuration, read-only key/ciphertext access
  without membership, policy clearing, cross-tenant denial in both directions,
  old-owner removal, new-owner writes, membership-role correction and audit
  visibility.

These are local/source evidence only. Production key selection, cycle funding,
controller custody, the off-chain recovery procedure and owner approval remain
external gates.

## Evidence integrity, idempotency and audit

- The canister computes SHA-256 over scope, source, capture time, consent and
  public summary. Private reads recompute the digest and reject altered
  evidence. The public projection never includes the private source.
- Create receipts contain the complete request digest. Lifecycle receipts
  contain organization, observation and review reason. Exact replays return
  the stored record; changed payloads and retargeted keys are conflicts.
- Authorization is checked before a receipt replay. Revoking a reviewer blocks
  an old verification key from restoring access.
- Each transition, receipt and audit event is written in one update-message
  write set. Observation maps use appended stable-memory IDs.
- Organization audit includes `observation_created`,
  `observation_submitted`, `observation_verified` and
  `observation_rejected`. Subject IDs are scoped as
  `{organization_id}/{observation_id}`.
- Public reads return `NotFound` for draft, submitted, rejected, non-consented
  or summary-less records, so the projection does not disclose private state.

## Acceptance evidence

Repository evidence at this slice:

- 44 service methods.
- 69 PocketIC tests, including the observation lifecycle, encrypted key
  scoping and cross-tenant denial, encrypted payload/key rotation, rework,
  revocation, public projection gates, replay/conflict, offline queue
  integration points, production vetKey policy/cycle budgets, recovery
  authorization (including plaintext source reads), ownership transfer and
  upgrade persistence.
- 114 frontend Vitest tests, including observation data-layer, encrypted
  payload, prepared-payload retry identity, rework, offline
  queue/registry-cache, passphrase-vault, legacy migration,
  production-policy and recovery data coverage.
- Typecheck, `oxlint`, production build, `cargo clippy -D warnings`, Candid
  contract checks and 57 Python ICP contract tests.

Local-replica evidence on 5 December 2026:

- Browser owner flow: created a consented draft with location, farm, source,
  capture time and public summary; submitted it; saw the awaiting-reviewer
  state and the not-public projection explanation.
- A second local principal held the `Member` role and verified the submitted
  observation directly against the replica with
  `Confirmed in the field log`.
- The browser showed the verified lifecycle and public projection with the
  summary, digest and organization/location/farm IDs.
- An anonymous agent read `get_public_observation` and received the same
  allowlisted projection; the response contained no private source, creator or
  reviewer fields.

Offline capture evidence on the same local replica:

- With the browser in offline mode, a capture against a cached farm was saved
  to the queue. Its `field-create-<uuid>` and `field-submit-<uuid>` keys were
  visible on the receipt.
- The browser harness blocked a full document reload while offline
  (`ERR_INTERNET_DISCONNECTED`), but the record survived in IndexedDB. After
  reconnecting and reloading, the same create key was displayed, the capture
  auto-synced, and the receipt showed the observation id and `Submitted`.
- A manual `Sync now` then reported `The queue is up to date`, and
  `/ops/observations` contained exactly one `Offline rain gauge 1` record. No
  duplicate was created by resubmission or retry.

Orca browser verification on 6 December 2026:

- Orca's embedded browser opened the local `/field/capture` route in the
  existing signed-in local session. The pre-existing `Offline rain gauge 1`
  record was still in IndexedDB from the metadata-only preview.
- Creating the encrypted queue migrated that record in place. IndexedDB then
  held `encryptedPayload` with only `ciphertext` and `iv`, no `source` property
  and `publicSummary: null`. The vault record held only `version`, `salt`,
  `iterations` and `verifier`; the passphrase was not in `localStorage`.
- A wrong passphrase was rejected with `The queue passphrase is incorrect or
  the vault is corrupt.` Locking hid the source and disabled sync; the correct
  passphrase restored the source and capture form.
- A fresh capture with a public summary was saved while the browser was
  offline. Its IndexedDB record had a 195-byte ciphertext, a 12-byte IV, no
  plaintext source and no plaintext public summary. The test record was then
  removed and the browser returned online.
- The page showed a `Session unavailable` banner during this pass, so no new
  canister sync or observation is claimed. The pre-existing submitted receipt
  remained readable, and the queue reported `The queue is up to date`.

Encrypted evidence and rework evidence on the same local replica:

- An owner created an encrypted observation. The observation list showed only
  `encrypted source`; the selected record showed a ciphertext-digest marker.
  After a reload, the authorized browser decrypted the source through the
  vetKey path.
- A second local principal decrypted the same ciphertext with its own
  transport key. The ciphertext was 77 bytes, contained no plaintext, and its
  plaintext digest matched.
- Two transport keys for one principal recovered the same 48-byte vetKey and
  the same plaintext, exercising multi-device recovery.
- A rejected plaintext observation was revised with a reason, resubmitted and
  independently verified. The UI retained the previous review reason and
  marked the revised observation verified after review.

**Boundary of the browser evidence.** The independent reviewer was driven by a
second local principal, not a second Internet Identity browser session. Local
II passkey creation requires a user authenticator, so the reviewer-control
predicate is covered by Vitest and the review authorization by PocketIC.
Verifying the member UI end to end with a second local II profile remains an
open verification task; it is not silently counted as browser acceptance.

The offline harness also could not perform a successful full document reload
while its network emulation was active. Queue survival was therefore proved
across the failed offline navigation and the subsequent connected reload, not
across an offline HTTP reload. The queue's exact-key retry behavior is covered
at every boundary by the IndexedDB-backed Vitest suite.

## Explicitly not claimed

- Full Field Collector protocol replacement, service-worker/background sync,
  device identity, or binary media capture. Offline source and public summary
  are encrypted at rest, but sync creates a standard observation; the queue is
  not an end-to-end encrypted-evidence transport.
- Production-grade vetKeys custody or an approved owner-loss recovery
  procedure. A controller-only `key_1`/cycle policy and controller-attested
  recovery path are implemented in source, but independent cryptographic
  review, production key/cycles approval, controller custody, the off-chain
  recovery procedure and owner approval remain open. See the
  [vetKeys evaluation](vetkeys-evaluation.md).
- `Published`, EAS, Celo, Chain Fusion, attestation or metric computation.
- Invitations, account linking, a recovery UI, or geometry. Ownership transfer
  exists only as the controller-attested recovery action; it is not a
  self-service ownership-transfer flow.
- Production/mainnet deployment, custom-domain origins, or Adelphi acceptance.
