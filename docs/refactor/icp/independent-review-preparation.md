# Phase 2 independent-review preparation

**Status:** Preparation only. No independent cryptographic or external security
review has been completed. This document is a review brief, not an acceptance
claim.

## Change sets under review

The stack is intentionally split so each review has one concern:

| PR | Concern | State |
|---|---|---|
| [#133](https://github.com/wasalo/Kokonut-Intelligence/pull/133) | Byte-exact encrypted retries, replay ordering and upload-key scope | Merged |
| [#135](https://github.com/wasalo/Kokonut-Intelligence/pull/135) | Passphrase-encrypted offline queue and legacy migration | Merged |
| [#137](https://github.com/wasalo/Kokonut-Intelligence/pull/137) | Controller-governed vetKD key selection and cycle budgets | Merged |
| [#134](https://github.com/wasalo/Kokonut-Intelligence/pull/134) | Controller-attested recovery access and ownership transfer | Open |
| [#136](https://github.com/wasalo/Kokonut-Intelligence/pull/136) | This independent-review brief | Open |

Each PR was kept to one concern and rebased as the lower PRs merged. The
recovery branch is rebuilt on the merged `develop`; it is not a single large
merge.

## Security invariants to challenge

### Encrypted observation replay and key scope

- An encrypted create or rework retry must reuse the exact payload id,
  ciphertext, plaintext digest and idempotency key. A changed source must use a
  fresh payload id and key.
- Exact replay must be recognized before the fresh-payload check, so replaying a
  completed encrypted rework returns the stored record rather than failing.
- A changed reason or target under an existing idempotency key is a conflict.
- Upload-key derivation for an already-reserved payload id must not become a
  key oracle for a caller that cannot read the existing payload.
- Old payload ids remain reserved; encrypted rework cannot reuse them.

Relevant tests: `encrypted_rework_rotates_the_payload_and_key_identity`,
`encrypted_payload_reads_and_key_release_are_scoped_to_authorized_callers`, and
the frontend prepared-payload retry tests.

### vetKeys protocol and production policy

- Key input remains scoped to organization and payload id under the
  `kokonut-observation-payload-v1` context.
- Only transport-encrypted vetKeys leave the canister. Plaintext, transport
  secrets and raw payload keys never enter canister state or Candid.
- AES-GCM associated data binds organization, payload id and plaintext digest;
  decryption verifies the plaintext digest before returning source.
- Upload requires `ManageRegistry`; reads require current `ReadRegistry` and a
  stored payload. Revocation blocks future reads but cannot erase material
  already retrieved.
- `production_mode=true` requires `key_1`. Per-call and rolling-window cycle
  reservations must fail before `vetkd_derive_key` when either budget is
  exceeded.
- Policy and usage are stable and survive upgrade. Changing policy resets the
  accounting window.

Relevant tests: `vetkey_policy_is_controller_only_and_bounds_cycle_spend`,
`vetkey_policy_and_usage_survive_an_upgrade`, encrypted key scoping and
cross-tenant tests, and the frontend policy data tests.

### Controller-attested recovery

- Only a canister controller can configure or clear recovery policy.
- A recovery principal receives read/key access only for the configured
  organization and only while the policy exists. It cannot submit, review,
  rework or grant memberships.
- Observation reads include plaintext source where present; recovery is a full
  read role, not a ciphertext-only role.
- Cross-tenant list, ciphertext, key and policy reads fail in both directions.
- Clearing the policy removes access on the next call.
- Ownership transfer is controller-only, requires an existing profile, removes
  the old owner's membership, corrects the new owner's membership to `Owner`
  without resetting its history, clears recovery policy, and writes an audit
  event.
- Ownership recovery does not rewrite observation creator attribution. The
  creator-only rework rule remains bound to the original creator, so the new
  owner cannot revise a lost owner's rejected draft.
- Recovery policy and key access survive upgrade.

Open design question for the owner: the off-chain recovery case procedure,
controller custody, and whether a recovery principal may be a custodian or
must be the organization itself.

### Offline queue encryption

- The passphrase and derived key are never persisted. Only salt, KDF
  parameters and an encrypted verifier are stored.
- PBKDF2-SHA-256 uses 250,000 iterations and a 128-bit random salt. The
  AES-256-GCM key is non-exportable.
- The verifier is checked before unlock, including when the queue is empty, so
  a wrong passphrase cannot silently encrypt new captures under a different
  key.
- Source and public summary are encrypted together with a fresh 96-bit IV.
  Associated data binds principal, local capture id, organization, location,
  farm, capture time and consent. The SHA-256 plaintext digest is inside the
  encrypted envelope, not beside the ciphertext where it would be an offline
  dictionary oracle for low-entropy field notes.
- Reload, sign-out and explicit lock discard the in-memory key. Sync and
  auto-sync require an unlocked queue. A capture saved during an in-flight sync
  requests another pass rather than waiting for the next online event.
- Legacy plaintext records migrate in one IndexedDB write. An existing
  encrypted payload is never overwritten by a stale plaintext field.
- This is local encryption at rest. Sync creates a standard observation, not a
  vetKeys encrypted-evidence payload. Binary media remains out of scope.

Open design question for the owner: whether the passphrase policy, PBKDF2
cost and unrecoverable-passphrase behavior are acceptable for field devices,
and whether offline sync should later use the encrypted-observation protocol
end to end.

## Reproduction commands

From the repository root:

```bash
# Contract and Rust checks
cargo fmt --all -- --check
cargo check --workspace
cargo clippy --workspace --all-targets --locked -- -D warnings
python3 scripts/check_icp_contract.py

# Full PocketIC suite and wasm contract-chain check
./scripts/ci-icp-pocket-ic.sh

# Frontend
cd apps/frontend
npm run typecheck
npm run lint
npm run test
npm run build
```

Focused Python checks:

```bash
python3 -m pytest -q \
  tests/test_icp_contract.py \
  tests/test_icp_deployment_procedure.py \
  tests/test_icp_phase_1_plan.py
```

Final combined evidence on the recovery head, which includes the merged
replay, offline-queue and policy changes:

| Methods | PocketIC tests | Frontend tests |
|---:|---:|---:|
| 44 | 69 | 114 |

Recalculate these counts after any further merge; do not copy them into
production or mainnet acceptance claims.

## External review attempt

On 6 December 2026 an external-agent review was attempted for PR #133 with the
`second-opinion` workflow:

- Gemini CLI was not installed (`gemini: command not found`). Install with
  `npm i -g @google/gemini-cli` before retrying.
- Codex rejected `gpt-5.3-codex` and the `gpt-5.2-codex` fallback for the
  current ChatGPT account, then reported the account usage limit. No Codex
  findings were produced.

This attempt is not independent review evidence. The internal/LLM review that
found and fixed the three PR #133 defects is useful engineering evidence but is
not a substitute for an independent cryptographer or security reviewer.

## Acceptance gates that remain open

1. Independent cryptographic review of vetKeys context/input encoding,
   associated data, ciphertext format, key lifecycle and dependency versions.
2. Independent security review of controller policy, recovery trust model and
   offline passphrase-vault design.
3. Production key selection, cycle funding, controller custody, subnet
   headroom and key-version migration approval.
4. Owner-approved off-chain recovery procedure and recovery-principal policy.
5. Decision on end-to-end encrypted offline sync and on binary media storage
   under ADR-ICP-006.
6. Production/mainnet deployment, custom-domain behavior and physical-device
   acceptance.

No document in this stack claims those gates are closed.