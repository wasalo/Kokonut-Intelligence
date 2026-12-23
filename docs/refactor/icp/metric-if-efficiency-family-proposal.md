# IF efficiency and chemical-use metric family scope proposal (OD-03)

**Status:** owner-selected subset implemented (21 Dec 2026); **seven IF
efficiency formulas are implemented in `kokonut-metric`,
`land_productivity_usd_ha` and `ipm_compliance_score` are selected in
[regenerative and IF-efficiency deferred family proposal](metric-regenerative-if-deferrals-family-proposal.md)
pending implementation, and the Metrics domain remains evidence-collection /
owner decision pending.** This document records source facts, owner questions, confirmed
decisions, implementation evidence and non-claims for the class C2
`092_if_efficiency_metrics.sql` family after the implemented flow, bio-factory
and financial-resilience families.

Source references: `schemas/seeds/092_if_efficiency_metrics.sql`,
`schemas/postgres/137_yield_monitoring.sql`,
`schemas/postgres/146_precision_irrigation.sql`,
`schemas/postgres/152_energy_monitoring.sql`,
`schemas/postgres/711_location_energy_reading_capture.sql`,
`schemas/postgres/151_nutrient_budget.sql`,
`schemas/postgres/149_pest_management.sql`,
`schemas/postgres/013_prd_completion.sql`,
`services/analytics/pest_management.py`,
`tests/test_pest_management.py`,
`docs/refactor/icp/metric-formula-manifest.json`,
`docs/refactor/icp/metric-readiness-classification.md`,
`docs/refactor/icp/metric-retirement-scope.md`.

## Candidate source family

The candidate is the nine seeded metrics in
`schemas/seeds/092_if_efficiency_metrics.sql`. All nine are manifest class C2
(source-record gaps: description/rules/governance missing), `not_ported`, and
have no legacy `services/metrics/calculators` module in the manifest.

| Metric key | Seed formula/expression | Seed unit | Seed validation tests | Seed source tables | Seed frequency |
|---|---|---|---|---|---|
| `water_use_efficiency_kg_m3` | `harvest_yield_kg / total_water_m3` | kg/m³ | `value >= 0`, `total_water_m3 > 0` | `harvest_yield_observation`, `irrigation_event` | seasonal |
| `energy_use_efficiency_kg_kwh` | `harvest_yield_kg / total_energy_kwh` | kg/kWh | `value >= 0`, `total_energy_kwh > 0` | `harvest_yield_observation`, `energy_reading` | seasonal |
| `fertilizer_use_efficiency_kg_kg` | `harvest_yield_kg / total_fertilizer_kg` | kg/kg | `value >= 0`, `total_fertilizer_kg > 0` | `harvest_yield_observation`, `nutrient_input` | seasonal |
| `land_productivity_usd_ha` | `total_revenue_usd / area_ha` | USD/ha | `value >= 0` | `revenue_event`, `location` | seasonal |
| `nutrient_use_efficiency_pct` | `(nutrient_removal_kg / nutrient_input_kg) * 100` | % | `0 <= value <= 100` | `nutrient_budget` | seasonal |
| `pesticide_intensity_kg_ha` | `total_pesticide_kg / area_ha` | kg/ha | `value >= 0` | `pesticide_application_log`, `location` | monthly |
| `chemical_use_reduction_pct` | `((previous_period_kg - current_period_kg) / previous_period_kg) * 100` | % | `-100 <= value <= 100` | `pesticide_application_log` | quarterly |
| `biological_control_pct` | `(biological_interventions / total_interventions) * 100` | % | `0 <= value <= 100` | `pest_intervention` | quarterly |
| `ipm_compliance_score` | `scoring(scouting_frequency, threshold_adherence, intervention_ladder, record_keeping)` | score | `0 <= value <= 100` | `pest_scouting_record`, `pest_action_threshold`, `pest_intervention` | quarterly |

Seed-record facts and source-record gaps:

- All nine seed `data_type = numeric` and seed validation tests as listed;
  the seed provides no `description`, `inclusion_rules`, `exclusion_rules`,
  `version`, `active`, `owner`, `report_usage` or `deprecation_policy`
  fields (the class C2 gaps retained in the manifest).
- No per-formula ICP formula version, unit scale, rounding mode,
  zero-denominator behavior, period semantics, evidence/consent/verification/
  publication/retention rules are recorded in the seed; those remain owner
  inputs and no C2 gap is closed by this proposal.

## Legacy source/schema facts

- `schemas/postgres/137_yield_monitoring.sql` defines
  `harvest_yield_observation` with `yield_amount`, `yield_unit` (default
  `kg/ha`), `area_ha`, `total_yield`, status and verification fields.
- `schemas/postgres/146_precision_irrigation.sql` defines `irrigation_event`
  with `volume_l`, `duration_min`, `flow_rate_lpm`, `method`, efficiency/
  runoff fields, and zone references; converting litres/other units to
  `total_water_m3` is not defined by the seed table alone.
- `schemas/postgres/152_energy_monitoring.sql` defines `energy_reading` with
  `kwh`, `reading_type` consumption/production, activity type, and status
  `recorded/verified/approved/rejected`.
- `schemas/postgres/151_nutrient_budget.sql` defines `nutrient_budget` with
  separate nitrogen/phosphorus/potassium input and removal kg fields (and
  generated surplus columns) and `nutrient_input` events; a single aggregate
  `nutrient_input_kg`/`nutrient_removal_kg` field is not defined by the seed.
- `schemas/postgres/149_pest_management.sql` defines:
  - `pest_scouting_record` with plot/zone, date, pest type, severity,
    incidence/damage percentages, evidence fields, status and metadata;
  - `pest_action_threshold` with economic injury level, economic threshold,
    threshold unit and active status;
  - `pest_intervention` with intervention type vocabulary
    `biological/cultural/mechanical/chemical/semiochemical/genetic`, date,
    area, cost, effectiveness, and status default `applied`;
  - `pesticide_application_log` with application date, product,
    active ingredient, chemical class, rate/area, `total_volume`,
    `volume_unit`, re-entry/pre-harvest intervals and status default `applied`.
  The seed formula refers to `total_pesticide_kg` and an area; the legacy log
  stores `total_volume` with a free-form `volume_unit` rather than a confirmed
  active-ingredient kg field. Unit conversion is not inferred.
- `schemas/postgres/013_prd_completion.sql` defines `revenue_event` with
  `amount`, `currency`, `exchange_rate`, `amount_usd`, revenue type and
  status `draft/submitted/verified/published/rejected`; currency and
  aggregation/period rules for `total_revenue_usd` require owner confirmation.
- `services/analytics/pest_management.py` has legacy helpers:
  `compute_ipm_compliance_score` computes a 0-100 weighted score (25% each for
  scouting schedule compliance, threshold adherence, intervention ladder and
  record completeness, with legacy defaults/clamps and 90-day default period);
  `get_pesticide_usage` sums `total_volume` over applied applications by
  class/product rather than active-ingredient kg. These are legacy facts, not
  confirmed canonical formulas; `tests/test_pest_management.py` covers legacy
  helper behavior but does not define these nine canonical metric values.

## Candidate scope questions (owner confirmation required)

1. **Source-record gaps:** confirm or supply the missing class C2 fields
   (description, inclusion/exclusion rules, version, active, owner, report
   usage, deprecation policy) for each of the nine keys, or explicitly defer
   the family.
2. **Family scope and order:** implement all nine keys as one focused family,
   or split out/defer `ipm_compliance_score` (multi-component legacy scoring
   with weighted sub-scores) and/or `chemical_use_reduction_pct` and
   `biological_control_pct` if their inputs need separate agreement?
3. **Exact formulas and input representation:** confirm canonical expressions
   and versions, including:
   - `harvest_yield_kg`, `area_ha`, `total_water_m3`, `total_energy_kwh`,
     `total_fertilizer_kg`, `total_revenue_usd`, `nutrient_removal_kg`,
     `nutrient_input_kg`, `total_pesticide_kg`, previous/current-period kg
     and intervention counts;
   - whether `ipm_compliance_score` uses the legacy weighted formula/defaults
     or a caller-supplied composite input, and how the four components are
     defined;
   - unit conversions for litres-to-m³, revenue currency/exchange, nutrient
     N/P/K aggregation and `volume_unit` to active-ingredient kg (none is
     inferred).
4. **Unit, scale and rounding:** the seed records unit only; confirm scale and
   rounding mode for each ratio/percentage/score/currency-and-area unit and
   validation bounds for each key.
5. **Zero and edge behavior:** confirm handling for zero denominators
   (`total_water_m3`, `total_energy_kwh`, `total_fertilizer_kg`,
   `area_ha`, `nutrient_input_kg`, previous-period kg, intervention counts),
   missing/negative values, and whether zero denominators reject as
   `InvalidInput` or return null.
6. **Period, source and inclusion semantics:** confirm period start/end,
   aggregation, verified/published/recorded status filters, previous/current
   comparison windows, fertilizer/nutrient aggregation, IPM scoring period and
   threshold/evidence rules. No period or threshold is inferred.
7. **Evidence, privacy and gates:** confirm evidence/provenance requirements,
   consent/public-summary eligibility, independent verification, reject/rework,
   replay/conflict, paging, cross-tenant isolation, publication and retention
   for each key; existing metric kernel gates are not assumed to define
   per-key metadata.
8. **Source-record scope:** none of the nine has an ICP source record today;
   confirm whether bounded core source records are needed for inputs (and, if
   so, their minimal fields/bounds/authorization) or whether formula ports
   should start with caller-supplied aggregate values/counts only. No schema,
   bindings, storage layout, report or legacy deletion is proposed here.

## Owner decisions recorded 21 Dec 2026

- **Selected keys:** owner selected `water_use_efficiency_kg_m3`,
  `energy_use_efficiency_kg_kwh`, `fertilizer_use_efficiency_kg_kg`,
  `pesticide_intensity_kg_ha`, `nutrient_use_efficiency_pct`,
  `biological_control_pct` and `chemical_use_reduction_pct` for
  implementation in a separate focused PR.
- **`water_use_efficiency_kg_m3`:** add new
  `MetricUnit::KilogramsPerCubicMetre` matching legacy unit `kg/m³`; v1
  active scale 4 half-even; u64 `total_harvest_kg_scaled` and
  `total_water_m3_scaled` exact `10^-4`; compute harvest / water scaled 4
  half-even; reject zero water or overflow.
- **`energy_use_efficiency_kg_kwh`:** add new
  `MetricUnit::KilogramsPerKilowattHour` matching legacy unit `kg/kWh`;
  v1 active scale 4 half-even; u64 `total_harvest_kg_scaled` and
  `total_energy_kwh_scaled` exact `10^-4`; compute harvest / energy scaled 4
  half-even; reject zero energy or overflow.
- **`fertilizer_use_efficiency_kg_kg`:** add new
  `MetricUnit::KilogramsPerKilogram` matching legacy unit `kg/kg`; v1
  active scale 4 half-even; u64 `total_harvest_kg_scaled` and
  `total_fertilizer_kg_scaled` exact `10^-4`; compute harvest / fertilizer
  scaled 4 half-even; reject zero fertilizer or overflow.
- **`pesticide_intensity_kg_ha`:** add new
  `MetricUnit::KilogramsPerHectare` matching legacy unit `kg/ha`; v1 active
  scale 4 half-even; u64 `total_pesticide_kg_scaled` and
  `total_area_hectares_scaled` exact `10^-4`; compute pesticide / area
  scaled 4 half-even; reject zero area or overflow.
- **`nutrient_use_efficiency_pct`:** reuse existing `MetricUnit::Percent`;
  v1 active scale 2 half-even; u64 `nutrient_removal_kg_scaled` and
  `nutrient_input_kg_scaled` exact `10^-4` kg; compute removal / input * 100
  scaled 2 half-even; reject zero input, removal greater than input/result
  greater than 100 or overflow.
- **`biological_control_pct`:** reuse existing `MetricUnit::Percent`; v1
  active scale 2 half-even; u64 `biological_intervention_count` and
  `total_intervention_count`; compute count / total * 100 scaled 2 half-even;
  reject zero total, count greater than total/result greater than 100 or
  overflow.
- **`chemical_use_reduction_pct`:** reuse existing `MetricUnit::Percent`;
  v1 active scale 2 half-even; u64 `previous_period_pesticide_kg_scaled` and
  `current_period_pesticide_kg_scaled` exact `10^-4` kg; compute signed
  `(previous - current) / previous * 100` scaled 2 half-even; reject zero
  previous, result outside -100..100 or overflow.
- **Deferred keys:** `land_productivity_usd_ha` and `ipm_compliance_score`
  are selected in
  [regenerative and IF-efficiency deferred family proposal](metric-regenerative-if-deferrals-family-proposal.md)
  pending implementation.
- **Source-record scope and gates:** formula-only caller-supplied aggregate
  values/counts; no new ICP core source records, schema changes, public service
  methods, import or reports; existing metric replay/conflict, independent
  human verification, self-verification denial, consent/public-summary
  publication, paging, cross-tenant isolation and retention gates apply
  unchanged. Unit conversions, non-estimated/verified/published filters,
  matching-period aggregation, evidence and report semantics remain
  source-assembly responsibilities. No legacy deletion and the Metrics domain
  is not retired.

## Formula implementation (21 Dec 2026)

- `kokonut-metric` closed registry adds `MetricUnit::KilogramsPerCubicMetre`
  (`kg/m³`), `MetricUnit::KilogramsPerKilowattHour` (`kg/kWh`),
  `MetricUnit::KilogramsPerKilogram` (`kg/kg`) and
  `MetricUnit::KilogramsPerHectare` (`kg/ha`) plus seven v1
  `FormulaId`/`FORMULA_SPECS` entries: `WaterUseEfficiencyKgM3`,
  `EnergyUseEfficiencyKgKwh`, `FertilizerUseEfficiencyKgKg`,
  `PesticideIntensityKgHa`, `NutrientUseEfficiencyPct`,
  `BiologicalControlPct` and `ChemicalUseReductionPct`.
- `MetricInputPayload` adds the seven fixed-point aggregate inputs with zero
  count/denominator, result-range and overflow rejection, canonical JSON input
  keys and SHA-256 input digests; signed half-even rounding is added for
  chemical-use reduction; no new public service method (226 core methods
  unchanged). Candid/meta and generated TypeScript bindings are synced.
- Python-reference differential fixture grows to 304 cases (17 batch-fourteen
  cases covering all seven formulas including signed and half-even edges);
  `cargo test --locked -p kokonut-metric` passes 34 unit + 1 differential
  test.
- Core PocketIC test
  `metric_batch_fourteen_matches_confirmed_metadata_and_public_gates` covers
  all seven batch-fourteen formulas, replay/conflict, independent review,
  public gate, invalid inputs and upgrade persistence.
- Budget: manifest-equivalent `kokonut_core` Wasm is **4256.5 KiB**
  (4,358,707 bytes; **863.5 KiB** headroom under the owner-raised 5120 KiB
  budget), SHA-256
  `0d5a9ad23733302db5ddcaf47a29feb58d7d31d0e3758364a81054f6599ecbcc`.
- Verification: `cargo fmt --all --check`, `cargo clippy --locked -p
  kokonut-metric --tests -- -D warnings`, `cargo clippy --locked -p
  kokonut_core --tests -- -D warnings`, `cargo test --locked -p
  kokonut-metric` (34 unit + 1 differential), `python3 -m pytest
  tests/test_icp_contract.py tests/test_icp_metric_fixtures.py
  tests/test_icp_retirement_evidence.py
  tests/test_icp_candidate_check_mapping.py -q` (27 passed), frontend
  `npm run typecheck`, `npm test` (262 passed) and `npm run build`,
  retirement evidence/fixture checks, `scripts/check-tracked-secrets.sh`,
  `git diff --check`, and full `./scripts/ci-icp-pocket-ic.sh` exit 0 (226
  core service methods, batch-fourteen metric and worker-safety tests passed,
  162 upgrade tests passed (3 ignored)).

## Non-claims

- This formula implementation does not close C2 source-record gaps beyond the
  recorded metadata, add source records, schema, import, public report,
  retention policy, legacy deletion or domain retirement.
- No formula, unit conversion, unit scale, rounding, confidence/verification
  threshold, consent, period or threshold is inferred beyond the recorded
  owner decisions.
