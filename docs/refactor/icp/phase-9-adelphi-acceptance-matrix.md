# Phase 9 Adelphi pilot acceptance matrix and domain decision packet (preparation)

**Status:** owner-authorized preparation record for the
[Phase 9 plan](phase-9-pilot-acceptance-plan.md); **not an acceptance claim,
not a domain retirement decision and not an owner decision record.** All ten
domains remain **evidence-collection / owner decision pending** until the owner
records each domain decision separately. No production deployment/acceptance,
signed-in Orca browser acceptance, mainnet/live chain write, live provider,
real-source import, controller transfer, legacy deletion or domain retirement
is claimed.

## Current implementation baseline (documentation reference)

- Current source includes the owner-selected Option B2 attester-verification
  slice merged through #539 (`4b8f0edf`), with `develop` at docs/ledger #550
  (`8d893243`); prior source merge was PR #517
  `ffd417c557cfe144d19604b825d6a0a37243fe84` (#515 Partner/Public summary
  visibility storage inputs and #517 Public summary enablement/owner-only
  retraction; see [exact-commit ledger](cutover-and-ledger.md), reviewed heads
  through #549).
- Core contract: **265 core service methods**; historical reviewed-head core
  manifest-equivalent artifact at #517 reviewed head `6149f152` (ICP
  foundation run `52468058346`) is **5,270,612 bytes / 5147.1 KiB** (264
  methods), and current Option B2 local manifest-equivalent is **5,280,974
  bytes / 5157.2 KiB** (**3034.8 KiB headroom** under the owner-approved 8192
  KiB repository budget, raised from 5120 KiB on 28 December 2026 per
  [wasm-opt-packaging.md](wasm-opt-packaging.md)); #539 reviewed head
  `ca2c4666` ICP foundation run `53048726884` passed the 265-method contract
  check and its `manifest-build` job built the core module `d628e547…wasm` at
  **5,279,775 bytes**. Forms **26 methods**
  (906,437 bytes / 885.2 KiB), provider **15 methods** (779,982 bytes / 761.7
  KiB), analytics **28 methods** (1,145,815 bytes / 1119.0 KiB) adding
  `analytics_create_true_cost_statement_summary`,
  `analytics_create_metric_values_summary`,
  `analytics_create_harvest_loss_summary`,
  `analytics_create_traceability_summary`,
  `analytics_create_forms_capital_summary`,
  `analytics_create_workflow_outbox_summary`,
  `analytics_create_provider_operations_summary`, Forms/provider trust
  configuration, optional summary visibility inputs and owner-only
  `analytics_retract_projection`.
- All 141 seeded metric keys are implemented (`141 A / 0 B / 0 C1 / 0 C2`,
  0 `not_ported`); latest implementation slices include Traceability
  R1b/R2b/R6b, Inventory IH3b-1/IH3b-2, True cost T1b, Workflows W1b, and the
  owner-confirmed metadata-only reporting slices (now with the owner-confirmed
  Partner/Public summary visibility and owner-only retraction scope,
  [evidence](partner-public-summary-visibility-reporting.md)): True cost
  statement summary ([scope](reporting-scope-true-cost-statement-summary.md),
  [evidence](true-cost-statement-summary-reporting.md)), Metrics
  verified-values summary ([scope](reporting-scope-metrics-summary.md),
  [evidence](metric-values-summary-reporting.md)), Harvest loss summary
  ([scope](reporting-scope-harvest-loss-summary.md),
  [evidence](harvest-loss-summary-reporting.md)), Traceability
  batch/certificate summary
  ([scope](reporting-scope-traceability-summary.md),
  [evidence](traceability-summary-reporting.md)), Forms capital summary
  ([scope](reporting-scope-forms-capital-summary.md),
  [evidence](forms-capital-summary-reporting.md)) and Workflow
  outbox/provider operations summaries
  ([scope](reporting-scope-workflows-provider-summary.md),
  [evidence](workflows-provider-summary-reporting.md)); remaining legacy
  report/dashboard parity and other reporting slices need separate scope
  confirmations/owner decisions and no legacy report/dashboard parity is
  claimed.
- Readiness owner directions were recorded 27 Dec 2026 (engagement deferred
  with review package prepared, production gates closed, standard observation
  offline sync, owner decision forms prepared, synthetic/disposable-only
  import, read-only-only EAS/Celo testnet). **Owner update (28 Dec 2026):**
  Celo mainnet (`42220`) production EAS scope and ICP-native threshold-ECDSA
  path confirmed for scope recording/planning only; no schema registration,
  resolver change, chain configuration, deployment or live write authorized
  ([production scope](phase-9-eas-celo-production-scope.md)). The
  [activation plan](phase-9-eas-celo-production-activation-plan.md) and
  owner-gated scope packets for schema registration, production deployment,
  chain configuration/signer derivation, resolver attester authorization and
  attestation execution were prepared 30 Dec 2026; all remain owner approval
  required and unexecuted. Owner-selected Option B2 attester verification
  (controller-only `verify_attestation_attester` plus fresh sign/submit gates;
  raw-tx read unchanged) is implemented and merged in #539 without live
  action. **All unfilled
  owner value fields remain PENDING** in
  [phase-9 readiness inputs](phase-9-readiness-inputs.md) and
  [owner decision forms](phase-9-owner-decision-forms.md): production key/
  cycles/recovery/controller custody/offline unrecoverable-passphrase policy,
  operational alert/threshold/backup-restore/canary inputs, real-source import
  manifest data and remaining EAS/Celo production inputs.
- Phase 9 preparation refresh (28 Dec 2026): the synthetic/disposable import
  rehearsal was re-run at the current head
  ([synthetic rehearsal](phase-9-synthetic-import-rehearsal.md)), the
  structured per-domain real-source owner input manifest was prepared
  ([owner input manifest](phase-9-owner-input-manifest.md)), and the ten
  per-domain retirement evidence packets were refreshed to the current
  baseline; all unfilled owner values remain `PENDING — owner input`.

## 1. PRD §21.4 pilot acceptance criteria — evidence and open gates

The table below maps each criterion from
[the ICP-native PRD](../icp-native-architecture-and-implementation-prd.md)
§21.4 to existing evidence and its current acceptance status. "Test evidence
present" means repository tests/documentation exist for the capability; it is
**not** a signed-in pilot acceptance or production claim.

| # | PRD §21.4 criterion | Existing evidence (repository) | Current status / gate |
|---|---|---|---|
| 1 | User authenticates through Internet Identity on selected canonical origin | `apps/frontend` auth client/tests; local-replica Internet Identity sign-in/session restore recorded in Phase 9 baseline; `browser-acceptance.md` / `browser-acceptance-runbook.md` | **Partial / OD-02 owner gate:** signed-in Orca browser pass deferred; custom/mainnet origin identity and human passkey assertion not performed |
| 2 | Unauthenticated caller cannot invoke protected application mutations | Rust/PocketIC auth tests across `kokonut_core` and domain canisters (`*error::AnonymousCaller`/anonymous tests); deny-by-default Gateway/core checks | Test evidence present; pilot acceptance owner pending |
| 3 | Second principal without required scope is denied | PocketIC owner/member/foreign denial tests in core/domain suites (`inventory_harvest.rs`, `traceability.rs`, true-cost/controls/workflow/forms tests); registered-agent rejection tests | Test evidence present; pilot acceptance owner pending |
| 4 | User cannot access different organization/location private records | Cross-tenant denial paired with positive controls across core domain suites and analytics/forms/import tests | Test evidence present; pilot acceptance owner pending |
| 5 | Adelphi and its farm relationships are represented correctly | Synthetic Adelphi fixtures under `tests/fixtures/icp-retirement/adelphi/`, revalidated at the current head in [synthetic import rehearsal](phase-9-synthetic-import-rehearsal.md); farm/location registry tests; canonical `kokonut-adelphi` referenced in domain evidence | **Partial / OD-01 owner gate:** real source export/mapping/checksum and populated-data review remain owner-gated/private |
| 6 | Location point and farm boundary remain distinct | `rust/crates/kokonut-geo` point/polygon tests; core geospatial/registry tests; `GeoPoint`/`GeoPolygon` fields in slices (e.g. Traceability R1b/R2b) | Test evidence present; pilot acceptance owner pending |
| 7 | Field observation accepted once despite retry/replay | Core observation/encrypted-observation replay/conflict PocketIC tests; field sync/idempotency tests | Test evidence present; pilot acceptance owner pending |
| 8 | Metric output matches approved reference fixture within stated precision | `rust/crates/kokonut-metric` differential fixtures/tests; metric manifest 141 implemented keys; shared fixture suites | Test evidence present; pilot acceptance owner pending |
| 9 | Calculation recorded as unverified before human review | Metric/observation Draft/Submitted status lifecycle tests; governed review/publish tests | Test evidence present; pilot acceptance owner pending |
| 10 | Different authorized reviewer can verify | Independent review/verification tests across observations, harvest, farm activity, true-cost, traceability/forms etc. with creator/reviewer separation | Test evidence present; pilot acceptance owner pending |
| 11 | Unauthorized or same-person prohibited review is denied | Self-review denial and unauthorized/member/cross-tenant denial tests in review suites | Test evidence present; pilot acceptance owner pending |
| 12 | Publication follows approved workflow and is attributed to publisher | Workflow publication lifecycle tests; actor/publisher attribution and audit tests | Test evidence present; pilot acceptance owner pending |
| 13 | Evidence digest verification succeeds and tampering is detected | Observation payload/evidence digest tamper-detection unit/PocketIC tests; export/analytics digest binding tests | Test evidence present; pilot acceptance owner pending |
| 14 | All state survives a canister upgrade | PocketIC upgrade persistence suites across core/analytics/forms/ops/strategy/field/import/provider and slice-specific tests | Test evidence present; pilot acceptance owner pending |
| 15 | Pending workflow is restored after upgrade | Workflow schedule/outbox upgrade persistence tests (including W1b replay lineage) | Test evidence present; pilot acceptance owner pending |
| 16 | EAS submission records chain ID, contract, schema, transaction and confirmation state | Core Phase 4 attestation chain config/signed-transaction/submission records and tests; ops read-only chain observation records/tests; Celo mainnet production scope verified read-only at block `86609622` ([production scope](phase-9-eas-celo-production-scope.md)); owner-gated [activation plan](phase-9-eas-celo-production-activation-plan.md) and [scope packets](phase-9-eas-celo-schema-registration-scope.md) prepared | **Partial / owner gates:** Celo mainnet production scope confirmed for recording/planning only; new `Kokonut Metric` schema not registered, canister signer not authorized, no production chain configuration or live EAS submission; remaining chain/import owner inputs PENDING |
| 17 | Chain failure does not falsely mark claim as attested | Core attestation/submission state separation and failure/retry/confirmation tests; Option B2 fresh resolver attester gates on sign/submit; no live chain write; production scope record identifies open signer/schema/RPC/finality gates; [attestation execution scope](phase-9-eas-celo-attestation-execution-scope.md) records failure/ambiguous/reorged boundaries | **Partial / owner gate:** live failure/reorg/canary evidence not produced; Celo mainnet production schema/signer/configuration/live-write gates PENDING |
| 18 | Public page displays only approved public fields | Analytics `analytics_public_projection` allowlist tests (Published + Public + explicit consent + non-empty summary); private/partner/non-consent denial tests; public projection docs | **Partial / owner gate:** rendered tests/anonymous captures only; signed-in Orca public-page acceptance deferred (OD-02) |
| 19 | Public proof independently checked against relevant chain and/or certified ICP response | Core/analytics digest and chain-read tests/documentation; Celo mainnet contract/schema read-only verification recorded in [production scope](phase-9-eas-celo-production-scope.md); activation plan and scope packets record owner-gated evidence steps; no populated public proof or live chain anchor | **Open / owner gate:** independent public proof and live Celo mainnet attestation confirmation evidence not produced |
| 20 | Unit, PocketIC, frontend and security tests pass on exact commit | Reviewed-head CI/Security/ICP runs recorded in [exact-commit ledger](cutover-and-ledger.md) for merged slices; local contract/clippy/frontend/secret checks in slice evidence docs | **Evidence per merged head; final pilot-acceptance head run and owner acceptance pending** |

## 2. Per-domain closure decision matrix (owner decisions pending)

All ten domain evidence documents record `Status: evidence-collection` and
`Owner decision: pending`. No domain is retired and no legacy asset is deleted.
The owner may record any of `proceed / repeat-evidence / defer / stop`
separately per domain after reviewing the linked evidence and open owner gates.

| Domain | Evidence document | Current state | Principal open owner gates / evidence needed | Owner decision |
|---|---|---|---|---|
| Farm operations | [retirement/farm-operations.md](retirement/farm-operations.md) | evidence-collection | G1/G3/G5/G6 dispositions recorded; reporting parity/consumer cutover and OD-02 browser remain owner-gated/open | pending |
| Inventory + harvest | [retirement/inventory-harvest.md](retirement/inventory-harvest.md) | evidence-collection | IH1b/IH2b/IH3b-1/IH3b-2 and owner-confirmed metadata-only Harvest loss summary reporting implemented with summary Partner/Public visibility and owner-only retraction; remaining metadata/source_raw/unconfirmed legacy fields, reporting/consumer parity (OD-04) and OD-02 browser open | pending |
| Traceability | [retirement/traceability.md](retirement/traceability.md) | evidence-collection | R1b/R2b/R6b and owner-confirmed metadata-only Traceability batch/certificate summary implemented with summary Partner/Public visibility and owner-only retraction; remaining metadata/review-workflow gate details, legacy reporting/certificate/chain consumer parity (OD-04/OD-14) and OD-02 browser open | pending |
| True cost + controls | [retirement/true-cost.md](retirement/true-cost.md) | evidence-collection | T1b and owner-confirmed metadata-only True cost statement summary reporting implemented with summary Partner/Public visibility and owner-only retraction; remaining reporting/export/dashboard parity (OD-04), G2 cutover and OD-02 browser open | pending |
| 8 Forms of Capital | [retirement/forms-capital.md](retirement/forms-capital.md) | evidence-collection | OD-11 formulas/thresholds/composite report and legacy consumers remain reference/deferred; owner-confirmed metadata-only Forms capital summary implemented with summary Partner/Public visibility and owner-only retraction; remaining legacy reporting/consumer parity (OD-04) and OD-02 browser open | pending |
| Governance + strategy | [retirement/governance-strategy.md](retirement/governance-strategy.md) | evidence-collection | G1–G4 mapping-only/deferral recorded; remaining role/consumer cutover, reporting parity and OD-02 browser open | pending |
| Analytics + reporting | [retirement/analytics-reporting.md](retirement/analytics-reporting.md) | evidence-collection | AR1/AR3/AR4 dispositions recorded; AR2/G2/AR5 deferred; bounded True cost, Metrics, Harvest, Traceability, Forms and Workflow/provider reporting slices confirmed/implemented (metadata-only) with Partner/Public summary visibility and owner-only summary retraction; remaining legacy reporting scope/parity confirmations, retention/TTL/legal-hold, partner reader and OD-02 browser open | pending |
| Workflows + providers | [retirement/workflows-providers.md](retirement/workflows-providers.md) | evidence-collection | W1b and owner-confirmed metadata-only Workflow outbox/Provider operations summaries implemented with summary Partner/Public visibility and owner-only retraction; W3/W4/W6 and live providers OD-08 deferred; legacy reporting/observability parity, consumer cutover and OD-02 browser open | pending |
| Supervised agents | [retirement/supervised-agents.md](retirement/supervised-agents.md) | evidence-collection | SA1–SA6 dispositions recorded; G5 browser/OD-02 open; live provider/consumer gates owner-gated | pending |
| Metrics | [retirement/metrics.md](retirement/metrics.md) | evidence-collection | All 141 keys implemented; Phase 9 owner-confirmed metadata-only Metrics verified-values summary slice implemented with summary Partner/Public visibility and owner-only retraction; remaining G4 reporting/export and G5 browser gates open; domain retirement decision owner-only | pending |

## 3. Owner-only inputs required before pilot acceptance

1. **Readiness inputs:** owner directions were recorded 27 Dec 2026 (see
   [phase-9 readiness inputs](phase-9-readiness-inputs.md) and
   [owner decision forms](phase-9-owner-decision-forms.md)); supply/approve all
   remaining unfilled PENDING entries (production key/cycles/recovery/
   controller custody/offline unrecoverable-passphrase policy, operational
   alerting/thresholds/backup-restore/canary/rollback/incident inputs,
   real-source import manifest/approval, and remaining EAS/Celo production
   scope inputs: new `Kokonut Metric` schema registration, resolver signer
   authorization, RPC/provider/finality, production key/controller/cycles,
   monitoring/security review and deployment/live-write approvals; verified
   production scope facts are in
   [production scope](phase-9-eas-celo-production-scope.md) and the
   owner-gated step sequence/scope packets are in
   [activation plan](phase-9-eas-celo-production-activation-plan.md)).
2. **Reporting scope confirmations:** the six bounded metadata-only reporting
   slices — True cost statement summary, Metrics verified-values summary,
   Harvest loss summary, Traceability batch/certificate summary, Forms
   capital summary and Workflow outbox/Provider operations summaries — were
   owner-confirmed and implemented, and the owner-confirmed
   [Partner/Public summary visibility scope](reporting-scope-partner-public-visibility.md)
   and owner-only summary retraction were implemented ([evidence](partner-public-summary-visibility-reporting.md));
   any further report/projection/reader/export/visibility/parity/cutover slice
   requires a separate owner-confirmed scope packet and the relevant
   retention/privacy review.
3. **Independent reviews and gates:** name independent cryptographic/security
   reviewers with exact head/files and record findings (review package prepared
   27 Dec 2026 in
   [independent review package](independent-review-package-2026-12-27.md);
   engagement deferred by owner); keep OD-01 real data, OD-02 signed-in Orca
   acceptance, OD-04 retention/parity/cutover, OD-08 live providers, OD-10
   production/recovery/acceptance and domain retirement as separate owner
   decisions.
4. **Per-domain decision:** record `proceed / repeat-evidence / defer / stop`
   individually for each of the ten domains; no blanket recommendation or
   agent-recorded retirement is implied here.

## 4. Non-claims

This preparation matrix makes no claim that the Adelphi pilot is accepted,
production-ready, browser-verified, chain-attested, imported, provider-live or
retired. It records current test/documentation evidence and explicit open
owner gates only. No code, schema, Candid, bindings, fixtures, legacy deletion
or owner decision is changed by this document.
