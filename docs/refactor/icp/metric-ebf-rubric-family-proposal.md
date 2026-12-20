# EBF rubric scorecard metric family scope proposal (OD-03)

**Status:** owner-selected and implemented (19 Dec 2026); **all eight EBF
rubric score formulas are implemented in `kokonut-metric`, and the Metrics
domain remains evidence-collection / owner decision pending.** This document
records source facts, manifest drift resolution, owner questions, confirmed
decisions and implementation evidence for the EBF scorecard family.

Source references: `schemas/seeds/032_ebf_rubric.sql`,
`schemas/postgres/032_ebf_scorecard.sql`,
`schemas/seeds/111_pilot_ebf_scorecard.sql`,
`services/scoring/calculators.py`,
`services/scoring/normalization.py`,
`services/scoring/rubric.py`,
`services/scoring/equity.py`,
`services/scoring/gates.py`,
`services/scoring/confidence.py`,
`services/agents/ebf_scorecard_agent.py`,
`tests/test_ebf_scoring.py`,
`tests/test_ebf_equity_scoring.py`,
`tests/test_ebf_normalization.py`,
`tests/test_ebf_rubric.py`,
`tests/test_ebf_p0.py`,
`tests/test_ebf_carbon_gates.py`,
`tests/test_ebf_public_views.py`,
`tests/test_ebf_pilot_seed.py`,
`docs/ebf-scorecard.md`,
`docs/cids-mapping.md`,
`docs/advisor-review-guide.md`,
`docs/refactor/icp/metric-formula-manifest.json`,
`docs/refactor/icp/metric-readiness-classification.md`,
`docs/refactor/icp/metric-retirement-scope.md`.

## Manifest drift and requested owner baseline decision

`schemas/seeds/032_ebf_rubric.sql` seeds **eight** `ebf_*` metric definitions,
but `docs/refactor/icp/metric-formula-manifest.json` tracks only **four**
(`ebf_air_quality_score`, `ebf_water_management_score`,
`ebf_soil_health_score`, `ebf_biodiversity_score`), all class B / `not_ported`
with no legacy calculator module in the manifest. The other four seeded keys
are absent from the manifest and from the shared retirement/readiness tables:

- `ebf_carbon_sequestration_score`
- `ebf_equity_community_score`
- `ebf_implementation_quality_score`
- `ebf_overall_score`

The manifest reports **154** seeded `metric_definition` rows and **137** unique
seeded metric keys; its source-file readiness row reports 4 keys for
`schemas/seeds/032_ebf_rubric.sql`. The four missing EBF keys account for the
difference between the currently tracked 137-key baseline and an apparent
**141-key source baseline**. `tests/test_ebf_p0.py` explicitly asserts all
eight keys are present in the seed and exported for `cids_indicator_report`,
and `docs/cids-mapping.md` / `docs/advisor-review-guide.md` list all eight.

**Owner decision requested:** confirm whether the canonical seeded source
baseline is **141 keys for this round** (137 tracked plus the four untracked EBF
keys), whether all four missing keys should be added/classified in the manifest,
readiness classification and retirement scope, and whether the two sets should
be reviewed as one EBF family or separately. Shared aggregate documents are not
edited by this proposal.

## Candidate source family

| Metric key | Manifest tracking | Seed formula/expression | Seed unit | Seed validation tests | Seed source tables |
|---|---|---|---|---|---|
| `ebf_air_quality_score` | tracked, class B, `not_ported` | `Generated from EBF rubric and approved source metrics.` | score_0_10 | `0 <= value <= 10`; public score requires evidence maturity >= 4 | `ebf_score`, `ebf_score_evidence`, `metric_value` |
| `ebf_water_management_score` | tracked, class B, `not_ported` | `Generated from EBF rubric and approved source metrics.` | score_0_10 | `0 <= value <= 10`; public score requires evidence maturity >= 4 | `ebf_score`, `ebf_score_evidence`, `metric_value` |
| `ebf_soil_health_score` | tracked, class B, `not_ported` | `Generated from EBF rubric and approved source metrics.` | score_0_10 | `0 <= value <= 10`; public score requires evidence maturity >= 4 | `ebf_score`, `ebf_score_evidence`, `metric_value` |
| `ebf_biodiversity_score` | tracked, class B, `not_ported` | `Generated from EBF rubric and approved source metrics.` | score_0_10 | `0 <= value <= 10`; public score requires evidence maturity >= 4 | `ebf_score`, `ebf_score_evidence`, `metric_value` |
| `ebf_carbon_sequestration_score` | **untracked (manifest drift)** | `Generated from EBF rubric and approved source metrics; public carbon scoring requires Level 6 evidence.` | score_0_10 | `0 <= value <= 10`; public carbon score requires evidence maturity = 6 | `ebf_score`, `ebf_score_evidence`, `metric_value` |
| `ebf_equity_community_score` | **untracked (manifest drift)** | `Generated from EBF rubric and approved public-safe aggregate source metrics.` | score_0_10 | `0 <= value <= 10`; public equity evidence uses consent-safe summaries | `ebf_score`, `ebf_score_evidence`, `stakeholder_feedback`, `stakeholder_outcome` |
| `ebf_implementation_quality_score` | **untracked (manifest drift)** | `Generated from EBF rubric and approved source metrics.` | score_0_10 | `0 <= value <= 10`; public score requires evidence maturity >= 4 | `ebf_score`, `ebf_score_evidence`, `regenerative_practice_checklist`, `farm_activity` |
| `ebf_overall_score` | **untracked (manifest drift)** | `Average of available pillar scores after evidence gates and calibration review.` | score_0_10 | `0 <= value <= 10`; published scorecard requires evidence maturity >= 4 | `ebf_scorecard`, `ebf_score` |

Seed-record facts across the eight definitions:

- All eight seed `version = 1`, `active = TRUE`, data type `numeric`, owner
  `Impact Guild`, frequency `annually`, unit `score_0_10`, report usage
  `ebf_scorecard` and `cids_indicator_report`, and deprecation policy
  "Supersede through metric_version before changing public interpretation."
  `for_stakeholder_group` is NULL; `participatory` is TRUE only for
  `ebf_equity_community_score`.
- Seed inclusion/exclusion rules:
  - air/water/soil/biodiversity: include reviewed EBF score rows with evidence
    links; exclude draft-only scores from public reporting;
  - carbon: include reviewed carbon rows with Level 6 evidence for public
    reporting; exclude non-Level-6 public carbon scores;
  - equity/community: include aggregate, consent-safe equity evidence only;
    exclude raw private stakeholder feedback from public reporting;
  - implementation quality: include reviewed implementation quality evidence
    with score linkage; exclude draft-only operational notes from public
    reporting;
  - overall: include scorecards with seven pillar scores and documented
    calibration; do not use as farm ranking; preserve caveats and confidence
    context.
- The seven pillar formulas are narrative "generated from rubric/source
  metrics" expressions, not arithmetic formulas; only `ebf_overall_score`
  names an operation ("average of available pillar scores after evidence gates
  and calibration review"). No per-formula ICP formula version, scale,
  rounding mode, zero-denominator/partial-pillar behavior, period semantics, or
  evidence/consent/verification/publication/retention rules are recorded.

## Legacy source/schema facts

- `schemas/postgres/032_ebf_scorecard.sql` defines:
  - `ebf_pillar` (seven seeded pillars: air quality, water management, soil
    health, biodiversity, carbon sequestration, equity/community, implementation
    quality; status `active/inactive`) and `ebf_rubric_band` with
    `score_value INTEGER CHECK BETWEEN 0 AND 10`, 0-10 band boundaries,
    labels, required practices/evidence, and `rubric_version`; the seed inserts
    `generate_series(0, 9)` (70 bands across seven pillars, rubric version
    `2026.1`), while Python supports score 10, documented as a rubric parity
    gap.
  - `ebf_scorecard` with location/farm, `period_start`/`period_end`
    (`period_start <= period_end`), stored nullable
    `overall_score NUMERIC(3,1) CHECK 0..10`, `overall_confidence`
    `high/moderate/low/insufficient_evidence`, lifecycle status
    `draft/submitted/verified/published/rejected`, `rubric_version`,
    calibration report fields, `evidence_maturity_level` (default 1),
    `public_claim_allowed` (default FALSE), reviewer notes, and unique
    location/period/rubric version. Checks require published scorecards to have
    maturity >= 4 and `public_claim_allowed = TRUE`, and verified/published
    scorecards to carry a calibration report URL/hash unless not required.
  - `ebf_score` with `raw_value NUMERIC(15,4)`, `raw_unit`,
    `normalized_score NUMERIC(3,1) NOT NULL CHECK 0..10`, optional rubric band
    and linked metric/impact claim, trend/confidence vocabularies,
    `evidence_maturity_level`, `public_score_allowed` (default FALSE),
    evidence/uncertainty/reviewer fields, and unique scorecard/pillar. Checks
    require public scores to have maturity >= 4 and public carbon
    (`pillar_key = 'carbon_sequestration'`) to have maturity exactly 6.
  - `ebf_score_evidence` links evidence types including `metric_value`,
    `soil_sample`, `species_observation`, `water_analysis`,
    `remote_sensing_observation`, `stakeholder_feedback`,
    `stakeholder_outcome`, `impact_claim`, `attestation_record`,
    `report_snapshot`, and `file_upload`, with `public_safe` flag and
    maturity.
  - `v_public_ebf_scorecard` and `v_public_ebf_scorecard_summary` require
    published status, public-claim flag, scorecard maturity >= 4, public-safe
    pillar scores with maturity >= 4 and evidence links, complete seven-pillar
    summary coverage, verified/published `farm_registry_record`, and for
    carbon both score maturity 6 and a linked published
    `third_party_verified_claim` carbon impact claim with external verifier and
    methodology reference. `v_public_ebf_pillar_summary` averages stored
    `normalized_score` rounded to 2 decimals with a "do not rank farms"
    caveat.
  - The database stores `overall_score` and `normalized_score`; no trigger or
    SQL expression recomputes them from raw inputs or pillar rows in this
    schema. `schemas/seeds/111_pilot_ebf_scorecard.sql` seeds only a governed
    draft shell with `overall_score NULL`, `insufficient_evidence`, no
    `ebf_score` or evidence rows, and explicitly notes that scores must not be
    fabricated.
- Legacy scoring helpers (not ICP metric calculators):
  - `services/scoring/normalization.py`: `clamp` (default 0-100),
    `clamp_score` (clamp 0-10, round 1 decimal), `normalize_linear` (raise
    `ValueError` if `maximum <= minimum`, ratio*10 clamped/rounded to 1
    decimal), `normalize_percentage` (0-100 linear to 0-10), and
    `weighted_score` (requires exact matching component/weight keys; caller
    rounds).
  - `services/scoring/calculators.py`: air `normalize_linear(kg_co2e_per_acre,
    0, 5000)`; water `normalize_percentage(runoff_reduction_pct)`; soil
    `normalize_linear(soc_change_pct, -2, 8)`; biodiversity
    `normalize_linear(species_richness_index, 0, 100)`; carbon
    `normalize_linear(total_farm_co2e / farm_area_ha, 0, 20)` and raises
    `ValueError` for `farm_area_ha <= 0`; equity/community averages
    `normalize_percentage(local_worker_pct)` and
    `normalize_linear(training_hours_per_worker, 0, 40)` rounded to 1 decimal;
    implementation quality `normalize_percentage(smart_kpi_completion_pct)`.
    No legacy calculator function computes `ebf_overall_score`.
  - `services/scoring/equity.py` adds a database-backed heuristic
    `compute_equity_score_from_feedback(conn, location_id)` over aggregate
    verified/published `stakeholder_feedback`: no raw feedback text; returns
    score 0.0 with `insufficient_evidence` when `feedback_count = 0`;
    otherwise computes clamped sentiment balance, public-safe coverage and
    stakeholder-group coverage, passes those through the equity calculator, and
    derives a confidence label. This heuristic uses different inputs than the
    seed's narrative formula and is not canonical.
  - `services/scoring/rubric.py` clamps scores to 0-10 integer bands/labels
    (including score 10 mapping to `leading`);
    `services/scoring/gates.py` implements advisory publication gates
    (maturity >= 4 plus evidence link; carbon maturity = 6 plus linked claim);
    `services/scoring/confidence.py` derives pillar/scorecard confidence from
    evidence counts and maturity.
  - `services/agents/ebf_scorecard_agent.py` only drafts an empty scorecard
    shell (`status = draft`, rubric `2026.1`, maturity 1); it does not compute
    pillar or overall scores.
- `docs/ebf-scorecard.md` documents the 0-10 scale, calculator normalizations,
  confidence rules, lifecycle, public evidence gates and the score-10 band
  parity gap. Tests cover calculators/normalization values (including carbon
  positive-area rejection and equity bounds), rubric bands, aggregate-only
  equity behavior, carbon gates, public-view gates, the pilot draft shell (no
  fabricated scores), and P0 presence of all eight metric keys; they do not
  establish canonical EBF metric formula/unit/period metadata.

## Candidate scope questions (owner confirmation required)

1. **Family scope and order:** implement all eight keys as one family, or split
   the tracked four pillar scores, the four untracked scores (carbon, equity,
   implementation, overall), and/or the non-arithmetic narrative pillars? Should
   `ebf_overall_score` be deferred until pillar scoring, evidence gates and
   calibration semantics are confirmed? Confirm the 141-key baseline decision
   above and whether the manifest/classification drift is corrected before port
   work.
2. **Exact formulas, versions and inputs:** confirm whether the canonical
   metric inputs are caller-supplied governed raw scalar values normalized by
   the documented calculator ranges, or stored normalized
   `ebf_score.normalized_score` / `ebf_scorecard.overall_score` values, or
   derived from rubric band lookups. Confirm each pillar's exact input fields,
   thresholds/ranges, inversion or weighting, and formula version. Specifically:
   confirm the equity input definition (calculator's local-worker percentage
   and training hours versus `compute_equity_score_from_feedback`'s heuristic
   versus seed's consent-safe aggregate narrative); confirm implementation
   quality inputs (SMART KPI completion versus regenerative practice checklist
   and farm activity); and confirm `ebf_overall_score`'s meaning of "average
   of available pillar scores" (all seven required, equal weights, available
   subset handling, evidence gates, calibration step, rounding) and whether it
   is stored-only or recomputed.
3. **Unit, scale and rounding:** seed unit is `score_0_10` for all eight; confirm
   0-10 scale (not 0-100), one-decimal score precision from schema NUMERIC(3,1)
   and Python `clamp_score`, rounding mode, raw input units (e.g.
   `kg_co2e_per_acre`, percentages, `soc_change_pct`,
   `species_richness_index`, `total_farm_co2e`/hectares,
   `training_hours_per_worker`), clamping at benchmark boundaries, how
   fractional values map to integer rubric bands, and resolution of the seeded
   band 0-9 versus Python score 10 gap.
4. **Zero and edge behavior:** confirm zero denominators (`farm_area_ha <= 0`
   currently raises `ValueError`; feedback count zero currently returns 0.0
   with insufficient confidence), raw values outside benchmark ranges
   (currently clamped), invalid linear ranges (currently raise), missing
   pillars/partial scorecards, all-insufficient pillar confidence, missing
   evidence/maturity below gates, scores exactly 0 or 10, and whether any
   invalid input rejects as `InvalidInput` versus returns null/0.
5. **Period, source and inclusion semantics:** confirm annual period
   start/end semantics (schema scorecard requires period boundaries and unique
   location/period/rubric version), whether raw evidence must fall inside the
   scorecard period, source lifecycle/status filters (seed reviewed/published
   language versus schema draft/submitted/verified/published/rejected and public
   views requiring published), evidence maturity >= 4 / carbon = 6 gates,
   consent-safe aggregate equity evidence, calibration review requirements,
   whether stored scores are read as canonical snapshots or recomputed from
   evidence, and farm-registry/location public-view gating. No period or
   threshold is inferred.
6. **Evidence, privacy and gates:** confirm evidence/provenance requirements
   (evidence links per pillar, maturity, raw evidence versus aggregate only),
   consent/public-summary eligibility (raw private feedback and cultural data
   must remain excluded), independent verification/reviewer roles, reject/rework,
   replay/conflict, paging, cross-tenant isolation, publication, calibration
   report URL/hash requirements and retention for each key. Confirm whether
   advisory helpers in `gates.py`/`confidence.py` map to public metric gates
   or only to scorecard workflow; existing metric kernel gates are not assumed
   to define per-key metadata.
7. **Source-record scope:** none of the eight has an ICP source record today;
   confirm whether bounded core source records are needed for inputs (and, if
   so, their minimal fields/bounds/authorization/privacy model, including
   whether EBF scorecard/score/evidence records are imported or only raw
   scalar evidence) or whether formula ports should start with caller-supplied
   governed raw inputs or stored scores only. No schema, bindings, storage
   layout, report or legacy deletion is proposed here.

## Owner baseline decision recorded 19 Dec 2026

- Owner approved including all eight `032_ebf_rubric.sql` keys in the seeded
  coverage baseline and reconciling the manifest from 137 tracked keys / 154
  rows to **141 unique seeded keys / 158 definition rows** (28 A / 89 B /
  15 C1 / 9 C2; 113 `not_ported`). The four added keys are
  `ebf_carbon_sequestration_score`, `ebf_equity_community_score`,
  `ebf_implementation_quality_score` and `ebf_overall_score`. No EBF formula,
  unit scale, rounding, normalization or source-record scope is confirmed by
  this baseline decision; EBF metadata remains a separate owner input.

## Owner decisions recorded 19 Dec 2026

- **Family scope:** owner selected all eight EBF rubric score keys
  (`ebf_air_quality_score`, `ebf_water_management_score`,
  `ebf_soil_health_score`, `ebf_biodiversity_score`,
  `ebf_carbon_sequestration_score`, `ebf_equity_community_score`,
  `ebf_implementation_quality_score`, `ebf_overall_score`) for implementation
  in a separate focused PR.
- **Unit and scale:** add new `MetricUnit::Score0To10` matching legacy unit
  `score_0_10`; all eight formulas v1 active with scale 1 half-even and value
  range 0.0..10.0 represented as 0..100 tenths.
- **Seven pillar keys:** u64 `normalized_score_tenths` pass-through of a
  caller-supplied governed stored score in exact 0.1 units; reject greater
  than 100 (above 10.0) or output overflow.
- **`ebf_overall_score`:** u64 `overall_score_tenths` pass-through of a
  caller-supplied governed stored calibrated scorecard score in exact 0.1
  units; reject greater than 100 (above 10.0) or output overflow. No
  recomputation or averaging, no rubric-band lookup and no raw-input
  normalization in the closed metric kernel; source assembly owns seven-pillar
  availability, evidence maturity >=4 (and carbon =6) gates,
  calibration/confidence/caveats, consent-safe equity aggregates and period
  rules.
- **Source-record scope and gates:** formula-only caller-supplied fixed-point
  scores; no new ICP core source records, schema changes, public service
  methods, import or reports; existing metric replay/conflict, independent
  human verification, self-verification denial, consent/public-summary
  publication, paging, cross-tenant isolation and retention gates apply
  unchanged. Raw private feedback and cultural data remain excluded from public
  claims. No legacy deletion and the Metrics domain is not retired.

## Formula implementation (19 Dec 2026)

- `kokonut-metric` closed registry adds `MetricUnit::Score0To10`
  (`score_0_10`) and eight v1 `FormulaId`/`FORMULA_SPECS` entries:
  `EbfAirQualityScore`, `EbfWaterManagementScore`, `EbfSoilHealthScore`,
  `EbfBiodiversityScore`, `EbfCarbonSequestrationScore`,
  `EbfEquityCommunityScore`, `EbfImplementationQualityScore` and
  `EbfOverallScore`, all score_0_10 scale 1 half-even, range 0.0..10.0
  represented as 0..100 tenths.
- `MetricInputPayload` adds the eight fixed-point score inputs (seven pillar
  `normalized_score_tenths` and overall `overall_score_tenths`) with
  above-10.0 and overflow rejection, canonical JSON input keys and SHA-256
  input digests; no recomputation, averaging, rubric-band lookup or raw-input
  normalization is added; no new public service method is added (226 core
  methods unchanged). Candid/meta and generated TypeScript bindings are
  synced.
- Python-reference differential fixture grows to 196 cases (16 batch-five
  cases covering all eight EBF score formulas);
  `cargo test --locked -p kokonut-metric` passes 25 unit + 1 differential
  test.
- Core PocketIC test
  `metric_batch_five_matches_confirmed_metadata_and_public_gates` covers all
  eight batch-five formulas, replay/conflict, independent review, public gate,
  invalid inputs and upgrade persistence.
- Budget: manifest-equivalent `kokonut_core` Wasm is **4018.8 KiB**
  (4,115,240 bytes; **77.2 KiB** headroom under the unchanged 4096 KiB
  budget), SHA-256
  `add1830caae1242674100ec209f38c968a5d60377974edd6f8f760d01928c4fb`.
- Verification: `cargo fmt --all --check`, `cargo clippy --locked -p
  kokonut_core --tests -- -D warnings`, `cargo test --locked -p kokonut-metric`
  (25 unit + 1 differential), `python3 -m pytest
  tests/test_icp_metric_fixtures.py tests/test_icp_contract.py
  tests/test_icp_retirement_evidence.py
  tests/test_icp_candidate_check_mapping.py -q` (27 passed), frontend
  `npm run typecheck`, `npm test` (262 passed) and `npm run build`,
  retirement evidence/fixture checks, `scripts/check-tracked-secrets.sh`,
  `git diff --check`, and full `./scripts/ci-icp-pocket-ic.sh` exit 0 (226
  core service methods, batch-five metric and worker-safety tests passed, 153
  upgrade tests passed (3 ignored)).

## Non-claims

- This formula implementation does not add source records, schema, import,
  public report, retention policy, legacy deletion or domain retirement.
- No formula, normalization range, unit scale, rounding, rubric band, confidence/
  verification threshold, consent, period or threshold is inferred.
