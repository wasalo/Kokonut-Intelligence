# Supervised agents SA2 task and provenance field disposition (G1/G3)

**Status:** owner-selected SA2 explicit deferral recorded 25 Dec 2026;
**docs-only disposition — no code, schema/migration, Candid/binding, Wasm
change, new core field/method, data migration, consumer cutover, legacy
deletion or domain retirement is implemented or approved.** Supervised agents
remains evidence-collection / owner decision pending.

Source basis: [supervised agents retirement](retirement/supervised-agents.md),
[incremental scope](incremental-scope-supervised-agents.md),
[role capability mapping](supervised-agents-role-capability-mapping.md),
[SA1 domain agents disposition](supervised-agents-sa1-domain-agents-disposition.md),
[SA3 identity mapping](supervised-agents-role-capability-mapping.md),
[SA5 reporting disposition](supervised-agents-sa5-provenance-reporting-disposition.md),
`services/agents/ai_summary.py`, `worker_draft.py`, `tasks.py`,
`schemas/postgres/350`, `521`–`524`, `529`–`532`, `539`–`543`,
`547`–`548`, `578`–`581`, `594`–`598`, `628`, `663`,
`docs/refactor/agent-output-provenance-inventory.md`,
`docs/refactor/agent-task-attribution-inventory.md`,
`rust/crates/kokonut-agent/src/lib.rs`, and supervised-agent methods in
`rust/canisters/kokonut-core/src/lib.rs`.

## Owner-selected disposition (25 Dec 2026)

Owner selected **SA2 explicit deferral**: legacy agent task, AI-summary,
source-reference/isolation, worker-run/replay attribution, operator request
receipt, structured-result payload and task risk/writes/high-risk metadata
remain **legacy reference / deferred** under the rollback checkpoint. Core
`AgentTask`, `AgentProvenance` and `AgentAction` keep their existing bounded
fields, statuses, digests and closed actions only; no new field, type, bound,
digest rule, source-view expansion, payload field, migration or Candid/Wasm
change is selected. Future binding of any legacy field requires a separate
owner-approved PR naming exact field(s), target record, type/bounds,
lifecycle/validation and digest/privacy/consent rules.

| Legacy field / surface | Legacy source facts | ICP state today | SA2 disposition |
|---|---|---|---|
| Source-reference and isolation fields (`source_tables`, `source_reference_views`, `source_scope`, scoped source references) | AI-summary/source-reference and worker inventories record bounded source tables/references, row counts, sampled IDs, truncation state and scope/privacy exclusions | Core `AgentProvenance` carries `source_records`, `source_version` and `snapshot_digest`; no source-view/table/scope expansion or raw row/identifier fields | **Deferred / legacy reference:** no source tables/views/scopes or scoped source references added; privacy/consent exclusions preserved; no raw source rows/PII |
| Model and confidence metadata (`model_version`, legacy confidence) | Legacy AI-summary drafts record model version/confidence and source-like metadata | Core draft path is deterministic local governance draft; no `model_version` or confidence field, no model/provider keys or live model | **Deferred / legacy reference:** no model_version/confidence/model metadata field added; deterministic local draft and no live provider unchanged |
| Content hash/length and output metadata | Legacy task/summary records carry output CIDs/hashes/lengths and bounded content metadata | Core `AgentTask` carries existing `input_digest`/`output_digest` and bounded `AgentDraftOutput { title, body }`; no CID/content-length field | **Deferred / legacy reference:** no new hash/length/CID field or digest canonicalization change; existing bounded digests/draft output unchanged; no raw output payload expansion |
| Worker-run/task attribution and operator request receipts | Migrations `595`–`597`, `628` and inventories record worker/task attribution, operator request UUID/digest/location/task/summary metadata and receipt-gated persistence | Core task carries `task_definition`/`originating_workflow` and task/provenance identity; no worker-run, request receipt/attribution table or receipt field | **Deferred / legacy reference:** no worker-run/receipt/attribution fields added; SA3 identity mapping records no ICP worker identity; workers/credentials remain OD-08 sandbox-only/live-deferred |
| Structured-result/raw result and replay payloads (`result_payload` JSONB, structured-result replay, legacy `agent_task` inputs/output/payment/attestation metadata) | `539` stores bounded JSONB worker result payload/replay; legacy `agent_task`/AI-summary records carry raw inputs/outputs and metadata | Core stores bounded draft output/provenance/digests and append-only actions; no raw JSON/structured-result payload or replay-payload field | **Deferred / legacy reference:** no arbitrary JSON/structured-result/replay payload, raw rows/identifiers, private evidence or automatic replay writes; no unbounded payload/log field |
| Task risk/writes/high-risk and legacy lifecycle metadata (`risk`/`inputs`/`outputs`/`writes`/`high_risk`, `high_risk`/`requires_human_approval`, legacy `execution_status`/`review_status` values) | `TASK_CATALOGUE` and agent task/action schemas carry risk, writes, high-risk flags, queued/running/completed/failed/cancelled execution status and draft/submitted/verified/published/rejected review status | Core `AgentTask` uses Draft/Submitted/Accepted/Rejected with human review and closed `AgentActionType`; no risk/writes/high-risk/payment/attestation field | **Deferred / legacy reference:** no risk/writes/high-risk/payment/attestation or legacy execution/review status field added; SA1 defers catalogue/task metadata and SA4 maps high-risk actions to no core agent action; existing human-gated lifecycle unchanged |

## Existing core records unchanged

- `AgentTask` keeps `task_id`, `organization_id`, `agent_identity`,
  `task_definition`, `originating_workflow`, status
  Draft/Submitted/Accepted/Rejected, `input_digest`, `output_digest`, bounded
  `AgentDraftOutput { title, body }`, `AgentProvenance`, `human_review` and
  timestamps; no fields added.
- `AgentProvenance` keeps `task_id`, `agent_identity`,
  `originating_workflow`, `source_records`, `source_version`,
  `snapshot_digest` and `created_at_ns`; no source-view/model/worker/receipt/
  risk/raw-payload fields.
- `AgentAction` keeps `action_key`, `task_id`, `actor`, closed
  `AgentActionType` (`TaskCreated`, `DraftGenerated`, `Submitted`,
  `HumanAccepted`, `HumanRejected`), optional reason/input_digest/output_digest
  and `occurred_at_ns`; no new action or metadata field.
- Human review, controller/owner delegation, registered-agent rejection, closed
  actions and no autonomous verify/publish/attest/approve/spend/elevate remain
  unchanged; no arbitrary JSON/private rows/credentials/model keys/logs or
  external effects are introduced.

## Out of scope / non-claims

- No new task/provenance/action field, type, bound, digest/canonicalization
  rule, source table/view/scope, model/confidence metadata, worker-run/request
  receipt, structured-result/replay payload, risk/writes/high-risk/payment/
  attestation metadata or raw source/participant row is added or approved.
- No code, schema/migration, Candid/bindings, contract, new core field/method,
  Wasm change, data migration, automatic replay write, consumer cutover,
  legacy deletion or domain retirement is implemented; OD-01 remains
  synthetic-only, OD-02 Orca gate open, OD-04 mapping-docs-only,
  OD-08 sandbox-only/live-deferred.
- Supervised agents remains evidence-collection / owner decision pending; SA2
  deferral leaves G1/G3/G4 deferred-owner-decision, G2 partially-decided, G5
  open, and task/provenance fields reference-only; no domain retired or legacy
  deleted.
