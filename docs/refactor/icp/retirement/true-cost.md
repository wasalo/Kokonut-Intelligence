# Domain retirement evidence: True cost + controls

## Status

- Status: evidence-collection
- Owner decision: pending
- Last evidence head: pending

**Owner update (23 Dec 2026, Phase 8 Wave 1):** owner selected LCA assessment
Option A — bounded core `LcaAssessment` record, implemented 23 Dec 2026 per
[lca-assessment.md](../lca-assessment.md), and GRI
indicator Option B — reporting-only/deferred per
[gri-indicator-disposition.md](../gri-indicator-disposition.md) (no core
record or dynamic SQL). **Owner update (27 Dec 2026, Phase 9 T1b):** bounded
optional `source_system`/`source_id` lineage fields and server-recorded
`updated_by` implemented in core per
[true-cost T1b metadata](../true-cost-t1b-metadata.md); metadata/source_raw,
observation-date conversion and remaining G2/G3/G4 gaps remain tracked.
**Owner update (27 Dec 2026, Phase 9 reporting):** owner confirmed the bounded
Private-only metadata-only True cost statement summary reporting scope and it
was implemented per
[reporting scope packet](../reporting-scope-true-cost-statement-summary.md) and
[summary reporting evidence](../true-cost-statement-summary-reporting.md);
legacy views/formulas/exports/dashboards remain reference and G2/G3/G4 stay
open. True cost + controls remains evidence-collection / owner decision
pending.

## Scope and source lineage

- Domain: True cost + controls
- Legacy source: `schemas/postgres/062_true_cost_accounting.sql`
  (`hidden_cost_observation`, `natural_capital_valuation`,
  `social_impact_valuation`, `worker_safety_observation`,
  `living_wage_benchmark`, `lca_assessment`, and related true-cost tables and
  constraints); `services/gateway/true_cost.py`, `services/gateway/true_cost_routes.py`,
  `services/gateway/operator_auth.py` (`true_cost_accounting` route scope),
  `services/analytics/true_cost_accounting.py`;
  `services/export/*` and analytics/report consumers;
  `extensions/kokonut-hooks/src/*`, `dashboards/directus/*`, `dashboards/metabase/*`;
  `docs/openapi.yaml`, `docs/data-dictionary.md`;
  `tests/test_gateway_true_cost.py`, `tests/test_true_cost_accounting.py`, and
  related analytics/export tests.
- ICP source: `kokonut_core` stable IDs **53** true-cost ledger, **54** cost
  allocations, **55** true-cost controls, **60** living-wage benchmarks, **61**
  living-wage active-location index, **74** worker-safety observations, **75**
  materiality assessments, **76** LCA assessments; methods
  `record_true_cost_entry`, `verify_true_cost_entry`, `reject_true_cost_entry`,
  `rework_true_cost_entry`, `publish_true_cost_entry`,
  `list_true_cost_entries`, `get_true_cost_statement`,
  `analytics_true_cost_statement_summary`, `record_cost_allocation`,
  `record_capital_flow`, `record_true_cost_budget`, `propose_true_cost_reserve`,
  `approve_true_cost_reserve`, `reject_true_cost_reserve`,
  `reconcile_true_cost`, `create_living_wage_benchmark`,
  `supersede_living_wage_benchmark`, `get_living_wage_benchmark`,
  `list_living_wage_benchmarks`, `create_worker_safety_observation`,
  `update_worker_safety_observation_status`,
  `get_worker_safety_observation`, `list_worker_safety_observations`,
  `create_materiality_assessment`, `publish_materiality_assessment`,
  `get_materiality_assessment`, `list_materiality_assessments`,
  `create_lca_assessment`, `update_lca_assessment_status`,
  `get_lca_assessment`, `list_lca_assessments`; pure
  `rust/crates/kokonut-true-cost`; Control
  Plane `/ops/true-cost` (`TrueCostPage.tsx`, `TrueCostControls.tsx`,
  `trueCostData.ts`); tests
  `rust/canisters/kokonut-core/tests/true_cost_accounting.rs`,
  `true_cost_controls.rs`, `living_wage.rs`, `worker_safety.rs`,
  `materiality_assessment.rs`, `lca_assessment.rs`, and frontend tests.
- Source lineage: synthetic fixture only
  (`tests/fixtures/icp-retirement/adelphi/true-cost.json`); real legacy source
  version/checksum/row count and field mapping require separate owner input.

## Parity matrix

| Property | Status | Evidence | Gap |
|---|---|---|---|
| Field and record shape | partial | Core ledger entries cover market cost/revenue, hidden cost, natural capital, social capital, verification/rejection/rework/publication, allocations, budgets, capital flows, reserves, reconciliation, plus owner-selected T1 metadata fields (`cost_subcategory` validated legacy 16 values, `affected_population` max 200 bytes, `uncertainty_level` low/medium/high), T4 `CapitalFlow` fields (optional `location_id`, `flow_type` investment/depletion/regeneration/transfer, `status` existing Draft/Verified/Published/Rejected, `source_record`, `created_by`, `created_at_ns`) and T5 bounded living-wage `LivingWageBenchmark` record (`benchmark_key`, `location_id`, `benchmark_date` YYYY-MM-DD, `country` max 100 bytes, positive integer USD cents hourly living/minimum wage, optional `source` max 200 bytes, `Active`/`Superseded`, server `created_by`/`created_at_ns`, one active row per location) and bounded worker-safety `WorkerSafetyObservation` record (`observation_key`, `location_id`, `observation_date` YYYY-MM-DD, closed incident/severity enums, non-negative `days_lost` u32 and `medical_cost_cents` i64 integer USD cents, `Open`/`Investigating`/`Resolved`/`Closed` strictly forward-only status updates, server `created_by`/`created_at_ns`) and T5 bounded materiality `MaterialityAssessment` record (`assessment_key`, `location_id`, `assessment_date` YYYY-MM-DD, closed stakeholder/topic enums, `material_topic` max 200 bytes, importance values 1..5, optional `current_performance`, derived priority High/Medium/Low, `Draft` -> `Published` terminal publish transition, server `created_by`/`created_at_ns`) and T5 bounded LCA `LcaAssessment` record (`assessment_key`, `location_id`, optional `crop_cycle_id`, `assessment_date` YYYY-MM-DD, closed lifecycle-stage enum, bounded `input_type`/`unit`, exact `10^-4` scaled quantity and optional footprints, bounded source refs, adjacent `Draft -> Verified -> Published` status updates, server `created_by`/`created_at_ns`); `true_cost_accounting.rs`, `true_cost_controls.rs`, `living_wage.rs`, `worker_safety.rs`, `materiality_assessment.rs` and `lca_assessment.rs`; field/computation crosswalk in `tests/fixtures/icp/true_cost_crosswalk.json` | G1: T1/T4 fields and T5 living-wage, worker-safety, materiality and LCA bounded core records implemented per [living-wage-benchmark.md](../living-wage-benchmark.md), [worker-safety-observation.md](../worker-safety-observation.md), [materiality-assessment.md](../materiality-assessment.md) and [lca-assessment.md](../lca-assessment.md); GRI indicator Option B reporting-only/deferred per [gri-indicator-disposition.md](../gri-indicator-disposition.md); `observation_date`, `updated_at`, `updated_by`, metadata/`source_raw` and legacy `source_system`/`source_id` lineage mapping deferred; crosswalk records exact dispositions |
| Lifecycle transitions | covered | Core Draft → Verified/Rejected → Rework → Published ledger transitions, independent review rules, replay/conflict, upgrade tests, living-wage `Active -> Superseded` terminal transition, worker-safety strictly forward-only `Open -> Investigating -> Resolved -> Closed` updates, materiality terminal `Draft -> Published` publish transition and LCA strict adjacent `Draft -> Verified -> Published` status updates, all with bounded reason/evidence/replay/conflict/audit | — |
| Permissions and human gates | partial | Core authoring uses organization management capability; review uses independent review capability; reserve approval/rejection requires independent review; living-wage, worker-safety, materiality and LCA writes use `ManageRegistry` with registered-agent rejection and reads use `ReadRegistry`; tests cover replay/denial/independent approval/agent rejection | G2: legacy Gateway `true_cost_accounting` route scope and operator roles need mapping to ICP capabilities and consumer cutover |
| Evidence and consent | partial | Core evidence refs, source record/version fields, bounded T1/T4 metadata fields, living-wage bounded supersede reason/evidence refs, worker-safety and LCA bounded status-update reason/evidence refs and materiality bounded publish reason/evidence refs; tests cover evidence and metadata behavior | G1/G3: legacy source evidence blobs, metadata/source_raw, source lineage mapping, observation_date and updated_by remain deferred; no private leakage claim beyond bounded references |
| No credit / no financial execution | covered | Core ledger records accounting entries, allocations, budgets, capital flows, reserve records, and reconciliation only; no credit issuance, payment, or treasury execution method exists; tests cover controls | — |
| Allocation, budget, capital flow, reserve, reconciliation | covered | Core controls methods and tests cover allocations, budget variance, capital flows, proposed/approved/rejected reserves, independent approval, replay, reconciliation `balanced()`, paging, and upgrade persistence | — |
| Replay, idempotency, conflict | covered | Core receipt replay/conflict tests; synthetic import drill covers deterministic dry-run replay and changed-payload replay-key change | — |
| Paging and bounded queries | covered | `list_true_cost_entries`, `list_living_wage_benchmarks`, `list_worker_safety_observations`, `list_materiality_assessments` and `list_lca_assessments` cursor/limit tests and statement bounded reads | — |
| Audit and cross-tenant denial | covered | Core audit and cross-tenant denial paired with positive controls in true-cost, living-wage, worker-safety, materiality and LCA tests | — |
| Source lineage and reporting/export | partial | Core source record/version fields and statement calculation tests; synthetic import fixture/drill; crosswalk records legacy statement/analytics/views behavior; Phase 9 owner-confirmed metadata-only True cost statement summary reporting projection/snapshot/export-metadata slice implemented with canonical payload/source digests from one 512-entry bounded core snapshot per [summary reporting evidence](../true-cost-statement-summary-reporting.md); owner-confirmed Partner/Public summary visibility and owner-only retraction implemented per [visibility scope](../reporting-scope-partner-public-visibility.md) and [evidence](../partner-public-summary-visibility-reporting.md) | G3: legacy Gateway summary, analytics true-cost accounting, export/report/dashboard/public-view consumers are crosswalked; bounded summary slice does not port float/rounding/status filters, margins/denominators, binary/R2 exports or report consumer parity, which remain owner decision OD-13/reporting scope |
| Upgrade, recovery, and budget | covered | Upgrade persistence in true-cost, living-wage, worker-safety, materiality and LCA tests; owner-approved 8192 KiB core budget; reviewed-head CI manifest at #517 (`6149f152`, run `52468058346`) core 5,270,612 bytes / 5147.1 KiB (3044.9 KiB headroom; 264 methods), Forms 26 / 885.2 KiB, provider 15 / 761.7 KiB, analytics 28 / 1119.0 KiB; production restore/canary remain owner-gated | — |
| Browser/user workflow | partial | `/ops/true-cost` rendered states in frontend tests; `TrueCostControls.tsx` covers controls | G4: signed-in Orca browser pass and true-cost workflow capture remain open |

## Consumer inventory

| Consumer | Current dependency | ICP target | Cutover action | Rollback path |
|---|---|---|---|---|
| Control Plane `/ops/true-cost` (`TrueCostPage.tsx`, `TrueCostControls.tsx`, `trueCostData.ts`) | `kokonut_core` true-cost ledger/controls methods | Same ICP route | retain as reference | Legacy candidate remains available for comparison |
| Gateway true-cost summary (`services/gateway/true_cost.py`, `true_cost_routes.py`) | PostgreSQL true-cost tables and `/operator/api/true-cost/{location_id}/summary` | `kokonut_core` true-cost statement methods | migrate | Keep legacy route and database checkpoint until owner rollback window closes |
| Gateway operator authorization (`services/gateway/operator_auth.py` `true_cost_accounting` scope) | OIDC route-scoped operator grants | Core owner/member capabilities | migrate | Retain legacy grants under rollback checkpoint |
| Analytics true-cost (`services/analytics/true_cost_accounting.py`) | PostgreSQL hidden/natural/social cost computations | Core statements and `kokonut_analytics` projections | migrate | Preserve legacy analytics reads until reporting parity |
| Export/report consumers (`services/export/*` true-cost references) | Legacy export/report outputs | ICP analytics export manifests | owner decision | Retain export paths until G3 closes |
| Directus hooks/dashboards (`extensions/kokonut-hooks/src/*`, `dashboards/directus/*`) | Directus true-cost/workflow hooks and views | Core controls and audit | owner decision | Directus optional compatibility; retain reference |
| Metabase dashboards (`dashboards/metabase/*` cost/noi joins) | PostgreSQL true-cost/finance joins | `/ops/analytics` projections/export manifests | owner decision | Retain reference until reporting parity |
| Candidate tests (`tests/test_gateway_true_cost.py`, `tests/test_true_cost_accounting.py`) | PostgreSQL/Gateway/analytics acceptance checks | Rust/PocketIC `true_cost_accounting.rs`/`true_cost_controls.rs` and synthetic retirement drill | retain as reference | Do not delete until the 30-check mapping PR records disposition |

## Synthetic Adelphi import evidence

- Fixture path: `tests/fixtures/icp-retirement/adelphi/true-cost.json`
- Synthetic source id: `synthetic-adelphi-true-cost`
- Synthetic source version: `1`
- Synthetic checksum: `ef61df1aabdaad6e181560d0b1c45412d05f3b6c0129ab9083a3885f55770c0c`
- Row count: `2`
- Dry-run: `2 accepted, 0 rejected, 0 conflicts; deterministic replay equal`
- Rejects/conflicts: `missing mapping: 1 rejected / 1 accepted; existing target: 1 conflict / 1 accepted; apply-time target conflict rejected atomically`
- Independent approval: `requester self-approval rejected; independent synthetic-reviewer approval accepted`
- Apply/reconciliation: `2 applied; reconciles=true; duplicate plan apply rejected`
- Rollback/tombstone: `original reviewer rollback: 2 rolled back, 2 tombstones; requester and double rollback rejected`
- Replay/conflict: `changed payload under the same plan key changes replay key; baseline replay deterministic; core receipt replay/conflict tests cover canister idempotency`
- No-duplicate proof: `ImportStore duplicate plan apply and apply-time target conflict rejected; no partial records or execution`

## Rollback proof

Disposable synthetic drill proves approved apply, target conflict rejection,
requester rollback refusal, independent reviewer rollback with two tombstones,
and double-rollback refusal using `ImportStore`. Core true-cost tests prove
replay/conflict, controls, reconciliation, and upgrade persistence. This is not
production rollback evidence; owner backup/restore and rollback window remain
prerequisites for cutover.

## Gap register

| Gap | Blocking | Status | Link or owner decision |
|---|---|---|---|
| G1: Legacy hidden/natural/social cost, worker safety, living-wage, LCA, valuation method/uncertainty, metadata, and source-raw fields not all mapped to core true-cost records | yes | partially-decided | T1 bounded metadata (`cost_subcategory`, `affected_population`, `uncertainty_level`) and T4 CapitalFlow fields (`location_id`, `flow_type`, `status`, `source_record`, `created_by`, `created_at_ns`) implemented; T5 living-wage bounded core record implemented 17 Dec 2026 in [living-wage-benchmark.md](../living-wage-benchmark.md), worker-safety implemented 19 Dec 2026, materiality implemented 20 Dec 2026; LCA assessment Option A implemented 23 Dec 2026 per [lca-assessment.md](../lca-assessment.md); GRI indicator Option B reporting-only/deferred 23 Dec 2026 per [gri-indicator-disposition.md](../gri-indicator-disposition.md); T1b optional `source_system`/`source_id` lineage (separate strings) and server-recorded `updated_by` implemented 27 Dec 2026 in [true-cost T1b metadata](../true-cost-t1b-metadata.md); `metadata`/`source_raw`, observation-date period conversion and remaining field/lifecycle mappings remain legacy reference/deferred |
| G2: Legacy Gateway `true_cost_accounting` route scope, operator roles, and workflow consumers need capability/consumer cutover mapping | yes | open | Pending consumer cutover mapping |
| G3: Legacy summary/analytics/export/report/dashboard parity not mapped to ICP analytics/export-manifest evidence | yes | open | Crosswalk records statement/view facts; Phase 9 owner-confirmed bounded Private-only metadata-only True cost statement summary projection/snapshot/export-metadata scope implemented 27 Dec 2026 per [scope packet](../reporting-scope-true-cost-statement-summary.md) and [summary reporting evidence](../true-cost-statement-summary-reporting.md) (canonical seven-field payload/source digests, 512-entry bounded snapshot, ReportSnapshot/ExportManifest metadata rules, no artifact/R2); legacy formulas/rounding/report fields/consumers remain owner decision OD-13/reporting scope; Partner/Public summary visibility and owner-only retraction implemented per [visibility scope](../reporting-scope-partner-public-visibility.md) and [evidence](../partner-public-summary-visibility-reporting.md); OD-04 minimal batch posture: legacy reports/exports/dashboards reference; ClickHouse TTL pruning disabled; metadata-only export manifests; no binary/R2/object writes; no retention/legal-hold threshold approved; no reporting parity/cutover. See [reporting-consumer-mapping-true-cost.md](../reporting-consumer-mapping-true-cost.md), [reporting-export-retention-disposition.md](../reporting-export-retention-disposition.md), and [owner-decision-packet.md](../owner-decision-packet.md) OD-04; OD-13 T6 docs-only mapping with legacy views/floats/rounding reference in [true-cost T5/T6 dispositions](../true-cost-t5-t6-disposition.md); open owner inputs: reporting-reader/consent/privacy mapping, retention/legal-hold policy, remaining OD-13 T6 statement/report/consumer decisions, and selected true-cost view/report/dashboard/projection/digest mapping remain pending |
| G4: Signed-in Orca browser pass and true-cost workflow capture remain open | yes | open | Owner browser pass / explicit acceptance of gate open; OD-02 explicit batch deferral 19 Dec 2026; signed-in Orca gate stays open; no browser acceptance claim; human passkey/biometric pass open. See [owner-decision-packet.md](../owner-decision-packet.md) OD-02 and [browser-acceptance-runbook.md](../browser-acceptance-runbook.md) |

## Evidence

- Commands: `python3 -m pytest tests/test_icp_true_cost_crosswalk.py -q`;
  `cargo test --locked -p kokonut-core --test true_cost_accounting`;
  `cargo test --locked -p kokonut-core --test true_cost_controls`;
  `cargo test --locked -p kokonut-core --test living_wage`;
  `cargo test --locked -p kokonut-core --test worker_safety`;
  `cargo test --locked -p kokonut-core --test materiality_assessment`;
  `cargo test --locked -p kokonut-core --test lca_assessment`;
  `cargo test --locked -p kokonut-true-cost`;
  `cargo test --locked -p kokonut-import --test retirement_fixtures`;
  T2/T3 mapping: [true-cost-status-and-amount-mapping.md](../true-cost-status-and-amount-mapping.md);
  `python3 scripts/check_icp_retirement_evidence.py --require-all`;
  `python3 scripts/icp_retirement_fixtures.py --check`; frontend
  `cd apps/frontend && npm test` and typecheck/lint/build.
- Historical slice gate (earlier head): `./scripts/ci-icp-pocket-ic.sh` exit 0
  with all eight manifest/contract artifacts valid, **230 core service
  methods at that head**, both LCA PocketIC
  tests passed (`lca_assessment_create_status_paging_isolation_and_upgrade`
  and `lca_assessment_rejects_registered_agents`), and **169 upgrade tests
  passed (3 ignored)**.
- Crosswalk fixture: `tests/fixtures/icp/true_cost_crosswalk.json`
  accounts for every legacy hidden/natural/social/capital-flow column and
  core `LedgerEntry`/`CapitalFlow` field, secondary safety/wage/LCA/GRI/
  materiality tables (living-wage, worker-safety, materiality and LCA bounded
  core records partially-mapped), views, vocabularies and statement facts; owner
  decision OD-13.
- Artifact budget (current reviewed-head reference): owner-approved 8192 KiB
  core budget; reviewed-head CI manifest at #517 (`6149f152`, run
  `52468058346`) is **5,270,612 bytes / 5147.1 KiB** (**3044.9 KiB headroom;
  264 core methods**), Forms 906,437 / 885.2 KiB (26), provider 779,982 /
  761.7 KiB (15), analytics 1,145,815 / 1119.0 KiB (28); production
  restore/canary remain owner-gated.
- Browser/role evidence: rendered true-cost states and controls tests; no
  signed-in Orca capture yet (G4).
- Candid/bindings reproduction: `python3 scripts/check_icp_contract.py`
  (264 core methods at the #517 reviewed head) and
  `npm run generate:icp-bindings` diff gate; T1 adds
  metadata fields to `TrueCostEntryInput`/`TrueCostEntry`, T4 adds
  `CapitalFlowType` plus fields on `CapitalFlowInput`/`CapitalFlow`, T5
  adds `LivingWageBenchmarkStatus`/`LivingWageBenchmarkInput`/
  `LivingWageBenchmark`/`LivingWageBenchmarkPage`,
  `create_living_wage_benchmark`, `supersede_living_wage_benchmark`,
  `get_living_wage_benchmark` and `list_living_wage_benchmarks`, and
  worker-safety adds `WorkerSafetyIncidentType`/`WorkerSafetySeverity`/
  `WorkerSafetyObservationStatus`/`WorkerSafetyObservationInput`/
  `WorkerSafetyObservation`/`WorkerSafetyObservationPage`,
  `create_worker_safety_observation`,
  `update_worker_safety_observation_status`,
  `get_worker_safety_observation` and `list_worker_safety_observations`,
  materiality adds `MaterialityStakeholderGroup`/`MaterialityTopicCategory`/
  `MaterialityPriorityLevel`/`MaterialityAssessmentStatus`/
  `MaterialityAssessmentInput`/`MaterialityAssessment`/
  `MaterialityAssessmentPage`, `create_materiality_assessment`,
  `publish_materiality_assessment`, `get_materiality_assessment` and
  `list_materiality_assessments`, LCA adds `LcaLifecycleStage`/
  `LcaAssessmentStatus`/`LcaAssessmentInput`/`LcaAssessment`/
  `LcaAssessmentPage`, `create_lca_assessment`,
  `update_lca_assessment_status`, `get_lca_assessment` and
  `list_lca_assessments`, with regenerated bindings.

- Phase 9 preparation refresh (28 Dec 2026): evidence baseline refreshed at
  `develop` `898d5b724b517750b9ff4fca73c748ea3be58960` (#512; source tree
  unchanged from #511 merge `271a6630`); reviewed-head CI manifest at #511
  (`60a337f6`, run `52389114577`) is core 5,270,612 bytes / 5147.1 KiB
  (3044.9 KiB headroom under the owner-approved 8192 KiB budget; 264 methods),
  Forms 906,437 / 885.2 KiB (26), provider 779,982 / 761.7 KiB (15), analytics
  1,122,370 / 1096.1 KiB (27); [synthetic import rehearsal](../phase-9-synthetic-import-rehearsal.md)
  revalidated all ten synthetic fixtures and the `kokonut-import` drill at
  this head; [owner input manifest](../phase-9-owner-input-manifest.md) keeps
  this domain's real-source inputs `PENDING — owner input`. No real source/
  import, production or retirement claim.

## Owner decision

Preparation refresh (28 Dec 2026): this per-domain decision packet links the
current-head rehearsal and PENDING owner inputs above; all recorded owner
scope inputs and open gates remain unchanged, and the owner decision remains
pending and owner-only.

Recorded owner scope input (16 Dec 2026):
- OD-13 first incremental slice: T2+T3 mapping decisions recorded in
  [true-cost-status-and-amount-mapping.md](../true-cost-status-and-amount-mapping.md)
  (legacy draft/verified/published status mapping; core Rejected is core-only;
  exact NUMERIC(12,2) USD → integer UsdCents mapping with precision/overflow
  rejection for owner review; legacy float analytics remain G3/T6 reporting
  scope).
- OD-13 decisions 17 Dec 2026: T1 bounded three-field subset
  (`cost_subcategory`, `affected_population`, `uncertainty_level`) and T4
  `CapitalFlow` fields implemented in separate storage-layout PRs (T4 adds
  optional `location_id`, `flow_type` investment/depletion/regeneration/
  transfer, existing `status` Draft/Verified/Published/Rejected, optional
  `source_record`, server-set `created_by`/`created_at_ns`; new records default
  Draft/Transfer; observation_date/updated_at/updated_by/metadata/source_raw
  and legacy source lineage mapping deferred; no credit, payment or treasury
  execution); T5 all five secondary tables scoped for later focused proposals;
  T6 documentation-only mapping in
  [true-cost T5/T6 dispositions](../true-cost-t5-t6-disposition.md).
- OD-13 decisions 23 Dec 2026: T5 LCA assessment selected Option A bounded core
  `LcaAssessment` record with contract and implementation evidence in
  [lca-assessment.md](../lca-assessment.md); GRI indicator selected Option B
  reporting-only/deferred in [gri-indicator-disposition.md](../gri-indicator-disposition.md).
- OD-13 T5 living-wage selection recorded and implemented 17 Dec 2026 in
  [living-wage-benchmark.md](../living-wage-benchmark.md) (selection in
  [true-cost T5 secondary tables proposal](../true-cost-t5-secondary-tables-proposal.md)):
  bounded core living-wage benchmark record (stable `benchmark_key`,
  `location_id`, `benchmark_date`, `country` max 100 bytes, positive integer
  USD cents hourly/minimum wage, optional `source` max 200 bytes,
  `Active`/`Superseded`, server `created_by`/`created_at_ns`; one active row per
  location via active-location index; owner-managed create/supersede with
  `ManageRegistry` writers, registered agents rejected, explicit
  `Active -> Superseded` terminal transition with bounded reason/evidence,
  replay/conflict, audit, paging and cross-tenant isolation); legacy `5.0`
  fallback, first-active-row selection and wage-score formulas remain
  reporting-only.
- OD-13 T5 worker-safety selection recorded and implemented 19 Dec 2026 in
  [worker-safety-observation.md](../worker-safety-observation.md) (selection in
  [true-cost T5 owner-decision packet](../true-cost-t5-owner-decision-packet.md)):
  bounded core `WorkerSafetyObservation` record (stable `observation_key`,
  `location_id`, `observation_date`, closed incident/severity enums,
  non-negative `days_lost` and `medical_cost_cents`, `Open`/`Investigating`/
  `Resolved`/`Closed` strictly forward-only status updates with bounded
  reason/evidence, create/update_status/get/list, `ManageRegistry` writes and
  `ReadRegistry` reads with registered-agent rejection, replay/conflict/audit/
  paging/tenant isolation, storage map 74); legacy free-text/private worker
  fields and human-capital safety-score formulas remain reporting-only.
- OD-13 T5 materiality assessment selection recorded and implemented 20 Dec
  2026 in [materiality-assessment.md](../materiality-assessment.md) (selection
  in [true-cost T5 owner-decision packet](../true-cost-t5-owner-decision-packet.md)):
  bounded core `MaterialityAssessment` record (stable `assessment_key`,
  `location_id`, `assessment_date`, closed stakeholder/topic enums,
  `material_topic` max 200 bytes, importance values 1..5, optional
  `current_performance`, derived priority High/Medium/Low, `Draft` -> `Published`
  terminal publish transition with bounded reason/evidence,
  create/publish/get/list, `ManageRegistry` writes and `ReadRegistry` reads with
  registered-agent rejection, replay/conflict/audit/paging/tenant isolation,
  storage map 75); legacy `notes` free text and GRI compliance/materiality
  report formulas remain reporting-only.
- OD-13 T5 LCA assessment Option A selected and implemented 23 Dec 2026 in
  [lca-assessment.md](../lca-assessment.md): bounded
  core `LcaAssessment` record with stable identity/location/optional
  crop_cycle, YYYY-MM-DD date, closed lifecycle-stage enum, bounded input/unit
  labels, exact `10^-4` scaled quantity and optional footprints bounded to
  legacy `NUMERIC(12,4)`, bounded source refs, strict forward-only adjacent
  `Draft -> Verified -> Published` updates with reason/evidence, and planned
  create/update_status/get/list with `ManageRegistry`/`ReadRegistry` and
  registered-agent rejection; per-unit/intensity formulas remain
  reporting-only.
- OD-13 T5 GRI indicator Option B selected 23 Dec 2026 in
  [gri-indicator-disposition.md](../gri-indicator-disposition.md):
  reporting-only/deferred; no core record, dynamic SQL or arbitrary table
  execution; legacy table/consumer remain reference-only under G3/OD-04.

Recorded batch dispositions (owner decision remains pending; gap statuses/blocking unchanged):
- OD-01: OD-01 synthetic-only batch disposition; real exports/checksums/mappings/dry-run/apply/reconciliation/rollback remain owner-gated/private ([owner-decision-packet.md](../owner-decision-packet.md) OD-01).
- OD-02: OD-02 explicit batch deferral 19 Dec 2026; signed-in Orca gate stays open; no browser acceptance claim; human passkey/biometric pass open. See [owner-decision-packet.md](../owner-decision-packet.md) OD-02, [browser-acceptance-runbook.md](../browser-acceptance-runbook.md)).
- OD-04: OD-04 minimal batch posture 19 Dec 2026: mapping docs only; legacy reports/exports/dashboards reference; ClickHouse TTL pruning disabled; metadata-only export manifests; no binary/R2/object writes; no retention/legal-hold threshold approved; no reporting parity/cutover. See [reporting-consumer-mapping-true-cost.md](../reporting-consumer-mapping-true-cost.md), [reporting-export-retention-disposition.md](../reporting-export-retention-disposition.md), [owner-decision-packet.md](../owner-decision-packet.md) OD-04). OD-13 T6 docs-only mapping leaves legacy views/floats/rounding as reference; open owner inputs: reporting-reader/consent/privacy mapping, retention/legal-hold policy, OD-13 T6 statement/report/consumer decisions, and selected true-cost view/report/dashboard/projection/digest mapping remain pending.

<pending: proceed / repeat-evidence / defer / stop — owner only>
