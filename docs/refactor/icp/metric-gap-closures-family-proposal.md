# Gap closures metric family scope proposal (OD-03)

**Status:** owner-selected and implemented (21 Dec 2026); **three gap closure
formulas are implemented in `kokonut-metric`, and the Metrics domain remains
evidence-collection / owner decision pending.** This document records source
facts, owner questions, confirmed decisions, implementation evidence and
non-claims for the three seeded `051_gap_closures.sql` metrics.

Source references: `schemas/seeds/051_gap_closures.sql`,
`schemas/postgres/051_gap_closures.sql`,
`schemas/postgres/002_crops.sql`,
`schemas/postgres/001_locations.sql`,
`services/analytics/gap_closures.py`,
`docs/refactor/icp/metric-formula-manifest.json`,
`docs/refactor/icp/metric-readiness-classification.md`,
`docs/refactor/icp/metric-retirement-scope.md`.

## Candidate source family

The candidate is the three seeded metrics in
`schemas/seeds/051_gap_closures.sql`. All three are manifest class B (source
record present; owner metadata pending), `not_ported`, and have no legacy
`services/metrics/calculators` module in the manifest.

| Metric key | Seed formula/expression | Seed unit | Seed validation tests | Seed source tables |
|---|---|---|---|---|
| `yield_delta_kg` | `actual_yield - expected_yield from crop_cycle where status in completed/harvested` | `kg` | `[]` (no seed bound) | `crop_cycle` |
| `species_richness_per_ha` | `count(distinct species_name) / sum(plot.area) from species_observation` | `species_per_ha` | `value >= 0` | `species_observation`, `plot` |
| `rainfall_irrigation_delta_mm` | `sum(rainfall_mm_during_period) - sum(irrigation_mm_used) from resource_consumption` | `mm` | `[]` (no seed bound) | `resource_consumption` |

Seed-record facts:

- All three seed `version = 1`, `active = TRUE`, owner `Ecology Guild`, data
  type `numeric`, and deprecation policy "Supersede through metric_version
  before changing public interpretation."
- Update frequencies: `yield_delta_kg` is `per_cycle`; `species_richness_per_ha`
  and `rainfall_irrigation_delta_mm` are quarterly.
- Report usage: `ecological_modeling` plus `yield_management` for yield delta,
  `biodiversity` for species richness, and `water_management` for rainfall
  minus irrigation.
- Inclusion/exclusion rules in the seed:
  - `yield_delta_kg`: use completed or harvested crop cycles with both expected
    and actual yield; exclude cycles without actual yield.
  - `species_richness_per_ha`: use published species observations with plot
    area data; exclude observations without area linkage.
  - `rainfall_irrigation_delta_mm`: use published resource consumption records
    with irrigation and rainfall data; exclude records without both values.
- No per-formula ICP formula version, unit scale, rounding mode,
  zero-denominator behavior, period semantics, evidence/consent/verification/
  publication/retention rules are recorded in the seed; those remain owner
  inputs.

## Legacy source/schema facts

- `schemas/postgres/051_gap_closures.sql` defines:
  - Adds `status VARCHAR(50) DEFAULT 'draft'` to `species_observation` with a
    check constraint `draft/submitted/verified/published/rejected`.
  - Adds `irrigation_mm_used NUMERIC(8,2)` and
    `rainfall_mm_during_period NUMERIC(8,2)` to `resource_consumption`.
  - `v_public_rainfall_vs_irrigation` requires active location, resource
    status `verified`/`published`, `irrigation_mm_used IS NOT NULL`, and an
    existing `verified`/`published` farm registry record; it computes a
    per-row delta `rainfall_mm_during_period - irrigation_mm_used` (null if
    rainfall is null) and a `rainfall_to_irrigation_ratio` rounded to 2
    decimals when irrigation is positive. It does not require
    `rainfall_mm_during_period IS NOT NULL`.
  - `v_public_species_richness_per_ha` groups by location and plot, uses
    `p.area` (aliased `plot_area_ha`, without `area_unit` conversion), counts
    distinct `species_name`, and computes
    `ROUND(COUNT(DISTINCT species_name) / p.area, 2)` when area is positive;
    it requires active location, species-observation status
    `verified`/`published`, and an existing `verified`/`published` farm
    registry record. It does not verify that the plot belongs to the same
    location/farm.
  - `v_public_location_species_richness` computes a location-level richness
    using `COALESCE(SUM(p.area), 0)` and `ROUND(COUNT(DISTINCT species_name) /
    SUM(p.area), 2)` when total area is positive; because it joins
    `species_observation` to `plot`, `SUM(p.area)` sums area per joined
    observation row rather than per distinct plot.
  - The schema does not define a view for `yield_delta_kg`.
  - `schemas/postgres/002_crops.sql` defines `crop_cycle` with `expected_yield
    NUMERIC(12,4)`, `actual_yield NUMERIC(12,4)`, separate
    `expected_yield_unit`/`actual_yield_unit`, and `status VARCHAR(50) DEFAULT
    'planned'` (comment vocabulary planned/active/flowering/harvesting/
    harvested/completed/failed; no unit-conversion rule).
  - `schemas/postgres/001_locations.sql` defines `plot` with `area
    NUMERIC(12,4)` and `area_unit VARCHAR(20) DEFAULT 'hectares'`; there is no
    `area_ha` column.
- Seed pilot fact: `schemas/seeds/051_gap_closures.sql` updates two existing
  `resource_consumption` rows with irrigation/rainfall values (`50.00`/
  `120.00` and `40.00`/`85.00`) and seeds no new metric data rows.
- `services/analytics/gap_closures.py` helper facts:
  - `compute_yield_delta` filters `crop_cycle` status
    `completed`/`harvested` with `actual_yield IS NOT NULL`, selects
    `expected_yield` as `predicted_yield` and `expected_yield_unit` as unit,
    computes per-cycle `actual_yield - expected_yield` when both are non-null,
    plus `yield_delta_pct` rounded to 2 decimals and average delta values
    rounded to 4/2 decimals. Its docstring formula says
    `actual_yield - predicted_yield_kg` while the SQL uses `expected_yield`;
    it does not verify matching expected/actual units.
  - `compute_species_richness_per_ha` filters species-observation status
    `verified`/`published`, scopes non-null plot IDs to plots on farms in the
    same location, computes per-plot richness as distinct species / `p.area`
    rounded to 2 decimals when area is positive (no `area_unit` conversion),
    and computes location-level richness as distinct species /
    `SUM(p.area)` across joined observation rows. Observations with null plot
    ID are included; there is no exclusion for missing area linkage and no
    `area_ha` conversion.
  - `compute_rainfall_vs_irrigation` filters status `verified`/`published`
    and `irrigation_mm_used IS NOT NULL` (not requiring rainfall non-null),
    computes per-row delta when both values exist, and totals
    `sum(rainfall or 0) - sum(irrigation or 0)` rounded to 2 decimals; missing
    rainfall rows still enter the totals as zero.
  - Adjacent helpers in the same module (`compute_soil_nutrient_input_correlation`,
    `compute_weather_growth_correlation`, `compute_endangered_species_survival`)
    are gap-closure diagnostics not among these three seeded keys.
- The manifest records `compute_yield_delta`,
  `compute_species_richness_per_ha` and `compute_rainfall_vs_irrigation` (and
  the adjacent helpers) under `ad_hoc_compute_helpers`; none is mapped as a
  canonical calculator.

## Candidate scope questions (owner confirmation required)

1. **Family scope and order:** implement all three keys together, or split
   `yield_delta_kg`, `species_richness_per_ha` and
   `rainfall_irrigation_delta_mm` into separate focused families if their
   units, sources and owners require separate agreement?
2. **Exact formulas and versions:** confirm canonical expressions, versions
   and input representation:
   - for `yield_delta_kg`, whether the result is a single crop-cycle delta or a
     location-period aggregate/average across cycles, the exact fields
     (`expected_yield`/`actual_yield`), and how `expected_yield_unit` versus
     `actual_yield_unit` and the seed `kg` unit are handled;
   - for `species_richness_per_ha`, whether area is per plot, distinct plot
     area sum, or observation-row sum; whether `plot.area_unit` is converted
     to hectares; how observations with missing plot linkage are treated; and
     whether plot/farm location scoping is required;
   - for `rainfall_irrigation_delta_mm`, whether it is a sum across periods or
     a per-period value, whether records require both non-null values, and
     how null rainfall/irrigation values are handled.
3. **Unit, scale and rounding:** the seed records unit only; confirm scales
   and rounding modes for `kg`, `species_per_ha` and `mm`, handling of
   negative `yield_delta_kg` or `rainfall_irrigation_delta_mm`, and validation
   bounds (the seed has empty validation arrays for yield delta and water
   delta).
4. **Zero and edge behavior:** confirm handling for empty populations, zero or
   negative plot area, observations without plot linkage, unknown area units,
   missing expected/actual yield, missing rainfall or irrigation values, and
   overflow; state explicitly whether invalid populations reject as
   `InvalidInput` or return null.
5. **Period, source and inclusion semantics:** confirm period start/end,
   aggregation by location/plot/crop cycle, status filters (`published`
   versus `verified`/`published` for species observations, crop-cycle
   `completed`/`harvested` status, resource status), area-unit conversion and
   spatial scoping. No period or threshold is inferred.
6. **Evidence, privacy and gates:** confirm evidence/provenance requirements,
   consent/public-summary eligibility, independent verification, reject/rework,
   replay/conflict, paging, cross-tenant isolation, publication and retention
   for each key; existing metric kernel gates are not assumed to define
   per-key metadata.
7. **Source-record scope:** none of the three keys has an ICP source record
   today; confirm whether bounded core source records are needed for inputs
   (and, if so, their minimal fields/bounds/authorization) or whether formula
   ports should start with caller-supplied aggregate values/counts only. No
   schema, bindings, storage layout, report or legacy deletion is proposed
   here.

## Owner decisions recorded 21 Dec 2026

- **Family scope:** owner selected all three keys (`yield_delta_kg`,
  `species_richness_per_ha`, `rainfall_irrigation_delta_mm`) for implementation
  in a separate focused PR.
- **`yield_delta_kg`:** add new `MetricUnit::Kilograms` matching legacy unit
  `kg`; v1 active scale 4; u64 `actual_yield_kg_scaled` and
  `expected_yield_kg_scaled` exact `10^-4` kg; compute signed
  `actual - expected` with checked subtraction; reject overflow; negative
  deltas allowed; no rounding or unit conversion is added in the kernel.
- **`species_richness_per_ha`:** add new `MetricUnit::SpeciesPerHectare`
  matching legacy unit `species_per_ha`; v1 active scale 2 half-even; u64
  `distinct_species_count` and `total_plot_area_hectares_scaled` exact
  `10^-4` ha; compute `count / area` scaled to scale 2 with half-even rounding
  (`count * 1_000_000 / area_scaled`); reject zero area or overflow.
- **`rainfall_irrigation_delta_mm`:** add new `MetricUnit::Millimetres`
  matching legacy unit `mm`; v1 active scale 2; u64 `rainfall_mm_hundredths`
  and `irrigation_mm_hundredths` exact `10^-2` mm; compute signed
  `rainfall - irrigation` with checked subtraction; reject overflow; negative
  deltas allowed; no rounding or unit conversion is added in the kernel.
- **Source-record scope and gates:** formula-only caller-supplied aggregate
  values/counts; no new ICP core source records, schema changes, public
  service methods, import or reports; existing metric replay/conflict,
  independent human verification, self-verification denial, consent/
  public-summary publication, paging, cross-tenant isolation and retention
  gates apply unchanged. Status verified/published eligibility, crop-cycle
  completed/harvested and non-null filtering, expected/actual yield unit
  matching and conversion to kilograms, plot/farm location scoping, area-unit
  conversion to hectares, species distinctness and area-sum semantics,
  species/water verified/published filters, both-non-null rainfall and
  irrigation records, period aggregation, evidence and report semantics remain
  source-assembly responsibilities. No legacy deletion and the Metrics domain
  is not retired.

## Formula implementation (21 Dec 2026)

- `kokonut-metric` closed registry adds `MetricUnit::Kilograms` (`kg`),
  `MetricUnit::SpeciesPerHectare` (`species_per_ha`) and
  `MetricUnit::Millimetres` (`mm`) plus three v1 `FormulaId`/`FORMULA_SPECS`
  entries: `YieldDeltaKg` (`kg` scale 4 signed difference),
  `SpeciesRichnessPerHectare` (`species_per_ha` scale 2 half-even ratio) and
  `RainfallIrrigationDeltaMm` (`mm` scale 2 signed difference).
- `MetricInputPayload` adds the three fixed-point aggregate inputs with
  zero-area and overflow rejection, canonical JSON input keys and SHA-256 input
  digests; no new public service method (226 core methods unchanged).
  Candid/meta and generated TypeScript bindings are synced.
- Python-reference differential fixture grows to 258 cases (10 batch-eleven
  cases covering all three formulas including signed deltas and half-even
  edges); `cargo test --locked -p kokonut-metric` passes 31 unit + 1
  differential test.
- Core PocketIC test
  `metric_batch_eleven_matches_confirmed_metadata_and_public_gates` covers all
  three batch-eleven formulas, replay/conflict, independent review, public
  gate, invalid inputs and upgrade persistence.
- Budget: manifest-equivalent `kokonut_core` Wasm is **4158.2 KiB**
  (4,258,016 bytes; **961.8 KiB** headroom under the owner-raised 5120 KiB
  budget), SHA-256
  `52900da74fe7f0aa7f017f53d8134eafe5e1b3228bf09838e37d06af065ecb02`.
- Verification: `cargo fmt --all --check`, `cargo clippy --locked -p
  kokonut-metric --tests -- -D warnings`, `cargo clippy --locked -p
  kokonut_core --tests -- -D warnings`, `cargo test --locked -p
  kokonut-metric` (31 unit + 1 differential), `python3 -m pytest
  tests/test_icp_metric_fixtures.py tests/test_icp_contract.py
  tests/test_icp_retirement_evidence.py
  tests/test_icp_candidate_check_mapping.py -q` (27 passed), frontend
  `npm run typecheck`, `npm test` (262 passed) and `npm run build`,
  retirement evidence/fixture checks, `scripts/check-tracked-secrets.sh`,
  `git diff --check`, and full `./scripts/ci-icp-pocket-ic.sh` exit 0 (226
  core service methods, batch-eleven metric and worker-safety tests passed,
  159 upgrade tests passed (3 ignored)).

## Non-claims

- This formula implementation does not add source records, schema, import,
  public report, retention policy, legacy deletion or domain retirement.
- No formula, unit conversion, unit scale, rounding, confidence/verification
  threshold, consent, period or threshold is inferred beyond the recorded
  owner decisions.