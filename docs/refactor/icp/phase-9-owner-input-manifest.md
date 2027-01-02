# Phase 9 owner input manifest

**Status:** prepared 28 Dec 2026 under the owner-approved
[Phase 9 plan](phase-9-pilot-acceptance-plan.md) and owner directions recorded
27 Dec 2026 in [readiness inputs](phase-9-readiness-inputs.md). **All unfilled
owner value fields in this manifest remain `PENDING — owner input`.** This is a
preparation manifest, not an authorization or an owner decision record. No
independent review completion, production key/cycles/recovery/controller
custody, production deployment/canary/restore/acceptance, mainnet/live chain
write, live provider, real-source import, binary media, retention/TTL/
legal-hold threshold, browser acceptance, legacy deletion or domain retirement
is approved or claimed. No secret, private key, credential, private pilot data
or private source row belongs in this repository.

## 1. Current baseline

- Current source includes owner-selected Option B2 attester verification merged
  through #539 (`4b8f0edf`), with `develop` at docs/ledger #566 (`0be5c558`);
  prior source merge was PR #517
  `ffd417c557cfe144d19604b825d6a0a37243fe84` (#515 Partner/Public summary
  visibility storage inputs and #517 Public summary enablement/owner-only
  retraction; see [exact-commit ledger](cutover-and-ledger.md), reviewed heads
  through #565).
- Historical reviewed-head CI manifest at PR #517 reviewed head `6149f152`
  (ICP foundation run `52468058346`): core **5,270,612 bytes / 5147.1 KiB**
  (**3044.9 KiB headroom** under the owner-approved 8192 KiB budget, **264
  methods**), Forms **906,437 bytes / 885.2 KiB** (26 methods), provider
  **779,982 bytes / 761.7 KiB** (15 methods), analytics **1,145,815 bytes /
  1119.0 KiB** (28 methods). Current Option B2 source adds one core method
  (**265** total) with local manifest-equivalent core **5,280,974 bytes /
  5157.2 KiB** (**3034.8 KiB headroom**); #539 reviewed head `ca2c4666` ICP
  foundation run `53048726884` passed the 265-method contract check and its
  `manifest-build` job built the core module `d628e547…wasm` at **5,279,775
  bytes**.
- Synthetic rehearsal at the current head:
  [phase-9-synthetic-import-rehearsal.md](phase-9-synthetic-import-rehearsal.md)
  — ten synthetic Adelphi fixtures valid, `kokonut-import` kernel drill and
  eight unit tests pass, 13 retirement evidence/fixture/mapping tests pass;
  synthetic/disposable only.
- All ten domain evidence documents remain `Status: evidence-collection` and
  `Owner decision: pending`; no domain is retired and no legacy asset is
  deleted.

## 2. Owner input status summary

| Input area | Prepared record | Current status |
|---|---|---|
| Independent cryptographic/security review | [review package](independent-review-package-2026-12-27.md), [readiness inputs §1](phase-9-readiness-inputs.md) | Review package prepared; engagement deferred; reviewer, exact frozen head/files, findings/disposition and re-review evidence PENDING |
| Production key, cycles, recovery principal, controller custody, ownership transfer, offline passphrase policy | [owner decision forms](phase-9-owner-decision-forms.md) Form 2, [readiness inputs §2](phase-9-readiness-inputs.md) | All fields PENDING; production gates closed; pilot offline queue uses standard observation sync, encrypted-observation/vetKeys offline sync deferred |
| Operational readiness: thresholds, alerting/escalation, on-call/incident, backup/restore, canary/rollback, reviewers | Form 1, [readiness inputs §3](phase-9-readiness-inputs.md), [production readiness evidence](production-readiness-evidence.md) | All fields PENDING; no threshold, SLA, RPO/RTO or canary fact invented |
| OD-01 real-source import (all ten domains) | [owner decision forms](phase-9-owner-decision-forms.md) Form 3, per-domain manifest in §3 below, [synthetic rehearsal](phase-9-synthetic-import-rehearsal.md) | Synthetic/disposable only; all real-source fields PENDING; no real export, checksum/row-count claim, mapping, apply, rollback or private data |
| EAS/Celo production scope | Form 4, [readiness inputs §5](phase-9-readiness-inputs.md), [production scope](phase-9-eas-celo-production-scope.md), [activation plan](phase-9-eas-celo-production-activation-plan.md), [schema registration scope](phase-9-eas-celo-schema-registration-scope.md), [deployment scope](phase-9-eas-celo-production-deployment-scope.md), [chain-config/signer scope](phase-9-eas-celo-chain-config-and-signer-scope.md), [resolver-attester scope](phase-9-eas-celo-resolver-attester-scope.md), [attestation-execution scope](phase-9-eas-celo-attestation-execution-scope.md), [attester-verification scope](phase-9-eas-celo-attester-verification-scope.md) | Celo mainnet (`42220`) production scope confirmed and verified read-only at block `86609622` with ICP-native threshold ECDSA selected; new `Kokonut Metric` schema not registered; owner-gated scope packets prepared for schema registration, production deployment/upgrade, chain configuration/signer derivation, resolver Safe attester authorization and first attestation execution; owner selected Option B2 attester verification (controller-only status plus fresh sign/submit gates; raw-tx read unchanged) implemented and merged in #539; schema registration, resolver signer authorization, RPC/provider/finality, production key/controller/cycles, independent review, deployment and live writes PENDING/gated; no live chain write authorized; qualitative input options and off-repo reference format are proposed for owner review only (not approved; no numeric default is proposed) |
| OD-02 signed-in Orca browser acceptance | [owner decision packet](owner-decision-packet.md) OD-02, [browser acceptance runbook](browser-acceptance-runbook.md) | Open/deferred for all ten domains; owner-run signed-in pass or separate acceptance decision PENDING |
| OD-04 retention/legal-hold/reporting parity and consumer cutover | [owner decision packet](owner-decision-packet.md) OD-04, [reporting/export disposition](reporting-export-retention-disposition.md), [Partner/Public visibility scope](reporting-scope-partner-public-visibility.md) | Six bounded metadata-only reporting slices implemented with owner-confirmed Partner/Public summary visibility and owner-only summary retraction; retention/TTL/legal-hold thresholds, partner reader identity/query and legacy parity/cutover PENDING |
| Per-domain retirement decisions | [acceptance matrix](phase-9-adelphi-acceptance-matrix.md), ten [retirement evidence](retirement/README.md) documents | All ten `evidence-collection` / `owner decision: pending`; `proceed` / `repeat-evidence` / `defer` / `stop` owner-only |

## 3. Structured OD-01 per-domain real-source import manifest

This manifest records what the owner must supply per domain/source before any
later real-source import authorization. It is prepared for all ten domains and
contains no real source data. Each owner column is `PENDING — owner input`
until the owner supplies it in an owner-authored record/PR; add rows if more
than one source is selected for a domain.

| Domain | Prepared synthetic baseline | Source environment, classification, private-data boundary and import approval | Source id, version/window, checksum, row count, tenant and location scope | Field/target mapping, duplicate/conflict/reject handling, canonical payload digest rules and target-conflict policy | Dry-run accepted/rejected/conflict counts and independent approver | Apply/reconciliation, rollback/tombstone, replay/idempotency and backup/restore reference | Live execution sign-off and rollback plan |
|---|---|---|---|---|---|---|---|
| Farm operations | Synthetic v1, 2 rows; [rehearsal](phase-9-synthetic-import-rehearsal.md) checksum verified | PENDING — owner input | PENDING — owner input | PENDING — owner input | PENDING — owner input | PENDING — owner input | PENDING — owner input |
| Inventory + harvest | Synthetic v1, 2 rows; [rehearsal](phase-9-synthetic-import-rehearsal.md) checksum verified | PENDING — owner input | PENDING — owner input | PENDING — owner input | PENDING — owner input | PENDING — owner input | PENDING — owner input |
| Traceability | Synthetic v1, 2 rows; [rehearsal](phase-9-synthetic-import-rehearsal.md) checksum verified | PENDING — owner input | PENDING — owner input | PENDING — owner input | PENDING — owner input | PENDING — owner input | PENDING — owner input |
| Metrics | Synthetic v1, 2 rows; [rehearsal](phase-9-synthetic-import-rehearsal.md) checksum verified | PENDING — owner input | PENDING — owner input | PENDING — owner input | PENDING — owner input | PENDING — owner input | PENDING — owner input |
| True cost + controls | Synthetic v1, 2 rows; [rehearsal](phase-9-synthetic-import-rehearsal.md) checksum verified | PENDING — owner input | PENDING — owner input | PENDING — owner input | PENDING — owner input | PENDING — owner input | PENDING — owner input |
| 8 Forms of Capital | Synthetic v1, 2 rows; [rehearsal](phase-9-synthetic-import-rehearsal.md) checksum verified | PENDING — owner input | PENDING — owner input | PENDING — owner input | PENDING — owner input | PENDING — owner input | PENDING — owner input |
| Governance + strategy | Synthetic v1, 2 rows; [rehearsal](phase-9-synthetic-import-rehearsal.md) checksum verified | PENDING — owner input | PENDING — owner input | PENDING — owner input | PENDING — owner input | PENDING — owner input | PENDING — owner input |
| Analytics + reporting | Synthetic v1, 2 rows; [rehearsal](phase-9-synthetic-import-rehearsal.md) checksum verified | PENDING — owner input | PENDING — owner input | PENDING — owner input | PENDING — owner input | PENDING — owner input | PENDING — owner input |
| Workflows + providers | Synthetic v1, 2 rows; [rehearsal](phase-9-synthetic-import-rehearsal.md) checksum verified | PENDING — owner input | PENDING — owner input | PENDING — owner input | PENDING — owner input | PENDING — owner input | PENDING — owner input |
| Supervised agents | Synthetic v1, 2 rows; [rehearsal](phase-9-synthetic-import-rehearsal.md) checksum verified | PENDING — owner input | PENDING — owner input | PENDING — owner input | PENDING — owner input | PENDING — owner input | PENDING — owner input |

### Field definitions

- **Source environment and classification:** authoritative source environment/
  database identity and record classification (synthetic, test, owner-provided
  pilot, operational); private-data boundary and explicit approval to import.
  No private data belongs in the repository, fixtures, logs or agent context.
- **Source scope:** source id, source version/window, checksum, row count,
  tenant/organization and location scope. No checksum or row count is claimed
  until the owner supplies it.
- **Mapping and conflict policy:** field/target mapping, duplicate/conflict/
  reject handling, canonical payload digest rules and target-conflict policy;
  mappings must be explicit.
- **Dry-run and independent approval:** synthetic or approved staging
  accepted/rejected/conflict counts and an independent approver (the requester
  cannot self-approve); separate sign-off is required.
- **Execution evidence:** apply/reconciliation evidence, rollback/tombstone
  proof, replay/idempotency and backup/restore reference. No partial-write or
  rollback claim is recorded until observed.
- **Live sign-off:** separate owner authorization and rollback plan; not
  implied by this manifest or by the synthetic rehearsal.

## 4. Completion and update rules

1. Leave every unsupplied field `PENDING — owner input`; never invent checksums,
   row counts, mappings, thresholds, findings or approvals.
2. Record supplied inputs in an owner-authored record or owner-approved PR with
   source references, date and owner; update the linked domain evidence packet
   and exact-commit ledger in the same PR when evidence changes.
3. Never commit secrets, private keys, credentials, private pilot data or
   private source extracts. Reference an approved off-repo artifact only. A
   placeholder reference shape (store alias/location/names remain owner
   input PENDING) and researched defaults are proposed in
   [phase-9-owner-input-options-proposal.md](phase-9-owner-input-options-proposal.md);
   the proposal is not owner-approved.
4. Synthetic fixture results remain synthetic; real-source dry-run, apply,
   reconciliation, rollback/tombstone and replay evidence require separate
   owner sign-off and a rollback plan.
5. This manifest authorizes nothing and does not replace
   [Phase 9 owner decision forms](phase-9-owner-decision-forms.md),
   [readiness inputs](phase-9-readiness-inputs.md) or the
   [owner decision packet](owner-decision-packet.md).

## 5. Non-claims

This manifest is preparation only. It does not approve or claim independent
review completion, production key/cycles/recovery/controller custody,
production deployment/canary/restore/acceptance, mainnet/live chain write,
live provider, real-source import, binary media, retention/TTL/legal-hold
threshold, signed-in Orca browser acceptance, legacy deletion or domain
retirement.
