# Phase 9 owner defaults and off-repo artifact reference proposal

**Status:** preparation proposal prepared 29 Dec 2026 for owner review. **No
value in this document is an owner decision, approved threshold, SLA, RPO/RTO,
key policy or production authorization.** [Owner decision forms](phase-9-owner-decision-forms.md)
Forms 1–4, [readiness inputs](phase-9-readiness-inputs.md),
[owner input manifest](phase-9-owner-input-manifest.md) and the
[production scope](phase-9-eas-celo-production-scope.md) remain
`PENDING — owner input` until the owner records confirmation or modifications.
This proposal adds no source, schema, Candid, binding, runtime, deployment,
chain write, real-source import, secret, private data, retention rule or
acceptance claim. Every existing owner gate remains open.

The purpose is to give the owner concrete, researched starting points instead
of blank fields. Each value below is labelled **proposed**; the owner may
confirm, replace or reject each item separately in an owner-authored record or
PR. Confirmation of one item does not approve any other item or gate.

## 1. Form 1 — operational readiness proposed starting points

Current source facts used for calibration: `kokonut_ops` `ResourceBudget`
supports owner-supplied `warning_basis_points` and reports `Ok`/`Warning`/
`Critical` without delivering alerts or executing top-ups; the pure-kernel test
fixture uses `warning_basis_points = 8_000`; `ResourceBudget` has no production
defaults. Official ICP resource limits (accessed 29 Dec 2026) list 40 billion
instructions per update/timer/heartbeat, 5 billion per query, 300 billion per
install/upgrade, 4 GiB Wasm heap, 500 GiB stable memory and 100 MiB total Wasm
size per canister; the repository self-imposed core Wasm budget is **8192
KiB**.

| Input | Proposed starting value (NOT approved) | Rationale / source | Still PENDING before approval |
|---|---|---|---|
| Resource budget warning policy | `warning_basis_points = 8_000` (Warning at 80% of the owner-set limit; Critical at 100%) for every `ResourceBudget` | Existing `ResourceBudget` evaluator and test fixture pattern; no protocol threshold is implied | Owner-set limits for each resource |
| Cycles monitoring and runway | Target balance **90 days** of trailing 7-day median burn; Warning at **30 days** remaining runway; Critical at **7 days** remaining runway | Runway framing avoids treating a raw cycle balance as meaningful across burn variance; no source default exists | Initial funded balance, daily burn observation and final runway values after production-like observation |
| Top-up policy | No automatic top-up; requester and approver must be distinct controllers; proposed `TopUpPolicy` cooldown **24 hours**; owner supplies allowlisted canisters and min/max amounts | `kokonut_ops` already stores immutable policies/requests and rejects self-approval; cooldown is not enforced without an execution/observation path | Allowlisted canisters, min/max amounts, actual cooldown and funding source |
| Instruction and error alerts | Warning at **50%** and Critical at **80%** of the official per-call ceiling (update/timer/heartbeat **40B** instructions; query **5B**); any trap, unexpected error rate increase, upgrade failure or Wasm-hash mismatch is Critical | Official ICP resource limits above; exact protocol values are ceilings, not targets | Owner-approved per-call limits after canary observation |
| Stable-memory and heap alerts | Warning at 80% and Critical at 100% of owner-set resource limits; repository core Wasm gate remains **8192 KiB** | Same 80% warning pattern; official 4 GiB heap / 500 GiB stable limits are hard ceilings, not budgets | Owner-set stable-memory and heap budgets based on production-like growth |
| Alert delivery and escalation | Two independent delivery channels (primary and backup); Critical notifications go to both immediately; Warning notifications go to primary; incident owner owns stop-write/rollback decision | Reduces single-channel failure; no channel, contact or acknowledgement SLA is configured by this proposal | Channel names, contact paths, on-call/incident owner, acknowledgement targets |
| Workflow outbox backlog | Warning when oldest non-terminal event is **> 5 minutes** old or an organization has **> 100** non-terminal events; Critical on any `DeadLettered` event, unreclaimed expired lease, or oldest non-terminal event **> 30 minutes** | Current core retry policy is 3 attempts with 1 s initial backoff and 60 s cap; `MAX_WORKFLOW_SWEEP` emits at most 50 due events per timer tick; 5 minutes exceeds the bounded retry window | Final thresholds after production-like observation; permanent terminal policy remains owner-only |
| Chain backlog | Warning when a submission remains `Submitted`/pending **> 30 minutes**; Critical **> 2 hours**, any configured reorg record or failed chain verification | Celo L2 settlement expectation is roughly two Ethereum epochs (~12.8 minutes) per the [production scope](phase-9-eas-celo-production-scope.md); these time-backlog thresholds are operational proposals, not a finality proof, and must be adjusted to the confirmed finality policy below | Final confirmation/finality policy and monitoring owner |
| Provider backlog | **Not configured while providers remain sandbox-only**; no live-provider monitoring claim is proposed | OD-08 remains sandbox-only/live-deferred; no live provider exists to monitor | Separate live-provider scope, threshold and monitoring decision if later approved |
| Evidence integrity and growth | Weekly review of audit high-water marks and stable-memory growth, plus after every upgrade or restore; any unexplained count/audit/idempotency discrepancy is Critical | Aligns with existing upgrade/restore evidence fields and append-only audit behavior | Owner review cadence and retention/legal-hold policy (not approved here) |
| Secret store and reference handling | Keep encrypted SOPS+age files in the repository for non-runtime configuration and host-staged per-service environment files mode `0440` owned by `root:10001`; reference secrets only, never values | Existing deployment practice recorded in [AGENTS.md](../../../AGENTS.md) and deployment docs; no production store selection is made here | Owner-approved production secret store, reference names/paths and access approvers |
| Backup/restore rehearsal scope | First an exact-head disposable/local restore evidence run, then an owner-authorized isolated production-like rehearsal; capture observed timestamps, record/audit counts, idempotency/replay and discarded-branch reconciliation; proposed cadence before cutover, quarterly thereafter and after every migration/upgrade | Existing [canary/recovery](phase-7-canary-recovery.md) and [production readiness](production-readiness-evidence.md) templates already define observed-fact fields; no RPO/RTO target is invented | Owner-authorized production-like scope, storage references, observed RPO/RTO and stop/repeat/proceed decision |
| Canary scope | Synthetic Adelphi identity/location and synthetic data only; begin with read/review/report paths plus one bounded mutation path; minimum **72-hour** observation before the owner's continuation decision; use existing abort triggers | Matches owner direction (synthetic only) and existing canary runbook; 72 hours is a proposed minimum, not an SLA | Owner-selected domains, rollback window, abort contacts, incident/communications owner and separate deployment authorization |
| Independent reviewers | Four review scopes: security, cryptography, domain, operations; reviewers independent of implementation, frozen exact head/file hashes, findings plus disposition and re-review references | Matches [independent review package](independent-review-package-2026-12-27.md) and [production readiness evidence](production-readiness-evidence.md) §4 | Names, engagement date, exact heads and findings remain PENDING; engagement remains deferred by owner |

## 2. Form 2 — crypto, recovery, controller custody and offline queue proposed starting points

Current source facts: `VetKeyConfig::default()` uses `test_key_1` in
non-production mode with `max_cycles_per_derivation = 30_000_000_000`,
`max_cycles_per_window = 1_000_000_000_000` and `window_seconds = 86_400`;
`production_mode=true` requires `key_1`; `kokonut_ops` controller policy,
break-glass and ownership-transfer records require independent controller
approvals but do not execute actions. The offline queue uses PBKDF2-SHA-256
with 250,000 iterations, a 128-bit salt, AES-256-GCM and a verifier check;
passphrase/key are not persisted.

| Input | Proposed starting value (NOT approved) | Rationale / source | Still PENDING before approval |
|---|---|---|---|
| Production key policy | `production_mode = true`, `key_name = key_1`; start with the source default cycle budgets **30,000,000,000 cycles per derivation** and **1,000,000,000,000 cycles per rolling 86,400-second window**, then verify against target-subnet cost/headroom and independent review | Directly uses `VetKeyConfig::default()` values as a starting point rather than inventing new numbers; production mode requires `key_1` | Owner approval of budgets, target-network/subnet verification, cycle funding, and final key-version migration approach |
| Key-version migration | No in-place re-keying; preserve old ciphertext/payload IDs and define any re-encryption as a separate reviewed migration with source and destination policy | Matches [vetKeys threat model](phase-7-vetkeys-threat-model.md) key-lifecycle requirements | Owner-selected migration approach if key versions change |
| Recovery principal | Distinct named recovery custodian/group, not the day-to-day organization owner; one organization scope per policy; recovery case evidence stays off-chain as a digest; proposed grant expiry **24 hours** with renewal requiring fresh controller approval and audit; revoke after use | Source supports controller-attested per-organization recovery policy with expiry/revocation and no universal key | Exact recovery principal, group threshold, case schema, incident severity/contacts and off-chain procedure |
| Controller custody and threshold | **2-of-3 independent controller approvals** for controller policy, break-glass and ownership transfer; no single person controls more than one controller identity; independent approvers; off-chain custody and recovery references; break-glass drill before production | Common threshold control consistent with independent-approval source behavior; resolver Safe's observed 1-of-3 threshold is a separate Celo custody observation already acknowledged as temporary by the owner | Final controller inventory, identities, threshold, custody references, availability, conflict-of-interest declarations and drill evidence |
| Ownership transfer | Same independent threshold; disposable/staging dry-run first; verify new owner principal, membership correction, audit, old-owner rollback plan and separate owner approval/execution | `kokonut_ops` only records requests and never executes; existing recovery docs require dry-run and rollback | Dry-run evidence, exact authorization semantics and execution owner |
| Offline queue unrecoverable passphrase | Proposed policy: no passphrase escrow or queue key recovery; if the passphrase is lost, require explicit user confirmation of data loss before clearing the local encrypted queue and allow re-enrollment of a new passphrase; keep existing KDF parameters (PBKDF2-SHA-256 250,000 iterations, 128-bit salt, AES-256-GCM, minimum 12-character passphrase) and standard observation sync as directed | Matches existing non-escrow design and verifier check; avoids weakening KDF or persisting passphrases | Owner confirmation of user-facing reset/confirmation wording and whether any device-admin recovery is permitted |
| Encrypted-observation/vetKeys offline sync | Remain **deferred**; no new offline-sync key policy is proposed | Owner direction 27 Dec 2026 keeps standard observation sync for the pilot; encrypted offline sync and binary media deferred | Separate future scope, independent review and key/recovery decision |

## 3. Form 3 — OD-01 real-source import and off-repo artifact reference proposal

Owner direction remains synthetic/disposable only. The following import process
defaults are proposed for the eventual owner-authorized import manifest; they
authorize no source connection, export or apply.

| Input | Proposed starting value (NOT approved) | Rationale / source | Still PENDING before approval |
|---|---|---|---|
| Record classification default | Synthetic fixtures only by default; `owner-provided-pilot` requires separate owner approval and private-data boundary; `operational` records require a separately approved live-import gate | Matches existing synthetic-only posture and [owner input manifest](phase-9-owner-input-manifest.md) | Source environment identity, classification and import approval |
| Source window and identity | ISO-8601 UTC source version/window; checksum is SHA-256 of the canonical export bytes; row count is the exact observed count; no checksum or count is claimed until supplied; proposed source-id convention `<domain>-<source-system>-<yyyy-mm-dd>` | Existing `kokonut-import` source metadata contract requires explicit source id/version/checksum/row count; convention is only a placeholder format | Actual source id, source version/window, source environment, tenant/organization/location scope, checksum and row count |
| Mapping and conflict policy | Explicit field/target mapping; reject unknown columns; deterministic duplicate/conflict/reject handling with counts; reject conflicting target IDs rather than partial overwrite; canonical payload/source digest rules per existing `kokonut-import` kernel; no partial writes | Existing `candidate-import`/`kokonut-import` kernel requires explicit mapping, checksum and dry-run, and rejects self-approval | Concrete field mappings, target-conflict choices and duplicate policy for each domain |
| Dry-run and approval | Dry-run before any apply; independent approver distinct from requester; record accepted/rejected/conflict counts; separate owner sign-off before live execution | Kernel enforces requester/approver separation and dry-run gate | Actual dry-run counts, approver identity and owner live sign-off |
| Apply, reconciliation and rollback | Apply only after approved dry-run; reconcile applied records and counts; rollback through the existing tombstone/replay path; record backup/restore reference and observed results; no partial-write claim until observed | Existing `kokonut-import` behavior and [synthetic rehearsal](phase-9-synthetic-import-rehearsal.md) | Actual apply/reconciliation evidence, rollback proof and backup reference |
| Off-repo artifact reference format | Use an owner-supplied approved store alias with a structured reference containing: `artifact_ref` (opaque reference; no credential/query string), `sha256` (64 lowercase hex), `size_bytes`, `created_at_utc` (RFC 3339), `classification`, `access_owner` (role/principal) and `retention_or_legal_hold_ref`; suggested placeholder shape `${APPROVED_STORE_ALIAS}/${ENVIRONMENT}/${SOURCE_SYSTEM}/${DOMAIN}/${ARTIFACT_ID}` | Stores only references/digests/counts in the repository; never raw private data, secrets or private source rows | **Actual store alias, location/URI, names, retention reference and access approvers must be supplied by the owner; no names/locations are invented here** |

The off-repo reference shape is a placeholder template only. This repository
must contain no real secret values, credentials, private keys, private source
extracts or raw private evidence. Any owner-provided store reference remains a
reference, never a credential-bearing URL.

## 4. Form 4 — remaining EAS/Celo production scope proposed starting points

Confirmed facts remain as recorded in
[EAS/Celo production scope](phase-9-eas-celo-production-scope.md): Celo mainnet
chain ID `42220`, EAS/SchemaRegistry/KokonutResolver addresses and code hashes,
ICP-native threshold ECDSA path, all seven legacy schemas registered, new
`Kokonut Metric` schema not registered, resolver owner Safe observed 1-of-3
threshold acknowledged as temporary, and no live write authorized. The
remaining default proposals are:

| Input | Proposed starting value (NOT approved) | Rationale / source | Still PENDING before approval |
|---|---|---|---|
| Required confirmations / finality | Proposed **local block-depth/elapsed-time heuristic only**: `required_confirmations = 800` local Celo L2 blocks (~13 minutes 20 seconds at the reported 1-second block time). This is **not** an approximation or proof of Ethereum/Celo finality. The production policy must separately derive confirmation from the relevant settlement signal (e.g., finalized L1 origin / sequencer, batcher, proposer, EigenDA or Ethereum finality through an owner-approved read path) or the owner/reviewer must explicitly accept a local-depth-only delay policy | Source computes confirmations only as `latest_block - receipt_block + 1` and accepts 1–10,000 with no default; the [Celo specification](https://specs.celo.org/) describes finality depending on the sequencer, batcher, proposer, EigenDA or ultimately Ethereum; the [production scope](phase-9-eas-celo-production-scope.md) records roughly two Ethereum epochs (~12.8 minutes) as an L1-finalization trade-off, not something 800 local blocks guarantee | Owner/reviewer-approved settlement/finality policy, whether an implementation change/read path for finalized-origin/finalized-block observation is required, reorg response and target-network test evidence |
| RPC/provider boundary | Primary public `https://forno.celo.org` (already used for read-only verification) plus an owner-selected second public HTTPS Celo mainnet endpoint as fallback; no credential-bearing URL/header per source constraint; verify chain ID/block height and record provider rate-limit/SLA references | Source requires public HTTPS RPC with no credentials or API-key headers; Forno is the observed read-only endpoint; no SLA is assumed | Owner-selected fallback provider, availability/rate-limit SLA and failover acceptance |
| Chain monitoring and incident policy | Use Form 1 proposed thresholds: pending submission Warning >30 minutes, Critical >2 hours, Critical on reorg record or failed chain verification; record every transaction hash/receipt/reorg and stop writes on unexpected discrepancy; rollback/incident owner named by owner | Aligned to the ~12.8-minute Celo settlement expectation recorded in the production scope and existing production readiness templates; thresholds are operational backlog proposals, not finality proof; no live monitoring claim | Monitoring owner/contact path, rollback window, abort triggers and production canary authorization |
| Resolver Safe threshold | Recommend owner re-evaluate raising resolver owner Safe from observed 1-of-3 to **2-of-3** before production; this is a recommendation only, not a chain change | Owner acknowledged 1-of-3 as temporary development-velocity choice on 28 Dec 2026; production treasury/control hygiene favors independent threshold approval | Owner decision on Safe threshold/owners and separate owner-approved execution if changed |
| Schema registration and signer authorization | Follow the six-step sequence already recorded in production scope §4: owner-approved `Kokonut Metric` registration and UID verification; deploy/derive ICP threshold-ECDSA signer; owner-approved resolver `addAttester`; controller-only chain configuration with `production_mode=true`/`key_1`; chain verification; separate attestation run approval | Existing production scope sequence; no live transaction is performed or authorized by this proposal | Separate owner-approved PR/execution for each live step, configured write scope and `DEPLOY_CONFIRM=yes` at deployment time |
| Independent review and target-network evidence | Complete independent security/cryptographic/domain/operations review before live writes; use read-only production verification plus disposable PocketIC/EVM-RPC tests; record exact heads, hashes and observed results | Existing review package/readiness inputs require independent human review; no completion claimed | Named reviewers, frozen exact heads/files, findings/disposition and target-network test evidence |

## 5. How the owner can confirm or change these proposals

1. Record decisions per item in an owner-authored record or owner-approved PR,
   citing this proposal and any changes. Do not edit a form from PENDING to an
   approved value without owner confirmation.
2. For Form 3, supply the missing actual off-repo store alias, location/URI,
   access approver, retention/legal-hold reference and per-domain manifest
   fields; placeholders above are not real references.
3. Keep every unmade gate open: no production key/cycles/recovery/controller
   custody, schema registration, resolver change, live chain write, real-source
   import, browser acceptance, deployment, `DEPLOY_CONFIRM=yes`, retention/TTL/
   legal-hold threshold, reporting parity/cutover, legacy deletion or domain
   retirement is authorized by this proposal.
4. If any proposal is rejected, record the replacement separately; the blank
   form fields remain `PENDING — owner input` until then.

## 6. Sources and related records

- Official ICP resource limits (accessed 29 Dec 2026):
  <https://docs.internetcomputer.org/references/resource-limits>
- [Cycle and resource operations](cycle-operations.md) — `ResourceBudget`,
  top-up and controller-policy source facts; no defaults.
- [Phase 7 vetKeys threat model](phase-7-vetkeys-threat-model.md) and
  [vetKeys evaluation](vetkeys-evaluation.md) — key policy, recovery,
  revocation and production open gates.
- [EAS/Celo production scope](phase-9-eas-celo-production-scope.md) — verified
  production facts and live-write sequence.
- [Phase 7 canary, restore and incident rehearsal](phase-7-canary-recovery.md)
  and [production readiness evidence](production-readiness-evidence.md) —
  observed-fact fields and owner-gated templates.
- [Phase 9 owner decision forms](phase-9-owner-decision-forms.md),
  [readiness inputs](phase-9-readiness-inputs.md) and
  [owner input manifest](phase-9-owner-input-manifest.md) — PENDING owner
  fields.
- [Celo L2 launch forum post](https://forum.celo.org/t/returning-home-to-ethereum-the-launch-of-celo-l2-mainnet/10466)
  — reported 1-second Celo L2 block time (read-only research reference).
- [Celo specification](https://specs.celo.org/) — Celo L2 finality dependencies
  (sequencer, batcher, proposer, EigenDA and Ethereum settlement; read-only
  research reference).

## 7. Non-claims

This document is a default proposal, not an owner decision record, approval,
SLA, RPO/RTO, production policy or acceptance evidence. It adds no code,
schema, Candid, binding, frontend, deployment, secret, import, live chain
action, retention/TTL/legal-hold threshold, browser acceptance, parity/cutover
or domain retirement. All existing owner gates remain open.
