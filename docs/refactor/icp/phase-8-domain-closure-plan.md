# Phase 8 — Domain closure and retirement readiness plan

**Status:** owner-approved scope recorded 23 Dec 2026; implementation slices
merged through Phase 9; remaining owner decisions pending. This plan records
the post-metrics phase of the ICP-native refactor. It does **not** retire any
domain, delete legacy code/data, authorize production deployment, live
providers/chain/import, controller transfer, or record production/domain
acceptance. Every domain remains evidence-collection / owner decision pending
until the owner records a separate decision.

**Implementation update (31 Dec 2026):** the Phase 9 remaining slice contracts
and reporting slices have been implemented, and the owner-selected Option B2
attester-verification source slice merged in #539 (`4b8f0edf`); docs/ledger is
through #544 (`9d548c1c`, reviewed heads through #543), and the prior source
merge was #517 `ffd417c557cfe144d19604b825d6a0a37243fe84`. Current contract is
**265 core methods** with a local manifest-equivalent artifact of **5,280,974
bytes / 5157.2 KiB** (3034.8 KiB headroom under the owner-approved 8192 KiB
budget, raised from 5120 KiB on 28 December 2026; historical #517 reviewed-head
measurement 5,270,612 bytes / 5147.1 KiB / 264 methods; #539 reviewed head
`ca2c4666` ICP foundation run `53048726884` passed the 265-method contract
check and its `manifest-build` job built the core module `d628e547…wasm` at
5,279,775 bytes). See [Phase 9 readiness inputs](phase-9-readiness-inputs.md)
and the [acceptance matrix](phase-9-adelphi-acceptance-matrix.md); no domain
retirement, browser acceptance or production acceptance is claimed.

**Baseline:** `develop` at
`950da4c40eea9d0fcb24e799adda8ce4ea82fc8e` (ledger through #419). All 141
seeded metric keys are implemented; the manifest snapshot is **141 A / 0 B /
0 C1 / 0 C2** and **0 `not_ported`**. The final core manifest-equivalent
artifact is **4459.4 KiB** (4,566,403 bytes; **660.6 KiB** headroom under the
5120 KiB repository budget), SHA-256
`03a01bb70ddeb9e91507090fefec9246dcde54e9d9ed5de81946f68f9dbdbc18`.
Full local `./scripts/ci-icp-pocket-ic.sh` passes 226 core service methods,
the batch-twenty-one metric test and 169 upgrade tests (3 ignored); frontend
`npm test` passes 262 tests. `kokonut-adelphi` remains canonical.

## 1. Outcome

Move all ten domains from partially-closed gap registers toward
**evidence-ready / owner decision pending** using small, owner-confirmed slices
and exact-head evidence, without claiming retirement or production acceptance.

The phase ends when:

- each domain's blocking gaps are either closed with linked evidence or
  explicitly owner-deferred;
- remaining owner-only gates are consolidated for a per-domain
  `proceed / repeat-evidence / defer / stop` decision;
- every implementation slice carries authorization, idempotency/replay,
  paging/tenant isolation, audit, upgrade persistence, Candid/bindings,
  frontend where applicable, and measured budget evidence;
- the cutover/evidence ledger cites exact reviewed heads and run IDs for every
  merged PR, without repointing historical evidence.

## 2. Owner decisions recorded 23 Dec 2026

1. **Phase focus:** domain closure and retirement readiness is the next phase
   (not a production-release tranche and not new capability expansion).
2. **Metrics Wave 0 disposition:** keep the **20 legacy calculator modules**
   and **221 ad hoc helpers** as **reference-only, no deletion**; residual G2
   source-field unknowns are recorded as **non-blocking for formula
   implementation** (they remain documented manifest unknowns, not invented
   metadata and not a claim of source-field completeness).
3. **First domain after Metrics:** **True cost** (starting with the pending
   T5 LCA assessment and GRI indicator owner packet).
4. **Tracking:** this document is the Phase 8 plan of record; per-slice status
   is updated in the linked domain evidence and the exact-commit ledger.

## 3. Scope and non-goals

### In scope

- Domain gap-register closure/status updates grounded in merged evidence and
  explicit owner dispositions.
- Owner-confirmed metadata/contract proposals for remaining domain slices
  (starting with True cost LCA/GRI).
- Small implementation PRs for approved slices (records, fields, methods,
  tests, frontend where needed, Candid/bindings).
- Documentation reconciliation and exact-commit evidence ledger refreshes.
- Consolidated owner decision packets for whichever domains become ready.

### Non-goals

- Retiring/marking a domain retired, deleting or rewriting legacy code/data,
  or switching authority.
- Production deployment, mainnet, live chain writes, live providers, real
  source imports, controller transfer, or production acceptance.
- Binary media, private pilot data, plaintext secrets, or invented
  retention/consent/threshold/SLA/RPO/RTO values.
- New canisters without measured boundary evidence and owner approval.
- Inventing formula, unit, scale, rounding, lifecycle, permission, or
  reporting policy where the owner has not confirmed it.
- Permanent dual-write or hidden authority switches.

## 4. Waves and PR sequence

Each wave follows the established small-increment pattern:

1. **Scope / owner decision PR** (docs-only) records confirmed metadata and
   non-claims.
2. **Implementation PR(s)** (one concern each) add source, tests, bindings and
   evidence.
3. **Ledger refresh PR** records exact reviewed head, merge commit and
   CI/Security/ICP run IDs.

| Wave | Concern | Status | Depends / owner input |
|---|---|---|---|
| 0 | **Metrics closure** — close G1; record G2 residual source unknowns as non-blocking for formula implementation; close G3 by owner disposition (20 legacy calculator modules + 221 ad hoc helpers retained reference-only, no deletion, no automatic canonical mapping); keep G4 reporting/export (OD-04 docs-only) and G5 browser gate (OD-02) open; record Metrics evidence for owner decision | docs closure implemented 23 Dec 2026; owner decision pending | Owner dispositions recorded above; domain retirement decision remains owner-only pending with G4/G5 open |
| 1 | **True cost T5 — LCA + GRI** — LCA assessment Option A bounded core record implemented 23 Dec 2026 in [lca-assessment.md](lca-assessment.md); GRI indicator Option B reporting-only/deferred in [gri-indicator-disposition.md](gri-indicator-disposition.md); later T1b/reporting slices and ledger refreshes recorded separately | LCA/T1b/reporting implementation recorded through Phase 9; GRI reporting/consumer parity remains OD-04 | Owner confirmed exact LCA contract; implementation and ledger recorded |
| 2 | **Traceability R3–R5/R7** — owner selections recorded 23 Dec 2026: R3 quality measurements in [traceability-quality-fields.md](traceability-quality-fields.md), R4 non-chain certificate metadata in [traceability-certificate-fields.md](traceability-certificate-fields.md), R5 provenance mapping + location_name in [traceability-provenance-fields.md](traceability-provenance-fields.md); R7 reporting/consumer scope deferred in [traceability-secondary-consumer-disposition.md](traceability-secondary-consumer-disposition.md) | R3, R4 and R5 implemented 23 Dec 2026; R7 reporting/consumer scope deferred | other lifecycle/statuses and R7 remain OD-04/OD-14 scope |
| 3 | **Inventory + harvest IH1–IH4** — owner selections recorded 23 Dec 2026: IH1 item attributes in [inventory fields](inventory-harvest-inventory-fields.md), IH2 harvest notes/evidence_hashes in [harvest fields](inventory-harvest-harvest-fields.md), IH3 bounded HarvestHandlingRecord in [harvest handling record](harvest-handling-record.md); IH4 mapping-only disposition recorded; IH5 reporting/consumer deferred; IH6 Orca gate open | IH1, IH2 and IH3 implemented 23 Dec 2026; IH4 mapping recorded; IH5 deferred; IH6 open | IH4 mapping recorded; IH5/IH6 OD-04/OD-02 scope |
| 4 | **Workflows + providers W4/W5/W6** — W5 mapping-only recorded 24 Dec 2026 in [role capability mapping](workflows-providers-role-capability-mapping.md); W4 schedule definition fields explicitly owner-deferred 25 Dec 2026 in [W4 schedule fields disposition](workflows-w4-schedule-fields-disposition.md); W6 observability/reporting explicitly owner-deferred 25 Dec 2026 in [W6 observability/reporting disposition](workflows-w6-observability-reporting-disposition.md) (legacy metrics/dashboards reference; no telemetry pipeline/reporting parity); completion metadata (W3) explicitly owner-deferred 26 Dec 2026 in [W3 completion metadata disposition](workflows-w3-completion-metadata-disposition.md) (legacy task-run completion/timing/error/log/heartbeat fields reference; no core field/raw logs/heartbeat/per-attempt history); live providers remain OD-08 deferred | W5 mapping-only recorded 24 Dec 2026; W4/W6 explicit deferrals recorded 25 Dec 2026; W3 explicit deferral recorded 26 Dec 2026 | OD-12 owner confirmation needed for consumer cutover and sink/provider adapters; G6 owner-only open |
| 5 | **Remaining domains** — Supervised agents SA3 mapping-only disposition recorded 25 Dec 2026 in [role capability mapping](supervised-agents-role-capability-mapping.md) (legacy operator/worker identities and receipts map to existing controller/owner-delegation/human-review capabilities; no standalone worker identity model/credentials/role template/location grant; worker receipts/attempt history deferred) and SA5 explicit provenance/reporting deferral recorded 25 Dec 2026 in [SA5 provenance/reporting disposition](supervised-agents-sa5-provenance-reporting-disposition.md) (G4 deferred-owner-decision) and SA6 consumer/browser mapping-only recorded 25 Dec 2026 in [SA6 consumer/browser disposition](supervised-agents-sa6-consumer-browser-disposition.md) (consumer/rollback mapping recorded; all consumers legacy reference/owner-gated; no cutover/deletion; G5 remains open under OD-02) and G5 owner acceptance keeping open/deferred recorded 26 Dec 2026 in [supervised agents G5 browser acceptance disposition](supervised-agents-g5-browser-acceptance-disposition.md) (rendered tests functional only; no browser acceptance/UI cutover) and SA1 explicit deferral recorded 25 Dec 2026 in [SA1 domain agents disposition](supervised-agents-sa1-domain-agents-disposition.md) (G1 deferred-owner-decision) and SA4 safety/write-boundary mapping/disposition recorded 25 Dec 2026 in [SA4 safety disposition](supervised-agents-sa4-safety-write-boundary-disposition.md) (G3 deferred-owner-decision; no new policy/threshold/trigger/role/test ported) and SA2 task/provenance field explicit deferral recorded 25 Dec 2026 in [SA2 task/provenance disposition](supervised-agents-sa2-task-provenance-disposition.md) (legacy task/AI-summary/source-reference/result-replay/risk fields remain legacy reference; core AgentTask/AgentProvenance/AgentAction unchanged; no new field/type/bounds/digest); Farm operations G5 reporting/export/analytics explicit deferral recorded 25 Dec 2026 in [farm operations reporting/consumer disposition](farm-operations-reporting-consumer-disposition.md) (G5 deferred-owner-decision; legacy reports/exports/projections/dashboards/consumers reference; no parity/cutover/retention change), Farm operations G1 remaining extras/G6 disposition recorded 26 Dec 2026 in [farm deferred extras/G6 disposition](farm-operations-deferred-extras-g6-disposition.md) (remaining outputs/reported metrics/source_raw/updated_by/submitted_at/unlisted extras legacy reference/deferred under OD-06/OD-04 with implemented subset unchanged; G6 open/deferred under OD-02 by owner acceptance; rendered tests functional only; no browser acceptance/UI cutover) and Governance + strategy G4 reporting/export/analytics/cockpit/dashboard explicit deferral recorded 26 Dec 2026 in [governance/strategy reporting/consumer disposition](governance-strategy-reporting-consumer-disposition.md) (G4 deferred-owner-decision; legacy analytics/reports/dashboards/consumers reference under OD-04; no reporting/export/cockpit parity, consumer cutover or retention/TTL change) with Analytics + reporting AR1/AR3/AR4 disposition recorded 26 Dec 2026 in [analytics reporting OD-04 export/consumer disposition](analytics-reporting-od04-export-consumer-disposition.md) (AR1/G1 and AR3/G3 legacy views/reports/generators/workers/artifacts reference; AR4/G4 consumers legacy reference/owner-gated; no field/digest mapping, binary/R2/object write, URL fetch, spreadsheet bridge, generator worker or export-manifest parity; G1/G3 deferred-owner-decision, G4 partially-decided with browser gate open) and Analytics + reporting AR2/AR5 mapping/deferral recorded 26 Dec 2026 in [analytics reporting AR2/AR5 disposition](analytics-reporting-ar2-ar5-disposition.md) (existing role/scope mapping recorded only; legacy Gateway reporting/export route scopes, reporting-reader roles/curated views, consent/privacy resolver and data-governance rules legacy reference/deferred; AR5 port-needed/partial candidate checks reference/deferred; no new role template/location grant/OIDC rewrite/consent schema/resolver/redaction/retention rule, script port or deletion; G2 deferred-owner-decision, AR5 owner-deferred) and Governance + strategy G1/G2/G3 mapping-only deferral recorded 26 Dec 2026 in [governance + strategy G1/G2/G3 mapping disposition](governance-strategy-g1-g2-g3-mapping-disposition.md) (legacy tactical/extension-learning/role-proposal/definition-mutation, strategy/Delphi flows and permissions/consumer cutover legacy reference; existing role mapping recorded only; no new role templates/grants/OIDC rewrite/consumer cutover; G1/G2/G3 deferred-owner-decision) with remaining G6 Orca pass, governance G5, analytics G4 browser pass and remaining supervised-agent slices pending owner priority | Supervised agents SA1–SA6/G5 owner acceptance, Farm operations G5/G1 extras/G6, Governance + strategy G1–G4 and Analytics + reporting AR1/AR3/AR4/AR2/AR5 disposition recorded 25–26 Dec 2026; remaining farm G6, governance G5, analytics G4 browser gate and other Wave 5 slices pending owner selection | Per-domain gap registers/owner inputs; farm G6, governance G5, analytics G4 browser gate and other Wave 5 owner gates open |
| — | **Owner-only gates** — OD-01 real source exports, OD-02 signed-in Orca pass, OD-04 reporting/export parity, OD-08 live providers, OD-10 production/recovery/acceptance, per-domain retirement decisions | open, owner-only | Separate owner authorization; no agent action |

## 5. Per-slice acceptance gates

A slice is complete only with:

- owner-confirmed metadata/contract recorded before implementation, if new
  fields/records/formulas are added;
- append-only stable IDs with documented ownership and no renumber/reuse;
- Candid source and generated TypeScript bindings synced and the contract check
  passing;
- deny-by-default capability checks, caller-derived identity, registered-agent
  rejection where existing boundaries apply, cross-tenant denial paired with
  positive controls;
- idempotent writes with conflict detection, bounded paging, append-only audit
  and upgrade-persistence PocketIC coverage;
- frontend data-layer/rendered tests where a human workflow exists, and no
  browser-acceptance claim without actual signed-in Orca evidence;
- measured manifest artifact size/hash within the current owner-approved
  **8192 KiB** repository budget (owner-raised 28 December 2026, previously
  5120 KiB raised 21 December 2026);
- checks passing: `cargo fmt --all --check`, Clippy with `-D warnings`,
  unit/differential tests, `./scripts/ci-icp-pocket-ic.sh`, frontend
  typecheck/test/build where touched, contract/retirement fixture checks,
  secret scan and `git diff --check`;
- no legacy deletion, no domain retirement, no production/live claim.

## 6. Tracking

- Domain gap registers: [retirement/](retirement/)
- Domain retirement plan: [domain-retirement-plan.md](domain-retirement-plan.md)
- Owner decisions: [owner-decision-packet.md](owner-decision-packet.md)
- Exact-commit evidence ledger: [cutover-and-ledger.md](cutover-and-ledger.md)
- Metrics evidence: [retirement/metrics.md](retirement/metrics.md)
- True-cost T5 owner packet:
  [true-cost-t5-owner-decision-packet.md](true-cost-t5-owner-decision-packet.md)

Update the owning domain evidence document and the cutover/evidence ledger in
the PR that changes the evidence. Never repoint historical run IDs at a
different commit. No agent records a domain retirement or production
acceptance.
