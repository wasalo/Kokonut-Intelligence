# Domain retirement evidence: 8 Forms of Capital

## Status

- Status: evidence-collection
- Owner decision: pending
- Last evidence head: pending

**Owner update (28 Dec 2026, Phase 9 reporting):** owner confirmed the bounded
Private-only metadata-only Forms capital summary scope and it was implemented
per [scope packet](../reporting-scope-forms-capital-summary.md) and
[implementation evidence](../forms-capital-summary-reporting.md) (existing
Forms valuations Verified/Published only plus all capacity-assessment,
diversion-observation and capture-risk records at required location, per-family
512-record snapshot, canonical digests, no legacy formula/threshold/composite
report/aggregation/credit port; Forms 26 / analytics 23 methods at #510 and
analytics 28 at the #517 reviewed head, owner-approved 8192 KiB core budget).
Legacy capital accounting
reports/analytics/export/dashboard consumers remain reference; OD-11
deferrals and G4/G5 remain open; 8 Forms of Capital remains evidence-collection
/ owner decision pending.
## Scope and source lineage

- Domain: 8 Forms of Capital
- Legacy source: `schemas/postgres/330_capital_accounting.sql`
  (`capital_capacity_assessment`, `capital_diversion_observation`,
  `capital_capture_risk`, advisory views), `schemas/postgres/062_true_cost_accounting.sql`
  related capital/natural-capital fields, `schemas/postgres/270_advantage_assessments.sql`,
  `schemas/seeds/023_impact_frameworks.sql` (eight-forms source description);
  `services/capital/{capacity,diversion,capture,accounting_report,cli}.py`,
  `services/capital/README.md`, `services/analytics/{advantage_assessment,systems_thinking,true_cost_accounting}.py`,
  `services/gateway/comprehensive_status_routes.py`, `services/export/reports/strategy.py`,
  `services/abundance/*`; `extensions/kokonut-hooks/src/*`, `dashboards/directus/*`,
  `dashboards/metabase/*`; `docs/data-dictionary.md`, `docs/green-paper.md`,
  `docs/refactor/agents-domain-rules-reference.md`;
  candidate tests `tests/test_capital_accounting.py`,
  `tests/test_capital_accounting_error_redaction.py`,
  `tests/test_capital_cli_location_preflight.py`,
  `tests/test_advantage_assessment.py`,
  `tests/test_baserow_impact_reference_mapping.py`,
  `tests/test_gateway_comprehensive_status_reads.py`.
- ICP source: separate `kokonut_forms` canister with `forms_list_capital_forms`,
  valuation lifecycle/export methods, capacity/diversion/capture-risk methods,
  audit/storage methods; core delegation through `kernel_core` stable ID 58
  (`configure_forms_canister` / `forms_authorize`); Control Plane `/ops/forms`
  (`FormsPage.tsx`, `formsData.ts`, `formsData.test.ts`); tests
  `rust/canisters/kokonut-forms/tests/forms_registry.rs`; docs
  [forms-canister.md](../forms-canister.md).
- Source lineage: synthetic fixture only
  (`tests/fixtures/icp-retirement/adelphi/forms-capital.json`); real legacy
  source version/checksum/row count and field mapping require separate owner
  input.

## Parity matrix

| Property | Status | Evidence | Gap |
|---|---|---|---|
| Canonical names/order source | covered | `forms_list_capital_forms()` returns the canonical eight Forms of Capital in source order; `forms_registry.rs` proves order; side-by-side fixture `tests/fixtures/icp/forms_capital_dictionary_parity.json` and `tests/test_icp_forms_capital_dictionary_parity.py` lock Green Paper/Rust names and order against legacy seed/schema exact lists; owner decision OD-05 (16 Dec 2026) keeps Green Paper/Rust canonical and rejects legacy-only `material`/`health` for Forms import | — |
| Valuation lifecycle and permissions | covered | `kokonut_forms` valuation create/verify/reject/rework/publish; core delegation checks current organization/location authority before replay; creator cannot review own record; owner/member/outsider denial, revocation/regrant replay tests; docs [forms-canister.md](../forms-canister.md) | — |
| Evidence and valuation fields | partial | Core valuation records bind form, period/evidence references, status, actors, timestamps, export JSON; no credit/reward; capacity/diversion/capture fields are crosswalked in `tests/fixtures/icp/forms_capital_accounting_crosswalk.json` | G2: owner-deferred legacy capital accounting/valuation fields (legacy evidence/source fields, valuation metadata, status/workflow fields outside Forms records) retained as legacy reference (OD-11) |
| Capacity, diversion, capture-risk | partial | `kokonut_forms` capacity/diversion/capture-risk records, paging, audit, and all-record export manifests; `forms_registry.rs`; field/computation crosswalk fixture | G3: owner-deferred legacy `330_capital_accounting.sql` columns/status/source fields and `services/capital/*` computations/formulas/thresholds/composite report retained as legacy reference; `regenerative_credit_ledger` outside Forms scope (OD-11) |
| No credit/rewards | covered | Forms canister has no credit, reward, token, payment, or financial execution method; docs and tests assert scope limits | — |
| Replay, idempotency, conflict | covered | Forms create/lifecycle/export receipt replay/conflict tests; synthetic import drill covers deterministic dry-run replay and changed-payload replay-key change | — |
| Paging and bounded queries | covered | Forms vector paging and all-record per-family export cursors; tests cover paging/replay/upgrade | — |
| Audit and cross-tenant denial | covered | Forms controller audit, cross-tenant/location denial, revoked-member replay denial with positive controls, upgrade persistence tests | — |
| Reporting/export | partial | Valuation-only and all-record JSON export manifests with exact SHA-256 digest; page-scoped reports, no global total/financial aggregation claim; Phase 9 owner-confirmed Private-only metadata-only Forms capital summary slice implemented ([evidence](../forms-capital-summary-reporting.md)) | G4: bounded Forms capital summary does not map legacy capital accounting report/analytics/export consumers (`services/capital/accounting_report.py`, `services/analytics/advantage_assessment.py`, `services/export/reports/strategy.py`) or port formulas/thresholds/composite report; remaining legacy reporting/export parity remains open |
| Upgrade, recovery, and budget | covered | Forms upgrade persistence tests; owner-approved 8192 KiB core budget; reviewed-head CI manifest at #517 (`6149f152`, run `52468058346`) Forms 906,437 bytes / 885.2 KiB (26 methods), core 5,270,612 / 5147.1 KiB (3044.9 KiB headroom; 264 methods), analytics 1,145,815 / 1119.0 KiB (28 methods); production restore/canary remain owner-gated | — |
| Browser/user workflow | partial | `/ops/forms` rendered data/render tests (`formsData.test.ts`, `FormsPage` tests); anonymous route capture exists | G5: signed-in Orca browser pass and Forms workflow capture remain open |

## Consumer inventory

| Consumer | Current dependency | ICP target | Cutover action | Rollback path |
|---|---|---|---|---|
| Control Plane `/ops/forms` (`FormsPage.tsx`, `formsData.ts`) | `kokonut_forms` actor + core-delegated auth | Same ICP route | retain as reference | Legacy candidate remains available for comparison |
| Capital capacity/diversion/capture services (`services/capital/capacity.py`, `diversion.py`, `capture.py`, `cli.py`) | PostgreSQL `330_capital_accounting.sql` tables and CLI | `kokonut_forms` capacity/diversion/capture-risk methods | migrate | Keep legacy service/schema checkpoint until owner cutover |
| Capital accounting report (`services/capital/accounting_report.py`) | Legacy report query/computation | Forms valuation/domain export manifests and analytics projections | migrate | Retain legacy report until G4 closes |
| Analytics consumers (`services/analytics/advantage_assessment.py`, `systems_thinking.py`, `true_cost_accounting.py`) | PostgreSQL capital/valuation reads | `kokonut_analytics` projections after parity | owner decision | Preserve legacy reads until reporting parity |
| Gateway comprehensive status (`services/gateway/comprehensive_status_routes.py`) | PostgreSQL capital/status joins | Core/Forms reads and analytics projections | migrate | Keep legacy route until owner cutover |
| Export/report consumers (`services/export/reports/strategy.py`, `services/abundance/*` references) | Legacy report/export outputs | ICP export manifests | owner decision | Retain reference until owner disposition |
| Directus hooks/dashboards (`extensions/kokonut-hooks/src/*`, `dashboards/directus/*`) | Directus capital/workflow views | Forms/core routes and projections | owner decision | Optional compatibility layer; retain reference |
| Metabase dashboards (`dashboards/metabase/*` capital/cost joins) | PostgreSQL capital/cost views | `/ops/analytics` projections/export manifests | owner decision | Retain reference until reporting parity |
| Candidate tests (`tests/test_capital_*.py`, `tests/test_advantage_assessment.py`, `tests/test_baserow_impact_reference_mapping.py`, `tests/test_gateway_comprehensive_status_reads.py`) | PostgreSQL/CLI/Gateway acceptance checks | Rust/PocketIC `forms_registry.rs`, frontend Forms tests, synthetic retirement drill | retain as reference | Do not delete until the 30-check mapping PR records disposition |

## Synthetic Adelphi import evidence

- Fixture path: `tests/fixtures/icp-retirement/adelphi/forms-capital.json`
- Synthetic source id: `synthetic-adelphi-forms-capital`
- Synthetic source version: `1`
- Synthetic checksum: `bcfd6fe988bb64e595752eb6874cc1791733e33d10df8f913be2938608d9c3c3`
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
and double-rollback refusal using `ImportStore`. `forms_registry.rs` proves
valuation/capacity/diversion/capture-risk/export replay, paging, audit,
revocation, and upgrade persistence. This is not production rollback evidence;
owner backup/restore and rollback window remain prerequisites for cutover.

## Gap register

| Gap | Blocking | Status | Link or owner decision |
|---|---|---|---|
| G1: Canonical eight-forms names/order parity fixture against legacy seed/schema is not recorded | no | closed | Closed by `tests/fixtures/icp/forms_capital_dictionary_parity.json` and `tests/test_icp_forms_capital_dictionary_parity.py`; exact legacy and canonical dictionaries and divergences are recorded |
| G2: Legacy capital accounting/valuation fields, evidence/source metadata, and status/workflow semantics not fully mapped to Forms records | no | owner-deferred | Owner decision OD-11 (16 Dec 2026): keep narrow Forms boundary; legacy extras stay legacy reference and are not ported; crosswalk fixture records exact dispositions |
| G3: Legacy capacity/diversion/capture-risk columns and `services/capital/*` computations not mapped/validated against Forms records | no | owner-deferred | Owner decision OD-11 (16 Dec 2026): defer legacy fields/status/formulas/thresholds/composite report; credit ledger intentionally outside Forms scope |
| G4: Legacy capital accounting reports, analytics, and export consumers not mapped to ICP reporting/export parity | yes | open | Pending owner reporting/export scope (OD-04); OD-04 minimal batch posture 19 Dec 2026: mapping docs only; legacy reports/exports/dashboards reference; ClickHouse TTL pruning disabled; metadata-only export manifests; no binary/R2/object writes; no retention/legal-hold threshold approved; no reporting parity/cutover. See [reporting-consumer-mapping-forms-capital.md](../reporting-consumer-mapping-forms-capital.md), [reporting-export-retention-disposition.md](../reporting-export-retention-disposition.md), and [owner-decision-packet.md](../owner-decision-packet.md) OD-04; Phase 9 owner-confirmed bounded Private-only metadata-only Forms capital summary slice implemented 28 Dec 2026 per [scope](../reporting-scope-forms-capital-summary.md) and [evidence](../forms-capital-summary-reporting.md) (Forms/analytics trust config, Registered-agent denial via core forms_authorize, per-family 512 scan, canonical digests, metadata-only snapshot/export rules, no artifact/R2); legacy reports/analytics/exports remain reference; open owner inputs: reporting-reader/consent/privacy mapping, retention/legal-hold policy, and remaining capital accounting report/analytics/export/projection/digest mapping remain pending |
| G5: Signed-in Orca browser pass and `/ops/forms` owner/member workflow capture remain open | yes | open | Owner browser pass / explicit acceptance of gate open; OD-02 explicit batch deferral 19 Dec 2026; signed-in Orca gate stays open; no browser acceptance claim; human passkey/biometric pass open. See [owner-decision-packet.md](../owner-decision-packet.md) OD-02 and [browser-acceptance-runbook.md](../browser-acceptance-runbook.md) |
| G6: Legacy seed/schema dictionary (`material`, `health`, ` Capital` names, order) diverges from Green Paper canonical dictionary (`manufactured`, `spiritual`, bare names, order) | no | closed | Owner decision OD-05 (16 Dec 2026): keep Green Paper/Rust canonical dictionary/order; reject legacy-only `material`/`health` for Forms import; no alias mapping; fixture/test updated |

## Evidence

- Commands: `python3 -m pytest tests/test_icp_forms_capital_dictionary_parity.py tests/test_icp_forms_capital_accounting_crosswalk.py -q`;
  `cargo test --locked -p kokonut_forms_canister --test forms_registry`;
  `cargo test --locked -p kokonut-forms`;
  `cargo test --locked -p kokonut-import --test retirement_fixtures`;
  `python3 scripts/check_icp_retirement_evidence.py --require-all`;
  `python3 scripts/icp_retirement_fixtures.py --check`; frontend
  `cd apps/frontend && npm test` and typecheck/lint/build.
- Parity fixtures:
  `tests/fixtures/icp/forms_capital_dictionary_parity.json` records canonical
  Green Paper/Rust dictionary and legacy seed/schema dictionary side by side;
  divergences remain owner decision G6.
  `tests/fixtures/icp/forms_capital_accounting_crosswalk.json` records exact
  legacy capacity/diversion/capture columns vs Forms fields plus observed
  legacy computation/credit-ledger facts; owner decision OD-11.
- Artifact budget (reviewed-head CI manifest at #517, reviewed head `6149f152`,
  run `52468058346`): owner-approved 8192 KiB core budget; core **5,270,612
  bytes / 5147.1 KiB** (**3044.9 KiB headroom**; 264 methods), `kokonut_forms`
  **906,437 bytes / 885.2 KiB** (26 methods), provider **779,982 bytes / 761.7
  KiB** (15 methods), analytics **1,145,815 bytes / 1119.0 KiB** (28 methods).
  Local #510 implementation measurements (core 5,287,592 bytes / 5163.7 KiB;
  Forms 907,083 / 885.8 KiB; analytics 1,123,152 / 1096.8 KiB) are retained
  and labeled local in the slice evidence docs.
- Browser/role evidence: rendered Forms tests exist; signed-in Orca route
  capture is open (G5).
- Candid/bindings reproduction: `python3 scripts/check_icp_contract.py` for
  core/forms and `npm run generate:icp-bindings` diff gate; no Candid method
  changes in this evidence PR.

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

Recorded owner scope inputs (16 Dec 2026):
- OD-05: canonical Green Paper/Rust dictionary/order authoritative; legacy-only
  `material`/`health` rejected for Forms import; no alias mapping.
- OD-11: keep narrow Forms boundary; defer legacy capacity/diversion/capture
  fields, statuses, formulas/thresholds, composite report and credit ledger as
  legacy reference.

Recorded batch dispositions (owner decision remains pending; gap statuses/blocking unchanged; G2/G3 stay owner-deferred under OD-11):
- OD-01: OD-01 synthetic-only batch disposition; real exports/checksums/mappings/dry-run/apply/reconciliation/rollback remain owner-gated/private ([owner-decision-packet.md](../owner-decision-packet.md) OD-01).
- OD-02: OD-02 explicit batch deferral 19 Dec 2026; signed-in Orca gate stays open; no browser acceptance claim; human passkey/biometric pass open. See [owner-decision-packet.md](../owner-decision-packet.md) OD-02, [browser-acceptance-runbook.md](../browser-acceptance-runbook.md)).
- OD-04: OD-04 minimal batch posture 19 Dec 2026: mapping docs only; legacy reports/exports/dashboards reference; ClickHouse TTL pruning disabled; metadata-only export manifests; no binary/R2/object writes; no retention/legal-hold threshold approved; no reporting parity/cutover. See [reporting-consumer-mapping-forms-capital.md](../reporting-consumer-mapping-forms-capital.md), [reporting-export-retention-disposition.md](../reporting-export-retention-disposition.md), [owner-decision-packet.md](../owner-decision-packet.md) OD-04). Open owner inputs: reporting-reader/consent/privacy mapping, retention/legal-hold policy, and selected capital accounting report/analytics/export/projection/digest mapping remain pending.

<pending: proceed / repeat-evidence / defer / stop — owner only>
