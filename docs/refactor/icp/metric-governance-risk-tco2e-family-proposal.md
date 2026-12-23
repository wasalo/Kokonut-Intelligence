# Governance, risk-level and tCO2e metric family scope proposal (OD-03)

**Status:** owner-selected and implemented (23 Dec 2026); **four deferred
formulas (`community_veto_enabled`, `pseudonymous_participation_enabled`,
`landlord_dependency_risk_level`, `fossil_energy_displacement_estimate`) are
implemented in `kokonut-metric`, the remaining 2 keys are selected in
[organic readiness and wallet retention family proposal](metric-organic-wallet-family-proposal.md)
pending implementation, and the Metrics domain remains evidence-collection /
owner decision pending.** This document records source facts, confirmed owner
decisions and implementation evidence for the selected keys.

Source references:
`schemas/seeds/042_kokonut_commons_governance.sql`,
`schemas/postgres/041_kokonut_commons_governance.sql`,
`schemas/seeds/038_commons_liberation_and_stewardship.sql`,
`schemas/postgres/037_commons_liberation_and_stewardship.sql`,
`schemas/seeds/039_gnh_alignment_and_inclusion.sql`,
`schemas/postgres/038_gnh_alignment_and_inclusion.sql`,
`schemas/postgres/028_carbon_framework.sql`,
`docs/refactor/icp/metric-kokonut-commons-governance-family-proposal.md`,
`docs/refactor/icp/metric-commons-liberation-family-proposal.md`,
`docs/refactor/icp/metric-gnh-family-proposal.md`,
`docs/refactor/icp/metric-formula-manifest.json`,
`docs/refactor/icp/metric-readiness-classification.md`,
`docs/refactor/icp/metric-retirement-scope.md`.

## Candidate source family

The candidate is four deferred definitions across three seed families:
`community_veto_enabled` (042 Kokonut Commons governance),
`pseudonymous_participation_enabled` and `landlord_dependency_risk_level` (038
Commons liberation), and `fossil_energy_displacement_estimate` (039 GNH
alignment/inclusion). All four were manifest class B (source record present;
owner metadata pending), `not_ported` with no ICP formula entry.

| Metric key | Seed formula/expression | Seed unit | Seed validation tests | Seed source tables |
|---|---|---|---|---|
| `community_veto_enabled` | `community_veto_enabled` | `boolean` | `public summary present` | `anti_capture_governance_policy`, `community_governance_mechanism` |
| `pseudonymous_participation_enabled` | `pseudonymous_participation_enabled` | `boolean` | `value in true,false` | `governance_inclusion_observation` |
| `landlord_dependency_risk_level` | `Reviewer-assessed risk level` | `risk_level` | `risk in low,medium,high,critical,unknown` | `land_stewardship_commitment`, `tenure_rights_assessment` |
| `fossil_energy_displacement_estimate` | `renewable_kwh * fossil_grid_or_generator_factor` | `tCO2e` | `value >= 0`, `methodology documented` | `renewable_energy_plan`, `ghg_emission_factor` |

Seed and schema facts:

- All four seed `version = 1`, `active = TRUE`, quarterly frequency, and
  deprecation policy "Supersede through metric_version before changing public
  interpretation." Owners are `Governance Guild` for the first three and
  `Climate Guild` for `fossil_energy_displacement_estimate`; all four have
  data type `boolean`, `text` or `numeric` as recorded above.
- `community_veto_enabled`: use public-safe governance records; exclude
  informal or private veto claims. `anti_capture_governance_policy` stores
  boolean `community_veto_enabled` default `FALSE` with public view requiring
  published status, evidence maturity >= 3 and a public summary;
  `community_governance_mechanism` has only free-text `community_veto_rights`.
- `pseudonymous_participation_enabled`: use published governance inclusion
  observations; exclude anonymous participation that bypasses safety or
  accountability gates. `governance_inclusion_observation` stores nullable
  boolean `pseudonymous_participation_enabled` default `FALSE` with public view
  requiring published status, evidence maturity >= 3, a public summary and
  location/farm registry gating; legacy reports count true rows.
- `landlord_dependency_risk_level`: use reviewed tenure and stewardship
  evidence; exclude legal conclusions without source evidence.
  `land_stewardship_commitment` stores `landlord_dependency_risk VARCHAR(50)`
  constrained to `low/medium/high/critical/unknown` (nullable) alongside
  `tenure_rights_assessment_id` and public summary/status gates; no computed
  risk column exists.
- `fossil_energy_displacement_estimate`: use conservative estimates and
  publish implementation status; exclude carbon-credit claims without
  third-party verification. `renewable_energy_plan` stores precomputed
  `fossil_displacement_estimate_co2e_tonnes NUMERIC(14,6)` >= 0 and
  `implementation_status`, but no `renewable_kwh` or factor columns and no
  link to `ghg_emission_factor`; `ghg_emission_factor` stores
  `emission_factor NUMERIC(12,6)` documented as kg CO2e per unit with `unit`
  including `kwh`. No computation links the plan and factor tables in schema.
- No per-formula ICP scale, rounding, boolean/risk encoding, period, evidence,
  consent, verification, publication or retention metadata is recorded beyond
  the confirmed owner decisions below. No legacy calculator module maps these
  four keys in the manifest.

## Owner decisions recorded 23 Dec 2026

- **Family scope:** owner selected all four keys for implementation in a
  separate focused PR, adding new metric units `MetricUnit::Boolean` (code
  `boolean`, scale 0), `MetricUnit::RiskLevel` (code `risk_level`, scale 0) and
  `MetricUnit::TonnesCo2Equivalent` (code `tCO2e`, scale 6).
- **`community_veto_enabled`:** `MetricUnit::Boolean` scale 0; u64 flag
  `community_veto_enabled` 0/1 pass-through; reject values greater than 1.
- **`pseudonymous_participation_enabled`:** `MetricUnit::Boolean` scale 0; u64
  flag `pseudonymous_participation_enabled` 0/1 pass-through; reject values
  greater than 1.
- **`landlord_dependency_risk_level`:** `MetricUnit::RiskLevel` scale 0; u64
  `risk_level_code` pass-through with code mapping `0=unknown`, `1=low`,
  `2=medium`, `3=high`, `4=critical`; reject values greater than 4;
  source/report layer maps labels.
- **`fossil_energy_displacement_estimate`:** `MetricUnit::TonnesCo2Equivalent`
  scale 6; u64 `renewable_kwh_scaled` exact `10^-4` kWh and u64
  `fossil_emission_factor_kg_per_kwh_scaled` exact `10^-6` kg CO2e/kWh;
  compute half-even `renewable_kwh_scaled * factor_scaled / 10_000_000` and
  output scale 6 tCO2e; zero allowed; overflow rejects.
- **Source-record scope and gates:** formula-only caller-supplied values/flags;
  no new ICP core source records, schema changes, public service methods,
  import or reports; existing metric replay/conflict, independent human
  verification, self-verification denial, consent/public-summary publication,
  paging, cross-tenant isolation and retention gates apply unchanged.
  Published/public-summary gates, tenure/stewardship evidence, plan/factor
  methodology, planned versus implemented status, third-party verification and
  report label mapping remain source-assembly responsibilities. No legacy
  deletion and the Metrics domain is not retired.
- **Deferred keys:** the remaining 2 keys (`organic_readiness_score` and
  `wallet_retention`) are selected in
  [organic readiness and wallet retention family proposal](metric-organic-wallet-family-proposal.md)
  pending implementation.

## Formula implementation (23 Dec 2026)

- `kokonut-metric` closed registry adds `MetricUnit::Boolean` (code `boolean`,
  scale 0), `MetricUnit::RiskLevel` (code `risk_level`, scale 0) and
  `MetricUnit::TonnesCo2Equivalent` (code `tCO2e`, scale 6) plus four v1
  `FormulaId`/`FORMULA_SPECS` entries: `CommunityVetoEnabled`,
  `PseudonymousParticipationEnabled`, `LandlordDependencyRiskLevel` and
  `FossilEnergyDisplacementEstimate`.
- `MetricInputPayload` adds four fixed-point aggregate inputs with flag,
  risk-code and overflow rejection, canonical JSON keys and SHA-256 input
  digests; no new public service method (226 core methods unchanged).
  Candid/meta and generated TypeScript bindings are synced.
- Python-reference differential fixture grows to 402 cases (14 batch-twenty
  cases covering all four formulas); `cargo test --locked -p kokonut-metric`
  passes 40 unit + 1 differential test.
- Core PocketIC test
  `metric_batch_twenty_matches_confirmed_metadata_and_public_gates` covers all
  four batch-twenty formulas, replay/conflict, independent review, public gate,
  invalid inputs and upgrade persistence.
- Budget: manifest-equivalent `kokonut_core` Wasm is **4448.6 KiB**
  (4,555,414 bytes; **671.4 KiB** headroom under the owner-raised 5120 KiB
  budget), SHA-256
  `58ed682fed132e3005bb7f6fc9bbda497564ba3a1527a6d394493e0749f8c019`.
- Verification: `cargo fmt --all --check`, `cargo clippy --locked -p
  kokonut-metric --tests -- -D warnings`, `cargo clippy --locked -p
  kokonut_core --tests -- -D warnings`, `cargo test --locked -p
  kokonut-metric` (40 unit + 1 differential), `python3 -m pytest
  tests/test_icp_contract.py tests/test_icp_metric_fixtures.py
  tests/test_icp_retirement_evidence.py
  tests/test_icp_candidate_check_mapping.py -q` (27 passed), frontend
  `npm run typecheck`, `npm test` (262 passed) and `npm run build`,
  retirement evidence/fixture checks, `scripts/check-tracked-secrets.sh`,
  `git diff --check`, and full `./scripts/ci-icp-pocket-ic.sh` exit 0 (226
  core service methods, batch-twenty metric test passed, 168 upgrade tests
  passed (3 ignored)).

## Non-claims

- This owner-selected scope record does not implement code, schema, formulas,
  Candid/bindings, import, public report, retention policy, legacy deletion or
  domain retirement.
- No formula, unit conversion, unit scale, rounding, confidence/verification
  threshold, consent, period or threshold is inferred beyond the recorded
  owner decisions.
