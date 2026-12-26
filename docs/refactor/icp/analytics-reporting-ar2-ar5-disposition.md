# Analytics + reporting AR2/AR5 mapping and candidate-check disposition

**Status:** owner-selected AR2/G2 and AR5 docs-only mapping/deferral recorded 26
Dec 2026; AR2/G2 is under the OD-04 mapping-docs-only/minimal retention posture
(19 Dec 2026), and AR5 is an explicit candidate-check deferral preserving
OD-04 retention, OD-08 sandbox-only/live-deferred and OD-12 worker boundaries;
**docs-only disposition — no new route/role/consent/privacy mapping or
rule, role template, location-scoped grant, OIDC/grant rewrite, consent
schema/resolver, candidate-check port or script/test deletion, code/schema/
Candid/Wasm change, migration, consumer cutover, legacy deletion or domain
retirement is implemented or approved.** Analytics + reporting remains
evidence-collection / owner decision pending.

Source basis: [analytics + reporting retirement](retirement/analytics-reporting.md)
G2 and candidate acceptance mapping, [reporting consumer mapping](reporting-consumer-mapping-analytics-reporting.md),
[role capability mapping](analytics-reporting-role-capability-mapping.md),
[incremental scope](incremental-scope-analytics-reporting.md) AR2/AR5,
[reporting/export/retention disposition](reporting-export-retention-disposition.md)
(OD-04 minimal batch posture 19 Dec 2026),
[analytics canister](analytics-canister.md),
[candidate acceptance check mapping](retirement/candidate-acceptance-check-mapping.md),
`services/gateway/operator_auth.py`, `services/gateway/operator_review.py`,
`services/gateway/report_exports.py`, `services/analytics/reporting_reader.py`,
`services/migration/analytics_role.py`,
`services/analytics/consent_resolver.py`,
`services/analytics/data_governance.py`,
`rust/crates/kokonut-policy/src/lib.rs`,
`rust/canisters/kokonut-analytics/src/lib.rs` and
`rust/canisters/kokonut-analytics/tests/analytics_registry.rs`.

## Owner-selected disposition (26 Dec 2026)

Owner selected **AR2/G2 and AR5 docs-only mapping/deferral**: AR2/G2 under the
OD-04 mapping-docs-only/minimal retention posture (19 Dec 2026); AR5
port-needed/partial candidate checks explicitly owner-deferred with OD-04
retention, OD-08 sandbox-only/live-deferred and OD-12 worker boundaries
preserved:

- **AR2/G2 route scopes, reporting-reader roles and consent/privacy mapping
  (mapping-only deferral):** the existing docs-only role/scope mapping in
  [role capability mapping](analytics-reporting-role-capability-mapping.md)
  remains recorded as closest capability intent only — owner/member
  `ReadGovernance`, owner-only `ManageGovernance` authoring,
  `ReviewGovernance` review with creator/reviewer separation, registered-agent
  denial, controller-only audit, and the fail-closed
  `analytics_public_projection` allowlist. Legacy Gateway reporting/export
  route scopes (`report_snapshot_review.read`,
  `report_snapshot_export.read`/`create`/`download`), the legacy
  reporting-reader DB login `kokonut_analytics_ro` (curated SQL views/exact-
  location query), the report snapshot export worker login, legacy public
  analytics summary routes, `consent_resolver.py` scope types/actions/consent
  fields and `data_governance.py` access audit/portability/sharing/retention
  approval remain **legacy reference / deferred** under the rollback
  checkpoint. No new per-location grant or role template, dedicated
  reporting-reader membership role, SQL view contract, OIDC/grant rewrite,
  consent schema/resolver, redaction/reader/audience rule, access-audit
  deletion or retention/legal-hold threshold is added or approved. No mapping
  of legacy consent categories/purposes/recipients/withdraw/expiry/evidence or
  Private/Partner/Public audience rules is selected; public release of private
  data is never implied; reporting-reader/consent/privacy mapping and global
  ClickHouse retention/legal-hold policy remain OD-04 owner inputs pending and
  ClickHouse TTL pruning stays disabled. G2 is deferred-owner-decision.
- **AR5 port-needed/partial candidate checks (explicit deferral):** the three
  `port-needed` analytics checks
  (`check-analytics-event-aggregation-disposable.py`,
  `check-prm-portfolio-metric-scope-disposable.py`,
  `check-revenue-stream-location-join-disposable.py`) and the EBF
  `partially-mapped` check
  (`check-public-ebf-scorecard-runtime-boundary-disposable.py`) remain
  reference/deferred. No event-grouping/scope aggregation/model, portfolio
  authorized-member-scope aggregation/reporting, revenue-stream/farm-location
  join model or EBF-specific scorecard schema/projection/fields is ported or
  approved; no grouping/scope/join semantics or thresholds are invented.
  `check-clickhouse-retention-disposable.py` remains `partially-mapped` with
  TTL disabled; `check-forecast-resource-location-scope-disposable.py` remains
  `partially-mapped` under OD-08 sandbox-only/live-deferred;
  `check-isolated-worker-runtime-write-boundary-disposable.py` remains
  `partially-mapped`/deferred under OD-12/W5;
  `check-report-generator-readonly-disposable.py` keeps existing
  `mapped-existing` coverage via `analytics_registry.rs`. No legacy script or
  test is deleted or retired; deletion stays blocked for every non-mapped row.
  AR5 is explicitly owner-deferred 26 Dec 2026; any future port requires a
  separate owner-approved PR naming exact semantics/assertions, scope, tests
  and rollback.

| Surface | Legacy reference (kept for rollback/reference) | ICP state today | Disposition |
|---|---|---|---|
| Gateway reporting/export route scopes and operator roles | `operator_auth.py` reporting/export scopes, `operator_review.py` location grant recheck, `report_exports.py`; legacy `/api/analytics/*` summary routes | `ReadGovernance`/`ManageGovernance`/`ReviewGovernance` with creator/reviewer separation, registered-agent denial and controller-only audit | **AR2/G2 deferred / mapping-only:** closest capability mapping recorded only; no per-location grants, role templates, OIDC/grant rewrite or consumer cutover; legacy routes/grants remain reference |
| Reporting-reader login and curated views | `reporting_reader.py`, `analytics_role.py`; views `v_farm_summary`, `v_verified_metric_values`, `v_attestation_summary`; `kokonut_analytics_ro` login | No dedicated reporting-reader membership role or SQL-view identity; analytics reads use core capabilities and generic projections | **AR2/G2 deferred / legacy reference:** no new reader role/view/source mapping, field-by-field parity or reporting output parity |
| Consent/privacy resolver and data governance | `consent_resolver.py` scope types/actions/consent fields; `data_governance.py` access audit/portability/sharing/retention approval; legacy consent schema | `Projection` visibility + `public_consent` boolean + non-empty summary/public allowlist; private/partner reads gated; no consent resolver schema/rule | **AR2/G2 deferred / legacy reference:** no new consent/privacy schema, resolver rule, redaction/reader/audience mapping, access-audit deletion or retention/legal-hold threshold; no private data release |
| Legacy public analytics summary routes and typed query port | Public summary routes; `public_metric_summary`/`public_location_directory`; `queries.py`/`backend.py`/PostgreSQL adapter; schemas `377`, `420`, `546` | Public output only the fail-closed `analytics_public_projection` allowlist (Published + Public + explicit `public_consent` + non-empty summary; organization-scoped key) | **Legacy reference / owner-gated:** preserve public allowlist and capability gates unchanged; no new public projection/view, caller SQL/scope inference, catalog for all services or output parity |
| Candidate checks (AR5) | `check-analytics-event-aggregation-disposable.py`, `check-prm-portfolio-metric-scope-disposable.py`, `check-revenue-stream-location-join-disposable.py`, `check-public-ebf-scorecard-runtime-boundary-disposable.py`, `check-clickhouse-retention-disposable.py`, `check-forecast-resource-location-scope-disposable.py`, `check-isolated-worker-runtime-write-boundary-disposable.py`, `check-report-generator-readonly-disposable.py` | `analytics_registry.rs` digest/reconcile/public-allowlist/audit tests; deterministic provider/outbox tests for partial rows | **AR5 deferred:** all scripts retained as reference; no port/deletion; no invented aggregation/join/EBF semantics; TTL disabled, OD-08 sandbox-only/live-deferred, OD-12 deferred; mapped-existing coverage retained |

Any future AR2/G2 or AR5 selection requires a separate owner-approved PR naming
exact route/role/scope or consent/privacy/redaction/audience rule, consent
schema/resolver behavior (if any), reporting-reader/retention/legal-hold
policy, grouping/join/aggregation semantics and assertions, fixture, tests and
rollback path. No OIDC/grant rewrite, role template, location grant, consent
rule, threshold, script deletion or port is implied or approved.

## Out of scope / non-claims

- No new route-scope/capability mapping implementation, per-location grant,
  role template, dedicated reporting-reader role, SQL view identity, OIDC/grant
  rewrite, consent schema/resolver, redaction/audience rule, access-audit
  deletion or retention/legal-hold threshold is added or approved.
- No event-grouping/scope aggregation, portfolio member-scope aggregation,
  revenue-stream/farm-location join model, EBF scorecard schema, candidate-check
  port or legacy script/test deletion is added or approved; every non-mapped
  row remains blocked for deletion.
- No code, schema/migration, Candid/bindings, contract, new analytics field/
  method, Wasm change, consumer cutover, legacy deletion or domain retirement
  is implemented; ClickHouse TTL pruning stays disabled, OD-08 remains
  sandbox-only/live-deferred, OD-01 synthetic-only and OD-02 Orca gate open.
- No private pilot data, private/partner analytics query, public release of
  private data, inferred audience grant, reporting/export/dashboard parity,
  browser acceptance, production acceptance or domain retirement is claimed;
  existing public allowlist, capability gates, creator/reviewer separation and
  registered-agent denial remain unchanged.
- Analytics + reporting remains evidence-collection / owner decision pending;
  G1/G2/G3 are deferred-owner-decision, G4 is partially-decided with browser
  gate open, and AR5 is owner-deferred; no domain retired or legacy deleted.
