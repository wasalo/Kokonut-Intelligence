# Owner decision packet — Phase 8

**Status:** owner responses recorded through 26 Dec 2026; Phase 9 preparation
refreshed 28 Dec 2026; domain retirement decisions remain pending / owner-only.
No agent may fill a domain retirement decision (`proceed / repeat-evidence /
defer / stop`), approve a production gate, or record production acceptance.
This packet consolidates the remaining owner inputs into one place; the linked
domain evidence documents remain the source for exact gaps and evidence.
**Phase 9 direction (26 Dec 2026):** owner approved the
[Phase 9 pilot acceptance and release readiness plan](phase-9-pilot-acceptance-plan.md),
including remaining Phase 8 slice scope packets, authorized bounded reporting
implementation, deferred OD-02 browser acceptance, crypto/operational
readiness and chain/import preparation inputs; domain retirement decisions are
recorded domain by domain. No production acceptance, live/real-data action,
legacy deletion or retirement is authorized.

**Baseline:** `develop` after Phase 7, the domain retirement evidence tranche
(#249–#265), and the first focused gap-fix PRs (#266–#269). `kokonut-adelphi`
remains canonical; no Kisumu source-of-truth restoration is included.

**Phase 9 preparation baseline (28 Dec 2026):** `develop` after docs-only #512
at `898d5b724b517750b9ff4fca73c748ea3be58960` (source tree unchanged from #511
merge `271a6630ccd30e13e458cc52df3d6f24dfd9abee`); current reviewed-head
baseline and all `PENDING` owner
fields are in [Phase 9 readiness inputs](phase-9-readiness-inputs.md),
[owner input manifest](phase-9-owner-input-manifest.md),
[owner decision forms](phase-9-owner-decision-forms.md) and
[synthetic import rehearsal](phase-9-synthetic-import-rehearsal.md).

## 1. How to use this packet

1. Answer only the sections the owner is ready to decide; leave the rest
   `pending`.
2. For per-domain retirement decisions, use the existing allowed values:
   `proceed`, `repeat-evidence`, `defer`, or `stop`.
3. For required inputs (canonical source exports, browser pass, metadata,
   review evidence), record the supplied artifact, decision or explicit
   deferral with date and owner.
4. Update the linked domain evidence document and the
   [cutover and evidence ledger](cutover-and-ledger.md) in the same PR that
   records the decision. Never repoint historical run IDs.
5. No decision in this packet authorizes legacy deletion, hidden dual-write,
   live provider/chain calls, production deployment, or controller transfer.

## 2. Per-domain retirement decisions

Current state for all ten domains: **evidence-collection / owner decision:
pending**. Blocking gap registers remain in each linked document.

| Domain | Evidence document | Current blocker themes | Owner decision |
|---|---|---|---|
| Farm operations | [farm-operations.md](retirement/farm-operations.md) | OD-06 selected fields/draft-edit/role mapping implemented; Field Collector use-gate kept import owner scope (G4 closed); G5 reporting/export/analytics explicit deferral recorded 25 Dec 2026 in [farm operations reporting/consumer disposition](farm-operations-reporting-consumer-disposition.md) (legacy reports/exports/projections/dashboards/consumers reference; no parity/cutover/retention change; G5 deferred-owner-decision); remaining G1 extras (outputs/reported metrics/source_raw/updated_by/submitted_at/unlisted) explicitly owner-deferred 26 Dec 2026 under OD-06/OD-04 and G6 owner acceptance keeping signed-in Orca gate open/deferred recorded 26 Dec 2026 in [farm deferred extras/G6 disposition](farm-operations-deferred-extras-g6-disposition.md) (rendered tests/anonymous captures functional only; no browser acceptance or UI cutover); consumer cutover and signed-in Orca pass remain open | pending |
| Inventory + harvest | [inventory-harvest.md](retirement/inventory-harvest.md) | Unit aliases OD-07 approved; IH1 inventory attributes, IH2 harvest notes/evidence hashes and IH3 HarvestHandlingRecord implemented 23 Dec 2026; IH4 role mapping recorded; IH5 reporting/consumer deferred; IH6 Orca pass open | pending |
| Traceability | [traceability.md](retirement/traceability.md) | R6 batch lifecycle, R1 bounded batch fields, R2 bounded custody fields, R3 bounded quality measurements, R4 bounded non-chain certificate metadata and R5 provenance mapping/location_name implemented; R7 reporting/consumer scope deferred; Orca pass | pending |
| True cost + controls | [true-cost.md](retirement/true-cost.md) | T5 living-wage, worker-safety, materiality and LCA bounded core records implemented; GRI indicator Option B reporting-only/deferred; legacy valuation/observation fields; Gateway/analytics/report consumers; Orca pass | pending |
| 8 Forms of Capital | [forms-capital.md](retirement/forms-capital.md) | Canonical/legacy dictionary discrepancy (G6); legacy capital fields/reports/consumers; Orca pass | pending |
| Governance + strategy | [governance-strategy.md](retirement/governance-strategy.md) | Broader legacy governance/Delphi/strategy surfaces and role scopes; G4 reporting/export/analytics/cockpit/dashboard explicit deferral recorded 26 Dec 2026 in [governance/strategy reporting/consumer disposition](governance-strategy-reporting-consumer-disposition.md) (legacy outputs/consumers reference under OD-04; no reporting/export/cockpit parity, consumer cutover or retention/TTL change; G4 deferred-owner-decision); G1/G2/G3 mapping-only deferral recorded 26 Dec 2026 in [governance + strategy G1/G2/G3 mapping disposition](governance-strategy-g1-g2-g3-mapping-disposition.md) (legacy tactical/extension-learning/role-proposal/definition-mutation, strategy/Delphi flows and permissions/consumer cutover legacy reference; existing role mapping recorded only; no new role templates/grants/OIDC rewrite/consumer cutover; G1/G2/G3 deferred-owner-decision); G5 remain open; Orca pass | pending |
| Analytics + reporting | [analytics-reporting.md](retirement/analytics-reporting.md) | AR1/AR3/AR4 disposition recorded 26 Dec 2026 in [analytics reporting OD-04 export/consumer disposition](analytics-reporting-od04-export-consumer-disposition.md) (AR1/G1 legacy views/reports/source-digest lineage reference; AR3/G3 legacy generators/workers/artifacts reference; no field/digest mapping, binary/R2/object write, URL fetch, spreadsheet bridge, generator worker or export-manifest parity; AR4/G4 consumers legacy reference/owner-gated with no cutover; G1/G3 deferred-owner-decision, G4 partially-decided with browser gate open); AR2/G2 and AR5 docs-only mapping/deferral recorded 26 Dec 2026 in [analytics reporting AR2/AR5 disposition](analytics-reporting-ar2-ar5-disposition.md) (existing role/scope mapping recorded only; legacy Gateway reporting/export route scopes, reporting-reader roles/curated views, consent/privacy resolver and data-governance rules legacy reference/deferred; AR5 port-needed/partial candidate checks reference/deferred; no new role template/location grant/OIDC rewrite/consent schema/resolver/redaction/retention rule, script port or deletion; G2 deferred-owner-decision, AR5 owner-deferred); G4 browser gate open; Orca pass | pending |
| Workflows + providers | [workflows-providers.md](retirement/workflows-providers.md) | W2 status mapping and W1 delivered_at_ns implemented for OD-12; W5 mapping-only recorded 24 Dec 2026; W4 schedule definition fields explicitly owner-deferred 25 Dec 2026; W6 observability/reporting explicitly owner-deferred 25 Dec 2026 (legacy metrics/dashboards reference; no telemetry/reporting parity); completion metadata (W3) explicitly owner-deferred 26 Dec 2026 in [W3 completion metadata disposition](workflows-w3-completion-metadata-disposition.md) (legacy completion/timing/error/log/heartbeat fields reference; no core field/raw logs/heartbeat/per-attempt history); live providers explicitly deferred (sandbox-only); Orca pass | pending |
| Supervised agents | [supervised-agents.md](retirement/supervised-agents.md) | SA3 mapping-only recorded 25 Dec 2026 in [role capability mapping](supervised-agents-role-capability-mapping.md) (legacy ai_summary scopes, worker identities/readers, worker CLI receipt-gated writes and worker task attribution/request/result receipts map to existing controller/owner-delegation/human-review capabilities; no standalone worker identity model/credentials/role template/location grant; worker receipts/attempt history deferred); SA5 provenance/reporting explicitly owner-deferred 25 Dec 2026 in [SA5 provenance/reporting disposition](supervised-agents-sa5-provenance-reporting-disposition.md) (G4 deferred-owner-decision); SA6 consumer/browser mapping-only recorded 25 Dec 2026 in [SA6 consumer/browser disposition](supervised-agents-sa6-consumer-browser-disposition.md) (consumer/rollback mapping recorded; all consumers legacy reference/owner-gated; no cutover/deletion; G5 Orca gate remains open under OD-02); owner acceptance keeping G5 open/deferred under OD-02 recorded 26 Dec 2026 in [supervised agents G5 browser acceptance disposition](supervised-agents-g5-browser-acceptance-disposition.md) (rendered tests functional only; no browser acceptance/UI cutover); SA1 explicit deferral recorded 25 Dec 2026 in [SA1 domain agents disposition](supervised-agents-sa1-domain-agents-disposition.md) (G1 deferred-owner-decision); SA4 mapping/disposition recorded 25 Dec 2026 in [SA4 safety disposition](supervised-agents-sa4-safety-write-boundary-disposition.md) (legacy safety policies/collections/triggers/source-reader/write-boundary inventory remain legacy reference/deferred; core closed rules/human gates unchanged; G3 deferred-owner-decision; no new policy/threshold/trigger/role/test ported); SA2 explicit deferral recorded 25 Dec 2026 in [SA2 task/provenance disposition](supervised-agents-sa2-task-provenance-disposition.md) (legacy task/AI-summary/source-reference/result-replay/risk fields remain legacy reference; core AgentTask/AgentProvenance/AgentAction unchanged; no new field/type/bounds/digest); only G5 Orca gate remains open under OD-02 | pending |
| Metrics | [metrics.md](retirement/metrics.md) | Full 141-key coverage: 141 implemented, 0 `not_ported`; classification A141/B0/C1 0/C2 0; flow, bio-factory, financial-resilience, model-validation, open-source capitalist scaling, economic and social enhancement, batch-one, batch-two, batch-three, batch-four, batch-five, batch-six, batch-seven, batch-eight, batch-nine, batch-ten, batch-eleven, batch-twelve, batch-thirteen, batch-fourteen, batch-fifteen, batch-sixteen, batch-seventeen, batch-eighteen, batch-nineteen, batch-twenty and batch-twenty-one families implemented; all 141 seeded keys implemented; remaining per-key metadata/scale/rounding unknowns; calculators/helpers; reporting; Orca pass | pending |

## 3. Cross-domain owner inputs

### OD-01 — Canonical real-source exports and mappings

- **Status:** owner disposition recorded 17 Dec 2026 — keep synthetic Adelphi fixtures only for this batch; real canonical source exports/checksums/mappings/dry-run evidence remain owner-gated/private; no private data committed. **Owner update (26 Dec 2026):** deferral posture confirmed in [owner-only gates deferral posture](owner-only-gates-deferral-posture.md) — synthetic fixtures only; real exports/checksums/mappings remain owner-gated/private; no new real-data, checksum, row-count or mapping claim. **Preparation refresh (28 Dec 2026):** synthetic rehearsal re-run at the current head and structured per-domain owner input manifest prepared; all real-source owner fields remain `PENDING — owner input` and no real-source authorization is implied.
- **Affected domains:** all ten.
- **Needed input per domain/source:** authoritative source id, source version,
  checksum, row count, tenant/location scope, field/target mapping, duplicate
  and conflict handling, private-data boundary, and the owner-approved dry-run,
  independent approval, apply, reconciliation, rollback/tombstone and replay
  evidence required by the domain evidence documents.
- **Current baseline:** synthetic Adelphi fixtures only under
  `tests/fixtures/icp-retirement/adelphi/`, refreshed 28 Dec 2026 at
  `develop` `898d5b72` (all ten synthetic fixtures valid; `kokonut-import`
  kernel drill passing; see
  [synthetic rehearsal](phase-9-synthetic-import-rehearsal.md)); real source
  exports are not present and must not be committed if private. The
  [owner input manifest](phase-9-owner-input-manifest.md) records every
  per-domain real-source field as `PENDING — owner input`.
- **References:** [retirement README](retirement/README.md),
  [domain retirement plan](domain-retirement-plan.md) §2 and §6,
  [owner-only gates deferral posture](owner-only-gates-deferral-posture.md),
  [synthetic import rehearsal](phase-9-synthetic-import-rehearsal.md),
  [owner input manifest](phase-9-owner-input-manifest.md).

### OD-02 — Signed-in Orca browser pass

- **Status:** owner disposition recorded 17 Dec 2026 — keep signed-in Orca browser gate open; accept existing rendered/PocketIC coverage without browser acceptance claim; human passkey/biometric pass remains open. **Owner update (19 Dec 2026):** explicit batch deferral recorded for all ten domains for the current migration batch on 19 Dec 2026; the gate stays open and no browser-acceptance claim is made. **Owner update (26 Dec 2026):** farm operations G6 owner acceptance keeping signed-in Orca gate open/deferred recorded in [farm deferred extras/G6 disposition](farm-operations-deferred-extras-g6-disposition.md); rendered tests/anonymous captures remain functional evidence only; no browser acceptance or UI cutover. **Owner update (26 Dec 2026):** supervised agents G5 owner acceptance keeping signed-in Orca gate open/deferred recorded in [supervised agents G5 browser acceptance disposition](supervised-agents-g5-browser-acceptance-disposition.md); rendered tests/anonymous captures remain functional evidence only; no browser acceptance or UI cutover. **Owner-only gate confirmation (26 Dec 2026):** current deferral posture confirmed in [owner-only gates deferral posture](owner-only-gates-deferral-posture.md) — gate remains open/deferred for all ten domains; rendered/PocketIC coverage and anonymous captures remain functional evidence only; no signed-in capture, browser acceptance, human passkey/biometric pass, UI cutover or consumer cutover.
- **Affected domains:** all ten where browser/user workflow evidence remains
  open (farm operations, inventory + harvest, traceability, true cost, Forms,
  governance + strategy, analytics + reporting, workflows + providers,
  supervised agents, metrics).
- **Needed input:** the owner completes the signed-in route/role/workflow pass
  in Orca Internal Browser at the recorded head, including owner/member,
  review-separation, denial/error and relevant workflow states; or explicitly
  records acceptance of the existing rendered/PocketIC coverage with the
  browser gate left open. Current posture keeps the gate open/deferred; any
  future acceptance/cutover requires owner-run pass or separate owner-approved
  PR with exact scope and rollback window.
- **Current baseline:** partial anonymous/config/error Orca route evidence is in
  [browser-acceptance.md](browser-acceptance.md); the earlier local Firefox
  sign-in result is supplemental only and not Orca acceptance.
- **References:** [browser-acceptance.md](browser-acceptance.md),
  [browser acceptance runbook](browser-acceptance-runbook.md),
  [phase-7 acceptance package](phase-7-acceptance-package.md) §4,
  [owner-only gates deferral posture](owner-only-gates-deferral-posture.md).

### OD-03 — Metrics 141-key authoritative metadata

- **Status:** flow-family metadata confirmed 16 Dec 2026 and implemented
  (`first_time_through_yield_pct`, `governed_lead_time_days`,
  `rework_rate_pct`); bio-factory family selected and metadata/source-record
  scope confirmed 18 Dec 2026 in
  [bio-factory records and metrics scope](bio-factory-records-and-metrics-scope.md)
  for six formulas and five phased minimal source records; all five source
  records (`BioRecipe`, `BioFactoryBatch`, `BioInputProvenance`,
  `BioFactoryDistribution`, `BioFactoryQualityTest`) and all six bio-factory
  formulas implemented 18 Dec 2026; financial-resilience family selected and
  five-formula metadata confirmed 18 Dec 2026 in
  [financial resilience family proposal](metric-financial-resilience-family-proposal.md);
  all five financial-resilience formulas implemented 18 Dec 2026 and
  `scaling_readiness_score` implemented 20 Dec 2026; model-validation family
  selected and two-formula metadata confirmed 19 Dec 2026 in
  [model validation family proposal](metric-model-validation-family-proposal.md),
  all two model-validation formulas implemented 19 Dec 2026; open-source
  capitalist scaling family selected and eight-formula metadata confirmed
  19 Dec 2026 in
  [open-source capitalist scaling family proposal](metric-open-source-scaling-family-proposal.md),
  all eight open-source capitalist scaling formulas implemented 19 Dec 2026;
  economic and social enhancement family selected and two-formula metadata
  confirmed 19 Dec 2026 in
  [economic and social family proposal](metric-economic-social-family-proposal.md),
  all two economic and social enhancement formulas implemented 19 Dec 2026; EBF baseline reconciliation added four previously omitted `032_ebf_rubric.sql` keys on 19 Dec 2026 (141-key baseline);
  capital-efficiency arithmetic family (five keys; `capital_provider_utility_score`
  implemented 20 Dec 2026) and clean trio (configurable containers 2, grant
  network 2, emergency response 1) selected with metadata confirmed 19 Dec 2026
  in [capital efficiency family proposal](metric-capital-efficiency-family-proposal.md),
  [configurable containers family proposal](metric-configurable-containers-family-proposal.md),
  [grant network family proposal](metric-grant-network-family-proposal.md) and
  [emergency response family proposal](metric-emergency-response-family-proposal.md),
  all ten formulas implemented 19 Dec 2026; batch-two demand-simple 4 and
  well-being arithmetic/count 3 selected with metadata confirmed 19 Dec 2026
  in [demand analysis family proposal](metric-demand-analysis-family-proposal.md)
  and [well-being family proposal](metric-wellbeing-family-proposal.md),
  all seven formulas implemented 19 Dec 2026; batch-three Kokonut commons
  governance numeric 7 selected with metadata confirmed and implemented
  19 Dec 2026 in
  [Kokonut commons governance family proposal](metric-kokonut-commons-governance-family-proposal.md)
  (`community_veto_enabled` deferred pending value-model/unit and
  per-policy-vs-aggregate decisions); batch-four commons liberation numeric 6
  selected with metadata confirmed 19 Dec 2026 in
  [commons liberation family proposal](metric-commons-liberation-family-proposal.md)
  (`pseudonymous_participation_enabled` and `landlord_dependency_risk_level`
  deferred pending value-model/unit decisions), all six formulas implemented
  19 Dec 2026; batch-five EBF rubric scorecard 8 selected with metadata
  confirmed 19 Dec 2026 in
  [EBF rubric family proposal](metric-ebf-rubric-family-proposal.md) (new
  `score_0_10` unit scale 1; stored-score pass-through; no recomputation or
  rubric-band lookup), all eight formulas implemented 19 Dec 2026; **owner
  update (20 Dec 2026):** batch-six six remaining `score_0_10` keys
  (`benefit_distribution_transparency`, `community_trust_signal`,
  `operator_capability_score`, `worker_safety_signal`,
  `scaling_readiness_score`, `capital_provider_utility_score`) selected with
  confirmed metadata in [batch-six score
  proposal](metric-score-batch-six-family-proposal.md) (reuse `score_0_10`
  unit scale 1; stored-score pass-through; no recomputation, averaging,
  weights or normalization), all six formulas implemented 20 Dec 2026;
  **owner update (20 Dec 2026):** batch-seven GNH family
  (`gnh_alignment_score`, `cultural_preservation_activity_count`,
  `local_language_access_coverage_pct`, `renewable_energy_share_pct`,
  `vulnerable_group_access_coverage_pct`,
  `foundational_wellbeing_score`, `peace_and_safety_signal`) selected with
  confirmed metadata in [GNH family proposal](metric-gnh-family-proposal.md)
  (three `score_0_10` stored-score pass-throughs, one count pass-through,
  three percent scale 2 half-even ratios), all seven formulas implemented
  20 Dec 2026; `fossil_energy_displacement_estimate` deferred pending
  `tCO2e` unit/factor metadata; **owner update (21 Dec 2026):** batch-eight
  regenerative outcomes family (`tree_survival_rate_pct`,
  `community_governance_participation_pct`,
  `adaptive_stewardship_action_completion_pct`,
  `replication_readiness_score`, `hectares_restored`) selected with confirmed
  metadata in [regenerative outcomes family proposal](metric-regenerative-outcomes-family-proposal.md)
  (three percent scale 2 half-even ratios, one `score_0_10` stored-score
  pass-through, new `hectares` scale 4 stored-area pass-through), all five
  formulas implemented 21 Dec 2026; `species_diversity_delta` and
  `soil_carbon_delta_t_ha` deferred pending metadata; **owner update
  (21 Dec 2026):** batch-nine ecological modeling family
  (`ecological_interaction_count`, `trophic_balance_index`,
  `energy_flow_efficiency_pct`, `population_stability_index`; count scale 0
  pass-through, ratio scale 4 half-even, percent scale 2 half-even average,
  new `index` scale 4 half-even) selected with confirmed metadata in
  [ecological modeling family proposal](metric-ecological-modeling-family-proposal.md),
  all four formulas implemented 21 Dec 2026; **owner update (21 Dec 2026):**
  batch-ten ecological modeling v2 family (`pest_outbreak_probability`,
  `biocontrol_effectiveness_pct`, `labor_efficiency_kg_per_hour`,
  `resource_intensity_index`; two percent scale 2 half-even averages, new
  `kg_per_hour` scale 4 half-even, existing `index` scale 4 half-even)
  selected with confirmed metadata in [ecological modeling v2 family
  proposal](metric-ecological-modeling-v2-family-proposal.md), all four
  formulas implemented 21 Dec 2026; **owner update (21 Dec 2026):**
  batch-eleven gap closures family (`yield_delta_kg`,
  `species_richness_per_ha`, `rainfall_irrigation_delta_mm`; new `kg` scale 4
  signed difference, new `species_per_ha` scale 2 half-even ratio, new `mm`
  scale 2 signed difference) selected with confirmed metadata in [gap closures
  family proposal](metric-gap-closures-family-proposal.md), all three formulas
  implemented 21 Dec 2026; **owner update (21 Dec 2026):** batch-twelve
  remaining gaps family (`leaf_litter_rate_kg_per_day`,
  `feed_conversion_ratio`, `decomposition_rate_pct_per_day`,
  `predation_rate_per_day`, `token_rewards_per_epoch`,
  `reward_calibration_score`; new `kg_per_day` scale 4 half-even average,
  existing `ratio` scale 4 half-even, new `percentage_per_day` scale 2
  half-even average, new `events_per_day` scale 4 half-even, new
  `token_amount` scale 8 pass-through, new `score_0_1` scale 4
  pass-through) selected with confirmed metadata in [remaining gaps family
  proposal](metric-remaining-gaps-family-proposal.md), all six formulas
  implemented 21 Dec 2026; **owner update (21 Dec 2026):** batch-thirteen
  organic/tree/financial clean three keys (`organic_input_compliance_pct`,
  `tree_density_per_ha`, `discount_rate_pct`; Percent scale 2 half-even
  ratio, new `trees_per_hectare` scale 2 half-even ratio, Percent scale 4
  pass-through bounded 0 < value <= 50) selected with confirmed metadata in
  [organic/tree/financial family proposal](metric-organic-tree-financial-family-proposal.md),
  all three formulas implemented 21 Dec 2026; **owner update (21 Dec 2026):**
  batch-fourteen IF efficiency family (`water_use_efficiency_kg_m3`,
  `energy_use_efficiency_kg_kwh`, `fertilizer_use_efficiency_kg_kg`,
  `pesticide_intensity_kg_ha`, `nutrient_use_efficiency_pct`,
  `biological_control_pct`, `chemical_use_reduction_pct`; new
  `kg/m³`/`kg/kWh`/`kg/kg`/`kg/ha` scale 4 half-even and Percent scale 2
  half-even ratios) selected with confirmed metadata in [IF efficiency family
  proposal](metric-if-efficiency-family-proposal.md), all seven formulas
  implemented 21 Dec 2026; **owner update (21 Dec 2026):** batch-fifteen
  demand-analysis leftovers (`buyer_pipeline_value`,
  `demand_seasonality_index`, `buyer_diversification_score`; existing
  `ratio` scale 4 half-even, existing `USD` scale 2 pass-through, new
  `score` scale 2 difference) selected with confirmed metadata in
  [demand analysis family proposal](metric-demand-analysis-family-proposal.md),
  all three formulas implemented 21 Dec 2026; **owner update (22-23 Dec 2026):**
  batch-sixteen legacy 000 currency family (`crop_revenue`,
  `net_crop_revenue`, `direct_crop_cost`, `allocated_shared_cost`, `crop_noi`,
  `baseline_revenue`, `baseline_asset_value`, `baseline_cash_flow`,
  `baseline_cost`, `value_flowed`; existing `USD` scale 2 pass-through of u64
  aggregate cents, signed i64 baseline pass-through, and checked signed
  `net_crop_revenue`/`crop_noi` differences) selected with confirmed metadata
  in [legacy 000 currency family proposal](metric-legacy-000-currency-family-proposal.md),
  all ten formulas implemented 23 Dec 2026; `wallet_retention` was deferred
  pending count-versus-rate semantics and is now selected in
  [organic readiness and wallet retention family proposal](metric-organic-wallet-family-proposal.md);
  **owner update (23 Dec 2026):** batch-seventeen
  legacy 000 non-currency family (`digital_lego_usage`, `biodiversity_delta`,
  `attestation_coverage`, `operating_margin_pct`; existing `count` scale 0 and
  `percent` scale 2 half-even contracts) selected with confirmed metadata in
  [legacy 000 non-currency family proposal](metric-legacy-000-non-currency-family-proposal.md),
  all four formulas implemented 23 Dec 2026; **owner update (23 Dec 2026):**
  batch-eighteen financial enhancements family (`irr_pct`, `npv_usd`,
  `modified_irr_pct`; bounded 2..=6 period signed USD-cent cash-flow vectors
  with exact rational rounding; existing `USD` scale 2 and `percent` scale 4)
  selected with confirmed metadata in
  [financial enhancements family proposal](metric-financial-enhancements-family-proposal.md),
  all three formulas implemented 23 Dec 2026; **owner update (23 Dec 2026):**
  batch-nineteen regenerative and IF-efficiency deferred family
  (`soil_carbon_delta_t_ha`, `species_diversity_delta`, `land_productivity_usd_ha`,
  `ipm_compliance_score`; existing `tonnes_per_ha`/`USD/hectare`/`score` units
  plus new `delta` scale 4) selected with confirmed metadata in
  [regenerative and IF-efficiency deferred family proposal](metric-regenerative-if-deferrals-family-proposal.md),
  all four formulas implemented 23 Dec 2026; **owner update (23 Dec 2026):**
  batch-twenty governance/risk-level/tCO2e family (`community_veto_enabled`,
  `pseudonymous_participation_enabled`, `landlord_dependency_risk_level`,
  `fossil_energy_displacement_estimate`; new `boolean`/`risk_level` scale 0 and
  `tCO2e` scale 6 units) selected with confirmed metadata in
  [governance, risk-level and tCO2e family proposal](metric-governance-risk-tco2e-family-proposal.md),
  all four formulas implemented 23 Dec 2026; **owner update (23 Dec 2026):**
  batch-twenty-one final two keys (`organic_readiness_score` and
  `wallet_retention`; existing `score` scale 2 stored-score pass-through and
  `percent` scale 2 half-even ratio) selected with confirmed metadata in
  [organic readiness and wallet retention family proposal](metric-organic-wallet-family-proposal.md),
  all two formulas implemented 23 Dec 2026; no canonical key remains unported;
  no formula port beyond the confirmed
  flow, bio-factory,
  financial-resilience, model-validation, open-source capitalist scaling,
  economic and social enhancement, batch-one, batch-two, batch-three,
  batch-four, batch-five, batch-six, batch-seven, batch-eight, batch-nine,
  batch-ten, batch-eleven, batch-twelve, batch-thirteen, batch-fourteen,
  batch-fifteen, batch-sixteen, batch-seventeen, batch-eighteen, batch-nineteen,
  batch-twenty and batch-twenty-one families is implemented yet.
- **Affected domain:** Metrics (with downstream analytics/reporting).
- **Needed input per key:** canonical metric key, formula version, exact
  expression and source, source tables/records, source version, period
  start/end semantics, aggregation, inclusion/exclusion rules, unit, scale,
  rounding, data type, validation bounds, evidence/provenance, privacy/consent,
  public-summary eligibility, verification, reject/rework, replay/conflict,
  paging, cross-tenant isolation, publication and retention requirements.
- **Current baseline:** owner selected Option A — full 141-key coverage after the 19 Dec 2026 EBF baseline reconciliation; 141 keys
  are implemented, 0 remain `not_ported` (the six bio-factory keys, all five
  source records and all six formulas are implemented; all five
  financial-resilience formula keys, both model-validation formula keys, all
  eight open-source capitalist scaling formula keys, both economic and social
  enhancement formula keys, all ten batch-one formula keys, all seven
  batch-two formula keys, all seven batch-three numeric commons-governance
  formula keys, all six batch-four numeric commons-liberation formula keys
  and all eight batch-five EBF rubric score formula keys are implemented;
  the six remaining `score_0_10` keys were implemented on 20 Dec 2026 in
  [batch-six score proposal](metric-score-batch-six-family-proposal.md);
  the seven batch-seven GNH keys were implemented on 20 Dec 2026 in
  [GNH family proposal](metric-gnh-family-proposal.md);
  the five batch-eight regenerative keys were implemented on 21 Dec 2026 in
  [regenerative outcomes family proposal](metric-regenerative-outcomes-family-proposal.md);
  the four batch-nine ecological modeling keys were implemented on 21 Dec 2026
  in [ecological modeling family proposal](metric-ecological-modeling-family-proposal.md);
  the four batch-ten ecological modeling v2 keys were implemented on 21 Dec
  2026 in
  [ecological modeling v2 family proposal](metric-ecological-modeling-v2-family-proposal.md);
  the three batch-eleven gap closures keys were implemented on 21 Dec 2026
  in [gap closures family proposal](metric-gap-closures-family-proposal.md);
  the six batch-twelve remaining gaps keys were implemented on 21 Dec 2026
  in [remaining gaps family proposal](metric-remaining-gaps-family-proposal.md);
  the three batch-thirteen organic/tree/financial keys were implemented on
  21 Dec 2026 in
  [organic/tree/financial family proposal](metric-organic-tree-financial-family-proposal.md);
  the seven batch-fourteen IF efficiency keys were implemented on 21 Dec
  2026 in [IF efficiency family proposal](metric-if-efficiency-family-proposal.md);
  the three batch-fifteen demand-analysis leftover keys were implemented on
  21 Dec 2026 in
  [demand analysis family proposal](metric-demand-analysis-family-proposal.md);
  the ten batch-sixteen legacy 000 currency keys were selected with metadata
  confirmed on 22 Dec 2026 in
  [legacy 000 currency family proposal](metric-legacy-000-currency-family-proposal.md),
  all ten formulas implemented on 23 Dec 2026; the four batch-seventeen legacy
  000 non-currency keys were selected with metadata confirmed on 23 Dec 2026
  in [legacy 000 non-currency family proposal](metric-legacy-000-non-currency-family-proposal.md),
  all four formulas implemented on 23 Dec 2026; the three batch-eighteen
  financial enhancements keys were selected with metadata confirmed on 23 Dec
  2026 in [financial enhancements family proposal](metric-financial-enhancements-family-proposal.md),
  all three formulas implemented on 23 Dec 2026; the four batch-nineteen
  regenerative/IF deferred keys were selected with metadata confirmed on 23 Dec
  2026 in [regenerative and IF-efficiency deferred family proposal](metric-regenerative-if-deferrals-family-proposal.md),
  all four formulas implemented on 23 Dec 2026; the four batch-twenty
  governance/risk-level/tCO2e keys were selected with metadata confirmed on
  23 Dec 2026 in [governance, risk-level and tCO2e family proposal](metric-governance-risk-tco2e-family-proposal.md),
  all four formulas implemented on 23 Dec 2026; the two batch-twenty-one
  organic readiness and wallet retention keys were selected with metadata
  confirmed on 23 Dec 2026 in
  [organic readiness and wallet retention family proposal](metric-organic-wallet-family-proposal.md),
  all two formulas implemented on 23 Dec 2026; no remaining keys need metadata
  confirmation or disposition);
  unknowns remain `UNKNOWN` and no metadata may be invented.
- **References:** [metric retirement scope](metric-retirement-scope.md),
  [metric formula manifest](metric-formula-manifest.md),
  [metric readiness classification](metric-readiness-classification.md),
  [bio-factory records and metrics scope](bio-factory-records-and-metrics-scope.md),
  [financial resilience family proposal](metric-financial-resilience-family-proposal.md)
  (owner-selected five formulas implemented; `scaling_readiness_score`
  implemented per batch-six),
  [model validation family proposal](metric-model-validation-family-proposal.md)
  (owner-selected two formulas),
  [open-source capitalist scaling family proposal](metric-open-source-scaling-family-proposal.md)
  (owner-selected eight formulas),
  [economic and social family proposal](metric-economic-social-family-proposal.md)
  (owner-selected two formulas),
  [capital efficiency family proposal](metric-capital-efficiency-family-proposal.md)
  (owner-selected five arithmetic formulas; `capital_provider_utility_score`
  implemented per batch-six),
  [configurable containers family proposal](metric-configurable-containers-family-proposal.md)
  (owner-selected two formulas),
  [grant network family proposal](metric-grant-network-family-proposal.md)
  (owner-selected two formulas),
  [emergency response family proposal](metric-emergency-response-family-proposal.md)
  (owner-selected one formula),
  [EBF rubric family proposal](metric-ebf-rubric-family-proposal.md)
  (owner-selected eight stored-score pass-through formulas implemented; new `score_0_10` unit),
  [batch-six score proposal](metric-score-batch-six-family-proposal.md)
  (owner-selected six remaining `score_0_10` stored-score pass-through keys
  implemented),
  [demand analysis family proposal](metric-demand-analysis-family-proposal.md)
  (owner-selected four arithmetic plus three leftover demand formulas all implemented),
  [well-being family proposal](metric-wellbeing-family-proposal.md)
  (owner-selected three arithmetic/count formulas; four scores implemented per
  batch-six),
  [Kokonut commons governance family proposal](metric-kokonut-commons-governance-family-proposal.md)
  (owner-selected seven numeric formulas implemented; `community_veto_enabled` deferred),
  [commons liberation family proposal](metric-commons-liberation-family-proposal.md)
  (owner-selected six numeric formulas implemented; boolean and risk-level keys deferred),
  [GNH family proposal](metric-gnh-family-proposal.md)
  (owner-selected seven GNH keys implemented;
  `fossil_energy_displacement_estimate` deferred pending tCO2e/factor
  metadata),
  [regenerative outcomes family proposal](metric-regenerative-outcomes-family-proposal.md)
  (owner-selected five regenerative outcomes keys implemented;
  `species_diversity_delta` and `soil_carbon_delta_t_ha` deferred),
  [ecological modeling family proposal](metric-ecological-modeling-family-proposal.md)
  (owner-selected four ecological modeling keys implemented),
  [ecological modeling v2 family proposal](metric-ecological-modeling-v2-family-proposal.md)
  (owner-selected four ecological modeling v2 keys implemented),
  [gap closures family proposal](metric-gap-closures-family-proposal.md)
  (owner-selected three gap closures keys implemented),
  [remaining gaps family proposal](metric-remaining-gaps-family-proposal.md)
  (owner-selected six remaining gaps keys implemented),
  [organic/tree/financial family proposal](metric-organic-tree-financial-family-proposal.md)
  (owner-selected three keys implemented; four keys deferred),
  [IF efficiency family proposal](metric-if-efficiency-family-proposal.md)
  (owner-selected seven keys implemented; two keys deferred),
  [legacy 000 currency family proposal](metric-legacy-000-currency-family-proposal.md)
  (owner-selected ten legacy 000 currency keys implemented 23 Dec 2026;
  `wallet_retention` deferred at the time and now selected in
  [organic readiness and wallet retention family proposal](metric-organic-wallet-family-proposal.md)),
  [legacy 000 non-currency family proposal](metric-legacy-000-non-currency-family-proposal.md)
  (owner-selected four legacy 000 non-currency keys implemented 23 Dec 2026),
  [financial enhancements family proposal](metric-financial-enhancements-family-proposal.md)
  (owner-selected three financial enhancement keys implemented 23 Dec 2026),
  [regenerative and IF-efficiency deferred family proposal](metric-regenerative-if-deferrals-family-proposal.md)
  (owner-selected four deferred keys implemented 23 Dec 2026),
  [governance, risk-level and tCO2e family proposal](metric-governance-risk-tco2e-family-proposal.md)
  (owner-selected four deferred keys implemented 23 Dec 2026),
  [organic readiness and wallet retention family proposal](metric-organic-wallet-family-proposal.md)
  (owner-selected final two keys implemented 23 Dec 2026).

**Owner update (23 Dec 2026, Phase 8 Wave 0):** all 141 seeded metric keys are
implemented with final evidence at #419/#420. Owner confirmed in the
[Phase 8 domain closure plan](phase-8-domain-closure-plan.md) that residual G2
source-field unknowns are non-blocking for formula implementation, and that the
20 legacy calculator modules and 221 ad hoc helpers remain reference-only with
no deletion and no automatic canonical mapping. G4 reporting/export and G5
signed-in Orca browser gates remain open; Metrics domain retirement remains
owner-only pending.

### OD-04 — Reporting, export, retention and artifact disposition

- **Status:** owner disposition recorded 17 Dec 2026 — mapping docs only for reporting/export/artifact disposition; legacy reports/exports/dashboards remain reference, no reporting parity migration, TTL/retention/legal-hold threshold, binary media or R2/object write. **Owner update (19 Dec 2026):** minimal batch posture confirmed — mapping docs only, legacy reports/exports/dashboards reference, ClickHouse TTL pruning disabled, metadata-only export manifests, no binary/R2/object writes, and no retention/legal-hold threshold approved yet. **Owner update (26 Dec 2026):** AR2/G2 and AR5 docs-only mapping/deferral recorded in [analytics reporting AR2/AR5 disposition](analytics-reporting-ar2-ar5-disposition.md): existing role/scope mapping recorded only; legacy Gateway reporting/export route scopes, reporting-reader roles/curated views, consent/privacy resolver and data-governance rules legacy reference/deferred; AR5 port-needed/partial candidate checks reference/deferred; no new role template/location grant/OIDC rewrite/consent schema/resolver/redaction/retention rule, script port or deletion; G2 deferred-owner-decision, AR5 owner-deferred; G4 browser gate remains open under OD-02. **Owner-only gate confirmation (26 Dec 2026):** current deferral posture confirmed in [owner-only gates deferral posture](owner-only-gates-deferral-posture.md) — mapping docs only/minimal retention; legacy reports/exports/dashboards reference; TTL pruning disabled; no threshold, binary/R2/object write, URL fetch, dashboard cutover, reporting parity or legacy deletion. **Owner update (26 Dec 2026, Phase 9 reporting authorization):** owner authorized bounded reporting implementation for remaining Forms, Metrics, Inventory, Traceability, True cost and Workflows reporting/consumer gaps in [phase-9 plan](phase-9-pilot-acceptance-plan.md); prior mapping-only posture is superseded for those bounded reporting slices, while exact report/projection/reader/export scope requires separate owner scope packets; retention/TTL/legal-hold thresholds, binary media/R2/object writes, URL fetch, live exports, production monitoring and reporting parity/cutover remain owner-gated and no threshold is approved.
- **Affected domains:** analytics + reporting, metrics, farm operations,
  inventory + harvest, traceability, true cost, Forms, workflows + providers,
  supervised agents.
- **Needed input:** concrete reporting implementation scope per domain
  (Forms, Metrics, Inventory, Traceability, True cost, Workflows) authorized
  for scope packets under Phase 9; metadata-only ICP export-manifest
  boundaries and any selected report/projection/reader/export slices;
  retention/TTL/legal-hold policy; any future selected reporting-reader/
  consent/privacy mapping or candidate-check port (AR2/G2 and AR5 are
  deferred 26 Dec 2026; G4 browser gate remains open under OD-02).
- **Constraints:** no binary media, R2/object writes, automatic TTL pruning or
  invented retention threshold is enabled by this packet.
- **References:** [analytics-reporting.md](retirement/analytics-reporting.md)
  G2/G3, [analytics reporting AR2/AR5 disposition](analytics-reporting-ar2-ar5-disposition.md),
  [candidate acceptance mapping](retirement/candidate-acceptance-check-mapping.md)
  (`check-clickhouse-retention-disposable.py`), AGENTS.md ClickHouse TTL rule,
  [owner-only gates deferral posture](owner-only-gates-deferral-posture.md).

### OD-05 — 8 Forms of Capital canonical/legacy dictionary reconciliation (G6)

- **Status:** owner decision recorded 16 Dec 2026 — keep Green Paper/Rust
  canonical dictionary and order; reject legacy-only `material`/`health` keys
  for Forms import; no alias mapping is defined.
- **Affected domain:** 8 Forms of Capital.
- **Observed divergence (recorded, not resolved):**
  - canonical Green Paper/Rust keys: `natural`, `social`, `human`, `financial`,
    `manufactured`, `intellectual`, `cultural`, `spiritual`;
  - legacy seed/schema keys: `natural`, `financial`, `social`, `human`,
    `material`, `intellectual`, `cultural`, `health`;
  - legacy display names append ` Capital`; shared-key sort order differs for
    `social`, `human`, `financial`;
  - no mapping between legacy `material`/`health` and canonical
    `manufactured`/`spiritual` is assumed.
- **Needed input:** owner decision on canonical mapping/aliases/normalization,
  display-name treatment and order semantics for legacy cutover/import.
- **References:** [forms-capital.md](retirement/forms-capital.md) G6,
  `tests/fixtures/icp/forms_capital_dictionary_parity.json`,
  `tests/test_icp_forms_capital_dictionary_parity.py`.

### OD-06 — Farm field, relationship, draft-edit, consent/use-gate and role/consumer scope

- **Status:** partially decided 16 Dec 2026 — map legacy role scopes to
  existing owner/member capabilities (mapping recorded); draft-edit for current
  core fields implemented and extended to selected fields with the same
  Draft-only reason/replay/audit rules; selected fields implemented via
  `FarmActivityDetails` with confirmed integer-hundredths/bounded-ref
  representation (`labor_hours_hundredths`, `labor_cost_hundredths` no currency
  conversion, bounded `materials_used` text entries, `notes`,
  `duration_minutes`, `activity_end_date`, `farm_id`, `farm_task_id`,
  `plot_ids`, `responsible_staff_ids`; 32-item/120-byte/4096-byte bounds);
  defer outputs/reported metrics, `source_raw` and other unlisted legacy
  fields; owner disposition 17 Dec 2026: Field Collector use-gate disposition
  recorded as Option 1 — keep Field Collector/import-layer owner scope, no
  core gate fields/predicate, consumer cutover/rollback prerequisites in
  [farm-use-gate-proposal.md](farm-use-gate-proposal.md); other deferred
  extras remain unmodeled. **Owner update (25 Dec 2026, Phase 8 Wave 5
  G5/OD-04):** G5 reporting/export/analytics explicit deferral recorded in
  [farm operations reporting/consumer disposition](farm-operations-reporting-consumer-disposition.md);
  legacy reports/exports/projections/dashboards/consumers remain legacy
  reference; no reporting/export/analytics parity, consumer cutover or
  retention/TTL change; G5 deferred-owner-decision; G6 Orca pass remains open.
  **Owner update (26 Dec 2026, Phase 8 Wave 5 G1 remaining extras/G6):**
  remaining outputs/reported metrics, `source_raw`, `updated_by`,
  `submitted_at` and other unlisted legacy farm fields explicitly
  owner-deferred under OD-06/OD-04; G1 implemented selected subset unchanged;
  G6 owner acceptance keeping signed-in Orca browser gate open/deferred under
  OD-02 recorded in
  [farm deferred extras/G6 disposition](farm-operations-deferred-extras-g6-disposition.md)
  (rendered tests/anonymous captures functional evidence only; no browser
  acceptance, UI cutover or legacy route migration); G2/G3/G4/G5 unchanged.
- **Affected domain:** Farm operations.
- **Observed crosswalk:** `tests/fixtures/icp/farm_operations_crosswalk.json`
  accounts for every legacy `farm_activity` column and core `FarmActivity`
  field, secondary plot/staff/output/reported-metric/workflow/operator-event
  tables, draft-edit source facts (allowlisted changed fields/content digest),
  Field Collector use-gate eligibility facts and legacy per-action role scopes.
- **Needed input:** selected fields/relationships, draft-edit, role mapping and
  Field Collector use-gate are decided/implemented as recorded; remaining
  outputs/reported metrics, `source_raw`, `updated_by`, `submitted_at` and
  other unlisted fields are explicitly owner-deferred 26 Dec 2026 under
  OD-06/OD-04; remaining owner input is the G6 signed-in Orca browser pass/
  consumer cutover or explicit acceptance keeping it open under OD-02. No
  consent, workflow, relationship, field or browser acceptance semantics are
  invented.
- **References:** [farm-operations.md](retirement/farm-operations.md) G1–G6,
  [farm deferred extras/G6 disposition](farm-operations-deferred-extras-g6-disposition.md),
  `tests/fixtures/icp/farm_operations_crosswalk.json`,
  `tests/test_icp_farm_operations_crosswalk.py`.

### OD-07 — Inventory unit vocabulary mapping

- **Status:** owner decision recorded 16 Dec 2026 — exact alias mapping only,
  no conversion; unknown unit strings reject for owner review; `loss_unit`
  uses the same mapping. **Owner update (23 Dec 2026, Phase 8 Wave 3):**
  owner selected IH1 inventory item attributes in
  [inventory fields](inventory-harvest-inventory-fields.md) (implemented 23 Dec
  2026), IH2 harvest notes/evidence hashes in
  [harvest fields](inventory-harvest-harvest-fields.md) (implemented 23 Dec 2026)
  and IH3 bounded
  `HarvestHandlingRecord` in
  [harvest handling record](harvest-handling-record.md) (implemented 23 Dec
  2026); confirmed IH4 mapping-only disposition in
  [role capability mapping](inventory-harvest-role-capability-mapping.md)
  (farmer authoring→`ManageRegistry`, reviewer→`ReviewEvidence`, system
  terminal publication→human `publish_harvest` gate; location-scoped grants
  deferred); deferred IH5 reporting/consumer scope under OD-04 and kept IH6
  signed-in Orca gate open under OD-02.
- **Affected domains:** Inventory + harvest (and downstream traceability/
  metrics consumers).
- **Observed baseline:** core `QuantityUnit` is closed to `Kilogram`, `Tonne`,
  `Bag`, `Bunch`, `Liter`, `Gram`, `Unit`; legacy `harvest_event.unit` is
  free-form `VARCHAR(50)` with comment examples `kg, tonnes, bags, bunches,
  liters` and a separate `loss_unit`.
- **Needed input:** approved mapping from legacy unit strings to the closed
  vocabulary and explicit conversion policy where needed; no conversion is
  invented.
- **References:** [inventory-harvest.md](retirement/inventory-harvest.md) G3,
  [inventory fields](inventory-harvest-inventory-fields.md),
  [harvest fields](inventory-harvest-harvest-fields.md),
  [harvest handling record](harvest-handling-record.md),
  [role capability mapping](inventory-harvest-role-capability-mapping.md),
  `rust/crates/kokonut-farm/src/lib.rs` `QuantityUnit`,
  `schemas/postgres/003_operations.sql`.

### OD-08 — Live-provider scope

- **Status:** owner disposition recorded 17 Dec 2026 — live-provider proposal prepared; **keep deterministic sandbox-only and defer live providers** ([live-provider-proposal.md](live-provider-proposal.md)); no live integration/credentials/network effects without a separate owner-approved PR; sandbox remains only provider mode. **Owner update (26 Dec 2026):** current deferral posture confirmed in [owner-only gates deferral posture](owner-only-gates-deferral-posture.md) — sandbox-only/live-deferred for all domains; no live adapter, credential, network/URL fetch, external effect or live-provider acceptance.
- **Affected domain:** Workflows + providers (and supervised agents where
  external effects may apply).
- **Observed baseline:** deterministic sandbox only in `kokonut_provider`;
  Control Plane `/ops/providers` exposes config references, sandbox requests/
  receipts, independent disposition and client-mediated core outbox
  reconciliation without network, URL fetching, credential values or external
  effects.
- **Needed input:** live-provider integration is explicitly deferred; if
  later pursued, a separate owner-approved PR must supply provider/endpoint/
  credential store/sandbox/data-processing-jurisdiction/reconciliation/
  human-disposition/budget/incident/security review inputs.
- **References:** [workflows-providers.md](retirement/workflows-providers.md)
  G2, [provider-canister.md](provider-canister.md),
  [provider-sandbox.md](provider-sandbox.md),
  [provider-boundary-measurement.md](provider-boundary-measurement.md),
  [owner-only gates deferral posture](owner-only-gates-deferral-posture.md).

### OD-09 — Candidate acceptance port/owner scope decisions

- **Status:** partially decided 17–18 Dec 2026 — include both procurement/supplier comparison and solution lifecycle in ICP scope ([procurement-solution-lifecycle-scope.md](procurement-solution-lifecycle-scope.md)); procurement first slice implemented in [procurement supplier slice](procurement-supplier-slice.md) (`supplier_profile` + `supplier_quality_assessment` only, create/get/list, owner clarifications recorded in [procurement/supplier comparison proposal](procurement-supplier-comparison-scope-proposal.md)); solution lifecycle first slice implemented in [solution lifecycle slice](solution-lifecycle-slice.md) (canonical solution identity + append-only `discovered` lifecycle events only, clarifications recorded in [solution lifecycle scope proposal](solution-lifecycle-scope-proposal.md)); other tables/graphs/links/formulas deferred/reporting-only; no deletion or retirement; remaining owner-decision/port-needed rows stay pending.
- **Affected domains:** analytics + reporting, governance + strategy,
  farm operations, metrics, Forms, supervised agents.
- **Owner-decision rows:** both scope decisions recorded 17 Dec 2026 as ICP
  scope and a first bounded slice selected for each; no legacy script is
  deleted or retired.
  - `scripts/check-procurement-supplier-comparison-disposable.py` —
    procurement/supplier comparison included in ICP scope; first slice
    `supplier_profile` + `supplier_quality_assessment` implemented
    (create/get/list only); comparison/efficiency/bulk-savings formulas, other
    tables and views remain deferred/reporting-only;
  - `scripts/check-solution-lifecycle-runtime-boundary-disposable.py` —
    solution lifecycle included in ICP scope; first slice canonical solution
    identity + append-only `discovered` lifecycle events implemented
    (create/get/list + event record/list only); transition graph, links,
    gates/evaluations, downstream operations and legacy runtime writes remain
    deferred.
- **Port-needed rows requiring scope/deferral confirmation:** analytics event
  aggregation, extension-learning writes, farm task framework step scope,
  governance tension location actions, nutrient input cost/currency policy,
  PRM portfolio metric scope, revenue-stream location join (plus tracked
  partial gaps listed in the mapping).
- **Decision rule:** no legacy script is deleted by the mapping or by this
  packet; every port/owner decision is recorded before cleanup.
- **References:** [candidate acceptance check mapping](retirement/candidate-acceptance-check-mapping.md)
  and its Phase 8 port/owner-decision triage section,
  [procurement supplier slice](procurement-supplier-slice.md),
  [procurement/supplier comparison proposal](procurement-supplier-comparison-scope-proposal.md),
  [solution lifecycle slice](solution-lifecycle-slice.md),
  [solution lifecycle scope proposal](solution-lifecycle-scope-proposal.md).

### OD-10 — Production readiness, recovery and acceptance inputs

- **Status:** owner disposition recorded 17 Dec 2026 — keep production-readiness templates documentation-only; production canary/restore/rollback/reviewers/secrets/cycles/controller custody/production acceptance remain separate owner gates; `DEPLOY_CONFIRM=yes` remains owner-only. **Owner update (26 Dec 2026):** current deferral posture confirmed in [owner-only gates deferral posture](owner-only-gates-deferral-posture.md) — templates documentation-only; production canary/restore/rollback/reviewers/secrets/cycles/custody/acceptance owner-only; no RPO/RTO/threshold invented and no production acceptance claimed. **Owner decision forms prepared 27 Dec 2026:** operational, crypto/recovery/controller custody/offline, OD-01 import and EAS/Celo testnet fields are in [Phase 9 owner decision forms](phase-9-owner-decision-forms.md); every unfilled value remains `PENDING — owner input` and no threshold, SLA or RPO/RTO is invented.
- **Affected scope:** all domains before any production canary/cutover or
  retirement.
- **Needed input:** owner-selected production canary identity/location,
  backup/restore rehearsal observed facts (no invented RPO/RTO), rollback
  window and abort/incident ownership, monitoring/alert ownership, production
  secrets through the approved store, cycles/controller/key custody ownership,
  independent security/cryptography/domain/operations reviewers, and explicit
  production acceptance. `DEPLOY_CONFIRM=yes` remains an owner-only deployment
  action.
- **References:** [phase-7 acceptance package](phase-7-acceptance-package.md),
  [phase-7 canary/recovery](phase-7-canary-recovery.md),
  [production readiness evidence](production-readiness-evidence.md),
  [phase-9 readiness inputs](phase-9-readiness-inputs.md),
  [owner decision forms](phase-9-owner-decision-forms.md),
  [owner input manifest](phase-9-owner-input-manifest.md),
  [cycle operations](cycle-operations.md),
  [controller recovery](controller-recovery.md),
  [domain retirement](domain-retirement.md),
  [owner-only gates deferral posture](owner-only-gates-deferral-posture.md).

### OD-11 — Forms capital accounting field/computation parity (G2/G3)

- **Status:** owner decision recorded 16 Dec 2026 — keep narrow Forms
  boundary; defer legacy capacity/diversion/capture fields, status/formula/
  threshold/composite-report extras as legacy reference; `regenerative_credit_ledger`
  remains outside Forms scope.
- **Affected domain:** 8 Forms of Capital.
- **Observed crosswalk:** `tests/fixtures/icp/forms_capital_accounting_crosswalk.json`
  accounts for every legacy column and Forms record field across capacity,
  diversion and capture-risk. Only `location_id` is directly mapped; identity,
  period, numeric scale/rounding and form-key conversions require owner
  decisions. Legacy fields with no Forms equivalent include `assessed_by`,
  `status`/lifecycle, `notes`, `metadata`, timestamps, legacy diversion
  `source`/`shock_flag`, and capture `concentration_metric`,
  `leakage_signal` and `policy_scope`; diversion has no legacy form column
  while ICP requires `form`; legacy nullable `mitigation_note` maps to
  required ICP `description` only by owner semantic decision.
- **Observed computations:** `services/capital/capacity.py` derives
  `round(stock/capacity, 4)` with threshold `0.5`; `diversion.py` derives
  `round(reinvestment/total, 4)` from `is_capex` expense splits with threshold
  `0.5`; `capture.py` classifies financial top-counterparty share at `0.6`/
  `0.3` and counts location-scoped published policies; `accounting_report.py`
  assembles an advisory composite report. Forms currently stores optional
  scaled values/level/description without deriving/validating those formulas.
- **Needed input:** decide exact field mapping, lifecycle/status semantics,
  numeric units/scales/rounding, formula/threshold/derived-vs-stored parity,
  composite report scope, and confirm that `regenerative_credit_ledger`
  remains outside Forms scope unless separately approved.
- **References:** [forms-capital.md](retirement/forms-capital.md) G2/G3,
  `tests/fixtures/icp/forms_capital_accounting_crosswalk.json`,
  `tests/test_icp_forms_capital_accounting_crosswalk.py`.

### OD-12 — Workflows scheduler/outbox field and worker mapping (G1/G4)

- **Status:** owner decisions recorded 16–24 Dec 2026 — W2 outbox status
  mapping (including `resolved` → `Discarded` with reason) and task-run status
  mapping recorded in [workflows outbox status mapping](workflows-outbox-status-mapping.md);
  W1 `delivered_at_ns` implemented; W5 mapping-only recorded 24 Dec 2026 in
  [workflows role capability mapping](workflows-providers-role-capability-mapping.md)
  (worker/operator identities map to owner/member capabilities; per-attempt
  history deferred); W4 schedule definition fields explicitly owner-deferred
  25 Dec 2026 in [W4 schedule fields disposition](workflows-w4-schedule-fields-disposition.md);
  W6 observability/reporting explicitly owner-deferred 25 Dec 2026 in
  [W6 observability/reporting disposition](workflows-w6-observability-reporting-disposition.md);
  W3 completion metadata explicitly owner-deferred 26 Dec 2026 in
  [W3 completion metadata disposition](workflows-w3-completion-metadata-disposition.md)
  (legacy task-run completion/timing/error/log/heartbeat fields reference; no
  new WorkflowRun/OutboxEvent field or schema/Candid/Wasm change);
  live-provider proposal scoped in
  [live-provider-proposal.md](live-provider-proposal.md).
- **Affected domain:** Workflows + providers (and candidate worker-boundary checks).
- **Observed crosswalk:** `tests/fixtures/icp/workflows_outbox_crosswalk.json`
  accounts for every primary `scheduled_task`, `task_run`,
  `clickhouse_outbox` and `notification_outbox` column and every core
  `WorkflowRun`/`OutboxEvent` field, plus secondary resource/reconciliation/
  attempt/audit/receipt tables and status vocabularies.
- **Observed gaps:** legacy schedule definition fields (`module_path`,
  `cron_expression`, `priority`, `timeout_seconds`, `max_retries`,
  `retry_delay_seconds`, `depends_on`, `is_enabled`, `command_args`,
  `allow_overlap`, `dependency_mode`, `run_window_at`), task-run logs/timing/
  overlap/heartbeat fields, outbox raw JSON payloads, sink/channel/destination
  fields, `resolved` status, source/workflow lineage, idempotency/tenant/retry/
  delivered/poison fields, and attempt/operator audit history have no direct
  core equivalent or need semantic/scale conversions. Core has no standalone
  external worker identity model; current authority is caller-derived
  owner/member governance capability.
- **W5 owner disposition (24 Dec 2026):** mapping-only recorded in
  [workflows role capability mapping](workflows-providers-role-capability-mapping.md):
  legacy Gateway scheduler/outbox global operator scopes and worker/operator
  DB logins map to existing caller-derived owner/member `ReadGovernance`
  (reads) and `ManageGovernance` (owner-only mutations); no standalone
  external worker identity, DB-login role, per-location grant or per-action
  role-template model; `worker_id`/`lease_owner` map as data fields only to
  bounded `Lease.owner` with no authority semantics; per-attempt history,
  worker logs/heartbeat and operator-audit prior counters/payload hashes
  remain deferred; W3/W6 are explicitly owner-deferred (W6 25 Dec, W3 26 Dec).
- **W4 owner disposition (25 Dec 2026):** explicit deferral recorded in
  [W4 schedule fields disposition](workflows-w4-schedule-fields-disposition.md):
  legacy `scheduled_task` definition/state fields (`module_path`,
  `cron_expression`, `priority`, `timeout_seconds`, `max_retries`,
  `retry_delay_seconds`, `depends_on`, `is_enabled`, `last_run_at`,
  `last_duration_ms`, `consecutive_failures`, `command_args`,
  `allow_overlap`, `dependency_mode`, `run_window_at`, `retry_attempt`,
  `retry_at`) are deferred; bounded due-at `WorkflowRun` schedules and fixed
  retry policy retained; no cron/dependency/overlap/window engine, command
  args, enable/disable toggle or core field added; docs-only.
- **W6 owner disposition (25 Dec 2026):** explicit deferral recorded in
  [W6 observability/reporting disposition](workflows-w6-observability-reporting-disposition.md):
  legacy lease-age/retry/dead-letter/provider metrics, reports and dashboards
  (`dashboards/directus/workflow-health.json`, recorded `dashboards/metabase/*`
  joins, worker/OpenAPI inventories) remain legacy reference under OD-04 until
  a separate owner-approved PR names exact metrics/dashboards/boundary and
  OD-04 retention/privacy policy; no telemetry pipeline, metric/dashboard
  mapping, monitoring deployment or reporting parity; G6 remains open.
- **Needed input:** decide remaining field mapping/conversion, payload-to-digest
  canonicalization and consumer cutover, or explicitly defer; live
  sinks/providers remain under OD-08.
- **References:** [workflows-providers.md](retirement/workflows-providers.md)
  G1/G4, `tests/fixtures/icp/workflows_outbox_crosswalk.json`,
  `tests/test_icp_workflows_outbox_crosswalk.py`,
  [workflows role capability mapping](workflows-providers-role-capability-mapping.md),
  [W4 schedule fields disposition](workflows-w4-schedule-fields-disposition.md),
  [W6 observability/reporting disposition](workflows-w6-observability-reporting-disposition.md),
  [W3 completion metadata disposition](workflows-w3-completion-metadata-disposition.md).

### OD-13 — True-cost field, table and computation parity (G1/G3)

- **Status:** owner decisions recorded 17 Dec 2026 — T2+T3 recorded in
  [true-cost status/amount mapping](true-cost-status-and-amount-mapping.md);
  T1 bounded three-field subset (`cost_subcategory`, `affected_population`,
  `uncertainty_level`) and T4 `CapitalFlow` fields implemented in separate
  storage-layout PRs; T5 all five secondary tables scoped for later focused
  proposals with documentation-only source inventory/owner questions prepared
  in [T5 secondary tables proposal](true-cost-t5-secondary-tables-proposal.md);
  T5 living-wage bounded core record selected and implemented 17 Dec 2026 in
  [living-wage-benchmark.md](living-wage-benchmark.md) (stable `benchmark_key`,
  `location_id`, `benchmark_date`, `country` max 100 bytes, positive integer
  USD cents `living_wage_hourly_usd`, optional positive integer cents
  `minimum_wage_hourly_usd`, optional `source` max 200 bytes,
  `Active`/`Superseded`, server `created_by`/`created_at_ns`, one active row
  per location, owner-managed create/supersede with `ManageRegistry` writers
  and registered agents rejected, explicit `Active -> Superseded` terminal
  transition with bounded reason/evidence/replay/conflict/audit/paging/tenant
  isolation; legacy `5.0` fallback, first-active-row selection and wage-score
  formulas reporting-only); T5 worker-safety bounded core record selected and
  implemented 19 Dec 2026 in
  [worker-safety observation](worker-safety-observation.md) (stable
  `observation_key`, `location_id`, `observation_date` YYYY-MM-DD, closed
  incident/severity enums, non-negative `days_lost` and
  `medical_cost_cents` integer USD cents, `Open`/`Investigating`/`Resolved`/`Closed`
  strictly forward-only status updates with bounded reason/evidence, create/
  update_status/get/list methods, `ManageRegistry`/`ReadRegistry` with
  registered-agent rejection, replay/audit/paging/tenant isolation, storage map
  74; legacy free-text/private worker fields and safety-score formulas
  reporting-only); T5 materiality assessment bounded core record selected and
  implemented 20 Dec 2026 in
  [materiality assessment](materiality-assessment.md) (stable
  `assessment_key`, `location_id`, `assessment_date` YYYY-MM-DD, closed
  stakeholder/topic enums, `material_topic` max 200 bytes, importance values
  1..5, optional `current_performance` 1..5, derived priority
  High/Medium/Low, `Draft` -> `Published` terminal publish transition with
  bounded reason/evidence, create/publish/get/list methods,
  `ManageRegistry`/`ReadRegistry` with registered-agent rejection,
  replay/audit/paging/tenant isolation, storage map 75; legacy notes free text
  and GRI compliance/materiality report formulas reporting-only); **Owner
  update (23 Dec 2026, Phase 8 Wave 1):** T5 LCA assessment selected Option A
  bounded core `LcaAssessment` record and implemented 23 Dec 2026 in
  [lca-assessment.md](lca-assessment.md); GRI indicator selected Option B
  reporting-only/deferred in
  [gri-indicator-disposition.md](gri-indicator-disposition.md) (no core record
  or dynamic SQL); T6 documentation-only disposition recorded in
  [true-cost T5/T6 dispositions](true-cost-t5-t6-disposition.md).
- **Affected domain:** True cost + controls (and reporting/analytics consumers).
- **Observed crosswalk:** `tests/fixtures/icp/true_cost_crosswalk.json` accounts
  for every legacy column and core `LedgerEntry`/`CapitalFlow` field across
  `hidden_cost_observation`, `natural_capital_valuation`,
  `social_impact_valuation` and `capital_flow_observation`, plus secondary
  worker-safety, living-wage, LCA, GRI and materiality tables and public views.
- **Observed gaps:** T1 fields (`cost_subcategory`, `affected_population`,
  `uncertainty_level`) and T4 fields (`location_id`, `flow_type`, `status`,
  `source_record`, `created_by`, `created_at_ns`) are implemented; UUID-to-key,
  date-to-period/nanoseconds, NUMERIC/float-to-`UsdCents` scale/rounding,
  legacy `capital_type`/`impact_category` vs `CostCategory`, social valuation
  methods absent from core, source system/id/raw/evidence lineage mapping
  (including mapping legacy `source_system`/`source_id` into `source_record`),
  `observation_date`, `updated_at`, `updated_by`, notes/metadata and review
  lifecycle/reason/reviewer fields remain owner decisions. Living-wage,
  worker-safety and materiality assessment bounded core records are
  implemented per
  [living-wage-benchmark.md](living-wage-benchmark.md),
  [worker-safety-observation.md](worker-safety-observation.md) and
  [materiality-assessment.md](materiality-assessment.md); LCA assessment was
  owner-selected 23 Dec 2026 as Option A bounded core record and implemented in
  [lca-assessment.md](lca-assessment.md); GRI indicator was owner-disposed as
  Option B reporting-only/deferred in
  [gri-indicator-disposition.md](gri-indicator-disposition.md) (no core
  record).
  Core `approved_by` has no legacy field. Legacy statement
  uses verified/published sums with float/rounding and extra report fields;
  core uses checked cents and includes verified/published ledger entries
  (T6 docs-only).
- **Needed input:** decide remaining field/vocabulary/lifecycle mappings,
  remaining T5 secondary-table field/lifecycle/formula inputs (living-wage,
  worker-safety, materiality and LCA slices implemented; GRI
  reporting-only/deferred), and T6
  statement/report/view parity and rounding/scale rules; no new table, formula,
  conversion or report parity is invented here.
- **References:** [true-cost.md](retirement/true-cost.md) G1/G3,
  [living-wage benchmark](living-wage-benchmark.md),
  [worker-safety observation](worker-safety-observation.md),
  [materiality assessment](materiality-assessment.md),
  [LCA assessment](lca-assessment.md),
  [GRI indicator disposition](gri-indicator-disposition.md),
  `tests/fixtures/icp/true_cost_crosswalk.json`,
  `tests/test_icp_true_cost_crosswalk.py`.

### OD-14 — Traceability field, lifecycle and consumer parity (G1–G4)

- **Status:** owner contract recorded and implemented 17 Dec 2026 — R6 append-only linear owner lifecycle in [traceability-batch-lifecycle.md](traceability-batch-lifecycle.md) (BatchStatus + append-only BatchStatus TraceabilityEvent detail, exact transitions/terminal states, owner ManageRegistry writer, no extra review gate); R1 bounded batch fields (`crop_name`, `variety`, `organic`, `expiry_date`, `notes`) in [traceability-batch-fields.md](traceability-batch-fields.md); R2 bounded custody fields (`transfer_method`, `vehicle_id`, `notes`) in [traceability-custody-fields.md](traceability-custody-fields.md); R3–R5/R7 remain deferred/pending. **Owner update (23 Dec 2026, Phase 8 Wave 2):** R3 bounded quality measurements, R4 bounded non-chain certificate metadata and R5 provenance mapping + optional location_name selected and implemented 23 Dec 2026 in [traceability-quality-fields.md](traceability-quality-fields.md), [traceability-certificate-fields.md](traceability-certificate-fields.md) and [traceability-provenance-fields.md](traceability-provenance-fields.md); R7 reporting/consumer scope deferred in [traceability-secondary-consumer-disposition.md](traceability-secondary-consumer-disposition.md).
- **Affected domain:** Traceability (and reporting/export/certificate/chain consumers).
- **Observed crosswalk:** `tests/fixtures/icp/traceability_crosswalk.json`
  accounts for every `produce_batch`, `chain_of_custody`,
  `quality_inspection`, `certification_verify` and `provenance_event` column
  and every core `Batch`, `Custody`, `Quality`, `Certificate` and
  `ProvenanceLink` field, plus secondary `certification_type`, `quality_grade`
  and `food_safety_record` tables, legacy views and status vocabularies.
- **Observed gaps:** R1 batch text/date/bool fields and R2 custody
  `transfer_method`/`vehicle_id`/`notes` are implemented; legacy UUID-to-key,
  actor names/types vs Principal, closed unit/quantity conversion, origin
  GPS/farm/grade, metadata/source lineage, updated_at/updated_by, remaining
  custody fields (actor metadata, sequence, dates/timestamps, GPS, temperature,
  status, rejection reason), R3 bounded quality measurements, R4 bounded non-chain certificate metadata and
  R5 provenance mapping + location_name were selected and implemented 23 Dec
  2026; remaining quality/certificate/provenance fields, legacy
  custody/quality/certificate/provenance statuses, chain metadata and R7
  secondary/reporting/consumer scope remain deferred/owner decision. Batch status lifecycle is implemented (R6); custody/quality/
  certificate/provenance statuses/review lifecycles remain deferred. Core has
  no certification/quality-grade reference or food-safety record; legacy
  reporting/export/certificate/analytics/chain consumers remain scope items.
- **Needed input:** R3/R4/R5 are implemented; remaining field/vocabulary/
  lifecycle mappings, status lifecycles, R7
  secondary/reference/food-safety table and reporting/export/certificate/chain
  consumer disposition are deferred to OD-04/OD-14 owner scope; Gateway/workflow
  role cutover and Orca pass remain; no new schema, chain call, media evidence
  or report model is invented here.
- **References:** [traceability.md](retirement/traceability.md) G1–G4,
  [R3 quality fields](traceability-quality-fields.md),
  [R4 certificate fields](traceability-certificate-fields.md),
  [R5 provenance fields](traceability-provenance-fields.md),
  [R7 disposition](traceability-secondary-consumer-disposition.md),
  `tests/fixtures/icp/traceability_crosswalk.json`,
  `tests/test_icp_traceability_crosswalk.py`.

## 4. Owner response record

The owner records responses here (or in a linked owner-authored record)
without an agent filling them:

| ID | Owner response | Date | Linked evidence / decision record |
|---|---|---|---|
| Packaging | Adopt the measured pinned Binaryen 132 `wasm-opt -Oz` packaging pass across the Rust recipe and CI artifact path; keep the 4096 KiB budget unchanged and verify contract/endpoint/upgrade behavior | 17 Dec 2026 | [wasm-opt-packaging.md](wasm-opt-packaging.md) |
| Wasm budget | Raise core canister Wasm budget from 4096 KiB to 5120 KiB (5,242,880 bytes) on 21 Dec 2026 after batch-eight core measured 4091.6 KiB (4.4 KiB headroom under the prior budget); packaging recipe, shrink and runtime behavior unchanged; no domain retirement or production claim | 21 Dec 2026 | [wasm-opt-packaging.md](wasm-opt-packaging.md) |
| Domain decisions | All ten domain documents remain evidence-collection / owner decision pending; no domain retired | 17 Dec 2026 | [domain-retirement-plan.md](domain-retirement-plan.md) |
| Phase 9 | Approve Phase 9 pilot acceptance/release readiness; include remaining Inventory IH1b/IH2b/IH3b, Traceability R1b/R2b/R6b and True cost T1b slices plus Workflows W1b contract queue; authorize bounded reporting implementation for remaining Forms/Metrics/Inventory/Traceability/True cost/Workflows gaps; defer OD-02 browser acceptance and start crypto/operational readiness; authorize chain/import preparation inputs; prepare domain-by-domain closure decisions; no production/live/real-data/retirement claim | 26 Dec 2026 | [phase-9 plan](phase-9-pilot-acceptance-plan.md) |
| OD-01 | Keep synthetic Adelphi fixtures only; real exports/checksums/mappings remain owner-gated/private; 26 Dec 2026 deferral posture confirmed (synthetic-only; no real export/checksum/row-count/mapping/private-data claim); 28 Dec 2026 synthetic rehearsal refreshed and structured per-domain owner input manifest prepared with all real-source values PENDING | 17-28 Dec 2026 | [retirement README](retirement/README.md), [owner-only gates deferral posture](owner-only-gates-deferral-posture.md), [synthetic rehearsal](phase-9-synthetic-import-rehearsal.md), [owner input manifest](phase-9-owner-input-manifest.md) |
| OD-02 | Keep signed-in Orca browser gate open; accept existing rendered/PocketIC coverage without browser acceptance claim; explicit batch deferral recorded for current migration batch (19 Dec 2026), gate stays open; farm G6 owner acceptance keeping gate open/deferred recorded 26 Dec 2026 (rendered tests functional only; no browser acceptance/UI cutover); supervised agents G5 owner acceptance keeping gate open/deferred recorded 26 Dec 2026 (rendered tests functional only; no browser acceptance/UI cutover); 26 Dec 2026 deferral posture confirmed (gate open/deferred all domains; rendered/anonymous captures functional only; no browser acceptance, human passkey/biometric pass, UI/consumer cutover) | 17-26 Dec 2026 | [browser-acceptance-runbook.md](browser-acceptance-runbook.md), [farm deferred extras/G6 disposition](farm-operations-deferred-extras-g6-disposition.md), [supervised agents G5 browser acceptance disposition](supervised-agents-g5-browser-acceptance-disposition.md), [owner-only gates deferral posture](owner-only-gates-deferral-posture.md) |
| OD-03 | Flow-family metadata confirmed and implemented (`first_time_through_yield_pct`, `governed_lead_time_days`, `rework_rate_pct`); bio-factory family selected and metadata confirmed 18 Dec 2026 and all five source records plus all six formulas implemented; financial-resilience family selected and five formulas (`grant_dependency_pct`, `reinvestment_rate_pct`, `public_goods_allocation_pct`, `sustainability_runway_months`, `risk_mitigation_coverage_pct`) implemented 18 Dec 2026, `scaling_readiness_score` later selected, metadata confirmed and implemented 20 Dec 2026; model-validation family selected, metadata confirmed and two formulas (`forecast_mae`, `forecast_accuracy_pct`) implemented 19 Dec 2026; open-source capitalist scaling family selected, metadata confirmed and eight formulas implemented 19 Dec 2026; economic and social enhancement family selected, metadata confirmed and two formulas implemented 19 Dec 2026; EBF baseline reconciliation added four previously omitted `032_ebf_rubric.sql` keys on 19 Dec 2026 (141-key baseline); capital-efficiency arithmetic five keys and clean trio (containers 2, grant 2, emergency 1) selected, metadata confirmed and all ten formulas implemented 19 Dec 2026; batch-two demand-simple 4 and well-being arithmetic/count 3 selected, metadata confirmed and all seven formulas implemented 19 Dec 2026; batch-three Kokonut commons governance numeric 7 selected, metadata confirmed and all seven formulas implemented 19 Dec 2026 (`community_veto_enabled` deferred); batch-four commons liberation numeric 6 selected, metadata confirmed and all six formulas implemented 19 Dec 2026 (`pseudonymous_participation_enabled` and `landlord_dependency_risk_level` deferred); batch-five EBF rubric scorecard 8 selected, metadata confirmed and all eight formulas implemented 19 Dec 2026; batch-six six remaining `score_0_10` keys selected, metadata confirmed and all six formulas implemented 20 Dec 2026; batch-seven seven-key GNH family selected, metadata confirmed and all seven formulas implemented 20 Dec 2026 (`fossil_energy_displacement_estimate` deferred pending tCO2e/factor metadata); batch-eight five-key regenerative outcomes family selected, metadata confirmed and all five formulas implemented 21 Dec 2026 (`species_diversity_delta` and `soil_carbon_delta_t_ha` deferred pending metadata); batch-nine four-key ecological modeling family selected, metadata confirmed and all four formulas implemented 21 Dec 2026; batch-ten four-key ecological modeling v2 family selected, metadata confirmed and all four formulas implemented 21 Dec 2026; batch-eleven three-key gap closures family selected, metadata confirmed and all three formulas implemented 21 Dec 2026; batch-twelve six-key remaining gaps family selected, metadata confirmed and all six formulas implemented 21 Dec 2026; batch-thirteen organic/tree/financial three-key family selected, metadata confirmed and all three formulas implemented 21 Dec 2026; batch-fourteen seven-key IF efficiency family selected, metadata confirmed and all seven formulas implemented 21 Dec 2026; batch-fifteen three-key demand-analysis leftover family selected, metadata confirmed and all three formulas implemented 21 Dec 2026; batch-sixteen legacy 000 currency ten-key family selected and metadata confirmed 22 Dec 2026 and all ten formulas implemented 23 Dec 2026 (`wallet_retention` deferred pending count-versus-rate semantics); batch-seventeen legacy 000 non-currency four-key family selected and metadata confirmed 23 Dec 2026 and all four formulas implemented 23 Dec 2026 (`digital_lego_usage`, `biodiversity_delta`, `attestation_coverage`, `operating_margin_pct`; existing `count` scale 0 and `percent` scale 2 half-even contracts); batch-eighteen financial enhancements three-key family selected and metadata confirmed 23 Dec 2026 and all three formulas implemented 23 Dec 2026 (`irr_pct`, `npv_usd`, `modified_irr_pct`; bounded 2..=6 period signed USD-cent series with exact rational rounding; existing `USD` scale 2 and `percent` scale 4); batch-nineteen regenerative and IF-efficiency deferred four-key family selected and metadata confirmed 23 Dec 2026 and all four formulas implemented 23 Dec 2026 (`soil_carbon_delta_t_ha`, `species_diversity_delta`, `land_productivity_usd_ha`, `ipm_compliance_score`; existing `tonnes_per_ha`/`USD/hectare`/`score` units plus new `delta` scale 4); batch-twenty governance/risk-level/tCO2e four-key family selected and metadata confirmed 23 Dec 2026 and all four formulas implemented 23 Dec 2026 (`community_veto_enabled`, `pseudonymous_participation_enabled`, `landlord_dependency_risk_level`, `fossil_energy_displacement_estimate`; new `boolean`/`risk_level` scale 0 and `tCO2e` scale 6 units); batch-twenty-one final two keys (`organic_readiness_score` and `wallet_retention`) selected and metadata confirmed 23 Dec 2026 and both formulas implemented 23 Dec 2026 (existing `score` scale 2 stored-score pass-through and `percent` scale 2 half-even ratio; no new units); no remaining keys need metadata confirmation or disposition; Phase 8 Wave 0 owner dispositions recorded 23 Dec 2026 (G2 residual source-field unknowns non-blocking for formula implementation; G3 20 legacy calculator modules and 221 ad hoc helpers reference-only, no deletion, no automatic canonical mapping; G4 reporting/export and G5 browser gate remain open) | 16-23 Dec 2026 | [flow family metadata](metric-flow-family-metadata.md), [bio-factory records and metrics scope](bio-factory-records-and-metrics-scope.md), [financial resilience family proposal](metric-financial-resilience-family-proposal.md), [model validation family proposal](metric-model-validation-family-proposal.md), [open-source capitalist scaling family proposal](metric-open-source-scaling-family-proposal.md), [economic and social family proposal](metric-economic-social-family-proposal.md), [capital efficiency family proposal](metric-capital-efficiency-family-proposal.md), [configurable containers family proposal](metric-configurable-containers-family-proposal.md), [grant network family proposal](metric-grant-network-family-proposal.md), [emergency response family proposal](metric-emergency-response-family-proposal.md), [demand analysis family proposal](metric-demand-analysis-family-proposal.md), [well-being family proposal](metric-wellbeing-family-proposal.md), [Kokonut commons governance family proposal](metric-kokonut-commons-governance-family-proposal.md), [commons liberation family proposal](metric-commons-liberation-family-proposal.md), [batch-six score proposal](metric-score-batch-six-family-proposal.md), [GNH family proposal](metric-gnh-family-proposal.md), [regenerative outcomes family proposal](metric-regenerative-outcomes-family-proposal.md), [ecological modeling family proposal](metric-ecological-modeling-family-proposal.md), [ecological modeling v2 family proposal](metric-ecological-modeling-v2-family-proposal.md), [gap closures family proposal](metric-gap-closures-family-proposal.md), [remaining gaps family proposal](metric-remaining-gaps-family-proposal.md), [organic/tree/financial family proposal](metric-organic-tree-financial-family-proposal.md), [IF efficiency family proposal](metric-if-efficiency-family-proposal.md), [legacy 000 currency family proposal](metric-legacy-000-currency-family-proposal.md), [legacy 000 non-currency family proposal](metric-legacy-000-non-currency-family-proposal.md), [financial enhancements family proposal](metric-financial-enhancements-family-proposal.md), [regenerative and IF-efficiency deferred family proposal](metric-regenerative-if-deferrals-family-proposal.md), [governance, risk-level and tCO2e family proposal](metric-governance-risk-tco2e-family-proposal.md), [organic readiness and wallet retention family proposal](metric-organic-wallet-family-proposal.md) |
| OD-04 | Mapping docs only; legacy reports/exports/dashboards reference; no reporting parity, TTL/retention/legal-hold threshold, binary media or R2/object write; 19 Dec 2026 minimal batch posture confirmed (mapping docs only, TTL pruning disabled, metadata-only manifests, no threshold approved yet); AR2/G2 and AR5 docs-only mapping/deferral recorded 26 Dec 2026 (existing role/scope mapping recorded only; legacy route scopes/reporting-reader roles/consent-privacy rules reference/deferred; AR5 checks reference/deferred; no new role template/location grant/OIDC rewrite/consent schema/resolver/redaction/retention rule, script port or deletion; G2 deferred-owner-decision, AR5 owner-deferred; G4 browser gate open; 26 Dec 2026 deferral posture confirmed (mapping-only/minimal retention; no threshold/artifact/dashboard cutover/reporting parity/legacy deletion)); 26 Dec 2026 Phase 9 owner authorized bounded reporting implementation for remaining Forms/Metrics/Inventory/Traceability/True cost/Workflows reporting/consumer gaps via separate scope packets, preserving retention/TTL/legal-hold/binary/R2/live-export/production gates and no threshold approval | 17-26 Dec 2026 | [reporting/export/retention disposition](reporting-export-retention-disposition.md), [analytics reporting AR2/AR5 disposition](analytics-reporting-ar2-ar5-disposition.md), [owner-only gates deferral posture](owner-only-gates-deferral-posture.md), [phase-9 plan](phase-9-pilot-acceptance-plan.md) |
| OD-05 | Keep Green Paper canonical dictionary/order; reject legacy-only `material`/`health` for Forms import; no alias mapping | 16 Dec 2026 | [forms-capital.md](retirement/forms-capital.md), `tests/fixtures/icp/forms_capital_dictionary_parity.json` |
| OD-06 | Roles mapped, draft-edit and selected fields implemented; field-collector use-gate kept Field Collector/import owner scope (Option 1, no core gate/predicate); remaining outputs/reported metrics, source_raw, updated_by, submitted_at and other unlisted extras explicitly owner-deferred 26 Dec 2026 under OD-06/OD-04 with implemented subset unchanged; G6 owner acceptance keeping signed-in Orca gate open/deferred under OD-02 recorded 26 Dec 2026 (rendered tests functional only; no browser acceptance/UI cutover) | 16-26 Dec 2026 | [farm-operations.md](retirement/farm-operations.md), [farm use-gate disposition](farm-use-gate-proposal.md), [farm deferred extras/G6 disposition](farm-operations-deferred-extras-g6-disposition.md) |
| OD-07 | Exact aliases only, no conversion; unknown units reject for owner review; `loss_unit` same mapping; Phase 8 Wave 3 owner selections: IH1 inventory attributes, IH2 harvest notes/evidence_hashes and IH3 bounded HarvestHandlingRecord implemented 23 Dec 2026, IH4 role mapping recorded, IH5 reporting/consumer deferred, IH6 Orca gate open | 16-23 Dec 2026 | [inventory-harvest.md](retirement/inventory-harvest.md), `tests/fixtures/icp/inventory_unit_mapping.json`, [inventory fields](inventory-harvest-inventory-fields.md), [harvest fields](inventory-harvest-harvest-fields.md), [harvest handling record](harvest-handling-record.md), [role capability mapping](inventory-harvest-role-capability-mapping.md) |
| OD-08 | Keep deterministic sandbox-only and defer live providers; no live integration/credentials/network/external effects unless separately owner-approved with supplied inputs; 26 Dec 2026 deferral posture confirmed (sandbox-only/live-deferred; no live adapter/credential/network/external effect/acceptance) | 17-26 Dec 2026 | [live-provider proposal](live-provider-proposal.md), [owner-only gates deferral posture](owner-only-gates-deferral-posture.md) |
| OD-09 | Include both procurement/supplier comparison and solution lifecycle in ICP scope; procurement first slice implemented (`supplier_profile` + `supplier_quality_assessment`, create/get/list only), solution lifecycle first slice implemented (identity + append-only `discovered` events, create/get/list only); other tables/graphs/formulas deferred/reporting-only; no retirement/deletion | 17-18 Dec 2026 | [procurement/solution scope](procurement-solution-lifecycle-scope.md), [procurement supplier slice](procurement-supplier-slice.md), [procurement proposal](procurement-supplier-comparison-scope-proposal.md), [solution lifecycle slice](solution-lifecycle-slice.md), [solution lifecycle proposal](solution-lifecycle-scope-proposal.md) |
| OD-10 | Production-readiness templates documentation-only; production canary/restore/rollback/reviewers/secrets/cycles/custody/acceptance remain separate owner gates; 26 Dec 2026 deferral posture confirmed (owner-only; no RPO/RTO/threshold invented, no production deployment/recovery/acceptance claim); 27 Dec 2026 owner decision forms prepared with all values PENDING and engagement/reviewer inputs still open | 17-27 Dec 2026 | [production-readiness-evidence.md](production-readiness-evidence.md), [owner-only gates deferral posture](owner-only-gates-deferral-posture.md), [phase-9 readiness inputs](phase-9-readiness-inputs.md), [owner decision forms](phase-9-owner-decision-forms.md) |
| OD-11 | Keep narrow Forms boundary; defer legacy extras; credit ledger outside Forms scope | 16 Dec 2026 | [forms-capital.md](retirement/forms-capital.md), `tests/fixtures/icp/forms_capital_accounting_crosswalk.json` |
| OD-12 | W2 outbox status mapping (incl. `resolved`→`Discarded` with reason), task-run status mapping recorded, W1 `delivered_at_ns` implemented; W5 mapping-only recorded 24 Dec 2026; W4 legacy scheduler definition/state fields explicitly owner-deferred 25 Dec 2026; W6 observability/reporting explicitly owner-deferred 25 Dec 2026 (legacy metrics/dashboards reference; no telemetry/reporting parity); W3 completion metadata explicitly owner-deferred 26 Dec 2026 (legacy task-run completion/timing/error/log/heartbeat fields reference; no new WorkflowRun/OutboxEvent field or schema/Candid/Wasm change) | 16-26 Dec 2026 | [workflows outbox status mapping](workflows-outbox-status-mapping.md), [workflows role capability mapping](workflows-providers-role-capability-mapping.md), [W4 schedule fields disposition](workflows-w4-schedule-fields-disposition.md), [W6 observability/reporting disposition](workflows-w6-observability-reporting-disposition.md), [W3 completion metadata disposition](workflows-w3-completion-metadata-disposition.md) |
| OD-13 | T2+T3 mapping recorded; T1 three-field subset and T4 CapitalFlow fields selected for separate storage-layout PRs; T5 living-wage, worker-safety, materiality and LCA bounded core records implemented; GRI indicator Option B reporting-only/deferred 23 Dec 2026; T6 docs-only mapping | 16-23 Dec 2026 | [true-cost status/amount mapping](true-cost-status-and-amount-mapping.md), [T5/T6 dispositions](true-cost-t5-t6-disposition.md), [T5 proposal](true-cost-t5-secondary-tables-proposal.md), [living-wage benchmark](living-wage-benchmark.md), [worker-safety observation](worker-safety-observation.md), [materiality assessment](materiality-assessment.md), [LCA assessment](lca-assessment.md), [GRI disposition](gri-indicator-disposition.md) |
| OD-14 | R6 batch lifecycle implemented; R1 optional bounded `crop_name`/`variety`/`organic`/`expiry_date`/`notes` and R2 optional bounded `transfer_method`/`vehicle_id`/`notes` implemented; R3 bounded quality measurements, R4 bounded non-chain certificate metadata and R5 provenance mapping + location_name implemented 23 Dec 2026; R7 reporting/consumer scope deferred | 17-23 Dec 2026 | [traceability batch lifecycle](traceability-batch-lifecycle.md), [R1 batch fields](traceability-batch-fields.md), [R2 custody fields](traceability-custody-fields.md), [R3 quality fields](traceability-quality-fields.md), [R4 certificate fields](traceability-certificate-fields.md), [R5 provenance fields](traceability-provenance-fields.md), [R7 disposition](traceability-secondary-consumer-disposition.md) |

## 5. Non-claims

- No domain is retired, no legacy code/data/script/workflow/evidence is
  deleted, and no production cutover, deployment, live provider/chain/import,
  controller transfer, or production acceptance is claimed.
- This packet records questions and references only; it does not invent
  formulas, units, scales, rounding, consent, thresholds, SLA, RPO/RTO, or
  approval.
