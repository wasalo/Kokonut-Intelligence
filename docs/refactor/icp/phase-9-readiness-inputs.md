# Phase 9 readiness inputs — crypto, operations, chain and import preparation

**Status:** preparation record for the owner-approved
[Phase 9 plan](phase-9-pilot-acceptance-plan.md) (26 Dec 2026). **Owner
directions were recorded 27 Dec 2026** (see below); **all unfilled owner value
fields below remain `PENDING — owner input`**. No independent cryptographic or
security review has been completed; no production key/cycles/recovery/
controller-custody approval, production deployment/canary/restore/acceptance,
mainnet/live chain write, live provider, real-source import, browser
acceptance or domain retirement is claimed or authorized.

**Owner directions recorded 27 Dec 2026 (selected options):**

- Independent cryptographic/security review: **prepare the review package and
  defer reviewer engagement**; production key/confidential payload use stays
  prohibited until the owner names an independent reviewer and findings are
  recorded ([review package](independent-review-package-2026-12-27.md)).
- Production key policy, recovery/controller custody and ownership transfer:
  **keep production gates closed**; leave all values PENDING and authorize no
  `key_1` production mode, cycle budgets, recovery principal, custody,
  break-glass or ownership transfer.
- Offline queue: **standard observation sync** for the pilot (existing
  passphrase-derived AES-256-GCM / PBKDF2-SHA-256 250,000-iteration / 128-bit
  salt defaults; no persistence); encrypted-observation/vetKeys end-to-end
  offline sync and binary media are deferred. Unrecoverable-passphrase
  behaviour remains PENDING owner input.
- Operational readiness inputs: **prepare owner decision forms** with no
  invented thresholds/SLAs/RPO/RTO; actual values remain PENDING
  ([owner decision forms](phase-9-owner-decision-forms.md)).
- OD-01 real-source import: **synthetic/disposable only**; no live source
  connection, real export or production import; refresh the synthetic
  rehearsal and owner input manifest only.
- EAS/Celo testnet: **read-only only**; prepare the owner scope packet only;
  no RPC/signer/network/contracts/finality/writes and mainnet remains a
  separate gate ([owner decision forms](phase-9-owner-decision-forms.md)).

**Current baseline (updated 28 Dec 2026):** `develop` after docs-only PR #512
at `898d5b724b517750b9ff4fca73c748ea3be58960` (source tree unchanged from PR
#511 merge `271a6630ccd30e13e458cc52df3d6f24dfd9abee`; see
[exact-commit ledger](cutover-and-ledger.md)); **264 core methods**, **26 Forms
methods**, **15 provider methods** and **27 analytics methods**; latest
reviewed-head core manifest-equivalent artifact at #511 reviewed head
`60a337f6` (ICP foundation run `52389114577`) is **5,270,612 bytes / 5147.1
KiB** (**3044.9 KiB headroom** under the owner-approved 8192 KiB budget,
raised from 5120 KiB on 28 December 2026 per
[wasm-opt-packaging.md](wasm-opt-packaging.md)); Forms manifest artifact is
**906,437 bytes / 885.2 KiB**, provider **779,982 bytes / 761.7 KiB**, and
analytics **1,122,370 bytes / 1096.1 KiB**. Current source remains the
authority for implementation details and tests; all unfilled owner fields
below remain `PENDING — owner input`.

**Preparation artifacts refreshed/prepared 28 Dec 2026:** the synthetic/
disposable rehearsal was re-run at the current head
([phase-9-synthetic-import-rehearsal.md](phase-9-synthetic-import-rehearsal.md)),
the structured per-domain real-source owner input manifest was prepared
([phase-9-owner-input-manifest.md](phase-9-owner-input-manifest.md)), and the
per-domain decision packets were refreshed to the current baseline; all
unfilled owner values remain `PENDING — owner input`.

## 1. Independent cryptographic and security review

The existing [vetKeys evaluation](vetkeys-evaluation.md), [Phase 7 vetKeys
threat model](phase-7-vetkeys-threat-model.md) and [independent-review
preparation](independent-review-preparation.md) remain useful briefs, but the
latter two contain historical PR/test counts and must be treated as review
inputs, not current-run evidence or completed review.

### Review scope to refresh and submit

- Encrypted observation replay and key scope: exact payload-id/ciphertext/
  plaintext-digest/idempotency-key reuse; changed input conflicts; reserved old
  payload ids; upload-key derivation not becoming a key oracle.
- vetKeys protocol: `kokonut-observation-payload-v1` context/input domain
  separation; transport-key verification; only transport-encrypted vetKeys
  leave the canister; AES-GCM AAD binds organization, payload id and plaintext
  digest; ciphertext/plaintext digest verification; upload/read authorization
  and revocation; production `key_1` policy, per-call/rolling-window cycle
  reservations and upgrade persistence.
- Recovery/controller path: controller-only recovery policy, per-organization
  scoped recovery read/key access, no submit/review/rework/membership grant,
  policy clearing/revocation, ownership-transfer membership correction and
  audit, upgrade persistence; off-chain case procedure and controller custody
  are still owner design inputs.
- Offline queue: passphrase-derived non-exportable key, no passphrase/key
  persistence, PBKDF2-SHA-256 parameters, encrypted verifier check before use,
  AES-256-GCM IV/AAD and plaintext digest placement, lock/sign-out/reload key
  discard, stale plaintext migration refusal, and sync/unlock behavior.
- Dependency/XSS/local-storage/service-worker/log/backup/metadata-leakage and
  production target-network failure modes; independent review must cover
  protocol composition, not only primitive names.
- Current source reference set (refresh exact line/file hashes at review head):
  `rust/crates/kokonut-identity/src/observation.rs`,
  `rust/canisters/kokonut-core/src/lib.rs` encrypted observation/key-policy/
  recovery/transfer methods, `rust/canisters/kokonut-core/tests/upgrade_persistence.rs`,
  `apps/frontend/apps/control-plane/src/modules/general-operations/encryptedObservationData.ts`,
  `apps/frontend/apps/control-plane/src/modules/field-operations/fieldCaptureCrypto.ts`
  and `fieldCaptureQueue.ts`, `docs/refactor/icp/phase-7-vetkeys-threat-model.md`,
  and `docs/refactor/icp/independent-review-preparation.md`.

### Review status and required evidence

- Prior external-agent attempt in `independent-review-preparation.md` did not
  produce an independent review and is not acceptance evidence.
- An independent cryptographer/security reviewer must be named, scoped and
  given the exact review head and files; findings, disposition, unresolved
  risks and re-review evidence must be recorded. Internal/agent tests and
  reviews are engineering evidence only.
- Owner direction (27 Dec 2026): prepare the exact-head/file-hash package and
  defer engagement until the owner names an independent reviewer; no review
  completion, production key/cycle use or confidential pilot payload ingestion
  is authorized.
- Until review and owner key/recovery decisions close, confidential pilot
  payload ingestion and production key/cycle use remain prohibited.

## 2. Owner decisions — crypto, recovery and controller custody

The following are **owner-only inputs**; no defaults or thresholds are
invented. **Owner direction (27 Dec 2026): keep production gates closed** — all
production key, recovery, controller custody and ownership-transfer fields
remain PENDING; the only offline-queue direction recorded is standard
observation sync for the pilot, with encrypted-observation/vetKeys offline sync
deferred and unrecoverable-passphrase behavior still PENDING.

| Area | Current source fact | Owner input required (PENDING) |
|---|---|---|
| Production key policy | Source supports key names `test_key_1`, `dfx_test_key`, `key_1`; `production_mode=true` requires `key_1`; controller-only `configure_vetkey_policy`; per-call and rolling-window cycle reservations exist | Approve production key name/mode, per-call and rolling-window cycle budgets, cycle funding plan, target-network/subnet headroom verification and key-version migration approach; confirm no production key is enabled before owner approval |
| Recovery principal and off-chain procedure | Controller-attested recovery grants per-organization read/key access while policy exists; does not submit/review/rework/grant membership; clearing policy removes access | Decide whether recovery principal must be an organization principal, named custodian or approved recovery group; define recovery case evidence/digest, approval, expiry/revocation, tenant scope, incident severity, contact/availability and off-chain procedure |
| Controller custody and ownership transfer | `kokonut_ops` records controller policy/break-glass/ownership-transfer requests; **does not execute** controller changes, key release or ownership transfer; typed control-plane route exists | Name controller inventory, custody/threshold/conflict-of-interest/recovery contacts, break-glass drill and independent approvers; approve ownership-transfer dry-run, membership correction, audit, rollback and recovery execution procedure; no private keys in repo/CI/logs/agent context |
| Offline queue policy | Passphrase-derived non-exportable AES-256-GCM key; PBKDF2-SHA-256 250,000 iterations, 128-bit salt, verifier check; passphrase/key never persisted; legacy plaintext migration supported | Confirm passphrase policy, KDF cost and unrecoverable-passphrase behavior for field devices; confirm whether offline sync remains standard observation or later uses encrypted-observation/vetKeys end to end; binary media remains out of scope |

## 3. Operational readiness inputs

Existing templates remain at [production readiness evidence](production-readiness-evidence.md),
[cycle operations](cycle-operations.md), [controller recovery](controller-recovery.md)
and [Phase 7 canary/recovery](phase-7-canary-recovery.md). No local/disposable
measurement is a production threshold or SLA.

Owner direction (27 Dec 2026): prepare the structured owner decision forms
below without inventing thresholds, SLAs, RPO/RTO or canary facts; all actual
values remain `PENDING — owner input` in
[owner decision forms](phase-9-owner-decision-forms.md).

Required owner/operator inputs (all PENDING):

- Resource limits and warning/alert thresholds, alert delivery, escalation
  path, on-call and incident owner; cycles balance/consumption/low-water,
  stable memory/Wasm heap, instruction/query/trap/error/upgrade/Wasm-hash
  monitoring; outbox/workflow backlog, oldest pending, retries, dead letters,
  provider/chain backlog and evidence growth/integrity.
- Independent controller/top-up authority, cooldown, audited approval and no
  automatic top-up; production secrets via approved secret store; controller/
  key custody and recovery references.
- Owner-selected backup/restore rehearsal scope and observed facts: exact
  release head/module/Wasm/Candid/frontend hashes, snapshot identifiers/size/
  checksums/storage references, restore timestamps/duration, record/audit
  counts, replay/conflict observations, discarded-branch reconciliation,
  observed RPO/RTO (measured, not invented) and owner decision.
- Owner-selected canary scope/identity/location/domains, rollback window,
  abort triggers, incident/communications owner, monitoring owner and contact
  path; canary observation record and rollback/incident record.
- Named independent security, cryptography, domain and operations reviewers
  and finding disposition. Production deployment/canary requires separate
  owner authorization and `DEPLOY_CONFIRM=yes`; no agent supplies confirmation.

## 4. Real-source import preparation inputs (OD-01)

Existing [candidate import](candidate-import.md) provides pure `kokonut-import`
dry-run + in-memory execution adapter, mapping/digest validation, independent
approval, atomic apply, reconciliation and rollback/tombstone flow; no live
source connection or production import exists.

Owner direction (27 Dec 2026): **synthetic/disposable only** for now; no
live source connection, real export or production import is authorized. The
synthetic/disposable rehearsal may be refreshed and the owner input manifest
form below remains ready for future owner-supplied data; real import requires
separate owner sign-off and rollback plan.

Owner input manifest to prepare for each selected domain/source (all PENDING):

- Source environment/database identity and record classification (synthetic,
  test, owner-provided pilot, operational); private-data boundary and approval
  to import; no private data in repo/fixtures/logs.
- Source id, source version/window, checksum, row count, tenant/organization
  and location scope; field/target mapping; duplicate/conflict/reject handling;
  canonical payload digest rules; target-conflict policy.
- Synthetic or approved staging dry-run accepted/rejected/conflict counts,
  independent approver (requester self-approval rejected), apply/reconciliation
  evidence, rollback/tombstone proof, replay/idempotency and backup/restore
  reference; live execution requires separate owner sign-off and rollback plan.

Preparation completed 28 Dec 2026: the synthetic/disposable rehearsal was
refreshed at the current head
([phase-9-synthetic-import-rehearsal.md](phase-9-synthetic-import-rehearsal.md),
ten synthetic fixtures valid and the `kokonut-import` kernel drill passing),
and the structured per-domain owner input manifest was prepared in
[phase-9-owner-input-manifest.md](phase-9-owner-input-manifest.md) with every
real-source field `PENDING — owner input`. No real export, checksum/row-count
claim, mapping, apply/reconciliation/rollback result or live execution is
recorded or authorized until the owner supplies and authorizes it.

## 5. EAS/Celo testnet preparation inputs

Current source has read-only chain-observation records in `kokonut_ops`
(controller-only config/receipt/reorg; opaque `rpc_ref` never resolved;
`writes_enabled` rejected; no RPC/signer/network) and core Phase 4 test-scoped
attestation state. No live chain write, signer or mainnet action is authorized.

Owner direction (27 Dec 2026): **read-only only** until the owner supplies a
complete testnet scope packet; no RPC/signer/network/contracts/finality/writes
are authorized and mainnet remains a separate gate. The scope packet form is
prepared in [owner decision forms](phase-9-owner-decision-forms.md).

Owner scope packet required before any testnet implementation (all PENDING):

- Target network choice (e.g. Celo Alfajores if owner selects; mainnet remains
  separate), chain id, RPC reference and provider boundary; no invented
  endpoints or default finality.
- Signer/controller authority, threshold/ECDSA path, key custody and
  separation; contract addresses, code/ABI, EAS schema/resolver/domain
  constants verified from source and owner; no guessed addresses/constants.
- Durable transaction intent/approval/reconciliation flow, confirmation/
  finality and reorg policy, retry/duplicate prevention, failure/confirmation
  distinction, monitoring/chain backlog, budget/cycles, incident/disable/
  rollback, independent security review and target-network test evidence.
- Human gates remain: only verified/published eligible claims may be anchored;
  no chain write without separate owner-approved PR and explicitly configured
  write scope. Mainnet remains a separate gate; no live provider is included.

## 6. Non-claims

This document records preparation scopes, recorded owner directions and
PENDING owner inputs only. Recording directions does not supply missing values:
no independent review completion, production key/cycles/recovery/controller
custody, production deployment/canary/restore/acceptance, mainnet/live chain
write, live provider, real-source import, browser acceptance, legacy deletion
or domain retirement is implemented or approved.
