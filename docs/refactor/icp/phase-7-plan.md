# Phase 7 plan — Production pilot acceptance and ecosystem integration

**Status:** **proposed, not authorized by the PRD.** The ICP-native PRD defines
Phases 0–6; Phase 7 is a new owner decision. This document is a planning
proposal grounded in requirements the PRD leaves after Phase 6. **No
implementation, production deployment, mainnet, legacy retirement, owner
sign-off, or production acceptance is claimed.**

**Completion sequence:** the remaining source integrations and the
acceptance-readiness tranche are proposed in
[phase-7-completion-plan.md](phase-7-completion-plan.md).

**Recommended outcome:** an owner-accepted Adelphi production pilot, with
measured operational controls, encrypted evidence, edge/client integration,
reproducible migration + rollback, and a defensible path to split canisters
only when benchmarks require it.

**Prerequisite:** Phase 6 domain expansion and canister integration must be
complete enough for the selected pilot domains; the pure kernels merged in
Phase 6 do not by themselves prove production acceptance.

---

## 1. Why Phase 7 is needed

PRD §22 ends at Phase 6. Sections 4–30 nevertheless require outcomes that are
not completed by domain kernels or docs:

- §11 privacy, encryption, vetKeys, multi-device recovery.
- §12 evidence + MRV content storage.
- §13.4 AI inference constraints.
- §15 chain interoperability and attestation lifecycle.
- §16 farm-edge and external integrations.
- §17 functional requirements for evidence, offline, workflows, agents.
- §18 resource, cycle + scalability constraints.
- §19 security, controller custody, AI/agent safety.
- §20 domain migration, no permanent dual-write, retirement gates.
- §21 Adelphi vertical slice acceptance.
- §24 test layers + fixtures.
- §25 observability + recovery + cycles/storage.
- §26 CI/CD environments + deployments.
- §29 definition of done, including **owner explicitly accepts the pilot**.

Phase 7 is the owner-gated bridge from **domain implementation** to **accepted
pilot operations** and the integrations the first release must prove.

## 2. Proposed outcome + non-goals

### Outcome

An owner-accepted, observable, recoverable Adelphi pilot on ICP, with:

- approved, reconciled domain data and no permanent dual-write;
- encrypted evidence/client + device integration with consent + dedupe;
- measured cycle/storage/instruction budgets + alert thresholds;
- tested controller, recovery, backup, restore, rollback, incident flows;
- explicit canister split decisions based on measured boundaries;
- owner-authorized production canary + acceptance + legacy retirement;
- live provider/chain operations only through separately approved adapters;
- reproducible release provenance + independent security + domain +
  operational review.

### Explicit non-goals unless separately approved

- New token or token governance; new financial incentive.
- Autonomous agent verification, publication, governance approval, spending,
  treasury execution, or self-elevation.
- Continuous MQTT/WebSocket inside canisters; persistent device brokers.
- Raw satellite imagery, video, raster, or high-volume sensor streams in
  canister stable memory.
- Unbounded ML/geospatial/external compute in one message.
- One canister per user/farm/organization.
- Permanent dual-write or hidden source-of-truth ambiguity.
- Live Celo/Gnosis writes without separate owner authorization + signer +
  RPC + contract verification + monitoring.
- Arbitrary provider URLs/tools/code/credentials.
- Production acceptance by an agent, or by a successful deploy alone.

## 3. Prerequisites from Phase 6

Phase 7 must not paper over unfinished Phase 6 work. For each selected domain:

1. Kernel + canister + Candid + generated TypeScript bindings + tests.
2. Stable IDs + versioned migrations + upgrade/replay/recovery tests.
3. Authorization + cross-tenant + denial + positive control + revocation +
   expiry + subset + evidence + independent review.
4. Source formula/unit/scale/rounding + parity fixtures + owner-approved
   scope.
5. Bounded approved import + dry-run + source checksum + reconciliation +
   rollback + source lineage.
6. Frontend workflow + Orca/browser render + accessibility + operational UX.
7. Per-domain parity + reporting + export + no legacy writer/consumer.
8. Budgets, failure modes, provider/adapter reconciliation + human disposition.
9. Owner sign-off on `docs/refactor/icp/domain-retirement.md` gates.

Pure kernels are not equivalent to canister acceptance. Production acceptance
is a separate owner action.

## 4. Workstreams and candidate PR sequence

| Order | Branch / concern | Scope + evidence | Depends |
|---|---|---|---|
| 0 | `docs/icp-phase-7-plan` — this plan + owner decisions + selected pilot scope + exact prerequisites | PR count, scope cuts, pilot domains, provider/chain/client choices, budget owners, reviewers, production gate | Phase 6 PR15 |
| 1 | `feat/icp-vetkeys-threat-model` — ADR-ICP-005 + privacy/evidence threat model + key lifecycle | Threat model, key release, rotation, recovery, multi-device, tests; no production secrets | 0 |
| 2 | `feat/icp-evidence-blob-storage` — ADR-ICP-006 + content-addressed/encrypted evidence storage adapter | Storage class, hashing, encryption, bounded chunking, recovery, no arbitrary external bucket, tests | 1 |
| 3 | `feat/icp-field-client-protocol` — Field Collector + Delphi client contracts | Device identity, invitation, consent, offline queue, deterministic dedupe, sync receipts, replay; no media/binary unless approved | 0 |
| 4 | `feat/icp-edge-ingestion` — narrow edge protocol + provider adapter | Authenticated device payloads, schema validation, stable IDs, idempotent receipts, no persistent MQTT/WebSocket, bounded; no arbitrary provider | 3 |
| 5 | `feat/icp-canister-boundary-measurements` — ADR-ICP-004 + measured split proposal | Instruction/storage/cross-canister risk/ownership analysis; no split unless accepted; no invented thresholds | 2–4 + Phase 6 budgets |
| 6 | `feat/icp-cycle-operations` — cycles/storage budgets + alerts + top-up authority | Measured workload model; low-water thresholds based on observed variance; controller/top-up separation; no production top-up | 0 + 5 |
| 7 | `feat/icp-controller-recovery` — controller custody + recovery + break-glass | Controller policy, recovery keys, multi-device, restore rehearsal, no destructive reinstall, owner approval | 1 |
| 8 | `feat/icp-live-provider-adapters` — owner-selected provider(s) | Concrete provider, allowlisted endpoint, secrets refs, typed operations, request/response bounds, reconciliation + human; sandbox/test first; no arbitrary URL | 0 + Phase 6 providers |
| 9 | `feat/icp-geospatial-canister` — geospatial canister integration + parity | Fixed-point geometry, storage, Candid, bounds, parity fixtures, no unbounded GIS; no registry geometry until accepted | 0 + Phase 6 geo |
| 10 | `feat/icp-chain-operations` — Celo/EAS + EVM operational readiness | RPC/finality/signer/config, read-only first, testnet/canary, chain labels + tx evidence, no arbitrary contract calls; owner gate for writes | 0 + 6 |
| 11 | `feat/icp-approved-import-execution` — bounded approved candidate import per selected domain | Approval, dry-run, checksum, mapping, replay, conflict, rollback, reconciliation, source lineage, no dual-write | Phase 6 import + domain parity |
| 12 | `chore/icp-phase-7-budgets` — production-like cycle/storage/query/instruction + client/edge budgets | Cold/warm, pagination, evidence, workflows, timers, HTTPS outcalls, chain reads/signing, restore; distributions + variance; no invented SLA | 1–11 |
| 13 | `chore/icp-phase-7-canary-recovery` — owner-authorized canary + restore + incident rehearsal | Canary identity, abort triggers, backup checkpoint, restore, RPO/RTO observed facts, rollback, independent review | 6–12 |
| 14 | `chore/icp-phase-7-acceptance` — owner acceptance + per-domain retirement decision | Per-domain parity + no legacy writer/consumer + user workflow acceptance + security + operations + owner sign-off | 13 |

**Folding.** Items 1–4 can stop at a security/privacy increment. Provider,
geo, chain, canister split, and production remain optional until selected.
No agent executes 13–14 without the owner.

## 5. Acceptance criteria

### Security + privacy + evidence

- Threat model + vetKeys decision + key lifecycle + rotation + recovery +
  multi-device tests + independent review.
- Evidence content hashes + encryption + access + consent + retention +
  deletion/export policy + no private leakage + no binary media unless
  separately approved.
- Unknown routes protected; no arbitrary URL/provider; no secrets; no
  uncontrolled decryption; no private evidence on-chain.

### Client + edge

- Field/Delphi invitation, device identity, consent, offline queue,
  deterministic dedupe + replay + reconciliation + bounded sync receipts.
- No duplicate records on offline resubmission; no permanent MQTT/WebSocket;
  no arbitrary device command; no hidden network access.

### Operational + resource

- Measured cycle + storage + instruction + query + workflow + provider +
  chain costs with distributions + variance; owner-approved alert thresholds.
- Controller + recovery + upgrade + rollback + backup/restore + incident +
  monitoring + audit + provenance + independent review.
- Canister split only with accepted ADR-ICP-004 evidence. No split for
  cosmetic reasons.

### Chain + provider + geo

- Explicit owner authorization + tested adapter + reconciliation + human
  disposition + no arbitrary contracts/URLs/credentials + no assumed finality.
- Celo/EAS + Gnosis claims verified against live config/state; live writes
  separately approved. Geospatial deterministic parity + bounds + no unbounded
  GIS.

### Migration + retirement + acceptance

- No permanent dual-write; approved bounded import + source checksum +
  mapping + replay + conflict + rollback + reconciliation + source lineage.
- Per-domain functional parity + permission + evidence + reporting + export +
  user workflow acceptance + no legacy writer/consumer.
- Production canary + backup + recovery + monitoring + independent review +
  owner acceptance. **No production acceptance by an agent.**

## 6. Owner decisions required before implementation

- Whether Phase 7 exists and its selected scope cuts.
- Which Phase 6 kernels must be canister-integrated before pilot.
- Pilot domains + exact Adelphi dataset + source exports + source windows.
- Production topology + controller + cycles + recovery + status/incident
  owner + top-up authority + thresholds.
- VetKeys/evidence storage class + encryption/recovery + retention + media
  types + residency/jurisdiction + legal holds.
- Field/Delphi client scope + device identity + consent + offline + media.
- Provider(s), endpoints, credentials store, sandbox, reconciliation, human
  disposition + external-effect approval.
- Chain target, RPC, signer, contracts, finality, read/write scope + live
  authorization.
- Canister split criteria + benchmark evidence + acceptable cross-canister
  workflows.
- Backup/restore + RPO/RTO + canary + rollback + monitoring + independent
  reviewers.
- Legacy retirement order + no-dual-write date + fallback + owner sign-off.
- Production acceptance definition + explicit owner acceptance record.

## 7. What would show the phase is being done faithfully

- A production canary exists, so production is declared complete.
- A pure kernel exists, so a domain is called integrated.
- A dataset imports, so parity/retirement is claimed.
- A deploy succeeds, so owner acceptance is assumed.
- A provider config exists, so live external effects are assumed.
- A chain read succeeds, so live chain writes are authorized.
- An agent approves/executes/spends/verifies/publishes.
- Numeric SLA/RPO/RTO/cycle budgets are invented without measurements.
- A canister split happens without ADR-ICP-004 + benchmark evidence.
- Private evidence, secrets, credentials, no-consent data, or arbitrary URLs
  leak.
- Legacy writes continue after retirement is claimed.
- `kokonut-adelphi` is replaced or Kisumu is restored.

## 8. Relation to Phase 6 budgets + evidence

`docs/refactor/icp/phase-6-budgets.md` records disposable PocketIC
instruction + stable page + cycle measurements. Phase 7 must add
production-like distributions, storage growth, query/instruction, client/edge,
provider, chain, backup/restore, and operational variance. Those measurements
set owner-approved thresholds; they are not retroactively a Phase 6 SLA.
