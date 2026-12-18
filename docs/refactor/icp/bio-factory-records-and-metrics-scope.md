# Bio-factory source records and metric family scope (OD-03)

**Status:** owner-selected next OD-03 slice recorded 18 Dec 2026 — five minimal
bio-factory source records plus six `044_bio_factory_operations.sql` metric
formulas, implemented in separate focused PRs. **All five source records
implemented 18 Dec 2026:** phase 1 (`BioRecipe`, `BioFactoryBatch`,
`BioInputProvenance`, maps 69–71) and phase 2 (`BioFactoryDistribution`,
`BioFactoryQualityTest`, maps 72–73), create/get/list only. **All six metric
formula ports implemented 18 Dec 2026** in `kokonut-metric` and `kokonut_core`
with the confirmed metadata, Candid/bindings, differential fixtures and core
tests; no report, public view, import, retention policy, legacy deletion or
domain retirement is implemented; Metrics remains evidence-collection / owner
decision pending.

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
schema for phase 2 records or formulas is implemented here.

### Phase 1 implementation (18 Dec 2026)

- `BioRecipe`: `create_bio_recipe`, `get_bio_recipe`, `list_bio_recipes`
  (map 69 `BIO_RECIPES`); immutable `recipe_key` identity, optional same-org
  `location_id`, bounded `evidence_refs`.
- `BioFactoryBatch`: `create_bio_factory_batch`, `get_bio_factory_batch`,
  `list_bio_factory_batches` (map 70 `BIO_FACTORY_BATCHES`); `u64`
  `input_kg_hundredths`/`output_kg_hundredths`, optional `recipe_key` validated
  against an existing same-org recipe, optional same-org location.
- `BioInputProvenance`: `create_bio_input_provenance`,
  `get_bio_input_provenance`, `list_bio_input_provenance` (map 71
  `BIO_INPUT_PROVENANCE`); `supplier_verified`, optional `origin_country`
  max 100 bytes, optional `BioOriginRegion`.
- All three use `ManageRegistry` writes/`ReadRegistry` reads, reject
  registered agents, expose no update/delete/status lifecycle, implement
  receipt replay/conflict, audit (`bio_recipe_created`,
  `bio_factory_batch_created`, `bio_input_provenance_created`), cursor paging,
  cross-tenant isolation and upgrade persistence.
- Evidence: `./scripts/ci-icp-pocket-ic.sh` exit 0 with all eight manifest/
  contract artifacts valid, **212 core service methods**, full Rust/PocketIC
  suite including two `bio_factory_records.rs` tests and 143 upgrade tests
  (3 ignored); phase 1 manifest-equivalent `kokonut_core` **4011.4 KiB**
  (< 4096 KiB; **84.6 KiB** headroom), SHA-256
  `353d4ca524d183f13588e4bbc43f09bade527fb0df52f0e7411c153866d7a439`.

### Phase 2 implementation (18 Dec 2026)

- `BioFactoryDistribution` (`create_bio_factory_distribution`,
  `get_bio_factory_distribution`, `list_bio_factory_distributions`, map 72):
  optional pseudonymous `recipient_ref` max 120 bytes, required
  `BioRecipientType` from source values (`FarmInternal`,
  `SmallholderNetwork`, `Cooperative`, `PublicAgency`, `Research`,
  `Commercial`, `CommunitySeedbank`, `Other`), optional same-org location,
  bounded `evidence_refs`.
- `BioFactoryQualityTest` (`create_bio_factory_quality_test`,
  `get_bio_factory_quality_test`, `list_bio_factory_quality_tests`, map 73):
  required `BioQualityTestResult` (`Pass`/`Fail`/`Marginal`/`Pending`),
  optional same-org location, bounded `evidence_refs`.
- Same immutable create/get/list authorization, replay/conflict, audit
  (`bio_factory_distribution_created`, `bio_factory_quality_test_created`),
  cursor paging, cross-tenant isolation and upgrade persistence as phase 1.
- Evidence: full `./scripts/ci-icp-pocket-ic.sh` exit 0 with all eight
  manifest/contract artifacts valid, **218 core service methods**, full
  Rust/PocketIC suite including two `bio_factory_records.rs` and two
  `bio_factory_records_phase2.rs` tests and 143 upgrade tests (3 ignored);
  manifest-equivalent `kokonut_core` **4087.0 KiB** (< 4096 KiB; **9.0 KiB**
  headroom), SHA-256
  `81f49b66ed9a397d12b60d7242499286f1880f7337faad51f7ac80f037047737`; frontend
  typecheck + 247 tests and Python 25 tests passed. The six formula ports were
  subsequently implemented within the unchanged 4096 KiB budget (see
  [Metric formula implementation](#metric-formula-implementation-18-dec-2026)).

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

## Metric formula implementation (18 Dec 2026)

- `kokonut-metric` closed registry adds `MetricUnit::Count` (integer count,
  scale 0) and six v1 `FormulaId`/`FORMULA_SPECS` entries: `BioBatchYieldPct`
  (`bio_batch_yield_pct`, `percent` scale 2 half-even),
  `BioInputProvenanceRatePct` (`bio_input_provenance_rate_pct`, `percent`
  scale 2 half-even), `BioLacInputSharePct` (`bio_lac_input_share_pct`,
  `percent` scale 2 half-even), `BioQualityTestPassRatePct`
  (`bio_quality_test_pass_rate_pct`, `percent` scale 2 half-even),
  `BioRecipeReuseCount` (`bio_recipe_reuse_count`, `count` scale 0) and
  `BioDistributionRecipientCount` (`bio_distribution_recipient_count`,
  `count` scale 0).
- `MetricInputPayload` adds `BioBatchYield(BioBatchYieldInput {
  input_kg_hundredths, output_kg_hundredths })`,
  `BioInputProvenanceRate(BioInputProvenanceRateInput { verified_count,
  total_count })`, `BioLacInputShare(BioLacInputShareInput { lac_count,
  total_count })`, `BioQualityTestPassRate(BioQualityTestPassRateInput {
  pass_count, total_count })`,
  `BioRecipeReuseCount(BioRecipeReuseCountInput { recipe_batch_count })` and
  `BioDistributionRecipientCount(BioDistributionRecipientCountInput {
  distinct_recipient_count })`; canonical JSON input keys/digests,
  zero-denominator rejection as `InvalidInput`, bounds (yield `0–200`, ratios
  `0–100`, counts `u64` with `i64` overflow rejection) and half-even rounding
  reuse the shared metric helpers.
- Candid (`kokonut_core.did`, `kokonut_core.meta.did`), generated TypeScript
  bindings and `icp-client` type exports are synced; no public method is added
  (218 core methods unchanged).
- Python-reference differential fixture grows to 36 cases (12 bio-factory
  cases covering basic, half-even down/up, repeating and zero/count cases);
  `cargo test --locked -p kokonut-metric` passes 16 unit + 1 differential test
  and `python3 -m pytest tests/test_icp_metric_fixtures.py -q` passes.
- Core PocketIC test
  `bio_factory_metrics_match_confirmed_metadata_and_public_gates` covers all
  six formulas, units/scales, replay/conflict, invalid zero denominator
  rejection, self-verification denial, independent human verification, public
  verified+consent+summary gate, count unit conversion and upgrade persistence
  (`list_metric_values` returns six values).
- Budget: `kokonut-storage` decode path is refactored to decode through a
  `ciborium::Value` intermediate (`decode_payload`/`value_into`) without
  changing serialized bytes, keeping the manifest-equivalent `kokonut_core`
  Wasm at **3608.3 KiB** (3,694,941 bytes; **487.7 KiB** headroom under the
  unchanged 4096 KiB budget), SHA-256
  `b651838a9885f55824650804b52535dce47b5443b0eea98a592884f7fe6f4c05`.
- Verification: `cargo fmt --all --check`,
  `cargo clippy --locked -p kokonut_core --tests -- -D warnings`,
  `cargo test --locked -p kokonut-metric` (16 unit + 1 differential),
  `python3 -m pytest tests/test_icp_metric_fixtures.py
  tests/test_icp_contract.py tests/test_icp_retirement_evidence.py
  tests/test_icp_candidate_check_mapping.py -q` (27 passed), frontend
  `npm run typecheck` and `npm test` (247 passed), `git diff --check`,
  `scripts/check-tracked-secrets.sh`, and full `./scripts/ci-icp-pocket-ic.sh`
  exit 0 with all eight manifest/contract artifacts valid, **218 core service
  methods**, and the full Rust/PocketIC suite including
  `bio_factory_metrics_match_confirmed_metadata_and_public_gates` and **144
  upgrade tests passed (3 ignored)**.

## Non-claims

No import, public report, production cutover, retention policy, legacy
deletion or domain retirement is implemented by these slices; no metadata
outside the six confirmed formulas is inferred.
