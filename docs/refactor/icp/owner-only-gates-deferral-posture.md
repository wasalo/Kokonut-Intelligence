# Owner-only gates deferral posture (OD-01, OD-02, OD-04, OD-08, OD-10)

**Status:** owner-selected docs-only deferral posture confirmed 26 Dec 2026;
**no new real-source export, browser acceptance, retention/TTL/legal-hold
threshold, live provider/integration, production deployment/acceptance,
code/schema/Candid/Wasm change, migration, legacy deletion or domain
retirement is implemented or approved.** All ten domains remain
evidence-collection / owner decision pending.

Source basis: [owner decision packet](owner-decision-packet.md) OD-01, OD-02,
OD-04, OD-08, OD-10, [retirement README](retirement/README.md),
[domain retirement plan](domain-retirement-plan.md),
[reporting/export/retention disposition](reporting-export-retention-disposition.md),
[live-provider proposal](live-provider-proposal.md),
[browser acceptance runbook](browser-acceptance-runbook.md),
[production readiness evidence](production-readiness-evidence.md),
[phase-7 acceptance package](phase-7-acceptance-package.md),
[phase-7 canary/recovery](phase-7-canary-recovery.md),
[cycle operations](cycle-operations.md),
[controller recovery](controller-recovery.md),
[domain retirement](domain-retirement.md),
[browser-acceptance.md](browser-acceptance.md), and linked domain dispositions.

## Owner-selected deferral posture (26 Dec 2026)

| Gate | Current owner-selected posture | What remains deferred / open | Non-claims |
|---|---|---|---|
| **OD-01** — canonical real-source exports and mappings | Keep synthetic Adelphi fixtures only; real canonical source exports/checksums/mappings/dry-run/independent approval/apply/reconciliation/rollback evidence remain owner-gated/private; no private data committed | Authoritative source id/version/checksum/row count/tenant-location scope/field-target mapping/duplicate-conflict handling/private-data boundary/approved dry-run, approval, apply, reconciliation, rollback/tombstone and replay evidence for each domain remain pending owner input | No real source export, checksum/row-count claim, mapping, dry-run/apply/reconciliation/rollback or private pilot data is present or accepted; synthetic fixture/drill remains synthetic only |
| **OD-02** — signed-in Orca browser pass | Keep signed-in Orca browser gate open/deferred for all ten domains for the current migration batch; accept existing rendered/PocketIC coverage without browser acceptance claim; human passkey/biometric pass remains open | Owner-run signed-in route/role/workflow pass at recorded head (owner/member, review-separation, denial/error and relevant workflow states) or explicit separate acceptance/cutover decision remains pending; rendered tests and anonymous/config/error captures are functional evidence only | No signed-in Orca capture, browser acceptance, screenshot/interaction assertion, human passkey/biometric pass, UI route cutover or legacy consumer cutover is claimed or approved; any future acceptance requires owner-run Orca or separate owner-approved PR with scope and rollback window |
| **OD-04** — reporting, export, retention and artifacts | Mapping docs only under minimal batch posture (19 Dec 2026): legacy reports/exports/dashboards remain legacy reference; metadata-only export manifests; ClickHouse TTL pruning disabled | Retention/legal-hold policy and any reporting-reader/consent/privacy mapping or future selected report/projection/dashboard/consumer/export-manifest mapping remain owner inputs pending; no automatic TTL pruning or cleanup; no reporting parity migration | No retention/TTL/legal-hold threshold, binary media/CSV/PDF/Zip/JSON artifact generation/delivery, URL fetch, R2/object-store write, CID behavior change, spreadsheet-bridge replacement, dashboard cutover/migration, reporting parity or legacy deletion is approved; no threshold is invented |
| **OD-08** — live-provider scope | Keep deterministic sandbox-only and defer live providers; sandbox remains only provider mode; no live integration/credentials/network/URL fetch/external effects unless separately owner-approved with supplied inputs | Provider/endpoint/credential store/sandbox/data-processing jurisdiction/reconciliation/human-disposition/budget/incident/security review inputs and separate owner-approved PR remain pending; no live adapter, credentials, network or external effect | No live provider, network effect, credential, URL fetch, external action, live worker/model or provider acceptance is approved or claimed; deterministic sandbox receipts/reconciliation remain sandbox only |
| **OD-10** — production readiness, recovery and acceptance | Production-readiness templates documentation-only; production canary/restore/rollback/reviewers/secrets/cycles/controller-key custody/production acceptance remain separate owner gates; `DEPLOY_CONFIRM=yes` remains owner-only deployment action | Owner-selected canary identity/location, observed backup/restore rehearsal facts (no invented RPO/RTO), rollback window/abort-incident ownership, monitoring/alert ownership, production secrets through approved store, cycles/controller/key custody ownership, independent reviewers and explicit production acceptance remain pending | No production deployment, canary, restore/recovery evidence, rollback-window assurance, monitoring/alerting claim, secret handling, cycle/key custody, production acceptance or domain retirement is claimed; no RPO/RTO or other threshold is invented; `DEPLOY_CONFIRM=yes` remains owner-only |

## Cross-domain application

- These five gates remain **open/deferred** and constrain every domain
  disposition already recorded: OD-01 keeps evidence synthetic/private-gated,
  OD-02 keeps browser/UI acceptance open, OD-04 keeps reporting/export/
  retention mapping-only, OD-08 keeps providers sandbox-only/live-deferred and
  OD-10 keeps production/recovery/acceptance owner-only.
- Existing domain dispositions remain unchanged: SA1–SA6, W3–W6, Governance
  G1–G4, Analytics AR1–AR5, Farm G1 selected-subset/extras/G5/G6 and other
  recorded slices keep their original boundaries and open items; this document
  does not close any domain gap, create a new mapping, approve a cutover,
  change a threshold/role/consent rule, or alter the 233-method/5120 KiB Wasm
  baseline.
- Any future change to OD-01/OD-02/OD-04/OD-08/OD-10 requires a separate
  owner-approved PR naming exact source/provider/browser/production or reporting
  scope, supplied inputs/evidence, policy/threshold if any, tests/fixtures,
  rollback path and verification head. No agent substitutes for owner input or
  human acceptance.

## Out of scope / non-claims

- No real source exports/checksums/mappings or private pilot data (OD-01); no
  signed-in Orca browser acceptance, human passkey/biometric pass or UI/consumer
  cutover (OD-02); no retention/legal-hold/TTL threshold, reporting parity,
  binary/R2/object artifact or dashboard cutover (OD-04); no live provider,
  credentials/network/external effect (OD-08); no production canary/restore/
  rollback/reviewers/secrets/cycles/custody/acceptance or invented RPO/RTO
  (OD-10).
- No code, schema/migration, Candid/bindings, contract, role/consent/grant
  rule, provider adapter, browser workflow, reporting mapping or Wasm change is
  implemented; no legacy asset/script/screen/route/dashboard/workflow is
  deleted and no domain is retired.
- All ten domains remain evidence-collection / owner decision pending; no
  production acceptance, deployment, live effect, browser acceptance or
  synthetic-to-real evidence upgrade is claimed.
