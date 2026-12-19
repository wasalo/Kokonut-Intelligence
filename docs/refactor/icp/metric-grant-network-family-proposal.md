# Grant network metric family scope proposal (OD-03)

**Status:** owner-selected and implemented (19 Dec 2026); **both formulas are implemented in `kokonut-metric`, and the Metrics domain remains evidence-collection / owner decision pending.** This document records source facts, owner questions, confirmed decisions and implementation evidence for the focused OD-03 family.

Source references: `schemas/seeds/054_grant_network.sql`,
`schemas/postgres/054_grant_network.sql`,
`schemas/postgres/005_environmental.sql`,
`schemas/postgres/051_gap_closures.sql`,
`services/analytics/grant_network.py`,
`tests/test_grant_network.py`,
`docs/refactor/icp/metric-formula-manifest.json`,
`docs/refactor/icp/metric-readiness-classification.md`,
`docs/refactor/icp/metric-retirement-scope.md`.

## Candidate source family

The candidate is the two seeded metrics in
`schemas/seeds/054_grant_network.sql`. Both are manifest class B (source record
present; owner metadata pending), `not_ported`, and have no legacy
`services/metrics/calculators` module in the manifest.

| Metric key | Seed formula/expression | Seed unit | Seed validation tests | Seed source tables | Seed frequency |
|---|---|---|---|---|---|
| `grant_funding_rate` | `count(funded applications) / count(total applications) * 100` | percentage | `0 <= value <= 100` | `grant_application_history` | annually |
| `network_species_diversity` | `count(distinct species_name) from species_observation across network farms` | count | `value >= 0` | `species_observation`, `network_membership` | quarterly |

Seed-record facts across the two definitions:

- `grant_funding_rate` seeds `data_type = numeric`, owner `Finance Guild`,
  version `1`, active `TRUE`; inclusion "Use published grant application
  records"; exclusion "Exclude draft or rejected records".
- `network_species_diversity` seeds `data_type = integer`, owner
  `Ecology Guild`, version `1`, active `TRUE`; inclusion "Use published
  species observations from network member farms"; exclusion "Exclude
  observations without valid `species_name`".
- Both use deprecation policy "Supersede through metric_version before changing
  public interpretation"; neither records ICP formula version, scale, rounding,
  zero-denominator behavior, period semantics, or evidence/consent/
  verification/publication/retention rules.
- Seed data includes two `grant_application_history` rows (one
  `application_status = 'funded'`, one `submitted`, both lifecycle
  `status = 'published'`), one active regional chapter, and one active
  `founding_member` network membership; it does not seed a species observation
  specific to the chapter/network view.

## Legacy source/schema facts

- `schemas/postgres/054_grant_network.sql` defines:
  - `grant_application_history` with `location_id NOT NULL`,
    `application_date DATE NOT NULL`, `application_status` vocabulary
    `draft/submitted/under_review/approved/rejected/funded/completed/expired`,
    separate lifecycle `status` (default `draft`; no local lifecycle CHECK in
    this migration), cycle fields, requested/awarded amounts, currency, funding
    focus, and metadata/source columns.
  - `regional_chapter` with status `active/inactive/dissolved/merging` and
    type vocabulary; `network_membership` with `location_id`,
    `chapter_id`, join date, membership types
    `member/founding_member/affiliate/observer/partner`, and status
    `active/inactive/suspended/transferred`.
  - `v_public_grant_application_history` requires active location, grant
    lifecycle `status IN ('verified', 'published')`, and a
    verified/published `farm_registry_record`.
  - `v_public_farm_network_summary` counts `total_applications` using
    lifecycle `gah.status IN ('verified', 'published')` but counts
    `funded_applications` using only `application_status = 'funded'` without a
    lifecycle status filter in that subquery; this numerator/denominator filter
    mismatch can diverge from the seed/legacy rate.
  - `v_network_diversity` is a per-chapter view joining active
    `regional_chapter`, active `network_membership` and `location` (no
    location-status or farm-registry filter); its `unique_species_count`
    subquery selects `COUNT(DISTINCT so.species_name)` for observations whose
    `status IN ('verified', 'published')` and whose `location_id` has any
    membership in that chapter, without filtering the membership row's
    `status = 'active'`. It does not produce one network-wide distinct count.
- `schemas/postgres/005_environmental.sql` defines `species_observation`
  with nullable `species_name VARCHAR(255)`, `observation_date DATE NOT NULL`,
  `location_id`, optional `plot_id`, common name/category/count/abundance and
  evidence fields. `schemas/postgres/051_gap_closures.sql` adds lifecycle
  `status` default `draft` with vocabulary
  `draft/submitted/verified/published/rejected`. There is no constraint
  requiring a non-empty or normalized `species_name`.
- `services/analytics/grant_network.py` is an ad-hoc analytics helper, not a
  manifest metric calculator:
  - `compute_grant_history_summary(conn, location_id)` filters lifecycle
    `status IN ('verified', 'published')` (not published-only) for the
    location, groups by `application_status`/`grant_cycle`, counts numerator
    rows with `application_status = 'funded'`, includes every
    verified/published row in the denominator regardless of application status,
    rounds the rate to 2 decimals, and returns `0` when `total_apps = 0`.
    It does not exclude `application_status = 'rejected'` explicitly; such rows
    would sit in the denominator if lifecycle status were verified/published.
  - `compute_network_diversity_summary(conn)` summarizes active chapters and
    active memberships (chapter farm/country counts) and does not count
    species observations or implement `network_species_diversity`.
- `tests/test_grant_network.py` asserts tables/views/constraints, returning
  applicant columns, seed key/pilot/template presence, and fixture outputs for
  the analytics helpers (50% funding-rate fixture from funded/submitted rows;
  chapter/farm/country counts). It does not assert formula value cases for the
  seeded distinct-species metric or status-filter edge cases.

## Candidate scope questions (owner confirmation required)

1. **Family scope and order:** implement both keys as one focused family, or
   split/defer `network_species_diversity` because it spans chapter/membership
   joins, distinct taxonomy semantics, and network-wide versus per-chapter
   aggregation, while `grant_funding_rate` is a single-table ratio?
2. **Exact formulas, versions and inputs:** confirm canonical formula/version
   and inputs. For `grant_funding_rate`, confirm which field and value set
   defines numerator (`application_status = 'funded'` only, or also
   `approved`/`completed`?) and denominator (all qualifying applications;
   whether `submitted/under_review` count; whether application status
   `rejected`/`expired` are excluded or retained), and confirm the lifecycle
   status filter (`published` versus `verified/published`). For
   `network_species_diversity`, confirm whether "network farms" means every
   active membership across all active chapters, per-chapter then unioned, or
   another scope; confirm distinct key and normalization of `species_name`
   (scientific name only, case/whitespace, synonyms, blank values, or fallback
   to common name) and require `species_name` non-empty.
3. **Unit, scale and rounding:** confirm 0-100 percentage scale and rounding
   (legacy rate uses 2 decimals), integer count representation, and whether
   count can be zero when no qualifying observations exist. Confirm whether
   currency/amount fields are inputs at all (the seed formula uses only counts).
4. **Zero and edge behavior:** confirm handling for zero total applications
   (legacy returns `0` versus null/reject), denominator smaller than numerator
   if filters differ (guard that rate stays in `0..100`), zero observations or
   all blank/null `species_name` values (excluded versus zero), duplicate
   memberships/locations, duplicate observations across plots/dates, species
   observed in multiple chapters or inactive/suspended memberships, and
   lifecycle states `submitted/verified` versus `published`.
5. **Period, source and inclusion semantics:** confirm period start/end and
   date basis (`application_date` and/or grant cycle for grants;
   `observation_date` for species; `join_date` membership effective dates),
   reporting cadence (annual/quarterly), whether source filters are published
   only or verified/published, chapter/membership status filters (active-only
   consistently across outer query and subqueries), location/farm-registry
   public-view gating, and whether historical memberships/observations remain
   included after membership status changes. No period or threshold is
   inferred.
6. **Evidence, privacy and gates:** confirm evidence/provenance requirements,
   consent/public-summary eligibility (seed rows carry `source_raw.privacy =
   "public_summary"` but table-level privacy/consent gates vary), independent
   verification, reject/rework, replay/conflict, paging, cross-tenant isolation,
   publication and retention for each key. In particular, confirm whether
   species observations from a network location may be aggregated publicly
   without location-level consent/farm-registry gates and whether sensitive
   species locations require additional protection. Existing metric kernel
   gates are not assumed to define per-key metadata.
7. **Source-record scope:** neither key has an ICP source record today; confirm
   whether bounded core source records are needed for inputs (and, if so, their
   minimal fields/bounds/authorization/privacy model) or whether formula ports
   should start with caller-supplied aggregate counts/distinct values only. No
   schema, bindings, storage layout, report or legacy deletion is proposed here.

## Owner decisions recorded 19 Dec 2026

- **Family scope:** owner selected both seeded keys (`grant_funding_rate` and
  `network_species_diversity`) for implementation in a separate focused PR; no
  key is deferred.
- **`grant_funding_rate`:** existing `percent` unit, scale 2 half-even; u64
  `funded_application_count` / `total_application_count` * 100; reject zero
  total, funded greater than total, and overflow; result `0..100`; only
  `funded` applications enter the numerator as a source-assembly responsibility.
- **`network_species_diversity`:** existing `count` unit, scale 0 pass-through
  of u64 `distinct_species_count`; reject output overflow.
- **Source-record scope and gates:** formula-only caller-supplied fixed-point
  aggregates; no new ICP core source records, schema changes, public service
  methods, import or reports; seed inclusion/exclusion/published/period/evidence
  rules remain source-assembly responsibilities; existing metric
  replay/conflict, independent human verification, self-verification denial,
  consent/public-summary publication, paging, cross-tenant isolation and
  retention gates apply unchanged. No legacy deletion and the Metrics domain
  is not retired.

## Formula implementation (19 Dec 2026)

- `kokonut-metric` closed registry adds two v1 `FormulaId`/`FORMULA_SPECS`
  entries: `GrantFundingRate` (`grant_funding_rate`, percent scale 2 half-even)
  and `NetworkSpeciesDiversity` (`network_species_diversity`, count scale 0)
  using existing `MetricUnit::Percent` and `MetricUnit::Count`.
- `MetricInputPayload` adds `GrantFunding(FundedApplicationCount,
  TotalApplicationCount)` and `NetworkSpeciesDiversity(DistinctSpeciesCount)`
  fixed-point aggregate inputs with zero/above-total/overflow rejection and
  canonical JSON input keys/digests; no new public service method is added
  (218 core methods unchanged). Candid/meta and generated TypeScript bindings
  are synced.
- Python-reference differential fixture grows to 125 cases (30 batch-one cases
  covering all ten batch-one formulas including 4 grant-network cases);
  `cargo test --locked -p kokonut-metric` passes 21 unit + 1 differential test.
- Core PocketIC test
  `metric_batch_one_matches_confirmed_metadata_and_public_gates` covers both
  grant-network formulas, replay, independent review, public gate, invalid
  inputs and upgrade persistence.

- Budget: manifest-equivalent `kokonut_core` Wasm is **3776.5 KiB**
  (3,867,114 bytes; **319.5 KiB** headroom under the unchanged 4096 KiB
  budget), SHA-256
  `ed66bf6913c19db55f61888d5262f2ce848b6e367934aaf508e67e0b93df4399`.
- Verification: `cargo fmt --all --check`, `cargo clippy --locked -p
  kokonut_core --tests -- -D warnings`, `cargo test --locked -p kokonut-metric`
  (21 unit + 1 differential), `python3 -m pytest tests/test_icp_metric_fixtures.py
  tests/test_icp_contract.py tests/test_icp_retirement_evidence.py
  tests/test_icp_candidate_check_mapping.py -q` (27 passed), frontend
  `npm run typecheck` and `npm test` (262 passed), retirement evidence/fixture
  checks, `scripts/check-tracked-secrets.sh`, `git diff --check`, and full
  `./scripts/ci-icp-pocket-ic.sh` exit 0 with all eight manifest/contract
  artifacts valid, **218 core service methods** and **149 upgrade tests passed
  (3 ignored)**.

## Non-claims

- This formula implementation does not add source records, schema, import,
  public report, retention policy, legacy deletion or domain retirement.
- No formula, unit scale, rounding, confidence/verification threshold, consent,
  period or threshold is inferred.
