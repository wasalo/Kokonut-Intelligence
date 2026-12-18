# Living-wage benchmark core record (OD-13 T5)

**Status:** owner-selected bounded core record recorded and implemented 17 Dec
2026; True cost + controls remains evidence-collection / owner decision pending
for remaining gaps. Worker safety, LCA, GRI and materiality secondary tables, T6
reporting parity and legacy consumer cutover remain pending. No legacy table,
formula, report or export is deleted or ported by this slice.

## Owner-selected contract

Legacy `living_wage_benchmark` selected fields mapped to the bounded core
`LivingWageBenchmark` record:

| Field | Core representation | Validation / bounds |
|---|---|---|
| identity | `organization_id`, `benchmark_key`, `location_id` | stable IDs via existing core ID helper (1–120 UTF-8 bytes, trimmed) |
| `benchmark_date` | required `String` | non-empty, YYYY-MM-DD length validation consistent with existing core date helper |
| `country` | required `String` | trimmed, non-empty, max 100 UTF-8 bytes |
| `living_wage_hourly_usd` | required `i64` | positive integer USD cents; no float or conversion/rounding |
| `minimum_wage_hourly_usd` | `Option<i64>` | optional; when present positive integer USD cents |
| `source` | `Option<String>` | optional; trimmed, non-empty, max 200 UTF-8 bytes |
| `status` | `LivingWageBenchmarkStatus` | `Active` on create; explicit terminal `Active -> Superseded` via `supersede_living_wage_benchmark` |
| `created_by` / `created_at_ns` | `Principal` / `u64` | server-set caller and time |

- One active row per location is enforced by a stable active-location index;
  duplicate benchmark keys or a second active row for the same location return
  `AlreadyExists`. Superseding removes the active-location index entry while
  keeping the superseded record readable and listable, so a replacement active
  record can be created for the location.
- Methods: `create_living_wage_benchmark(input, idempotency_key)`,
  `supersede_living_wage_benchmark(organization_id, benchmark_key, reason,
  evidence_refs, idempotency_key)`, `get_living_wage_benchmark(organization_id,
  benchmark_key)` query, and `list_living_wage_benchmarks(organization_id,
  after_benchmark_key, limit)` query with bounded cursor paging and `scanned`.
- `supersede_living_wage_benchmark` requires bounded reason (1–4096 bytes) and
  bounded evidence refs (max 32 refs, each 1–120 bytes), participates in
  receipt replay/conflict canonicalization, and records audit action
  `living_wage_benchmark_superseded`; create records
  `living_wage_benchmark_created`.
- Writes require `ManageRegistry` and reject registered agents; reads require
  `ReadRegistry` and reject registered agents. Foreign organizations receive
  `NotFound`; storage maps 60/61 are appended and upgrade-persisted.

## Deferred / out of scope

- Legacy `metadata`, `source_system`, `source_id`, `source_raw`, `updated_at`
  and `updated_by`.
- Legacy advisory formula behavior: missing-benchmark `5.0` fallback,
  first-active-row (`LIMIT 1` without ordering) selection, wage-ratio/wage-score
  calculations, reporting/analytics/views/export parity and consumer cutover.
- Worker safety, LCA, GRI and materiality tables; no credit, payment, chain call,
  binary media, public projection or legacy deletion.
