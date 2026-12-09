# Phase 6 plan — Domain expansion and consolidation

**Status:** planning. **Target architecture:** ICP-native PRD, *Phase 6 —
Domain expansion and consolidation* (`docs/refactor/icp-native-architecture-
and-implementation-prd.md`, §22). **Prerequisites merged:** Phase 0–4 +
Phase 5 PR0–PR15 on `develop`. **Outcome:** ICP implementation becomes
authoritative across migrated broader Kokonut capabilities; each domain has
functional parity; no legacy write path remains authoritative for a migrated
domain; operational + production acceptance remains **owner-gated**, not
claimed. 

## 1. Source of truth + current state

- **Architecture:** ICP-native target. Existing **PostgreSQL/Coolify**
  candidate + Directus + legacy `services/` + FastAPI are legacy
  compatibility/migration sources, not future-architecture source of truth.
  Do not reintroduce FastAPI as a requirement. 
- **Candidate era** `docs/refactor/current-state-and-implementation.md`
  tracks only the existing PostgreSQL/Coolify candidate; not Phase 6 ICP
  status. **This doc is Phase 6 ICP planning.** 
- **Existing ICP foundation:** `kokonut_core` canister + `kokonut-frontend`;
  `kokonut-identity`, `kokonut-metric`, `kokonut-attestation`, 
  `kokonut-governance`, `kokonut-workflow`, `kokonut-agent`,
  `kokonut-policy`, `kokonut-storage`; 124 canister methods at Phase 5
  close; stable IDs appended 32–46; Phase 4 Celo EAS test acceptance, not
  mainnet/production; Phase 5 `/ops/governance`, `/ops/agents`; Phase 5
  durable schedules/outbox + deterministic adapters + human gates. 
- **Existing legacy capabilities** (present, not ICP-parity proof; verify
  per domain in PR0): farm operations `farm_activity`; location + farm
  registry; observations + evidence; inventory + harvest + traceability
  (`services/analytics/traceability`, `schemas/postgres/143_traceability`,
  `services/gateway/traceability_routes`, batch/custody/quality/
  certification/shipment); metric formulas + true-cost accounting
  (`services/`, `schemas/postgres/330_capital_accounting`,
  `docs/refactor/agents-domain-rules-reference`); **8 Forms of Capital**
  records/frameworks in legacy + `docs/green-paper` listing natural, social,
  human, financial, manufactured, intellectual, cultural, spiritual; 
  governance roles/proposals + Delphi legacy + Baal read-only + canonical
  ICP governance; scheduler/events/notification outbox legacy + ICP PR9–11; 
  analytics projections + reports + exports; **kokonut-adelphi** canonical
  pilot. No Kisumu restore. 
- **Known honesty constraints:** do not claim production readiness; do not
  repoint historical evidence; `docs/refactor/current-state-and-implementation`
  + Phase 5 budgets + Phase 4 evidence keep their scope. **Stable memory**
  append-only; checksummed migrations; legacy migration only after reviewed
  mapping. **Candidate status, disposable test acceptance, production
  acceptance remain distinct.** 

## 2. Scope

### In scope

- **Farm operations:** activity, harvest, sales, expense, labor, inventory,
  maintenance, input, loss; location-scoped + organization-scoped; 
  submitted/verified/published boundaries appropriate per domain; 
  evidence + independent review; **no agent verify/publish**. 
- **Inventory + harvest:** stock balances, quantities, units, reservation,
  consumption/replenishment, loss, reconciliation, harvest provenance; 
  no invented unit conversions + no negative-balance violations; inventory
  and credit custody/supply invariants preserved; retirement + independent
  human confirmation where applicable. 
- **Traceability:** `Batch`, `Custody`, `Quality`, `Certificate`, `Shipment`,
  provenance links; chain-of-custody; append-only; private evidence off
  chain; only approved hashes/CIDs/UIDs/chain label/tx/timestamps for chain
  evidence. 
- **Expanded ecological + financial metrics:** pure metric kernel extensions,
  formulas, units, evidence requirements, source records, independent
  verification; metric outputs start `draft`, `unverified`; no agent verify;
  no invented formulas; no production claim. 
- **True-cost accounting:** ledger events, revenue, cost, budget, capital
  flow, true-cost valuation, reserve; allocations; consumption vs
  reinvestment; append-only; independent verification + human approval;
  reconciliation. No regenerative credit / payment / token rewards unless
  separately owner-approved with own PR + test evidence. 
- **8 Forms of Capital:** closed `FormOfCapital` records + valuations +
  reporting mapping; canonical names verified in PR0 against repo docs +
  legacy; no invented labels or key/order; no auto-rewards; agents may only
  draft/submitted; human independent review. (Proposed list from
  `docs/green-paper`, must verify.) 
- **Additional governance + strategy capabilities:** built on Phase 5
  records/proposals/decisions/workflows; **PR0 picks concrete consumers**;
  no policy-language invention; no auto role→capability grants; no agent
  approval; no proposal execution without human-gated adapter; no Baal/
  Moloch writes. 
- **Analytics projections + reporting:** read-optimized projections +
  certified public summaries; report snapshots; partner reports; private
  report; export manifests; `PUBLIC` only explicitly approved; private
  source not inferred from hash; query budgets measured. 
- **External provider adapters:** typed per-provider operations; no arbitrary
  URLs, HTTP, canister calls, JSON-RPC, tools, code, credentials; provider
  secrets external; reconciliation + failure + `mark_requires_human`; 
  deterministic test double first; no live provider in this plan PR. 
- **Geospatial compute:** deterministic Rust geometry + parity with legacy
  where domain requires; ADR-ICP-010; no arbitrary GIS; bounded; private
  location data. 
- **Approved candidate data import:** dry-run; explicit approval; source
  lineage + version; reconciliation; reject unapproved; no private/public
  leak; replay; no live import in planning PR. 
- **Domain-by-domain migration + retirement:** inventory current authority;
  functional parity + approved data import reconciliation + no legacy write
  path; per-domain retirement + rollback; owner authorizes retirement. 

### Out of scope unless separately re-scoped

- Live external effects, live providers, email/webhook/chat/HTTP/chain,
  Baal/Gnosis writes, proposal execution, attestation writes, payments,
  spending, regenerative credit, agent external action, agent verify/
  publish/attest/approve, production deployment, mainnet, physical device
  acceptance, production backup/recovery acceptance (plan it; don't claim),
  FastAPI, arbitrary plugins/tools, Kisumu restore. 
- Combining a domain feature with schema layout + auth + migration + test
  evidence + storage renumber + new external adapter in one PR. 

## 3. Constraints inherited

**Repo process.** Branch→PR→merge through `develop`; `feat/`, `fix/`,
`chore/`, `docs/`; fetch; no push to `develop`/`main`; CI + Security +
independent review; squash; linear; `make clean-branches-apply`. **One
concern per PR; smallest change; no invented numeric budgets**; don't claim
production. 

**Migration + stable.** Append-only stable memory IDs; never renumber/
reuse; ordered checksummed migrations; no applied migration edit; transaction
failure; schema/layout change + new migration + authorization change each
own PR + test evidence. Stable records versioned. `post_upgrade`. 

**Governance + agents.** Governance records before grants. Existing
`may_manage_governance`, `may_review_governance`, `may_read_governance`,
`may_manage_registry`, `may_read_registry`, `may_review_evidence`,
`may_publish_attestation`, `may_manage_members`, `may_access_organization`
+ organization/location scope + `NotFound` no-leak + denials with positive
controls; don't invent grants. **Metric** creation `draft`,`unverified`;
independent human verification separate; **high-risk** human approval logged;
agents can `draft`/`submit` only; can't verify/publish/attest/approve/
spend/elevate/widen/renew. **Lifecycle** `draft`,`submitted`,`verified`,
`published`, `rejected`. 

**Domain rules.** Consult `docs/refactor/agents-domain-rules-reference.md`
before changing farm operations, inventory, harvest, traceability,
credit, capital, finance, metrics, governance, analytics; where it and
AGENTS.md disagree, AGENTS.md wins. **Farm canonical** `kokonut-adelphi`;
don't restore Kisumu. **Colony** Guild execution/reputation; **Gnosis
Moloch** treasury governance; **Moloch/Baal read-only** boundaries. 
**Celo EAS** configured attestation target when attestation scope resumes;
no address guesses; no protocol constant changes. 

**Security + privacy + publication.** No secrets; public outputs
allowlisted; consent + evidence + independent-review; public metric/impact
claims require verification + evidence maturity; private evidence not
published; `scripts/check-tracked-secrets.sh`. 

**Budget.** PR15 measured canister `instructions`, `stable_pages`, 
`cycles`, `query`, `execution` baseline for Phase 5. Phase 6 must
**measure canister cycles, storage, query + execution budgets** per
migrated domain + query + storage + upgrade + replay + recovery costs;
**no numeric budget invented**; no auto repo change; compare like-for-
like + steady-state. 

## 4. Recommendation

Start Phase 6 with **Kokonut Adelphi farm operations + inventory + harvest
traceability**, porting a reviewed slice of legacy `farm_activity` +
inventory + harvest + traceability onto canister `kokonut_core` (or a new
bounded `kokonut-farm` canister only if PR0 proves aggregate boundary
incompatibility, per ADR-ICP-004). Why: `kokonut-adelphi` canonical pilot;
core registry + observations + governance + workflows + outbox + screens
exist; legacy `farm_activity`, inventory, harvest, traceability + parity
fixtures exist; functional parity testing + data import + retirement can
be shown on a concrete domain. **Do not start** with true-cost + 8 Capital
or external providers + geospatial; those need farm + evidence + policy
foundations. 

## 5. PR sequence

Every PR independently reviewable; one concern; generated Candid bindings;
kernel + canister + screen separated; no mega-PR. `check_icp_contract`,
`ci-icp-pocket-ic`, generated `git diff --exit-code`, PocketIC + PocketIC
upgrade + replay + cross-tenant + denial + positive + paging + audit +
idempotency + budget checks. 

| Order | Branch / concern | Evidence | Depends |
|---|---|---|---|
| 0 | `docs/icp-phase-6-sprint-plan` — this plan + verified capability inventory + owner decisions + canonical **8 Forms of Capital** + unit/conversion + true-cost + pilot + concrete domain selection + scope cuts | Reviewed inventory; no invented scope; PRD Phase 6 read; agents-domain-rules read; no code | Phase 5 PR0–15 |
| 1 | `feat/icp-farm-operations-kernel` — pure farm activity/event + inventory/harvest primitives | Closed types; validation; lifecycle; invariants; deterministic; no canister | 0 |
| 2 | `feat/icp-farm-operations` — durable farm activity + authorization + replay + paging + audit + evidence + lifecycle | Appended stable; `kokonut-adelphi`; denial + positive; cross-tenant; upgrade; no legacy write yet | 1 |
| 3 | `feat/icp-inventory-harvest` — inventory + harvest + reservation + reconciliation + quantities + units + loss + evidence + append-only | Balance; conservation; no negative; no over-reserve; replay; reverse/correct via compensating entries not renumber; independent verification | 2 |
| 4 | `feat/icp-traceability` — batch + custody + quality + certificate + shipment + provenance | Custody transfer; append-only; links; scope; replay; paging; audit; no private evidence chain leakage | 2 |
| 5 | `feat/icp-farm-operations-screen` — typed client + `/ops/farm-operations` | Vitest; role-aware; evidence + decision/history views; Orca local mocked; no live effects | 2–4 |
| 6 | `feat/icp-metric-expansion` — expanded ecological + financial metric kernel + formulas + evidence | Draft unverified; independent verify; source + period + consent; replay; no agent verify; parity fixtures | 1 |
| 7 | `feat/icp-true-cost-accounting` — ledger + cost + revenue + allocation + budget + capital flow + true-cost + reserve + reconciliation | Conservation; human approval; independent review; corrections; append-only; no invented accounting; private | 3 + 6 |
| 8 | `feat/icp-forms-of-capital` — 8 Forms + valuations + reporting + evidence + verification | Canonical names verified; closed; no invented key/order; independent verification; no rewards; denials + controls | 6 + 7 |
| 9 | `feat/icp-governance-strategy` — selected additional governance + strategy capability(s) from PR0 | One concrete consumer; no policy-language; no auto grants; human gates; proposal + objection + decision + workflow reuse | Phase 5 + 0 |
| 10 | `feat/icp-analytics-projections` — read projections + certified public summaries + reports + snapshots + exports | Public allowlist; no source leak; tenant; query bound; replay; verified source only; rebuild + reconcile projections | 2–8 |
| 11 | `feat/icp-workflow-providers` — deterministic external provider adapter(s) selected in PR0 | Typed; `AdapterRecord`; reconciliation + human; bounded; no live provider unless separately approved; no secrets | Phase 5 PR11 + 0 |
| 12 | `feat/icp-geospatial-compute` — selected geometry + parity (ADR-ICP-010) | Deterministic Rust; boundary; no arbitrary GIS; no private; parity | 0 + domain need |
| 13 | `feat/icp-candidate-import` — approved data import + reconciliation + provenance + dry-run + replay | Owner-approved; source version; mapping; reject unapproved; reject conflict; no legacy authority switch yet; backup checkpoint | 1–12 |
| 14 | `chore/icp-phase-6-budgets` — cycles + storage + query + execution evidence per domain | Farm list/detail + create/submit/review + inventory + harvest + projection + traceability + metric + agent? + upgrade + replay + recovery; no invented numeric SLA; exact head; run IDs | All domains to measure |
| 15 | `feat/icp-domain-retirement` — backup/recovery + monitoring + security + canary + rollback + per-domain legacy retirement + production-rollout package | Backup/restore rehearsal; upgrade recovery; monitoring; release provenance; independent review; parity acceptance; no legacy writes; **owner authorizes production**; production acceptance not claimed by agents | 13 + 14 |

**Folding.** Smaller first-domain slices can stop after order 5; do not
inflate PR0. Individual domains proceed independently once prerequisites
merge. Production rollout is a separate **owner-approved** release after
order 15; not agent-authorized. 

## 6. Phase 6 acceptance criteria

- **Per migrated domain:** functional parity acceptance with existing
  legacy + repo rules; field-level + lifecycle + permission + reporting +
  data migration; source + version + evidence + audit; tests at kernel +
  canister + frontend + PocketIC + upgrade + replay + disposable; 
  disposable test acceptance != production. 
- **Data imports** approved; reconcile exactly; source lineage; reject
  unapproved; replay safe; no data loss; backup checkpoint; restore
  rehearsal. 
- **No legacy write** path remains authoritative for a migrated domain;
  retirement requires owner + parity + no-open-writes + rollback + no
  stray consumers + cross-reference scan. 
- **Farm + inventory + harvest + traceability** invariants enforced
  backend; no invented business rules; corrections append-only; evidence +
  consent + independent review; canonical pilot `kokonut-adelphi`. 
- **Metrics + finance + capital** metric outputs `draft` unverified;
  human verification separate; no agent verify; no verified data leak;
  formula + unit + source + period + evidence; reconciliation; append-only;
  true-cost + 8 Forms no invented labels; no payment/attestation/domain
  state conflation; no credit without separate human-approved flow. 
- **Governance + agents** no new authority; agents can't elevate or bypass
  gates; high-risk needs human; decision history; expiry + revocation;
  no Baal writes. 
- **Public + private** allowlisted; consent; evidence; no inference leak;
  no secrets. 
- **Candid** additive; generated bindings; no renumber; checksummed
  migrations; `check_icp_contract`. 
- **Budgets** canister cycles + storage + query + execution measured per
  domain; no numeric SLA unless owner records it. **Operations** backup,
  recovery, monitoring, security, review, canary, rollback + release
  provenance accepted. 
- **Production** requires **owner authorizes production rollout**; independent
  security + domain + operational review; live-chain separately; production
  backup/recovery accepted; no agent self-authorization; no production
  claim in this plan. 

## 7. Owner decisions to record in PR0

- Concrete first domain + scope cuts; recommendation above. 
- Canonical **8 Forms of Capital** names + ordering + units + valuation
  policy + periods + evidence maturity + who verifies. 
- Unit conversions + rounding + precision + correction policy; no invented
  conversions. 
- Inventory reservation + allocation + loss + adjustment + return +
  reconciliation policy. 
- Farm activity + harvest + traceability + certificate + shipment
  vocabularies + evidence + publication. 
- True-cost methodology + cost classes + allocation + capital + reserves +
  true-cost valuation + verification; no invented budgets. 
- Additional governance + strategy selection. 
- Provider selection + external effect scope + reconciliation + human
  disposition. 
- Geospatial scope + precision + privacy. 
- Approved candidate data import sources + data minimization + reconciliation
  + migration order + retirement. 
- Production rollout authorization + backup/recovery + monitoring + canary
  + rollback + independent reviewers + owner sign-off. 

## 8. What would show the phase is not being done faithfully

- Domain scope expands because a feature was convenient; no concrete
  consumer + parity evidence. 
- Legacy says capability exists, so ICP parity claimed without field/
  lifecycle + data + permission + reporting proof. 
- Legacy write path still writes after claiming a domain migrated. 
- Schema + auth + migration + test + feature bundled. 
- Stable IDs renumbered/reused; checksummed migration edited. 
- Lifecycle/verification/publication collapsed; agents verify/approve/
  publish; human review skipped. 
- New numeric budget invented; production readiness claimed. 
- 8 Forms + canonical + unit + true-cost labels invented. 
- Traceability/inventory/credit invariants weakened; custody/supply
  broken; negative stock; over-reserve; mutation of history. 
- Private evidence / no-consent / secrets leaked. 
- External provider arbitrary calls; credentials stored; unreconciled
  effects assumed. 
- `kokonut-adelphi` canonical replaced; Kisumu restored. 
