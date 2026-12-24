# Refactor documentation

Start with the **[ICP-native architecture and implementation PRD](icp-native-architecture-and-implementation-prd.md)** for the authoritative architecture, implementation sequence, and future finish line. It supersedes the earlier PostgreSQL/Coolify Kernel target. The [candidate completion guide](current-state-and-implementation.md) and [closure checklist](closure-checklist.md) remain the status/evidence ledger for the existing candidate only; their G1–G7 finish line does not gate or redefine the ICP-native roadmap. After the 141-key metric port, the owner-approved [Phase 8 domain closure and retirement readiness plan](icp/phase-8-domain-closure-plan.md) sequences the remaining domain gap closure and owner-decision readiness work.

## Documentation authority

Use each document for the question it owns. Source code, migration files, and
the selected environment's live state remain authoritative for implementation
and actual behavior.

| Question | Source of truth |
|---|---|
| What is the target architecture, phase sequence, and ICP-native definition of done? | [ICP-native architecture and implementation PRD](icp-native-architecture-and-implementation-prd.md) |
| What is the verified status/evidence for the existing PostgreSQL/Coolify candidate? | [Candidate completion guide](current-state-and-implementation.md); applies to that candidate only |
| What concrete actions remain for the existing candidate gates? | [Refactor closure checklist](closure-checklist.md); historical/candidate tracker, not the ICP-native roadmap |
| Which repository components are target, candidate, reference, historical, or retirement-review material? | [Repository transition inventory](icp/repository-transition-inventory.md) |
| How do current Hub screens, form relations, sessions, and Worker routes behave? | [Control Plane guide](../../apps/frontend/README.md) |
| Which native Gateway routes and capabilities exist in source? | [Gateway route reference](../../services/gateway/README.md), with policy context in [Gateway guide](../gateway.md) |
| What does the optional Directus API expose? | [Directus compatibility API reference](../api-reference.md) |
| What are the main entities and relationships? | [Data dictionary](../data-dictionary.md); ordered SQL under `schemas/postgres/` defines exact constraints and columns |
| What is the current deployment topology? | [Deployment topology](../deployment-topology.md), checked against the selected Compose/Worker configuration |
| What did an earlier audit, test, rollout, or owner decision establish? | The explicitly dated supporting record and its linked evidence; do not treat an old snapshot as current environment state |

The candidate guide indexes supporting Markdown records and reconciles
historical unchecked requirements for the existing candidate. Contracts,
profile/runbooks, inventories and dated evidence remain references. Preserve
that history, but do not treat its PostgreSQL/Coolify completion gates as the
future architecture or as prerequisites for ICP-native implementation. Keep
candidate and ICP evidence distinct.

The approved [front-end modernization plan](frontend-modernization.md) maps the existing operator workflows into General Operations, Field Operations, and Governance modules within one Control Plane application while preserving their API, identity, consent, and offline contracts. Delphi participation and the offline Field Collector remain separate clients. It is a supporting design plan; it does not change the candidate acceptance status.

Update the guide after each acceptance batch; update capability classifications only when their criteria change. Do not synchronize competing checklist totals. For documentation changes, run `python3 scripts/check-capability-matrix.py`, review every changed local link, and use the source files linked by the touched guide to confirm the described contract.
