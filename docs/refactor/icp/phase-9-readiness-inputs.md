# Phase 9 readiness inputs — crypto, operations, chain and import preparation

**Status:** preparation record for the owner-approved
[Phase 9 plan](phase-9-pilot-acceptance-plan.md) (26 Dec 2026). **Owner
directions were recorded 27 Dec 2026** (see below); **all unfilled owner value
fields below remain `PENDING — owner input`**. No independent cryptographic or
security review has been completed; no production key/cycles/recovery/
controller-custody approval, production deployment/canary/restore/acceptance,
mainnet/live chain write, live provider, real-source import, browser
acceptance or domain retirement is claimed or authorized.

**Owner update (28 Dec 2026):** the production EAS target is confirmed as
**Celo mainnet (chain ID 42220)** with the existing deployed EAS,
SchemaRegistry, KokonutResolver and resolver owner Safe; the production signer
path is confirmed as **ICP-native threshold ECDSA**; only scope recording and
planning are authorized, with no schema registration, resolver change, chain
configuration, deployment or live write. Verified facts and open gates are in
[EAS/Celo production scope](phase-9-eas-celo-production-scope.md). The earlier
27 Dec testnet/read-only scope-preparation posture is superseded for scope
recording only; all production gates remain open.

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
- EAS/Celo: the 27 Dec 2026 direction was **read-only only** with testnet
  scope preparation and mainnet separate. **Superseded for scope recording on
  28 Dec 2026** by the owner-confirmed Celo mainnet production scope and
  ICP-native threshold-ECDSA path; no live writes, schema registration,
  resolver change, chain configuration or deployment are authorized
  ([production scope](phase-9-eas-celo-production-scope.md),
  [owner decision forms](phase-9-owner-decision-forms.md)).

**Current baseline (updated 31 Dec 2026):** current source includes the
owner-selected Option B2 attester-verification slice merged through #539
(`4b8f0edf`), with `develop` at docs/ledger #564 (`d08d11f4`); the prior source
merge was #517 `ffd417c557cfe144d19604b825d6a0a37243fe84` (#515 Partner/Public
summary visibility storage inputs and #517 Public summary enablement/owner-only
retraction; see [exact-commit ledger](cutover-and-ledger.md), reviewed heads
through #563). Contract **265 core methods**, **26 Forms methods**, **15
provider methods** and **28 analytics methods**; historical reviewed-head core
manifest-equivalent artifact at #517 reviewed head `6149f152` (ICP foundation
run `52468058346`) is **5,270,612 bytes / 5147.1 KiB** (264 core methods), and
the Option B2 local manifest-equivalent is **5,280,974 bytes / 5157.2 KiB**
(**3034.8 KiB headroom** under the owner-approved 8192 KiB budget, raised from
5120 KiB on 28 December 2026 per
[wasm-opt-packaging.md](wasm-opt-packaging.md)); #539 reviewed head `ca2c4666`
ICP foundation run `53048726884` passed the 265-method contract check and its
`manifest-build` job built the core module `d628e547…wasm` at **5,279,775
bytes**. Forms manifest artifact is **906,437 bytes / 885.2 KiB**, provider
**779,982 bytes / 761.7 KiB**, and analytics **1,145,815 bytes / 1119.0 KiB**. The owner-confirmed Partner/Public
summary visibility and owner-only retraction scope is implemented
([scope](reporting-scope-partner-public-visibility.md),
[evidence](partner-public-summary-visibility-reporting.md)); retention/TTL/
legal-hold, partner reader identity/query and legacy parity/cutover remain
`PENDING — owner input`. Current source remains the authority for
implementation details and tests; all unfilled owner fields below remain
`PENDING — owner input`.

**Preparation artifacts refreshed/prepared 28 Dec 2026; synthetic rehearsal
re-run 29 Dec 2026 at #522 (`77aaf013`); Celo activation scope packets
prepared 30 Dec 2026:** the synthetic/disposable rehearsal was re-run at the
current head
([phase-9-synthetic-import-rehearsal.md](phase-9-synthetic-import-rehearsal.md)),
the structured per-domain real-source owner input manifest was prepared
([phase-9-owner-input-manifest.md](phase-9-owner-input-manifest.md)), and the
per-domain decision packets were refreshed to the current baseline. The
Celo production [activation plan](phase-9-eas-celo-production-activation-plan.md)
and owner-gated scope packets (schema registration, production deployment,
chain configuration/signer derivation, resolver attester authorization and
attestation execution) are planning-only; no live step is authorized. All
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
[owner decision forms](phase-9-owner-decision-forms.md). Qualitative input
options and research references for owner review (explicitly **not approved**)
are in
[owner input options proposal](phase-9-owner-input-options-proposal.md); they
introduce no numeric default and do not change any PENDING value or gate.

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

Preparation completed 28 Dec 2026; synthetic/disposable rehearsal refreshed
29 Dec 2026 at #522 (`77aaf013`): the rehearsal was run at the current head
([phase-9-synthetic-import-rehearsal.md](phase-9-synthetic-import-rehearsal.md),
ten synthetic fixtures valid and the `kokonut-import` kernel drill passing),
and the structured per-domain owner input manifest was prepared in
[phase-9-owner-input-manifest.md](phase-9-owner-input-manifest.md) with every
real-source field `PENDING — owner input`. No real export, checksum/row-count
claim, mapping, apply/reconciliation/rollback result or live execution is
recorded or authorized until the owner supplies and authorizes it.

## 5. EAS/Celo production preparation inputs

Current source has read-only chain-observation records in `kokonut_ops`
(controller-only config/receipt/reorg; opaque `rpc_ref` never resolved;
`writes_enabled` rejected; no RPC/signer/network) and core Phase 4 attestation
state. No live chain write, schema registration, signer authorization or
deployment is authorized.

Owner update (28 Dec 2026): **Celo mainnet production scope confirmed** and
**ICP-native threshold ECDSA** selected; scope recording/planning only. The
production scope record is
[phase-9-eas-celo-production-scope.md](phase-9-eas-celo-production-scope.md)
and Form 4 is updated in
[owner decision forms](phase-9-owner-decision-forms.md). Read-only verification
at Celo mainnet block `86609622` confirmed chain ID `42220`, code at EAS
`0x72E1d8ccf5299fb36fEfD8CC4394B8ef7e98Af92`, SchemaRegistry
`0x5ece93bE4BDCF293Ed61FA78698B594F2135AF34` and KokonutResolver
`0x6E1502c7a14b45aba5FC420dC92C1E3b38BD79Ad`, resolver owner Safe
`0x03779B674CbCBfc0B801c4cAc9DFaC8aACbbD5c5`, deployer/Safe allowed
attesters, all seven recorded legacy schemas, and that the new closed
`Kokonut Metric` schema UID
`0x1730e3bcbd1165c460d3f1b37be6be20598c4cde5f7fadadefa6722fd8a14e7e` is **not
registered**. Code SHA-256 hashes and the observed Safe threshold 1-of-3
security review input are recorded there; owner acknowledged the temporary
1-of-3 threshold on 28 Dec 2026 as a development-velocity choice and plans to
change it later, with no change made here. No secret value is recorded.

The source-enforced ordering, owner-gated steps, evidence fields and stop
conditions are in the
[Celo mainnet production activation plan](phase-9-eas-celo-production-activation-plan.md)
(planning only; no live step authorized). The owner-approval scope packet for
the first live step is
[Celo mainnet Kokonut Metric schema registration scope](phase-9-eas-celo-schema-registration-scope.md)
(owner approval required; not authorized or executed). The owner-approval
scope packet for chain configuration, verification and signer derivation is
[Celo mainnet chain configuration and signer scope](phase-9-eas-celo-chain-config-and-signer-scope.md)
(owner approval required; not authorized or executed). The owner-approval
scope packet for the resolver Safe `addAttester(signer)` action is
[Celo mainnet resolver attester scope](phase-9-eas-celo-resolver-attester-scope.md)
(owner approval required; not authorized or executed). The owner-approval
scope packet for production canister deployment/upgrade is
[Celo mainnet production deployment scope](phase-9-eas-celo-production-deployment-scope.md)
(owner approval required; not authorized or executed). The owner-approval
scope packet for the first live attestation request, signing, submission and
reconciliation is
[Celo mainnet attestation execution scope](phase-9-eas-celo-attestation-execution-scope.md)
(owner approval required; not authorized or executed). The
[Celo mainnet attester-verification scope](phase-9-eas-celo-attester-verification-scope.md)
records owner-selected Option B2 (31 Dec 2026), implemented and merged in
#539: controller-only `verify_attestation_attester` plus fresh resolver
attester checks on sign/submit, while raw-tx disclosure via
`get_my_attestation_signature` remains unchanged; no live action is authorized.

Production inputs still PENDING or separately gated:

- Production RPC provider/SLA/failover boundary; read-only verification used
  public `https://forno.celo.org`, and no default finality is invented.
- Required confirmations/finality/reorg policy; source accepts explicit
  `required_confirmations` 1–10,000 and Celo L2 finality follows finalized L1
  origins (roughly two Ethereum epochs, about 12.8 minutes).
- Schema registration (separate owner-approved live transaction), canister
  signer derivation/address authorization by resolver owner Safe (including
  Safe threshold/ownership review), production `key_1`/`production_mode`,
  controller custody, cycles funding/headroom, monitoring/incident/disable/
  rollback, independent security/cryptographic review and target-network test
  evidence.
- Human gates remain: core accepts only a `Verified` metric with non-null
  value, required period bounds, explicit public consent, non-empty public
  summary and owner publisher distinct from the reviewer (no separate Published
  metric status); no chain write without separate owner-approved PR, configured
  write scope and owner-only `DEPLOY_CONFIRM=yes` at actual deployment. No live
  provider or private key in canister/repo/CI/logs/agent context is included.

## 6. Non-claims

This document records preparation scopes, recorded owner directions and
PENDING owner inputs only. Recording directions does not supply missing values:
no independent review completion, production key/cycles/recovery/controller
custody, production deployment/canary/restore/acceptance, mainnet/live chain
write, live provider, real-source import, browser acceptance, legacy deletion
or domain retirement is implemented or approved.
