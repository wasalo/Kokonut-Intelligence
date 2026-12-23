# Legacy 000 non-currency metric family scope proposal (OD-03)

**Status:** owner-selected and implemented (23 Dec 2026); **four legacy
`000_metric_definitions.sql` non-currency keys (`digital_lego_usage`,
`biodiversity_delta`, `attestation_coverage`, `operating_margin_pct`) are
implemented in `kokonut-metric`, `wallet_retention` is selected in
[organic readiness and wallet retention family proposal](metric-organic-wallet-family-proposal.md)
pending implementation, and the Metrics domain remains evidence-collection /
owner decision pending.** This
document records source facts, confirmed owner decisions and implementation
evidence for this focused OD-03 family.

Source references: `schemas/seeds/000_metric_definitions.sql`,
`services/metrics/calculators/digital_lego.py`,
`services/metrics/calculators/biodiversity_delta.py`,
`services/metrics/calculators/attestation_coverage.py`,
`services/metrics/calculators/operating_margin.py`,
`docs/refactor/icp/metric-c1-source-governance-gap-disposition.md`,
`docs/refactor/icp/metric-formula-manifest.json`,
`docs/refactor/icp/metric-readiness-classification.md`,
`docs/refactor/icp/metric-retirement-scope.md`.

## Candidate source family

The candidate is four non-currency definitions in
`schemas/seeds/000_metric_definitions.sql`. All four are manifest class C1
(source-record governance/validation gaps), `not_ported`, legacy-inventory
definitions with existing calculators, and no ICP formula entry.

| Metric key | Seed formula/expression | Unit | Seed source tables | Legacy calculator |
|---|---|---|---|---|
| `digital_lego_usage` | `COUNT(DISTINCT protocol_id) WHERE verified = true` | count | `digital_lego_usage` | `services/metrics/calculators/digital_lego.py` |
| `biodiversity_delta` | `after_observation.species_count - baseline.species_count` | count | `species_observation` | `services/metrics/calculators/biodiversity_delta.py` |
| `attestation_coverage` | `COUNT(published) / COUNT(eligible) * 100` | percentage | `attestation_record`, `mrv_claim` | `services/metrics/calculators/attestation_coverage.py` |
| `operating_margin_pct` | `crop_noi / net_crop_revenue * 100` | percentage | `noi_snapshot`, `crop_cycle` | `services/metrics/calculators/operating_margin.py` |

Seed facts and source tensions:

- `digital_lego_usage`: seed 000 defines `COUNT(DISTINCT protocol_id) WHERE
  verified = true`, unit `count`, weekly. Seed 006 repeats the distinct
  verified-protocol count; seed 022 requires `value >= 0`. The base
  `digital_lego_usage` table in `006_web3.sql` has no `verified` or
  `is_excluded` column; `017_fr_gaps.sql` adds `verified BOOLEAN DEFAULT
  FALSE`. The legacy calculator filters `verified = TRUE` and returns a
  floating-point distinct-protocol count.
- `biodiversity_delta`: seed 000 defines
  `after_observation.species_count - baseline.species_count`, unit `count`,
  quarterly. Seed 006 uses `after_count - baseline_count` and excludes
  locations with only baseline or only follow-up observations; seed 022 requires
  metadata to include the Shannon index. `005_environmental.sql` defines
  `species_observation` without a status column; `051_gap_closures.sql` adds a
  `status` workflow column. The legacy calculator has no status filter, selects
  earliest and latest observation dates, counts distinct species at each date,
  returns `latest - baseline` (empty results return `0`), and returns Shannon
  index values in metadata only.
- `attestation_coverage`: seed 000 defines
  `COUNT(published) / COUNT(eligible) * 100` over `attestation_record` and
  `mrv_claim`, unit `percentage`, monthly. Seed 006 uses `attestation_record`
  only; seed 022 bounds the value to `[0, 100]`. The legacy calculator sums
  submitted/verified/published records as eligible and published records as the
  numerator across both populations, returns `0.0` for zero eligible, and has
  differing date fields between the two source tables.
- `operating_margin_pct`: seed 000 defines
  `crop_noi / net_crop_revenue * 100` with inclusion "Only crops with positive
  revenue", unit `percentage`, daily. Seed 006 excludes zero-revenue cycles;
  seed 022 bounds the value to `[-100, 100]`. The legacy calculator composes
  the rounded `crop_noi` and `net_crop_revenue` calculators with a zero
  fallback when net revenue is not positive; a separate
  `v_income_statement_period.operating_margin_pct` view uses a different
  revenue/expense expression.
- `wallet_retention` is not part of this family and was deferred pending
  count-versus-rate semantics before being selected in
  [organic readiness and wallet retention family proposal](metric-organic-wallet-family-proposal.md)
  (percentage contract): seed 000 describes a distinct-wallet count, while seed
  006/022 and the legacy calculator describe a retention percentage with
  different windows and joins.

## Owner decisions recorded 23 Dec 2026

- **Family scope:** owner selected all four keys for implementation in a
  separate focused PR using existing `MetricUnit::Count` (code `count`, scale 0)
  for `digital_lego_usage` and `biodiversity_delta`, and existing
  `MetricUnit::Percent` (code `percent`, scale 2 half-even) for
  `attestation_coverage` and `operating_margin_pct`.
- **`digital_lego_usage`:** u64 `distinct_verified_protocol_count` pass-through
  to i64; zero allowed; overflow rejects.
- **`biodiversity_delta`:** u64 `after_species_count` and
  `baseline_species_count`; signed checked `after - baseline`; negative and
  zero allowed; overflow rejects; no Shannon value fields (report metadata
  remains source-assembly responsibility).
- **`attestation_coverage`:** u64 `published_claim_count` and
  `eligible_claim_count`; reject zero eligible or published greater than
  eligible; half-even ratio multiplied by 100 within `[0, 100]`; overflow
  rejects.
- **`operating_margin_pct`:** signed i64 `crop_noi_cents` and
  `net_crop_revenue_cents`; reject non-positive net revenue or result outside
  `[-100, 100]`; half-even ratio multiplied by 100; overflow rejects.
- **Source-record scope and gates:** formula-only caller-supplied aggregates; no
  new ICP core source records, schema changes, public service methods, import or
  reports; existing metric replay/conflict, independent human verification,
  self-verification denial, consent/public-summary publication, paging,
  cross-tenant isolation and retention gates apply unchanged. Aggregation,
  verified/published/status filters, date/period scope, attestation population
  selection, observation baseline/latest selection, evidence and report
  semantics remain source-assembly responsibilities. No legacy deletion and the
  Metrics domain is not retired.
- **Deferred keys:** `wallet_retention` is selected in
  [organic readiness and wallet retention family proposal](metric-organic-wallet-family-proposal.md)
  pending implementation; other remaining keys that still need owner metadata or
  disposition stay outside this family.
  The ten batch-sixteen currency keys are implemented separately in
  [legacy 000 currency family proposal](metric-legacy-000-currency-family-proposal.md).

## Formula implementation (23 Dec 2026)

- `kokonut-metric` closed registry adds four v1 `FormulaId`/`FORMULA_SPECS`
  entries using existing `MetricUnit::Count` (code `count`, scale 0) and
  `MetricUnit::Percent` (code `percent`, scale 2 half-even):
  `digital_lego_usage` u64 distinct verified-protocol count pass-through;
  `biodiversity_delta` signed checked after-minus-baseline difference;
  `attestation_coverage` bounded 0..100 counts ratio; `operating_margin_pct`
  signed bounded -100..100 margin ratio.
- `MetricInputPayload` adds four fixed-point aggregate inputs with
  denominator/bounds/overflow rejection, canonical JSON input keys and SHA-256
  input digests; no new public service method (226 core methods unchanged).
  Candid/meta and generated TypeScript bindings are synced.
- Python-reference differential fixture grows to 356 cases (19 batch-seventeen
  cases covering all four formulas); `cargo test --locked -p kokonut-metric`
  passes 37 unit + 1 differential test.
- Core PocketIC test
  `metric_batch_seventeen_matches_confirmed_metadata_and_public_gates` covers
  all four batch-seventeen formulas, replay/conflict, independent review,
  public gate, invalid inputs and upgrade persistence.
- Budget: manifest-equivalent `kokonut_core` Wasm is **4339.7 KiB**
  (4,443,856 bytes; **780.3 KiB** headroom under the owner-raised 5120 KiB
  budget), SHA-256
  `16fc6559d25f41ac3efb175360c34bdc97d6e888c92d1fd92a9bcf7f54709324`.
- Verification: `cargo fmt --all --check`, `cargo clippy --locked -p
  kokonut-metric --tests -- -D warnings`, `cargo clippy --locked -p
  kokonut_core --tests -- -D warnings`, `cargo test --locked -p
  kokonut-metric` (37 unit + 1 differential), `python3 -m pytest
  tests/test_icp_contract.py tests/test_icp_metric_fixtures.py
  tests/test_icp_retirement_evidence.py
  tests/test_icp_candidate_check_mapping.py -q` (27 passed), frontend
  `npm run typecheck`, `npm test` (262 passed) and `npm run build`,
  retirement evidence/fixture checks, `scripts/check-tracked-secrets.sh`,
  `git diff --check`, and full `./scripts/ci-icp-pocket-ic.sh` exit 0 (226
  core service methods, batch-seventeen metric test passed, 165 upgrade tests
  passed (3 ignored)).

## Non-claims

- This owner-selected scope record does not implement code, schema, formulas,
  Candid/bindings, import, public report, retention policy, legacy deletion or
  domain retirement.
- No formula, unit conversion, unit scale, rounding, confidence/verification
  threshold, consent, period or threshold is inferred beyond the recorded
  owner decisions.
