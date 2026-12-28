# Forms of Capital canister (Phase 7)

**Status:** `kokonut_forms` canister scaffold + canonical dictionary +
valuation registry and human-gated lifecycle + capacity assessments,
diversion observations, capture-risk records + valuation and all-record JSON
exports + PocketIC tests.
**Production and owner acceptance are separate increments.** The control
plane now has a Forms route; reporting is a bounded page summary, not a global
total or financial aggregation. Export manifests bind the exact JSON payload
returned to the caller. No credit, reward, token, payment, external provider,
or production claim.

## Boundary and authority

- `kokonut_core` remains the canonical identity/organization/membership
  authority. `configure_forms_canister` is controller-only; `forms_authorize`
  is callable only by the configured Forms canister principal.
- `kokonut_forms` stores `CORE_CANISTER` in stable ID 4. The Forms controller
  configures the core principal with `forms_configure_core_canister`.
- Every protected Forms read/write calls `forms_authorize` as an inter-canister
  **update** (inter-canister queries are unsupported) with
  `(organization_id, location_id, principal)`. Core validates the organization,
  location, and membership and returns `Owner`, `Member`, or `NotFound`.
- Forms maps the returned role through `kokonut-policy` capabilities:
  `ManageRegistry` for valuation creation, `ReadRegistry` for reads, and
  `ReviewEvidence` for lifecycle transitions. A Member can read and review but
  cannot create valuations in this increment.
- Verification, rejection, rework, and publication additionally require the
  kernel's `reviewer != created_by` check. An owner-created valuation can be
  reviewed and published by a Member; a Member cannot review their own record.
  Publication requires a verified record and a publisher who is not the
  creator.
- The role is point-in-time. Forms writes only in the callback of that
  authorization call, with no further await before the local write. There is
  no Forms-local membership registry or dual authority.
- Idempotent replay is authorized **before** the receipt is read. A removed
  Member cannot replay a prior lifecycle decision or export payload; after a
  new grant, the same receipt is replayable again. Receipts are not a second
  membership authority.
- Core and Forms controllers are operational roles, not valuation reviewers.
  Lifecycle verification/publication will require independent human review in
  a later increment.
- Phase 9 Forms capital summary reporting adds an append-only analytics trust
  boundary: Forms stable ID **10** stores the configured Analytics canister
  principal (`forms_configure_analytics_canister` controller-only; getter
  `forms_analytics_canister`); only that caller can invoke
  `forms_analytics_capital_summary(organization_id, location_id, principal)`,
  which re-checks the requester through core `forms_authorize` requiring
  `ReadRegistry` (core now rejects registered agents) and returns bounded
  per-family JSON metadata rows (first 512 raw records per family; valuations
  Verified/Published only; no descriptions/evidence/source/actor fields). See
  [Forms capital summary reporting](forms-capital-summary-reporting.md).

## Stable state

| ID | Contents |
|---:|---|
| 0 | valuations keyed by `valuation:{organization_id}:{location_id}:{valuation_key}` |
| 1 | idempotency receipts |
| 2 | append-only audit events |
| 3 | audit sequence counter |
| 4 | configured core canister principal |
| 5 | capacity assessments |
| 6 | diversion observations |
| 7 | capture-risk records |
| 8 | valuation export manifests + exact JSON payloads |
| 9 | all-record domain export manifests + exact JSON payloads |
| 10 | configured Analytics canister principal |

All records use `kokonut-storage` versioned CBOR envelopes. No production
state migration is claimed.

## Candid surface

- `forms_configure_core_canister(principal)` / `forms_core_canister()`:
  controller-only core trust configuration.
- `forms_configure_analytics_canister(principal)` /
  `forms_analytics_canister()`: controller-only analytics trust configuration
  with Forms audit `forms_analytics_canister_configured`.
- `forms_analytics_capital_summary(organization_id, location_id, principal)`:
  Analytics-canister-only bounded metadata snapshot of the four forms record
  families at one location (JSON metadata rows; no formulas/aggregation).
- `forms_list_capital_forms()`: public canonical eight Forms of Capital in
  source order, with key, display name, and sort order.
- `forms_create_valuation(input, idempotency_key)`: owner-only create, exact
  replay returns the original, changed input conflicts, duplicate id is
  `AlreadyExists`, audit appended once.
- `forms_get_valuation(organization_id, location_id, valuation_key)` and
  `forms_list_valuations(organization_id, location_id, after, limit)`: bounded
  member/owner reads through core delegation. The cursor is the last returned
  `valuation_key`.
- `forms_create_export_manifest(input, idempotency_key)` returns a bounded
  valuation-only JSON page. `forms_list_export_manifests(...)` lists those
  manifests. These remain the valuation-only export methods.
- `forms_create_domain_export_manifest(input, idempotency_key)` returns one
  exact JSON payload covering valuations, capacity assessments, diversion
  observations, and capture-risk records. The limit applies **per record
  family**; each family has an independent cursor and a manifest window
  (`count`, `first_key`, `last_key`, `next_after_key`).
  `forms_list_domain_export_manifests(...)` lists only all-record manifests.
- Both export paths authorize `ReadRegistry` before replay, bind the exact
  payload with SHA-256, reject changed-input replays and duplicate manifest
  ids, and survive upgrade. Export payloads are size-checked before stable
  insertion rather than allowed to trap on an oversized record.
- `forms_list_audit(after_sequence, limit)`: controller-only Forms audit.
- `forms_storage_state()`: record version bounds.

## Control-plane route

- `/ops/forms` is registered in General Operations.
- `VITE_KOKONUT_FORMS_CANISTER_ID` configures the Forms canister. The page
  reuses the authenticated core agent for the Forms actor; there is no second
  identity or session.
- The screen lists the canonical forms, creates draft valuations, applies
  verify/reject/rework/publish actions, creates/lists capacity assessments,
  diversion observations, and capture-risk records, and shows a bounded report
  page. Numeric fields use the canister's scaled integers/nanoseconds; no
  units, rounding, or display conversion is invented.
- The export section creates valuation-only and all-record JSON manifests,
  shows the exact payload and SHA-256 digest, lists stored manifests, and can
  apply the returned per-family next cursors. It displays JSON only; it does
  not create binary media or an external file.
- `formsData.test.ts` covers the typed data layer (including all-record export
  and non-valuation record delegation) and route registration;
  `npm run typecheck`, `lint`, `test`, and the control-plane build gate the
  frontend slice. Browser screenshot verification is not claimed here.

## Evidence

- Manifest artifacts (Phase 9 combined Traceability + Forms local
  manifest-equivalent measurements): `kokonut_forms` **907,083 bytes / 885.8
  KiB** (26 methods), `kokonut_core` **5,278,376 bytes / 5154.7 KiB**, analytics
  **1,023,869 bytes / 999.9 KiB** (23 methods); all below the current **8192
  KiB** owner-approved budget. Earlier Phase 7 values (1029.3 KiB Forms /
  4062.4 KiB core) were historical.
- PocketIC installs core + Forms on one application subnet, configures both
  trust directions, creates organization/location/member in core, and proves:
  - canonical eight forms in order;
  - owner create, member/outsider denial, replay, changed-input conflict,
    duplicate id;
  - member reads, outsider/foreign-location denial, vector paging;
  - audit with no replay duplicate;
  - Forms upgrade persistence for valuation, receipt, and audit;
  - revoked member lifecycle/export replay denial and replay after re-grant;
  - all-record export counts, independent cursors, exact JSON digest, replay,
    manifest paging, upgrade persistence, and `forms_domain_export_manifest_created`
    audit;
  - successor controller reads the Forms audit.
  - Phase 9 Forms capital summary: controller-only analytics trust
    configuration, registered-agent/outsider/caller denial, verified/published
    valuation inclusion vs draft/rejected exclusion, all four families,
    canonical digests, Private-only/public-null, replay/conflict/duplicate,
    generic-kind rejection, metadata-only snapshot/export gates and Forms/
    analytics upgrade persistence (analytics canister
    `forms_capital_summary.rs`).
- `scripts/ci-icp-pocket-ic.sh` builds all three canisters, checks each
  contract and Candid endpoint, and runs the workspace tests.

## Not claimed

- No production acceptance. Reporting counts are page-scoped; no global
  totals, financial aggregation, or impact formula is claimed. Export payloads
  are JSON text bounded by the record size limit, not binary media or an
  external file. Verification/publication are human-gated and are not
  performed by an agent. Browser screenshots are not claimed for this
  increment.
- No local membership, organization, or location authority. If core delegation
  fails, Forms returns `NotFound` and writes nothing.
- No cross-canister atomicity or permanent authorization guarantee. Role
  changes in core apply to the next Forms authorization call.
- No live provider, chain, token, credit, reward, media, private pilot data,
  or production deployment.

## Links

- [Canister boundary measurements](canister-boundary-measurements.md)
- [Architecture decisions](architecture-decisions.md)
- [Domain retirement + production rollout package](domain-retirement.md)
- [Phase 6 plan](phase-6-plan.md)