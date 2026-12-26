# Candidate acceptance check mapping

**Status:** mapping snapshot prepared under the
[domain retirement readiness plan](../domain-retirement-plan.md). This
document maps all **30** candidate disposable acceptance checks listed in the
[repository transition inventory](../repository-transition-inventory.md) to
current ICP test coverage or explicit disposition.

This mapping does **not** delete, edit, or retire any legacy script or
evidence. A legacy script remains in place until its domain assertions are
accepted in ICP and the owner authorizes cleanup. Per the transition inventory,
the original table is a 2 December 2026 planning map; this document records the
current disposition.

## Disposition meanings

- `mapped-existing`: the assertion is covered by existing Rust/PocketIC,
  frontend, or kernel tests; legacy-specific infrastructure is explicitly
  replaceable or not the ICP contract.
- `partially-mapped`: the core assertion is covered, but domain-specific fields
  or a legacy consumer path remain a tracked gap in the domain evidence.
- `port-needed`: no sufficient ICP assertion or domain record exists yet; a
  focused gap-fix PR is required before the legacy check can be retired.
- `owner-decision`: the capability is outside the current selected ICP canister
  surface and requires an owner scope/defer/retire decision before any port or
  deletion.

## Mapping

| Candidate check | ICP coverage or target | Disposition | Notes |
|---|---|---|---|
| `scripts/check-analytics-event-aggregation-disposable.py` | `kokonut_analytics` projection/reconciliation tests (`analytics_registry.rs`); core workflow outbox tests (`upgrade_persistence.rs`) | port-needed | Deterministic event aggregation per scope is not implemented as an ICP projection builder; projection digests/reconcile cover part of the contract |
| `scripts/check-clickhouse-outbox-operator-disposable.py` | Core workflow outbox claim/ack/fail/retry/dead-letter/replay tests (`upgrade_persistence.rs`) | mapped-existing | ClickHouse SQL sink is replaceable/outside target; outbox authorization, idempotency and failure behavior are covered |
| `scripts/check-clickhouse-retention-disposable.py` | Field evidence retention/legal-hold prune decision tests (`field_registry.rs`); analytics canister has no automatic pruning | partially-mapped | Field evidence prune decision blocks legal holds; a global analytics/ClickHouse retention policy remains owner input and no automatic pruning is claimed |
| `scripts/check-environmental-baseline-capture-disposable.py` | Observation lifecycle/evidence/tamper/rework tests (`upgrade_persistence.rs`); field evidence/capture tests (`field_registry.rs`) | mapped-existing | Generic observation/evidence binding covers location/source/capture/evidence tamper and rework; no separate environmental-baseline record is claimed |
| `scripts/check-extension-learning-writes-disposable.py` | No ICP extension-learning record; governance/strategy evidence doc tracks legacy extension/learning consumers | port-needed | Authorization/workflow/location assertions need an owner-scoped extension-learning model or explicit deferral |
| `scripts/check-farm-activity-operations-disposable.py` | `kokonut-core/tests/farm_operations.rs`; farm-operations evidence doc | partially-mapped | Lifecycle, permissions, location scope and replay are covered; legacy relationship/consent/use-gate parity gaps G1–G4 remain |
| `scripts/check-farm-activity-workflow-event-acl-disposable.py` | `farm_operations.rs` transition/replay/audit tests; core audit tests in `upgrade_persistence.rs` | mapped-existing | Accepted transitions append actor-attributed audit events once; no separate legacy workflow-event table is claimed |
| `scripts/check-farm-task-framework-step-scope-disposable.py` | No ICP farm-task framework record; farm-operations evidence gap G1 | port-needed | Task-step scope and retry assertions need the farm-task relationship model/gap-fix PR |
| `scripts/check-forecast-resource-location-scope-disposable.py` | `kokonut-analytics` location-scoped projection/reconcile tests; `kokonut_provider` deterministic sandbox tests | partially-mapped | Location-scoped digests and deterministic provider records exist; forecast/resource provider adapter is not implemented and remains owner-gated |
| `scripts/check-gateway-tenant-context-disposable.py` | Core callers/membership/cross-tenant tests (`upgrade_persistence.rs`, `integration_delegation.rs`) | mapped-existing | Caller principal and current membership/delegation determine tenant access; request fields cannot grant access |
| `scripts/check-governance-proposal-lineage-created-at-disposable.py` | Core governance proposal/decision-lineage tests (`upgrade_persistence.rs`: proposal lifecycle, append-only decision history) | mapped-existing | Creation/order metadata and append-only actor-attributed decisions are tested |
| `scripts/check-governance-tension-created-at-disposable.py` | Core governance tension create/read/replay/upgrade/audit tests (`upgrade_persistence.rs`) | mapped-existing | Tension ordering, ownership, audit and upgrade stability are covered |
| `scripts/check-governance-tension-location-actions-disposable.py` | Core governance tension organization scoping/denial tests; tension input has no location field | port-needed | Location-specific tension actions require a domain schema/authorization gap-fix PR; no location semantics are invented |
| `scripts/check-isolated-worker-runtime-write-boundary-disposable.py` | Core workflow outbox tests (`upgrade_persistence.rs`); provider canister authorization/isolation tests (`provider_registry.rs`) | partially-mapped | Bounded authorization/outbox failure/replay behavior is covered in canister tests; no standalone external worker identity model exists in ICP; W5 mapping-only recorded 24 Dec 2026 (worker/operator identities map to owner/member capabilities; per-attempt history deferred) and live workers remain owner-gated |
| `scripts/check-landscape-capture-disposable.py` | Geospatial polygon validation tests (`geospatial_canister.rs`); observations/evidence tests; field evidence tests | partially-mapped | Geometry/lineage/evidence primitives are covered; a landscape-specific capture record is not separately implemented |
| `scripts/check-metric-value-kernel-disposable.py` | `kokonut-metric` formula tests; metric computation/review/public-gate tests in `upgrade_persistence.rs` | mapped-existing | Versioned deterministic formulas, draft status, independent review and public gates are covered for implemented formulas; full 141-key scope remains tracked in metrics evidence doc |
| `scripts/check-mobile-credential-functions-disposable.py` | `kokonut-field/tests/field_registry.rs` device/consent/sync/revocation/replay tests; field client protocol/frontend queue tests | mapped-existing | Device/consent/location binding, revocation and replay denial are covered in the field canister/client contract |
| `scripts/check-nutrient-input-cost-currency-disposable.py` | Core true-cost ledger tests cover integer cents; no nutrient currency conversion model | port-needed | Explicit unit/currency/conversion/rounding policy is not implemented; no conversion values are invented |
| `scripts/check-operator-tenant-context-disposable.py` | Core membership/role/cross-tenant tests (`upgrade_persistence.rs`, `integration_delegation.rs`) | mapped-existing | Membership and capabilities, not request fields or email, determine organization access |
| `scripts/check-price-observation-worker-disposable.py` | Core workflow outbox tests; `kokonut_provider` deterministic sandbox/receipt/disposition tests; provider evidence doc | partially-mapped | Deterministic provider/outbox records are covered; live price-observation worker/provider is not implemented and requires separate owner approval |
| `scripts/check-prm-portfolio-metric-scope-disposable.py` | `kokonut_analytics` location-scoped projection/reconcile tests; metric formula/version/digest tests; metrics scope decision | port-needed | Portfolio aggregation/reporting over authorized member scopes is not implemented; primitive scope/version provenance exists |
| `scripts/check-procurement-supplier-comparison-disposable.py` | `kokonut-core/tests/supplier_registry.rs` bounded supplier profile/quality assessment records; comparison query absent | partially-mapped | Owner-selected first slice implemented 17 Dec 2026 (`supplier_profile` + `supplier_quality_assessment` create/get/list); supplier comparison/efficiency/bulk-savings formulas and remaining procurement tables/views deferred/reporting-only |
| `scripts/check-public-ebf-scorecard-runtime-boundary-disposable.py` | Public projection gates in observations/metrics (`upgrade_persistence.rs`) and analytics allowlist (`analytics_registry.rs`) | partially-mapped | General public allowlist/consent/verified gates are covered; EBF-specific scorecard schema/fields are not implemented |
| `scripts/check-quality-grade-runtime-boundary-disposable.py` | `kokonut-core/tests/traceability.rs` quality event/evidence tests; traceability evidence doc | partially-mapped | Quality event authorization/evidence is covered; legacy grade/runtime/public-boundary fields and reporting parity remain traceability gaps |
| `scripts/check-report-generator-readonly-disposable.py` | `kokonut_analytics` snapshot/export/reconcile tests (`analytics_registry.rs`) | mapped-existing | Analytics snapshot/export/manifest operations bind projection digests and do not mutate source domains; no report-generator worker exists in ICP |
| `scripts/check-revenue-stream-location-join-disposable.py` | `kokonut_analytics` location-scoped projections; true-cost ledger tests | port-needed | Explicit revenue-stream/farm-location join model is not implemented; no join semantics are invented |
| `scripts/check-solution-lifecycle-runtime-boundary-disposable.py` | `kokonut-core/tests/solution_lifecycle.rs` bounded solution identity + append-only discovered event records; legacy runtime/transition graph absent | partially-mapped | Owner-selected first slice implemented 18 Dec 2026 (create/get/list solution + event record/list); transition graph/links/gates/evaluations/downstream operations and legacy runtime writes deferred; legacy runtime SELECT-only boundary unchanged |
| `scripts/check-tenant-owner-transfer-disposable.py` | Core controller-attested ownership recovery and membership tests (`upgrade_persistence.rs`) | mapped-existing | Owner recovery removes old owner/updates membership atomically with audit and replay checks; self-service ownership-transfer semantics remain owner-gated |
| `scripts/check-thesaurus-runtime-boundary-disposable.py` | `kokonut_forms` read-only canonical Forms dictionary tests (`forms_registry.rs`) | partially-mapped | Canonical dictionary read is covered; a thesaurus/vocabulary write-authority model is not implemented |
| `scripts/check-time-delay-runtime-boundary-disposable.py` | Core workflow timer recovery/missed-work sweep/upgrade tests (`upgrade_persistence.rs`) | mapped-existing | Delayed schedules survive upgrade/restart, honor due-time/authorization and avoid duplicate event intents in tested scenarios |

## Port and owner-decision backlog

The mapping identifies these follow-up groups; none authorizes deleting a
legacy script:

- **Port-needed:** analytics event aggregation, extension-learning writes,
  farm task framework step scope, governance tension location actions, nutrient
  input cost/currency policy, PRM portfolio aggregation, revenue-stream location
  join, and related domain gap-fix PRs.
- **Deferred / owner gates:** remaining procurement tables/formulas/views and
  solution lifecycle transition graph/links/gates/evaluations/downstream
  operations; provider live workers and global retention policy remain separate
  owner gates.
- **Tracked partial gaps:** farm relationship/consent parity, landscape
  capture, isolated worker identity model (W5 mapping-only recorded; model
  deferred), price-observation worker, procurement
  supplier comparison (supplier profile/quality assessment records implemented;
  formulas/tables deferred), solution lifecycle runtime boundary (identity and
  discovered events implemented; graph/runtime writes deferred), EBF scorecard
  fields, quality-grade boundary, and thesaurus write authority.

## Phase 8 port and owner-decision triage

The original Phase 8 triage left all mapping dispositions unchanged; the 17 Dec
2026 OD-09 first-slice selection moved procurement/supplier comparison and
solution lifecycle from `owner-decision` to `port-needed`, then the two
first-slice implementations moved both to `partially-mapped`. All legacy checks
remain in place. Current counts across the 30 checks: **12 mapped-existing**,
**11 partially-mapped**, **7 port-needed**, **0 owner-decision**. The 18
non-mapped checks have the following exact next assertion/consumer and
dependency. A check may be retired only after the ICP assertion or explicit
owner disposition is accepted in a merged PR; deletion remains blocked for
every row below.

| Candidate check | Disposition | Missing assertion or consumer | Next step | Dependency | Deletion status |
|---|---|---|---|---|---|
| `check-analytics-event-aggregation-disposable.py` | port-needed | Deterministic event aggregation per scope is not implemented as an ICP projection builder | Owner-deferred 26 Dec 2026 (AR5; [analytics reporting AR2/AR5 disposition](../analytics-reporting-ar2-ar5-disposition.md)); keep script reference; no port/deletion; no event-grouping/scope semantics invented | Analytics-reporting G1/G2/G3; OD-04 reporting scope | blocked |
| `check-clickhouse-retention-disposable.py` | partially-mapped | Global analytics/ClickHouse retention and legal-hold policy is not defined; field prune decisions cover only field evidence | AR5 keeps partially-mapped/deferred 26 Dec 2026; owner retention/legal-hold policy remains OD-04 pending; no automatic TTL pruning; no deletion | OD-04; AGENTS.md ClickHouse TTL rule | blocked |
| `check-extension-learning-writes-disposable.py` | port-needed | No ICP extension-learning record or authorization/workflow/location assertion | Record owner scope/deferral decision, then focused governance extension-learning PR or explicit candidate-only deferral | Governance+strategy G1/G3; OD-09 | blocked |
| `check-farm-activity-operations-disposable.py` | partially-mapped | Legacy farm relationship, consent/use-gate and draft-edit assertions are crosswalked but not represented in core | Record OD-06 field/use-gate/draft-edit decisions, then add focused farm parity tests or explicit deferral | Farm operations G1–G4; OD-06 | blocked |
| `check-farm-task-framework-step-scope-disposable.py` | port-needed | No ICP farm-task framework relationship model or step-scope/retry assertions | Record OD-06 farm-task relationship scope decision, then focused model PR or explicit deferral | Farm operations G1; OD-06 | blocked |
| `check-forecast-resource-location-scope-disposable.py` | partially-mapped | Forecast/resource provider adapter is absent; location digests and deterministic provider records exist | Record OD-08 live-provider decision; keep deterministic provider/outbox assertions as current coverage; AR5 keeps this row reference/deferred (OD-08 sandbox-only/live-deferred) | Workflows+providers G2; OD-08 | blocked |
| `check-governance-tension-location-actions-disposable.py` | port-needed | Tension input has no location field or location-specific action authorization | Record owner domain schema/authorization decision, then focused governance PR or explicit deferral | Governance+strategy G1/G3; OD-09 | blocked |
| `check-isolated-worker-runtime-write-boundary-disposable.py` | partially-mapped | No standalone external worker identity model; bounded core authority/outbox tests exist | W5 mapping-only recorded 24 Dec 2026 (worker/operator identities map to owner/member capabilities; per-attempt history deferred); keep canister isolation assertions; standalone model/live workers remain owner-gated/deferred; AR5 keeps this row reference/deferred (OD-12) | Workflows+providers G4; OD-12 | blocked |
| `check-landscape-capture-disposable.py` | partially-mapped | Landscape-specific capture record is absent; geospatial/observation/evidence primitives exist | Record owner landscape model scope decision, then focused observation/geospatial PR or deferral | Owner scope decision; geospatial/observation evidence | blocked |
| `check-nutrient-input-cost-currency-disposable.py` | port-needed | No explicit nutrient unit/currency/conversion/rounding policy or model | Record OD-07 unit mapping and owner currency-conversion policy, then focused true-cost/input parity PR | OD-07; true-cost G1/G3 | blocked |
| `check-price-observation-worker-disposable.py` | partially-mapped | Live price-observation worker/provider is absent; deterministic provider/outbox records exist | Record OD-08 live-provider decision; keep deterministic provider/outbox assertions as current coverage | Workflows+providers G2; OD-08 | blocked |
| `check-prm-portfolio-metric-scope-disposable.py` | port-needed | Portfolio aggregation/reporting over authorized member scopes is absent; primitive scope/version provenance exists | Owner-deferred 26 Dec 2026 (AR5; [analytics reporting AR2/AR5 disposition](../analytics-reporting-ar2-ar5-disposition.md)); keep script reference; no portfolio member-scope aggregation port/deletion | Analytics-reporting G1/G2; OD-04 | blocked |
| `check-procurement-supplier-comparison-disposable.py` | partially-mapped | Supplier profile and quality assessment records implemented; comparison/efficiency/bulk-savings formulas and other procurement tables/views absent | Keep bounded core records/assertions; port comparison only after separate owner scope; defer other tables/formulas/reporting-only | OD-09; [procurement supplier slice](../procurement-supplier-slice.md) | blocked |
| `check-public-ebf-scorecard-runtime-boundary-disposable.py` | partially-mapped | EBF-specific scorecard schema/fields are absent; general public allowlist/consent/verified gates exist | Owner-deferred 26 Dec 2026 (AR5; [analytics reporting AR2/AR5 disposition](../analytics-reporting-ar2-ar5-disposition.md)); keep partially-mapped coverage and script reference; no EBF schema/projection/allowlist port/deletion | Analytics-reporting G1/G3; OD-04 | blocked |
| `check-quality-grade-runtime-boundary-disposable.py` | partially-mapped | Legacy quality-grade/runtime/public-boundary fields and reporting parity are absent; quality auth/evidence exists | Record OD-14 crosswalk decisions, then focused traceability field/lifecycle/reporting PR or deferral | Traceability G1/G2/G4; OD-14 | blocked |
| `check-revenue-stream-location-join-disposable.py` | port-needed | Explicit revenue-stream/farm-location join model is absent | Owner-deferred 26 Dec 2026 (AR5; [analytics reporting AR2/AR5 disposition](../analytics-reporting-ar2-ar5-disposition.md)); keep script reference; no revenue-stream/location join port/deletion | Analytics-reporting G1/G3; OD-04 | blocked |
| `check-solution-lifecycle-runtime-boundary-disposable.py` | partially-mapped | Solution identity and append-only discovered event records implemented; transition graph/links/gates/evaluations/downstream operations and legacy runtime writes absent | Keep bounded core assertions; port transition graph/runtime boundary only after separate owner scope; legacy runtime SELECT-only unchanged | OD-09; [solution lifecycle slice](../solution-lifecycle-slice.md) | blocked |
| `check-thesaurus-runtime-boundary-disposable.py` | partially-mapped | Canonical Forms dictionary read is covered; thesaurus/vocabulary write-authority model is absent | Record owner Forms vocabulary scope decision, then focused write-authority PR or deferral | Forms G1/G6; OD-05 | blocked |

## Non-claims

- No legacy acceptance script or evidence is deleted or retired by this
  mapping.
- No production deployment, live provider/chain/import, or production
  acceptance is claimed.
- The mapping does not make domain evidence-ready; domain gap registers remain
  the source of blocking retirement gaps.
