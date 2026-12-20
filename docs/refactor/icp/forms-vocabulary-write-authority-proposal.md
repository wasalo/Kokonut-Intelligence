# Forms vocabulary write-authority — scope proposal

**Status:** documentation-only scope proposal prepared 19 Dec 2026 for the
Forms thesaurus/vocabulary write-authority question. **No option is selected.
No new schema, field, role, capability, migration, Candid method, stable-state
entry, policy, legacy deletion, retirement, cutover or production acceptance
is approved or claimed by this document.** The 8 Forms of Capital domain
remains evidence-collection / owner decision pending.

Source basis:
[forms retirement evidence](retirement/forms-capital.md),
[candidate acceptance check mapping](retirement/candidate-acceptance-check-mapping.md),
[repository transition inventory](repository-transition-inventory.md),
[Forms canister](forms-canister.md),
[OD-05 and OD-11 owner-decision packet](owner-decision-packet.md),
[supervised agents scope proposal](incremental-scope-supervised-agents.md),
`scripts/check-thesaurus-runtime-boundary-disposable.py`,
`schemas/postgres/114_geonode_parity.sql`,
`schemas/postgres/720_runtime_thesaurus_bounded_writes.sql`,
`services/thesaurus/__init__.py`,
`services/migration/runtime_role.py`,
`scripts/runtime-privilege-callsite-report.py`,
`tests/test_thesaurus_runtime_boundary.py`,
`rust/crates/kokonut-forms/src/lib.rs`,
`rust/canisters/kokonut-forms/src/lib.rs`,
`rust/canisters/kokonut-forms/tests/forms_registry.rs`,
`tests/fixtures/icp/forms_capital_dictionary_parity.json`, and
`tests/fixtures/icp/forms_capital_accounting_crosswalk.json`.

## Why this scope exists

- `scripts/check-thesaurus-runtime-boundary-disposable.py` is a candidate
  acceptance check applying/replaying migration 720 and exercising legacy
  PostgreSQL thesaurus ACLs in disposable PostgreSQL.
- The candidate mapping records the check as `partially-mapped`:
  `kokonut_forms` read-only canonical Forms dictionary tests
  (`forms_registry.rs`) cover the canonical dictionary read; a
  thesaurus/vocabulary write-authority model is not implemented. Its next
  step is recorded as: "Record owner Forms vocabulary scope decision, then
  focused write-authority PR or deferral", with dependency `Forms G1/G6; OD-05`
  and deletion status `blocked`
  ([candidate acceptance check mapping](retirement/candidate-acceptance-check-mapping.md)).
- The transition-inventory invariant for this check is: "Vocabulary reads/
  writes follow explicit authority; unauthorized edits cannot alter canonical
  terms or existing record meaning" (Phase 6 canonical domain vocabulary;
  ICP-06 policy).
- `retirement/forms-capital.md` records:
  - G1 closed by `tests/fixtures/icp/forms_capital_dictionary_parity.json`
    and `tests/test_icp_forms_capital_dictionary_parity.py`;
  - G6 closed by owner decision OD-05 (16 Dec 2026);
  - G2/G3 `owner-deferred` by OD-11 (16 Dec 2026);
  - G4/G5 open (legacy reports/analytics/export parity; signed-in browser
    pass).
  It does not record a Forms vocabulary write-authority model.
- Related boundary facts from
  [supervised agents scope proposal](incremental-scope-supervised-agents.md)
  (not a thesaurus-specific decision): core `AgentCapability` is closed to
  `GovernanceSnapshotRead`, `GovernanceDraft` and
  `GovernanceDraftSubmit`; G3/SA4 safety and write-boundary disposition is
  open owner decision; human-only review/publication/attestation/approval/
  spend/elevation and registered-agent denial are preserved; no new capability,
  policy or autonomous agent write is selected or approved.

## Current legacy PostgreSQL thesaurus/watch boundary (facts)

### Schema and seed (`114_geonode_parity.sql`)

The migration is headed "GeoNode Parity: ISO 19115 metadata fields, thesaurus
support, file CRS". It creates three global tables (no organization/location/
tenant column):

| Table | Columns and constraints |
|---|---|
| `thesaurus` | `id UUID PRIMARY KEY DEFAULT uuid_generate_v4()`, `identifier VARCHAR(100) NOT NULL UNIQUE`, `title VARCHAR(255) NOT NULL`, `description TEXT`, `date_updated DATE`, `language VARCHAR(10) DEFAULT 'en'`, `created_at TIMESTAMPTZ DEFAULT NOW()` |
| `thesaurus_keyword` | `id UUID PRIMARY KEY DEFAULT uuid_generate_v4()`, `thesaurus_id UUID NOT NULL REFERENCES thesaurus(id) ON DELETE CASCADE`, `keyword_about VARCHAR(255) NOT NULL`, `alt_label VARCHAR(255)`, `parent_keyword_id UUID REFERENCES thesaurus_keyword(id)`, `created_at TIMESTAMPTZ DEFAULT NOW()` |
| `thesaurus_keyword_label` | `id UUID PRIMARY KEY DEFAULT uuid_generate_v4()`, `keyword_id UUID NOT NULL REFERENCES thesaurus_keyword(id) ON DELETE CASCADE`, `label VARCHAR(255) NOT NULL`, `language VARCHAR(10) NOT NULL`, `created_at TIMESTAMPTZ DEFAULT NOW()`, `UNIQUE(keyword_id, language)` |

Seeded thesauri identifiers: `activity_type`, `environment_type`,
`impact_type`, `data_stream_post_type` (titles/English descriptions in the
migration). These seeded vocabularies are not the canonical eight Forms of
Capital list. There are no lifecycle/status, reviewer, actor, version,
idempotency or tenant columns on these tables.

### Bounded write boundary (`720_runtime_thesaurus_bounded_writes.sql`)

- Function owner role `kokonut_thesaurus_owner` is `NOLOGIN NOINHERIT NOSUPERUSER NOCREATEDB NOCREATEROLE NOREPLICATION NOBYPASSRLS` with no
  role memberships; it receives only narrow column/table grants and owns four
  `SECURITY DEFINER` functions in `kokonut_security` with
  `SET search_path = pg_catalog`.
- `create_thesaurus(requested_identifier, requested_title, requested_description, requested_language)` returns `id`; bounds non-null
  identifier/title, identifier ≤100, title ≤255, language (when non-null)
  ≤10; inserts or on `identifier` conflict updates `title` and
  `description` only (not `language`) and returns the existing id.
- `add_thesaurus_keyword(requested_thesaurus_id, requested_keyword_about, requested_alt_label, requested_parent_keyword_id)` returns `id`; bounds
  non-null thesaurus/keyword_about, keyword_about ≤255, alt_label (when
  non-null) ≤255; a non-null parent must exist and belong to the requested
  thesaurus or raises check violation `23514`.
- `upsert_thesaurus_keyword_label(requested_keyword_id, requested_label, requested_language)` returns `id`; bounds non-null keyword/label/language,
  label ≤255, language ≤10; upserts on `(keyword_id, language)` updating
  `label`.
- `delete_thesaurus_keyword(requested_keyword_id)` returns boolean (`false`
  for null); deletes by id and returns `FOUND`. Labels cascade via the
  `ON DELETE CASCADE` FK; `parent_keyword_id` has no `ON DELETE` action, so
  child keywords block deletion (the disposable check removes the child before
  the root).
- `PUBLIC` execute on the four functions is revoked; `kokonut_runtime`
  receives execute on the four functions (granted in-migration if the role
  exists, otherwise later by `services/migration/runtime_role.py`, which
  requires the complete function set and the owner mapping). Direct
  `INSERT`/`UPDATE`/`DELETE`/`TRUNCATE`/`REFERENCES`/`TRIGGER`
  table and column grants are revoked from `PUBLIC`/`kokonut_runtime`;
  runtime retains `SELECT` on all three tables.
- Table comments state the relation is a "Global controlled vocabulary.
  `kokonut_runtime` retains SELECT and may mutate only through bounded
  `kokonut_security` functions; tenant isolation is not implied."
- There is no ICP/Candid write method for these tables; this migration is a
  legacy/candidate PostgreSQL boundary.

### Service helpers, tests and check facts

- `services/thesaurus/__init__.py` exposes read helpers that select directly
  (`get_thesaurus`, `list_thesauri`, `list_keywords`,
  `get_keyword_children`, `get_keyword_labels`) and write helpers that call
  the four bounded functions (`create_thesaurus`, `add_keyword`,
  `add_keyword_label`, `delete_keyword`). `tests/test_thesaurus_runtime_boundary.py`
  locks the write-helper signatures and checked statements.
- Repository search across `services`, `gateway`, `apps`, and `scripts`
  finds no application Gateway/route caller of `services/thesaurus` beyond
  the service itself, its tests, runtime-role bootstrap and the privilege
  callsite report; `scripts/runtime-privilege-callsite-report.py` classifies
  the three tables as `runtime_mutations_denied`.
- `scripts/check-thesaurus-runtime-boundary-disposable.py` runs a
  network-disabled disposable PostgreSQL 16 fixture (schema fixture, migration
  applied/replayed 4 times with role-absent and role-present paths) and asserts
  safe owner role/no memberships, runtime SELECT preservation, PUBLIC/runtime
  direct DML and column grant denial, PUBLIC execute denial, bounded function
  behavior (create/upsert compatibility, same-thesaurus parenting, label
  upsert, keyword deletion/cascade) and outputs a JSON pass summary with
  `"candidate_legacy_production_touched": false`. It makes no ICP claim.

## Current ICP Forms dictionary and read/write boundaries (facts)

- Canonical Forms dictionary is a compile-time Rust enum `CapitalForm` in
  `rust/crates/kokonut-forms/src/lib.rs`, ordered `Natural`, `Social`,
  `Human`, `Financial`, `Manufactured`, `Intellectual`, `Cultural`,
  `Spiritual` with keys `natural`, `social`, `human`, `financial`,
  `manufactured`, `intellectual`, `cultural`, `spiritual`, bare display
  names and sort orders 1–8. `CapitalForm::from_key` accepts only those keys.
  The module comment cites `docs/green-paper.md` §14 and states no new
  canonical ordering or invented 8 Forms; no agents verify/publish;
  independent human review.
- `kokonut_forms` exposes `forms_list_capital_forms()` as a public query
  returning `CapitalFormDefinition { key, name, sort_order }` derived from
  `CapitalForm::ALL`. `forms_registry.rs` proves length 8, first key
  `natural`, last key/name/sort order `spiritual`/`Spiritual`/8. The
  control-plane `formsData.ts` `listCapitalForms` calls this query;
  `forms-canister.md` documents the canonical dictionary read.
- `kokonut_forms` stable state IDs 0–9 cover valuations, idempotency
  receipts, audit events, audit counter, configured core principal, capacity
  assessments, diversion observations, capture-risk records, valuation export
  manifests and all-record domain export manifests. There is no vocabulary or
  thesaurus stable-state map and no Candid method to create, update, deprecate
  or delete dictionary terms or aliases.
- `forms-canister.md` records: `kokonut_core` is canonical
  identity/organization/membership authority; `configure_forms_canister` is
  controller-only and `forms_authorize` is callable only by the configured
  Forms canister; every protected Forms read/write calls `forms_authorize` as
  an inter-canister update with `(organization_id, location_id, principal)`;
  core returns `Owner`, `Member` or `NotFound`. Forms maps roles through
  `kokonut-policy` capabilities: `ManageRegistry` for valuation creation,
  `ReadRegistry` for reads, `ReviewEvidence` for lifecycle transitions;
  reviewer must differ from creator; no Forms-local membership registry or dual
  authority; controllers are operational roles, not valuation reviewers; no
  credit/reward/token/payment/external provider/production claim.
- Existing Forms valuation records carry `form: CapitalForm` and canonical
  dictionary parity is locked by
  `tests/fixtures/icp/forms_capital_dictionary_parity.json`
  (canonical source `docs/green-paper.md` and
  `rust/crates/kokonut-forms/src/lib.rs`; legacy sources
  `schemas/seeds/023_impact_frameworks.sql` and
  `schemas/postgres/330_capital_accounting.sql`).

## Existing owner dispositions (recorded facts only)

- **OD-05 (16 Dec 2026):** keep Green Paper/Rust canonical dictionary and
  order; reject legacy-only `material`/`health` keys for Forms import; no
  alias mapping is defined. Observed divergence recorded: canonical keys
  `natural`, `social`, `human`, `financial`, `manufactured`,
  `intellectual`, `cultural`, `spiritual`; legacy seed/schema keys
  `natural`, `financial`, `social`, `human`, `material`,
  `intellectual`, `cultural`, `health`; legacy display names append
  ` Capital`; shared-key sort order differs for `social`, `human`,
  `financial`; no mapping between legacy `material`/`health` and
  canonical `manufactured`/`spiritual` is assumed. The OD-05 entry lists
  canonical mapping/aliases/normalization, display-name treatment and order
  semantics for legacy cutover/import as needed input; the retirement gap G6
  is marked closed by OD-05.
- **OD-11 (16 Dec 2026):** keep the narrow Forms boundary; defer legacy
  capacity/diversion/capture fields, status/formula/threshold/composite-report
  extras as legacy reference; `regenerative_credit_ledger` remains outside
  Forms scope. Observed crosswalk: only `location_id` is directly mapped;
  legacy fields with no Forms equivalent include `assessed_by`, status/
  lifecycle, `notes`, `metadata`, timestamps, diversion `source`/
  `shock_flag`, capture `concentration_metric`, `leakage_signal` and
  `policy_scope`; legacy nullable `mitigation_note` maps to required ICP
  `description` only by owner semantic decision; legacy formulas/thresholds
  (capacity `round(stock/capacity, 4)`/0.5, diversion
  `round(reinvestment/total, 4)`/0.5, capture 0.6/0.3, advisory composite
  report) are not derived/validated by Forms.
- Neither disposition selects a vocabulary write-authority model, a writable
  vocabulary record, roles/capabilities for vocabulary edits, or a legacy
  thesaurus cutover/migration.

## Decision options (no option selected)

### Option A — keep read-only / reference

Keep the canonical Forms dictionary static and read-only in
`kokonut_forms`; keep legacy thesaurus tables, migration 720 functions and
`services/thesaurus` as legacy/candidate reference with no ICP vocabulary
write path. Owner would confirm whether read-only canonical dictionary is the
complete Forms vocabulary scope, whether legacy thesaurus tables are out of
Forms scope/reference (and where any non-Forms GeoNode vocabulary disposition
is tracked), and how the candidate check mapping status is recorded without
claiming a write-authority model.

### Option B — bounded owner-selected write slice (later focused PR)

Define an explicit ICP vocabulary write-authority model limited to owner-named
vocabularies, fields, roles, lifecycle and consumer. This document does not
choose placement (e.g. Forms canister vs core vs another canister), record
shape, capabilities or semantics; the owner must answer every question below
and a separate focused PR would implement and test only the selected slice.

### Option C — defer

Record an explicit owner deferral of Forms/ICP vocabulary write authority as
legacy reference, retaining migration 720's bounded legacy write boundary and
the canonical read-only Forms dictionary; revisit when an owner-selected
consumer or migration need exists. No legacy script/table/function deletion,
domain retirement or status change is implied.

## Exact owner questions

### Scope, placement and authority

1. Which vocabularies are in scope: only the canonical eight Forms of Capital
   dictionary, the legacy GeoNode thesaurus identifiers (`activity_type`,
   `environment_type`, `impact_type`, `data_stream_post_type`), both, or
   neither/reference? Are any other controlled vocabularies (e.g. unit or
   status vocabularies owned by other domains) out of scope here?
2. Where is canonical authority held: static in `kokonut_forms` (read-only),
   mutable stable state in `kokonut_forms`, `kokonut_core`, a separate
   canister, or legacy PostgreSQL only as reference? How is the single
   authority and no-dual-authority rule preserved?
3. Are writable vocabularies global, organization-scoped or location-scoped?
   How is cross-tenant isolation handled given legacy comments state tenant
   isolation is not implied? Who may read vs write, and from which route or
   canister method?
4. How do any new/changed terms relate to the fixed `CapitalForm` enum,
   existing valuation `form` values, OD-05's rejection of legacy
   `material`/`health` and "no alias mapping" rule, and preservation of
   existing record meaning? Are canonical terms immutable, append-only,
   deprecable or editable — or is no write path needed?
5. What disposition applies to legacy `thesaurus` tables, seeded rows,
   migration 720 functions, `services/thesaurus`, runtime-role grants and
   `check-thesaurus-runtime-boundary-disposable.py` (keep reference, separate
   GeoNode disposition, or explicit owner-selected migration)?

### Roles, capabilities and authorization

6. Which actor/role may mutate vocabulary in ICP: core controller, owner,
   member, a new vocabulary-owner role, or none (read-only)? Which exact
   existing capability (`ManageRegistry`, `ReadRegistry`,
   `ReviewEvidence`) or new closed capability applies? A new capability
   requires owner-named exact name, risk, closed semantics, bounds and tests.
7. Does every protected operation use core `forms_authorize` /
   organization-location membership delegation, or a different authority? Is
   role point-in-time before replay? What are foreign-tenant/outsider denial,
   revocation/regrant and audit rules?
8. Are registered agents denied vocabulary writes? If any agent involvement is
   proposed, how are closed `AgentCapability`, SA4/G3 pending disposition,
   human-only review/publication and registered-agent denial preserved without
   new agent capabilities or autonomous writes?
9. Are verification/publication/rejection/rework human-gated with independent
   reviewer `!= created_by` where applicable? What are controller operational
   role limits, reason/evidence requirements and audit actions?

### Fields, bounds and representation

10. If a write slice is selected, what exact fields, types, required/nullable
    rules and bounds are selected for vocabulary, term, parent-child relation,
    labels/translations, ordering and any status/version/reason/evidence/actor/
    timestamp fields? No field or bound is invented here; no unbounded text/
    JSONB metadata/raw source/private identity data is accepted by default.
11. Which legacy thesaurus columns (`identifier`, `title`, `description`,
    `date_updated`, `language`, `keyword_about`, `alt_label`,
    `parent_keyword_id`, `label`, `language`) are selected vs rejected or
    deferred? What key/uniqueness/case/trimming/language rules apply, and what
    stable key/dedup mapping replaces legacy UUIDs?
12. What representation applies to hierarchy (parent same-vocabulary rule),
    localized labels, sort order, aliases (OD-05 currently defines no alias
    mapping), deletion vs supersede/deprecation, and existing-record reference
    retention?

### Lifecycle, idempotency and storage

13. What lifecycle states/transitions and defaults are selected (none are
    implied by legacy active/deprecated or draft/published patterns)? What
    human review/publish/deprecate gates and permissions apply at each
    transition?
14. What are replay/idempotency, conflict, paging/list ordering, audit,
    storage keys/stable map IDs, upgrade persistence, artifact-budget
    (4096 KiB) and Candid/bindings regeneration requirements? Is delete
    allowed, what happens to child/label records, and how is existing record
    meaning preserved if a term changes?

### Consumer, migration, cutover and evidence

15. Which consumers are in scope: `/ops/forms` (`FormsPage.tsx`,
    `formsData.ts`, `formsData.test.ts`), `forms_list_capital_forms()`,
    legacy `services/thesaurus`, legacy thesaurus tables/functions,
    GeoNode/geospatial metadata, Directus/Metabase/dashboards or others? State
    keep-reference vs migrate/cutover for each.
16. If anything migrates/imports, what real legacy source version/checksum/
    row count/field mapping (retirement notes synthetic fixture only) and
    legacy row disposition is owner-confirmed? What is the rollback path and
    window, and is any row migration part of this scope at all?
17. What evidence updates are required if an owner selects a slice: focused
    tests (canister/PocketIC and/or disposable PostgreSQL), update to
    `candidate-acceptance-check-mapping.md`, crosswalk/retirement gap links,
    and the exact head/run IDs? When may the legacy check be considered mapped
    or retired, and who confirms that (no deletion or retirement is approved
    here)?

## Acceptance gates for any approved write slice

- One focused PR per concern; any storage-layout/stable-state change and its
  migration, and any authorization/role/capability change, carry their own PR
  and tests; owner records exact fields/bounds/roles/lifecycle/formulas
  before implementation.
- Preserve OD-05 canonical dictionary/order and no-alias rule unless the owner
  explicitly records a separate decision; preserve OD-11 narrow Forms boundary
  and existing valuation record meanings; no invented fields, scales, roles,
  capabilities, policies or thresholds.
- Tests cover authorization/role mapping, outsider/foreign-tenant denial,
  revocation/regrant, replay/conflict, paging, audit, independent human gate
  where selected, registered-agent denial where applicable, upgrade
  persistence and Candid/bindings diff gate; core/Forms artifact within
  4096 KiB refreshed at merged head.
- Keep migration 720 legacy boundary intact unless a separate owner-approved
  change exists; no legacy table/script/service deletion, no domain
  retirement, no production/cutover/browser acceptance without separate owner
  evidence.

## Non-claims

No option is selected and no read-only vs write decision is made. No new
schema, table, field, role, capability, migration, Candid method, stable-state
entry, policy, human gate, tenant-isolation model, alias mapping, row
migration, import, cutover, rollback window, legacy deletion, script
retirement, domain retirement or production acceptance is approved or claimed
by this proposal. OD-05 and OD-11 are restated only as recorded facts; no
change to them is proposed. No legacy acceptance script, table, function or
evidence is deleted or marked mapped/retired here.
