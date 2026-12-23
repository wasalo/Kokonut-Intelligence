# Organic certification, tree tracking and financial enhancement metric family scope proposal (OD-03)

**Status:** owner-selected subset implemented (21 Dec 2026); **three
organic/tree/financial formulas are implemented in `kokonut-metric`,
`organic_readiness_score` is selected in
[organic readiness and wallet retention family proposal](metric-organic-wallet-family-proposal.md)
pending implementation, `irr_pct`, `modified_irr_pct` and `npv_usd` are
implemented in
[financial enhancements family proposal](metric-financial-enhancements-family-proposal.md),
and the Metrics domain remains evidence-collection / owner decision pending.** This document covers three independent seeded
subfamilies in one proposal: organic certification
(`055_organic_certification.sql`, 2 keys), tree tracking
(`057_tree_tracking.sql`, 1 key), and financial enhancements
(`070_financial_enhancements.sql`, 4 keys). All seven keys are manifest class B
(source record present; owner metadata pending), `not_ported`, and have no
legacy `services/metrics/calculators` module in the manifest.

Source references: `schemas/seeds/055_organic_certification.sql`,
`schemas/postgres/055_organic_certification.sql`,
`services/analytics/organic_certification.py`,
`schemas/seeds/057_tree_tracking.sql`,
`schemas/postgres/057_tree_tracking.sql`,
`schemas/postgres/001_locations.sql`,
`services/analytics/tree_tracking.py`,
`schemas/seeds/070_financial_enhancements.sql`,
`schemas/postgres/070_financial_enhancements.sql`,
`schemas/postgres/036_capital_efficiency_and_utility.sql`,
`schemas/postgres/040_open_source_capitalist_scaling.sql`,
`services/finance/return_calculator.py`,
`docs/refactor/icp/metric-formula-manifest.json`,
`docs/refactor/icp/metric-readiness-classification.md`,
`docs/refactor/icp/metric-retirement-scope.md`.

## 1. Organic certification subfamily (`055_organic_certification.sql`)

| Metric key | Seed formula/expression | Seed unit | Seed validation tests | Seed source tables |
|---|---|---|---|---|
| `organic_input_compliance_pct` | `count(organic_certified = TRUE inputs) / count(total inputs) * 100` | `percentage` | `0 <= value <= 100` | `organic_input_audit` |
| `organic_readiness_score` | `weighted_avg(transition_progress_pct, soil_health_score, input_compliance_pct, pest_management_score, biodiversity_score, buffer_zone_score, record_completeness_pct, training_completion_pct, harvest_segregation_score)` | `score` | `0 <= value <= 100` | `organic_readiness_assessment`, `organic_input_audit`, `buffer_zone`, `harvest_handling_record`, `soil_sample`, `species_observation`, `pest_observation`, `biocontrol_release` |

Seed-record facts:

- Both seed `version = 1`, `active = TRUE`, quarterly frequency, data type
  `numeric`, owner `Organic Certification Guild`, and deprecation policy
  "Supersede through metric_version before changing public interpretation."
- `organic_input_compliance_pct` uses reports `organic_certification` and
  `input_compliance`; inclusion is `organic_input_audit` records from the last
  12 months; exclusion is records without valid `input_category`.
- `organic_readiness_score` uses reports `organic_certification`, `readiness`
  and `compliance`; inclusion is the latest `organic_readiness_assessment` per
  location; exclusion is assessments older than 12 months. Its description
  names 8 dimensions (soil health, input compliance, pest management,
  biodiversity, buffer zones, records, training, harvest segregation) while
  the formula lists 9 arguments including `transition_progress_pct`; no
  weights are recorded in the seed.
- No per-formula ICP formula version, unit scale, rounding mode,
  zero-denominator behavior, period semantics, evidence/consent/verification/
  publication/retention rules are recorded in the seed; those remain owner
  inputs.

Schema and legacy facts:

- `schemas/postgres/055_organic_certification.sql` defines eight organic
  tables: `organic_certification_record`, `organic_transition_plan`,
  `prohibited_substance_record`, `buffer_zone`, `organic_input_audit`,
  `harvest_handling_record`, `organic_compliance_checklist` and
  `organic_readiness_assessment`.
- `organic_input_audit` has `application_date NOT NULL`, `input_category
  NOT NULL` with a check vocabulary, `input_source` constrained to
  `on_farm/purchased/traded`, `organic_certified BOOLEAN NOT NULL DEFAULT
  FALSE`, `is_prohibited BOOLEAN NOT NULL DEFAULT FALSE`, `quantity`, `unit`,
  and no status/workflow or verification column.
- `organic_readiness_assessment` has `assessment_date`, `standard`,
  `overall_score NUMERIC(5,2) NOT NULL DEFAULT 0` constrained `0..100`, the
  nine component fields (`transition_progress_pct`, `soil_health_score`,
  `input_compliance_pct`, `pest_management_score`, `biodiversity_score`,
  `buffer_zone_score`, `record_completeness_pct`, `training_completion_pct`,
  `harvest_segregation_score`) each `NUMERIC(5,2) DEFAULT 0` constrained
  `0..100`, `barriers`/`recommendations` JSONB, and no status/workflow column;
  the table comment says "8 dimensions".
- Public views `v_public_organic_readiness`, `v_public_organic_input_audit`
  and `v_public_organic_compliance_dashboard` filter location status
  (`active`/`verified`/`published`) and allow a missing registry record via
  `(fr.id IS NULL OR fr.status IN ('verified', 'published'))` (different from
  the strict `EXISTS` registry gate used in `046`, `047`, `050` and `051`);
  they do not filter organic assessment/audit rows by status or age.
- `services/analytics/organic_certification.py::compute_organic_readiness_score`
  selects the latest `organic_readiness_assessment` by `assessment_date DESC
  LIMIT 1` without a 12-month or status filter and returns the stored
  `overall_score` and components (no weighted average is computed); it returns
  `{"status": "no_assessment", "overall_score": 0}` when none exists.
- `compute_input_compliance_pct` filters `organic_input_audit` by
  `application_date >= CURRENT_DATE - INTERVAL '%s months'` (default 12),
  counts `compliant = organic_certified = TRUE AND is_prohibited = FALSE`,
  and rounds the percentage to 1 decimal (zero total returns `0`); it also
  computes a legacy `compliant`/`non_compliant` status using a `95` percent
  threshold and zero prohibited inputs. That threshold is a legacy helper
  fact, not seed metadata.
- Other helpers in the same module (`compute_transition_progress`,
  `compute_buffer_adequacy`, `compute_harvest_segregation_score`,
  `compute_record_completeness`, `compute_prohibited_substance_clearance`)
  are sub-score/diagnostic helpers listed in `ad_hoc_compute_helpers`, not
  canonical calculators for these two keys.
- Pilot seed facts: the seed inserts one `preparing` IFOAM certification
  record, one transition plan, buffer zones, three `organic_input_audit` rows
  (all `organic_certified = TRUE`, `is_prohibited = FALSE`), harvest handling
  records, a compliance checklist, one readiness assessment and an attestation
  record. The seeded readiness assessment stores `overall_score = 72.5` while
  its nine component values are `66.7`, `82.0`, `100.0`, `88.0`, `75.0`,
  `85.0`, `78.0`, `90.0`, `95.0` (sum `759.7`); no weight or aggregation rule
  reconciling that stored value is present in the source.

### Organic certification questions (owner confirmation required)

1. **Family scope and order:** implement both keys together, or split
   `organic_readiness_score` (composite stored score) from
   `organic_input_compliance_pct` (audit ratio) if their inputs need separate
   agreement?
2. **Exact formulas and input representation:** confirm whether
   `organic_input_compliance_pct` counts `organic_certified = TRUE` only (as
   written) or also on-farm-produced inputs (as described), whether
   `is_prohibited` inputs are excluded (legacy behavior), and whether inputs
   are counts or quantities; confirm whether `organic_readiness_score` uses
   the stored `overall_score` or a weighted average of the nine components,
   and if weighted, supply the exact dimension list and weights.
3. **Unit, scale and rounding:** confirm percentage/score scales and rounding
   modes, the treatment of values outside `0..100`, and whether the readiness
   score is on `0..100` or another scale.
4. **Zero and edge behavior:** confirm handling for zero total inputs, missing
   `organic_certified`/`is_prohibited` values, no assessment, assessments
   older than 12 months, multiple assessments on the same date, and missing
   component scores.
5. **Period, source and inclusion semantics:** confirm period start/end,
   "last 12 months" reference date (current date versus metric period end),
   "latest assessment per location" ordering/tie-break, standard/scope
   selection, input audit category validity and the differing registry gate
   (`fr.id IS NULL` allowed in schema views). No period is inferred.
6. **Evidence, privacy and gates:** confirm evidence/provenance requirements,
   consent/public-summary eligibility, independent verification, reject/rework,
   replay/conflict, paging, cross-tenant isolation, publication and retention
   for both keys; existing metric kernel gates are not assumed to define
   per-key metadata.
7. **Source-record scope:** neither key has an ICP source record today;
   confirm whether bounded core source records are needed for inputs or
   whether formula ports start with caller-supplied aggregate values/counts
   only. No schema, bindings, storage layout, report or legacy deletion is
   proposed here.

## 2. Tree tracking subfamily (`057_tree_tracking.sql`)

| Metric key | Seed formula/expression | Seed unit | Seed validation tests | Seed source tables |
|---|---|---|---|---|
| `tree_density_per_ha` | `count(tree_record where status = alive) / plot.area_ha` | `trees_per_hectare` | `value >= 0` | `tree_record`, `plot` |

Seed-record facts:

- `tree_density_per_ha` seeds `version = 1`, `active = TRUE`, quarterly
  frequency, unit `trees_per_hectare`, data type `numeric`, owner
  `Ecology Guild`, report usage `tree_tracking`, `silvi_integration`,
  `biodiversity`, and deprecation policy "Supersede through metric_version
  before changing public interpretation."
- Inclusion: use `tree_record` with `status = alive`, linked to active plots.
  Exclusion: "Exclude dead, removal, or surviving trees. Exclude plots without
  `area_ha`." (The exclusion names `surviving` alongside `dead`/`removal`,
  leaving only `alive` counted.)
- No per-formula ICP formula version, unit scale, rounding, zero-denominator,
  period, evidence/consent/verification/publication/retention metadata is
  recorded in the seed.

Schema and legacy facts:

- `schemas/postgres/057_tree_tracking.sql` creates `tree_record` (location
  and plot FKs, latitude/longitude and point geometry trigger, species/common
  name, `tree_tag` unique per plot, planting/height/dbh/canopy fields,
  `health_score NUMERIC(5,2)` constrained `0..100`, maturity stage,
  `status VARCHAR(50) NOT NULL DEFAULT 'alive'` constrained to
  `alive/dead/removal/surviving`, survey date and source fields) and
  `tree_measurement` (time-series measurements). `tree_record.status` is a
  tree vitality vocabulary, not a workflow/publication status; there are no
  verification/rejection columns.
- `schemas/postgres/001_locations.sql` defines `plot` with `area
  NUMERIC(12,4)` and `area_unit VARCHAR(20) DEFAULT 'hectares'`; there is no
  `area_ha` column. The seed formula's `plot.area_ha` notation does not match
  a physical column.
- `v_public_tree_records` filters `l.status IN ('active','verified',
  'published')`, `t.status = 'alive'` and `(fr.id IS NULL OR fr.status IN
  ('verified','published'))`, and omits GPS/geometry columns.
- `v_public_tree_density_map` filters location status only (no registry
  gate), groups by location, plot, zone and species, and computes
  `ROUND(alive_count / NULLIF(p.area, 0), 2)` as `trees_per_ha`; it uses
  `p.area` without `area_unit` conversion and divides the per-group alive
  count by the whole plot area rather than computing a plot-total density.
- `services/analytics/tree_tracking.py::compute_tree_density` joins
  `tree_record` to `plot` and `farm` with matching location, groups by plot
  and counts total/alive/dead trees and distinct species; it does not filter
  plot `status = active`. It converts `p.area` to hectares via
  `_plot_area_hectares` factors (`hectare`/`hectares`/`ha`: `1.0`;
  `square_meter`/`square_meters`/`m2`/`sqm`: `1/10_000`; `acre`/`acres`:
  `0.40468564224`; missing/non-positive/unknown units return `None`), rounds
  per-plot density to 2 decimals, and requires all plot areas known to return
  an overall density (empty plots return `0`; otherwise `None`).
  `compute_growth_rate` and `compute_species_richness` are adjacent helpers.
- Pilot seed facts: the seed inserts 20 `tree_record` rows (all `alive`) with
  GPS coordinates and tree measurement rows.

### Tree tracking questions (owner confirmation required)

1. **Formula and area representation:** confirm that
   `count(tree_record where status = alive)` is the numerator and whether the
   denominator is a single plot's area, a sum of plot areas, or caller-supplied
   hectares; confirm handling of `plot.area` and `plot.area_unit` conversion
   (hectares, square meters, acres) or whether only hectares are accepted.
2. **Status and inclusion semantics:** confirm that only `status = alive`
   counts (not `surviving`), how dead/removal trees are excluded, and whether
   "linked to active plots" requires `plot.status = 'active'` (legacy code
   does not filter it; schema view filters location status but not plot
   status).
3. **Aggregation and space:** confirm whether the metric is per plot, per
   zone/species (schema view grouping), per location, or caller-supplied;
   whether multiple plots are summed before division; and whether duplicate
   plot areas from joins matter.
4. **Unit, scale and rounding:** confirm `trees_per_hectare` scale/rounding and
   bounds; schema/legacy round per-plot density to 2 decimals.
5. **Zero and edge behavior:** confirm empty plots, zero/missing/negative
   areas, unknown `area_unit`, missing plot linkage, non-alive trees, and
   whether invalid areas reject as `InvalidInput` or return null/zero.
6. **Period, evidence and gates:** confirm period semantics (snapshot date
   versus observation window), tree_record verification/provenance (the table
   has no workflow status), consent/public-summary eligibility, independent
   verification, reject/rework, replay/conflict, paging, cross-tenant
   isolation, publication, retention, and the public-view registry gate
   difference (records view allows missing registry; density map has no
   registry gate).
7. **Source-record scope:** `tree_density_per_ha` has no ICP source record
   today; confirm whether a bounded tree/plot source record is needed or
   whether the formula port starts with caller-supplied tree count and
   hectares.

## 3. Financial enhancements subfamily (`070_financial_enhancements.sql`)

| Metric key | Seed formula/expression | Seed unit | Seed validation tests | Seed source tables |
|---|---|---|---|---|
| `discount_rate_pct` | `user_configured` | `percentage` | `0 < value <= 50` | `farm_launch_unit_economics`, `capital_efficiency_scenario` |
| `irr_pct` | `irr(cash_flow_series)` | `percentage` | `[]` (no seed bound) | `farm_launch_unit_economics`, `capital_efficiency_scenario` |
| `npv_usd` | `npv(discount_rate, cash_flow_series)` | `currency` | `[]` (no seed bound) | `farm_launch_unit_economics`, `capital_efficiency_scenario` |
| `modified_irr_pct` | `mirr(cash_flow_series, finance_rate, reinvestment_rate)` | `percentage` | `[]` (no seed bound) | `farm_launch_unit_economics`, `capital_efficiency_scenario` |

Seed-record facts:

- All four seed `version = 1`, `active = TRUE`, quarterly frequency, data
  type `numeric`, owner `Finance Guild`, and deprecation policy "Supersede
  through metric_version before changing public interpretation."
- `discount_rate_pct` uses report `investment_analysis`, inclusion "Active
  configurations only", exclusion "None", description "Configurable discount
  rate for NPV calculations."
- `irr_pct`, `npv_usd` and `modified_irr_pct` use reports
  `investment_analysis` and `financial_sustainability`; inclusion "Only
  verified/published records with valid cash flow series". Exclusions:
  `irr_pct` excludes records with fewer than 2 non-zero cash flows;
  `modified_irr_pct` and `npv_usd` exclude records without discount rate.
- Seed descriptions note Newton-Raphson for IRR and separating reinvestment
  and finance rates for MIRR.
- No per-formula ICP formula version, unit scale, rounding mode,
  zero-denominator behavior, period semantics, evidence/consent/verification/
  publication/retention rules are recorded in the seed; those remain owner
  inputs.

Schema and legacy facts:

- `schemas/postgres/070_financial_enhancements.sql` only alters existing
  tables and creates financial statements views:
  - `farm_launch_unit_economics` (defined in
    `schemas/postgres/040_open_source_capitalist_scaling.sql`) gains
    `irr_pct NUMERIC(10,4)`, `npv_usd NUMERIC(18,2)`,
    `discount_rate_pct NUMERIC(8,4) DEFAULT 8.0`,
    `mirr_pct NUMERIC(10,4)` and `cash_flow_series JSONB`.
  - `capital_efficiency_scenario` (defined in
    `schemas/postgres/036_capital_efficiency_and_utility.sql`) gains
    `irr_pct NUMERIC(10,4)`, `npv_usd NUMERIC(18,2)` and
    `discount_rate_pct NUMERIC(8,4) DEFAULT 8.0` (no `mirr_pct` or
    `cash_flow_series` column).
  - Both base tables have workflow `status` constrained to
    `draft/submitted/verified/published/rejected` and `evidence_maturity`; the
    070 schema adds no view or constraint enforcing the seed inclusion rules
    or the `0 < discount_rate_pct <= 50` validation, and `modified_irr_pct`
    (seed key) does not match the physical column name `mirr_pct`.
  - Views `v_income_statement_period`, `v_balance_sheet_snapshot` and
    `v_cash_flow_statement_period` compute statements from
    `revenue_event`/`expense_event`/`treasury_event` (including an
    `operating_margin_pct` expression); they do not compute these four
    metrics.
- `schemas/seeds/070_financial_enhancements.sql` contains only the four metric
  definition rows (no pilot data rows).
- `services/finance/return_calculator.py` helper facts:
  - `compute_irr(cash_flows, guess=0.1, max_iterations=1000,
    tolerance=1e-8)` returns a decimal rate or `None`: requires length >= 2;
    Newton-Raphson iteration; final check returns `None` if
    `abs(final_npv) > 1e-6`; no explicit requirement that the first cash flow
    be negative and no handling for multiple roots or rates `<= -1`.
  - `compute_npv(cash_flows, discount_rate)` sums
    `cf / (1 + discount_rate) ** t` with `discount_rate` documented as a
    decimal (for example `0.08` for 8%).
  - `compute_mirr(cash_flows, finance_rate=0.08, reinvestment_rate=0.08)`
    separates negative cash flows discounted to present value at
    `finance_rate` and positive cash flows compounded to future value at
    `reinvestment_rate`, returns `None` for length < 2 or zero negative PV,
    and computes `(fv_positives / abs(pv_negatives)) ** (1 / (len - 1)) - 1`;
    it does not guard against zero positive cash flows.
  - `compute_investment_analysis(conn, location_id)` reads `forecast_output`
    rows for `metric_name = 'projected_noi_usd'` and falls back to a 5-year
    projection from `farm_launch_unit_economics.projected_annual_noi_usd` and
    `total_launch_cost_usd`; it queries `farm_launch_unit_economics ... LIMIT
    1` without a status filter, ignores the `cash_flow_series` column and
    `capital_efficiency_scenario`, calls `compute_mirr` with the same rate for
    both finance and reinvestment, and returns `irr_pct`/`mirr_pct` rounded to
    4 decimals and `npv_usd` rounded to 2 decimals. It reads `launch[4]`
    (`discount_rate_pct`, documented/stored as a percentage such as `8.0`) and
    passes it directly to the decimal-rate NPV/MIRR helpers, then reports
    `discount_rate_pct` multiplied by 100 — a source semantic conflict that
    needs owner resolution.
  - `compute_payback_period` and `compute_roi` are adjacent helpers in the
    same module; all six `return_calculator.py` functions appear in
    `ad_hoc_compute_helpers` only.

### Financial enhancements questions (owner confirmation required)

1. **Family scope and order:** implement all four keys together, or treat
   `discount_rate_pct` (configuration input, not a computed formula) separately
   from `irr_pct`/`npv_usd`/`modified_irr_pct` (functions of a cash-flow
   series)?
2. **Exact formulas and definitions:** confirm the mathematical definitions for
   `irr_pct`, `npv_usd` and `modified_irr_pct`, cash-flow period indexing
   (period 0 initial outlay), sign conventions, rate representation (decimal
   versus percentage), which discount/finance/reinvestment rates are inputs,
   and whether `modified_irr_pct` uses distinct finance and reinvestment rates
   (schema currently has no such columns) or one shared rate. Confirm whether
   `discount_rate_pct` is a stored configuration value or a computed metric and
   what "active configurations" means.
3. **Unit, scale and rounding:** confirm percentage/currency scales and
   rounding modes, whether rates are input as percent or basis-point/decimal
   fixed-point, and how negative IRR/NPV or rates above 100% are handled.
4. **Zero and edge behavior:** confirm handling for fewer than 2 cash flows,
   all non-zero counts, zero initial investment, no sign change (no real IRR
   or multiple IRRs), non-convergence, discount rate `<= -1` or `0`, zero
   negative/positive cash flows for MIRR, missing discount rate, and overflow.
5. **Period, source and inclusion semantics:** confirm period start/end and
   cash-flow frequency/units, which source table(s) and columns supply the
   cash-flow series (`cash_flow_series` JSONB versus `forecast_output` versus
   derived projection), verified/published status filtering, treatment of
   missing `capital_efficiency_scenario` columns, and how 070's schema column
   names map to the seed metric keys. No period or rate is inferred.
6. **Evidence, privacy and gates:** confirm evidence/provenance requirements,
   consent/public-summary eligibility, independent verification, reject/rework,
   replay/conflict, paging, cross-tenant isolation, publication and retention
   for each key; existing metric kernel gates are not assumed to define
   per-key metadata.
7. **Source-record scope:** none of the four keys has an ICP source record
   today; confirm whether bounded core source records are needed for inputs
   (for example a cash-flow series record) or whether formula ports start with
   caller-supplied series/values only. No schema, bindings, storage layout,
   report or legacy deletion is proposed here.

## Cross-subfamily questions

- Confirm whether the owner wants these three subfamilies handled as separate
  focused OD-03 proposals/PRs (organic, tree, financial) or as one batch; the
  source files, owners (`Organic Certification Guild`, `Ecology Guild`,
  `Finance Guild`) and inputs are independent.
- Confirm whether any keys should be explicitly deferred; this proposal
  records no deferral or selection.

## Owner decisions recorded 21 Dec 2026

- **Selected keys:** owner selected `organic_input_compliance_pct`,
  `tree_density_per_ha` and `discount_rate_pct` for implementation in a
  separate focused PR.
- **`organic_input_compliance_pct`:** reuse existing `MetricUnit::Percent`;
  v1 active scale 2 half-even; u64 `organic_certified_input_count` and
  `total_input_count`; compute count / total * 100 scaled 2 half-even
  (`count * 10000 / total`); reject zero total, count greater than total/
  result greater than 100 or overflow.
- **`tree_density_per_ha`:** add new `MetricUnit::TreesPerHectare` matching
  legacy unit `trees_per_hectare`; v1 active scale 2 half-even; u64
  `alive_tree_count` and `total_plot_area_hectares_scaled` exact `10^-4`
  ha; compute count / area scaled 2 half-even
  (`count * 1_000_000 / area_scaled`); reject zero area or overflow.
- **`discount_rate_pct`:** reuse existing `MetricUnit::Percent`; v1 active
  scale 4 pass-through; u64 `configured_discount_rate_pct_scaled` exact
  `10^-4`; require `0 < value <= 50` (scaled `1..=500000`), reject zero,
  greater than 50 or overflow.
- **Deferred keys at the time:** `organic_readiness_score` was deferred pending
  owner metadata and is now selected in
  [organic readiness and wallet retention family proposal](metric-organic-wallet-family-proposal.md)
  pending implementation; `irr_pct`, `modified_irr_pct` and `npv_usd` are
  implemented in
  [financial enhancements family proposal](metric-financial-enhancements-family-proposal.md).
- **Source-record scope and gates:** formula-only caller-supplied aggregate
  values/counts; no new ICP core source records, schema changes, public service
  methods, import or reports; existing metric replay/conflict, independent
  human verification, self-verification denial, consent/public-summary
  publication, paging, cross-tenant isolation and retention gates apply
  unchanged. Active configuration selection, verified/published filters,
  alive-tree/active-plot linkage, area-unit conversion to hectares,
  aggregation/period selection, evidence and report semantics remain
  source-assembly responsibilities. No legacy deletion and the Metrics domain
  is not retired.

## Formula implementation (21 Dec 2026)

- `kokonut-metric` closed registry adds `MetricUnit::TreesPerHectare`
  (`trees_per_hectare`) plus three v1 `FormulaId`/`FORMULA_SPECS` entries:
  `OrganicInputCompliancePct` (`Percent` scale 2 half-even ratio),
  `TreeDensityPerHectare` (`trees_per_hectare` scale 2 half-even ratio) and
  `DiscountRatePct` (`Percent` scale 4 pass-through bounded 0 < value <= 50).
- `MetricInputPayload` adds the three fixed-point aggregate inputs with zero
  count/range/overflow rejection, canonical JSON input keys and SHA-256 input
  digests; no new public service method (226 core methods unchanged).
  Candid/meta and generated TypeScript bindings are synced.
- Python-reference differential fixture grows to 287 cases (11 batch-thirteen
  cases covering all three formulas including half-even edges); `cargo test
  --locked -p kokonut-metric` passes 33 unit + 1 differential test.
- Core PocketIC test
  `metric_batch_thirteen_matches_confirmed_metadata_and_public_gates` covers all
  three batch-thirteen formulas, replay/conflict, independent review, public
  gate, invalid inputs and upgrade persistence.
- Budget: manifest-equivalent `kokonut_core` Wasm is **4212.3 KiB**
  (4,313,411 bytes; **907.7 KiB** headroom under the owner-raised 5120 KiB
  budget), SHA-256
  `5bf6a8eeaf12cb81bcb8278032603a24a44762eeaf8bbecc0dc949f7c797db4d`.
- Verification: `cargo fmt --all --check`, `cargo clippy --locked -p
  kokonut-metric --tests -- -D warnings`, `cargo clippy --locked -p
  kokonut_core --tests -- -D warnings`, `cargo test --locked -p
  kokonut-metric` (33 unit + 1 differential), `python3 -m pytest
  tests/test_icp_contract.py tests/test_icp_metric_fixtures.py
  tests/test_icp_retirement_evidence.py
  tests/test_icp_candidate_check_mapping.py -q` (27 passed), frontend
  `npm run typecheck`, `npm test` (262 passed) and `npm run build`,
  retirement evidence/fixture checks, `scripts/check-tracked-secrets.sh`,
  `git diff --check`, and full `./scripts/ci-icp-pocket-ic.sh` exit 0 (226
  core service methods, batch-thirteen metric and worker-safety tests passed,
  161 upgrade tests passed (3 ignored)).

## Non-claims

- This formula implementation does not add source records, schema, import,
  public report, retention policy, legacy deletion or domain retirement.
- No formula, unit conversion, unit scale, rounding, confidence/verification
  threshold, consent, period, rate or threshold is inferred beyond the recorded
  owner decisions.