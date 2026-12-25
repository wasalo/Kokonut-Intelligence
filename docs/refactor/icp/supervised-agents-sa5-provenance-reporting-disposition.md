# Supervised agents SA5 provenance and reporting disposition (OD-04)

**Status:** owner-selected SA5 reporting/provenance disposition recorded 25 Dec
2026; **docs-only disposition — no telemetry pipeline, provenance field/row
mapping, populated-output parity, dashboard/report migration, retention/TTL
change, consumer cutover, legacy deletion or domain retirement is implemented
or approved.** Supervised agents remains evidence-collection / owner decision
pending.

Source basis: [supervised agents retirement](retirement/supervised-agents.md)
G4, [incremental scope](incremental-scope-supervised-agents.md),
[reporting consumer mapping](reporting-consumer-mapping-supervised-agents.md),
[reporting/export/retention disposition](reporting-export-retention-disposition.md)
(OD-04 minimal batch posture 19 Dec 2026),
[role capability mapping](supervised-agents-role-capability-mapping.md),
`docs/refactor/agent-output-provenance-inventory.md`,
`docs/refactor/agent-task-attribution-inventory.md`,
`docs/refactor/agent-write-boundary-inventory.json`,
`docs/agent-access.md`, `docs/agent-safety.md`, `docs/agent-workflows.md`,
`dashboards/directus/agent-activity.json`, recorded `dashboards/metabase/*`
agent/status joins, and core agent methods/provenance in
`rust/crates/kokonut-agent/src/lib.rs` and
`rust/canisters/kokonut-core/src/lib.rs`.

## Owner-selected disposition (25 Dec 2026)

Owner selected **SA5 explicit deferral under OD-04**: legacy Supervised agents
provenance inventories, provenance outputs, worker observability artifacts,
dashboards and reports remain **legacy reference** under the OD-04
mapping-docs-only/minimal retention posture (19 Dec 2026). No legacy output
provenance field, source-table/source-reference expansion, CIDS sidecar/digest,
AI-summary list/digest, EBF evidence-gap output, Delphi aggregate summary,
worker observability artifact, dashboard or report is selected for mapping to
ICP evidence in this slice. Existing core append-only `AgentAction`, bounded
`AgentProvenance` fields and audit entries remain bounded functional evidence
only; no external telemetry, row-level/field-level source footprint or
reporting parity is claimed or approved.

| Surface | Legacy reference (kept for rollback/reference) | ICP state today | SA5 disposition |
|---|---|---|---|
| Output provenance inventories | `agent-output-provenance-inventory.md` (registered synthesis source tables/references, bounded row counts/sampled IDs/truncation state, scope/privacy exclusions, CIDS six signed source views/property maps/canonical digest, Delphi aggregate consent/minimum-panel boundaries, EBF aggregate limits, AI-summary list/digest) | Core `AgentAction`, bounded `AgentProvenance` (`source_records`, `source_version`, `snapshot_digest`) and audit entries; no full row/field-level source footprint or telemetry claim | **Deferred / legacy reference:** no provenance field/source-record/digest mapping or populated-output parity; privacy/consent exclusions preserved |
| Task attribution, worker observability and write-boundary inventories | `agent-task-attribution-inventory.md` (operator route/receipt attribution, worker profile read-only defaults, receipt-gated persistence, no generic agent_task route, no live OIDC/automatic dispatch); `agent-write-boundary-inventory.json` static literal-SQL inventory | Core append-only `AgentAction`/audit and bounded task/provenance fields; no worker observability, receipt/log history or external telemetry | **Deferred / legacy reference:** no worker observability, attribution/receipt history, log export or write-boundary telemetry mapping; SA3 identity/worker mapping remains separate |
| Contract and provenance documentation | `docs/agent-access.md`, `docs/agent-safety.md`, `docs/agent-workflows.md`, `docs/refactor/agents-domain-rules-reference.md` and `docs/refactor/agent-*` inventories | Reference documents only | **Deferred / legacy reference:** preserved as historical source-review maps, not runtime logs or parity proofs; no rewrite/port claimed |
| Provenance outputs | CIDS Essential export views/worker (`schemas/postgres/546_signed_cids_export_source.sql`, `services/agents/cids_agent.py`), `services/agents/ai_summary.py`, `ebf_evidence_gap_agent.py`, `delphi_facilitator_agent.py` | Core `AgentAction`/provenance/audit evidence only; no bounded output-field mapping | **Deferred / legacy reference:** no new telemetry pipeline, raw source/participant rows, public projection, dashboard/report generation, external log export or output-field parity; privacy/consent limits preserved |
| Directus/Metabase dashboards and their joins | `dashboards/directus/agent-activity.json`, recorded `dashboards/metabase/*` agent/status joins, `extensions/kokonut-hooks/src/*` | Core agent/audit and control-plane routes only; no dashboard/report projection or export-manifest parity | **Deferred / legacy reference:** no dashboard/report migration, ClickHouse projection parity, TTL/retention change, binary media, CSV/PDF/Zip/JSON artifact, spreadsheet bridge or R2/object write |
| Control Plane `/ops/agents` rendered evidence | Rendered `agentData.test.ts` and `AgentScreen` tests | Functional rendered UI evidence only; no signed-in capture | **Open G5 / OD-02:** SA5 disposition does not approve browser capture, UI cutover or browser acceptance |

Any future SA5 selection requires a separate owner-approved PR naming the exact
provenance outputs/fields, source-digest or line-map semantics, source/
participant privacy and consent boundaries, reporting-reader scope, retention/
legal-hold policy (OD-04), fixture and rollback path. No telemetry pipeline,
production monitoring, dashboard/report generation or populated-output parity
is implied or approved by this disposition.

## Out of scope / non-claims

- No external telemetry pipeline, production monitoring deployment, dashboard/
  report generation, field/view/source-digest mapping, populated-output parity
  or raw source/participant row exposure is added or approved.
- No ClickHouse TTL pruning change, retention/legal-hold threshold, reporting-
  reader/consent/privacy rule, public projection, binary media, CSV/PDF/Zip/
  JSON artifact, spreadsheet bridge or R2/object write is approved.
- No live model/provider, network call, credential/worker provisioning,
  automatic dispatch, external effect or autonomous verify/publish/approve/
  spend/elevate is approved (OD-08 remains sandbox-only/live-deferred;
  OD-01 synthetic-only).
- No code, schema/migration, Candid/bindings, new core field/method, Wasm
  change, consumer cutover, legacy deletion or domain retirement is
  implemented; G5 signed-in Orca gate remains open (OD-02).
- Supervised agents remains evidence-collection / owner decision pending; SA5
  disposition leaves G4 deferred-owner-decision, G2 partially-decided, G1/G3/G5
  open, and no domain retired or legacy deleted.
