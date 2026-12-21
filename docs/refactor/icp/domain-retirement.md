# Phase 6 domain retirement and production-rollout package

**Status:** PR15 package. **No production deployment, mainnet, physical
device, external provider, live import, legacy retirement, owner sign-off, or
production acceptance is claimed.** This is the evidence + authorization
package that precedes any such action. `kokonut-adelphi` remains canonical.
The owner-approved next tranche is recorded in
[domain-retirement-plan.md](domain-retirement-plan.md).

## What this package is not

- Not authority to deploy. `deploy/scripts/deploy-production.sh` requires
  `DEPLOY_CONFIRM=yes` and owner-controlled secrets + network + cycles; no
  agent may supply it.
- Not mainnet acceptance. Phase 4 Celo/EAS evidence is test-scoped; no Celo
  mainnet writes are authorized.
- Not proof the legacy PostgreSQL/Coolify candidate is retired. The candidate
  remains governed by `docs/refactor/current-state-and-implementation.md`.
- Not proof all read paths are migrated. Every consumer + reporting + export
  + API + scheduled job + agent + MCP + doc must be reviewed per domain.

## Authority boundaries

| Action | Required authority | Agent may |
|---|---|---|
| Approve import | Independent human with source + mapping + dry-run evidence | prepare dry-run + reconcile; never approve |
| Start legacy retirement | Owner after parity + consumer migration + rollback evidence | produce checklist + telemetry only |
| Production deploy | Owner `DEPLOY_CONFIRM=yes`, secrets, cycles, backup checkpoint, independent security review | prepare package; never deploy |
| Mainnet/live chain | Separate owner-approved chain release + signer + RPC + contract verification | no mainnet writes |
| Legacy rollback | Owner-approved rollback window + snapshot + consumer redirect | document + rehearse locally |
| Publish public projection | Existing verified + consent + summary + lifecycle | no agent verify/publish |

## Per-domain retirement gate

A domain is not retired until **all** rows have evidence at an exact commit:

| Domain | Parity evidence required | Retirement gate |
|---|---|---|
| Farm operations | field, lifecycle, permission, evidence, replay, paging, audit, cross-tenant, source lineage, reporting/export | no authoritative legacy writes + consumer cutover + rollback |
| Inventory + harvest | conservation, units, reservation, no negative, loss, reconciliation, allocation, harvest provenance | same |
| Traceability | batch, custody, quality, certificate, shipment, provenance, no private leakage | same |
| Metrics | formula registry, units, scale, rounding, source + period + evidence, digest, independent verify + reject + rework + parity fixtures + public consent | same |
| True cost + controls | ledger, cost + revenue + allocation + budget + capital flow + reserve + reconciliation + human approval, no credit | same |
| 8 Forms of Capital | canonical names/order source, valuation evidence, capacity + diversion + capture-risk, no credit/rewards | same |
| Governance + strategy | circles, roles, assignments, authority, tensions, proposals, objections, reviews, decisions, Delphi + strategy advisory, human gates | same |
| Analytics + reporting | projections, public summary + consent, snapshots, export manifests, rebuild + reconciliation, stale/missing, partner reports | same |
| Workflows + providers | durable schedules/outbox, leases, retry, dead-letter, replay, idempotency, reconciliation, typed provider adapters, human disposition | same |
| Supervised agents | registry, delegation subset + expiry + revocation + self-grant denial + task + action + human review | same |

### Evidence required per gate

- Exact commit SHA + exact CI run IDs + exact security run + independent
  review. No run IDs repointed.
- Functional parity + field + lifecycle + permission + reporting + export +
  data migration + source version + source checksum + record counts +
  duplicate/conflict/reject counts + replay + rollback + reconciliation.
- `check_icp_contract`, generated bindings reproducibility, raw + manifest
  `ic-wasm shrink`, **5120 KiB budget (owner-raised 21 Dec 2026; prior 4096 KiB)**, PocketIC + upgrade +
  replay + recovery + cross-tenant + paging + isolation + audit + secret scans.
- `docs/refactor/icp/phase-6-budgets.md` values are **measurements**, not
  production thresholds; owner must approve capacity limits separately.
- `docs/refactor/agents-domain-rules-reference.md` + AGENTS.md domain rules
  + `kokonut-adelphi` + no Kisumu + no FastAPI + no arbitrary external.
- Public consent + non-empty public summary + verified/published + evidence
  maturity; private source not inferred; private evidence not public.
- No agent verify/publish/attest/approve/spend/elevate/widen/renew; no
  self-approval; no autonomous action.

## Backup, recovery, monitoring, rollback

### Backup before any authority change

- Owner identifies canonical state: ICP stable memory snapshot + canister
  module hash + Candid + frontend asset hashes + PostgreSQL/Coolify candidate
  backup checkpoint + source version + migration ledger + seed version +
  schema checksum + outbox + exports + secret recovery references.
- `deploy/scripts/deploy-production.sh` documents a backup checkpoint. It is
  **not executed by this package.** Its output + checksum + restore location
  must be recorded without printing secrets.
- `scripts/ci-icp-pocket-ic.sh` + upgrade persistence + replay + `post_upgrade`
  recovery test evidence is local disposable evidence, not production backup.
- Phase 7 adds a real PocketIC snapshot/restore rehearsal and an owner-gated
  canary/incident runbook in
  [phase-7-canary-recovery.md](phase-7-canary-recovery.md). It remains local
  disposable evidence, not production backup or owner acceptance.

### Recovery rehearsal requirements (owner-run)

1. Restore into an isolated environment with distinct network + canister IDs +
   no client traffic.
2. Verify module/Wasm hash, stable-memory record counts, source checksums,
   audit-event count, idempotency receipts, outbox/dead-letter state,
   delegations/revocations, metric values + verification, true-cost ledger,
   forms records, and projection/snapshot/export manifests.
3. Replay a bounded sample; no duplicate effects; idempotency conflicts for
   changed input; no provider/network effects; no agent actions.
4. Frontend reads only allowlisted projections; no private evidence leakage.
5. Record RPO/RTO as **observed rehearsal facts**; no invented numeric target.

### Monitoring + canary signals

- Canister traps, cycles, stable pages, instruction counts, memory growth,
  query latency + instruction counts, upgrade failures, timer recovery,
  outbox lease age, retry/dead-letter growth, replay conflicts, idempotency
  conflicts, cross-tenant denials, agent denials, audit append rate, public
  projection consent failures, import reconciliation counts.
- Canary must use a synthetic, owner-authorized identity/location with no
  real-user private data. No production canary is claimed.
- Abort triggers: unexpected trap, digest mismatch, cross-tenant read,
  duplicate effect, missing audit, public/private leak, unhandled provider
  attempt, rejected/rollback mismatch, unexplained cycle burn. Stop + follow
  owner rollback runbook.

### Rollback runbook outline

1. Owner stops writes/cutover traffic via approved route/identity controls.
2. Preserve current state + logs + receipts before any reversal.
3. Restore prior module + stable snapshot if required, or redirect clients to
   legacy candidate at the owner-selected checkpoint.
4. Reconcile in-flight intents + outbox/dead letters + imports + provider
   operations + chain reads before re-enabling writes.
5. Verify no duplicate effects + no private/public leak + no legacy/
   ICP divergence + independent human review of reconciliation.
6. Record actual cause, data delta, owner decision, and follow-up PR; do not
   claim rollback success without owner verification.

## Release provenance package

- Branch + commit + PR + exact run IDs + `main`/`develop` protected merge +
  squash + linear history + `make clean-branches-apply`.
- `Cargo.lock`, `package-lock.json`, toolchain versions, `icp` version,
  `ic-wasm`, `POCKET_IC_VERSION`, `cand.id`/Candid + generated bindings,
  `canister.yaml` recipe + shrink setting, artifact hash, `check_icp_contract`
  count, raw + shrunk sizes.
- SBOM / dependency audit evidence as produced by CI; `cargo audit`;
  `npm audit` policy; `check-tracked-secrets`; gitleaks; CodeQL/Semgrep where
  applicable; no secret material.
- Independent review of architecture + authorization + privacy + migration +
  recovery + release. Review-finding disposition recorded; no self-approval.

## Required owner sign-off checklist

- [ ] Canonical source + source version + checksum + record count per domain.
- [ ] Mapping + dry-run + reject/conflict + reconciliation + source lineage.
- [ ] Functional + permission + evidence + reporting + export parity.
- [ ] No legacy writer/consumer remains for retired domain.
- [ ] Approved rollback + snapshot + restore rehearsal + actual observed RPO/RTO.
- [ ] Monitoring + canary + abort + incident owner + communication.
- [ ] Production identity + cycles + controller + backup + recovery keys + secrets.
- [ ] Mainnet/live-chain separately authorized; signer/RPC/contracts verified.
- [ ] Independent security + domain + operational review complete.
- [ ] Public claims verified; consent + evidence maturity.
- [ ] `DEPLOY_CONFIRM=yes` supplied by owner at actual deployment time.
- [ ] Production acceptance explicitly recorded by owner, separate from tests.

## Remaining PR sequence after this package

No agent-authorized production rollout PR exists. The source-integration status
is:

| Domain/capability | Source state at Phase 7 Completion |
|---|---|
| Farm activity, inventory, harvest, traceability | Integrated in core + `/ops/farm-operations`; parity/consumer inventory remains |
| True cost + controls | Integrated in core + `/ops/true-cost` typed ledger/statement/controls workflow; browser acceptance remains |
| 8 Forms of Capital | Core delegation + `kokonut_forms` records/lifecycle/reporting/export + `/ops/forms`; browser acceptance remains |
| Geospatial polygons | Integrated in core stable ID 56 + `/ops/geospatial` typed workflow; browser acceptance remains |
| Governance strategy/Delphi | Pure kernel + `kokonut_strategy` records/lifecycle/audit + typed deliberation/recommendation/objective routes; browser acceptance remains |
| Analytics projections/reporting | Pure kernel + `kokonut_analytics` projections/snapshots/exports/reconciliation + typed `/ops/analytics` route; browser acceptance remains |
| Provider adapters | Pure typed/sandbox adapters + separate `kokonut_provider` configs/requests/deterministic receipts/disposition canister | Core delegation, deterministic sandbox only, client-mediated outbox reconciliation | live provider is owner-gated; browser pass |
| Candidate import | Pure dry-run + in-memory execution + `kokonut_import` plan/approval/client-receipt apply/rollback records + typed `/ops/import` route; browser and source adapter remain |
| Evidence blob/field/edge protocols | `kokonut_field` device/consent/offline sync + evidence manifests/provider allowlists + edge receipts + typed `/field/protocol` queue; browser acceptance remains |
| Controller recovery records | Pure records + `kokonut_ops` controller policies, break-glass, ownership-transfer records + typed `/ops/recovery` route; browser/owner procedure remains |
| Chain operations | Pure read-first records + `kokonut_ops` chain configs/receipts/reorgs; client reconciliation with Phase 4 core state remains |

The next work is:

1. Complete the remaining source integrations in
   [phase-7-completion-plan.md](phase-7-completion-plan.md), including the
   per-integration storage, authorization, Candid, replay, paging, audit,
   upgrade, frontend, and budget evidence.
2. Run owner-selected legacy parity + dry-run + consumer inventory per domain.
3. Owner authorizes each domain retirement + production stage separately.
4. Only then execute and observe backup/recovery/canary/rollback/production
   acceptance.

This package does not authorize or complete any item above.
