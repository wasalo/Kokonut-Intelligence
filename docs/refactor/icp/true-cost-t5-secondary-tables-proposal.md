# True-cost T5 secondary tables — source inventory and owner questions

**Status:** documentation-only source-inventory proposal prepared 17 Dec 2026
in response to the OD-13 T5 scope decision. Owner selected and implemented the
`living_wage_benchmark` bounded core record first slice on 17 Dec 2026 in
[living-wage-benchmark.md](living-wage-benchmark.md), the
`worker_safety_observation` bounded core record second slice on 19 Dec 2026
in [worker-safety-observation.md](worker-safety-observation.md), the
`materiality_assessment` bounded core record third slice on 20 Dec 2026 in
[materiality-assessment.md](materiality-assessment.md), and the
`lca_assessment` bounded core record fourth slice on 23 Dec 2026 in
[lca-assessment.md](lca-assessment.md). The final `gri_indicator` table is
owner-disposed Option B reporting-only/deferred in
[gri-indicator-disposition.md](gri-indicator-disposition.md).
**This document itself implements no core record, schema, field, formula,
unit/scale/rounding, lifecycle, human gate, report or legacy retirement; True
cost + controls remains evidence-collection / owner decision pending.**

Source basis: `schemas/postgres/062_true_cost_accounting.sql`,
`schemas/seeds/062_true_cost_accounting.sql`,
`services/analytics/true_cost_accounting.py`,
`services/analytics/life_cycle.py`,
`services/analytics/gri_reporting.py`,
`tests/fixtures/icp/true_cost_crosswalk.json`, and
[true-cost.md](retirement/true-cost.md). Runtime privilege boundaries for
these relations remain legacy/candidate evidence; no runtime grant change is
made here.

## Common cross-cutting questions

For each table the owner must state whether the disposition is **implement a
bounded core record in a later focused PR**, **defer**, or **retain as legacy
reference**. If implementing, provide exact:

- selected fields and bounded types/lengths/enums, nullable vs required,
  and exact defaults; no raw `metadata`, `source_raw`, unbounded text/JSON,
  private worker/identity data or arbitrary SQL is accepted by default;
- numeric units, scales, integer representations and rounding/rejection policy
  for amounts/quantities/footprints (T3 USD cents policy applies only where
  explicitly selected; no float money or invented rounding);
- lifecycle states/transitions, human review/independent-approval gates,
  actor/permission rules, audit/evidence refs, replay/conflict and paging;
- authorization/tenant scope, consumer/reporting disposition and dedup/key
  rules (legacy UUID → stable key mapping);
- whether any legacy analytics formula below is ported, kept reporting-only,
  deferred, or rejected — no formula or fallback constant is ported without
  explicit owner confirmation.

## 1. `worker_safety_observation`

Source columns: `id`, `location_id` (NOT NULL), `observation_date` (DATE,
default current date), `incident_type` (`injury`/`near_miss`/`illness`/
`exposure`/`other`), `severity` (`minor`/`moderate`/`serious`/`critical`,
default `minor`), `description` (TEXT NOT NULL), `affected_worker`
(VARCHAR(200)), `root_cause` (TEXT), `corrective_action` (TEXT), `days_lost`
(INT default 0), `medical_cost_usd` (NUMERIC(10,2) default 0), `status`
(`open`/`investigating`/`resolved`/`closed`, default `open`), `metadata`
(JSONB), `source_system`, `source_id`, `source_raw`, `created_at`,
`updated_at`, `created_by`, `updated_by`.

Legacy consumer fact (`services/analytics/true_cost_accounting.py`,
`compute_human_capital_score`): counts `resolved`/`closed` incidents; safety
score = `max(0, 25 - serious_or_critical * 10 - moderate * 3)`, then combined
with training/wage/wellbeing scores and rounded to one decimal in the advisory
human-capital score.

Owner questions:
1. Implement a bounded safety record (or map to hidden cost/health ledger), or
   defer/retain as legacy reference?
2. Exact selected fields/bounds, whether `affected_worker`/free text is
   disallowed/private, `days_lost` bounds, and `medical_cost_usd` integer-cent
   representation;
3. Status lifecycle/transitions, human gates, permissions and whether
   `open`/`investigating`/`resolved`/`closed` maps to a core enum or remains
   legacy;
4. Whether the safety-score formula/thresholds are reporting-only or ported,
   and reporting/consumer cutover prerequisites.

### Owner selection (19 Dec 2026)

Owner selected a **bounded core worker-safety observation record** as the
second T5 implementation slice, modeled on the living-wage slice and recorded
in [worker-safety-observation.md](worker-safety-observation.md): stable
`observation_key`, required `location_id`, `observation_date` YYYY-MM-DD,
closed incident/severity enums, non-negative `days_lost` and
`medical_cost_cents` integer USD cents, `Open`/`Investigating`/`Resolved`/`Closed`
strictly forward-only status updates with bounded reason/evidence,
create/update_status/get/list, `ManageRegistry`/`ReadRegistry` with
registered-agent rejection, replay/conflict/audit/paging/tenant isolation and
storage map 74; legacy free-text/private worker fields and human-capital
safety-score formulas remain reporting-only.

## 2. `living_wage_benchmark`

Source columns: `id`, `location_id` (NOT NULL), `benchmark_date` (DATE,
default current date), `country` (VARCHAR(100) NOT NULL), `living_wage_hourly_usd`
(NUMERIC(10,2) NOT NULL), `minimum_wage_hourly_usd` (NUMERIC(10,2) nullable),
`source` (VARCHAR(200)), `status` (`active`/`superseded`, default `active`),
`metadata` (JSONB), `source_system`, `source_id`, `source_raw`, `created_at`,
`updated_at`, `created_by`, `updated_by`.

Legacy consumer fact (`services/analytics/true_cost_accounting.py`): selects the
first active row for the location (`LIMIT 1`, no deterministic ordering), uses
`living_wage_hourly_usd`; if missing, the advisory formula falls back to
constant `5.0`; wage ratio = average published `labor_event.hourly_rate` /
living wage; wage score = `min(25, wage_ratio * 25)`; ratio rounded to 2
decimals in the result. Legacy schema has no unique active-row constraint.

Owner questions:
1. Implement a bounded benchmark record or keep this as legacy/reporting
   reference?
2. Exact fields/bounds/country/source representation; integer-cent mapping for
   hourly USD values (including minimum wage optional);
3. One-active-per-location rule vs multiple historical active rows (exact key/
   period/date semantics), status transitions/human gates/permissions;
4. Whether the `5.0` fallback, first-row selection and wage-score formula are
   rejected/reporting-only or explicitly port declined; reporting/consumer
   prerequisites.

### Owner selection (17 Dec 2026)

Owner selected a **bounded core living-wage benchmark record** as the first
T5 implementation slice:

- Stable `benchmark_key`; required `location_id`, `benchmark_date`, `country`
  (max 100 bytes), hourly wage in integer USD cents, optional minimum wage in
  integer USD cents, optional `source` (max 200 bytes); status
  `Active`/`Superseded`; server-set `created_by` and `created_at_ns`.
- One active row per location; owner-managed create/supersede with
  `ManageRegistry` writers and registered agents rejected; explicit
  `Active -> Superseded` terminal transition with reason, bounded evidence
  refs, replay/conflict, audit, paging and cross-tenant isolation.
- The legacy `5.0` fallback, first-active-row selection and wage-score
  formulas remain reporting-only and are not ported.
- Implemented in a separate focused PR; see
  [living-wage-benchmark.md](living-wage-benchmark.md) for the exact contract,
  methods, bounds and deferrals.

## 3. `lca_assessment`

Source columns: `id`, `location_id` (NOT NULL), `crop_cycle_id` (nullable FK),
`assessment_date` (DATE), `lifecycle_stage` (`input_production`, `cultivation`,
`harvest`, `processing`, `transport`, `packaging`, `disposal`, `other`),
`input_type` (VARCHAR(200) NOT NULL), `quantity` (NUMERIC(12,4) default 0),
`unit` (VARCHAR(50) NOT NULL), `carbon_footprint_kg_co2e`,
`water_footprint_liters`, `energy_footprint_kwh`, `waste_generated_kg` (all
NUMERIC(12,4) default 0), `source_record_ids` (JSONB default `[]`), `status`
(`draft`/`verified`/`published`, default `draft`), `metadata`, `source_system`,
`source_id`, `source_raw`, `created_at`, `updated_at`, `created_by`,
`updated_by`.

Legacy consumer facts (`services/analytics/life_cycle.py`): groups
`verified`/`published` rows by `lifecycle_stage`; sums carbon/water/energy/
waste/quantity; stages rounded to 2 decimals; per-unit footprints are
`total / total_quantity` with rounds 4/2/4/4 and zero-denominator fallback 0;
LCA summary intensity is `total_co2e / assessment_count` rounded 2 with
zero-denominator fallback 0.

Owner questions:
1. Implement a bounded LCA record or leave as legacy/reporting reference?
2. Exact selected fields and bounds for quantities/footprints, closed unit
   vocabulary vs source-defined free-form `unit`, integer scaling/rounding
   (no float/unit/semantic invention) and `source_record_ids` mapping to
   bounded evidence refs;
3. Status lifecycle/human gates/independent review and permissions
   (`draft`/`verified`/`published`);
4. Whether per-unit/intensity formulas, rounding and zero-denominator
   fallbacks are reporting-only or explicitly ported; reporting/consumer
   prerequisites.

### Owner selection (23 Dec 2026)

Owner selected **Option A — bounded core record**; contract and implementation
evidence are recorded in [lca-assessment.md](lca-assessment.md).

## 4. `gri_indicator`

Source columns: `id`, `gri_code` (VARCHAR(20) NOT NULL UNIQUE), `gri_standard`
(VARCHAR(100) NOT NULL), `indicator_name` (VARCHAR(200) NOT NULL),
`description` (TEXT), `platform_metric_key` (VARCHAR(100)), `platform_table`
(VARCHAR(100)), `platform_field` (VARCHAR(100)), `data_type`
(`quantitative`/`qualitative`, default `quantitative`), `status`
(`active`/`deprecated`, default `active`), `metadata` (JSONB), `created_at`,
`updated_at`.

Legacy consumer fact (`services/analytics/gri_reporting.py`): reads active
indicators; if `platform_table` is set, dynamically executes a count query
against that table for the location (catching exceptions as not covered);
compliance percentage = covered / total * 100 rounded to 1 decimal, zero-total
fallback 0. The source-table query is legacy dynamic SQL and is not safe or
approved for core implementation as-is.

Owner questions:
1. Is `gri_indicator` a core reference record, a reporting-only mapping table,
   or deferred legacy reference?
2. Exact selected fields/bounds/enums, key/unique semantics (`gri_code` vs
   stable key), status lifecycle `active`/`deprecated` and permissions;
3. If core mapping is selected, exact allowlisted metric/table/field reference
   semantics (no arbitrary table SQL, no unvalidated dynamic query);
4. Whether compliance coverage formula/rounding is reporting-only; reporting/
   consumer prerequisites.

### Owner selection (23 Dec 2026)

Owner selected **Option B — reporting-only / deferred**; disposition and
non-claims are recorded in [gri-indicator-disposition.md](gri-indicator-disposition.md).

## 5. `materiality_assessment`

Source columns: `id`, `location_id` (NOT NULL), `assessment_date` (DATE),
`stakeholder_group` (`farmers`/`workers`/`community`/`funders`/`buyers`/
`regulators`/`other`), `material_topic` (VARCHAR(200) NOT NULL),
`topic_category` (`environmental`/`social`/`economic`/`governance`/`other`),
`importance_to_stakeholder` (INT NOT NULL default 3 CHECK 1–5),
`importance_to_business` (INT NOT NULL default 3 CHECK 1–5),
`current_performance` (INT default 3 CHECK 1–5), `priority_level` (generated
stored: `high` when stakeholder >=4 AND business >=4; `medium` when
stakeholder >=3 OR business >=3; otherwise `low`), `notes` (TEXT), `status`
(`draft`/`published`, default `draft`), `metadata`, `created_at`,
`updated_at`, `created_by`, `updated_by`.

Legacy consumer fact (`services/analytics/gri_reporting.py`): published rows
only; returns matrix ordered by stakeholder/business importance; category
averages rounded to 1 decimal.

Owner questions:
1. Implement a bounded materiality record or leave as legacy/reporting
   reference?
2. Exact fields/bounds/enums, whether `priority_level` is computed by the same
   source formula or stored/derived differently, `notes` privacy/bounds and
   metadata/source lineage disposition;
3. Status lifecycle `draft`/`published`, human review/publish gates and
   permissions;
4. Whether category averages/order/reporting formulas are reporting-only;
   reporting/consumer prerequisites.

### Owner selection (20 Dec 2026)

Owner selected a **bounded core materiality assessment record** as the third
T5 implementation slice in [materiality-assessment.md](materiality-assessment.md):
stable `assessment_key`, `location_id`, `assessment_date` YYYY-MM-DD, closed
`MaterialityStakeholderGroup` and `MaterialityTopicCategory` enums,
`material_topic` max 200 bytes, `importance_to_stakeholder` and
`importance_to_business` 1..5, optional `current_performance` 1..5, derived
`MaterialityPriorityLevel` High/Medium/Low, `Draft` -> `Published` terminal
publish transition with bounded reason/evidence, create/publish/get/list,
`ManageRegistry`/`ReadRegistry` with registered-agent rejection,
replay/conflict/audit/paging/tenant isolation and storage map 75; legacy
`notes` free text and GRI compliance/materiality report formulas remain
reporting-only.

## Non-claims

No table/row migration, new core schema, field, formula, unit/scale/rounding,
status lifecycle, human gate, public view, reporting parity, legacy deletion,
domain retirement, cutover or production acceptance is approved or claimed by
this proposal.
