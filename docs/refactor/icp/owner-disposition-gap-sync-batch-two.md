# Owner disposition gap-register sync — batch two (OD-01, OD-02, OD-04, OD-08)

**Status:** documentation-only sync record. This document summarizes how the
recorded owner dispositions for **OD-01** (synthetic-only), **OD-02** (explicit
batch deferral), **OD-04** (minimal reporting/export/retention posture) and
**OD-08** (sandbox-only / live-deferred) should be reflected in the domain gap
registers in a future evidence PR. **No existing retirement evidence document,
shared aggregate document, ledger or code is edited in this pass.** No gap
status, blocking flag, domain status or owner decision is changed or filled
here; no domain is retired.

## Sources of the recorded dispositions

- [Owner decision packet](owner-decision-packet.md): OD-01, OD-02, OD-04,
  OD-08 status and owner response record; all ten domain decisions remain
  `pending`.
- [Reporting, export, retention and artifact disposition](reporting-export-retention-disposition.md):
  OD-04 mapping-docs-only disposition.
- [Live-provider scope proposal](live-provider-proposal.md): OD-08
  sandbox-only/live-deferred disposition.
- [Domain retirement plan](domain-retirement-plan.md), section 5: gap-fix
  rules (add/keep gaps; close only with linked evidence or explicit owner
  disposition; no authority switch/dual-write/deletion during evidence PRs)
  and section 6: owner-gated work.
- [Retirement evidence README](retirement/README.md): gap-register columns and
  allowed owner decisions; no document marks a domain retired.
- [Browser acceptance runbook](browser-acceptance-runbook.md): explicit
  deferral criteria and the open signed-in passkey/biometric gate.
- [Owner disposition gap sync](owner-disposition-gap-sync-batch-two.md) is this
  batch's sync record; companion domain mapping records are listed below.

## Sync rules for gap registers

1. **Record the disposition without closing the gap.** Append the recorded
   disposition wording to the gap's `Link or owner decision` cell (or the
   domain's `Owner decision` narrative) in a future evidence PR. Do not mark a
   gap `closed`, change `Blocking: yes` to `no`, or mark a domain
   `evidence-ready` solely because a disposition defers, constrains or scopes
   the work. Only an explicit owner disposition that closes that gap (or
   linked evidence accepted by the owner) can close it.
2. **Preserve existing status vocabulary and owner decision `pending`.** Keep
   recorded statuses (`open`, `partially-decided`, `deferred-owner-decision`,
   etc.) unless the owner records a decision that changes them. Agents do not
   fill `proceed / repeat-evidence / defer / stop`.
3. **Link the disposition and any companion mapping record.** Cite
   [owner-decision-packet.md](owner-decision-packet.md),
   [reporting-export-retention-disposition.md](reporting-export-retention-disposition.md)
   or [live-provider-proposal.md](live-provider-proposal.md) as applicable,
   and the matching domain mapping document for OD-04 gaps.
4. **Never overstate deferral as acceptance.** OD-02 explicit batch deferral
   accepts existing rendered/PocketIC coverage without a browser-acceptance
   claim; the signed-in gate stays open. OD-01 synthetic-only is not real-data
   parity. OD-08 sandbox-only is not live-provider acceptance. OD-04 mapping
   docs are not reporting parity, cutover or retention approval.
5. **Keep evidence/ledger discipline.** A future PR that changes a gap status
   or evidence record must update the evidence ledger in the same PR with the
   exact run IDs for the exact head; never repoint historical run IDs.
6. **No shared or existing documents edited by this pass.** This document and
   the nine companion mapping documents are new unique files only.

## Recorded dispositions and required gap-register wording

| ID | Recorded disposition (date/source) | How gap registers should reflect it | Must not be recorded as |
|---|---|---|---|
| **OD-01** | Keep **synthetic Adelphi fixtures only** for this batch; real canonical source exports/checksums/mappings/dry-run evidence remain owner-gated/private; no private data committed (17 Dec 2026, [owner decision packet](owner-decision-packet.md), [retirement README](retirement/README.md), [domain retirement plan](domain-retirement-plan.md)). | Source-lineage/import/reporting evidence rows remain based on synthetic fixtures clearly labelled synthetic; note "OD-01 synthetic-only batch disposition; real exports/checksums/mappings/dry-run/apply/reconciliation/rollback remain owner-gated/private". Keep source-version/checksum/row-count/import gaps open or owner-gated as recorded. | Real-source parity, real checksum/row-count reconciliation, committed private data, live import/apply, production rollback evidence. |
| **OD-02** | Keep signed-in Orca browser gate **open**; accept existing rendered/PocketIC coverage without browser acceptance claim; human passkey/biometric pass open. **Explicit batch deferral recorded 19 Dec 2026 for all ten domains for the current migration batch**; gate stays open (17–19 Dec 2026, [owner decision packet](owner-decision-packet.md), [browser acceptance runbook](browser-acceptance-runbook.md)). | Every browser/user-workflow gap keeps its status and blocking value (e.g. farm G6, inventory G7, traceability G5, true-cost G4, Forms G5, governance G5, analytics-reporting G4, workflows G6, supervised-agents G5, metrics G5) and records: "OD-02 explicit batch deferral 19 Dec 2026; signed-in Orca gate stays open; no browser acceptance claim; human passkey/biometric pass open." Do not mark browser evidence-ready or passed from deferral alone. | Browser acceptance/pass, passkey/biometric completion, Orca capture, production acceptance, domain evidence-ready solely by deferral. |
| **OD-04** | **Mapping docs only**; legacy reports/CSV/spreadsheet exports, Directus/Metabase dashboards and analytics/ClickHouse projections stay legacy reference; no consumer retired/deleted/migrated or claimed at reporting parity; no reporting parity migration; ClickHouse TTL pruning stays disabled; metadata-only export manifests; no binary media/URL fetch/R2/object writes/CID behavior change/spreadsheet bridge replacement; **no retention/legal-hold threshold approved**; reporting-reader/consent/privacy mapping owner-input pending. Minimal batch posture confirmed 19 Dec 2026 (17–19 Dec 2026, [reporting disposition](reporting-export-retention-disposition.md), [owner decision packet](owner-decision-packet.md)). | Reporting/consumer gaps keep their status and blocking value (farm G5, inventory G6, traceability G4, true-cost G3, Forms G4, governance G4, analytics-reporting G1–G4, workflows G5, supervised-agents G4, metrics G4) and record: "OD-04 minimal batch posture 19 Dec 2026: mapping docs only; legacy reports/exports/dashboards reference; ClickHouse TTL pruning disabled; metadata-only export manifests; no binary/R2/object writes; no retention/legal-hold threshold approved; no reporting parity/cutover." Link the companion mapping document. Keep reporting-reader/consent/privacy, retention/legal-hold and any selected report/projection/digest mapping as explicit open owner inputs. | Reporting parity, export-manifest parity, consumer cutover/migration/retirement, legacy deletion, TTL pruning enabled, retention/legal-hold threshold, binary/CSV/PDF/Zip/R2/object write, URL fetch, spreadsheet bridge replacement, CID behavior change, private data release, reporting-reader/consent approval. |
| **OD-08** | **Keep deterministic sandbox-only and defer live providers**; no live integration/credentials/network effects/external effects/live route/payload export without a separate owner-approved PR supplying the inputs in [live-provider-proposal.md](live-provider-proposal.md); legacy provider adapters remain legacy reference with rollback checkpoint; sandbox remains only provider mode (17 Dec 2026, [owner decision packet](owner-decision-packet.md), [live-provider-proposal.md](live-provider-proposal.md)). | Workflows + providers G2 stays `deferred-owner-decision` with "OD-08 sandbox-only/live-deferred; legacy adapters reference with rollback checkpoint; future live work needs separate owner-approved PR with listed inputs"; G1 W4–W6/G4/G5/G6 statuses unchanged. Supervised agents external effects/live model/worker credentials remain deferred/owner decision; analytics-reporting `check-forecast-resource-location-scope-disposable.py` stays `partially-mapped` with OD-08 owner-gated dependency. No gap is closed by deferral. | Live provider parity, live adapter/endpoint/credential/network/external effect, live route/payload export, sandbox-to-live bridge, automatic worker credential provisioning. |

## Per-domain gap-register sync table (proposed future wording; no edits this pass)

| Domain | Retirement document | Gap rows to annotate in a future PR | Disposition to record | Status/blocking change now |
|---|---|---|---|---|
| Farm operations | [retirement/farm-operations.md](retirement/farm-operations.md) | G5 (reporting/export CSV, summary report, analytics consumers); G6 (signed-in Orca and route cutover); source-lineage/import evidence | G5: OD-04 minimal posture; legacy reference; link [farm mapping](reporting-consumer-mapping-farm-operations.md). G6: OD-02 explicit batch deferral; gate open. Source lineage: OD-01 synthetic-only. | None (G5 yes/open; G6 yes/open; G1/G3 unchanged). |
| Inventory + harvest | [retirement/inventory-harvest.md](retirement/inventory-harvest.md) | G6 (reporting/export/dashboard/analytics consumers); G7 (browser); source-lineage/import evidence | G6: OD-04 minimal posture; legacy reference; link [inventory mapping](reporting-consumer-mapping-inventory-harvest.md). G7: OD-02 deferral; gate open. G3 closed OD-07 is unaffected. Source lineage: OD-01 synthetic-only. | None (G6/G7 yes/open; G1/G2/G5 unchanged). |
| Traceability | [retirement/traceability.md](retirement/traceability.md) | G4 (reporting/export/certificate/analytics/chain consumers); G5 (browser) | G4: OD-04 minimal posture + OD-14 reporting/consumer scope remains owner decision; link [traceability mapping](reporting-consumer-mapping-traceability.md). G5: OD-02 deferral; gate open. Source lineage: OD-01 synthetic-only. | None (G3/G4/G5 yes/open; G1/G2 partially-decided). |
| True cost + controls | [retirement/true-cost.md](retirement/true-cost.md) | G3 (summary/analytics/export/report/dashboard parity); G4 (browser) | G3: OD-04 minimal posture + OD-13 T6 docs-only mapping; legacy views/floats/rounding reference; link [true-cost mapping](reporting-consumer-mapping-true-cost.md). G4: OD-02 deferral; gate open. Source lineage: OD-01 synthetic-only. | None (G2/G3/G4 yes/open; G1 partially-decided). |
| 8 Forms of Capital | [retirement/forms-capital.md](retirement/forms-capital.md) | G4 (capital accounting reports/analytics/export consumers); G5 (browser) | G4: OD-04 minimal posture; legacy reference; link [Forms mapping](reporting-consumer-mapping-forms-capital.md). G5: OD-02 deferral; gate open. G2/G3 stay owner-deferred under OD-11; G1/G6 closed unaffected. Source lineage: OD-01 synthetic-only. | None (G4/G5 yes/open). |
| Governance + strategy | [retirement/governance-strategy.md](retirement/governance-strategy.md) | G4 (governance/Delphi/strategy analytics, cockpit, reports, exports); G5 (browser) | G4: OD-04 minimal posture; legacy reference; link [governance mapping](reporting-consumer-mapping-governance-strategy.md). G5: OD-02 deferral; gate open. Source lineage: OD-01 synthetic-only. | None (G1–G5 yes/open). |
| Analytics + reporting | [retirement/analytics-reporting.md](retirement/analytics-reporting.md) | G1 (projection/view/source-digest lineage); G2 (route scopes/consent/privacy); G3 (generator/workers/artifacts); G4 (consumers/browser); candidate-check rows | G1–G3: OD-04 minimal posture (mapping docs only; no parity/cutover; metadata-only manifests; TTL pruning disabled; no threshold); link [analytics mapping](reporting-consumer-mapping-analytics-reporting.md). G4: OD-04 + OD-02 explicit deferral; gate open. Candidate-check rows stay unchanged (retention TTL disabled; `check-forecast-resource-location-scope-disposable.py` OD-08 owner-gated; isolated-worker check OD-12 owner-gated). Source lineage: OD-01 synthetic-only. | None (G1–G4 yes/open; AR1–AR5 unselected). |
| Workflows + providers | [retirement/workflows-providers.md](retirement/workflows-providers.md) | G2 (provider adapters/live provider); G5 (observability/dashboards); G6 (browser); G1/G4 references | G2: stays `deferred-owner-decision` under OD-08 sandbox-only/live-deferred; legacy adapters reference with rollback checkpoint. G5: OD-04 minimal posture/W6 reporting boundary; link [workflows mapping](reporting-consumer-mapping-workflows-providers.md). G6: OD-02 deferral; gate open. G1 W4–W6/G4 unchanged. Source lineage: OD-01 synthetic-only. | None (G2 stays `deferred-owner-decision`; G5/G6 yes/open; G1 partially-decided/G4 open). |
| Supervised agents | [retirement/supervised-agents.md](retirement/supervised-agents.md) | G4 (provenance/observability/dashboard/report); G5 (browser); G2 worker/external-effect references | G4: OD-04 minimal posture/SA5 legacy reference; link [agents mapping](reporting-consumer-mapping-supervised-agents.md). G5: OD-02 deferral; gate open. External provider/live-model/worker credentials: OD-08 sandbox-only/live-deferred note; G2/G1/G3 statuses unchanged. Source lineage: OD-01 synthetic-only. | None (G1–G5 yes/open). |
| Metrics | [retirement/metrics.md](retirement/metrics.md) | G4 (legacy Gateway/analytics/report/dashboard/export consumers and reporting parity); G5 (browser); source-lineage evidence | G4 already records the OD-04 minimal batch posture 19 Dec 2026; keep mapping docs only, legacy reports reference, TTL pruning disabled, metadata-only manifests, no parity/cutover; no separate metrics mapping document is added in this batch. G5: OD-02 explicit batch deferral note; gate stays open. Source lineage: OD-01 synthetic-only. | None (G4/G5 yes/open; no edit in this pass). |

## Companion OD-04 mapping documents (new unique files in this batch)

- [Farm operations](reporting-consumer-mapping-farm-operations.md)
- [Inventory + harvest](reporting-consumer-mapping-inventory-harvest.md)
- [Traceability](reporting-consumer-mapping-traceability.md)
- [True cost + controls](reporting-consumer-mapping-true-cost.md)
- [8 Forms of Capital](reporting-consumer-mapping-forms-capital.md)
- [Governance + strategy](reporting-consumer-mapping-governance-strategy.md)
- [Analytics + reporting](reporting-consumer-mapping-analytics-reporting.md)
- [Workflows + providers](reporting-consumer-mapping-workflows-providers.md)
- [Supervised agents](reporting-consumer-mapping-supervised-agents.md)

Metrics G4 already carries the OD-04 minimal batch posture in
[retirement/metrics.md](retirement/metrics.md); this batch adds no metrics
mapping file and edits no existing file.

## Required guardrails for the future sync PR

- Keep the **OD-04 minimal posture** wording explicit in every reporting/
  consumer gap: mapping docs only; legacy reports/exports/dashboards remain
  reference; no reporting parity migration; ClickHouse TTL pruning disabled;
  metadata-only export manifests; no binary media/R2/object writes; no
  retention/legal-hold threshold approved; reporting-reader/consent/privacy
  mapping pending.
- Keep **OD-02** as an explicit batch deferral only: signed-in gate open, no
  browser acceptance claim, human passkey/biometric pass open.
- Keep **OD-01** synthetic-only: no real exports/checksums/mappings or private
  data; real-source evidence remains owner-gated/private.
- Keep **OD-08** sandbox-only/live-deferred: no live adapter/credentials/
  network/external effect/route/payload export; future live work needs a
  separate owner-approved PR with inputs in
  [live-provider-proposal.md](live-provider-proposal.md); legacy adapters stay
  reference with rollback checkpoint.
- Keep all blocking gaps blocking until linked evidence or an explicit owner
  disposition closes them; keep all domain owner decisions `pending`; no agent
  records a domain retirement, production acceptance or production gate.

## Explicit non-claims

- This document edits **no existing retirement evidence document, shared
  aggregate document, evidence ledger, code, schema, Candid, fixture or
  config**; it only records how dispositions should be reflected in gap
  registers later.
- It claims no reporting parity, export-manifest parity, consumer cutover/
  migration/retirement, legacy deletion, domain retirement, browser acceptance,
  live provider/live model, real-source import, retention/TTL/legal-hold
  approval, binary media/R2/object write, public release or production
  deployment/acceptance.
- It does not close any gap or change any `Blocking` flag, status or owner
  decision; all ten domain decisions remain pending and owner-only.