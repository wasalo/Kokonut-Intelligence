# Remaining score_0_10 metric batch scope proposal (OD-03)

**Status:** owner-selected and implemented (20 Dec 2026); **all six remaining
`score_0_10` formulas are implemented in `kokonut-metric`, and the Metrics
domain remains evidence-collection / owner decision pending.** This document
consolidates the six keys previously deferred from the well-being,
financial-resilience and capital-efficiency families.

Source references: `schemas/seeds/035_holistic_wellbeing.sql`,
`schemas/seeds/036_financial_resilience_and_scaling.sql`,
`schemas/seeds/037_capital_efficiency_and_utility.sql`,
`schemas/postgres/034_holistic_wellbeing.sql`,
`schemas/postgres/035_financial_resilience_and_scaling.sql`,
`schemas/postgres/036_capital_efficiency_and_utility.sql`,
[well-being family proposal](metric-wellbeing-family-proposal.md),
[financial resilience family proposal](metric-financial-resilience-family-proposal.md),
[capital efficiency family proposal](metric-capital-efficiency-family-proposal.md),
[EBF rubric family proposal](metric-ebf-rubric-family-proposal.md),
`docs/refactor/icp/metric-formula-manifest.json`,
`docs/refactor/icp/metric-readiness-classification.md`,
`docs/refactor/icp/metric-retirement-scope.md`.

## Candidate source family

| Metric key | Seed formula/expression | Seed validation tests | Seed source tables | Owner | Frequency |
|---|---|---|---|---|---|
| `benefit_distribution_transparency` | `Published benefit allocation evidence normalized to 0-10` | `0 <= value <= 10`; public summary present | `value_flow_event`, `governance_event`, `participatory_action_record`, `wellbeing_metric_observation` | Finance Guild | quarterly |
| `community_trust_signal` | `Privacy-safe stakeholder feedback balance and review coverage normalized to 0-10` | `0 <= value <= 10`; privacy-safe aggregation | `stakeholder_feedback`, `stakeholder_feedback_review`, `wellbeing_metric_observation` | Impact Guild | quarterly |
| `operator_capability_score` | `Reviewed training, feedback, and practice records normalized to 0-10` | `0 <= value <= 10`; source records reviewed | `wellbeing_metric_observation`, `stakeholder_feedback`, `stakeholder_outcome`, `farm_practice_event` | Impact Guild | quarterly |
| `worker_safety_signal` | `Safety observations and unresolved harm counts normalized to 0-10` | `0 <= value <= 10`; harms reviewed before public use | `stakeholder_feedback`, `participatory_action_record`, `wellbeing_metric_observation` | Impact Guild | quarterly |
| `scaling_readiness_score` | `Roadmap evidence normalized to 0-10` | `0 <= value <= 10`; risk gates documented | `scaling_roadmap_milestone`, `financial_sustainability_plan`, `risk_mitigation_register` | Governance Guild | quarterly |
| `capital_provider_utility_score` | `Reviewer-normalized 0-10 scenario score` | `0 <= value <= 10`; limitations present | `capital_provider_utility_scenario` | Finance Guild | quarterly |

Seed-record facts across the six definitions:

- All six seed `version = 1`, `active = TRUE`, data type `numeric`, unit
  `score_0_10`, frequency quarterly, and deprecation policy "Supersede
  through metric_version before changing public interpretation."
- Report usage: `benefit_distribution_transparency`, `community_trust_signal`
  and `worker_safety_signal` are used by `green_paper` and
  `wellbeing_report`; `operator_capability_score` by `green_paper`,
  `wellbeing_report` and `cids_indicator_report`; `scaling_readiness_score`
  by `scaling_roadmap` and `green_paper`; and
  `capital_provider_utility_score` by `capital_provider_utility` and
  `green_paper`.
- Seed inclusion/exclusion rules:
  - `benefit_distribution_transparency`: use published public-goods,
    value-flow, and governance records; exclude private household-level
    distribution notes.
  - `community_trust_signal`: use aggregate, consent-safe feedback and review
    counts; exclude raw private feedback and household-level observations.
  - `operator_capability_score`: use reviewed or published aggregate records
    only; exclude raw private feedback from public reporting.
  - `worker_safety_signal`: use reviewed safety and harm signals only;
    exclude unreviewed allegations from public claims.
  - `scaling_readiness_score`: use published roadmap milestones and risk
    gates; exclude unsupported unlimited-scaling claims.
  - `capital_provider_utility_score`: use published public-safe utility
    scenarios with limitations; exclude securities-style guaranteed-return
    claims.
- No per-formula ICP formula version, unit scale, rounding mode, zero/
  edge behavior, period semantics, evidence/consent/verification/publication/
  retention metadata, or exact normalization weights/caps/defaults are
  recorded in the seed. These six keys were deferred when the arithmetic keys
  of their families were implemented for that reason.
- Batch-five implemented the existing `MetricUnit::Score0To10`
  (`score_0_10`, scale 1, range 0.0..10.0 represented as 0..100 tenths);
  batch-six reuses that unit rather than adding a new one.

## Owner decisions recorded 20 Dec 2026

- **Family scope:** owner selected all six remaining `score_0_10` keys
  (`benefit_distribution_transparency`, `community_trust_signal`,
  `operator_capability_score`, `worker_safety_signal`,
  `scaling_readiness_score`, `capital_provider_utility_score`) for
  implementation in a separate focused PR.
- **Unit and scale:** reuse existing `MetricUnit::Score0To10` matching legacy
  unit `score_0_10`; all six formulas v1 active with scale 1 and value range
  0.0..10.0 represented as 0..100 tenths. No new unit is added.
- **Stored-score pass-through:** each key takes a u64
  `normalized_score_tenths` caller-supplied governed stored score in exact
  0.1 units and passes it through; reject greater than 100 (above 10.0) or
  output overflow. No recomputation, averaging, weights, caps, defaults,
  rubric-band lookup or raw-input normalization is added in the closed metric
  kernel.
- **Source assembly responsibilities:** privacy-safe aggregation, consent,
  evidence/review gates, published/verified status, source-records-reviewed/
  public-summary/risk-gates-documented/limitations/harms-reviewed privacy and
  review gates, domain/period/quarterly semantics, normalization method and
  report caveats remain source-assembly responsibilities. Raw private feedback,
  household-level observations, unreviewed allegations and securities-style
  guaranteed-return claims remain excluded from public claims.
- **Source-record scope and gates:** formula-only caller-supplied fixed-point
  scores; no new ICP core source records, schema changes, public service
  methods, import or reports; existing metric replay/conflict, independent
  human verification, self-verification denial, consent/public-summary
  publication, paging, cross-tenant isolation and retention gates apply
  unchanged. No legacy deletion and the Metrics domain is not retired.

## Formula implementation (20 Dec 2026)

- `kokonut-metric` closed registry adds six v1 `FormulaId`/`FORMULA_SPECS`
  entries reusing existing `MetricUnit::Score0To10` (`score_0_10`, scale 1):
  `BenefitDistributionTransparency`, `CommunityTrustSignal`,
  `OperatorCapabilityScore`, `WorkerSafetySignal`,
  `ScalingReadinessScore` and `CapitalProviderUtilityScore`.
- `MetricInputPayload` adds six fixed-point score inputs, each u64
  `normalized_score_tenths`, with above-10.0 and overflow rejection, canonical
  JSON input keys and SHA-256 input digests; no recomputation, averaging,
  weights, caps, defaults, rubric-band lookup or raw-input normalization is
  added; no new unit and no new public service method (226 core methods
  unchanged). Candid/meta and generated TypeScript bindings are synced.
- Python-reference differential fixture grows to 208 cases (12 batch-six cases
  covering all six score formulas); `cargo test --locked -p kokonut-metric`
  passes 26 unit + 1 differential test.
- Core PocketIC test
  `metric_batch_six_matches_confirmed_metadata_and_public_gates` covers all
  six batch-six formulas, replay/conflict, independent review, public gate,
  invalid inputs and upgrade persistence.
- Budget: manifest-equivalent `kokonut_core` Wasm is **4032.5 KiB**
  (4,129,325 bytes; **63.5 KiB** headroom under the unchanged 4096 KiB
  budget), SHA-256
  `5f9e2d8b4827d70b68dc293344524084746e43b5d54ba421985e33d8e2168cea`.
- Verification: `cargo fmt --all --check`, `cargo clippy --locked -p
  kokonut_core --tests -- -D warnings`, `cargo test --locked -p kokonut-metric`
  (26 unit + 1 differential), `python3 -m pytest
  tests/test_icp_metric_fixtures.py tests/test_icp_contract.py
  tests/test_icp_retirement_evidence.py
  tests/test_icp_candidate_check_mapping.py -q` (27 passed), frontend
  `npm run typecheck`, `npm test` (262 passed) and `npm run build`,
  retirement evidence/fixture checks, `scripts/check-tracked-secrets.sh`,
  `git diff --check`, and full `./scripts/ci-icp-pocket-ic.sh` exit 0 (226
  core service methods, batch-six metric and worker-safety tests passed, 154
  upgrade tests passed (3 ignored)).

## Non-claims

- This formula implementation does not add source records, schema, import,
  public report, retention policy, legacy deletion or domain retirement.
- No formula, normalization weights/range, unit scale, rounding, confidence/
  verification threshold, consent, period or threshold is inferred beyond the
  recorded owner decisions.
