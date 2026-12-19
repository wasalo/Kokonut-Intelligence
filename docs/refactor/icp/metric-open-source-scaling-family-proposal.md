# Open Source Capitalist scaling metric family scope proposal (OD-03)

**Status:** owner-selected documentation-only scope record (19 Dec 2026);
**all eight formulas selected and metadata confirmed, no formula is
implemented yet, and the Metrics domain remains evidence-collection / owner
decision pending.** This document records source facts, owner questions and
confirmed decisions for the next focused OD-03 family after the implemented
flow, bio-factory, financial-resilience and model-validation families.

Source references: `schemas/seeds/041_open_source_capitalist_scaling.sql`,
`schemas/seeds/041_pilot_open_source_capitalist_scaling.sql`,
`schemas/postgres/040_open_source_capitalist_scaling.sql`,
`schemas/postgres/070_financial_enhancements.sql`,
`services/export/reports/commons/scaling.py`,
`services/agents/open_source_capitalist_agent.py`,
`services/finance/return_calculator.py`,
`services/analytics/financial_sustainability.py`,
`dashboards/metabase/sql/48_scaling_economics.sql`,
`dashboards/metabase/sql/49_adoption_barriers.sql`,
`dashboards/metabase/sql/50_perpetual_value_stress.sql`,
`dashboards/metabase/sql/51_open_source_impact.sql`,
`tests/test_open_source_capitalist_scaling.py`,
`docs/open-source-capitalist-scaling.md`,
`docs/refactor/icp/metric-formula-manifest.json`,
`docs/refactor/icp/metric-readiness-classification.md`,
`docs/refactor/icp/metric-retirement-scope.md`.

## Candidate source family

The candidate is the eight seeded metrics in
`schemas/seeds/041_open_source_capitalist_scaling.sql`. All eight are
manifest class B (source record present; owner metadata pending),
`not_ported`, and have no legacy `services/metrics/calculators` module in
the manifest.

| Metric key | Seed formula/expression | Seed unit | Seed validation tests | Seed source tables |
|---|---|---|---|---|
| `farm_launch_cost_usd` | `total_launch_cost_usd from farm_launch_unit_economics` | USD | `value >= 0`, `assumptions documented` | `farm_launch_unit_economics`, `scaling_roadmap_milestone`, `financial_sustainability_plan` |
| `cost_per_planned_farm_usd` | `total_launch_cost_usd / planned_farm_count` | USD/farm | `value >= 0`, `planned_farm_count > 0` | `farm_launch_unit_economics`, `network_scaling_target` |
| `projected_roi_pct` | `projected_annual_noi_usd / total_launch_cost_usd * 100` | percentage | `scenario limitation present` | `farm_launch_unit_economics`, `capital_efficiency_scenario` |
| `cost_per_beneficiary_usd` | `total_launch_cost_usd / expected_beneficiary_count` | USD/beneficiary | `value >= 0`, `aggregate beneficiary count` | `farm_launch_unit_economics`, `regenerative_outcome_summary` |
| `cost_per_hectare_restored_usd` | `total_launch_cost_usd / planned_hectares` | USD/hectare | `value >= 0`, `hectares > 0` | `farm_launch_unit_economics`, `regenerative_outcome_summary` |
| `downside_runway_months` | `downside_runway_months from perpetual_value_stress_test` | months | `value >= 0`, `stress_type present` | `perpetual_value_stress_test`, `financial_sustainability_plan` |
| `adoption_barrier_resolution_pct` | `(resolved + mitigating barriers) / total barriers * 100` | percentage | `0 <= value <= 100`, `barrier category present` | `adoption_barrier_assessment` |
| `open_source_artifact_reuse_count` | `reuse_count from open_source_impact_artifact` | count | `value >= 0`, `artifact published` | `open_source_impact_artifact` |

Seed-record facts across the eight definitions:

- All eight seed `version = 1`, `active = TRUE`, update frequency
  `quarterly`, and deprecation policy "Supersede through metric_version before
  changing public interpretation."
- Owners: `Finance Guild` for `farm_launch_cost_usd`,
  `cost_per_planned_farm_usd`, `projected_roi_pct` and
  `downside_runway_months`; `Impact Guild` for
  `cost_per_beneficiary_usd` and `cost_per_hectare_restored_usd`;
  `Governance Guild` for `adoption_barrier_resolution_pct`; and
  `Technology Guild` for `open_source_artifact_reuse_count`.
- Data type is `numeric` for seven keys and `integer` for
  `open_source_artifact_reuse_count`.
- Seed inclusion/exclusion rules:
  - `farm_launch_cost_usd`: use published launch economics with public
    assumptions; exclude private capital terms and unsupported farm-count
    claims;
  - `cost_per_planned_farm_usd`: use records with planned farm count greater
    than zero; exclude already-operating farm claims without governed registry
    evidence;
  - `projected_roi_pct`: use planning scenarios with explicit limitations;
    exclude guaranteed-return, securities, or private capital claims;
  - `cost_per_beneficiary_usd`: use aggregate beneficiary counts only;
    exclude household-level or identity-sensitive beneficiary data;
  - `cost_per_hectare_restored_usd`: use documented hectares or published
    planned hectares; exclude unverified expansion acreage;
  - `downside_runway_months`: use stress tests with explicit assumptions and
    mitigation actions; exclude unstated or private financing assumptions;
  - `adoption_barrier_resolution_pct`: use published barrier assessments
    grouped by scope/category; exclude raw private stakeholder concerns;
  - `open_source_artifact_reuse_count`: use artifacts with repository path or
    public URL; exclude private work products or unsupported external
    integrations.
- Report usage: `scaling_economics` and `green_paper` (launch cost),
  `scaling_economics` and `scaling_roadmap` (cost per planned farm),
  `scaling_economics` and `capital_efficiency` (projected ROI),
  `scaling_economics` and `regenerative_outcomes` (cost per beneficiary and
  cost per restored hectare), `perpetual_value_stress` and
  `financial_sustainability` (downside runway), `adoption_barriers` and
  `replication_readiness` (barrier resolution), and `open_source_impact` and
  `green_paper` (artifact reuse count).
- No per-formula ICP formula version, unit scale, rounding mode,
  zero-denominator behavior, period semantics, evidence/consent/verification/
  publication/retention rules are recorded in the seed; those remain owner
  inputs.

## Legacy source/schema facts

- `schemas/postgres/040_open_source_capitalist_scaling.sql` defines five
  tables with status vocabulary `draft/submitted/verified/published/rejected`
  and domain-specific checks:
  - `farm_launch_unit_economics` stores launch economics with
    `planned_farm_count INTEGER`, `planned_hectares` (`NUMERIC(12,4)`),
    `expected_beneficiary_count INTEGER`, setup/first-year
    operating/verification/total launch costs and stored unit costs
    `cost_per_farm_usd`, `cost_per_hectare_usd`,
    `cost_per_beneficiary_usd` as `NUMERIC(18,2)`, projected annual
    revenue/NOI, `projected_roi_pct NUMERIC(10,4)`, payback/timeline months,
    `assumptions TEXT[]`, `evidence_confidence` vocabulary and
    `public_summary`. Its value check requires non-negative counts, hectares,
    costs, stored unit costs, projected revenue, payback and timeline; it does
    not constrain `projected_annual_noi_usd` or `projected_roi_pct` to be
    non-negative. Migration `070_financial_enhancements.sql` adds
    `irr_pct`, `npv_usd`, `discount_rate_pct`, `mirr_pct` and
    `cash_flow_series`, outside this eight-key candidate. The public view
    `v_public_farm_launch_unit_economics` exposes records with
    `status = 'published'`, `evidence_maturity >= 3`, non-empty
    `public_summary`, and, when `location_id` is set, a related
    `farm_registry_record` in `verified` or `published`.
  - `network_scaling_target` stores `target_farm_count`,
    `target_hectares`, `target_beneficiary_count`, `capital_required_usd`,
    `expected_public_goods_value_usd`, `readiness_score`, dependency/risk
    summaries and `target_status` vocabulary
    `planned/conditional/in_progress/achieved/blocked/deferred/cancelled`.
    Its public view `v_public_network_scaling_target` derives
    `capital_required_per_farm_usd` with
    `ROUND(capital_required_usd / target_farm_count, 2)` when the target count
    is positive. The
    `48_scaling_economics.sql` dashboard also derives cost per target hectare
    and cost per target beneficiary inline with `ROUND(..., 2)`. The seed
    formula instead names `total_launch_cost_usd / planned_farm_count`, and
    the seed table list includes both `farm_launch_unit_economics` and
    `network_scaling_target`; the owner must decide which record source and
    field names are canonical.
  - `adoption_barrier_assessment` stores `barrier_category` vocabulary
    (farmer_onboarding, dao_governance, regulatory, cultural, market, technical,
    capital, evidence_quality, other), `affected_scope` vocabulary
    (farm, community, region, network, partner, other), severity/likelihood
    values, `resolution_status` vocabulary
    `open/mitigating/resolved/accepted/blocked`, owner, mitigation plan and
    target date. Its public view `v_public_adoption_barrier_assessment`
    filters published/maturity/public-summary and location registry gates (when
    location-scoped). The seed numerator says "resolved + mitigating" and does
    not say whether `accepted` or `blocked` belong in the numerator or only
    the denominator, or whether "total barriers" means all published barriers
    or only assessed/actionable statuses.
  - `perpetual_value_stress_test` stores `stress_type` vocabulary
    `market_downturn/grant_delay/cost_inflation/yield_shock/climate_event/dao_funding_delay/combined_downside/other`,
    stress assumptions,
    `baseline_runway_months` and `downside_runway_months NUMERIC(10,2)`
    (both non-negative when set), NOI values, `solvency_status` vocabulary
    `untested/resilient/watchlist/needs_mitigation/insolvent_without_support`,
    `mitigation_actions TEXT[]` and `public_summary`. Public view
    `v_public_perpetual_value_stress_test` applies published/maturity/
    public-summary and location registry gates. The seed source-table list also
    names `financial_sustainability_plan`; the financial-resilience family's
    implemented `sustainability_runway_months` is a separate plan metric and
    its metadata is not assumed to cover this stress-test field.
  - `open_source_impact_artifact` stores artifact type, repository path or
    external URL, license, version, `reuse_status` vocabulary
    `available/in_use/pilot_reuse/deprecated/maintenance_needed`,
    `reuse_count INTEGER DEFAULT 0` with a non-negative check, supported use
    cases, verification outputs, maintainer and public summary. Its public view
    `v_public_open_source_impact_artifact` applies published/maturity/
    public-summary gates and is network-level (no location registry join). The
    seed inclusion rule requires a repository path or public URL, but the SQL
    table constraint does not enforce that condition.
- The curated pilot seed
  `schemas/seeds/041_pilot_open_source_capitalist_scaling.sql` marks its
  records as planned/conditional, not already-operating farms or guaranteed
  returns. Its launch record has total launch cost 60000 (setup 24500 +
  first-year operating 30600 + verification overhead 4900), 2 planned farms,
  2.7676 planned hectares, 24 expected beneficiaries, stored cost per farm
  30000, stored cost per hectare 21679.43, stored cost per beneficiary 2500,
  projected annual NOI 18400 and stored projected ROI 30.6667; its stress
  record stores downside runway 5.2; its three barrier rows are one open and
  two mitigating; and its three artifact rows each store reuse count 1 (per
  artifact 1, total 3). These pilot values illustrate the per-record versus
  aggregate and stored-versus-derived questions below; they are not formula
  acceptance evidence.
- `services/export/reports/commons/scaling.py` projects stored/summary values:
  `generate_scaling_economics` sums `total_launch_cost_usd` and target
  capital across rows and surfaces the stored launch/target fields, but does
  not compute the eight seeded metric formulas; `generate_adoption_barriers`
  counts active statuses `open/mitigating/blocked` rather than computing
  `(resolved + mitigating) / total * 100`; `generate_perpetual_value_stress`
  reports stored downside runway and a watchlist/mitigation count; and
  `generate_open_source_impact` sums stored `reuse_count` across all public
  artifacts as `total_reuse_count` rather than a single per-artifact value.
- `services/agents/open_source_capitalist_agent.py` summarizes counts and
  totals from the five public views (including active barriers with
  `open/mitigating/blocked` and total launch cost) and states the safety
  boundary; it does not compute these metric formulas.
- `services/finance/return_calculator.py::compute_roi` computes cash-flow ROI
  as `sum(cash_flows[1:]) / abs(cash_flows[0]) * 100`, returning 0 when cash
  flows are missing or the initial investment is zero; it is not the seeded
  `projected_annual_noi_usd / total_launch_cost_usd * 100` formula and is not
  assumed canonical. `services/analytics/financial_sustainability.py` reads
  stored unit-economics fields (including a `roi_pct` name not present in the
  040 schema) and computes other legacy financial-health helpers; none is a
  canonical calculator for these eight keys.
- The Metabase SQL dashboards select stored fields or dashboard-local derived
  expressions; they do not define ICP formula values. `tests/test_open_source_capitalist_scaling.py`
  asserts schema/seed/view/dashboard presence, public-view gates, report
  projections totalling stored values, agent fixture summaries and pilot claim
  boundaries; it does not assert canonical ICP values for the eight keys.

## Candidate scope questions (owner confirmation required)

1. **Family scope and order:** implement all eight keys together, or split
   stored pass-through values (`farm_launch_cost_usd`,
   `downside_runway_months`, `open_source_artifact_reuse_count`) from the
   derived arithmetic keys (`cost_per_planned_farm_usd`,
   `projected_roi_pct`, `cost_per_beneficiary_usd`,
   `cost_per_hectare_restored_usd`,
   `adoption_barrier_resolution_pct`), or defer any key whose semantics need
   separate agreement?
2. **Exact formulas and input representation:** confirm canonical expressions,
   formula versions and inputs for each key:
   - whether `farm_launch_cost_usd` is the stored
     `total_launch_cost_usd` or is derived from setup + first-year operating +
     verification overhead, and what "assumptions documented" requires;
   - whether `cost_per_planned_farm_usd` uses launch-economics
     `total_launch_cost_usd / planned_farm_count` or network-target
     `capital_required_usd / target_farm_count`, and whether inputs are
     per-record caller-supplied values or aggregates;
   - whether `projected_roi_pct` always derives from annual NOI / total launch
     cost rather than using stored `projected_roi_pct`, how scenario
     limitations are represented, and whether negative NOI/ROI is valid;
   - whether cost per beneficiary and cost per restored hectare use launch
     economics fields or `regenerative_outcome_summary` inputs, how "documented
     hectares" versus "planned hectares" is distinguished, and whether stored
     `cost_per_hectare_usd`/`cost_per_beneficiary_usd` are ignored or
     compared;
   - whether `downside_runway_months` is the stored stress-test field, how
     `stress_type`, explicit assumptions and mitigation actions are checked,
     and whether the plan's `runway_months` is ever an alternate input;
   - how `adoption_barrier_resolution_pct` treats `resolved`,
     `mitigating`, `accepted`, `open` and `blocked`, what counts as total
     barriers, and how scope/category grouping enters the input;
   - whether `open_source_artifact_reuse_count` is one artifact's stored
     count or a sum across artifacts, which reuse statuses are eligible, and
     whether repository-path/public-URL eligibility is caller-supplied or
     validated.
3. **Unit, scale and rounding:** the seed records units only; confirm scale,
   rounding mode and data representation for USD, USD/farm, percentage,
   USD/beneficiary, USD/hectare, months and integer count, including whether
   USD amounts are integer cents or another fixed unit and whether existing
   numeric precision in schema 040 is normative. No scale or rounding is
   inferred.
4. **Zero and edge behavior:** confirm handling for zero/missing denominators
   (`planned_farm_count`, `expected_beneficiary_count`, `planned_hectares`,
   total barriers, `total_launch_cost_usd`), zero/negative NOI and ROI, missing
   assumptions/limitations/stress type/barrier category, negative counts or
   costs, values outside `0..100` for barrier resolution, and overflow; state
   explicitly whether invalid cases reject as `InvalidInput` or return null.
5. **Period, source and inclusion semantics:** confirm period start/end,
   aggregation across records, quarterly update semantics, published/
   verified status and farm-registry/public-view gates, evidence-maturity and
   public-summary requirements, source-version handling for the five tables,
   how source tables listed only in the seed (`scaling_roadmap_milestone`,
   `financial_sustainability_plan`, `capital_efficiency_scenario`,
   `regenerative_outcome_summary`) participate, and whether network-level
   targets/artifacts are excluded from location-scoped metrics. No period or
   join semantics are inferred.
6. **Evidence, privacy and gates:** confirm evidence/provenance requirements,
   consent/public-summary eligibility, independent verification, reject/rework,
   replay/conflict, paging, cross-tenant isolation, publication and retention
   for each key; existing metric kernel gates are not assumed to define
   per-key metadata. Confirm claim boundaries for planning/conditional launch
   economics, non-guaranteed ROI, non-live planned farm counts, aggregate
   beneficiary privacy and unsupported external artifact reuse.
7. **Source-record scope:** none of the eight keys has an ICP source record
   today; confirm whether bounded core source records are needed for inputs
   (and, if so, their minimal fields/bounds/authorization) or whether formula
   ports should start with caller-supplied aggregate values/counts only. No
   schema, bindings, storage layout, report or legacy deletion is proposed
   here.

## Owner decisions recorded 19 Dec 2026

- **Family scope:** owner selected all eight seeded keys for implementation in
  a separate focused PR; no key is deferred.
- **`farm_launch_cost_usd`:** add new `MetricUnit::Usd` matching the legacy
  unit `USD`; scale 2, pass-through of u64 `total_launch_cost_cents`;
  require non-negative input and reject output overflow.
- **`cost_per_planned_farm_usd`:** add new `MetricUnit::UsdPerFarm`
  matching `USD/farm`; scale 2, half-even rounding; u64
  `total_launch_cost_cents` and `planned_farm_count` inputs; reject zero
  planned farm count and overflow.
- **`projected_roi_pct`:** existing `percent` unit, scale 4, half-even
  rounding; signed i64 `projected_annual_noi_cents` and u64
  `total_launch_cost_cents` inputs; reject zero total launch cost and
  overflow; negative annual NOI and negative ROI are permitted with symmetric
  half-even rounding and no seed numeric bound.
- **`cost_per_beneficiary_usd`:** add new `MetricUnit::UsdPerBeneficiary`
  matching `USD/beneficiary`; scale 2, half-even rounding; u64
  `total_launch_cost_cents` and `expected_beneficiary_count` inputs; reject
  zero beneficiary count and overflow.
- **`cost_per_hectare_restored_usd`:** add new
  `MetricUnit::UsdPerHectare` matching `USD/hectare`; scale 2, half-even
  rounding; u64 `total_launch_cost_cents` and
  `planned_hectares_scaled` (exact `10^-4` hectares) inputs; reject zero
  planned hectares and overflow.
- **`downside_runway_months`:** existing `months` unit, scale 4,
  pass-through of u64 `downside_runway_months_scaled` in exact `10^-4`
  months; reject output overflow.
- **`adoption_barrier_resolution_pct`:** existing `percent` unit, scale 2,
  half-even rounding; u64 `resolved_barrier_count`,
  `mitigating_barrier_count` and `total_barrier_count` inputs; reject zero
  total barriers, resolved plus mitigating greater than total, and overflow;
  result range `0-100`; only `resolved` and `mitigating` enter the
  numerator (not `accepted`, `open` or `blocked`).
- **`open_source_artifact_reuse_count`:** existing `count` unit, scale 0,
  pass-through of u64 `reuse_count`; reject output overflow.
- **Source-record scope and gates:** formula-only caller-supplied fixed-point
  aggregates; no new ICP core source records, schema changes, public service
  methods, import or reports are added; seed inclusion/exclusion/source-table/
  period/evidence rules and validation notes (`assumptions documented`,
  `scenario limitation present`, `stress_type present`,
  `barrier category present`, `aggregate beneficiary count`, artifact path/public URL and
  published state) remain source-assembly eligibility checks rather than
  kernel inputs; existing metric replay/conflict, independent human
  verification, self-verification denial, consent/public-summary publication,
  paging, cross-tenant isolation and retention gates apply unchanged. No
  legacy code, data or reports are deleted, and the Metrics domain is not
  retired.

## Formula implementation (19 Dec 2026)

- `kokonut-metric` closed registry adds `MetricUnit::Usd` (`USD`),
  `MetricUnit::UsdPerFarm` (`USD/farm`),
  `MetricUnit::UsdPerBeneficiary` (`USD/beneficiary`),
  `MetricUnit::UsdPerHectare` (`USD/hectare`) and eight v1
  `FormulaId`/`FORMULA_SPECS` entries: `FarmLaunchCostUsd`
  (`farm_launch_cost_usd`, USD scale 2), `CostPerPlannedFarmUsd`
  (`cost_per_planned_farm_usd`, USD/farm scale 2 half-even),
  `ProjectedRoiPct` (`projected_roi_pct`, percent scale 4 half-even signed),
  `CostPerBeneficiaryUsd` (`cost_per_beneficiary_usd`, USD/beneficiary
  scale 2 half-even), `CostPerHectareRestoredUsd`
  (`cost_per_hectare_restored_usd`, USD/hectare scale 2 half-even),
  `DownsideRunwayMonths` (`downside_runway_months`, months scale 4),
  `AdoptionBarrierResolutionPct` (`adoption_barrier_resolution_pct`, percent
  scale 2 half-even) and `OpenSourceArtifactReuseCount`
  (`open_source_artifact_reuse_count`, count scale 0).
- `MetricInputPayload` adds `FarmLaunchCost(FarmLaunchCostUsdInput {
  total_launch_cost_cents })`, `CostPerPlannedFarm(CostPerPlannedFarmUsdInput {
  total_launch_cost_cents, planned_farm_count })`,
  `ProjectedRoi(ProjectedRoiPctInput { projected_annual_noi_cents,
  total_launch_cost_cents })`,
  `CostPerBeneficiary(CostPerBeneficiaryUsdInput { total_launch_cost_cents,
  expected_beneficiary_count })`,
  `CostPerHectareRestored(CostPerHectareRestoredUsdInput {
  total_launch_cost_cents, planned_hectares_scaled })`,
  `DownsideRunway(DownsideRunwayMonthsInput { downside_runway_months_scaled })`,
  `AdoptionBarrierResolution(AdoptionBarrierResolutionPctInput {
  resolved_barrier_count, mitigating_barrier_count, total_barrier_count })`
  and `OpenSourceArtifactReuse(OpenSourceArtifactReuseCountInput {
  reuse_count })`; canonical JSON input keys and SHA-256 input digests,
  zero-denominator/above-total/overflow rejection, signed ROI symmetric
  half-even rounding and bounds reuse shared metric helpers. No new public
  service method is added (218 core methods unchanged).
- Candid (`kokonut_core.did`, `kokonut_core.meta.did`), generated TypeScript
  bindings and `icp-client` type exports are synced.
- Python-reference differential fixture grows to 82 cases (25 open-source
  capitalist scaling cases covering all eight formulas, half-even down/up,
  repeating values, negative ROI and unit/scale cases);
  `cargo test --locked -p kokonut-metric` passes 19 unit + 1 differential test
  and `python3 -m pytest tests/test_icp_metric_fixtures.py -q` passes.
- Core PocketIC test
  `open_source_capitalist_scaling_metrics_match_confirmed_metadata_and_public_gates`
  covers all eight formulas, USD/farm/beneficiary/hectare and
  percent/months/count units and scales, replay/conflict, zero-denominator and
  barrier-bound rejection, self-verification denial, independent human
  verification, public verified+consent+summary gate and upgrade persistence
  (`list_metric_values` returns eight values).
- Budget: manifest-equivalent `kokonut_core` Wasm is **3704.9 KiB**
  (3,793,859 bytes; **391.1 KiB** headroom under the unchanged 4096 KiB
  budget), SHA-256
  `59ca0f765d9109c6e6b8117bdde7f064a67fffa55c78b3618dac9a6172cf7585`.
- Verification: `cargo fmt --all --check`, `cargo clippy --locked -p
  kokonut_core --tests -- -D warnings`, `cargo test --locked -p
  kokonut-metric` (19 unit + 1 differential), Python
  `tests/test_icp_metric_fixtures.py`, `tests/test_icp_contract.py`,
  `tests/test_icp_retirement_evidence.py` and
  `tests/test_icp_candidate_check_mapping.py` (27 passed), frontend
  `npm run typecheck` and `npm test` (247 passed),
  `python3 scripts/check_icp_retirement_evidence.py --require-all`,
  `python3 scripts/icp_retirement_fixtures.py --check`,
  `python3 scripts/icp_candid_metadata.py --check`,
  `python3 scripts/generate_icp_metric_fixtures.py --check`,
  `git diff --check`, `scripts/check-tracked-secrets.sh`, and the
  `./scripts/ci-icp-pocket-ic.sh` contract/Wasm artifact checks with all eight
  manifest/contract artifacts valid and **218 core service methods**; the
  targeted PocketIC test above passes.

## Non-claims

- This formula implementation does not add source records, schema, import,
  public report, retention policy, legacy deletion or domain retirement.
- No formula, unit scale, rounding, confidence/verification threshold, consent,
  period or threshold is inferred.
