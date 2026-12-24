# Organic readiness and wallet retention metric family scope proposal (OD-03)

**Status:** owner-selected and implemented (23 Dec 2026); **two deferred
formulas (`organic_readiness_score` and `wallet_retention`) are implemented in
`kokonut-metric`, no manifest key remains `not_ported`, and the Metrics domain
remains evidence-collection / owner decision pending.** This document records
source facts, confirmed owner decisions and implementation evidence for the
final two keys.

Source references:
`schemas/seeds/055_organic_certification.sql`,
`schemas/postgres/055_organic_certification.sql`,
`services/analytics/organic_certification.py`,
`schemas/seeds/000_metric_definitions.sql`,
`schemas/seeds/006_pilot_farm_dao.sql`,
`schemas/seeds/022_metric_governance.sql`,
`schemas/postgres/006_web3.sql`,
`services/metrics/calculators/wallet_retention.py`,
`docs/refactor/icp/metric-organic-tree-financial-family-proposal.md`,
`docs/refactor/icp/metric-c1-source-governance-gap-disposition.md`,
`docs/refactor/icp/metric-legacy-calculator-helper-disposition.md`,
`docs/refactor/icp/metric-formula-manifest.json`,
`docs/refactor/icp/metric-readiness-classification.md`,
`docs/refactor/icp/metric-retirement-scope.md`.

## Candidate source family

The candidate is the final two manifest `not_ported` definitions:
`organic_readiness_score` (seed `055_organic_certification.sql`, class B:
source record present, owner metadata pending) and `wallet_retention` (seed
`000_metric_definitions.sql` with later `006`/`022` layering, class C1:
governance/validation source-record gap; legacy calculator present). Neither
has an ICP formula entry.

| Metric key | Seed formula/expression | Seed unit | Seed validation tests | Seed source tables |
|---|---|---|---|---|
| `organic_readiness_score` | `weighted_avg(transition_progress_pct, soil_health_score, input_compliance_pct, pest_management_score, biodiversity_score, buffer_zone_score, record_completeness_pct, training_completion_pct, harvest_segregation_score)` | `score` | `0 <= value <= 100` | `organic_readiness_assessment`, `organic_input_audit`, `buffer_zone`, `harvest_handling_record`, `soil_sample`, `species_observation`, `pest_observation`, `biocontrol_release` |
| `wallet_retention` | `COUNT(DISTINCT wallet_id) WHERE active_in_current AND active_in_prior` | `count` | none in 000; 022 adds `value >= 0 AND value <= 100` | `wallet_activity_event`, `wallet_profile` |

Seed and schema facts:

- **`organic_readiness_score`:** seed `version = 1`, `active = TRUE`,
  quarterly frequency, data type `numeric`, owner `Organic Certification
  Guild`, reports `organic_certification`, `readiness` and `compliance`,
  inclusion "Use latest organic_readiness_assessment per location.", exclusion
  "Exclude assessments older than 12 months.", deprecation policy "Supersede
  through metric_version before changing public interpretation." Its
  description names 8 dimensions (soil health, input compliance, pest
  management, biodiversity, buffer zones, records, training, harvest
  segregation) while the formula lists 9 arguments including
  `transition_progress_pct`; no weights are recorded in the seed.
- `organic_readiness_assessment` stores `assessment_date`, `standard`,
  `overall_score NUMERIC(5,2) NOT NULL DEFAULT 0` constrained `0..100`, the
  nine component fields each `NUMERIC(5,2) DEFAULT 0` constrained `0..100`,
  `barriers`/`recommendations` JSONB, and no status/workflow column; the
  table comment says "8 dimensions". Public views do not filter organic
  assessment/audit rows by status or age.
- `services/analytics/organic_certification.py::compute_organic_readiness_score`
  selects the latest `organic_readiness_assessment` by `assessment_date DESC
  LIMIT 1` without a 12-month or status filter and returns the stored
  `overall_score` and components (no weighted average is computed); it returns
  `{"status": "no_assessment", "overall_score": 0}` when none exists. The
  seeded readiness assessment stores `overall_score = 72.5` while its nine
  component values are `66.7`, `82.0`, `100.0`, `88.0`, `75.0`,
  `85.0`, `78.0`, `90.0`, `95.0` (sum `759.7`); no weight or
  aggregation rule reconciling that stored value is present in the source.
- **`wallet_retention`:** seed 000 defines
  `COUNT(DISTINCT wallet_id) WHERE active_in_current AND active_in_prior`,
  source tables `wallet_activity_event`, `wallet_profile`, inclusion
  "Active wallets", exclusion "None", unit `count`, data_type `count`,
  monthly frequency. Seed 006 overwrites the formula to "Active wallets in
  current AND prior period / total wallets", source table
  `wallet_activity_event`, inclusion "All wallets active in the measurement
  period", exclusion "Dormant and one-time wallets excluded", unit `%`,
  data_type `percentage`, owner `platform`, version `1`, active `TRUE`,
  monthly. Seed 022 adds validation `value >= 0 AND value <= 100`
  ("Retention rate must be between 0 and 100 percent"), report usage
  `Value Flow Report` and `Revenue Multiplier`, and deprecation policy
  "Retain historical values. Deprecated after 2 version increments with 90
  days notice."
- `wallet_profile` stores `address`, `chain`, `chain_id`, `role`,
  `owner_type`, `owner_id`, `label`, `is_active`, `first_seen_date`,
  `last_active_date`, `metadata`; `wallet_activity_event` stores
  `wallet_id`, `chain`, `tx_hash`, `block_number`, `block_timestamp`,
  `activity_type`, addresses, `value`, `token`, `token_amount`, gas
  fields, `status` and `metadata`.
- `services/metrics/calculators/wallet_retention.py::compute_wallet_retention`
  returns a percentage: defaults a 60-day window split into two 30-day windows
  ending at `period_end` (default current UTC date), finds wallets active in
  current and prior windows by joining `wallet_profile wp ON wp.owner_id =
  location_id` (the location ID is passed as `owner_id`), computes
  `retained / total_prior * 100` with zero fallback when `total_prior = 0`,
  rounds 2, and returns window metadata. Seed 000 thus describes a
  distinct-wallet count while 006/022/legacy describe a retention percentage
  with a legacy 30/30-day window and owner-ID join.
- No per-formula ICP formula version, unit scale, rounding mode,
  zero-denominator behavior, period semantics, evidence/consent/verification/
  publication/retention rules are recorded in the seeds; those remain owner
  inputs.

## Owner decisions recorded 23 Dec 2026

- **Family scope:** owner selected both remaining keys for implementation in a
  separate focused PR using existing units `MetricUnit::Score0To100` (code
  `score`, scale 2) and `MetricUnit::Percent` (code `percent`, scale 2);
  no new metric unit is required.
- **`organic_readiness_score`:** v1 stored-score pass-through:
  `MetricUnit::Score0To100` scale 2; u64 `overall_score_scaled` exact
  `10^-2` in `0..=10,000` representing `0.00..100.00`; zero allowed; reject
  values greater than 100 (scaled `10,000`) or overflow; caller supplies the
  latest assessment's stored `overall_score`; no recomputation, component
  averaging or weights are invented. Latest-assessment selection, the
  12-month exclusion, status/registry gating and no-assessment handling remain
  source-assembly responsibilities.
- **`wallet_retention`:** v1 retention percentage: `MetricUnit::Percent`
  scale 2; u64 `retained_wallets` and `prior_wallets`; compute half-even
  `retained_wallets * 10_000 / prior_wallets`; reject `retained_wallets >
  prior_wallets`, reject `prior_wallets = 0`, reject overflow; match the
  existing percentage ratio convention used by `buyer_retention_rate`; zero
  retention (zero retained with positive prior) allowed. Period windows, the
  two-window split, active-wallet predicates and wallet-to-location/owner joins
  remain source-assembly responsibilities. This resolves the 000 count versus
  006/022/legacy percentage conflict in favour of the percentage contract.
- **Source-record scope and gates:** formula-only caller-supplied aggregates;
  no new ICP core source records, schema changes, public service methods,
  import or reports; existing metric replay/conflict, independent human
  verification, self-verification denial, consent/public-summary publication,
  paging, cross-tenant isolation and retention gates apply unchanged. No legacy
  deletion and the Metrics domain is not retired.
- **Remaining keys:** none; both remaining manifest keys are selected. The
  pre-implementation baseline remains **139 implemented / 2 `not_ported`**
  and **139 A / 1 B / 1 C1 / 0 C2**; implementation in the separate focused PR
  is expected to move the manifest to **141 implemented / 0 `not_ported`** and
  **141 A / 0 B / 0 C1 / 0 C2**.

## Formula implementation (23 Dec 2026)

- `kokonut-metric` closed registry adds two v1 `FormulaId`/`FORMULA_SPECS`
  entries: `OrganicReadinessScore` (reuse `MetricUnit::Score0To100` code
  `score` scale 2 stored-score pass-through) and `WalletRetention` (reuse
  `MetricUnit::Percent` code `percent` scale 2 half-even ratio). No new metric
  unit is added.
- `MetricInputPayload` adds `OrganicReadiness(OrganicReadinessScoreInput)`
  (u64 `overall_score_scaled` exact `10^-2` bounded `0..=10,000`) and
  `WalletRetention(WalletRetentionInput)` (u64 `retained_wallets` and
  `prior_wallets` with zero-denominator and retained-above-prior rejection),
  canonical JSON keys and SHA-256 input digests; no new public service method
  (226 core methods unchanged). Candid/meta and generated TypeScript bindings
  are synced.
- Python-reference differential fixture grows to 410 cases (8 batch-twenty-one
  cases covering both formulas); `cargo test --locked -p kokonut-metric`
  passes 41 unit + 1 differential test.
- Core PocketIC test
  `metric_batch_twenty_one_matches_confirmed_metadata_and_public_gates` covers
  both batch-twenty-one formulas, replay/conflict, independent review, public
  gate, invalid inputs and upgrade persistence.
- Budget: manifest-equivalent `kokonut_core` Wasm is **4459.4 KiB**
  (4,566,403 bytes; **660.6 KiB** headroom under the owner-raised 5120 KiB
  budget), SHA-256
  `03a01bb70ddeb9e91507090fefec9246dcde54e9d9ed5de81946f68f9dbdbc18`.
- Verification: `cargo fmt --all --check`, `cargo clippy --locked -p
  kokonut-metric --tests -- -D warnings`, `cargo clippy --locked -p
  kokonut_core --tests -- -D warnings`, `cargo test --locked -p
  kokonut-metric` (41 unit + 1 differential), `python3 -m pytest
  tests/test_icp_contract.py tests/test_icp_metric_fixtures.py
  tests/test_icp_retirement_evidence.py
  tests/test_icp_candidate_check_mapping.py -q` (27 passed), frontend
  `npm run typecheck`, `npm test` (262 passed) and `npm run build`,
  retirement evidence/fixture checks, `scripts/check-tracked-secrets.sh`,
  `git diff --check`, and full `./scripts/ci-icp-pocket-ic.sh` exit 0 (226
  core service methods, batch-twenty-one metric test passed, 169 upgrade tests
  passed (3 ignored)).

## Non-claims

- This implementation record does not add schema, import, public report,
  retention policy, legacy deletion or domain retirement, and does not claim
  production or live integration.
- No formula, unit conversion, unit scale, rounding, confidence/verification
  threshold, consent, period or threshold is inferred beyond the recorded
  owner decisions.
