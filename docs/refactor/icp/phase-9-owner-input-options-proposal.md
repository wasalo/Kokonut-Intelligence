# Phase 9 owner decision input options and off-repo artifact reference proposal

**Status:** preparation proposal prepared 29 Dec 2026 for owner review. **This
document records decision dimensions, qualitative options, existing source
facts and research references only. It deliberately introduces no numeric
budget, threshold, runway, duration, quorum, confirmation count or default.**
The remaining unfilled owner inputs and gates in
[Owner decision forms](phase-9-owner-decision-forms.md) Forms 1–4,
[readiness inputs](phase-9-readiness-inputs.md),
[owner input manifest](phase-9-owner-input-manifest.md) and the
[production scope](phase-9-eas-celo-production-scope.md) remain
`PENDING — owner input` until the owner records values; the already confirmed
Celo mainnet production scope facts and ICP-native threshold-ECDSA path in the
production scope record are not reopened or made undecided by this proposal.
The owner records all numeric values in an owner-authored record or
owner-approved PR; nothing here is an approval, SLA, RPO/RTO, key policy or
production authorization.

This proposal adds no source, schema, Candid, binding, runtime, deployment,
chain write, real-source import, secret, private data, retention rule or
acceptance claim. Every existing owner gate remains open. Confirming one item
does not approve any other item or gate.

## 1. Form 1 — operational readiness input options

Existing source facts: `kokonut_ops` `ResourceBudget` takes owner-supplied
`warning_basis_points` and limits and reports `Ok`/`Warning`/`Critical`
without delivering alerts or executing top-ups; the evaluator has no production
defaults. `TopUpPolicy`/`TopUpRequest` records enforce allowlists, bounds and
requester/approver separation but do not execute transfers or enforce cooldown
without an observation path. The repository self-imposed core Wasm budget is
the owner-approved gate in [wasm-opt-packaging.md](wasm-opt-packaging.md); the
official protocol ceilings are external facts in
[ICP resource limits](https://docs.internetcomputer.org/references/resource-limits),
not proposed budgets.

| Input | Qualitative options / recommendation (no numeric value proposed) | Source fact / rationale | Owner must record |
|---|---|---|---|
| Resource budget warning policy | Define a `ResourceBudget` for each monitored resource using owner-set limits and warning level; choose `warning_basis_points` and limit together when recording the value | Evaluator supports owner-supplied limits and warning basis points; test fixture values are test-only, not production defaults | `warning_basis_points` and limit for each resource; whether Warning/Critical semantics are usage-against-limit or remaining-runway-based |
| Cycles monitoring and runway | Use runway-based monitoring (remaining balance vs observed burn) or fixed-balance thresholds; owner chooses target balance, warning level and critical level; no automatic top-up | Source has no production cycle budget; runway framing makes low-water alerts meaningful across burn variance | Target balance, warning/critical runway or balance values, burn observation window, funding source |
| Top-up policy | Keep manual, independently approved top-up requests; owner chooses allowlisted canisters, amount bounds and cooldown; requester cannot approve own request | `kokonut_ops` already rejects self-approval and stores immutable policy inputs; cooldown is not enforced until an execution/observation path exists | Allowlisted canisters, min/max amounts, cooldown, funding source and whether an execution path is ever approved |
| Instruction and error alerts | Set owner-approved per-call/observed limits below official protocol ceilings; alert as an owner-chosen fraction of those limits; any trap, unexpected error-rate increase, upgrade failure or Wasm-hash mismatch is a critical event | Official resource limits are hard protocol ceilings, not targets; current source has no production alert limits | Per-call/observed limits, warning/critical ratios, trap/error escalation rule |
| Stable-memory and heap alerts | Set owner-approved stable-memory and heap budgets from observed production-like growth; map warning/critical levels to owner-set fractions of those budgets; keep the existing core Wasm gate unchanged | Official heap/stable limits are hard ceilings, not budgets; core Wasm gate is owner-approved | Stable-memory and heap budgets, warning/critical levels, growth observation window |
| Alert delivery and escalation | Use primary and backup delivery channels; route Critical and Warning events according to an owner-approved severity matrix; name an incident owner for stop-write/rollback decisions | No delivery channel or contact is configured by the agent; no acknowledgement SLA is assumed | Channel names/configuration references, contact paths, on-call/incident owner, severity routing and acknowledgement expectations |
| Workflow outbox backlog | Alert on any `DeadLettered` event or unreclaimed expired lease; warn when oldest non-terminal event or organization backlog exceeds an owner-set threshold measured against observed retry/sweep behavior; keep existing terminal replay/discard controls | Current source bounds retry attempts/backoff and per-tick sweep, so thresholds should be chosen after observing production-like behavior; permanent terminal policy remains owner-only | Backlog count, oldest-pending age, provider/chain thresholds appropriate to enabled components |
| Chain backlog | Set pending-submission warning/critical age from the confirmed finality policy; treat any configured reorg record or failed chain verification as critical; stop writes on unexpected discrepancy | Celo settlement timing and reorg handling are owner/reviewer decisions; existing production scope records open finality policy | Pending-age thresholds, reorg response, monitoring owner and relationship to nonce/replacement policy |
| Provider backlog | Keep unconfigured while providers remain sandbox-only; no live-provider monitoring is proposed | OD-08 remains sandbox-only/live-deferred; no live provider exists to monitor | Separate live-provider scope/threshold decision only if later approved |
| Evidence integrity and growth | Review audit high-water marks and stable-memory growth on an owner-set cadence and after upgrades/restores; treat unexplained count/audit/idempotency discrepancies as critical | Aligns with existing upgrade/restore evidence fields and append-only audit; no retention cadence is invented | Review cadence, escalation path and any retention/legal-hold policy (separate gate) |
| Secret store and reference handling | Keep encrypted SOPS+age repository files for non-runtime configuration and host-staged per-service environment files following existing deployment practice; reference secrets only, never values | Existing deployment practice recorded in [AGENTS.md](../../../AGENTS.md) and deployment docs; no production store is selected here | Owner-approved production secret store, reference names/paths, access approvers and rotation procedure |
| Backup/restore rehearsal scope | First run exact-head disposable/local restore evidence, then an owner-authorized isolated production-like rehearsal; record observed timestamps, record/audit counts, idempotency/replay and discarded-branch reconciliation; choose rehearsal cadence | Existing [canary/recovery](phase-7-canary-recovery.md) and [production readiness](production-readiness-evidence.md) templates define observed-fact fields; no RPO/RTO target is invented | Authorized scope, storage references, observed RPO/RTO, cadence and stop/repeat/proceed decision |
| Canary scope | Use a synthetic Adelphi identity/location and synthetic data only; begin with read/review/report paths plus a bounded mutation path; choose observation duration and rollback window; use existing abort triggers | Matches owner synthetic-only direction and existing canary runbook; no duration or SLA is proposed | Domains, rollback window, abort contacts, observation duration, incident/communications owner and separate deployment authorization |
| Independent reviewers | Assign independent security, cryptography, domain and operations review scopes; freeze exact head/file hashes; require findings, disposition and re-review references | Matches [independent review package](independent-review-package-2026-12-27.md) and [production readiness evidence](production-readiness-evidence.md) | Reviewer names, engagement date, exact heads/files, findings and disposition; engagement remains deferred by owner |

## 2. Form 2 — crypto, recovery, controller custody and offline queue options

Existing source facts: `production_mode=true` requires `key_1`; the source
permits `test_key_1`/`dfx_test_key`/`key_1`, has per-call and rolling-window
cycle reservation checks and ships non-production defaults; no production
budget is approved. `kokonut_ops` controller policy, break-glass and
ownership-transfer records require independent controller approvals but do not
execute actions. The offline queue uses PBKDF2-SHA-256, AES-256-GCM, a verifier
check and existing parameter bounds; passphrase/key are not persisted.

| Input | Qualitative options / recommendation (no numeric value proposed) | Source fact / rationale | Owner must record |
|---|---|---|---|
| Production key policy | When production vetKeys is approved, require `production_mode=true` and `key_1`; owner sets per-derivation and rolling-window cycle budgets and funding after target-network cost/headroom verification and independent review; do not treat source non-production defaults as production policy | Source enforces `key_1` in production mode and fails closed when budgets are exceeded; no production budget is approved | Key budgets, funding plan, target-network/subnet verification, key-version migration approach |
| Key-version migration | No in-place re-keying; preserve old ciphertext/payload IDs and define any re-encryption as a separate reviewed migration with source and destination policy | Matches [vetKeys threat model](phase-7-vetkeys-threat-model.md) key-lifecycle requirements | Migration approach if key versions change |
| Recovery principal | Choose a distinct named recovery custodian/group rather than the day-to-day organization owner; one organization scope per policy; keep recovery case evidence off-chain as a digest; use expiring grants with fresh controller approval and audit, then revoke after use | Source supports controller-attested per-organization recovery policy with expiry/revocation and no universal key | Principal/group, threshold, case schema, incident severity/contacts, grant lifetime and off-chain procedure |
| Controller custody and threshold | Require independent controller approvals meeting an owner-set threshold for controller policy, break-glass and ownership transfer; avoid single-person control of multiple controller identities; record off-chain custody/recovery references and complete a break-glass drill before production | Source enforces threshold and independent approvals; resolver Safe threshold is a separate Celo custody observation already acknowledged as temporary by the owner | Controller inventory/identities, threshold, custody references, availability, conflict-of-interest declarations and drill evidence |
| Ownership transfer | Use the same owner-set independent threshold; disposable/staging dry-run first; verify new owner principal, membership correction, audit, old-owner rollback plan and separate owner approval/execution | `kokonut_ops` only records requests and never executes; existing recovery docs require dry-run and rollback | Dry-run evidence, authorization semantics and execution owner |
| Offline queue unrecoverable passphrase | Keep no passphrase escrow or queue key recovery; if the passphrase is lost, require explicit user confirmation of data loss before clearing the local encrypted queue and allow re-enrollment; keep existing KDF/passphrase parameter bounds and standard observation sync as directed | Matches existing non-escrow design and verifier check; avoids weakening KDF or persisting passphrases | User-facing reset/confirmation wording and whether any device-admin recovery is permitted |
| Encrypted-observation/vetKeys offline sync | Remain deferred; no new offline-sync key policy is proposed | Owner direction 27 Dec 2026 keeps standard observation sync for the pilot; encrypted offline sync and binary media deferred | Separate future scope, independent review and key/recovery decision |

## 3. Form 3 — OD-01 real-source import and off-repo artifact reference options

Owner direction remains synthetic/disposable only. The following are
process-level options for an eventual owner-authorized import manifest; they
authorize no source connection, export or apply and introduce no numeric
budget or threshold.

| Input | Qualitative options / recommendation | Source fact / rationale | Owner must record |
|---|---|---|---|
| Record classification | Synthetic fixtures by default; `owner-provided-pilot` requires separate owner approval and private-data boundary; `operational` records require a separately approved live-import gate | Matches synthetic-only posture and [owner input manifest](phase-9-owner-input-manifest.md) | Source environment identity, classification and import approval |
| Source window and identity | Use explicit ISO-8601 UTC source version/window, exact checksum of canonical export bytes and exact observed row count; do not claim a checksum or count until supplied; source-id convention can be owner-supplied | Existing `kokonut-import` contract requires explicit source id/version/checksum/row count | Actual source id, version/window, environment, tenant/organization/location scope, checksum and row count |
| Mapping and conflict policy | Require explicit field/target mapping; reject unknown columns; define deterministic duplicate/conflict/reject handling with counts; reject conflicting target IDs rather than partial overwrite; follow existing canonical digest rules; no partial writes | Existing `candidate-import`/`kokonut-import` kernel requires explicit mapping, checksum and dry-run and rejects self-approval | Concrete field mappings, target-conflict choices and duplicate policy per domain |
| Dry-run and approval | Dry-run before any apply; independent approver distinct from requester; record accepted/rejected/conflict counts and separate owner sign-off before live execution | Kernel enforces requester/approver separation and dry-run gate | Actual dry-run counts, approver identity and owner live sign-off |
| Apply, reconciliation and rollback | Apply only after approved dry-run; reconcile applied records/counts; rollback through existing tombstone/replay path; record backup/restore reference and observed results; no partial-write claim until observed | Existing `kokonut-import` behavior and [synthetic rehearsal](phase-9-synthetic-import-rehearsal.md) | Actual apply/reconciliation evidence, rollback proof and backup reference |
| Off-repo artifact reference format | Require an owner-supplied approved store alias and structured reference fields: `artifact_ref` (opaque reference; no credential/query string), declared checksum/digest per source contract, `size_bytes`, `created_at_utc`, `classification`, `access_owner` (role/principal) and `retention_or_legal_hold_ref`; suggested placeholder shape `${APPROVED_STORE_ALIAS}/${ENVIRONMENT}/${SOURCE_SYSTEM}/${DOMAIN}/${ARTIFACT_ID}` (placeholder only) | Stores only references/digests/counts in the repository; never raw private data, secrets or private source rows | **Actual store alias, location/URI, names, retention reference and access approvers must be supplied by the owner; no names/locations are invented here** |

The off-repo reference shape is a placeholder template only. This repository
must contain no real secret values, credentials, private keys, private source
extracts or raw private evidence. Any owner-provided store reference remains a
reference, never a credential-bearing URL.

## 4. Form 4 — remaining EAS/Celo production scope options

Confirmed facts remain as recorded in
[EAS/Celo production scope](phase-9-eas-celo-production-scope.md): Celo mainnet
chain ID `42220`, EAS/SchemaRegistry/KokonutResolver addresses and code hashes,
ICP-native threshold ECDSA path, all seven legacy schemas registered, new
`Kokonut Metric` schema not registered, resolver owner Safe observed 1-of-3
threshold acknowledged as temporary, and no live write authorized. No
confirmation count, duration, quorum or threshold is proposed here.

| Input | Qualitative options / recommendation | Source fact / rationale | Owner must record |
|---|---|---|---|
| Required confirmations / finality | Choose either a local block-depth/elapsed-time heuristic or a settlement-signal-based policy; if local depth is chosen, derive from Celo block timing and label it solely as a local-depth delay, not Ethereum/Celo finality; if finality is required, define an owner-approved finalized-origin/finalized-block read path or equivalent settlement signal | Source computes `required_confirmations` only from `latest_block - receipt_block + 1` and accepts an explicit bounded integer with no default; the [Celo specification](https://specs.celo.org/) describes finality depending on sequencer, batcher, proposer, EigenDA and ultimately Ethereum | Exact confirmation policy/values, whether a source/read-path change is required, reorg response and target-network test evidence |
| RPC/provider boundary | Use public HTTPS Celo mainnet endpoints; the verified read-only endpoint `https://forno.celo.org` may be primary, with an owner-selected public HTTPS fallback; no credential-bearing URL/header per source constraint; verify chain ID/block height and record rate-limit/availability references | Source requires a public HTTPS RPC URL with no credentials/API-key headers and budgets read-only EVM RPC calls; Forno was used for production scope verification; no SLA is assumed | Fallback provider, availability/rate-limit/SLA boundary and failover acceptance |
| Chain monitoring and incident policy | Use owner-set pending-submission warning/critical ages aligned with the confirmed finality policy; treat reorg records or failed verification as critical; record transaction hash/receipt/reorg and stop writes on unexpected discrepancy | Existing production readiness templates require owner-supplied thresholds; no monitoring claim is made | Monitoring owner/contact path, thresholds, rollback window, abort triggers and production canary authorization |
| Resolver Safe threshold | Owner review whether the currently observed resolver owner Safe threshold is suitable before production; do not change chain state in this proposal | Owner acknowledged the observed 1-of-3 Safe threshold as a temporary development-velocity choice on 28 Dec 2026; production custody posture remains owner-governed | Owner decision on Safe threshold/owners and separate owner-approved execution if changed |
| Schema registration and signer authorization | Follow the production-scope sequence already recorded in production scope §4: owner-approved `Kokonut Metric` registration and UID verification; deploy/derive ICP threshold-ECDSA signer; owner-approved resolver `addAttester`; controller-only chain configuration with `production_mode=true`/`key_1`; chain verification; separate attestation run approval | Existing production scope sequence; no live transaction is performed or authorized by this proposal | Separate owner-approved PR/execution for each live step, configured write scope and `DEPLOY_CONFIRM=yes` at deployment time |
| Independent review and target-network evidence | Complete independent security/cryptographic/domain/operations review before live writes; use read-only production verification plus disposable PocketIC/EVM-RPC tests; record exact heads, hashes and observed results | Existing review package/readiness inputs require independent human review; no completion claimed | Named reviewers, frozen exact heads/files, findings/disposition and target-network test evidence |

## 5. How the owner can confirm or change these options

1. Record decisions per item in an owner-authored record or owner-approved PR,
   citing this proposal and any values chosen. Do not edit a form from PENDING
   to an approved value without owner confirmation; numeric values are recorded
   by the owner in the form/record, not inserted by an assistant.
2. For Form 3, supply the missing actual off-repo store alias, location/URI,
   access approver, retention/legal-hold reference and per-domain manifest
   fields; placeholders above are not real references.
3. Keep every unmade gate open: no production key/cycles/recovery/controller
   custody, schema registration, resolver change, live chain write, real-source
   import, browser acceptance, deployment, `DEPLOY_CONFIRM=yes`, retention/TTL/
   legal-hold threshold, reporting parity/cutover, legacy deletion or domain
   retirement is authorized by this proposal.
4. If any option is rejected, record the replacement separately; the blank form
   fields remain `PENDING — owner input` until then.

## 6. Sources and related records

- Official ICP resource limits (accessed 29 Dec 2026):
  <https://docs.internetcomputer.org/references/resource-limits> — hard
  protocol ceilings; not proposed budgets.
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
- [Celo specification](https://specs.celo.org/) — Celo L2 finality
  dependencies (sequencer, batcher, proposer, EigenDA and Ethereum settlement;
  read-only research reference).
- [Celo L2 launch forum post](https://forum.celo.org/t/returning-home-to-ethereum-the-launch-of-celo-l2-mainnet/10466)
  — reported Celo L2 block time (read-only research reference).

## 7. Non-claims

This document is an input-options and reference-format proposal, not an owner
decision record, approval, SLA, RPO/RTO, production policy or acceptance
evidence. It introduces no numeric budget, threshold, duration or quorum and
adds no code, schema, Candid, binding, frontend, deployment, secret, import,
live chain action, retention/TTL/legal-hold threshold, browser acceptance,
parity/cutover or domain retirement. All existing owner gates remain open.
