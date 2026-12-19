# Flow metrics family metadata (owner-confirmed OD-03)

**Status:** owner-confirmed source-derived metadata for the first OD-03 family
(`schemas/seeds/103_flow_metrics.sql`) on 16 Dec 2026 and implemented in
focused `kokonut-metric` formula-family PR. `governed_lead_time_days` and
`rework_rate_pct` are now registered v1 formulas alongside the existing
`first_time_through_yield_pct`; the remaining seeded keys still require OD-03
metadata confirmation (109 after the economic and social enhancement family
implementation on 19 Dec 2026). No domain retirement or public metric claim is made.

Source references: `schemas/seeds/103_flow_metrics.sql`,
`services/metrics/calculators/{first_time_through_yield,governed_lead_time,rework_rate}.py`,
`rust/crates/kokonut-metric/src/formula.rs`,
`docs/refactor/icp/metric-readiness-classification.md`,
`docs/refactor/icp/metric-formula-manifest.json`.

## Confirmed family metadata

| Property | `first_time_through_yield_pct` | `governed_lead_time_days` | `rework_rate_pct` |
|---|---|---|---|
| Display name | First-Time-Through Yield (%) | Governed Lead Time (days) | Rework Rate (%) |
| Formula / version | `published_without_rejection / published * 100`; v1 | `avg(draft→published elapsed seconds) / 86400`; v1 | `published_with_rejection / published * 100`; v1 |
| Unit / scale / rounding | `percent`; scale 2; half-even | `days`; scale 4; half-even | `percent`; scale 2; half-even |
| Null/empty behavior | null when `published == 0` (existing kernel) | null when no eligible published entity | null when `published == 0` |
| Period semantics | entity reached `published` within reporting period (legacy inclusive `>= period_start AND <= period_end`); entities never published excluded | entity reached `published` within reporting period using legacy reporting window; first draft start is earliest `from_status = 'draft' OR to_status = 'draft'` transition; entities never published excluded | entity reached `published` within reporting period using legacy half-open day boundary (`>= period_start`, `< period_end + 1 day`); entities never published excluded |
| Source lineage | `lifecycle_transition` | `lifecycle_transition` plus location entity tables `data_stream_post`, `ai_summary`, `impact_claim`, `report_snapshot`, `stakeholder_feedback`, `farm_activity` (legacy use-eligible rows), `harvest_event`, `agent_task` | `lifecycle_transition` plus same location entity tables as lead time |
| Inclusion / exclusion | Seed rules: published in period; never-published excluded | Seed rules: published in period; never-published excluded | Seed rules: published in period; never-published excluded |
| Validation bounds | `0 <= value <= 100` | `value >= 0` | `0 <= value <= 100` |
| Evidence | Lifecycle/entity source records bounded per metric input; source-record IDs truncated at 100 where legacy returns them | Lifecycle/entity source records; published count metadata | Lifecycle/entity source records; published/reworked counts; source-record IDs truncated at 100 |
| Consent / public gate | Existing verified + consent + non-empty public-summary gate only; draft/unverified values are not public | Same | Same |
| Human gates | Independent human verify / reject / rework; no agent verify/publish | Same | Same |
| Replay / idempotency / conflict | Existing metric receipt replay/conflict and input-digest rules | Same | Same |
| Retention / deprecation | Retain historical values; seed deprecation policy (2 version increments with 90 days notice) | Same | Same |

## Implemented flow-family contract

- `governed_lead_time_days`: v1 formula `GovernedLeadTimeDays`, `days` unit,
  scale 4 half-even, input `GovernedLeadTimeInput { published_count: u64,
  total_elapsed_seconds: u64 }`; computes
  `round_half_even(total_elapsed_seconds * 10_000 / (published_count * 86_400))`;
  returns `null` when `published_count == 0`; rejects nonzero elapsed without
  published count; value non-negative checked.
- `rework_rate_pct`: v1 formula `ReworkRatePct`, `percent` unit, scale 2
  half-even, input `ReworkRateInput { published: u64,
  published_with_rejection: u64 }`; computes
  `round_half_even(published_with_rejection * 10_000 / published)`; returns
  `null` when `published == 0`; rejects rework count above published.
- `first_time_through_yield_pct` v1 formula/tests remain unchanged.
- Canonical JSON input keys, SHA-256 input digests, source-record bounds,
  source-record determinism, replay/conflict receipts, independent
  verify/reject/rework, public verified+consent+summary gate, paging,
  cross-tenant isolation, upgrade persistence and existing period/evidence
  record shapes are preserved; `MetricInputPayload` has
  `GovernedLeadTime`/`ReworkRate` variants and `MetricUnit` adds `Days`.
- Python-reference differential fixture has 24 cases covering basic, empty
  null, zero elapsed, half-even down/up and repeating cases; Candid metadata +
  generated bindings are synced; core canister test covers replay/conflict,
  null population, independent verification and public gate for the flow keys.
- Port acceptance gates completed for this family: kernel registry/version,
  fixed-point integer schemas, unit/scale/rounding/null/validation tests,
  source differential fixtures, replay/review/public/upgrade checks, and
  manifest-equivalent wasm measurement within the unchanged 4096 KiB budget.
- Metadata for no other metric key is inferred from this family decision.

## Non-claims

No public metric claim, domain retirement, production cutover, or production
acceptance is made.
