# Emergency response metric family scope proposal (OD-03)

**Status:** owner-selected and implemented (19 Dec 2026); **the formula is implemented in `kokonut-metric`, and the Metrics domain remains evidence-collection / owner decision pending.** This document records source facts, owner questions, confirmed decisions and implementation evidence for the focused OD-03 family.

Source references: `schemas/seeds/056_emergency_response.sql`,
`schemas/postgres/056_emergency_response.sql`,
`schemas/postgres/298_consent_privacy_p0.sql`,
`services/analytics/emergency_response.py`,
`tests/test_emergency_response.py`,
`docs/refactor/icp/metric-formula-manifest.json`,
`docs/refactor/icp/metric-readiness-classification.md`,
`docs/refactor/icp/metric-retirement-scope.md`.

## Candidate source family

The candidate is the single seeded metric in
`schemas/seeds/056_emergency_response.sql`. It is manifest class B (source
record present; owner metadata pending), `not_ported`, and has no legacy
`services/metrics/calculators` module in the manifest.

| Metric key | Seed formula/expression | Seed unit | Seed validation tests | Seed source tables | Seed frequency |
|---|---|---|---|---|---|
| `emergency_response_time_days` | `avg(recovery_date - detection_date) from emergency_incident where status = resolved` | days | `value >= 0` | `emergency_incident` | quarterly |

Seed-record facts:

- Seeds `version = 1`, `active = TRUE`, data type `numeric`, owner
  `Operations Guild`, inclusion "Use resolved emergency incidents", exclusion
  "Exclude unresolved or escalated incidents", deprecation policy "Supersede
  through metric_version before changing public interpretation."
- The seed description is "Average number of days from incident detection to
  resolution." No ICP formula version, unit scale, rounding mode,
  zero-denominator behavior, period semantics, or evidence/consent/
  verification/publication/retention rules are recorded; those remain owner
  inputs.
- Seed pilot incident: drought detected `2025-09-01`, response deadline
  `2025-09-21`, recovery date `2025-09-22`, status `resolved`, metadata
  privacy `public_summary`.

## Legacy source/schema facts

- `schemas/postgres/056_emergency_response.sql` defines
  `emergency_incident` with `detection_date DATE NOT NULL`,
  `recovery_date DATE` nullable, `response_deadline DATE`, incident type and
  severity vocabularies, and status vocabulary
  `detected/responding/recovering/resolved/escalated` (default `detected`).
  There is no CHECK requiring `recovery_date >= detection_date`, and status is
  the incident-response state, not a separate governance lifecycle.
- The schema also defines `v_public_emergency_incidents` with
  `response_time_days = (recovery_date - detection_date)` when both dates are
  non-null, and `met_deadline` when deadline and recovery date are non-null.
  The migration 056 view filtered locations and optionally farm-registry rows
  but did not require resolved status or privacy metadata.
  `schemas/postgres/298_consent_privacy_p0.sql` replaces the view and requires
  `l.status IN ('active', 'verified', 'published')`, `e.status = 'resolved'`,
  `e.metadata->>'privacy' = 'public_summary'`, and a verified/published
  `farm_registry_record`.
- PostgreSQL `DATE - DATE` is an integer calendar-day difference
  (no time-of-day rounding component); same-day detection and recovery yield
  `0`, and the seed pilot `2025-09-22 - 2025-09-01` yields `21`.
- `services/analytics/emergency_response.py` is an ad-hoc analytics helper, not
  a manifest metric calculator, and conflicts with the seed status filter:
  - `compute_emergency_response_time(conn, location_id)` selects all incidents
    for the location without filtering `status`, `metadata` privacy, or
    public-view gates.
  - It computes `response_days = (recovery_date - detection_date).days` for
    every incident that has both dates regardless of status, and increments
    `resolved_count` for those date-complete rows even when their status is
    `responding`, `escalated`, or another unresolved state. Thus
    "resolved_incidents" in the helper means date-complete incidents, not
    `status = 'resolved'`.
  - A `status = 'resolved'` incident with `recovery_date IS NULL` is omitted
    from the denominator; an escalated/unresolved incident with a recovery date
    is included in the average, contrary to the seed's resolved-only formula and
    escalated exclusion.
  - It returns `avg_response_time_days` rounded to 1 decimal when
    `resolved_count > 0`, otherwise `None` (null), and separately computes
    deadline compliance (not part of this metric's seed formula) rounded to
    1 decimal.
- `tests/test_emergency_response.py` asserts table/view/constraints, migration
  298 resolved/privacy/farm-registry view gates, governed columns, generated
  `response_time_days`/`met_deadline` expressions, seed presence, and
  analytics fixtures. Fixtures include two resolved rows (21 and 8 days) with
  expected average `14.5` and a responding row with no recovery date returning
  null; there is no test covering a non-resolved row that has a recovery date,
  a recovered-before-detected row, or scale/rounding decisions for the ICP
  formula.

## Candidate scope questions (owner confirmation required)

1. **Family scope and order:** implement this single key as a one-metric family
   now, or defer it alongside the blocked configurable-container/grant-network
   families because terminal status, privacy, and date semantics conflict across
   seed, view, and legacy helper?
2. **Exact formulas, versions and inputs:** confirm canonical formula and
   version. Specifically, confirm that only `status = 'resolved'` incidents
   with both `detection_date` and `recovery_date` are included and that
   `escalated` is excluded even if it has a recovery date; confirm whether the
   numerator/denominator uses `recovery_date - detection_date` in calendar days
   and whether the legacy helper's inclusion of any date-complete incident is
   non-canonical. Confirm that deadline compliance is a separate, out-of-scope
   calculation unless the owner says otherwise.
3. **Unit, scale and rounding:** seed unit is `days` (`numeric`); confirm
   calendar-day (DATE subtraction, no time-of-day) whole-day semantics,
   endpoint convention (same-day = 0 days; detection exclusive to recovery), and
   rounding mode/decimal places for the average (legacy rounds to 1 decimal;
   SQL date differences are integers but averages may be fractional).
4. **Zero and edge behavior:** confirm handling when there are no resolved
   incidents with both dates (legacy returns `None`, while a numeric metric
   may reject or return null/0), missing `recovery_date`, `status = 'resolved'`
   with null recovery, recovery date before detection date (negative difference;
   schema has no constraint and seed validation requires `value >= 0`), same-day
   resolution, duplicate incident rows, and extreme date ranges.
5. **Period, source and inclusion semantics:** confirm quarterly period
   definition and which date determines period membership (detection date,
   recovery date, or incident overlap), whether status is evaluated as of report
   time or period end (status can change later), whether all incident
   types/severities/locations are included, and whether the public view's
   location status, `farm_registry_record`, resolved status, and privacy
   metadata gates map to metric source-inclusion gates. No period or threshold
   is inferred.
6. **Evidence, privacy and gates:** confirm evidence/provenance requirements,
   consent/public-summary eligibility and whether privacy metadata is required
   at source, independent verification, reject/rework, replay/conflict, paging,
   cross-tenant isolation, publication and retention for this key. Note the
   public view exposes location coordinates and incident descriptions; confirm
   whether metric outputs need additional privacy constraints. Existing metric
   kernel gates are not assumed to define per-key metadata.
7. **Source-record scope:** this key has no ICP source record today; confirm
   whether a bounded core source record is needed for incidents (and, if so, its
   minimal fields/bounds/authorization/privacy model) or whether the formula
   port should start with caller-supplied incident date/status aggregates only.
   No schema, bindings, storage layout, report or legacy deletion is proposed
   here.

## Owner decisions recorded 19 Dec 2026

- **Family scope:** owner selected `emergency_response_time_days` for
  implementation in a separate focused PR; no key is deferred.
- **`emergency_response_time_days`:** existing `days` unit, scale 4 half-even;
  u64 `total_response_days` / `resolved_incident_count`; reject zero count and
  overflow; source assembly uses only `status = resolved` incidents with both
  detection and recovery dates and whole-day date differences.
- **Source-record scope and gates:** formula-only caller-supplied fixed-point
  aggregates; no new ICP core source records, schema changes, public service
  methods, import or reports; seed inclusion/exclusion/status/period/evidence
  rules remain source-assembly responsibilities; existing metric
  replay/conflict, independent human verification, self-verification denial,
  consent/public-summary publication, paging, cross-tenant isolation and
  retention gates apply unchanged. No legacy deletion and the Metrics domain
  is not retired.

## Formula implementation (19 Dec 2026)

- `kokonut-metric` closed registry adds one v1 `FormulaId`/`FORMULA_SPECS`
  entry: `EmergencyResponseTimeDays` (`emergency_response_time_days`, days
  scale 4 half-even) using existing `MetricUnit::Days`.
- `MetricInputPayload` adds `EmergencyResponseTime(TotalResponseDays,
  ResolvedIncidentCount)` fixed-point aggregate inputs with zero-count/overflow
  rejection and canonical JSON input keys/digests; no new public service method
  is added (218 core methods unchanged). Candid/meta and generated TypeScript
  bindings are synced.
- Python-reference differential fixture grows to 125 cases (30 batch-one cases
  covering all ten batch-one formulas including 4 emergency-response cases);
  `cargo test --locked -p kokonut-metric` passes 21 unit + 1 differential test.
- Core PocketIC test
  `metric_batch_one_matches_confirmed_metadata_and_public_gates` covers the
  emergency-response formula, replay, independent review, public gate, invalid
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
