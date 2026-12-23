# Legacy 000 non-currency metric family scope proposal (OD-03)

**Status:** owner-selected documentation-only scope record (23 Dec 2026);
**four legacy `000_metric_definitions.sql` non-currency keys
(`digital_lego_usage`, `biodiversity_delta`, `attestation_coverage`,
`operating_margin_pct`) are selected with metadata confirmed, no formula is
implemented yet, `wallet_retention` remains deferred among the 13 other keys
that still need metadata confirmation or disposition, and the Metrics domain
remains evidence-collection / owner decision pending.** This document records
source facts and confirmed owner decisions for the selected keys.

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
- `wallet_retention` is not part of this family and remains deferred pending
  count-versus-rate semantics: seed 000 describes a distinct-wallet count,
  while seed 006/022 and the legacy calculator describe a retention percentage
  with different windows and joins.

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
- **Deferred keys:** `wallet_retention` stays deferred pending count-versus-rate
  semantics among the 13 remaining keys that still need owner metadata or
  disposition.
  The ten batch-sixteen currency keys are implemented separately in
  [legacy 000 currency family proposal](metric-legacy-000-currency-family-proposal.md).

## Non-claims

- This owner-selected scope record does not implement code, schema, formulas,
  Candid/bindings, import, public report, retention policy, legacy deletion or
  domain retirement.
- No formula, unit conversion, unit scale, rounding, confidence/verification
  threshold, consent, period or threshold is inferred beyond the recorded
  owner decisions.
