# Flow metrics family metadata (owner-confirmed OD-03)

**Status:** owner-confirmed source-derived metadata for the first OD-03 family
(`schemas/seeds/103_flow_metrics.sql`) on 16 Dec 2026. **No new formula is
implemented by this document.** `governed_lead_time_days` and `rework_rate_pct`
are ready for a focused formula-family PR; `first_time_through_yield_pct`
remains the existing implemented v1 formula. The other 134 seeded keys still
require OD-03 metadata confirmation.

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

## Port acceptance gates for the flow-family PR

- Add `governed_lead_time_days` and `rework_rate_pct` to
  `rust/crates/kokonut-metric` with exact fixed-point/integer input schemas and
  version 1 specs; keep `first_time_through_yield_pct` behavior/tests intact.
- Preserve per-key unit, scale, half-even rounding, null behavior, validation
  bounds, period boundary, source-record/digest determinism, replay/conflict,
  independent review/reject/rework, public gate, and upgrade persistence.
- Add focused Python/Rust differential fixtures against the legacy calculators
  and measure the unchanged 4096 KiB per-canister artifact budget.
- Do not infer metadata for any other metric key from this family decision.

## Non-claims

No new formula is ported here; no public metric claim, domain retirement,
production cutover, or production acceptance is made.
