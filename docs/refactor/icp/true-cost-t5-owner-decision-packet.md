# True-cost T5 remaining tables — owner-decision packet

**Status:** documentation-only consolidation prepared 19 Dec 2026 for the four
remaining True-cost T5 secondary tables `worker_safety_observation`,
`lca_assessment`, `gri_indicator` and `materiality_assessment`, updated 23 Dec
2026 with the final owner selections. **The owner selected and implemented the
bounded core `WorkerSafetyObservation` record on 19 Dec 2026 in
[worker-safety observation](worker-safety-observation.md) and the bounded core
`MaterialityAssessment` record on 20 Dec 2026 in
[materiality assessment](materiality-assessment.md); on 23 Dec 2026 the owner
selected LCA assessment **Option A — bounded core record** in [LCA
assessment](lca-assessment.md) pending a separate focused implementation PR,
and GRI indicator **Option B — reporting-only / deferred** in [GRI indicator
disposition](gri-indicator-disposition.md). No legacy table/row migration,
legacy schema change, formula, unit/scale/rounding, human gate, public view,
reporting parity, legacy deletion, runtime grant change, domain retirement,
cutover or production acceptance is approved or claimed here.** True cost +
controls remains evidence-collection / owner decision pending.

Source basis: [true-cost T5 secondary tables proposal](true-cost-t5-secondary-tables-proposal.md),
[incremental scope True cost](incremental-scope-true-cost.md),
[true-cost retirement evidence](retirement/true-cost.md),
[true-cost T5/T6 dispositions](true-cost-t5-t6-disposition.md),
[living-wage benchmark slice](living-wage-benchmark.md),
[OD-13 owner-decision packet](owner-decision-packet.md),
`schemas/postgres/062_true_cost_accounting.sql`,
`schemas/seeds/062_true_cost_accounting.sql`,
`services/analytics/true_cost_accounting.py`,
`services/analytics/life_cycle.py`,
`services/analytics/gri_reporting.py`, and
`tests/fixtures/icp/true_cost_crosswalk.json`.

## Recorded context and boundary

- OD-13 records that all five T5 secondary tables were scoped for later focused
  proposals with explicit field/lifecycle/formula input; no code was included
  in that batch ([true-cost T5/T6 dispositions](true-cost-t5-t6-disposition.md)).
- The owner selected and implemented the bounded `LivingWageBenchmark` core
  record on 17 Dec 2026 ([living-wage-benchmark.md](living-wage-benchmark.md)),
  the bounded `WorkerSafetyObservation` core record on 19 Dec 2026
  ([worker-safety-observation.md](worker-safety-observation.md)) and the
  bounded `MaterialityAssessment` core record on 20 Dec 2026
  ([materiality-assessment.md](materiality-assessment.md)); on 23 Dec 2026 LCA
  assessment was selected **Option A** in [lca-assessment.md](lca-assessment.md)
  pending implementation and GRI indicator **Option B** reporting-only/deferred
  in [gri-indicator-disposition.md](gri-indicator-disposition.md).
- The crosswalk records `worker_safety_observation` as `partially-mapped` to
  `WorkerSafetyObservation`, `materiality_assessment` as `partially-mapped` to
  `MaterialityAssessment`, and the two remaining tables as
  `unmapped-owner-decision` with target `none in core true-cost ledger`
  (`tests/fixtures/icp/true_cost_crosswalk.json`). Core has `LedgerEntry`,
  cost allocations, budgets, capital flows, reserves, reconciliation and
  `TrueCostStatement` using checked integer cents, plus living-wage,
  worker-safety and materiality records; LCA assessment is owner-selected
  Option A pending implementation in [lca-assessment.md](lca-assessment.md) and
  GRI indicator is owner-disposed reporting-only/deferred in
  [gri-indicator-disposition.md](gri-indicator-disposition.md) without a core
  record ([incremental scope True cost](incremental-scope-true-cost.md)).
- Legacy schema uses UUID IDs, `NUMERIC`/`TIMESTAMPTZ`, free-text JSONB
  metadata/source-raw fields and table-specific status sets. Core uses stable
  string keys, integer `UsdCents`, nanoseconds, bounded text/evidence refs and
  typed enums (`tests/fixtures/icp/true_cost_crosswalk.json`,
  `boundary_notes`).
- The retirement evidence records G1 as partially decided: T1/T4 fields and
  the T5 living-wage, worker-safety and materiality records are implemented;
  LCA assessment is owner-selected pending implementation, GRI indicator is
  reporting-only/deferred, and `observation_date`, `updated_at`,
  `updated_by`, `metadata`, `source_raw` and legacy source-lineage mapping
  are deferred ([true-cost retirement evidence](retirement/true-cost.md)).
- T6/reporting facts, views and legacy analytics consumers remain legacy
  reference and overlap OD-04; no reporting parity is claimed
  ([true-cost T5/T6 dispositions](true-cost-t5-t6-disposition.md)).

## Common decision options and questions

For each table the owner must state whether the disposition is:

- **Option A — implement a bounded core record** in a later focused PR;
- **Option B — defer** the table; or
- **Option C — retain as legacy/reporting reference**.

If implementing, the owner must provide exact:

- selected fields and bounded types/lengths/enums, nullable vs required, and
  exact defaults; no raw `metadata`, `source_raw`, unbounded text/JSON,
  private worker/identity data or arbitrary SQL is accepted by default;
- numeric units, scales, integer representations and rounding/rejection policy
  for amounts/quantities/footprints (T3 USD cents policy applies only where
  explicitly selected; no float money or invented rounding);
- lifecycle states/transitions, human review/independent-approval gates,
  actor/permission rules, audit/evidence refs, replay/conflict and paging;
- authorization/tenant scope, consumer/reporting disposition and dedup/key
  rules (legacy UUID → stable key mapping);
- whether any legacy analytics formula is ported, kept reporting-only,
  deferred or rejected — no formula or fallback constant is ported without
  explicit owner confirmation.

## 1. `worker_safety_observation`

### Exact legacy/schema facts

`schemas/postgres/062_true_cost_accounting.sql`, table
`worker_safety_observation`:

| Column | Type / default / constraint |
|---|---|
| `id` | `UUID PRIMARY KEY DEFAULT gen_random_uuid()` |
| `location_id` | `UUID NOT NULL REFERENCES location(id) ON DELETE CASCADE` |
| `observation_date` | `DATE NOT NULL DEFAULT CURRENT_DATE` |
| `incident_type` | `VARCHAR(100) NOT NULL`, CHECK `injury`, `near_miss`, `illness`, `exposure`, `other` |
| `severity` | `VARCHAR(50) NOT NULL DEFAULT 'minor'`, CHECK `minor`, `moderate`, `serious`, `critical` |
| `description` | `TEXT NOT NULL` |
| `affected_worker` | `VARCHAR(200)` nullable |
| `root_cause` | `TEXT` nullable |
| `corrective_action` | `TEXT` nullable |
| `days_lost` | `INT DEFAULT 0` nullable |
| `medical_cost_usd` | `NUMERIC(10,2) DEFAULT 0` nullable |
| `status` | `VARCHAR(50) NOT NULL DEFAULT 'open'`, CHECK `open`, `investigating`, `resolved`, `closed` |
| `metadata` | `JSONB DEFAULT '{}'::jsonb` |
| `source_system`, `source_id`, `source_raw` | `TEXT` nullable |
| `created_at`, `updated_at` | `TIMESTAMPTZ NOT NULL DEFAULT now()`, updated-at trigger |
| `created_by`, `updated_by` | `UUID` nullable |

Indexes: `idx_safety_location`, `idx_safety_type`, `idx_safety_status`.
Crosswalk target: none in core true-cost ledger; disposition
`unmapped-owner-decision`. The seed file `schemas/seeds/062_true_cost_accounting.sql`
contains no `worker_safety_observation` insert. Legacy consumer
`services/analytics/true_cost_accounting.py` (`compute_human_capital_score`)
counts `resolved`/`closed` incidents by severity; safety score =
`max(0, 25 - serious_or_critical * 10 - moderate * 3)`, then combined with
training/wage/wellbeing scores into an advisory human-capital score rounded to
one decimal. The same function uses the living-wage `5.0` fallback and other
components; none of those formulas is approved or ported here.

### Proposed decision options

- **A — bounded core safety record** (or an owner-selected mapping to an
  existing hidden-cost/health record if the owner chooses that mapping);
- **B — defer**;
- **C — retain as legacy/reference**.

### Owner questions

1. Implement a bounded safety record, map it to an existing core record such
   as hidden cost/health, or defer/retain as legacy reference?
2. Exact selected fields, bounds, required/nullable/default rules; whether
   `affected_worker`, free-text `description`, `root_cause` and
   `corrective_action` are disallowed, bounded or private; `days_lost`
   bounds and whether non-negative; `medical_cost_usd` integer-cent
   representation and whether optional/default zero.
3. Whether `incident_type` and `severity` reuse legacy enums or a new closed
   enum; status lifecycle/transitions and mapping of
   `open`/`investigating`/`resolved`/`closed`; human review/approval
   gates, actor/permission rules, evidence refs, audit, replay/conflict and
   paging.
4. Whether the human-capital safety-score formula/thresholds are
   reporting-only or explicitly ported, and reporting/consumer cutover
   prerequisites.

### Owner selection (19 Dec 2026)

Owner selected **Option A — bounded core safety record** and confirmed the
contract implemented in [worker-safety-observation.md](worker-safety-observation.md):
stable `observation_key`, required `location_id`, `observation_date`
YYYY-MM-DD, closed `WorkerSafetyIncidentType` and `WorkerSafetySeverity`
enums, non-negative `days_lost` `u32`, non-negative `medical_cost_cents`
`i64` integer USD cents, `WorkerSafetyObservationStatus`
`Open`/`Investigating`/`Resolved`/`Closed` with strictly forward-only
status updates, bounded reason/evidence, create/update_status/get/list methods,
`ManageRegistry`/`ReadRegistry` with registered-agent rejection,
replay/conflict/audit/paging/tenant isolation and storage map 74. Legacy
free-text/private worker fields (`affected_worker`, `description`,
`root_cause`, `corrective_action`), metadata/source fields,
updated_at/updated_by and the human-capital safety-score formula remain
reporting-only and are not ported.

## 2. `lca_assessment`

### Exact legacy/schema facts

`schemas/postgres/062_true_cost_accounting.sql`, table `lca_assessment`:

| Column | Type / default / constraint |
|---|---|
| `id` | `UUID PRIMARY KEY DEFAULT gen_random_uuid()` |
| `location_id` | `UUID NOT NULL REFERENCES location(id) ON DELETE CASCADE` |
| `crop_cycle_id` | `UUID REFERENCES crop_cycle(id) ON DELETE SET NULL` nullable |
| `assessment_date` | `DATE NOT NULL DEFAULT CURRENT_DATE` |
| `lifecycle_stage` | `VARCHAR(100) NOT NULL`, CHECK `input_production`, `cultivation`, `harvest`, `processing`, `transport`, `packaging`, `disposal`, `other` |
| `input_type` | `VARCHAR(200) NOT NULL` |
| `quantity` | `NUMERIC(12,4) NOT NULL DEFAULT 0` |
| `unit` | `VARCHAR(50) NOT NULL` (free-form legacy text; seed values include `kg`, `hectares`, `tonnes`) |
| `carbon_footprint_kg_co2e` | `NUMERIC(12,4) DEFAULT 0` nullable |
| `water_footprint_liters` | `NUMERIC(12,4) DEFAULT 0` nullable |
| `energy_footprint_kwh` | `NUMERIC(12,4) DEFAULT 0` nullable |
| `waste_generated_kg` | `NUMERIC(12,4) DEFAULT 0` nullable |
| `source_record_ids` | `JSONB DEFAULT '[]'::jsonb` |
| `status` | `VARCHAR(50) NOT NULL DEFAULT 'draft'`, CHECK `draft`, `verified`, `published` |
| `metadata` | `JSONB DEFAULT '{}'::jsonb` |
| `source_system`, `source_id`, `source_raw` | `TEXT` nullable |
| `created_at`, `updated_at` | `TIMESTAMPTZ NOT NULL DEFAULT now()`, updated-at trigger |
| `created_by`, `updated_by` | `UUID` nullable |

Indexes: `idx_lca_location`, `idx_lca_stage`, `idx_lca_crop`.
Crosswalk target: none in core true-cost ledger; disposition
`unmapped-owner-decision`. Seed rows are four `published` Adelphi records
(`input_production`, `cultivation`, `harvest`, `transport`) with
`source_system = 'pilot_seed'` and `source_raw` JSON text. Legacy consumers
`services/analytics/life_cycle.py`:

- `compute_product_carbon_footprint` groups
  `verified`/`published` rows by `lifecycle_stage`; sums carbon/water/
  energy/waste/quantity; stage values rounded to 2 decimals; per-unit
  footprints = `total / total_quantity` rounded 4 (carbon), 2 (water), 4
  (energy), 4 (waste) with zero-denominator fallback 0; ordered by
  `total_co2e DESC`.
- `compute_water_footprint` sums `verified`/`published` water by stage,
  rounds to 2, zero not special-cased; also reads `water_access` rows with
  `status = 'active'`.
- `compute_lca_summary` groups `verified`/`published` rows, sums totals
  and counts assessments, rounds sums to 2; `carbon_intensity` = `total_co2e / total_assessments`
  rounded 2 with zero-denominator fallback 0.

### Proposed decision options

- **A — bounded core LCA assessment record**;
- **B — defer**;
- **C — retain as legacy/reporting reference**.

### Owner questions

1. Implement a bounded LCA record or leave as legacy/reporting reference?
2. Exact selected fields and bounds for `quantity` and the four footprints;
   closed unit vocabulary vs source-defined free-form `unit` (no unit or
   semantic invention); integer scaling representation and rejection/rounding
   policy for `NUMERIC(12,4)` values and physical units (kg CO2e, liters,
   kWh, kg); `input_type` and `lifecycle_stage` bounds/enums;
   `assessment_date` representation; `crop_cycle_id` mapping to core;
   `source_record_ids` mapping to bounded evidence refs.
3. Status lifecycle `draft`/`verified`/`published` (and core-only
   rejected/rework if selected), independent human review/publication gates,
   actor/permission rules, evidence/audit/replay/paging and cross-tenant scope.
4. Whether per-unit/intensity formulas, rounding places and zero-denominator
   fallbacks are reporting-only or explicitly ported; reporting/consumer
   prerequisites.

### Owner selection (23 Dec 2026)

Owner selected **Option A — bounded core LCA assessment record** and confirmed
the contract recorded in [lca-assessment.md](lca-assessment.md): stable
`organization_id`/`assessment_key`/`location_id` + optional
`crop_cycle_id`; required YYYY-MM-DD `assessment_date`; closed
`LcaLifecycleStage` enum; trimmed `input_type` max 200 bytes and `unit` max
50 bytes (source label, no conversion); u64 fixed-point `quantity_scaled` and
optional four footprint scaled fields exact `10^-4` bounded to legacy
`NUMERIC(12,4)` max `999_999_999_999` scaled; optional bounded source refs max
32 × 1–120 bytes; strict forward-only adjacent `Draft -> Verified -> Published`
status updates with bounded reason/evidence refs; planned
create/update_status/get/list methods with `ManageRegistry`/`ReadRegistry`,
registered-agent rejection, replay/conflict, audit, paging, tenant isolation
and storage map 76. Implementation is pending a separate focused PR; per-unit
and intensity formulas remain reporting-only.

## 3. `gri_indicator`

### Exact legacy/schema facts

`schemas/postgres/062_true_cost_accounting.sql`, table `gri_indicator`:

| Column | Type / default / constraint |
|---|---|
| `id` | `UUID PRIMARY KEY DEFAULT gen_random_uuid()` |
| `gri_code` | `VARCHAR(20) NOT NULL UNIQUE` |
| `gri_standard` | `VARCHAR(100) NOT NULL` |
| `indicator_name` | `VARCHAR(200) NOT NULL` |
| `description` | `TEXT` nullable |
| `platform_metric_key` | `VARCHAR(100)` nullable |
| `platform_table` | `VARCHAR(100)` nullable |
| `platform_field` | `VARCHAR(100)` nullable |
| `data_type` | `VARCHAR(50) NOT NULL DEFAULT 'quantitative'`, CHECK `quantitative`, `qualitative` |
| `status` | `VARCHAR(50) NOT NULL DEFAULT 'active'`, CHECK `active`, `deprecated` |
| `metadata` | `JSONB DEFAULT '{}'::jsonb` |
| `created_at`, `updated_at` | `TIMESTAMPTZ NOT NULL DEFAULT now()`, updated-at trigger |

No `location_id`, `created_by` or `updated_by` column. Crosswalk target: none
in core true-cost ledger; disposition `unmapped-owner-decision`. Seed contains
ten `active` indicators with `platform_metric_key` NULL and `platform_table`
references such as `expense_event`, `resource_consumption`, `water_access`,
`ghg_emissions_inventory`, `climate_impact_summary`, `staff`,
`worker_safety_observation`, `training_session`,
`community_governance_mechanism` and `revenue_event`; one seed row
(`GRI 413-1`) is `qualitative`. Legacy consumer
`services/analytics/gri_reporting.py` (`compute_gri_compliance_score`): reads
active indicators; if `platform_table` is set, executes dynamic SQL
`SELECT COUNT(*) FROM {platform_table} WHERE location_id = %s LIMIT 1`
(catching exceptions as not covered; `platform_field` and
`platform_metric_key` are not queried); compliance percentage =
`covered / total * 100` rounded to 1 decimal with zero-total fallback 0. The
source-table query is legacy dynamic SQL and is not safe or approved for core
implementation as-is.

### Proposed decision options

- **A — bounded core reference/mapping record** (owner-selected fields only);
- **B — reporting-only mapping table / defer**;
- **C — deferred legacy reference**.

### Owner questions

1. Is `gri_indicator` a core reference record, a reporting-only mapping
   table, or deferred legacy reference?
2. Exact selected fields/bounds/enums; key/unique semantics (`gri_code`
   vs stable key); `gri_standard`/`indicator_name`/`description` bounds;
   whether `data_type` uses legacy enum; status lifecycle
   `active`/`deprecated` and permissions/roles; whether global (no
   location/tenant column) authority is intended.
3. If core mapping is selected, exact allowlisted metric/table/field
   reference semantics (no arbitrary table SQL, no unvalidated dynamic query),
   bounded reference form, validation, and synchronization/cutover rules for
   mapping rows.
4. Whether compliance coverage formula/rounding is reporting-only; reporting/
   consumer prerequisites.

### Owner selection (23 Dec 2026)

Owner selected **Option B — reporting-only mapping / defer** recorded in
[gri-indicator-disposition.md](gri-indicator-disposition.md): no core GRI
record, no dynamic SQL or arbitrary table execution, no schema/migration or
legacy deletion; legacy table/consumer stay reference-only and GRI remains
under G3 reporting/consumer scope and OD-04.

## 4. `materiality_assessment`

### Exact legacy/schema facts

`schemas/postgres/062_true_cost_accounting.sql`, table
`materiality_assessment`:

| Column | Type / default / constraint |
|---|---|
| `id` | `UUID PRIMARY KEY DEFAULT gen_random_uuid()` |
| `location_id` | `UUID NOT NULL REFERENCES location(id) ON DELETE CASCADE` |
| `assessment_date` | `DATE NOT NULL DEFAULT CURRENT_DATE` |
| `stakeholder_group` | `VARCHAR(100) NOT NULL`, CHECK `farmers`, `workers`, `community`, `funders`, `buyers`, `regulators`, `other` |
| `material_topic` | `VARCHAR(200) NOT NULL` |
| `topic_category` | `VARCHAR(100) NOT NULL`, CHECK `environmental`, `social`, `economic`, `governance`, `other` |
| `importance_to_stakeholder` | `INT NOT NULL DEFAULT 3 CHECK (1–5)` |
| `importance_to_business` | `INT NOT NULL DEFAULT 3 CHECK (1–5)` |
| `current_performance` | `INT DEFAULT 3 CHECK (1–5)` nullable |
| `priority_level` | `VARCHAR(50) GENERATED ALWAYS AS (...) STORED` — `high` when stakeholder ≥4 AND business ≥4; `medium` when stakeholder ≥3 OR business ≥3; otherwise `low` |
| `notes` | `TEXT` nullable |
| `status` | `VARCHAR(50) NOT NULL DEFAULT 'draft'`, CHECK `draft`, `published` |
| `metadata` | `JSONB DEFAULT '{}'::jsonb` |
| `created_at`, `updated_at` | `TIMESTAMPTZ NOT NULL DEFAULT now()`, updated-at trigger |
| `created_by`, `updated_by` | `UUID` nullable |

Indexes: `idx_materiality_location`, `idx_materiality_priority`.
Crosswalk target: none in core true-cost ledger; disposition
`unmapped-owner-decision`. Seed contains five `published` Adelphi rows.
Legacy consumer `services/analytics/gri_reporting.py`
(`compute_materiality_matrix`): selects `published` rows for the location
ordered by `importance_to_stakeholder DESC, importance_to_business DESC`;
returns `notes` in the matrix output plus counts by `priority_level` and
per-category counts and averages of stakeholder/business importance rounded to
1 decimal.

### Proposed decision options

- **A — bounded core materiality record**;
- **B — defer**;
- **C — retain as legacy/reporting reference**.

### Owner questions

1. Implement a bounded materiality record or leave as legacy/reporting
   reference?
2. Exact fields/bounds/enums and required/nullable/default rules; whether
   `priority_level` is computed by the same source formula or stored/derived
   differently; `notes` privacy/bounds; `metadata`/source-lineage
   disposition; `current_performance` nullability; key/dedup rules.
3. Status lifecycle `draft`/`published`, human review/publish gates,
   actor/permission rules, evidence/audit/replay/paging and cross-tenant scope.
4. Whether category averages/order/reporting formulas are reporting-only;
   reporting/consumer prerequisites.

## Acceptance gates for any approved T5 slice

- One focused PR per concern; storage-layout change and migration separate
  from authorization change; exact owner-selected fields/bounds/units/scales/
  formulas/lifecycle recorded before implementation.
- Tests for field validation/bounds, integer-cent invariants where money is
  selected, replay/conflict, independent review/approval gates where
  applicable, actor permissions, paging, cross-tenant denial, audit and
  upgrade persistence; core artifact within 4096 KiB (refresh at merged head,
  as recorded in [incremental scope True cost](incremental-scope-true-cost.md)
  and [true-cost retirement evidence](retirement/true-cost.md)).
- No float money, no invented formulas, thresholds, units, scales or rounding,
  no credit/payment/treasury execution, no public view or reporting parity
  without owner confirmation.
- Update the crosswalk/evidence gap statuses and retirement evidence in the
  same PR without marking the domain retired or deleting legacy code; no
  option selected here changes runtime privilege boundaries.

### Owner selection (20 Dec 2026)

Owner selected **Option A — bounded core materiality record** and confirmed the
contract implemented in [materiality-assessment.md](materiality-assessment.md):
stable `assessment_key`, required `location_id`, `assessment_date` YYYY-MM-DD,
closed `MaterialityStakeholderGroup` and `MaterialityTopicCategory` enums,
`material_topic` max 200 bytes, `importance_to_stakeholder` and
`importance_to_business` 1..5, optional `current_performance` 1..5, derived
`MaterialityPriorityLevel` High/Medium/Low per the legacy schema rule,
`MaterialityAssessmentStatus` `Draft` -> `Published` terminal
`publish_materiality_assessment` transition with bounded reason/evidence,
create/publish/get/list methods, `ManageRegistry`/`ReadRegistry` with
registered-agent rejection, replay/conflict/audit/paging/tenant isolation and
storage map 75. Legacy `notes` free text, metadata/source fields,
updated_at/updated_by and GRI compliance/materiality report formulas remain
reporting-only and are not ported.

## Non-claims

LCA assessment Option A is owner-selected with contract recorded in
[lca-assessment.md](lca-assessment.md) pending implementation; GRI indicator
Option B is owner-disposed reporting-only/deferred in
[gri-indicator-disposition.md](gri-indicator-disposition.md); worker-safety,
living-wage and materiality Option A are selected and implemented in
[worker-safety-observation.md](worker-safety-observation.md),
[living-wage-benchmark.md](living-wage-benchmark.md) and
[materiality-assessment.md](materiality-assessment.md). No legacy table/row
migration, legacy schema change, formula, unit/scale/rounding, human gate,
public view, reporting parity, legacy deletion, domain retirement, runtime
grant change, cutover or production acceptance is approved or claimed by this
packet.
