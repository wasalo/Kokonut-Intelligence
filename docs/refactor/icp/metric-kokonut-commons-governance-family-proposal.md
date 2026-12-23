# Kokonut Commons governance metric family scope proposal (OD-03)

**Status:** owner-selected and implemented (19 Dec 2026); **the seven numeric
formulas are implemented in `kokonut-metric`, `community_veto_enabled` is
selected in [governance, risk-level and tCO2e family proposal](metric-governance-risk-tco2e-family-proposal.md)
pending implementation, and the Metrics domain remains evidence-collection /
owner decision pending.** This
document records source facts, owner questions, confirmed decisions and
implementation evidence for this focused OD-03 family.

Source references:
`schemas/seeds/042_kokonut_commons_governance.sql`,
`schemas/seeds/042_pilot_kokonut_commons_governance.sql`,
`schemas/postgres/041_kokonut_commons_governance.sql`,
`schemas/postgres/035_financial_resilience_and_scaling.sql`,
`schemas/seeds/036_financial_resilience_and_scaling.sql`,
`services/agents/kokonut_commons_agent.py`,
`services/export/reports/commons/kokonut.py`,
`services/export/reports/scope.py`,
`dashboards/metabase/sql/52_anti_capture_governance.sql`,
`dashboards/metabase/sql/53_redistribution_policy.sql`,
`dashboards/metabase/sql/54_federation_mutual_aid.sql`,
`dashboards/metabase/sql/55_algorithmic_redistribution.sql`,
`dashboards/metabase/sql/56_participatory_signal.sql`,
`tests/test_kokonut_commons_governance.py`,
`docs/kokonut-commons-governance.md`,
`docs/refactor/icp/metric-formula-manifest.json`,
`docs/refactor/icp/metric-readiness-classification.md`,
`docs/refactor/icp/metric-retirement-scope.md`,
`rust/crates/kokonut-metric/src/model.rs`.

## Candidate source family

The candidate is the eight seeded metrics in
`schemas/seeds/042_kokonut_commons_governance.sql`. All eight are manifest
class B (source record present; owner metadata pending), `not_ported`, and
have no legacy `services/metrics/calculators` module in the manifest.

| Metric key | Seed formula/expression | Seed unit | Seed validation tests | Seed source tables | Seed frequency |
|---|---|---|---|---|---|
| `anti_capture_policy_count` | `COUNT anti_capture_governance_policy` | count | `policy scope present` | `anti_capture_governance_policy` | quarterly |
| `community_veto_enabled` | `community_veto_enabled` | boolean | `public summary present` | `anti_capture_governance_policy`, `community_governance_mechanism` | quarterly |
| `commons_redistribution_pct` | `commons_allocation_pct` | percentage | `0 <= value <= 100` | `commons_redistribution_policy`, `financial_sustainability_plan` | quarterly |
| `operator_or_community_allocation_pct` | `operator_allocation_pct + local_cooperative_allocation_pct` | percentage | `0 <= value <= 100` | `commons_redistribution_policy` | quarterly |
| `federation_protocol_count` | `COUNT federation_protocol` | count | `safeguards documented` | `federation_protocol` | quarterly |
| `mutual_aid_support_count` | `array_length(mutual_aid_commitments)` | count | `commitment text present` | `federation_protocol` | quarterly |
| `redistribution_mechanism_count` | `COUNT algorithmic_redistribution_mechanism` | count | `privacy safeguards present` | `algorithmic_redistribution_mechanism` | quarterly |
| `participatory_signal_experiment_count` | `COUNT participatory_signal_experiment` | count | `safety boundaries present` | `participatory_signal_experiment` | quarterly |

Seed-record facts across the eight definitions:

- All eight seed `version = 1`, `active = TRUE`, data type `integer` for the
  five count keys, `numeric` for the two percentage keys and `boolean` for
  `community_veto_enabled`, and deprecation policy "Supersede through
  metric_version before changing public interpretation."
- Owners: `Governance Guild` owns `anti_capture_policy_count`,
  `community_veto_enabled`, `federation_protocol_count`,
  `mutual_aid_support_count` and
  `participatory_signal_experiment_count`; `Finance Guild` owns
  `commons_redistribution_pct`, `operator_or_community_allocation_pct` and
  `redistribution_mechanism_count`. All eight are quarterly.
- Report usage: `anti_capture_governance`/`green_paper` for the anti-capture
  count; `anti_capture_governance`/`community_governance` for community
  veto; `redistribution_policy`/`financial_sustainability` for commons
  redistribution; `redistribution_policy` for operator/community allocation;
  `federation_mutual_aid`/`scaling_roadmap` for federation protocols;
  `federation_mutual_aid` for mutual-aid support;
  `algorithmic_redistribution` for redistribution mechanisms; and
  `participatory_signal` for participatory signal experiments.
- Seed inclusion/exclusion rules:
  - `anti_capture_policy_count`: use published policies with public
    summaries; exclude promised DAO mechanisms without policy records.
  - `community_veto_enabled`: use public-safe governance records; exclude
    informal or private veto claims.
  - `commons_redistribution_pct`: use policy-specific allocation percentage;
    do not imply majority allocation unless policy is active and published.
  - `operator_or_community_allocation_pct`: use aggregate allocation
    percentages only; exclude identity-sensitive recipient records.
  - `federation_protocol_count`: use published protocols with anti-extractive
    safeguards; exclude unsupported live network claims.
  - `mutual_aid_support_count`: use public protocol commitments; exclude
    informal private commitments.
  - `redistribution_mechanism_count`: use public mechanisms with privacy
    safeguards; exclude private beneficiary identities and unsupported
    airdrops.
  - `participatory_signal_experiment_count`: use experiments with safety
    boundaries and decision-binding status; exclude harmful, identity-exposing,
    or legally binding claims without review.
- No per-formula ICP formula version, unit scale, rounding mode,
  zero-denominator behavior, boolean value model, period semantics, or
  evidence/consent/verification/publication/retention rules are recorded in the
  seed; those remain owner inputs.

## Legacy source/schema facts

- `schemas/postgres/041_kokonut_commons_governance.sql` defines five source
  tables and five public views:
  - `anti_capture_governance_policy` has nullable `location_id`,
    policy/governance-body names, `policy_scope` vocabulary
    (`farm/guild/dao/network/publication_review/other`), voting method,
    nullable `voting_cap_pct` 0..100, boolean
    `quadratic_or_conviction_enabled`, `one_person_one_vote_enabled`,
    `worker_or_operator_veto_enabled` and `community_veto_enabled` (default
    `FALSE`), Sybil resistance/delegation fields, enforcement mode, public
    summary and lifecycle status. It has no policy date or effective-date
    column beyond audit timestamps. `v_public_anti_capture_governance_policy`
    requires published status, evidence maturity >= 3, non-empty public
    summary and either null location or verified/published
    `farm_registry_record`. The seed's second source table
    `community_governance_mechanism` (defined in schema 039) has only free-text
    `community_veto_rights`, not a boolean column.
  - `commons_redistribution_policy` has nullable `location_id`,
    policy_name/scenario_name, `policy_scope` (including `scenario`),
    `policy_status` vocabulary `proposed/active/paused/superseded/rejected`,
    `revenue_basis` vocabulary, nullable 0..100 allocation percentage columns
    `commons_allocation_pct`, `local_cooperative_allocation_pct`,
    `operator_allocation_pct`, `digital_commons_allocation_pct` and
    `reserve_allocation_pct` (no constraint that the five sum to 100),
    trigger conditions, enforcement mode, audit cadence, public summary and
    lifecycle status. It has no period/date column beyond audit timestamps, and
    its public view `v_public_commons_redistribution_policy` does not filter
    `policy_status` (it only requires published lifecycle status, evidence
    maturity >= 3, non-empty public summary and null location or
    verified/published `farm_registry_record`). `financial_sustainability_plan`
    is defined in `schemas/postgres/035_financial_resilience_and_scaling.sql`
    with `plan_period_start`/`plan_period_end`, `public_goods_allocation_pct`,
    `reinvestment_pct`, public summary and lifecycle status; it has no FK/link
    to a redistribution policy and is not referenced by the seed formula.
  - `federation_protocol` has no `location_id`; it stores protocol name,
    target region, `federation_scope` vocabulary, boolean
    `permissionless_forking_enabled`, local adaptation rights, arrays
    `mutual_aid_commitments`, `shared_infrastructure`,
    `onboarding_requirements` and `anti_extractive_safeguards` (default
    empty), conflict-resolution path, `protocol_status` vocabulary
    `draft/pilot/active/paused/deprecated`, public summary and lifecycle
    status. No date column exists beyond audit timestamps. The public view
    `v_public_federation_protocol` requires published status, maturity >= 3
    and non-empty public summary only (no location/farm-registry gate).
  - `algorithmic_redistribution_mechanism` has nullable `location_id`,
    mechanism name/type, beneficiary scope, allocation formula, funding source,
    eligibility criteria array, `privacy_safeguards` array (default empty),
    `implementation_status` vocabulary
    `proposed/pilot/active/paused/completed/rejected`, enforcement mode,
    summary/public summary and lifecycle status. No date column exists beyond
    audit timestamps. The public view
    `v_public_algorithmic_redistribution_mechanism` requires published status,
    maturity >= 3, non-empty public summary and null location or
    verified/published `farm_registry_record`.
  - `participatory_signal_experiment` has no `location_id`; it stores
    experiment name, `signal_type` vocabulary, governance scope,
    `decision_binding` vocabulary
    `advisory/ratification_required/nonbinding_research/binding_after_review`,
    `experiment_status` vocabulary
    `proposed/pilot/active/completed/paused/rejected`, participation rules,
    moderation policy, `safety_boundaries` array (default empty), public
    summary and lifecycle status. No date column exists beyond audit
    timestamps. The public view `v_public_participatory_signal_experiment`
    requires published status, maturity >= 3 and non-empty public summary only.
- `services/agents/kokonut_commons_agent.py` reads the five public views;
  location-scoped views include location-null rows and network views return all
  rows. It returns counts for anti-capture policies, redistribution policies
  (including active/proposed split), federation protocols, algorithmic
  redistribution mechanisms and participatory signals; it does not compute
  percentage/allocation sums, mutual-aid commitment counts, or a single
  community-veto boolean. Its task writes `ai_summary:draft` only (medium
  risk, non-high-risk).
- `services/export/reports/commons/kokonut.py` reports from the same views
  with explicit scope handling: location-scoped generators require a location
  UUID; federation and participatory signal reports require absent location
  (`network_scope`). It returns counts such as `community_veto_count`,
  `operator_veto_count`, `active_policy_count`,
  `scenario_policy_count`, `permissionless_forking_count`,
  `active_or_pilot_count` and `advisory_count`; it does not compute
  allocation percentages or mutual-aid commitment counts, and its report
  functions accept but do not use `period_start`/`period_end` filters.
  None defines canonical formulas for these eight keys.
- The Metabase dashboards `52_anti_capture_governance.sql` through
  `56_participatory_signal.sql` select stored fields from the public views and
  do not compute these formulas.
- `tests/test_kokonut_commons_governance.py` asserts schema tables/views,
  seed keys, dashboards, pilot-seed flexible policy and unsupported-claim
  exclusions, task catalogue, mocked synthesis counts/status, report
  registration/public-safe scope handling and public-view projections. None
  asserts canonical ICP formula values for these eight keys.

### Decision callouts

- **Non-numeric/value-model key:** `community_veto_enabled` is boolean
  (seed unit and data type `boolean`, validation requiring a public summary)
  and is a direct column on `anti_capture_governance_policy`; the
  seed also names `community_governance_mechanism`, which has only free-text
  `community_veto_rights`. The closed `kokonut-metric` `MetricUnit` enum
  in `rust/crates/kokonut-metric/src/model.rs` currently exposes `percent`,
  `tonnes_per_ha`, `days`, `count`, `months`, `unit_of_metric`, `USD`,
  `USD/farm`, `USD/beneficiary`, `USD/hectare`, `usd_per_acre` and
  `ratio`; it has no boolean unit. Owner must decide the boolean value
  model/encoding, whether the metric is per-policy or an aggregate (for
  example count/any/all), and whether the free-text mechanism field
  participates.
- **Precomputed pass-through and missing schema columns:**
  `commons_redistribution_pct` is a direct pass-through of stored
  `commons_allocation_pct`; `operator_or_community_allocation_pct` sums two
  nullable stored columns with no combined constraint and undefined null
  handling; `mutual_aid_support_count` is `array_length` over a nullable/
  default-empty `TEXT[]` (PostgreSQL returns null for an empty array, while
  the seed validates `value >= 0`); the five count keys have no seed-named
  period/date columns beyond `created_at`/`updated_at`; validation phrases
  such as "safeguards documented", "privacy safeguards present", "safety
  boundaries present" and "policy scope present" are not schema constraints
  (arrays default empty and lifecycle status does not enforce them); the
  seed's `financial_sustainability_plan` source table is external to schema
  041 and unlinked to policies. `community_governance_mechanism` is also
  external (schema 039).
- **Units:** seed units are `count`, `percentage` and `boolean`; the
  registry has `count` and `percent` (not `percentage`) but no boolean
  unit. No unit mapping, boolean encoding, scale or rounding is inferred.
- **Duplicate semantic keys:** `commons_redistribution_pct` overlaps
  `public_goods_allocation_pct` in
  `schemas/seeds/036_financial_resilience_and_scaling.sql` (class A,
  implemented; formula `public_goods_allocation / eligible_revenue * 100`
  over realized cash-flow/value-flow records) while the Commons key is a
  policy/scenario allocation percentage; `community_veto_enabled` overlaps
  `community_governance_mechanism.community_veto_rights` (text) and the
  governance-inclusion/veto rights domain of
  `community_governance_participation_pct` (040) and
  `governance_representation_coverage_pct` (038); `federation_protocol_count`
  and `mutual_aid_support_count` derive from the same
  `federation_protocol` rows (protocol count versus commitment count);
  `anti_capture_policy_count`, `redistribution_mechanism_count` and
  `participatory_signal_experiment_count` are governance row counts over
  distinct tables. Owner must confirm distinctness/shared definitions.

## Candidate scope questions (owner confirmation required)

1. **Family scope and order:** implement all eight keys as one focused family,
   or split out/defer the boolean key (`community_veto_enabled`) pending a
   value model, the allocation keys pending null/sum/policy-status semantics,
   the mutual-aid array count pending aggregation semantics, and/or network-scope
   keys pending period/source rules?
2. **Exact formulas, versions and input representation:** confirm canonical
   expressions, formula versions and input representations for each key:
   whether `community_veto_enabled` is a per-policy boolean pass-through or an
   aggregate over policies/mechanism text; whether each count includes all
   published rows or filters by `policy_status`/`protocol_status`/
   `implementation_status`/`experiment_status` (the seed describes
   "proposed, pilot, or active" mechanisms but its formula is unfiltered
   `COUNT`); whether `mutual_aid_support_count` is per-protocol array length
   or summed across protocols and how empty arrays count; whether
   `commons_redistribution_pct` uses `commons_allocation_pct` directly for
   active/proposed/scenario policies; and how
   `operator_or_community_allocation_pct` handles null components and sums
   above 100.
3. **Unit, scale, rounding and value model:** confirm `count` (integer
   scale), `percentage`/`percent` scale/rounding, and the boolean
   value-model/unit decision or deferral for `community_veto_enabled`; no
   encoding, scaling or rounding is inferred.
4. **Zero and edge behavior:** confirm handling for empty/missing arrays,
   empty-string commitments, null allocation components, combined allocation
   above 100, missing privacy/safeguard/safety fields or public summaries,
   missing policy/experiment statuses, absence of period dates and overflow;
   state whether invalid populations reject as `InvalidInput` or return null.
5. **Period, source and inclusion semantics:** confirm period start/end and
   quarterly windows when tables lack seed period columns (only
   `created_at`/`updated_at` are present); whether period filtering is
   required or not; published status, evidence maturity >= 3, public-summary
   and location/farm-registry view gates; location-null versus network scope;
   `policy_status`/`implementation_status`/`protocol_status`/
   `experiment_status` inclusion; validation-field requirements (privacy
   safeguards, safety boundaries, anti-extractive safeguards, consent
   protocol); and how `financial_sustainability_plan` relates to
   redistribution policies. No period, join or filter is inferred.
6. **Evidence, privacy and gates:** confirm evidence/provenance requirements,
   consent/public-summary eligibility, privacy safeguards for beneficiary and
   group data, independent human verification, reject/rework, replay/conflict,
   paging, cross-tenant isolation, publication and retention for each key;
   private terms, beneficiary identities and unsupported claims must remain
   excluded, and scenario/proposed policies must not read as active
   commitments. Existing metric kernel gates are not assumed to define
   per-key metadata.
7. **Source-record scope:** none of the eight has an ICP source record today;
   confirm whether bounded core source records are needed for inputs (and, if
   so, their minimal fields/bounds/authorization/privacy model) or whether
   formula ports should start with caller-supplied aggregates/pass-through
   values only. No schema, bindings, storage layout, report or legacy deletion
   is proposed here.

## Owner decisions recorded 19 Dec 2026

- **Family scope:** owner selected the seven numeric keys
  (`anti_capture_policy_count`, `federation_protocol_count`,
  `mutual_aid_support_count`, `redistribution_mechanism_count`,
  `participatory_signal_experiment_count`, `commons_redistribution_pct`,
  `operator_or_community_allocation_pct`) for implementation in a separate
  focused PR. `community_veto_enabled` is selected in
  [governance, risk-level and tCO2e family proposal](metric-governance-risk-tco2e-family-proposal.md)
  pending implementation.
- **Count pass-through keys:** existing `count` unit and scale 0:
  - `anti_capture_policy_count`: u64
    `published_anti_capture_policy_count` pass-through; reject output
    overflow.
  - `federation_protocol_count`: u64
    `published_federation_protocol_count` pass-through; reject output
    overflow.
  - `mutual_aid_support_count`: u64
    `public_mutual_aid_commitment_count` pass-through representing summed
    listed commitments across published protocols; empty arrays count 0 at
    source assembly; reject output overflow.
  - `redistribution_mechanism_count`: u64
    `published_redistribution_mechanism_count` pass-through; reject output
    overflow.
  - `participatory_signal_experiment_count`: u64
    `published_participatory_signal_experiment_count` pass-through; reject
    output overflow.
- **Percentage keys:** existing `percent` unit and scale 2 half-even:
  - `commons_redistribution_pct`: u64
    `commons_allocation_pct_hundredths` in exact `10^-2` percent,
    pass-through; reject greater than `10_000` (above 100%); result
    `0..100`.
  - `operator_or_community_allocation_pct`: u64
    `operator_allocation_pct_hundredths` and
    `local_cooperative_allocation_pct_hundredths` in exact `10^-2`
    percent; source assembly maps a null component to 0; sum components and
    reject total greater than `10_000` (above 100%) or overflow; result
    `0..100`.
- **Source-record scope and gates:** formula-only caller-supplied fixed-point
  aggregates; no new ICP core source records, schema changes, public service
  methods, import or reports; no new `MetricUnit`; seed
  published/public-summary/privacy-safeguard/anti-extractive-safeguard/
  safety-boundary/status/period inclusion rules remain source-assembly
  responsibilities; existing metric replay/conflict, independent human
  verification, self-verification denial, consent/public-summary publication,
  paging, cross-tenant isolation and retention gates apply unchanged. Private
  beneficiary identities, private commitments and unsupported claims remain
  excluded from public claims. No legacy deletion and the Metrics domain is
  not retired.

## Formula implementation (19 Dec 2026)

- `kokonut-metric` closed registry adds seven v1 `FormulaId`/`FORMULA_SPECS`
  entries: `AntiCapturePolicyCount` (`anti_capture_policy_count`, count
  scale 0), `FederationProtocolCount` (`federation_protocol_count`, count
  scale 0), `MutualAidSupportCount` (`mutual_aid_support_count`, count
  scale 0), `RedistributionMechanismCount`
  (`redistribution_mechanism_count`, count scale 0),
  `ParticipatorySignalExperimentCount`
  (`participatory_signal_experiment_count`, count scale 0),
  `CommonsRedistributionPct` (`commons_redistribution_pct`, percent scale
  2) and `OperatorOrCommunityAllocationPct`
  (`operator_or_community_allocation_pct`, percent scale 2).
- `MetricInputPayload` adds the seven fixed-point aggregate inputs with
  above-100, sum-overflow and output-overflow rejection, canonical JSON input
  keys and SHA-256 input digests; no new `MetricUnit` and no new public
  service method is added (218 core methods unchanged). Candid/meta and
  generated TypeScript bindings are synced.
- Python-reference differential fixture grows to 162 cases (16 batch-three
  cases covering all seven commons-governance formulas);
  `cargo test --locked -p kokonut-metric` passes 23 unit + 1 differential
  test.
- Core PocketIC test
  `metric_batch_three_matches_confirmed_metadata_and_public_gates` covers all
  seven batch-three formulas, replay/conflict, independent review, public gate,
  invalid inputs and upgrade persistence.
- Budget: manifest-equivalent `kokonut_core` Wasm is **3853.8 KiB** (3,946,339 bytes; **242.2 KiB** headroom under the unchanged 4096 KiB budget), SHA-256 `6a0b5bc4a05b60bce2908696ed971bfed284c036473be6afab667974cd1688e3`.
- Verification: `cargo fmt --all --check`, `cargo clippy --locked -p
  kokonut_core --tests -- -D warnings`, `cargo test --locked -p kokonut-metric`
  (23 unit + 1 differential), `python3 -m pytest tests/test_icp_metric_fixtures.py
  tests/test_icp_contract.py tests/test_icp_retirement_evidence.py
  tests/test_icp_candidate_check_mapping.py -q` (27 passed), frontend
  `npm run typecheck`, `npm test` (262 passed) and `npm run build`,
  retirement evidence/fixture checks, `scripts/check-tracked-secrets.sh`,
  `git diff --check`, and full `./scripts/ci-icp-pocket-ic.sh` exit 0 with all eight manifest/contract artifacts valid, **218 core service methods** and **151 upgrade tests passed (3 ignored)**.

## Non-claims

- This formula implementation does not add source records, schema, import,
  public report, retention policy, legacy deletion or domain retirement.
- No formula, unit mapping, boolean encoding, scale, rounding, duplicate-key
  disposition, confidence/verification threshold, consent, period or threshold
  is inferred.
