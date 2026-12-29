# Domain retirement readiness plan

**Status:** owner-approved sequencing recorded on 15 December 2026;
implementation in progress. This plan does **not** retire any domain, delete
legacy code or data, authorize production deployment/cutover, live import,
live provider/chain writes, controller transfer, or production acceptance. No
agent may record a domain retired or production accepted.

**Baseline:** `develop` after Phase 7 Completion, the provider extraction, and
the acceptance-package refresh. `kokonut-adelphi` remains the canonical pilot;
no Kisumu source-of-truth restoration is included.

## 1. Outcome

Move all ten domain retirement gates in [domain-retirement.md](domain-retirement.md)
from **0 of 10 recorded as passed** to **evidence-ready for owner decision**
without claiming retirement or removing legacy consumers.

The ten domains are:

1. Farm operations
2. Inventory + harvest
3. Traceability
4. Metrics
5. True cost + controls
6. 8 Forms of Capital
7. Governance + strategy
8. Analytics + reporting
9. Workflows + providers
10. Supervised agents

A domain is **evidence-ready** when all of the following exist at a recorded
source head:

- a source/legacy ↔ ICP parity matrix covering fields, lifecycle, permissions,
  evidence, replay/idempotency, paging, audit, cross-tenant denial with
  positive controls, source lineage, reporting/export, budget, Candid/bindings
  reproduction, upgrade, and recovery;
- a consumer inventory covering frontend routes, Gateway/API consumers,
  workers, scheduled jobs, Directus hooks/dashboards/fields, scripts, tests,
  exports, and documentation references;
- deterministic synthetic Adelphi fixtures exercised through import plan →
  dry-run → accepted/rejected/conflict accounting → independent approval →
  apply/reconciliation → rollback/tombstone → replay/conflict checks;
- rollback and reconciliation proof limited to disposable/local environments
  unless a separate owner authorization exists;
- an explicit gap register where every blocking gap is closed by a linked
  focused PR or recorded as an owner decision;
- exact-commit evidence and an evidence ledger update citing the exact merge
  commits and CI/Security/ICP run IDs (never repointing old run IDs);
- browser/role/user-workflow evidence where applicable; the signed-in Orca
  Internal Browser gate remains open until the owner completes the pass or
  explicitly accepts leaving that gate open;
- a per-domain owner decision record with one of **proceed / repeat evidence
  / defer / stop**. No agent fills an owner decision.

## 2. Owner decisions and inputs

### Needed before or during the tranche

1. **Metrics scope (blocking for Metrics).** The
   [metric formula manifest](metric-formula-manifest.md) records **141 unique
   seeded metric keys**, **158 definition rows**, **20 calculator modules**,
   **221 ad hoc helpers**, and only **3 ICP implemented formulas**
   (`loss_rate_pct`, `first_time_through_yield_pct`, `soil_carbon_delta`).
   The owner must select full 141-key coverage or an owner-approved Adelphi
   subset, and confirm exact units, scale, rounding, periods, evidence,
   consent, and exclusions where source fields are `UNKNOWN`. No formula,
   unit, scale, round, consent, or threshold may be invented.
2. **Canonical source data for real parity.** Synthetic Adelphi fixtures are
   enough to build the evidence harness now. Real parity and dry-run later
   require owner-provided source exports, source version, checksum, record
   counts, and mapping.
3. **Signed-in Orca browser pass.** Required for human/role workflow parity
   evidence; open at the time of this plan. Source/parity PRs can proceed in
   parallel, but browser acceptance stays open until the owner pass occurs or
   the owner explicitly accepts the recorded test/PocketIC coverage with the
   gate left open.
4. **Retirement order and deferrals.** This plan's default order is below; the
   owner may defer or reprioritize any domain.
5. **Separate owner gates.** Real import authorization, production
   canary/cutover, backup/restore, rollback window, independent security/
   domain/operations review, production secrets, controller/cycles ownership,
   legacy retirement, and production acceptance remain separate.

### No agent authority

- No domain is marked retired by an agent.
- No legacy code, migration, manifest, workflow, script, dashboard, test, or
  evidence archive is deleted or retired by this tranche.
- No permanent dual-write or hidden authority switch is created.
- No live source/provider/chain call or production effect is introduced.

## 3. PR sequence

### Wave 0 — Common evidence foundation

| Order | Branch | Concern / deliverables | Depends |
|---:|---|---|---|
| 0 | `docs/icp-domain-retirement-plan` | Record this plan, evidence template, owner decisions, gate definitions, and non-goals. Link from retirement package/README. | — |
| 1 | `chore/icp-retirement-evidence-kit` | Add `docs/refactor/icp/retirement/README.md`, a per-domain evidence template, and a small checker/test verifying required sections, source/consumer inventory shape, fixture/evidence references, and status fields. Statuses stop at `evidence-ready` / `owner-decision-pending`; never `retired`. | 0 |
| 2 | `chore/icp-adelphi-synthetic-fixtures` | Add deterministic synthetic Adelphi fixtures for all ten domains: source metadata (version, synthetic checksum, row count), mappings, records, expected accepts/rejects/conflicts, and rollback expectations. No private pilot data. | 0 |
| 3 | `chore/icp-import-reconciliation-drill` | Add a reusable dry-run/approval/apply/reconciliation/rollback/replay/conflict test harness using `kokonut_import` plus the synthetic fixtures, including self-approval denial and no-duplicate checks. | 2 |
| 4 | `docs/icp-metric-retirement-scope` | Exhaustive metrics inventory mapped to owner decision: 137 keys, 3 implemented, unknown fields, legacy calculator/helper dispositions, and owner-approved scope options. Blocks Metrics evidence/fixes until decided. | 0 |

### Wave 1 — Core farm and finance domains

Each evidence PR adds fixture-backed parity evidence, consumer inventory,
rollback/dry-run proof, and a gap register. Any code gap becomes its own
focused follow-up PR.

| Order | Branch | Domain gate focus | Depends |
|---:|---|---|---|
| 5 | `chore/icp-retirement-farm-operations` | Farm activity field/lifecycle/permissions/evidence/replay/paging/audit/cross-tenant/source lineage/reporting/export; Field Collector and `/ops/farm-operations` consumers | 1–3 |
| 6 | `chore/icp-retirement-inventory-harvest` | Conservation, units, reservation, no-negative, loss, reconciliation, allocation, harvest provenance, reporting/export | 1–3 |
| 7 | `chore/icp-retirement-traceability` | Batch, custody, quality, certificate, shipment, provenance, no private leakage, consumer/reporting inventory | 1–3 |
| 8 | `chore/icp-retirement-true-cost` | Ledger, cost/revenue/allocation, budget, capital flow, reserve, reconciliation, human approval, no credit, reports/exports | 1–3 |

### Wave 2 — Dedicated canister domains

| Order | Branch | Domain gate focus | Depends |
|---:|---|---|---|
| 9 | `chore/icp-retirement-forms-capital` | Canonical names/order source, valuation evidence, capacity/diversion/capture-risk, no credit/rewards, reporting and all-record exports | 1–3 |
| 10 | `chore/icp-retirement-governance-strategy` | Circles/roles/assignments/authority/tensions/proposals/objections/reviews/decisions + Delphi/strategy advisory, human gates, consumer inventory | 1–3 |
| 11 | `chore/icp-retirement-analytics-reporting` | Projections, public summary + consent, snapshots, export manifests, rebuild/reconciliation, stale/missing handling, partner reports, public allowlist gates | 1–3 |

### Wave 3 — Workflows and agents

| Order | Branch | Domain gate focus | Depends |
|---:|---|---|---|
| 12 | `chore/icp-retirement-workflows-providers` | Schedules/outbox, leases, bounded retry, dead-letter, replay, idempotency, reconciliation, deterministic `kokonut_provider` adapters/human disposition. Live provider remains a separate owner gate. Audit likely gap: no frontend provider route/outbox client workflow — record/fix separately if required. | 1–3 |
| 13 | `chore/icp-retirement-supervised-agents` | Registry, delegation subset/expiry/revocation, self-grant denial, task/action lifecycle, human review, no autonomous approval/publish/spend/elevation | 1–3 |

### Wave 4 — Metrics completion

| Order | Branch | Concern | Depends |
|---:|---|---|---|
| 14 | `chore/icp-retirement-metrics` | Metrics parity evidence, formula-registry/unit/scale/rounding/source/period/evidence/digest/verify/reject/rework fixtures, public consent gates. Only after scope decision and approved formula ports. | 4, 3 |
| 14.x | `feat/icp-metric-<family>` gap-fix PRs | One PR per owner-approved formula family or small coherent group where source semantics are complete and tested. Unknown or blocked formulas remain explicitly out of scope or deferred by owner decision. | 4 |

### Wave 5 — Cutover package and ledger

| Order | Branch | Concern | Depends |
|---:|---|---|---|
| 15 | `chore/icp-candidate-acceptance-check-mapping` | Map the 30 candidate acceptance checks from the transition inventory to ICP tests or explicit retirement/defer disposition; port missing assertions where appropriate; do not delete scripts or evidence. See [candidate acceptance check mapping](retirement/candidate-acceptance-check-mapping.md). | 5–14 |
| 16 | `docs/icp-retirement-cutover-and-ledger` | Consolidate per-domain consumer cutover and rollback runbooks, no-legacy-writer checklist, legacy cleanup dependency graph, owner decision matrix, and refreshed exact-commit/CI/Security/ICP evidence ledger after each merged domain head. See [cutover and ledger](cutover-and-ledger.md). | 5–15 |

**Baseline: 17 PRs** (0–16) plus gap-fix PRs and approved metric-formula PRs.
Gap-fix PRs remain separate: storage-layout changes, new SQL migrations,
authorization changes, and each domain concern do not share a PR.

## 4. Per-domain evidence PR template

Each domain PR should add or update:

- `docs/refactor/icp/retirement/<domain>.md` containing:
  - **Scope and source lineage:** legacy tables/migrations/seeds, services,
    APIs, frontend routes, workers/schedules, Directus hooks/dashboards,
    scripts/tests/docs, and mapped ICP canisters, stable IDs, and methods;
  - **Parity matrix:** one row per required parity property from
    [domain-retirement.md](domain-retirement.md) with status, evidence link,
    and gap reference;
  - **Consumer inventory:** path/type, current legacy dependency, target ICP
    path, cutover action (`migrate`, `redirect`, `retain as reference`,
    `owner decision`), rollback path;
  - **Synthetic Adelphi import evidence:** fixture path, synthetic source
    metadata/checksum/row count, mapping, dry-run counts, rejects/conflicts,
    independent approval, target receipts/reconciliation, rollback/tombstone,
    replay/conflict, and no-duplicate evidence; clearly labelled synthetic,
    not real source data;
  - **Rollback proof:** disposable/local evidence and documented target or
    snapshot rollback path; no production rollback claim;
  - **Gap register:** every blocking gap with owner/status/linked PR or owner
    decision; no “passed” gate while a blocking gap is open;
  - **Evidence:** exact tests/commands and artifact measurements within the
    current **8192 KiB** budget (owner-raised 28 Dec 2026 from 5120 KiB, which
    was raised 21 Dec 2026 from 4096 KiB), Candid/bindings reproducibility,
    and browser/role evidence status;
  - **Owner decision:** `pending` until the owner records proceed, repeat
    evidence, defer, or stop.
- fixture/test additions that lock the evidence;
- updates to `domain-retirement.md` and the acceptance package per-domain row
  to link the evidence; status stops at **evidence-ready / owner decision
  pending**, never `retired`.

## 5. Gap-fix rules

When a domain inventory finds a real parity gap:

1. Add the gap to that domain's gap register; do not mark the domain ready.
2. Open a focused fix PR with its own tests and exact-head evidence.
3. Keep changes smallest possible. No new canister unless separately measured
   and owner-approved. Do not weaken the artifact budget (8192 KiB; owner-raised
   28 Dec 2026 from 5120 KiB). Do not
   invent formulas, units, scales, rounding, consent, thresholds, or
   production claims.
4. Do not switch authority, dual-write, or delete legacy code while evidence
   PRs are in progress.
5. Close the gap register only when all blocking items have linked evidence
   or an explicit owner disposition.

## 6. Owner-gated work after this tranche

- Real source exports, canonical checksums/record counts, and real-data parity
  and dry-run.
- Owner review of each domain decision (proceed/repeat/defer/stop).
- Production backup/restore rehearsal with observed facts (no invented
  RPO/RTO), canary, rollback, monitoring, secrets, cycles/controller ownership.
- Independent security, cryptography, domain, and operations review.
- Actual legacy cutover, consumer redirect, and deletion PRs only after owner
  acceptance. Transition inventory snapshot shows `services/` ~1,088 files,
  747 SQL migrations, 56 Compose files, 316 scripts, 1,026 tests, and 30
  candidate checks; none is deleted before cutover proof.
- Production acceptance and explicit per-domain retirement records. No agent
  records these.

## 7. Links

- [Phase 8 domain closure and retirement readiness plan](phase-8-domain-closure-plan.md)
- [Domain retirement and production-rollout package](domain-retirement.md)
- [Phase 7 acceptance and owner decision package](phase-7-acceptance-package.md)
- [Browser acceptance evidence](browser-acceptance.md)
- [Browser acceptance runbook](browser-acceptance-runbook.md)
- [Integration boundaries](integration-boundaries.md)
- [Repository transition inventory](repository-transition-inventory.md)
- [Metric formula manifest](metric-formula-manifest.md)
- [Metric retirement scope decision](metric-retirement-scope.md)
- [Metric readiness classification](metric-readiness-classification.md)
- [Owner decision packet](owner-decision-packet.md)
- [Candidate acceptance check mapping](retirement/candidate-acceptance-check-mapping.md)
- [Cutover, rollback, and evidence ledger](cutover-and-ledger.md)
- [Production readiness evidence and independent review packets](production-readiness-evidence.md)
- [Candidate import execution](candidate-import.md)
- [Import canister](import-canister.md)
