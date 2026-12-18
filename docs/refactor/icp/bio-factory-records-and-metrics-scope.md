# Bio-factory source records and metric family scope (OD-03)

**Status:** owner-selected next OD-03 slice recorded 18 Dec 2026 — five minimal
bio-factory source records plus six `044_bio_factory_operations.sql` metric
formulas, implemented in separate focused PRs. **No source record, core schema,
formula, unit/scale change, Candid/bindings update, report, public view, import,
retention policy, legacy deletion or domain retirement is implemented by this
document.** Metrics remains evidence-collection / owner decision pending.

Source basis: `schemas/seeds/044_bio_factory_operations.sql`,
`schemas/postgres/043_bio_factory_operations.sql`,
`docs/refactor/icp/metric-formula-manifest.json`,
`docs/refactor/icp/metric-readiness-classification.md`, and
`docs/refactor/icp/retirement/metrics.md`.

## Owner decisions (18 Dec 2026)

- **Next metric family:** `044_bio_factory_operations.sql` (6 seeded keys).
- **Source records:** include all five metric-source records in scope, phased
  across focused PRs: `bio_factory_batch`, `bio_input_provenance`,
  `bio_recipe_library`, `bio_factory_distribution`,
  `bio_factory_quality_test`. Composition reference, regional availability,
  dashboards and public views are excluded.
- **Field shape:** minimal metric-supporting fields only; no free-text
  descriptions/summaries, metadata/source_raw, lab names, JSON ingredient/
  process/ratio payloads, seasonality notes or other legacy free text.
- **Lifecycle:** immutable create/get/list only; no status transition
  lifecycle, review gates, delete or update methods.
- **Authorization/behavior:** standard `ManageRegistry` writes and
  `ReadRegistry` reads, registered-agent rejection, replay/conflict, audit,
  cursor paging, cross-tenant isolation and upgrade persistence.
- **Location scope:** organization-scoped records with optional `location_id`,
  validated against the same organization when present (consistent with
  nullable legacy `location_id`).
- **Recipe source gap:** `bio_factory_batch` legacy schema has no `recipe_id`
  column even though the reuse formula references it; add optional
  `recipe_key` on the batch record validated against an existing
  same-organization `bio_recipe_library` recipe key. No other links are added.
- **LAC region:** typed `BioOriginRegion` from source `region_scope` values:
  `Caribbean`, `CentralAmerica`, `SouthAmerica`, `LatinAmericaGeneral`,
  `Mexico`, plus `Other`; only the first five count as LAC. Optional
  `origin_country` is bounded text max 100 bytes; no free-text region.
- **Recipient privacy:** distribution records store optional pseudonymous
  `recipient_ref` (opaque caller key max 120 UTF-8 bytes, never a legal name/
  contact field) plus `recipient_type` from the 8 legacy values
  (`farm_internal`, `smallholder_network`, `cooperative`, `public_agency`,
  `research`, `commercial`, `community_seedbank`, `other`).
- **Metric framework:** reuse existing metric request period
  `[period_start, period_end]` with caller-supplied aggregate inputs, bounded
  source-record refs, independent human verify/reject/rework,
  verified+consent+non-empty public-summary gate, replay/conflict, paging,
  tenant isolation, retention/lifecycle and upgrade persistence; no new
  per-formula consent/verification/retention override.
- **Open gates:** OD-01 real exports, OD-02 signed-in Orca pass, OD-04
  reporting/retention implementation and OD-10 production readiness remain
  open/deferred as recorded in the owner packet.

## Proposed minimal records

All records carry `organization_id`, a stable bounded key, optional
`location_id` (validated same-organization when present) and bounded
`evidence_refs` (max 32 refs, each 1–120 UTF-8 bytes), with server-independent
immutable fields and no extra actor/timestamp fields.

| Record | Minimal fields (besides org/key/location/evidence refs) |
|---|---|
| `BioRecipe` (`bio_recipe_library`) | key-only identity `recipe_key`; no ingredient/ratio/process free text |
| `BioFactoryBatch` (`bio_factory_batch`) | `input_kg_hundredths: u64`, `output_kg_hundredths: u64`, optional `recipe_key` referencing an existing same-organization `BioRecipe` |
| `BioInputProvenance` (`bio_input_provenance`) | `supplier_verified: bool`, optional `origin_country` max 100 bytes, optional `BioOriginRegion` (`Caribbean`/`CentralAmerica`/`SouthAmerica`/`LatinAmericaGeneral`/`Mexico`/`Other`) |
| `BioFactoryDistribution` (`bio_factory_distribution`) | optional pseudonymous `recipient_ref` max 120 bytes, required `BioRecipientType` (8 legacy values) |
| `BioFactoryQualityTest` (`bio_factory_quality_test`) | required `BioQualityTestResult` (`Pass`/`Fail`/`Marginal`/`Pending`) |

Exact method names, Candid types/bindings, stable memory IDs, validation error
bodies and paging shapes are recorded in the focused implementation PRs; no
schema is implemented here.

## Confirmed six-metric metadata

| Metric | Formula/source expression | Unit/scale/rounding | Inputs / validation |
|---|---|---|---|
| `bio_batch_yield_pct` | `(output_kg_total / input_kg_total) * 100` | percent, scale 2, half-even | `input_kg_hundredths`, `output_kg_hundredths` u64; `input > 0`; result `0–200` |
| `bio_input_provenance_rate_pct` | `verified_count / total_count * 100` | percent, scale 2, half-even | `verified_count`, `total_count` u64; `verified <= total`; `total > 0`; `0–100` |
| `bio_lac_input_share_pct` | `lac_count / total_count * 100` | percent, scale 2, half-even | `lac_count`, `total_count` u64; `lac <= total`; `total > 0`; `0–100` |
| `bio_quality_test_pass_rate_pct` | `pass_count / total_count * 100` | percent, scale 2, half-even | `pass_count`, `total_count` u64; `pass <= total`; `total > 0`; `0–100` |
| `bio_recipe_reuse_count` | `count(bio_factory_batch where recipe_id = X)` | count, scale 0, integer | `recipe_batch_count` u64 (`>= 0`); source linkage via optional batch `recipe_key` |
| `bio_distribution_recipient_count` | `count(DISTINCT recipient_name)` | count, scale 0, integer | `distinct_recipient_count` u64 (`>= 0`); counted from pseudonymous `recipient_ref` |

- Zero denominators for the four ratio formulas reject as invalid input per
  source validation tests (`input_kg_total > 0`, `total_count > 0`); no silent
  null or rounding fallback is introduced.
- Count formulas add a closed `count` metric unit/scale 0 to the metric kernel;
  no float arithmetic is used.
- Legacy source text, metadata, unselected source tables, views, dashboards,
  external methodology and reporting parity remain deferred or legacy
  reference; no value is inferred from legacy storage scale.

## Non-claims

No source record, formula, core method, Candid binding, import, public report,
production cutover, retention policy, legacy deletion or domain retirement is
implemented by this document.
