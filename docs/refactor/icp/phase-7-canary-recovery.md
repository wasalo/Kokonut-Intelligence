# Phase 7 canary, restore, and incident rehearsal

**Status:** PR13 owner-gated runbook + disposable PocketIC rehearsal. **No
production canary, production restore, live import, provider/chain write,
controller transfer, legacy retirement, owner acceptance, or production
acceptance is claimed or authorized.** `kokonut-adelphi` remains canonical.

This package implements the technical rehearsal portion of Phase 7 item 13
from [phase-7-plan.md](phase-7-plan.md). The production canary and any real
restore/rollback are separate owner-run operations.

## Evidence scope

| Evidence | Scope |
|---|---|
| `rust/canisters/kokonut-core/tests/recovery_rehearsal.rs` | Real `kokonut_core` Wasm on a disposable application subnet; registry, audit, idempotency, geospatial, restore, replay, conflict, upgrade |
| `snapshot_restores_stable_state_replay_conflict_and_upgrade` | Controller-only snapshot create/list/load; stopped-canister checkpoint; post-snapshot writes; selected record/audit rollback; replay/conflict; no duplicate effects; upgrade; counter/slug/receipt/membership and discarded-branch reconciliation; fresh-write positive control |
| Local focused run | `bash scripts/ci-icp-pocket-ic.sh snapshot_restores -- --nocapture`; raw Wasm built, manifest-equivalent shrunk artifact tested; **1 passed** |
| Local full run | `bash scripts/ci-icp-pocket-ic.sh`; exit **0**, **384 passed, 0 failed, 5 ignored** across 57 test binaries |
| CI + Security | Exact run IDs recorded on the PR after the final head; no run ID is repointed to another commit |

### Observed local facts, not an SLA

Base `165c35726ef063f8f09c9689369c99d0a9c5ea72` plus this PR's working tree.

- `KOKONUT_CORE_WASM` resolved to
  `target/wasm32-unknown-unknown/release/kokonut_core_shrunk.wasm`.
- Raw Wasm **4341.3 KiB**; manifest-equivalent shrink **4005.4 KiB**;
  **4096 KiB budget unchanged**; headroom **90.6 KiB**.
- Contract check **181 service methods**.
- Snapshot total size reported by PocketIC: **110,401,049 bytes**.
- Local timer from before `stop_canister` through `load_canister_snapshot` and
  the final `start_canister`: **44 ms** in the focused run.
- Pre-snapshot audit page: **4 entries**; restored audit page compared equal,
  including after replay and upgrade.
- Focused test duration reported by Cargo: **8.72 s**.

The timer is one local observation, not an RPO/RTO target, capacity claim, or
production latency claim. Snapshot size includes this test environment's
stable-memory allocation and is not a backup-size estimate for production.

## What the rehearsal proves

1. Install the real Wasm with a controller distinct from the owner and an
   unrelated principal.
2. Create profile, organization, location, geospatial polygon, idempotency
   receipts, and audit history.
3. Stop the canister. A non-controller snapshot create/list attempt is rejected.
   The controller takes and lists one snapshot, then restarts the canister.
4. Create a second organization, location, polygon, and additional audit
   entries. These writes are visible before restore.
5. Stop. A non-controller load attempt is rejected. The controller loads the
   snapshot and restarts. Verify:
   - pre-snapshot organization, location, polygon, and audit still exist;
   - every post-snapshot record is `NotFound`;
   - organization and polygon list contents are exactly the pre-snapshot
     entries;
   - the owner audit page is exactly the pre-snapshot page.
6. Replay the original organization and polygon requests. Verify the original
   results, no duplicate records, no duplicate audit events, and
   `IdempotencyConflict` for the polygon key with a changed payload.
7. Upgrade the restored canister with the same real Wasm. Verify records,
   receipts, and audit state again.
8. Reuse the discarded location key + slug, polygon key + idempotency key, and
   organization idempotency key. Verify they create new records rather than
   returning phantom receipts, and that:
   - the post-recovery location and organization IDs equal the discarded branch
     IDs;
   - owner and non-owner memberships are absent after restore and the discarded
     membership key can be granted again without a stale grant surviving;
   - the pre-snapshot slug remains reserved and pre-snapshot records are not
     overwritten;
   - audit sequence numbers 4, 5, and 6 are reused with different effects, and
     sequence 7 re-creates the same member grant.
9. Replay the pre-snapshot keys after those writes; verify no duplicate audit
   event or record.

## What the rehearsal does not prove

- One canister snapshot is not an atomic backup across canisters, PostgreSQL,
  object storage, provider state, chains, DNS, frontend assets, secrets, or
  off-chain source exports.
- It does not prove production subnet disaster recovery, snapshot export or
  retention, backup encryption/key recovery, cross-region restore, corruption
  detection, or owner-controlled off-site custody.
- It does not prove every domain/kernel is canister-integrated. The test covers
  the selected stable records named above only.
- It does not prove production RPO/RTO, throughput, steady-state capacity,
  monitoring coverage, incident communications, or user acceptance.
- It has no physical device, real-user private data, live provider call, live
  chain write, external network effect, or production controller change.
- Restore rolls back organization/location ID counters and the audit sequence
  counter together with records, memberships, slug indexes, and receipts. The
  test observes post-recovery organization/location IDs and audit sequences
  4/5/6 being reused from the discarded branch with different effects, while
  sequence 7 re-creates the same member grant. An external reference to a
  discarded ID or audit sequence could therefore resolve to a different record
  after restore. Production writes must stay
  blocked until the owner preserves the discarded branch and reconciles those
  externally visible IDs/sequences (including preventing or explicitly
  accepting the reuse). The test does not perform that external reconciliation.
- The checks cover selected counters, slugs, receipts, memberships, records,
  and owner-audit pages. They do not prove every stable map or domain is
  restored correctly.

## Owner-gated production canary package

Before a canary, the owner must record all of the following at the exact release
commit. Anything not supplied stays a blocker; the agent must not invent it.

- [ ] Selected pilot domains and synthetic canary identity/location; no real-user
      private data, no-consent data, or private evidence.
- [ ] Exact commit, PR, CI/Security runs, independent architecture/security/
      domain/operational reviews, raw + shrunk Wasm hashes, module hash,
      Candid/bindings hashes, frontend asset hashes, `icp`/`ic-wasm` versions,
      and `shrink: true` artifact.
- [ ] Canonical source, source version/window/checksum, record counts, mapping,
      dry-run, reject/conflict counts, reconciliation, and rollback evidence.
- [ ] Controller custody, recovery keys/references, cycles/top-up authority,
      backup checkpoint, restore destination, monitoring/status owner,
      incident owner, communications path, and owner-approved rollback window.
- [ ] Separate owner authorization for any provider write, chain write,
      mainnet operation, controller transfer, production deploy, or legacy
      cutover. `DEPLOY_CONFIRM=yes` is supplied only by the owner at the actual
      deployment.
- [ ] Production RPO/RTO and alert thresholds approved from production-like
      observations; local measurements in this document are not thresholds.

### Canary procedure

1. Owner authorizes the exact synthetic canary and release commit.
2. Preserve the pre-canary checkpoint: ICP snapshot/module/source/migration
   ledger/outbox/exports and the legacy candidate checkpoint named in
   [domain-retirement.md](domain-retirement.md), without printing secrets.
3. Deploy/route only the approved synthetic canary identity through the
   approved owner-controlled path. No agent supplies production confirmation.
4. Observe the signals below and record exact timestamps, counts, hashes, and
   receipts. A successful deploy alone is not acceptance.
5. Independent human reviewers verify canary behavior, reconciliation, privacy,
   and rollback readiness. The owner decides whether to continue, abort, or
   accept a later per-domain gate.

### Abort triggers

Stop the canary and start the owner rollback runbook for any of:

- unexpected trap or upgrade/snapshot failure;
- module/artifact/digest/source checksum mismatch;
- cross-tenant or private/public data exposure;
- duplicate effect or unexplained audit/idempotency discrepancy;
- missing audit or reconciliation mismatch;
- unapproved provider/network/chain attempt;
- rejected/rollback mismatch;
- unexplained cycle burn, memory growth, timer/outbox/dead-letter growth, or
  replay-conflict increase.

## Restore and incident runbook outline

### Restore rehearsal (owner-run for a real environment)

1. Restore into an isolated environment with distinct network/canister IDs and
   no client traffic. Never destructively reinstall the canonical canister.
2. Verify module/Wasm hash, stable-memory record counts and ID allocation
   high-water marks, source checksums, audit count/high-water sequence,
   idempotency receipts, outbox/dead-letter state, delegations/revocations,
   metrics and verification state, true-cost ledger, forms records, and
   projection/snapshot/export manifests relevant to the selected domains.
3. Replay a bounded sample; require no duplicate effects, idempotency conflicts
   for changed input, no provider/network effects, and no agent actions.
4. Check frontend reads only allowlisted projections and no private evidence is
   exposed.
5. Before writes resume, preserve the discarded branch's externally visible
   organization/location IDs, audit sequences, idempotency references, and
   counters. Reconcile them so an old reference cannot silently resolve to a
   different record; prevent the reuse or record explicit owner acceptance.
   No generic counter-advance operation is claimed by this package.
6. Record actual RPO/RTO, duration, counts, failures, and independent review as
   observed facts. Do not claim production recovery from the PocketIC test.

### Rollback after an aborted canary

1. Owner stops writes/cutover traffic using the approved route/identity
   controls. Preserve current state, logs, and receipts before reversal.
2. Restore the prior module/stable checkpoint if required, or redirect clients
   to the legacy candidate at the owner-selected checkpoint. Do not dual-write
   permanently. Preserve the discarded branch and its externally visible
   IDs/audit sequences before any new write.
3. Reconcile in-flight intents, imports, outbox/dead letters, provider
   operations, and chain reads before re-enabling writes. Keep writes blocked
   until discarded IDs/audit sequences are reconciled; an old reference must
   not resolve to a different post-recovery record.
4. Verify no duplicate effects, no private/public leak, and no unexplained
   ICP/legacy divergence. Independent humans review the reconciliation.
5. Record cause, data delta, actual RPO/RTO, decisions, and follow-up PR. Only
   the owner declares rollback success.

### Incident handling

- The owner/incident owner declares and closes the incident and controls
  communications. A scribe preserves timeline, exact evidence, and decisions.
- Agents may gather read-only evidence and prepare fixes or reconciliation
  drafts. They may not approve, publish, attest, verify, spend, self-grant,
  elevate, transfer controllers, or execute external effects.
- Preserve the failed state before restore. Do not delete evidence, rotate
  unilaterally, or hide a failed rehearsal.
- Security/privacy incidents follow the repository security process and the
  applicable owner/legal/privacy decision path. No legal conclusion or
  retention period is invented here.

## Required owner record after a real rehearsal

- [ ] Exact environment, network, canister IDs, commit, module/Wasm hashes,
      snapshot IDs, source versions/checksums, and backup references.
- [ ] Start/end timestamps and observed RPO/RTO; state/record/audit/receipt
      counts before and after; reconciliation and replay results.
- [ ] Abort/incident timeline, logs, decisions, communications, and disposition
      of any discarded branch, including externally visible IDs, audit
      sequences, counters, and idempotency references.
- [ ] Independent security + domain + operational review and finding closure.
- [ ] Owner decision: stop, repeat rehearsal, proceed to the next canary step,
      or proceed to the separate per-domain acceptance gate. **No agent may
      record production acceptance.**

## Links

- [Phase 7 plan](phase-7-plan.md)
- [Phase 7 budgets](phase-7-budgets.md)
- [Domain retirement + production rollout package](domain-retirement.md)
- [Candidate import execution](candidate-import.md)
- [Controller custody and recovery records](controller-recovery.md)
- [Production readiness evidence and independent review packets](production-readiness-evidence.md)