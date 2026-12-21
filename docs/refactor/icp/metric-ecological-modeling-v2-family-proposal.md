# Ecological modeling v2 metric family scope proposal (OD-03)

**Status:** owner-selected and implemented (21 Dec 2026); **four ecological
modeling v2 formulas are implemented in `kokonut-metric`, and the Metrics
domain remains evidence-collection / owner decision pending.** This document
records source facts, owner questions, confirmed decisions, implementation
evidence and non-claims for the four seeded
`047_ecological_modeling_v2.sql` metrics.

Source references: `schemas/seeds/047_ecological_modeling_v2.sql`,
`schemas/postgres/047_ecological_modeling_v2.sql`,
`schemas/postgres/003_operations.sql`,
`services/analytics/ecological_modeling_v2.py`,
`services/analytics/resource_efficiency.py`,
`services/analytics/pest_management.py`,
`docs/refactor/icp/metric-formula-manifest.json`,
`docs/refactor/icp/metric-readiness-classification.md`,
`docs/refactor/icp/metric-retirement-scope.md`.

## Candidate source family

The candidate is the four seeded metrics in
`schemas/seeds/047_ecological_modeling_v2.sql`. All four are manifest class B
(source record present; owner metadata pending), `not_ported`, and have no
legacy `services/metrics/calculators` module in the manifest.

| Metric key | Seed formula/expression | Seed unit | Seed validation tests | Seed source tables |
|---|---|---|---|---|
| `pest_outbreak_probability` | `avg(outbreak_probability_pct) from pest_observation where status in verified/published` | `percentage` | `0 <= value <= 100` | `pest_observation` |
| `biocontrol_effectiveness_pct` | `avg(pest_reduction_pct) from biocontrol_release where status in verified/published` | `percentage` | `0 <= value <= 100` | `biocontrol_release` |
| `labor_efficiency_kg_per_hour` | `sum(harvest_event.quantity) / sum(labor_event.hours_worked)` | `kg_per_hour` | `value >= 0` | `harvest_event`, `labor_event` |
| `resource_intensity_index` | `(sum(energy_kwh) + sum(water_liters) / 1000) / sum(harvest_kg)` | `index` | `value >= 0` | `resource_consumption`, `harvest_event` |

Seed-record facts:

- All four seed `version = 1`, `active = TRUE`, owner `Ecology Guild`, data
  type `numeric`, and deprecation policy "Supersede through metric_version
  before changing public interpretation."
- Update frequencies: `pest_outbreak_probability` monthly;
  `biocontrol_effectiveness_pct`, `labor_efficiency_kg_per_hour` and
  `resource_intensity_index` quarterly.
- Report usage: `pest_outbreak_probability` and
  `biocontrol_effectiveness_pct` use `ecological_modeling`,
  `pest_management`; `labor_efficiency_kg_per_hour` and
  `resource_intensity_index` use `ecological_modeling`,
  `resource_efficiency`.
- Inclusion/exclusion rules in the seed:
  - `pest_outbreak_probability`: use published pest observations with severity
    and incidence data; exclude draft or rejected observations.
  - `biocontrol_effectiveness_pct`: use published biocontrol releases with
    `follow_up` data; exclude releases without `follow_up` measurements.
  - `labor_efficiency_kg_per_hour`: use verified harvest events linked to
    labor events via `crop_cycle_id`; exclude labor events without
    corresponding harvest data.
  - `resource_intensity_index`: use verified resource consumption and harvest
    records with matching periods; exclude estimated records where
    `is_estimated = TRUE`.
- No per-formula ICP formula version, unit scale, rounding mode,
  zero-denominator behavior, period semantics, evidence/consent/verification/
  publication/retention rules are recorded in the seed; those remain owner
  inputs. The manifest's `legacy_compute_functions` list is empty for all four
  keys; the related analytics helpers below are listed only under
  `ad_hoc_compute_helpers`.

## Legacy source/schema facts

- `schemas/postgres/047_ecological_modeling_v2.sql` defines:
  - `pest_observation` with `plot_id NOT NULL`, `observation_date`,
    `pest_species`/`pest_common_name`/`pest_category`, `incidence_count`,
    `severity` constrained to `none/low/medium/high/critical`,
    `affected_area_pct NUMERIC(5,2)`, weather fields (`temperature_c`,
    `humidity_pct`, `rainfall_mm`), `predator_count`,
    `natural_enemy_present`, `outbreak_probability_pct NUMERIC(5,2)` (no
    `0..100` constraint), `status` constrained to
    `draft/submitted/verified/published/rejected`, and verification/rejection
    fields. The schema stores `outbreak_probability_pct`; no derivation of it
    from severity, incidence and weather is defined in this schema file.
  - `biocontrol_release` with `predator_species NOT NULL`, `release_count
    INTEGER NOT NULL`, `target_pest`, `release_density_per_m2`,
    `follow_up_date`, `follow_up_count`, `effectiveness_pct NUMERIC(5,2)`,
    `pest_reduction_pct NUMERIC(5,2)` (no `0..100` constraint), and status
    constrained to `draft/submitted/verified/published/rejected`; follow-up
    data is not required by a constraint.
  - `resource_consumption` with `period_start`/`period_end NOT NULL`,
    `resource_type` constrained to
    `energy_kwh/water_liters/labor_hours/fuel_liters/other`,
    `quantity NUMERIC(15,4) NOT NULL`, `unit VARCHAR(50) NOT NULL`,
    `component`, `is_estimated BOOLEAN DEFAULT FALSE`, and status constrained
    to `draft/submitted/verified/published/rejected`.
  - Public views `v_public_pest_trends`,
    `v_public_biocontrol_effectiveness`, `v_public_resource_efficiency` and
    `v_public_soil_input_retention` require an active location, record status
    `verified`/`published`, and an existing `verified`/`published`
    `farm_registry_record`.
  - `schemas/postgres/003_operations.sql` defines `harvest_event` with
    `quantity NUMERIC(12,4)`, `unit VARCHAR(50)` (kg/tonnes/bags/bunches/
    liters) and workflow status default `draft`, and `labor_event` with
    `hours_worked NUMERIC(8,2)` and status default `draft`; the seed's
    `kg_per_hour` unit assumes harvest quantities are kilograms and does not
    define unit conversion.
- Pilot seed facts in `schemas/seeds/047_ecological_modeling_v2.sql`:
  - Three `pest_observation` rows are seeded as `published`, each with stored
    `outbreak_probability_pct` (`35.00`, `15.00`, `65.00`), severity and
    incidence values.
  - Two `biocontrol_release` rows are seeded as `published`: both have
    `follow_up_date` populated; one (Trichogramma) has `follow_up_count`
    NULL; stored `pest_reduction_pct` values are `68.00` and `42.00`.
  - Three `resource_consumption` rows are seeded as `published`: water
    `15,000 liters` (`is_estimated = TRUE`), labor `320 hours` (`FALSE`), and
    energy `45 kwh` (`TRUE`). The seed exclusion of `is_estimated = TRUE`
    records would exclude the seeded water and energy records.
- `services/analytics/ecological_modeling_v2.py` helper facts:
  - `compute_pest_trends` filters status `verified`/`published`, groups by
    month, pest species/common name and category (not by plot), averages
    `outbreak_probability_pct` rounded to 2 decimals, and returns an
    observation-count-weighted average across trend rows; the seed formula is
    a plain average over eligible observations and describes monthly
    probability per plot. It does not require severity/incidence non-null.
  - `compute_biocontrol_effectiveness` filters status
    `verified`/`published`, groups by predator/target pest, returns
    `avg_effectiveness_pct` and `avg_pest_reduction_pct` rounded to 2, and
    computes an overall reduction weighted by `release_count`; it does not
    filter for `follow_up_date` or `follow_up_count` presence.
  - `compute_resource_efficiency` filters status `verified`/`published`,
    groups `resource_consumption` by type/unit/component, includes
    `is_estimated` rows in the totals (it only counts them), divides quantity
    by total harvest from `ecological_harvest_event` (a table not defined in
    `schemas/postgres`, per source search), and returns separate
    `quantity_per_kg_yield` values for labor/energy/water rather than the
    composite seed index; it does not convert liters to m3 or enforce matching
    resource/harvest periods, and returns `0` when harvest is zero.
- `services/analytics/resource_efficiency.py::compute_labor_efficiency`
  selects completed/harvested `crop_cycle` rows, takes `harvest_event` and
  `labor_event` rows with status `verified`/`published` linked by
  `crop_cycle_id` and same location, computes per-cycle and overall
  `harvest_kg / labor_hours` (zero fallback when labor hours are zero) rounded
  to 2 decimals, and returns an experience curve. The seed formula has no
  `crop_cycle` status filter beyond verified harvest/labor events.
- `services/analytics/pest_management.py` contains adjacent IPM helpers
  `compute_ipm_compliance_score` and `compute_organic_pest_score` (not canonical
  calculators for these four keys) and `get_pest_management_report`, which
  reads `v_public_pest_trends` and `v_public_biocontrol_effectiveness` and
  returns a simple average of trend rows (`max(len(pest_trends), 1)` divisor)
  and a biocontrol release row count.
- The manifest records `compute_pest_trends`,
  `compute_biocontrol_effectiveness` and `compute_resource_efficiency` under
  `ad_hoc_compute_helpers` only; none is mapped as a canonical calculator.

## Candidate scope questions (owner confirmation required)

1. **Family scope and order:** implement all four keys together, or split out
   `labor_efficiency_kg_per_hour` and `resource_intensity_index` (joint
   harvest/resource inputs) from the two pest-management keys if their
   definitions need separate agreement?
2. **Exact formulas and versions:** confirm canonical expressions, versions
   and input representation:
   - for `pest_outbreak_probability`, whether the stored
     `outbreak_probability_pct` is simply averaged over eligible observations
     or requires a per-plot/per-month aggregation, and whether severity and
     incidence non-null are eligibility conditions;
   - for `biocontrol_effectiveness_pct`, whether the result averages
     `pest_reduction_pct` across releases, per predator/target group, or is
     release-weighted (legacy behavior), and what constitutes `follow_up` data
     (`follow_up_date` and/or `follow_up_count`);
   - for `labor_efficiency_kg_per_hour`, confirm numerator/denominator
     populations, linkage via `crop_cycle_id`, whether cycles must be
     completed/harvested, and how harvest units are converted to kilograms;
   - for `resource_intensity_index`, confirm the exact combination of energy
     and water terms and the `1000` liters-to-m3 divisor, the harvest
     denominator population and unit, eligibility of estimated rows, and
     matching-period semantics.
3. **Unit, scale and rounding:** the seed records unit only; confirm
   percentage, kg_per_hour and index scales/rounding modes, validation bounds
   for schema fields not constrained (`outbreak_probability_pct`,
   `pest_reduction_pct`), and handling of values outside the seed bounds.
4. **Zero and edge behavior:** confirm handling for empty eligible sets, zero
   harvest quantity or labor hours, missing/null outbreak probability,
   effectiveness or reduction values, zero/negative denominators, mixed
   harvest units, and overflow; state explicitly whether invalid populations
   reject as `InvalidInput` or return null.
5. **Period, source and inclusion semantics:** confirm period start/end,
   aggregation by location/plot/pest/species, record status filters
   (`verified`/`published` versus `published`), matching periods for
   resource/harvest records, follow-up measurement eligibility, and how
   `measurement_date`/`period_start`/`period_end` map to metric periods. No
   period or threshold is inferred.
6. **Evidence, privacy and gates:** confirm evidence/provenance requirements,
   consent/public-summary eligibility, independent verification, reject/rework,
   replay/conflict, paging, cross-tenant isolation, publication and retention
   for each key; existing metric kernel gates are not assumed to define
   per-key metadata.
7. **Source-record scope:** none of the four keys has an ICP source record
   today; confirm whether bounded core source records are needed for inputs
   (and, if so, their minimal fields/bounds/authorization) or whether formula
   ports should start with caller-supplied aggregate values/counts only. No
   schema, bindings, storage layout, report or legacy deletion is proposed
   here.

## Owner decisions recorded 21 Dec 2026

- **Family scope:** owner selected all four keys
  (`pest_outbreak_probability`, `biocontrol_effectiveness_pct`,
  `labor_efficiency_kg_per_hour`, `resource_intensity_index`) for
  implementation in a separate focused PR.
- **`pest_outbreak_probability`:** existing `percent` unit, scale 2
  half-even; u64 `total_outbreak_probability_pct_hundredths` and
  `observation_count`; compute rounded average of total hundredths over
  observation count; reject zero observation count, result outside 0..100 or
  overflow; no per-plot/month weighting is added in the kernel.
- **`biocontrol_effectiveness_pct`:** existing `percent` unit, scale 2
  half-even; u64 `total_pest_reduction_pct_hundredths` and `release_count`;
  compute rounded average of total hundredths over release count; reject zero
  release count, result outside 0..100 or overflow; no release weighting is
  added in the kernel.
- **`labor_efficiency_kg_per_hour`:** add new `MetricUnit::KilogramsPerHour`
  matching legacy unit `kg_per_hour`; v1 active scale 4 half-even; u64
  `total_harvest_kg_hundredths` and `total_labor_hours_hundredths`; compute
  harvest kilograms / labor hours scaled to scale 4 with half-even rounding;
  reject zero labor hours or overflow.
- **`resource_intensity_index`:** reuse existing `MetricUnit::Index`
  (`index`), v1 active scale 4 half-even; u64
  `total_energy_kwh_scaled`, `total_water_liters_scaled` and
  `total_harvest_kg_scaled` in the same exact `10^-4` units; compute
  `(energy_kwh + water_liters / 1000) / harvest_kg` scaled to scale 4 with
  half-even rounding; reject zero harvest or overflow; no additional unit
  conversion is added in the kernel.
- **Source-record scope and gates:** formula-only caller-supplied fixed-point
  aggregates/counts; no new ICP core source records, schema changes, public
  service methods, import or reports; existing metric replay/conflict,
  independent human verification, self-verification denial, consent/
  public-summary publication, paging, cross-tenant isolation and retention
  gates apply unchanged. Status verified/published eligibility, published
  observation/release filters, follow-up data, harvest/labor linkage via crop
  cycle, harvest unit matching to kilograms, non-estimated resource filters,
  matching resource/harvest periods, null exclusions and
  ecological_modeling/pest_management/resource_efficiency report semantics
  remain source-assembly responsibilities. No legacy deletion and the Metrics
  domain is not retired.

## Formula implementation (21 Dec 2026)

- `kokonut-metric` closed registry adds `MetricUnit::KilogramsPerHour`
  (`kg_per_hour`) and four v1 `FormulaId`/`FORMULA_SPECS` entries:
  `PestOutbreakProbability` and `BiocontrolEffectivenessPct` (`Percent`
  scale 2 half-even averages), `LaborEfficiencyKgPerHour`
  (`KilogramsPerHour` scale 4 half-even) and `ResourceIntensityIndex`
  (`Index` scale 4 half-even).
- `MetricInputPayload` adds the four fixed-point aggregate inputs with zero
  count/denominator, result-range and overflow rejection, canonical JSON input
  keys and SHA-256 input digests; no new public service method (226 core
  methods unchanged). Candid/meta and generated TypeScript bindings are synced.
- Python-reference differential fixture grows to 248 cases (8 batch-ten cases
  covering all four formulas); `cargo test --locked -p kokonut-metric` passes
  30 unit + 1 differential test.
- Core PocketIC test
  `metric_batch_ten_matches_confirmed_metadata_and_public_gates` covers all
  four batch-ten formulas, replay/conflict, independent review, public gate,
  invalid inputs and upgrade persistence.
- Budget: manifest-equivalent `kokonut_core` Wasm is **4139.6 KiB**
  (4,238,914 bytes; **980.4 KiB** headroom under the owner-raised 5120 KiB
  budget), SHA-256
  `40ef802cdc97a4a78efb3e03d5cac31681984049bcda385fe1dcb48bf2640122`.
- Verification: `cargo fmt --all --check`, `cargo clippy --locked -p
  kokonut_core --tests -- -D warnings`, `cargo clippy --locked -p
  kokonut-metric --tests -- -D warnings`, `cargo test --locked -p
  kokonut-metric` (30 unit + 1 differential), `python3 -m pytest
  tests/test_icp_metric_fixtures.py tests/test_icp_contract.py
  tests/test_icp_retirement_evidence.py
  tests/test_icp_candidate_check_mapping.py -q` (27 passed), frontend
  `npm run typecheck`, `npm test` (262 passed) and `npm run build`,
  retirement evidence/fixture checks, `scripts/check-tracked-secrets.sh`,
  `git diff --check`, and full `./scripts/ci-icp-pocket-ic.sh` exit 0 (226
  core service methods, batch-ten metric and worker-safety tests passed, 158
  upgrade tests passed (3 ignored)).

## Non-claims

- This formula implementation does not add source records, schema, import,
  public report, retention policy, legacy deletion or domain retirement.
- No formula, unit conversion, unit scale, rounding, confidence/verification
  threshold, consent, period or threshold is inferred beyond the recorded
  owner decisions.