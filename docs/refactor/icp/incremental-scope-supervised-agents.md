# Incremental scope proposal — Supervised agents (G1–G5)

**Status:** proposal for owner decision updated 26 Dec 2026. **Owner selected
SA3 mapping-only disposition 25 Dec 2026 in
[role capability mapping](supervised-agents-role-capability-mapping.md):
legacy ai_summary operator scopes, worker source identities/readers and worker
task attribution/request/result receipts map to existing controller/owner-
delegation/human-review capabilities; no standalone external worker identity
model, worker credentials/principal record, role template or location-scoped
grant is added, and worker receipts/attempt history remain deferred.**
**Owner selected SA5 explicit deferral under OD-04 25 Dec 2026 in
[SA5 provenance/reporting disposition](supervised-agents-sa5-provenance-reporting-disposition.md):
legacy provenance/attribution inventories, provenance outputs, worker
observability, dashboards and reports remain legacy reference; no telemetry
pipeline, field/source-digest mapping or reporting parity; G4
deferred-owner-decision.** **Owner selected SA6 consumer/browser mapping-only
disposition 25 Dec 2026 in
[SA6 consumer/browser disposition](supervised-agents-sa6-consumer-browser-disposition.md):
consumer inventory/rollback mapping recorded; all legacy consumers remain
legacy reference/owner-gated under rollback checkpoint; no cutover/deletion;
`/ops/agents` rendered tests retained as functional UI evidence only; G5
signed-in Orca gate remains open under OD-02.** **Owner selected SA1 explicit
deferral of legacy domain agents/manifests/task registry/worker profiles 25
Dec 2026 in
[SA1 domain agents disposition](supervised-agents-sa1-domain-agents-disposition.md):
legacy artifacts remain legacy reference/deferred; core retains only the three
closed capabilities; no new capability/action/manifest field/worker profile;
G1 deferred-owner-decision.** **Owner selected SA4 mapping/disposition with
explicit deferral of legacy safety implementations 25 Dec 2026 in
[SA4 safety disposition](supervised-agents-sa4-safety-write-boundary-disposition.md):
legacy HIGH_RISK_ACTIONS/GOVERNED_COLLECTIONS/draftable exceptions/EBF cap/
assert_agent_safety triggers/source-reader policies/Directus roles/
write-boundary inventory remain legacy reference/deferred; core closed
capabilities/actions, human ReviewGovernance review, registered-agent denial
and no autonomous verify/publish/attest/approve/spend/elevate unchanged; no
new policy/threshold/trigger/role/test ported; G3 deferred-owner-decision.**
**Owner selected SA2 explicit deferral 25 Dec 2026 in
[SA2 task/provenance disposition](supervised-agents-sa2-task-provenance-disposition.md):
legacy task/AI-summary/source-reference/result-replay/risk fields remain
legacy reference/deferred; core AgentTask/AgentProvenance/AgentAction keep
existing bounded fields/digests/actions; no new field/type/bounds/digest or
schema/Candid/Wasm change; SA2 fields deferred (no gap status change beyond
existing G1/G3/G4 deferred).** **Owner accepted keeping G5 open/deferred under
OD-02 26 Dec 2026 in
[supervised agents G5 browser acceptance disposition](supervised-agents-g5-browser-acceptance-disposition.md):
SA6 consumer/browser mapping and rollback checkpoint unchanged; rendered
`/ops/agents` tests remain functional UI evidence only; no signed-in Orca
capture, browser acceptance, UI/consumer cutover or legacy deletion; G5
remains open/blocking under OD-02.** No legacy agent module/manifest/task-registry/
worker-profile mapping, capability extension, real worker identity
implementation, safety/source-reader/write-boundary policy port, new
provenance/reporting output mapping, consumer cutover implementation or
browser acceptance is approved by this document; no code, schema, Candid or
deletion change is implemented here, and the Supervised agents domain remains
evidence-collection / owner decision pending.** OD-08 live-provider scope
remains explicitly deferred and OD-04 keeps reports/exports/dashboards
reference and mapping docs only.

Source basis: [supervised agents retirement](retirement/supervised-agents.md),
[supervised agents G5 browser acceptance disposition](supervised-agents-g5-browser-acceptance-disposition.md),
[SA6 consumer/browser disposition](supervised-agents-sa6-consumer-browser-disposition.md),
`services/agents/` (`base.py`, `manifest.py`, `safety.py`, `task_registry.py`,
`tasks.py`, `worker_cli.py`, `worker_draft.py`, `ai_summary.py`, domain agents),
`schemas/postgres/350_agent_safety_triggers.sql`,
`521_location_scoped_ai_summary_review.sql`,
`522_authenticated_ai_summary_drafts.sql`,
`523_ai_summary_source_references.sql`,
`524_ai_summary_global_source_references.sql`,
`529_signed_agent_ai_summary_drafts.sql`,
`539_agent_worker_structured_result_replay.sql`,
`547_signed_ai_summary_inspection_source.sql`,
`578_authenticated_agent_safety_trigger.sql`,
`594_retire_shared_agent_source_identity.sql`,
`595_agent_task_draft_attribution.sql`,
`596_agent_task_run_review_attribution.sql`,
`597_ai_summary_operator_run_review_attribution.sql`,
`598_agent_safety_superuser_session_guard.sql`,
`628_authenticated_agent_task_requests.sql`,
`663_runtime_agent_action_log_read_only.sql`,
`rust/crates/kokonut-agent/src/lib.rs`,
`rust/canisters/kokonut-core/src/lib.rs` (agent registry/delegation/task/
action/human-review methods and `upgrade_persistence.rs` tests),
[docs/refactor/agent-output-provenance-inventory.md](../agent-output-provenance-inventory.md),
[docs/refactor/agent-task-attribution-inventory.md](../agent-task-attribution-inventory.md),
[docs/refactor/agent-write-boundary-inventory.json](../agent-write-boundary-inventory.json),
[docs/refactor/agents-domain-rules-reference.md](../agents-domain-rules-reference.md),
[candidate acceptance check mapping](retirement/candidate-acceptance-check-mapping.md),
and `tests/fixtures/icp-retirement/adelphi/supervised-agents.json`. No
dedicated supervised-agents crosswalk fixture is present under
`tests/fixtures/icp/`; the retirement fixture is synthetic only.

## Already present in core

- Closed `AgentCapability` enum: `GovernanceSnapshotRead`, `GovernanceDraft`,
  `GovernanceDraftSubmit`. The crate explicitly excludes `Verify`, `Publish`,
  `Attest`, `Approve`, `Spend`, `VerifyGovernance`, `PublishGovernance`,
  `AttestEas`, `Pay`, `Transfer`, `Execute`, `Admin` and arbitrary tools/URLs/
  code.
- `SchemaRef` (`name`, `version`, `digest`), `AgentResourceLimits`
  (`max_instructions`, `max_cycles`, `max_output_bytes`, `max_tool_calls`,
  capped by a hard bound) and `AgentManifest` (`version`, non-empty bounded
  capabilities, `input_schema`, `output_schema`, `max_resource_limits`); no
  arbitrary URLs, tools, code, credentials, model/provider keys, secrets,
  policy language or external actions in manifests.
- `AgentRegistration` (`agent_principal`, `controller`, `manifest_version`,
  `manifest_hash`, `manifest`, status `Active`/`Suspended`/`Revoked`,
  `created_at_ns`) with controller-only registration/management, agent
  principal distinct from controller and self-management denial.
- `AgentDelegation` (`delegation_key`, `organization_id`, `agent_principal`,
  `granted_by`, capabilities subset of manifest, `created_at_ns`,
  `expires_at_ns`, `revoked_at_ns`, status `Active`/`Revoked`) with subset
  validation, non-widening, non-renewal, revocation, self-grant denial and
  owner-only grant; replay/conflict, paging and cross-tenant controls tested.
- `AgentTask` (`task_id`, `organization_id`, `agent_identity`,
  `task_definition`, `originating_workflow`, status `Draft`/`Submitted`/
  `Accepted`/`Rejected`, `input_digest`, `output_digest`, `output:
  AgentDraftOutput { title, body }`, `provenance: AgentProvenance { task_id,
  agent_identity, originating_workflow, source_records, source_version,
  snapshot_digest, created_at_ns }`, timestamps, `human_review:
  Option<AgentHumanReview { accepted, actor, reason, timestamp_ns }>`).
- Append-only `AgentAction` (`action_key`, `task_id`, `actor`, closed
  `AgentActionType` `TaskCreated`/`DraftGenerated`/`Submitted`/`HumanAccepted`/
  `HumanRejected`, optional reason/input_digest/output_digest,
  `occurred_at_ns`). Methods: `register_agent`, `get_agent`, `list_agents`,
  `revoke_agent_registration`, `delegate_agent_capabilities`,
  `revoke_agent_delegation`, `list_agent_delegations`, `create_agent_task`,
  `get_agent_task`, `list_agent_tasks`, `submit_agent_task`,
  `accept_agent_task`, `reject_agent_task`, `list_agent_actions`.
- Core task creation requires delegated `GovernanceDraft` +
  `GovernanceSnapshotRead`; submission requires `GovernanceDraftSubmit`;
  human accept/reject requires `ReviewGovernance` and a human reviewer, with
  no autonomous verify/publish/attest/approve/spend/elevate; no external
  telemetry or worker-identity registry claim exists.
- Core tests cover controller/agent role separation, manifest/delegation
  validation, self-grant and registered-agent denial, task/action lifecycle,
  human review separation, replay/conflict, paging, audit, cross-tenant denial
  and upgrade persistence. Core artifact budget is owner-raised 5120 KiB; latest recorded manifest-equivalent core artifact is 4615.9 KiB (504.1 KiB headroom; 233 methods) at the #440 docs-only head.

## Legacy source facts (inventory only, not selected mappings)

- `services/agents` contains 24 Python modules including `base.py`
  (`SynthesisAgent` read-first orchestration), `manifest.py` (required manifest
  fields `agent_name`, `version`, `description`, `inputs`, `outputs`, plus
  example `pricing`/`marketplace_logic` and CID/hash/local-sha256 metadata),
  `safety.py`, `task_registry.py`, `tasks.py`, `worker_cli.py`,
  `worker_draft.py`, `ai_summary.py` and domain agents (`bio_factory_agent`,
  `capital_efficiency_agent`, `cids_agent`, `commons_agent`,
  `delphi_facilitator_agent`, `ebf_calibration_agent`,
  `ebf_evidence_gap_agent`, `ebf_scorecard_agent`, `ecological_modeling_agent`,
  `feedback_agent`, `gnh_agent`, `kokonut_commons_agent`,
  `open_source_capitalist_agent`, `organic_readiness_agent`,
  `regenerator_agent`, `resilience_agent`, `wellbeing_agent`).
- `task_registry.py` maps 13 synthesis task keys (including
  `ai_summary_synthesis` and domain synthesis keys) exactly one-for-one to
  dedicated worker keys, with a runtime equality check. `tasks.py` defines a
  `TASK_CATALOGUE` with task descriptions, risk, inputs, outputs, writes and
  high-risk flags (for example `cids_export`, `feedback_synthesis`); it also
  defines source-view allowlists and artifact digest logic. `worker_cli.py`
  maps registered synthesis tasks to source identities/readers and supports
  read-only runs or receipt-gated draft persistence; `worker_draft.py` is a
  write adapter with deterministic summary types (`operations`, `financial`,
  `environmental`, `combined`) and synthesis summary types, bounded worker
  result bytes, bounded source tables and draft content. `worker_draft.py`
  verifies the immutable operator task receipt before retry lookup and again
  before database write.
- `safety.py` disables caller-controlled `set_agent_context()`, defines
  `HIGH_RISK_ACTIONS` (`verify`, `publish`, `attest`, `onchain_submit`,
  `delete`, `bulk_update`, `financial_write`, `status_change_to_published`),
  allowed agent review/summary/EBF statuses (`draft`, `submitted`, `rejected`)
  and a large `GOVERNED_COLLECTIONS` allowlist. Candidate migrations
  `350`/`578`/`579`/`598` define `assert_agent_safety` triggers/guards;
  `521`–`524`/`529`–`548`/`595`–`597`/`628` define signed operator/worker
  draft, review, source-reference, task-attribution and result-replay
  receipts/functions/views; `594` retires the shared agent source identity;
  `663` makes the runtime agent action log read-only.
- `agent-output-provenance-inventory.md` records registered synthesis source
  tables/references (`source_tables`, `source_references`, bounded row counts,
  sampled IDs, truncation state, scope/privacy exclusions), CIDS six signed
  source views with property-source line maps/canonical digest, Delphi
  aggregate summary consent/minimum-panel privacy boundaries and EBF aggregate
  limits; it is not a runtime log or populated parity proof.
  `agent-task-attribution-inventory.md` records operator route/receipt
  attribution (`451`/`522`/`597`/`628`), no generic `agent_task` execution
  route, worker profile read-only defaults, receipt-gated worker persistence
  and legacy Delphi CLI/direct facade fails-closed behavior; live OIDC,
  automatic dispatch and provisioning remain open.
  `agent-write-boundary-inventory.json` is a static literal-SQL inventory:
  zero direct agent write sites, zero legacy direct ai-summary inserts, zero
  agent action-log inserts and counted authenticated operator/worker function
  calls; dynamic SQL and runtime privileges require separate review.

## Current gap status

| Gap | Status | Current evidence / open part |
|---|---|---|
| G1 — legacy agent modules/manifests/task registry/worker profiles vs closed capabilities | deferred-owner-decision | Core registry/manifest/closed capabilities/tasks/actions exist; SA1 explicit deferral recorded 25 Dec 2026 in [SA1 domain agents disposition](supervised-agents-sa1-domain-agents-disposition.md): legacy agent manifests, domain-specific agent modules, task registry/catalogue and worker profiles remain legacy reference/deferred; core retains only three closed capabilities; no new capability/action/manifest field/worker profile; future mapping/new capability requires separate owner-approved PR. |
| G2 — delegation/operator-scope/worker identity | partially-decided | Core delegation subset/expiry/revocation/non-widening is covered; SA3 mapping-only disposition recorded 25 Dec 2026 in [role capability mapping](supervised-agents-role-capability-mapping.md) — legacy ai_summary draft/review scopes and worker source identities/readers, worker CLI receipt-gated writes and worker task attribution/request/result receipts map to existing controller/owner-delegation/human-review capabilities; no standalone external worker identity model, worker credentials/principal record, role template or location grant; worker receipts/attempt history deferred; consumer cutover remains open. |
| G3 — safety/source-reader/write-boundary policy | deferred-owner-decision | Core human review/closed action vocabulary/no-autonomous rules are covered; SA4 mapping/disposition recorded 25 Dec 2026 in [SA4 safety disposition](supervised-agents-sa4-safety-write-boundary-disposition.md): legacy HIGH_RISK_ACTIONS/GOVERNED_COLLECTIONS/draftable exceptions/EBF cap/assert_agent_safety triggers/source-reader policies/Directus roles/write-boundary inventory remain legacy reference/deferred; core closed rules/human gates unchanged; no new policy/threshold/trigger/role/test ported; future safety rule/test requires separate owner-approved safety review PR. |
| G4 — provenance/reporting/observability | deferred-owner-decision | Core action log/provenance fields/audit exist; SA5 explicit deferral recorded 25 Dec 2026 in [SA5 provenance/reporting disposition](supervised-agents-sa5-provenance-reporting-disposition.md) — legacy output provenance/attribution inventories, provenance outputs, worker observability, dashboards and reports remain legacy reference under OD-04; future selection requires separate owner-approved PR naming exact fields/digests/privacy/consent/reporting-reader/retention/fixture/rollback; no telemetry pipeline or reporting parity. |
| G5 — browser/user workflow | open, blocking | `/ops/agents` rendered data/role tests exist; SA6 mapping-only disposition recorded 25 Dec 2026 in [SA6 consumer/browser disposition](supervised-agents-sa6-consumer-browser-disposition.md) (consumer/rollback mapping recorded; all consumers legacy reference/owner-gated; no cutover/deletion); owner acceptance keeping G5 open/deferred under OD-02 recorded 26 Dec 2026 in [supervised agents G5 browser acceptance disposition](supervised-agents-g5-browser-acceptance-disposition.md) (rendered `/ops/agents` tests functional evidence only; no browser acceptance, UI cutover or consumer migration); signed-in Orca browser pass and owner/reviewer workflow capture remain open. |

Relevant candidate-check fact from the
[candidate acceptance check mapping](retirement/candidate-acceptance-check-mapping.md):
`check-isolated-worker-runtime-write-boundary-disposable.py` is
`partially-mapped` (Workflows + providers G4/candidate worker-boundary check):
bounded core authorization/outbox failure/replay tests exist, no standalone
external worker identity model exists, and live workers remain owner-gated.
No legacy script is deleted by this proposal.

## Candidate incremental slices

| Slice | Candidate scope | Source facts / owner confirmation needed | Explicitly out of scope |
|---|---|---|---|
| **SA1 — Legacy agent modules/manifests/task registry/worker profiles vs closed capabilities** | Map or explicitly defer legacy `services/agents` modules/manifests/task-registry entries/worker profiles against core `AgentManifest` and the three closed capabilities (`GovernanceSnapshotRead`, `GovernanceDraft`, `GovernanceDraftSubmit`); inventory which legacy tasks are governance-draft-like, read-only analysis, summary synthesis or outside ICP; decide disposition of manifest fields (`agent_name`, `version`, `description`, `inputs`, `outputs`, `pricing`, `marketplace_logic`, CID/hash metadata), `TASK_CATALOGUE` risk/inputs/outputs/writes/high_risk metadata, worker profile read-only vs receipt-gated persistence and domain agent modules | Core manifest is closed and bounded with schema refs/resource limits and no pricing/marketplace/external actions; legacy scope is much broader than three capabilities. Owner must confirm each legacy module/task/worker disposition, whether any new closed capability is requested (exact name, risk, closed semantics, bounds and tests required), whether legacy manifest metadata is deferred/reference, and which worker profiles remain out of ICP (worker credentials/live providers explicitly out per retirement/OD-08) | Live model/provider, external tools/URLs/code, credential or secret material, marketplace pricing execution, new capabilities without explicit owner selection, automatic task dispatch, worker deletion |
| **SA2 — Task/action/provenance fields and source-reference isolation** | Map legacy agent task/ai-summary draft/worker-run/replay attribution/source-reference isolation/structured-result replay fields to core `AgentTask`/`AgentProvenance`/`AgentAction`: `source_tables`/`source_reference_views`/`source_scope`/scoped source references, `model_version`, content hash/length, worker run/task attribution, operator request receipt fields, result payload/replay fields, task risk/writes/high-risk metadata; decide deferral for raw result payloads/private source rows | Core task carries `task_definition`, `originating_workflow`, `input_digest`, `output_digest`, `AgentDraftOutput { title, body }`, provenance (`source_records`, `source_version`, `snapshot_digest`), human review and append-only actions; no source-view expansion, raw structured result payload, model version or worker-run field is mapped. Owner must name exact selected fields/bounds/source-record limits/digest rules and privacy/consent exclusions; no arbitrary JSON/row payloads or private source data | Arbitrary structured-result/JSON payloads, raw source rows/identifiers, private evidence/PII, model/provider keys, unbounded logs, automatic replay writes |
| **SA3 — Delegation/operator-scope/worker identity mapping** | Record a mapping/disposition document for legacy operator/agent/worker Gateway routes/scopes, signed worker source identities/readers (`kokonut_agent_*_source`, `*_reader` roles and views), worker task registry/attribution tables (`595`/`596`/`597`/`628`), operator request receipts, worker CLI receipt-gated write identity and legacy delegation flows to core owner/member/agent delegation and human `ReviewGovernance`; decide whether any standalone external worker identity model, role template or location-scoped grant is in scope or explicitly deferred | Core authority is caller-derived owner/member governance capability plus controller-only agent registration and owner-granted organization-scoped agent delegations; core has no standalone external worker identity or worker credential model. Owner must confirm exact mapping of legacy scopes/worker tasks/readers/receipts, any new bounded identity record or role/grant policy, consumer cutover/rollback and whether OIDC/legacy route grants remain reference; preserve self-grant/non-widening/expiry/revocation/registered-agent denial | New worker credentials/roles/grants, live OIDC/worker provisioning, external worker identity registry without owner selection, legacy route/table deletion, automatic dispatch |
| **SA4 — Safety trigger/source-reader/write-boundary policy disposition** | Owner/domain safety review of legacy `HIGH_RISK_ACTIONS`, allowed draft statuses, `GOVERNED_COLLECTIONS`, `assert_agent_safety` triggers/guards (`350`/`578`/`579`/`598`), disabled `set_agent_context`, source-reader/scoped view policy (`523`/`529`–`548`) and write-boundary inventory against core closed action vocabulary, human-only review/publication/attestation/approval/spend/elevation and registered-agent domain denial; record mapping/disposition or explicit deferral for each legacy safety policy | Core already enforces closed actions, human `ReviewGovernance` accept/reject, no autonomous verify/publish/attest/approve/spend/elevate. Legacy safety policy includes broad collections, signed worker/source-reader roles and trigger guards not mapped to core records; write-boundary inventory is static only. Owner must confirm which legacy checks/policies remain reference vs require a bounded ICP safety/source-reader rule or test; no new policy invented or weakened | Autonomous agent review/publish/attest/approve/spend/elevation, weakening human gates/registered-agent denial, arbitrary tools/URLs, new safety policy thresholds or trigger rules without owner selection, database role/service changes |
| **SA5 — Provenance, audit and reporting/observability** | Map legacy output provenance/attribution inventories (source tables/references, CIDS source views/property maps/artifact digest, EBF/Delphi aggregate privacy exclusions), worker observability/dashboards/Metabase/Directus consumers and agent contract docs to ICP action log/provenance/audit evidence; record retained-reference/migrate/defer disposition under OD-04 | Core has append-only `AgentAction`/provenance fields/audit but no external telemetry claim or full row-level/field-level source footprint. Legacy inventories are source-review/PII-bounded and not production parity proofs. OD-04 keeps legacy reports/dashboards reference and mapping docs only. Owner must confirm which provenance/reporting outputs are selected vs reference, exact bounded evidence fields/digest semantics and privacy/consent limits; no external telemetry pipeline implied | New telemetry/observability pipeline, raw source/participant rows, dashboards/report generation, production monitoring, external log export |
| **SA6 — Consumer cutover and browser boundary** | Map consumers (Control Plane `/ops/agents`; legacy agent runtime/workers/CLI; agent schemas `350`/`521`–`598`/`628`/`663`; Gateway/operator routes; Directus/Metabase views; docs/provenance inventories; candidate tests) to retain/modify/migrate/defer disposition and rollback; owner supplies signed-in Orca browser pass for `/ops/agents` owner/reviewer workflow or explicitly accepts keeping G5 open | Legacy services/workers/routes/schemas remain available under rollback; retirement says keep workers and credentials out of ICP scope until separate owner decision; `/ops/agents` has rendered tests but no signed-in capture. Owner must confirm consumer dispositions, browser acceptance and rollback window | Consumer deletion/retirement, route/schema migration, worker credential provisioning, browser acceptance claim |

## Selected slices and owner decisions (25 Dec 2026)

- **SA3 delegation/operator-scope/worker identity (mapping-only):** owner
  selected 25 Dec 2026; disposition recorded in
  [role capability mapping](supervised-agents-role-capability-mapping.md).
  Legacy location-scoped `ai_summary:draft`/`ai_summary:review` operator routes
  map to existing controller-registered agent principal plus owner-granted
  delegation (`GovernanceSnapshotRead` + `GovernanceDraft`/`GovernanceDraftSubmit`)
  and `ReadGovernance`/`ReviewGovernance` human review with self-review denial;
  signed worker source identities/readers, `worker_principal`/`worker_credential`/
  `worker_scope_grant` contexts, worker CLI receipt-gated write identity and
  worker task attribution/request/result receipt tables map to no ICP
  capability or worker identity and remain legacy reference/deferred. No
  standalone worker identity model, worker credentials, role template or
  location-scoped grant; worker receipts/attempt history deferred; docs-only,
  no code/schema/Candid/migration.
- **SA5 provenance/reporting (explicit deferral under OD-04):** owner selected
  25 Dec 2026 in
  [SA5 provenance/reporting disposition](supervised-agents-sa5-provenance-reporting-disposition.md).
  Legacy output provenance/attribution inventories, provenance outputs, worker
  observability artifacts, Directus/Metabase dashboards and reports remain
  legacy reference under OD-04; core `AgentAction`/provenance/audit bounded
  evidence only; no telemetry pipeline, field/source-digest mapping,
  populated-output parity, dashboard/report generation, raw source/participant
  rows, retention/TTL change or external log export; docs-only, no code/
  schema/Candid/migration.
- **SA6 consumer and browser (mapping-only):** owner selected 25 Dec 2026 in
  [SA6 consumer/browser disposition](supervised-agents-sa6-consumer-browser-disposition.md):
  consumer inventory and rollback checkpoints recorded for Control Plane
  `/ops/agents`, legacy agent runtime, agent workers, agent schemas,
  Gateway/operator routes/scopes, Directus/Metabase, docs/provenance
  inventories and candidate tests; all remain legacy reference/owner-gated
  under rollback checkpoint; no cutover/migration/deletion/domain retirement;
  `/ops/agents` rendered tests remain functional UI evidence only; G5 signed-in
  Orca gate remains open under OD-02 (no browser acceptance claim).
- **SA1 legacy agents, manifests and task disposition (explicit deferral):**
  owner selected 25 Dec 2026 in
  [SA1 domain agents disposition](supervised-agents-sa1-domain-agents-disposition.md).
  Core keeps only the three closed capabilities (`GovernanceSnapshotRead`,
  `GovernanceDraft`, `GovernanceDraftSubmit`) and closed actions; no legacy
  domain agent module, manifest field (pricing/marketplace/CID/hash/name),
  task registry/`TASK_CATALOGUE` entry or worker profile is mapped or added;
  all remain legacy reference/deferred under rollback checkpoint; no new
  capability/action/worker profile/live model; G1 deferred-owner-decision;
  docs-only, no code/schema/Candid/migration.
- **SA4 safety and write boundary (mapping/disposition with explicit
  deferral):** owner selected 25 Dec 2026 in
  [SA4 safety disposition](supervised-agents-sa4-safety-write-boundary-disposition.md).
  Legacy HIGH_RISK_ACTIONS, GOVERNED_COLLECTIONS/draftable exceptions, EBF
  cap, disabled set_agent_context, assert_agent_safety triggers, source-reader
  policies, Directus roles/hooks and write-boundary inventory remain legacy
  reference/deferred; core closed capabilities/actions, human ReviewGovernance
  review, registered-agent denial and no autonomous verify/publish/attest/
  approve/spend/elevate remain unchanged; no new safety policy/threshold/
  trigger/role/DB privilege/test ported; G3 deferred-owner-decision; docs-only,
  no code/schema/Candid/migration.
- **SA2 task/provenance fields (explicit deferral):** owner selected 25 Dec
  2026 in
  [SA2 task/provenance disposition](supervised-agents-sa2-task-provenance-disposition.md).
  Legacy `source_tables`/`source_reference_views`/`source_scope`, `model_version`/
  confidence, content hash/length/CID, worker-run/task attribution and
  operator request receipts, structured-result/raw result/replay payloads,
  and task risk/writes/high-risk/legacy lifecycle metadata remain legacy
  reference/deferred; core `AgentTask`/`AgentProvenance`/`AgentAction` keep
  existing bounded fields, digests and closed actions; no new field/type/
  bounds/digest/source-view/payload/JSON/raw-row field or schema/Candid/Wasm
  change; docs-only, no code/migration.
- **G5 browser acceptance (owner acceptance keeping open/deferred under
  OD-02):** owner accepted 26 Dec 2026 in
  [supervised agents G5 browser acceptance disposition](supervised-agents-g5-browser-acceptance-disposition.md):
  G5 remains open/blocking under OD-02; SA6 consumer/browser mapping and
  rollback checkpoint unchanged; rendered `/ops/agents` tests remain
  functional evidence only; no signed-in Orca capture,
  browser acceptance, screenshot/interaction assertion, UI/consumer cutover,
  migration/deletion or domain retirement.
- **Remaining open items:** G5 signed-in Orca browser gate remains open/deferred
  under OD-02 by owner acceptance 26 Dec 2026 with SA6 consumer/browser mapping
  recorded; G2 consumer cutover remains open/partially-decided; OD-08
  sandbox-only/live-deferred; OD-04 minimal mapping-docs-only; G1/G3/G4
  deferred-owner-decision; SA1–SA6 dispositions recorded; no domain retirement
  or legacy deletion.

## Open owner questions (SA1, SA2, SA3, SA4, SA5, SA6 and G5 answered 25–26 Dec 2026)

1. **SA1 scope and capabilities (answered 25 Dec 2026):** SA1 explicit
   deferral recorded in
   [SA1 domain agents disposition](supervised-agents-sa1-domain-agents-disposition.md):
   legacy domain agents/modules, manifests, `task_registry`/`TASK_CATALOGUE`
   entries and worker profiles remain legacy reference/deferred; core retains
   only the three closed capabilities (no new capability/action/manifest
   field/worker profile); pricing/marketplace/CID/hash/name/description
   metadata and worker profiles/credentials/providers remain legacy/
   owner-gated; future mapping/new capability requires separate owner-approved
   PR.
2. **SA2 fields/bounds/privacy (answered 25 Dec 2026):** SA2 explicit
   deferral recorded in
   [SA2 task/provenance disposition](supervised-agents-sa2-task-provenance-disposition.md):
   legacy source tables/views/scopes, model_version/confidence, content
   hash/length/CID, worker-run/task attribution and operator request receipts,
   structured-result/raw result/replay payloads, and task risk/writes/
   high-risk/legacy lifecycle metadata remain legacy reference/deferred; core
   AgentTask/AgentProvenance/AgentAction keep existing bounded fields/digests/
   closed actions; no new field/type/bounds/digest or privacy mapping added.
3. **SA3 delegation/worker identity/roles (answered 25 Dec 2026):** SA3
   mapping-only disposition recorded above in
   [role capability mapping](supervised-agents-role-capability-mapping.md):
   legacy operator/worker identities and delegation mapping recorded; no
   standalone worker identity model, worker credentials, role template or
   location-scoped grant (deferred); worker receipts/attempt history deferred;
   consumer cutover mapping recorded in SA6 (#5), no cutover approved.
4. **SA4 safety/source-reader/write-boundary disposition (answered 25 Dec
   2026):** SA4 mapping/disposition recorded in
   [SA4 safety disposition](supervised-agents-sa4-safety-write-boundary-disposition.md):
   legacy HIGH_RISK_ACTIONS/GOVERNED_COLLECTIONS/draftable exceptions/EBF
   cap/assert_agent_safety triggers/disabled set_agent_context/source-reader
   policies/Directus roles/write-boundary inventory remain legacy reference/
   deferred; no bounded ICP safety test/rule ported; core closed capabilities/
   actions, human ReviewGovernance review, registered-agent denial and no
   autonomous verify/publish/attest/approve/spend/elevate unchanged; no new
   safety policy/threshold invented.
5. **SA6 consumer/browser (answered 25 Dec 2026):** SA6 mapping-only
   disposition recorded in
   [SA6 consumer/browser disposition](supervised-agents-sa6-consumer-browser-disposition.md):
   consumer inventory/rollback mapping recorded; all legacy consumers remain
   legacy reference/owner-gated under rollback checkpoint; no cutover,
   migration or deletion approved; `/ops/agents` rendered tests remain
   functional UI evidence only; G5 signed-in Orca browser pass and owner/
   reviewer workflow capture remain open under OD-02 (no browser acceptance).
   Live model/provider/worker credentials remain deferred under OD-08 and SA3
   worker-identity deferrals.
6. **G5 browser acceptance (answered 26 Dec 2026):** owner accepted keeping G5
   open/deferred under OD-02 in
   [supervised agents G5 browser acceptance disposition](supervised-agents-g5-browser-acceptance-disposition.md):
   SA6 consumer/browser mapping and rollback checkpoint unchanged; rendered
   `/ops/agents` tests remain functional UI evidence only;
   no signed-in Orca pass, browser acceptance, screenshot/interaction
   assertion, human passkey/biometric pass, UI/consumer cutover or legacy
   deletion; future G5 closure/cutover requires separate owner-approved PR or
   owner-run signed-in pass.

## Acceptance gates for any approved slice

- One focused PR per concern; any core/Candid/stable-state change gets its own
  PR with typed Candid/bindings diff gate, manifest/resource-limit validation,
  closed capability enum review, controller/agent separation, delegation
  subset/expiry/revocation/non-renewal/non-widening, task/action lifecycle,
  append-only action/replay/conflict, bounded paging, audit, cross-tenant
  denial, human review separation and upgrade-persistence tests, with core
  artifact within the owner-raised 5120 KiB budget (refresh at merged head).
- Preserve human-only review/approval/publication/attestation and closed agent
  action vocabulary; registered agents cannot self-register, self-grant, widen
  or renew capabilities, approve their own tasks, or perform autonomous
  verify/publish/attest/approve/spend/elevate. No arbitrary JSON/raw private
  source rows, credentials, provider/model keys, external tools/URLs/code,
  live model/provider/worker effects or external telemetry pipeline.
- Safety/source-reader policy changes require owner/domain safety review with
  focused tests and evidence; no legacy trigger/worker/route/schema/script is
  deleted before a separate accepted disposition; keep workers and credentials
  out of ICP scope until separate owner decision.
- Update retirement gap statuses/evidence and synthetic fixture only in the
  evidence PR; preserve docs/provenance inventories as reference until owner
  review and do not mark the domain retired.

## Non-claims

No new worker identity model, worker credentials/principal record, role
template or location-scoped grant is approved by the SA3 mapping-only
disposition. No legacy agent module/manifest/task-registry/worker-profile
mapping, new capability or action type, safety/source-reader/write-boundary
policy change or port (SA4 mapping/disposition recorded 25 Dec 2026;
legacy safety policies remain reference/deferred), new task/provenance/
action field or payload (SA2 explicit deferral recorded 25 Dec 2026; legacy
fields reference-only), provenance/reporting/observability implementation
(SA5 explicit deferral recorded 25 Dec 2026), consumer cutover implementation
or browser acceptance (SA6 mapping-only recorded 25 Dec 2026; G5 remains
open/deferred under OD-02 by owner acceptance 26 Dec 2026), live
provider/model/worker effect, domain retirement, legacy deletion, cutover or
production acceptance is claimed or approved by this proposal. SA1 explicit
deferral recorded 25 Dec 2026 keeps legacy domain agents/manifests/task
registry/worker profiles reference-only with no new capability. No code,
schema or Candid change is implemented by it.