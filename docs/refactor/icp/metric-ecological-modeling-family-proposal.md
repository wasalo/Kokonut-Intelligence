# Ecological modeling metric family scope proposal (OD-03)

**Status:** documentation-only candidate proposal; **no owner selection or
metadata confirmation is recorded, no formula is implemented, and the Metrics
domain remains evidence-collection / owner decision pending.** This document
records source facts and owner questions for the four seeded
`046_ecological_modeling.sql` metrics.

Source references: `schemas/seeds/046_ecological_modeling.sql`,
`schemas/postgres/046_ecological_modeling.sql`,
`services/analytics/ecological_modeling.py`,
`docs/refactor/icp/metric-formula-manifest.json`,
`docs/refactor/icp/metric-readiness-classification.md`,
`docs/refactor/icp/metric-retirement-scope.md`.

## Candidate source family

The candidate is the four seeded metrics in
`schemas/seeds/046_ecological_modeling.sql`. All four are manifest class B
(source record present; owner metadata pending), `not_ported`, and have no
legacy `services/metrics/calculators` module in the manifest.

| Metric key | Seed formula/expression | Seed unit | Seed validation tests | Seed source tables |
|---|---|---|---|---|
| `ecological_interaction_count` | `count(ecological_interaction where status in verified/published)` | `count` | `value >= 0` | `ecological_interaction` |
| `trophic_balance_index` | `mutualism_count / (mutualism_count + competition_count)` | `ratio` | `0 <= value <= 1`, `total_count > 0` | `ecological_interaction` |
| `energy_flow_efficiency_pct` | `avg(conversion_efficiency_pct) from energy_flow_measurement` | `percentage` | `0 <= value <= 100` | `energy_flow_measurement` |
| `population_stability_index` | `stddev(population_count) / avg(population_count)` | `index` | `value >= 0` | `population_dynamics_record` |

Seed-record facts:

- All four seed `version = 1`, `active = TRUE`, quarterly frequency, owner
  `Ecology Guild`, data type `integer` for `ecological_interaction_count` and
  `numeric` for the other three, report usage `ecological_modeling` and
  `green_paper`, and deprecation policy "Supersede through metric_version
  before changing public interpretation."
- Inclusion/exclusion rules in the seed:
  - `ecological_interaction_count`: use published interaction records with
    `evidence_maturity >= 3`; exclude draft or rejected interactions.
  - `trophic_balance_index`: use published interaction records with verified
    `interaction_type`; exclude records without `interaction_type`
    classification.
  - `energy_flow_efficiency_pct`: use published energy flow records with valid
    efficiency percentages; exclude records without measured efficiency.
  - `population_stability_index`: use published population records with 3+
    data points per species; exclude species with fewer than 3 observations.
- No per-formula ICP formula version, unit scale, rounding mode,
  zero-denominator behavior, period semantics, evidence/consent/verification/
  publication/retention rules are recorded in the seed; those remain owner
  inputs. The legacy source record in `services/metrics/calculators` does not
  exist for these keys; the manifest's `legacy_compute_functions` list is
  empty and the related analytics helpers below are listed only under
  `ad_hoc_compute_helpers`.

## Legacy source/schema facts

- `schemas/postgres/046_ecological_modeling.sql` defines:
  - `ecological_interaction` with `interaction_type` constrained to
    `mutualism`, `competition`, `predation`, `parasitism`, `commensalism`,
    `facilitation`, `other`; `interaction_strength NUMERIC(4,3)` constrained to
    `0..1`; `evidence_maturity INTEGER DEFAULT 1` referencing
    `evidence_maturity_level(level)`; `status` constrained to
    `draft/submitted/verified/published/rejected`; evidence URLs/hashes and
    source fields.
  - `energy_flow_measurement` with `biomass_transferred_kg NUMERIC(12,4)`,
    `conversion_efficiency_pct NUMERIC(6,2)` constrained to `0..100`,
    `measurement_date`, `period_start`/`period_end`, `measurement_method`,
    `status` constrained to `draft/submitted/verified/published/rejected`, and
    source fields.
  - `population_dynamics_record` with `species_name NOT NULL`, `record_date`,
    `population_count INTEGER`, `population_density_per_m2`,
    `carrying_capacity_estimate`, `growth_rate_estimate`, `method`, `status`
    constrained to `draft/submitted/verified/published/rejected`; no
    verification/rejection columns beyond `status`.
  - `ecological_model_run` for simulation input/output runs (not a source
    table for these four keys in the seed) and trophic/strata extensions to
    `species_observation` and `farm_zone`.
  - Public-safe views `v_public_ecological_interaction_summary`,
    `v_public_energy_flow_summary`, `v_public_population_dynamics_summary` and
    `v_public_ecological_model_summary` require an active location,
    record status `verified`/`published`, and an existing
    `verified`/`published` `farm_registry_record`; the interaction summary
    exposes `evidence_adequate` (`evidence_maturity >= 3`) but does not filter
    on it.
  - Aggregate views `v_trophic_balance` (counts and average interaction
    strength by from/to trophic level and interaction type) and
    `v_energy_flow_efficiency` (sum biomass and average conversion efficiency
    by trophic transfer) filter only record status `verified`/`published`,
    without the location-active/registry gate used by the public views.
- Pilot seed facts in `schemas/seeds/046_ecological_modeling.sql`:
  - Five `ecological_interaction` rows are seeded as `published`; the INSERT
    column list omits `evidence_maturity`, so those rows take the schema
    default `1` and do not meet the seed's `evidence_maturity >= 3` inclusion
    rule. Their types include `facilitation`, `mutualism` and `predation`.
  - Three `energy_flow_measurement` rows are seeded as `published` with
    `conversion_efficiency_pct` values `1.67`, `12.00` and `3.20`.
  - Four `population_dynamics_record` rows are seeded as `published`: two
    species (`Apis mellifera`, `Passer domesticus`) with two observations
    each (`120`/`176` and `8`/`12`), fewer than the seed's required 3+ data
    points per species.
- `services/analytics/ecological_modeling.py` contains helper functions that
  the manifest records only as ad hoc helpers:
  - `compute_trophic_balance` queries `ecological_interaction` with status
    `verified`/`published`, computes
    `mutualism_count / max(mutualism_count + competition_count, 1)`, and
    rounds to 3 decimals; it uses a zero fallback rather than the seed's
    `total_count > 0` validation and does not filter on `evidence_maturity`.
  - `compute_energy_flow_efficiency` groups by from/to trophic level, averages
    `conversion_efficiency_pct` per transfer, then returns a biomass-weighted
    overall efficiency using `biomass_transferred_kg` weights (rounded to 2
    decimals); the seed expression is a plain `avg(conversion_efficiency_pct)`
    over measurements.
  - `compute_population_stability` groups species with status
    `verified`/`published` and `HAVING COUNT(*) >= 2` (not 3+), computes each
    species coefficient of variation `stddev/avg` (zero if `avg <= 0`), then
    returns `1 - mean(CV)` clamped to `0..1` and rounded to 3 decimals; the
    seed formula is raw `stddev(population_count) / avg(population_count)` with
    validation `value >= 0`.
  - `trophic_pyramid_summary` summarizes species counts and individuals by
    trophic level; it is not named `compute_*`/`calculate_*` and is therefore
    not in the manifest's 221-helper inventory.
- The manifest records `compute_trophic_balance`,
  `compute_energy_flow_efficiency` and `compute_population_stability` under
  `ad_hoc_compute_helpers` only; none is mapped as a canonical calculator.

## Candidate scope questions (owner confirmation required)

1. **Family scope and order:** implement all four keys together, or split out
   `population_stability_index` (statistical dispersion with a 3+ observation
   minimum) and/or `trophic_balance_index` if their definitions need separate
   agreement?
2. **Exact formulas and versions:** confirm canonical expressions, versions
   and input representation:
   - for `ecological_interaction_count`, the exact counted population, status
     filter (`published` versus `verified`/`published`) and whether
     `evidence_maturity >= 3` is a hard filter or a separate field;
   - for `trophic_balance_index`, whether the denominator is
     `mutualism + competition` or all classified interaction types, and how
     `mutualism_count`/`competition_count` are counted;
   - for `energy_flow_efficiency_pct`, whether the result is an unweighted
     average of `conversion_efficiency_pct` across records, an average per
     transfer, or a biomass-weighted efficiency, and whether null efficiencies
     are excluded;
   - for `population_stability_index`, whether the result is raw coefficient
     of variation, the legacy `1 - mean(CV)` transform, or another aggregate,
     and whether per-species values are averaged, combined or required as a
     single population input; confirm sample versus population standard
     deviation and the 3-observation minimum.
3. **Unit, scale and rounding:** the seed records unit only; confirm the
   count scale, ratio/index scale and rounding mode, percentage scale and
   rounding mode, negative/bounds handling, and validation tolerance for
   `trophic_balance_index`.
4. **Zero and edge behavior:** confirm handling for empty populations, zero
   `mutualism + competition` denominator, `avg(population_count) = 0`, one or
   two observations, missing/null `conversion_efficiency_pct` or
   `population_count`, out-of-range efficiency values, and whether invalid
   populations reject as `InvalidInput` or return null.
5. **Period, source and inclusion semantics:** confirm period start/end and
   location/plot/species grouping, the status vocabulary
   (`published` versus `verified` or `published`), `evidence_maturity`
   threshold semantics, the time window for 3+ population observations, and
   how `measurement_date`/`period_start`/`period_end` map to metric periods.
   No period or threshold is inferred.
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

## Non-claims

- This proposal does not select the family, confirm metadata, implement code,
  schema, formulas, Candid/bindings, import, public report, retention policy,
  legacy deletion or domain retirement.
- No formula, unit scale, rounding, confidence/verification threshold, consent,
  period or threshold is inferred.