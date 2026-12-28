# Domain retirement evidence: Traceability

## Status

- Status: evidence-collection
- Owner decision: pending
- Last evidence head: pending

**Owner update (23 Dec 2026, Phase 8 Wave 2):** owner selected R3 bounded
quality measurements in [traceability-quality-fields.md](../traceability-quality-fields.md),
R4 bounded non-chain certificate metadata in
[traceability-certificate-fields.md](../traceability-certificate-fields.md) and R5
provenance mapping + location_name in
[traceability-provenance-fields.md](../traceability-provenance-fields.md), all
implemented 23 Dec 2026; owner deferred R7 reporting/consumer
scope in
[traceability-secondary-consumer-disposition.md](../traceability-secondary-consumer-disposition.md).
**Owner update (27 Dec 2026, Phase 9):** bounded R1b batch origin/GPS/farm/
source/updated_by fields and R2b custody received instant/temperature/GPS/
actor/sequence/source fields implemented in core per
[traceability R1b/R2b fields](../traceability-r1b-r2b-fields.md); metadata
remains deferred and R6b remaining status lifecycles follow separately.
**Owner update (27 Dec 2026, Phase 9 R6b):** custody/quality/certificate/
provenance status lifecycles implemented in core with closed serde-default
enums, owner-only transition methods and append-only typed status events per
[R6b status lifecycles](../traceability-r6b-status-lifecycles.md); no automatic
expiry, new review gate or metadata added. Traceability remains
evidence-collection / owner decision pending.
**Owner update (28 Dec 2026, Phase 9 reporting):** owner confirmed the bounded
Private-only metadata-only Traceability batch/certificate summary scope and it
was implemented per [scope packet](../reporting-scope-traceability-summary.md)
and [implementation evidence](../traceability-summary-reporting.md) (existing
core batches + certificate event details only, required location, strict
Gregorian validation of date bounds and all emitted stored dates, per-family
512-record scans, current certificate lifecycle status, no certificate
generation/aggregation/formula/chain port; 262 core / 20 analytics methods,
owner-approved 8192 KiB core budget). Legacy traceability views, reports,
certificates and chain/shipment consumers remain reference and G3/G4/G5 remain
open; Traceability remains evidence-collection / owner decision pending.

## Scope and source lineage

- Domain: Traceability
- Legacy source: `schemas/postgres/143_traceability.sql` (`certification_type`,
  `quality_grade`, `produce_batch`, `chain_of_custody`, `quality_inspection`,
  `certification_verify`, `provenance_event` tables), related traceability
  migrations/constraints; `services/gateway/traceability.py`,
  `traceability_models.py`, `traceability_routes.py`;
  `services/analytics/traceability.py`, `services/analytics/cli_traceability.py`;
  `services/workflow_specs/traceability_batch.py`;
  `services/certificates/*`; `services/export/*`, `extensions/kokonut-hooks/src/*`,
  `dashboards/directus/*`, `dashboards/metabase/*` traceability joins;
  `docs/openapi.yaml`, `docs/data-dictionary.md`;
  `docs/refactor/icp/phase-6-plan.md`; candidate tests
  `tests/test_gateway_traceability*.py`, `tests/test_traceability.py`,
  `tests/test_cli_traceability_scope.py`, `tests/test_operator_console_traceability.py`,
  `tests/test_certificates_cli_location_preflight.py`.
- ICP source: `kokonut_core` stable IDs **51** traceability batches and **52**
  traceability events; `create_batch`, `get_batch`, `list_batches`,
  `transfer_custody`, `record_quality`, `record_certificate`, `record_shipment`,
  `add_provenance_link`, `list_traceability_events`; pure
  `rust/crates/kokonut-farm`; Control Plane `/ops/farm-operations`
  traceability panels (`FarmOperationsScreen.tsx`, `farmOperationsData.ts`);
  tests `rust/canisters/kokonut-core/tests/traceability.rs` and frontend tests.
- Source lineage: synthetic fixture only
  (`tests/fixtures/icp-retirement/adelphi/traceability.json`); real legacy
  source version/checksum/row count and mapping require separate owner input.

## Parity matrix

| Property | Status | Evidence | Gap |
|---|---|---|---|
| Field and record shape | partial | Core `Batch`, `Custody`, `Quality`, `Certificate`, `Shipment`, `ProvenanceLink`, and `TraceabilityEvent` records cover batch key/name/location/plot/crop cycle/harvest reference/quantity/unit/harvest date/source, owner-selected R1 optional batch fields (`crop_name` max 200 bytes, `variety` max 200 bytes, `organic` optional bool, `expiry_date` YYYY-MM-DD, `notes` max 4096 bytes), Phase 9 R1b batch `origin_point` GeoPoint / `origin_farm_name` max 250 / separate `source_system` max 100 and `source_id` max 255 / server-recorded `updated_by`, R2 optional custody fields (`transfer_method` max 100 bytes, `vehicle_id` max 100 bytes, `notes` max 4096 bytes), Phase 9 R2b custody `received_at_ns`, `temperature_at_transfer_c_scaled` 0..=99,999, `gps_point` GeoPoint, four actor name/type fields (250/100), `sequence_num`, separate `source_system`/`source_id` and rejection reason mapped to existing `reason`; events cover custody/quality/certificate/shipment/provenance with evidence refs; `traceability.rs`; field crosswalk in `tests/fixtures/icp/traceability_crosswalk.json` | G1: R1/R1b batch fields and R2/R2b custody fields implemented; legacy batch grade, metadata, updated_at, custody transfer_date/status/metadata, quality score/metrics/corrective action, certificate scope/verification/chain/document fields, provenance actor/GPS/data/chain/status fields remain crosswalked field by field; remaining dispositions require owner decision OD-14 |
| Lifecycle transitions | partial | Core batch lifecycle implemented: closed `BatchStatus` on `Batch` (default Active), owner-only `transition_batch_status` with exact linear transitions/terminal states, required reason/evidence, append-only `BatchStatus` `TraceabilityEvent` detail and replay/conflict/upgrade tests; Phase 9 R6b implements closed serde-default `CustodyStatus`/`QualityStatus`/`CertificateStatus`/`ProvenanceStatus` on details, owner-only `transition_*_status` methods with exact tables/terminal states, mandatory reason/evidence and append-only typed status events (`*StatusDetail` with record key/from/to), internal lifecycle state map with upgrade persistence; tests cover all lifecycles, invalid/terminal transitions, replay/conflict, owner-only/cross-tenant denial, paging, upgrade | G2: batch and custody/quality/certificate/provenance status lifecycles closed for R6/R6b; legacy review/verification workflow gates/separation, automatic certificate expiry, metadata and consumer transitions remain deferred under OD-14 |
| Permissions and human gates | partial | Core write methods use organization farm management access (`farm_manage_access`), registered agents rejected, reads use registry authorization; tests cover cross-tenant denial with positive controls | G3: legacy Gateway route scopes/operator roles and workflow transitions need mapping to ICP owner/member capabilities and consumer cutover |
| Evidence and consent | partial | Core stores bounded evidence references and bounded R1 batch notes (no binary media, URLs, or chain secrets in canister); tests cover evidence refs, metadata bounds and cross-tenant isolation | G1/G2: legacy evidence URLs/hashes, document URL, GPS/chain metadata and remaining fields require explicit owner/domain disposition; no private evidence leakage is claimed beyond current bounded references |
| No private leakage | covered | Core traceability records have no public projection and protected reads are tenant-scoped; tests cover cross-tenant denial; no private evidence/binary media is exposed in test responses | — |
| Replay, idempotency, conflict | covered | Core create/event receipt replay/conflict tests; synthetic import drill covers deterministic dry-run replay and changed-payload replay-key change | — |
| Paging and bounded queries | covered | `list_batches` / `list_traceability_events` cursor/limit tests cover bounded paging and unique traversal | — |
| Audit and cross-tenant denial | covered | Core audit actions and cross-tenant/outsider denial paired with positive owner/member reads in `traceability.rs` | — |
| Source lineage and reporting/export | partial | Core source record/version on batches; synthetic import fixture/drill; crosswalk records legacy views/reference tables; Phase 9 owner-confirmed Private-only metadata-only Traceability batch/certificate summary slice implemented ([evidence](../traceability-summary-reporting.md)) | G4: bounded batch/certificate summary does not map legacy analytics traceability, export/report, certificate generation, food-safety/reference tables or chain/shipment consumers; remaining reporting/export/certificate/chain scope remains open under OD-14/OD-04 |
| Upgrade, recovery, and budget | covered | `traceability.rs` upgrade persistence including R3 quality measurements, R4 certificate fields, R5 provenance location_name, R1b/R2b batch/custody fields and R6b status lifecycle state/events; owner-approved 8192 KiB core budget; reviewed-head CI manifest at #511 (`60a337f6`, run `52389114577`) core 5,270,612 bytes / 5147.1 KiB (3044.9 KiB headroom; 264 methods), Forms 26 / 885.2 KiB, provider 15 / 761.7 KiB, analytics 27 / 1096.1 KiB; production restore/canary remain owner-gated | — |
| Browser/user workflow | partial | `/ops/farm-operations` renders traceability batches/events; `FarmOperationsScreen.test.tsx` covers rendered states | G5: signed-in Orca browser pass and traceability workflow capture remain open |

## Consumer inventory

| Consumer | Current dependency | ICP target | Cutover action | Rollback path |
|---|---|---|---|---|
| Gateway traceability routes (`services/gateway/traceability_routes.py`, `traceability.py`, `traceability_models.py`) | PostgreSQL traceability tables and operator route scopes | `kokonut_core` batch/traceability event methods | migrate | Keep legacy routes and database checkpoint until owner rollback window closes |
| Workflow spec (`services/workflow_specs/traceability_batch.py`) | Legacy traceability batch workflow transitions | Core traceability events and future review lifecycle | migrate | Retain workflow spec until lifecycle gap G2 closes |
| Analytics traceability (`services/analytics/traceability.py`, `cli_traceability.py`) | PostgreSQL traceability joins and CLI reads | `kokonut_analytics` projections and owner reporting | migrate | Preserve legacy analytics reads until reporting parity |
| Certificate generation (`services/certificates/*`) | Legacy certificate templates and records | Core certificate records and future certificate/attestation reporting | owner decision | Retain certificate service until owner attestation/reporting scope is decided |
| Directus hooks/dashboards (`extensions/kokonut-hooks/src/*`, `dashboards/directus/*`) | Directus traceability/inventory hooks and views | Core writes, audit, and control-plane views | owner decision | Directus optional compatibility; retain reference |
| Metabase dashboards (`dashboards/metabase/*traceability*` joins) | PostgreSQL traceability joins | `/ops/analytics`/export manifests | owner decision | Retain reference until reporting parity |
| Export services (`services/export/*`) | CSV/report exports of traceability records | ICP import dry-run/reconciliation and analytics export manifests | migrate | Keep legacy export until G4 closes |
| Candidate tests/scripts (`tests/test_gateway_traceability*.py`, `tests/test_traceability.py`, `tests/test_cli_traceability_scope.py`, `tests/test_operator_console_traceability.py`) | PostgreSQL/Gateway/operator acceptance checks | Rust/PocketIC `traceability.rs` and synthetic retirement drill | retain as reference | Do not delete until the 30-check mapping PR records disposition |

## Synthetic Adelphi import evidence

- Fixture path: `tests/fixtures/icp-retirement/adelphi/traceability.json`
- Synthetic source id: `synthetic-adelphi-traceability`
- Synthetic source version: `1`
- Synthetic checksum: `6b60b6866f37b6662e5461e578a56bc07104054e3f015af8a263190009e36069`
- Row count: `2`
- Dry-run: `2 accepted, 0 rejected, 0 conflicts; deterministic replay equal`
- Rejects/conflicts: `missing mapping: 1 rejected / 1 accepted; existing target: 1 conflict / 1 accepted; apply-time target conflict rejected atomically`
- Independent approval: `requester self-approval rejected; independent synthetic-reviewer approval accepted`
- Apply/reconciliation: `2 applied; reconciles=true; duplicate plan apply rejected`
- Rollback/tombstone: `original reviewer rollback: 2 rolled back, 2 tombstones; requester and double rollback rejected`
- Replay/conflict: `changed payload under the same plan key changes replay key; baseline replay deterministic; core receipt replay/conflict tests cover canister idempotency`
- No-duplicate proof: `ImportStore duplicate plan apply and apply-time target conflict rejected; no partial records or execution`

## Rollback proof

Disposable synthetic drill proves approved apply, target conflict rejection,
requester rollback refusal, independent reviewer rollback with two tombstones,
and double-rollback refusal using `ImportStore`. Core `traceability.rs` proves
append-only event replay/conflict, custody quantity bounds, paging, isolation,
and upgrade persistence. This is not production rollback evidence; owner
backup/restore and rollback window remain prerequisites for cutover.

## Gap register

| Gap | Blocking | Status | Link or owner decision |
|---|---|---|---|
| G1: Legacy batch/custody/quality/certificate/provenance fields (origin/GPS, actor metadata, scores, scope, chain/document fields, notes, source raw, metadata) not mapped to core records | yes | partially-decided | R1 bounded batch fields (`crop_name`, `variety`, `organic`, `expiry_date`, `notes`) implemented per [traceability-batch-fields.md](../traceability-batch-fields.md); R1b optional `origin_point`, `origin_farm_name`, separate `source_system`/`source_id` and server-recorded `updated_by` implemented 27 Dec 2026 per [R1b/R2b fields](../traceability-r1b-r2b-fields.md); R2 bounded custody text fields (`transfer_method`, `vehicle_id`, `notes`) implemented per [traceability-custody-fields.md](../traceability-custody-fields.md); R2b optional `received_at_ns`, `temperature_at_transfer_c_scaled` 0..=99,999, `gps_point`, actor name/type fields, `sequence_num`, source lineage and rejection-reason mapping implemented 27 Dec 2026 per [R1b/R2b fields](../traceability-r1b-r2b-fields.md); `metadata`/`source_raw`, batch grade/updated_at and custody transfer_date remain legacy reference/deferred; R3 quality, R4 certificate and R5 provenance bounded contracts implemented 23 Dec 2026 per [R3 quality fields](../traceability-quality-fields.md), [R4 certificate fields](../traceability-certificate-fields.md) and [R5 provenance fields](../traceability-provenance-fields.md) |
| G2: Legacy traceability status lifecycles and review/verification transitions not represented in core append-only records | yes | partially-decided | R6 batch lifecycle implemented per owner contract (`BatchStatus` + `BatchStatus` events, owner writer, exact transitions/terminal states); Phase 9 R6b custody/quality/certificate/provenance status lifecycles implemented per owner-confirmed transition tables in [R6b status lifecycles](../traceability-r6b-status-lifecycles.md) with owner-only transition methods and append-only typed status events; automatic certificate expiry, legacy review/verification workflow gates/separation and metadata remain deferred under OD-14 |
| G3: Legacy Gateway route scopes/operator roles and workflow transitions need consumer/capability cutover mapping | yes | open | Pending consumer cutover mapping (OD-14 includes consumer/permissions scope) |
| G4: Reporting/export/certificate/analytics/chain consumer parity not mapped to ICP evidence | yes | open | Crosswalk records views/secondary tables; reporting/export/certificate/chain consumer scope owner decision OD-14; OD-04 minimal batch posture 19 Dec 2026: mapping docs only; legacy reports/exports/dashboards reference; ClickHouse TTL pruning disabled; metadata-only export manifests; no binary/R2/object writes; no retention/legal-hold threshold approved; no reporting parity/cutover. See [reporting-consumer-mapping-traceability.md](../reporting-consumer-mapping-traceability.md), [reporting-export-retention-disposition.md](../reporting-export-retention-disposition.md), and [owner-decision-packet.md](../owner-decision-packet.md) OD-04; OD-14 R7 reporting/consumer scope deferred 23 Dec 2026 in [R7 disposition](../traceability-secondary-consumer-disposition.md) with legacy assets reference-only and existing role capability mapping retained; Phase 9 owner-confirmed bounded Private-only metadata-only Traceability batch/certificate summary slice implemented 28 Dec 2026 per [scope](../reporting-scope-traceability-summary.md) and [evidence](../traceability-summary-reporting.md) (requester/batch/certificate rules, strict date validation, canonical digests, metadata-only snapshot/export rules, no artifact/R2); legacy reports/exports/certificates/chain consumers remain reference; open owner inputs: reporting-reader/consent/privacy mapping, retention/legal-hold policy, and remaining traceability view/report/certificate/chain consumer/projection/digest mapping remain pending |
| G5: Signed-in Orca browser pass and traceability workflow capture remain open | yes | open | Owner browser pass / explicit acceptance of gate open; OD-02 explicit batch deferral 19 Dec 2026; signed-in Orca gate stays open; no browser acceptance claim; human passkey/biometric pass open. See [owner-decision-packet.md](../owner-decision-packet.md) OD-02 and [browser-acceptance-runbook.md](../browser-acceptance-runbook.md) |

## Evidence

- Commands: `python3 -m pytest tests/test_icp_traceability_crosswalk.py -q`;
  `cargo test --locked -p kokonut-core --test traceability` (includes R1b/R2b, R3 quality, R4 certificate, R5 provenance and R6b status lifecycle PocketIC tests);
  `cargo test --locked -p kokonut-import --test retirement_fixtures`;
  `python3 scripts/check_icp_retirement_evidence.py --require-all`;
  `python3 scripts/icp_retirement_fixtures.py --check`; frontend
  `cd apps/frontend && npm test` and typecheck/lint/build.
- Crosswalk fixture: `tests/fixtures/icp/traceability_crosswalk.json`
  accounts for every produce_batch/chain_of_custody/quality_inspection/
  certification_verify/provenance_event column and core Batch/Custody/Quality/
  Certificate/ProvenanceLink field, secondary certification_type/quality_grade/
  food_safety_record tables, views, status vocabularies and boundary notes;
  owner decision OD-14.
- Artifact budget (current reviewed-head reference): owner-approved 8192 KiB
  core budget; reviewed-head CI manifest at #511 (`60a337f6`, run
  `52389114577`) is **5,270,612 bytes / 5147.1 KiB** (**3044.9 KiB headroom;
  264 core methods**), Forms 906,437 / 885.2 KiB (26), provider 779,982 /
  761.7 KiB (15), analytics 1,122,370 / 1096.1 KiB (27); production
  restore/canary remain owner-gated.
- Browser/role evidence: rendered traceability states in
  `FarmOperationsScreen.test.tsx`; no signed-in Orca capture yet (G5).
- Candid/bindings reproduction: `python3 scripts/check_icp_contract.py`
  (264 core methods at the #511 reviewed head) and `npm run generate:icp-bindings` diff gate; R6b adds
  the four status enums/details and `transition_*_status` methods; R1b adds
  `origin_point`/`origin_farm_name`/`source_system`/`source_id`/`updated_by` to
  `Batch`, and R2b adds `CustodyDetailsInput` plus the bounded fields to
  `Custody`/`transfer_custody`; R6 added
  `BatchStatus`/`BatchStatusDetail`, status field/vocabularies and
  `transition_batch_status`; R1 adds optional `crop_name`, `variety`,
  `organic`, `expiry_date`, `notes` to `BatchInput`/`Batch`; R2 adds optional
  `transfer_method`, `vehicle_id`, `notes` to `Custody`/`transfer_custody`;
  R3 adds `QualityMeasurementsInput` and the bounded optional quality fields to
  `Quality`/`record_quality`; R4 adds optional `scope`/`scope_areas`/`notes` to
  `Certificate`/`record_certificate`; R5 adds optional `location_name` to
  `ProvenanceLink`/`add_provenance_link`, with regenerated bindings.
- Historical slice gate (earlier head): `./scripts/ci-icp-pocket-ic.sh` exit 0
  with all eight manifest/contract artifacts valid, **230 core service methods
  at that head**, all four traceability
  PocketIC tests passed and **169 upgrade tests passed (3 ignored)**.

- Phase 9 preparation refresh (28 Dec 2026): evidence baseline refreshed at
  `develop` `898d5b724b517750b9ff4fca73c748ea3be58960` (#512; source tree
  unchanged from #511 merge `271a6630`); reviewed-head CI manifest at #511
  (`60a337f6`, run `52389114577`) is core 5,270,612 bytes / 5147.1 KiB
  (3044.9 KiB headroom under the owner-approved 8192 KiB budget; 264 methods),
  Forms 906,437 / 885.2 KiB (26), provider 779,982 / 761.7 KiB (15), analytics
  1,122,370 / 1096.1 KiB (27); [synthetic import rehearsal](../phase-9-synthetic-import-rehearsal.md)
  revalidated all ten synthetic fixtures and the `kokonut-import` drill at
  this head; [owner input manifest](../phase-9-owner-input-manifest.md) keeps
  this domain's real-source inputs `PENDING — owner input`. No real source/
  import, production or retirement claim.

## Owner decision

Preparation refresh (28 Dec 2026): this per-domain decision packet links the
current-head rehearsal and PENDING owner inputs above; all recorded owner
scope inputs and open gates remain unchanged, and the owner decision remains
pending and owner-only.

Recorded owner scope input (16 Dec 2026):
- OD-14 R6 contract recorded and implemented 17 Dec 2026: append-only linear
  owner lifecycle (BatchStatus + BatchStatus TraceabilityEvent detail, exact
  transitions and terminal states, owner ManageRegistry writer only, reason
  required, no extra independent reviewer gate) in
  [traceability-batch-lifecycle.md](../traceability-batch-lifecycle.md); R1–R5
  fields and R7 secondary/consumer/reporting scope remain deferred/pending.
- OD-14 R1 bounded batch fields selected and implemented 17 Dec 2026:
  optional `crop_name`, `variety`, `organic`, `expiry_date`, `notes` with
  explicit bounds in [traceability-batch-fields.md](../traceability-batch-fields.md);
  GPS, source lineage, updated_at/updated_by, metadata remain deferred.
- OD-14 R2 bounded custody fields selected and implemented 17 Dec 2026:
  optional `transfer_method` (max 100 bytes), `vehicle_id` (max 100 bytes),
  `notes` (max 4096 bytes) in
  [traceability-custody-fields.md](../traceability-custody-fields.md); GPS,
  temperature, dates, actor names/types, sequence, status, source lineage and
  metadata remain deferred.
- OD-14 R3 bounded quality measurement fields selected and implemented 23 Dec
  2026 in [traceability-quality-fields.md](../traceability-quality-fields.md):
  optional inspector_name/org, score_scaled, five NUMERIC(5,2) scaled
  measurements, temperature_c_scaled, defect_count, defect_notes,
  corrective_action and notes on `QualityMeasurementsInput`/`Quality` via
  `record_quality`; status lifecycle/metadata deferred.
- OD-14 R4 bounded non-chain certificate metadata selected and implemented 23
  Dec 2026 in [traceability-certificate-fields.md](../traceability-certificate-fields.md):
  optional scope, scope_areas and notes on `Certificate`/`record_certificate`;
  document_url maps to evidence_refs; chain fields, verification
  actor/timestamp and status lifecycle deferred.
- OD-14 R5 provenance mapping + optional location_name selected and implemented
  23 Dec 2026 in [traceability-provenance-fields.md](../traceability-provenance-fields.md):
  event_type→relationship, description→reason, evidence_urls→evidence_refs,
  actor/event_time envelope, optional location_name max 250 bytes on
  `ProvenanceLink`/`add_provenance_link`; immutable/GPS/data/actor/chain/status
  deferred.
- OD-14 R7 secondary records and reporting/consumer scope deferred 23 Dec 2026
  in [traceability-secondary-consumer-disposition.md](../traceability-secondary-consumer-disposition.md):
  legacy reference-only; no new core schema/view/consumer cutover/reporting
  parity; existing role capability mapping retained.

Recorded batch dispositions (owner decision remains pending; gap statuses/blocking unchanged):
- OD-01: OD-01 synthetic-only batch disposition; real exports/checksums/mappings/dry-run/apply/reconciliation/rollback remain owner-gated/private ([owner-decision-packet.md](../owner-decision-packet.md) OD-01).
- OD-02: OD-02 explicit batch deferral 19 Dec 2026; signed-in Orca gate stays open; no browser acceptance claim; human passkey/biometric pass open. See [owner-decision-packet.md](../owner-decision-packet.md) OD-02, [browser-acceptance-runbook.md](../browser-acceptance-runbook.md)).
- OD-04: OD-04 minimal batch posture 19 Dec 2026: mapping docs only; legacy reports/exports/dashboards reference; ClickHouse TTL pruning disabled; metadata-only export manifests; no binary/R2/object writes; no retention/legal-hold threshold approved; no reporting parity/cutover. See [reporting-consumer-mapping-traceability.md](../reporting-consumer-mapping-traceability.md), [reporting-export-retention-disposition.md](../reporting-export-retention-disposition.md), [owner-decision-packet.md](../owner-decision-packet.md) OD-04). OD-14 reporting/export/certificate/analytics/chain consumer scope remains owner decision; open owner inputs: reporting-reader/consent/privacy mapping, retention/legal-hold policy, and selected traceability view/report/certificate/chain consumer/projection/digest mapping remain pending.

<pending: proceed / repeat-evidence / defer / stop — owner only>
