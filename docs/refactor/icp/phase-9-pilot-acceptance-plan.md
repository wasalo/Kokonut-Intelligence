# Phase 9 — Adelphi pilot acceptance and release readiness plan

**Status:** owner-approved scope record dated 26 Dec 2026. This is a dated
scope/owner-decision record, not a live execution-status tracker; current
evidence and exact-head status remain in the evidence ledger and per-domain
evidence documents. This plan does **not** claim production deployment/acceptance, signed-in Orca
browser acceptance, mainnet/live chain writes, live providers, real-source
imports, controller transfer, legacy deletion or domain retirement. All ten
domains remain evidence-collection / owner decision pending until the owner
records each domain decision separately.

**Owner update (28 Dec 2026 — EAS/Celo scope):** the production EAS target is
now confirmed as **Celo mainnet, chain ID 42220**, with the existing deployed
EAS, SchemaRegistry, KokonutResolver and resolver owner Safe, and the signer
path is confirmed as **ICP-native threshold ECDSA**. Only scope recording and
planning are authorized; schema registration, resolver whitelist changes,
chain configuration, deployment and live writes remain separately owner-gated
([production scope](phase-9-eas-celo-production-scope.md)). Statements below
about "EAS/Celo testnet" preparation and "mainnet separate gate" are historical
for the 26 Dec 2026 plan; current status is in
[readiness inputs](phase-9-readiness-inputs.md) and
[owner decision forms](phase-9-owner-decision-forms.md).

**Baseline:** `develop` at `64063dd3c1ff9bb75725cf653f0b708c14f1ce45` (ledger
through #470). All 141 seeded metric keys are implemented (`141 A / 0 B /
0 C1 / 0 C2`, 0 `not_ported`). Contract check passes **233 core service
methods**; core manifest-equivalent artifact is **4615.9 KiB / 5120 KiB**
(4,726,643 bytes; **504.1 KiB headroom**; measured at the #440 docs-only head
and unchanged by subsequent docs-only PRs). Phase 0–7 source integrations are
merged; local-replica Internet Identity sign-in/session restore has been
verified. Mainnet/custom-origin identity, signed-in Orca acceptance,
independent cryptographic review, production key/cycles/recovery/custody and
production acceptance remain open.

## 1. Owner decisions recorded 26 Dec 2026

1. **Phase 9 approved:** shift to Adelphi pilot acceptance and release
   readiness rather than broad new legacy-parity expansion. Remaining Phase 8
   slices are completed as a bounded closure track.
2. **Phase 8 remaining slices included:** implement the slices needed to close
   the remaining Inventory, Traceability, True cost and Workflows gaps,
   including Traceability **R6b remaining status lifecycles** and Inventory
   **IH3b organic certification tables**; **W1b** outbox source-lineage fields
   are in the slice queue for contract confirmation. Exact field
   representations, bounds, lifecycle semantics and Candid/storage changes
   require owner-confirmed scope packets before implementation.
3. **OD-04 reporting implementation authorized:** the owner authorized
   reporting implementation for the remaining Forms, Metrics, Inventory,
   Traceability, True cost and Workflows reporting/consumer gaps. The prior
   mapping-only/minimal-retention posture is superseded for bounded reporting
   implementation within existing capability, privacy/consent and public-
   allowlist gates. Exact report/projection/reader/export slices require
   separate scope packets. Retention/TTL/legal-hold thresholds, binary media,
   R2/object writes, URL fetching, live exports, production monitoring and
   reporting parity/cutover remain owner-gated unless separately approved.
4. **Browser gate deferred:** OD-02 signed-in Orca browser pass remains
   open/deferred; rendered/PocketIC tests and anonymous captures remain
   functional evidence only. No browser acceptance, human passkey assertion,
   UI cutover or legacy route migration is claimed.
5. **Crypto and operational readiness start now:** refresh the independent
   cryptographic-review packet and owner decision inputs for production key,
   cycles, recovery/controller custody and offline passphrase policy; refresh
   exact-head budget/operational readiness evidence. No invented thresholds,
   RPO/RTO, key policy or production acceptance.
6. **Chain/import preparation inputs authorized:** prepare owner input
   manifests/checklists and synthetic/disposable rehearsals for real-source
   import and EAS/Celo scope. No real/private source data, live
   provider/chain write, mainnet action or production import is authorized.
   (The EAS/Celo testnet scope wording is historical; the owner confirmed
   Celo mainnet production scope on 28 Dec 2026 for scope recording/planning
   only — see [production scope](phase-9-eas-celo-production-scope.md).)
7. **Domain-by-domain retirement decisions:** prepare a per-domain closure
   matrix and owner decision packet; the owner records each domain decision
   individually (`proceed / repeat-evidence / defer / stop`). No blanket
   recommendation and no agent-recorded retirement or deletion.

## 2. Scope and non-goals

### In scope

- Phase 8 gap closure: baseline reconciliation, owner-confirmed slice
  contracts, focused implementation PRs, mapping-only dispositions and
  per-domain closure matrix.
- Reporting implementation authorized under decision 3, with separate scope
  packets for each bounded report/projection/consumer slice.
- Independent cryptographic-review preparation, owner key/cycles/recovery/
  custody decision packets and operational-readiness evidence.
- Real-source import and EAS/Celo preparation inputs and synthetic/
  disposable rehearsals (current EAS/Celo scope is confirmed Celo mainnet
  production planning only; see
  [production scope](phase-9-eas-celo-production-scope.md)).
- Exact-commit evidence and ledger refreshes for every merged PR.

### Non-goals / preserved boundaries

- No production deployment/acceptance, mainnet/live chain writes, live
  provider calls, real-source import/execution, controller transfer, legacy
  deletion or domain retirement.
- No invented field metadata, bounds, lifecycle transitions, currency/
  rounding rules, retention/TTL/legal-hold thresholds, RPO/RTO, secrets,
  credentials or production policy.
- No signed-in Orca browser acceptance or UI/consumer cutover while OD-02 is
  deferred.
- No arbitrary JSON/raw payloads, unbounded logs, binary media/R2 writes or
  external URL fetching.
- Preserve deny-by-default authorization, caller-derived identity, registered-
  agent denial, human review/separation, idempotency/replay/conflict, bounded
  paging, audit, cross-tenant denial paired with positive controls, append-only
  stable IDs and upgrade persistence.
- Every new field/record/method requires owner-confirmed contract, Candid/
  bindings sync, focused tests and measured core artifact budget within the
  current owner-approved **8192 KiB** cap (raised from 5120 KiB on 28 December
  2026; see [wasm-opt-packaging.md](wasm-opt-packaging.md)).

## 3. Slice and workstream queue

| Workstream | Scope | Required sequence |
|---|---|---|
| **Phase 8 baseline reconciliation** | Correct stale Phase 8/README baseline and record Phase 9/OD-04 decisions in tracking docs | One docs-only PR + ledger refresh; no code |
| **Inventory IH1b/IH2b/IH3b** | IH1b: remaining inventory cost/currency policy, workflow status, schema/source lineage, event-date/actor mapping. IH2b: harvest `loss_estimated_value`, `loss_unit` representation, source-raw disposition. IH3b: adjacent `055` organic certification tables record/interface or explicit disposition | Contract packet → owner confirmation → separate implementation PR(s) with tests/Candid/budget; no invented currency/unit/status semantics |
| **Traceability R1b/R2b/R6b** | R1b: remaining batch origin/GPS/origin-farm, metadata, update/source fields. R2b: custody received-date, temperature, GPS, actor name/type, sequence/source lineage. R6b: remaining custody/quality/certificate/provenance status lifecycles | Contract packet(s) → owner confirmation → separate implementation PRs; preserve R6 batch lifecycle and append-only event model; no invented status transitions |
| **True cost T1b** | Remaining ledger `updated_by`, source-system/source-id lineage, bounded metadata/source-raw disposition and observation-date period semantics; G2 route/role mapping-only disposition | Contract packet → owner confirmation → focused implementation PR; keep integer `UsdCents` invariants, no float/rounding change |
| **Workflows W1b/G4** | W1b optional outbox `source_table`/`source_id` lineage fields if confirmed; G4 role/consumer mapping-only disposition. W3/W4/W5/W6 remain explicitly deferred | Contract/mapping packet → owner confirmation → focused PR if selected; preserve bounded outbox/schedule state |
| **Reporting implementation (Forms, Metrics, Inventory, Traceability, True cost, Workflows)** | Owner authorized bounded reporting implementation for remaining domain gaps; scope concrete report/projection/reader/export/analytics slices per domain, preserving consent/public allowlist/capability gates | One reporting scope packet per domain/concern → owner confirmation → focused implementation PR(s); ledger refresh after each |
| **Crypto readiness** | Refresh `independent-review-preparation.md`/`phase-7-vetkeys-threat-model.md` to current source; prepare independent review packet; owner decision packet for production key, cycles, recovery principal/custodian, controller custody/ownership transfer and offline passphrase/KDF policy | Docs/prep PR(s); external cryptographer review required before confidential pilot data; no production key/cycles approval or private data ingestion claimed |
| **Operational readiness** | Refresh exact-head budgets/resource measurements; prepare monitoring/alert ownership, thresholds, on-call/incident, backup/restore rehearsal, canary/rollback and deployment-provenance owner input templates; keep no invented RPO/RTO/thresholds | Docs/prep PR(s) + owner-supplied inputs; no production deployment/acceptance or mainnet action |
| **Chain/import preparation** | Real-source import owner input manifest and refreshed synthetic rehearsal; EAS/Celo production scope record for confirmed Celo mainnet (existing contracts/resolver, ICP-native threshold-ECDSA path, schema/signer/RPC/finality/budgets/monitoring/rollback/security review) | Prep docs/scope recording only; historical testnet wording superseded 28 Dec 2026; owner supplies remaining inputs; no live writes/schema registration/deployment/import |
| **Domain closure matrix and pilot acceptance** | Per-domain gap/decision matrix; map PRD §21.4 Adelphi checklist to exact-head evidence; owner records domain-by-domain decisions and pilot acceptance | Docs/evidence PR + owner decision; no retirement/deletion by agent; browser/OD-02 remains deferred unless owner changes it |

## 4. Per-slice acceptance gates

- Owner-confirmed scope/contract recorded before implementation when adding
  fields/records/formulas/status semantics/reporting outputs.
- Append-only stable IDs, deny-by-default capability checks, caller-derived
  identity, registered-agent denial, separate creator/reviewer enforcement,
  independent human approval where applicable.
- Idempotency/replay/conflict, bounded paging, append-only audit, cross-tenant
  denial paired with positive controls and upgrade persistence covered by
  focused PocketIC tests.
- Candid source/generated TypeScript bindings synced; `check_icp_contract.py`
  passes; `cargo fmt --all --check`, Clippy `-D warnings`, relevant Rust/frontend
  tests and `scripts/check-tracked-secrets.sh` pass.
- Core artifact measured at exact head within the current owner-approved
  8192 KiB budget (raised from 5120 KiB on 28 December 2026); storage-layout
  and Candid changes kept in their own focused PRs as required.
- Reporting slices preserve explicit public allowlist/consent/summary gates,
  private/partner read protections, no private data release and no retention/
  legal-hold threshold or binary/R2 write unless separately owner-approved.
- Legacy assets remain under rollback checkpoint; no deletion, no domain
  retirement, no production/live claim.

## 5. Tracking and references

- [Phase 8 closure plan](phase-8-domain-closure-plan.md)
- [Owner decision packet](owner-decision-packet.md)
- [Exact-commit evidence ledger](cutover-and-ledger.md)
- [Independent-review preparation](independent-review-preparation.md),
  [vetKeys threat model](phase-7-vetkeys-threat-model.md),
  [vetKeys evaluation](vetkeys-evaluation.md)
- [Cycle operations](cycle-operations.md),
  [controller recovery](controller-recovery.md),
  [production readiness evidence](production-readiness-evidence.md),
  [Phase 7 canary/recovery](phase-7-canary-recovery.md)
- [Candidate import](candidate-import.md),
  [chain operations](chain-operations.md)
- [Phase 9 readiness inputs](phase-9-readiness-inputs.md),
  [owner decision forms](phase-9-owner-decision-forms.md),
  [synthetic import rehearsal](phase-9-synthetic-import-rehearsal.md),
  [owner input manifest](phase-9-owner-input-manifest.md),
  [Adelphi acceptance matrix](phase-9-adelphi-acceptance-matrix.md)
- Domain retirement evidence under [retirement/](retirement/)
