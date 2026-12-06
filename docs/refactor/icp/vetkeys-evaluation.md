# vetKeys feasibility and encrypted-evidence evaluation

**Status:** Prototype implemented 5 December 2026; controller-governed key
policy and controller-attested recovery added 6 December 2026.
**Decision status:** Evaluation complete; **acceptance remains open** pending
independent cryptographic review, production key/cycles approval, an
owner-approved recovery procedure, and target-network verification. This
document is evidence for ADR-ICP-005, not permission to ingest confidential
pilot data.

## Scope

The prototype covers a short private `source` string on an observation. It does
not cover binary media, private profile attributes, or production key custody.
The default key is `test_key_1`; a controller can configure `key_1` for
production mode, but no production key or cycle budget has been approved or
exercised on a target network. The offline field queue has a separate
passphrase-based encryption-at-rest design; it does not use vetKeys and is not
an encrypted-evidence transport.

The implementation is in:

- `rust/crates/kokonut-identity/src/observation.rs` — canonical key input,
  request digests, ciphertext digest and versioned domain separators.
- `rust/canisters/kokonut-core/src/lib.rs` — stable payload maps, authorized
  key-release methods and atomic writes.
- `apps/frontend/apps/control-plane/src/modules/general-operations/encryptedObservationData.ts`
  — transport keys, vetKey verification, AES-GCM encryption/decryption and
  plaintext digest checks.

## Protocol actually used

1. The client generates a random transport secret key and asks the canister for
   the context public key (`get_observation_payload_public_key`).
2. For upload, the canister checks `ManageRegistry` and calls
   `vetkd_derive_key` with:
   - context `kokonut-observation-payload-v1`;
   - input `{organization_id}/{payload_id}`;
   - key name `test_key_1`;
   - the client's 48-byte transport public key.
3. The client decrypts and verifies the returned vetKey against the public key
   and derives a non-exportable AES-GCM key through `DerivedKeyMaterial`.
4. The source is encrypted with AES-256-GCM. Associated data is the canonical
   JSON encoding of:
   `["kokonut-observation-payload-source-v1", organization_id, payload_id,
   plaintext_digest]`.
5. The ciphertext, payload id and plaintext digest are submitted. The canister
   computes the ciphertext digest and stores the observation `source` as
   `enc:v1:<ciphertext_digest>`. The existing evidence digest therefore binds
   the ciphertext without storing the private source.
6. Reads require `ReadRegistry`. The canister checks access before deriving the
   same per-payload key, returns only the transport-encrypted vetKey, and the
   client verifies the plaintext digest after decryption.

The raw payload key, transport secret key and plaintext source never enter
canister state or the Candid interface.

The controller-governed policy wraps that derivation path:

- `configure_vetkey_policy` is controller-only and accepts `test_key_1`,
  `dfx_test_key` or `key_1`. `production_mode=true` requires `key_1`.
- The canister calls `cost_vetkd_derive_key` before derivation and reserves the
  result against per-call and rolling-window budgets. Exceeding either budget
  fails before `vetkd_derive_key` is called.
- `get_vetkey_policy` exposes the current configuration and usage. The policy
  and usage are stable, and changing the policy resets the accounting window.
- Recovery is a separate controller-attested path. A named recovery principal
  can read observations (including plaintext source where present), read
  ciphertext and release payload keys for one organization while the policy is
  active; ownership transfer is a separate controller action with membership
  correction and audit.

## PRD evaluation criteria

| Criterion | Evidence | Result |
|---|---|---|
| Key derivation scoped to canister and context | The management canister call uses the caller canister and `kokonut-observation-payload-v1`; the input includes organization and payload id. Tests derive keys only for the intended organization. | Met for the prototype |
| Derived key protected in transit | The management canister encrypts under the client transport public key; the browser uses `decryptAndVerify` against the context public key. | Met |
| Authorization before derivation | Upload-key release requires `ManageRegistry`; read-key release requires current `ReadRegistry` and a stored payload. Anonymous and cross-tenant calls are denied. | Met |
| Parameter manipulation cannot obtain keys | Cross-tenant payload/key requests return `NotFound`; payload ids are unique per organization and old ids stay reserved across rework. | Met |
| Rotation and revocation documented | Every payload id has a distinct vetKey and old ids are never reused. Rework requires a fresh payload id/ciphertext. Revoking a reviewer blocks future ciphertext and key reads; previously retrieved plaintext/keys cannot be revoked from a device. | Met for the prototype; production policy open |
| Recovery and multi-device behavior tested | Two independent transport keys recovered the same 48-byte vetKey and the same plaintext. A browser reload decrypted through the authorized path again. Controller-attested recovery adds read/key access for a named principal and a separate ownership-transfer action; both are covered by PocketIC, including cross-tenant denial and upgrade persistence. | Met for a surviving authenticated member and source-level controller-attested recovery; owner approval and production procedure open |
| Independent cryptographic review | Not obtained. The implementation has unit, PocketIC, browser and external-agent review, but these are not a substitute for an independent cryptographer's review. | **Open gate** |

## Revocation and rotation semantics

- Revocation removes the member's ability to call the key-release and payload
  read methods. It does not erase ciphertext or plaintext already retrieved.
  New payload revisions use fresh payload ids and keys.
- There is no in-place re-keying of an existing ciphertext. Rotation means a
  new payload id and ciphertext through the rework flow; the old payload id is
  never reused.
- Recovery depends on an authorized principal being able to authenticate and
  re-derive the key from another device. A controller may additionally attest
  a per-organization recovery principal for read/key access, or transfer
  ownership to an existing profile. Both actions are audited. No social
  recovery, custodian, threshold recovery group, or break-glass flow is
  implemented, and the off-chain recovery procedure is not approved.
- `test_key_1` remains the default development key. The source supports a
  controller-selected `key_1` production mode with cycle budgets, but mainnet
  key selection, cycles funding, subnet growth headroom and key-version
  migration must be approved before pilot use.

## Verification evidence

- PocketIC with a test threshold-key subnet: encrypted create, ciphertext and
  payload-id uniqueness, authorized/unauthorized key release, cross-tenant
  denial in both directions, revocation, public projection, rework rotation,
  production policy/cycle-budget enforcement, recovery authorization,
  ownership transfer, and upgrade persistence.
- Browser local-replica pass: an owner created an encrypted source; after
  reload the authorized reader decrypted it through the vetKey path. The
  canister payload was 77 bytes of ciphertext and contained no plaintext.
- A second local principal decrypted the same ciphertext through its own
  transport key, and the plaintext digest matched.
- Two transport keys for the same principal recovered the same 48-byte vetKey
  and the same plaintext.
- Orca's embedded browser verified the separate offline-queue design: legacy
  plaintext migration, ciphertext-only IndexedDB storage, wrong-passphrase
  refusal, and lock/unlock behavior. A fresh offline capture was also stored
  encrypted. No new canister sync was claimed because the page reported the
  session unavailable.
- Frontend tests cover authenticated encryption associated data, tenant and
  payload mismatch, digest verification, algorithm rejection, payload mapping
  and rework-state mapping.

## Acceptance gates before confidential pilot data

1. Independent cryptographic review of the context/input encoding, associated
   data, ciphertext format, key lifecycle and dependency versions.
2. Production key-name and cycles policy approval, verified against the target
   network, with an explicit key-version migration plan. Controller-only
   configuration and cycle reservations are implemented in source, but no
   production key or budget has been approved.
3. An owner-approved recovery policy for lost devices and owner loss,
   including whether any custodian or recovery group is permitted. The
   controller-attested mechanism and ownership-transfer action are implemented
   and tested; the off-chain procedure, controller custody and owner approval
   remain open.
4. Review the offline queue's separate passphrase-vault design before relying
   on it for confidential field capture. It encrypts source and public summary
   at rest with PBKDF2-SHA-256 and AES-256-GCM, verifies the passphrase before
   use, binds ciphertext to the capture context, and migrates legacy plaintext
   records. The plaintext digest is inside the encrypted envelope. The key is
   memory-only and sync still creates a standard observation; this is not
   end-to-end encrypted evidence.
5. Binary media remains deferred under ADR-ICP-006 until the blob-storage and
   retention evaluation is complete. Phase 2 explicitly keeps media out of the
   queue and stable observation records.
6. Production/mainnet deployment, custom-domain behavior and physical-device
   acceptance.
