# Retirement cutover, rollback, and evidence ledger

**Status:** consolidated cutover and owner-decision runbook prepared under the
[domain retirement readiness plan](domain-retirement-plan.md). **No legacy
writer is disabled, no domain is marked retired, no legacy code/data is deleted,
and no production cutover or production acceptance is claimed.** The owner
records every retirement/cutover decision separately.

## 1. Exact-commit evidence ledger (#249–#279)

All run IDs below are checked at the reviewed PR head for the exact merge commit
listed; no run ID is repointed to another commit. Each listed check completed
successfully. The reviewed-head pull_request runs produced the recorded squash
merge commits; separate post-merge push runs are noted below and are not
substituted for reviewed-head evidence.

| PR | Concern | Reviewed head | Merge commit | CI run | Security run | ICP foundation run |
|---:|---|---|---|---:|---:|---:|
| #249 | Domain retirement plan | `14b14d351d07e3905f992efd2fc373b3a9b49fac` | `3a7f4c22589ea9b718a5b03aad8484f2d2595bd4` | `49590890151` | `49590889567` | `49590889745` |
| #250 | Evidence kit | `7a5c65bc7dd4f938efc86f3bcb5aaec17f8beb10` | `cec6965bd22247aab080e3d54579ac2bb77338e9` | `49595704511` | `49595704525` | `49595704752` |
| #251 | Metrics scope (full 137-key coverage) | `3c40b855200f6234cde53e8fb0d55e849d5cb79a` | `f105093c9397100462160d4498f05d05ea98f690` | `49598108653` | `49598108442` | `49598108624` |
| #252 | Synthetic Adelphi fixtures | `247a184518af2f1507f83b3751fb722b7439a7c1` | `dc610b51fb9f9ac2b1c3a8ad190e3b073ba3ba24` | `49603324523` | `49603324459` | `49603324527` |
| #253 | Synthetic import drill | `937d4d521e1f690a859b645a7aa00cd66714d5c7` | `d86276605a8e9ac87d1789e3bff00b8590037fa8` | `49610992150` | `49610991848` | `49610992166` |
| #254 | Farm operations evidence | `542ad716ca0669e9bfc78412efd7e177eb495fd4` | `135c0069e8710d8b468eeb4e9f15884a6d9e0cd1` | `49614447366` | `49614447355` | `49614447528` |
| #255 | Inventory + harvest evidence | `197448f6079a431b4d2bcd1cad8a77252562d069` | `7fbf1d56f54e75cc11312036cc07bc900b97274f` | `49617394877` | `49617394809` | `49617394789` |
| #256 | Traceability evidence | `2140230b5dc4c03e2beef6b7f00f70f3fafdf6a5` | `618ebc96079e54eb5b44af60a14935686de3d468` | `49619927042` | `49619926743` | `49619926716` |
| #257 | True cost + controls evidence | `6ba84afae36b85f70ffd4c66e7f00a2106ca98b1` | `54fcf626974a0d84f5c5f3d939105cb13ed504f7` | `49622338732` | `49622338714` | `49622338751` |
| #258 | 8 Forms of Capital evidence | `5c7dc88a6b8fab53652c89116c6803224075bc30` | `6d7855cd3442ce4081b298bda2a42455c64c15ba` | `49624579622` | `49624579661` | `49624579673` |
| #259 | Governance + strategy evidence | `107b0239edb6378e7cebf95e6b1f8f1d5114dd76` | `97fcfc2d757da73a0fc516a497aff5b688bfb36c` | `49629817209` | `49629817256` | `49629817440` |
| #260 | Analytics + reporting evidence | `29eeb2ae0f55bda91bb7893e5553c2040570333a` | `9a7b3ddafbac96cdb6d58a08aabb62b31891a366` | `49632216695` | `49632216594` | `49632216727` |
| #261 | Workflows + providers evidence | `ff869e72a7f2b31706dde87bf0caa991aa24f590` | `91e970e0c18c8962c6f95f17e167dd44223a8f58` | `49634756113` | `49634756404` | `49634756292` |
| #262 | Supervised agents evidence | `a722bd7c3f26de6116548f505ff77c11cddc04b9` | `0514c8d7c553365020ac8538e1f2fd0a017a7896` | `49643321787` | `49643321815` | `49643321869` |
| #263 | Metrics evidence | `408f0413dcc384ea69d5d2e244c9b6d5408e1a1f` | `778559763a37d8325ac1426b1ac9925e6b7551a9` | `49646511930` | `49646511932` | `49646511936` |
| #264 | Candidate acceptance check mapping | `ec6b81f3115a4f123e478ca40bbccfaeed1998eb` | `bf9fc2d074ca895b3d1b43de57661014e0ae7fba` | `49658171566` | `49658171528` | `49658171545` |
| #265 | Cutover, rollback, and evidence ledger | `76b8c8ddc5c9dadedd8e03344e30570a3e186097` | `1d47cffe0a668287d9ffa877ed9409974920200d` | `49665120161` | `49665120107` | `49665120078` |
| #266 | Harvest publish lifecycle gap fix | `7ef4f3c9a1e54865788d78c66863fba805320f37` | `9ac49a545852223d1085c8c9b8ca8c1988aa28d0` | `49677991450` | `49677991546` | `49677991511` |
| #267 | Forms of Capital dictionary parity fixture | `0acfd6622fb38fbb6b3fabf8a05a04679cc3cc67` | `bb14a6403c9484237ee64ae9cfcf0a8cc359c478` | `49684014638` | `49684014478` | `49684014390` |
| #268 | Provider and outbox client workflow gap fix | `ac02691e653f5ca1a7c5b6f791bf08ee3476f5c8` | `bdefbe0ae55a0724f902b50f28d3957dd91dd0f0` | `49693856808` | `49693856786` | `49693856790` |
| #269 | Retirement ledger refresh after gap fixes | `f47b174b00ede076eac0a1c3d10b7c04227ebefa` | `3988712960d1227f539f9955aebc96c930b1f3b7` | `49696637028` | `49696637111` | `49696636949` |
| #270 | Consolidated owner decision packet | `a22237aac7f7a0874053026ea7fb5f24218d3714` | `746102f444979ac1adf04a99e0ff3bafbd2f63f9` | `49705517634` | `49705517637` | `49705517620` |
| #271 | Metrics readiness classification | `c6ca2d5603862c83793f69bee5fa3e24da93e895` | `09908ff4b599d1f6336f761325e6fd45eb6e08f8` | `49707885574` | `49707885526` | `49707885695` |
| #272 | Forms capital accounting crosswalk | `c663bee3321b3d64b30e7eca124fecf75f857831` | `9bb0957ee076025cddc0ee38b50c050ef27c6676` | `49710477503` | `49710477460` | `49710477451` |
| #273 | Workflows and outbox crosswalk | `a169aadfec156c059d398a51413bb21622b800d9` | `d7d1e67f948c9d7be80973e55d026683d944eb62` | `49717155467` | `49717155412` | `49717155421` |
| #274 | True cost crosswalk | `9875c573d57c0f0e1b9846772b3d9bfe67cb7e17` | `a3642e0e008d8337a002418b15f78eca714ce8d9` | `49721890252` | `49721890238` | `49721890340` |
| #275 | Traceability crosswalk | `3fde89b24aca01cb906fda0484bb0ca18cf0253b` | `667ae671a74dfb57df6870363cdde22c12c36bee` | `49728643145` | `49728643109` | `49728643226` |
| #276 | Farm operations crosswalk | `4d29e74d4c293b6fb69f794a54dbe25b06443e56` | `7c9234851f13255824e34610a0724294842c6537` | `49736395466` | `49736395439` | `49736395383` |
| #277 | Candidate acceptance port triage | `c8abd9e6871a1ab222bae12f3ee3f0f87f96eb3f` | `71c9a970293f50950f60d596c897e931ba4ad667` | `49741096195` | `49741096128` | `49741096197` |
| #278 | Owner-run browser acceptance runbook | `711d0f35efa24f400c360b6211dcf63f5e4f8108` | `e0b64f187bbc170f312f30feca8ce9cb363c886a` | `49830612823` | `49830612594` | `49830613213` |
| #279 | Production readiness evidence templates | `ee8e4bbe15cfc2e5aa72040efb8e49924b06dc39` | `6ddae0272255b131a91e4cfc0629cab495ff4c1e` | `49845579438` | `49845579237` | `49845579094` |

The evidence documents themselves contain the exact source/test/budget
references for each domain; this ledger records the review/merge facts.

### Post-merge push-run observations

This section records observed post-merge push runs without modifying or
repointing any reviewed-head run ID:

- **#251:** post-merge push Security run `49603316839` failed `gitleaks` on
  synthetic fixture `record_key` lines added earlier. The reviewed PR-head
  Security run `49598108442` succeeded, and #252 then added the narrow
  `.gitleaks.toml` synthetic-fixture allowlist; later observed merge push
  Security runs (`#253`, `#265`, `#266`, `#267`, `#268`) pass.
- **#253:** post-merge push CI run `49614282872` completed `cancelled` with no
  jobs recorded; reviewed PR-head CI run `49610992150` and post-merge push
  Security/ICP runs `49614282807`/`49614282753` succeeded. No replacement run
  is claimed for the cancelled push run.

## 2. Per-domain state and owner decision matrix

All ten domain documents are at **evidence-collection** with **owner decision:
pending**. None is evidence-ready or retired yet because blocking gaps remain.

| Domain | Evidence document | Current blocker themes | Owner decision |
|---|---|---|---|
| Farm operations | [farm-operations.md](retirement/farm-operations.md) | Legacy field/relationship/draft-edit/use-gate/role mapping owner decision (OD-06); reporting/consumer cutover; signed-in Orca pass | pending |
| Inventory + harvest | [inventory-harvest.md](retirement/inventory-harvest.md) | Legacy fields/organic handling; unit aliases owner-approved OD-07; reporting/consumer cutover; Orca pass | pending |
| Traceability | [traceability.md](retirement/traceability.md) | Legacy status/field/chain/document/quality detail and lifecycle mapping owner decision (OD-14); reporting/consumer cutover; Orca pass | pending |
| True cost + controls | [true-cost.md](retirement/true-cost.md) | Legacy valuation/observation/LCA/table field and computation mapping owner decision (OD-13); Gateway/analytics/report consumers; Orca pass | pending |
| 8 Forms of Capital | [forms-capital.md](retirement/forms-capital.md) | Canonical Green Paper dictionary authoritative/legacy-only keys rejected (OD-05); legacy extras owner-deferred (OD-11); legacy reports/consumers; Orca pass | pending |
| Governance + strategy | [governance-strategy.md](retirement/governance-strategy.md) | Broader legacy governance/Delphi/strategy surfaces and role scopes; reporting; Orca pass | pending |
| Analytics + reporting | [analytics-reporting.md](retirement/analytics-reporting.md) | Legacy projection/report/retention/export artifact mapping; consumer cutover; Orca pass | pending |
| Workflows + providers | [workflows-providers.md](retirement/workflows-providers.md) | Legacy scheduler/outbox field/worker mapping owner decision (OD-12); observability; Orca pass | pending |
| Supervised agents | [supervised-agents.md](retirement/supervised-agents.md) | Legacy agent/task/worker/safety scope mapping; provenance/reporting; Orca pass | pending |
| Metrics | [metrics.md](retirement/metrics.md) | Full 137-key coverage: 134 not_ported; classification A3/B110/C1 15/C2 9; flow-family metadata confirmed (OD-03), two formula ports pending; remaining per-key metadata/scale/rounding/unknowns; calculators/helpers; reporting; Orca pass | pending |

Owner decision values remain restricted to **proceed / repeat-evidence / defer
/ stop**; an agent never fills them. The Metrics scope decision (full coverage)
is recorded in [metric-retirement-scope.md](metric-retirement-scope.md).
Remaining owner inputs and decisions are consolidated in the
[owner decision packet](owner-decision-packet.md).

### Merged focused gap-fix PRs

| PR | Domain | Closed gap | Remaining work |
|---:|---|---|---|
| #266 | Inventory + harvest | G4: `HarvestStatus::Published`, human `publish_harvest` gate, Draft/Submitted/Verified rejection, terminal guards, Candid/bindings sync, PocketIC test evidence | G1–G3, G5–G7 remain open; canonical source/units/reporting/browser/production owner inputs remain |
| #267 | 8 Forms of Capital | G1: side-by-side canonical/legacy dictionary parity fixture and test recorded | G6 added for owner/domain reconciliation of `material`/`health` vs `manufactured`/`spiritual`, naming, and shared-key order; G2–G5 remain open |
| #268 | Workflows + providers | G3: `/ops/providers` Control Plane provider config/sandbox request/receipt/independent disposition/outbox reconciliation route with data and rendered tests | G1, G2, G4–G6 remain open; live-provider decision and signed-in browser capture remain owner gates |

### Phase 8 readiness and crosswalk tranche (#270–#279)

| PR | Concern | Outcome / remaining dependency |
|---:|---|---|
| #270 | Consolidated owner decision packet | OD-01–OD-14 documented with owner-only response record; all responses pending |
| #271 | Metrics readiness classification | 137 keys classified: 3 implemented, 110 source-record-present/OD-03 pending, 15 C1/9 C2 source gaps; no key ready to port |
| #272 | Forms capital accounting crosswalk | G2/G3 field/computation facts recorded; owner decision OD-11 for field/lifecycle/computation parity; credit ledger intentionally outside Forms scope |
| #273 | Workflows/outbox crosswalk | G1/G4 columns/fields/status/secondary tables recorded; owner decision OD-12 for mappings/status/worker/audit |
| #274 | True cost crosswalk | G1/G3 field/table/computation/views recorded; owner decision OD-13 for mappings/unmapped tables/reporting/CapitalFlow |
| #275 | Traceability crosswalk | G1–G4 fields/lifecycle/secondary tables/views recorded; owner decision OD-14 for mappings/lifecycle/consumers |
| #276 | Farm operations crosswalk | G1–G4 fields/draft-edit/use-gate/role facts recorded; OD-06 broadened for field/relationship/draft-edit/use-gate/role/consumer decisions |
| #277 | Candidate acceptance port triage | 18 non-mapped checks triaged (12 mapped-existing, 9 partially-mapped, 7 port-needed, 2 owner-decision); deletion blocked |
| #278 | Browser acceptance runbook | Owner-run signed-in Orca route/role/evidence checklist and deferral process; gate remains open |
| #279 | Production readiness evidence | Owner-run backup/restore/canary/rollback templates and security/crypto/domain/operations review packets; all fields pending |

The 30 candidate acceptance checks are mapped in
[candidate-acceptance-check-mapping.md](retirement/candidate-acceptance-check-mapping.md);
port-needed and owner-decision rows remain open work, and no legacy script is
deleted by the mapping.

## 3. Consumer cutover runbook (owner-run)

Execute only after the owner records a domain `proceed` decision and supplies
the canonical source/import/rollback/canary inputs. No step below is authorized
by evidence-collection PRs.

### Preconditions

- Exact source head, merge commit, CI/Security/ICP run IDs, and closed or
  owner-dispositioned domain gap register.
- Authoritative source version, checksum, record counts, mapping, dry-run
  accepted/rejected/conflict counts, independent import approval, target
  reconciliation and rollback/tombstone results; real data requires separate
  owner authorization.
- Reviewed consumer inventory with every legacy route/worker/job/hook/dashboard/
  export path dispositioned.
- Owner-selected canary identity/location, backup checkpoint, rollback window,
  incident owner/communication path, and observed rehearsal facts (no invented
  RPO/RTO or thresholds).
- Independent security/domain/operational review and owner production inputs
  when production is involved.

### Cutover steps

1. Owner freezes authoritative writes for the selected domain and announces the
   rollback window.
2. Capture the pre-cutover checkpoint: ICP stable snapshot/module/Candid/frontend
   asset hashes, candidate PostgreSQL/Coolify checkpoint, source version and
   migration ledger, outbox/dead-letter/export state and secret recovery
   references.
3. Disable or redirect legacy authoritative writers from the approved consumer
   inventory. Verify no permanent dual-write or hidden authority switch.
4. Run the owner-approved bounded import/dry-run/reconciliation. Conflicts
   reject or require reconciliation; they are never hidden.
5. Verify ICP domain reads/writes, paging, audit, cross-tenant denial, public
   consent/projection gates and observability; compare bounded reports/exports
   against the accepted source lineage.
6. Record owner acceptance and actual observed results. Only then can
   post-acceptance cleanup PRs remove legacy components whose rollback/CI/docs
   dependencies are gone.

### Rollback steps

1. Owner stops writes/cutover traffic through approved route/identity controls.
2. Preserve current state, logs, receipts and audit evidence before reversal.
3. Restore the prior module/stable snapshot or redirect clients to the legacy
   checkpoint chosen by the owner.
4. Reconcile in-flight imports, outbox/dead letters, provider operations and
   chain reads before re-enabling writes; no duplicate effects or private data
   exposure.
5. Verify no legacy/ICP divergence and obtain independent human review of the
   reconciliation. Record cause, data delta, decision and follow-up PR; do not
   claim rollback success without owner verification.

Existing disposable rehearsal evidence and owner-gated canary/rollback details
are in [phase-7-canary-recovery.md](phase-7-canary-recovery.md) and
[domain-retirement.md](domain-retirement.md); they are not production
backup or acceptance evidence. Owner-run evidence and independent review
templates are in
[production-readiness-evidence.md](production-readiness-evidence.md).

## 4. No-legacy-writer checklist

- [ ] Owner records domain `proceed` and retirement/cutover authorization.
- [ ] Domain evidence document is evidence-ready with no unresolved `Blocking:
      yes` gap or an explicit owner disposition for each gap.
- [ ] Exact-commit evidence ledger row updated without repointing run IDs.
- [ ] Every consumer inventory row is migrated/redirected/retained as reference
      or explicitly owner-dispositioned.
- [ ] Legacy authoritative writers are disabled/redirected; no dual-write or
      hidden authority switch.
- [ ] Real-source mapping/import/dry-run/reconciliation/rollback evidence is
      owner-approved; no private data/secrets enter the repository.
- [ ] Backup/restore rehearsal, canary/abort/rollback window, monitoring and
      incident ownership inputs are owner-recorded with observed facts only.
- [ ] Independent security, domain and operational review is complete.
- [ ] Public projection consent/verification/evidence-maturity gates pass where
      applicable; no private leakage.
- [ ] Post-acceptance cleanup PR(s) are linked and preserve historical
      migrations, evidence and rollback references.

## 5. Legacy cleanup dependency graph

```text
Evidence docs (merged)
  -> focused gap-fix PRs (domain gap registers; one concern per PR)
  -> owner canonical source/parity/dry-run/rollback evidence
  -> independent review + owner retirement decision
  -> consumer cutover + no-legacy-writer verification (owner-run)
  -> owner production acceptance / observed rollback evidence
  -> post-acceptance cleanup PRs (delete/retire legacy assets)
```

Cleanup remains blocked on the following dependency gates:

1. **Acceptance scripts (30):** close port-needed/partially-mapped items or
   record owner-decision dispositions in the mapping before retiring any legacy
   check; never delete based on the literal-reference scan alone.
2. **Candidate Compose/runtime (55 root manifests + staging):** keep while any
   deployment, rollback, schema acceptance, ARM64/QEMU, Coolify, or recovery
   path depends on them. The database-role fixture's unique cross-database
   denial assertion must be ported before that overlay is retired.
3. **Services/schemas/scripts/extensions/dashboards:** `services/` (~1,088
   files), `schemas/postgres/` (747 migrations), `scripts/` (316 files), tests
   (1,026), and optional Directus/Metabase assets remain domain reference or
   transition runtime until per-domain consumer cutover and rollback evidence
   exist. Do not translate migrations mechanically; preserve append-only
   history and historical evidence under `docs/refactor/builds/`.
4. **Workflows/release tooling:** candidate CI/integration gates,
   `deploy-production.yml`, `deploy-staging.yml`, and image publication
   workflows stay until ICP replacement coverage and owner branch-protection
   decisions exist.
5. **Contracts/vendored libraries:** inspect Foundry remappings, license,
   reproducibility and CI use before any change; chain semantics are preserved
   separately from the ICP canister target.
6. **Historical evidence/docs:** keep dated build/audit records immutable;
   update navigation/scope labels without rewriting evidence.

## 6. Non-claims

- No domain is marked retired, no legacy code/data/script/workflow/evidence is
  deleted, and no production cutover, deployment, live import/provider/chain
  write, controller transfer, or production acceptance is claimed.
- The ledger records exact reviewed heads/merge commits and check run IDs; it
  does not convert evidence-collection into owner acceptance.
- Owner inputs (canonical data, observed RPO/RTO, thresholds, reviewers,
  secrets/cycles/controller ownership, retirement decisions) remain separate
  owner gates.
