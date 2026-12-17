# Cycle and resource operations (Phase 7 PR6)

**Status:** resource-budget/alert evaluation and top-up policy/request records
are integrated into the separate `kokonut_ops` canister + PocketIC tests.
`kokonut_core` no longer exposes ops methods; its stable ID **57** remains
reserved. **No automatic top-up, cycles transfer, controller action,
production thresholds, production acceptance, or live monitoring.**

## Model

- `ResourceBudget` `budget_id`, resource (`Cycles`, `StablePages`,
  `Instructions`, `StorageBytes`), `warning_basis_points`, `limit`, source +
  version. **Thresholds + limits are inputs**; no default values.
- `ResourceAlert` computed `Ok`, `Warning`, `Critical` with usage, limit,
  warning threshold, source + version. No alert delivery.
- `WorkloadSample` source + operations/cycles/instructions/stable-page
  delta/duration. Derives per-operation averages using integer division;
  **not an SLA**.
- `TopUpPolicy` allowlisted canisters + min/max amount + cooldown. Unknown
  canister, amount, cooldown denied.
- `TopUpRequest` `Requested → Approved/Rejected`; requester cannot approve
  or reject own; idempotency key. **No execution, transfer, or canister
  control.** Approval is only a record.

## Resource-budget canister integration

Resource budgets now live in the extracted `kokonut_ops` canister. The owner
approved this boundary after the Forms delegation prototype measured
**4105.7 KiB** in core, over the unchanged **4096 KiB** budget. Extraction
frees core headroom for identity/delegation while keeping the ops surface
small and independently upgradeable.

- `kokonut_ops` stable IDs: **0** budgets, **1** idempotency receipts, **2**
  audit events, **3** audit counter, **4** top-up policies, **5** top-up
  requests, **6** controller policies, **7** break-glass requests, **8**
  ownership-transfer records. Core stable ID **57** is reserved and must never
  be reused.
- `ops_configure_resource_budget(budget, idempotency_key)` creates one
  immutable budget. Exact replay returns the original; changed input with the
  same key is `IdempotencyConflict`; the same id with another key is
  `AlreadyExists`.
- `ops_list_resource_budgets(after_budget_id, limit)` is the bounded
  controller-only read. The cursor is the last returned `budget_id`; pass it
  as `after_budget_id` for the next page. The response is a vector rather than
  a page record.
- `ops_evaluate_resource_budget(budget_id, usage)` evaluates caller-supplied
  usage against the stored budget inputs and returns `Ok`, `Warning`, or
  `Critical`. It does not collect metrics, deliver alerts, or infer a
  threshold.
- `ops_list_audit(after_sequence, limit)` is controller-only and returns the
  ops canister's append-only audit. Every configure writes an
  `ops_resource_budget_configured` event; replay adds no audit event.
- Every method requires a non-anonymous canister controller; a non-controller
  receives `NotFound`, including for reads.
- Budget values are **inputs** from `ResourceBudget::checked`; no defaults or
  production limits are invented. A budget cannot be overwritten. A new
  `budget_id` is required for a new configuration.
- **No top-up execution, cycles transfer, controller mutation, network call,
  alert delivery, or live monitoring.**

## Top-up policy/request records

`kokonut_ops` stores owner-gated top-up policy inputs and request decisions.
These records are not an execution path.

- `ops_configure_top_up_policy(policy, idempotency_key)` creates one immutable
  policy. Exact replay returns the original; changed input with the same key
  is `IdempotencyConflict`; the same policy id with another key is
  `AlreadyExists`.
- `ops_get_top_up_policy(policy_id)` and
  `ops_list_top_up_policies(after_policy_id, limit)` are bounded
  controller-only reads. The cursor is the last returned `policy_id`.
- `ops_request_top_up(input, idempotency_key)` snapshots the checked policy
  with the request. It rejects unknown policies, non-allowlisted canisters,
  and out-of-range amounts. Exact replay returns the original; changed input
  conflicts; duplicate ids cannot be reused.
- `ops_approve_top_up(request_id, idempotency_key)` and
  `ops_reject_top_up(request_id, idempotency_key)` record
  `Requested → Approved/Rejected`. The deciding controller must differ from
  the requesting controller; self-approval/rejection is denied. A
  single-controller deployment can create requests but cannot approve them,
  which preserves separation rather than silently allowing self-review.
- `ops_get_top_up_request(request_id)` and
  `ops_list_top_up_requests(after_request_id, limit)` are controller-only
  reads. A successor controller can read prior controller history; a removed
  controller loses access. Upgrades preserve policies, requests, decisions,
  idempotency receipts, and audit.
- Audit actions are `ops_top_up_policy_configured`, `ops_top_up_requested`,
  `ops_top_up_approved`, and `ops_top_up_rejected`. Replays do not append
  duplicate audit events.
- **Cooldown is not fabricated.** The pure policy supports an observed
  `last_top_up_ns`; this canister has no executed/observed top-up history and
  therefore passes `None`. Approval is only a record, not a completed top-up.
  Enforcing cooldown against real top-ups requires a separately approved
  execution/observation path.
- **No top-up execution, cycles transfer, canister control, controller
  mutation, network, alert delivery, production threshold, or production
  acceptance.**

## Controller recovery records

`kokonut_ops` stores the operational recovery records from
`kokonut-ops::recovery`; it does not execute them.

- `ops_create_controller_policy(input, idempotency_key)` creates a policy with
  the caller as `configured_by`, threshold validation, duplicate/anonymous
  controller rejection, and an optional future expiry. Exact replay returns
  the original; changed input conflicts; duplicate ids are rejected.
- `ops_get_controller_policy` / `ops_list_controller_policies` are bounded
  controller-only reads. `ops_revoke_controller_policy` requires the caller to
  be an active controller in that policy.
- `ops_create_break_glass(input, idempotency_key)` records a request against a
  policy. `ops_approve_break_glass` requires independent policy controllers;
  the requester cannot approve, duplicate approvals do not count twice, and
  the configured threshold must be met. Reject/revoke are explicit.
- `ops_create_ownership_transfer(input, idempotency_key)` records a transfer
  request against a policy. Approval/rejection require independent policy
  controllers. **No ownership transfer is executed.**
- Break-glass and ownership decisions re-read the current policy, so a revoked
  or expired policy cannot authorize new decisions.
- Audit actions include `ops_controller_policy_created`,
  `ops_controller_policy_revoked`, `ops_break_glass_requested`,
  `ops_break_glass_approved`, `ops_ownership_transfer_requested`, and
  `ops_ownership_transfer_approved`. Replays do not duplicate audit.
- Typed `/ops/recovery` workflow: controller policy, break-glass, and
  ownership-transfer records with independent approval controls and explicit
  no-execution language. `VITE_KOKONUT_OPS_CANISTER_ID` configures the ops
  canister and the page reuses the authenticated core agent.
- **No key custody, private key, controller transfer, recovery execution,
  canister control, production, or owner acceptance.**

## Read-only chain observations

- Append-only stable IDs **9–11** hold read-only chain configs, read receipts,
  and reorg observations. Existing IDs 0–8 are unchanged.
- `ops_configure_chain_read` stores an immutable read config with
  `writes_enabled` forced false. `ops_record_chain_receipt` validates against
  the config and records derived finality; `ops_record_chain_reorg` records
  old/new block hashes. List methods are bounded and controller-only.
- No RPC, provider, signer, transaction submission, arbitrary contract call,
  live Celo/Gnosis write, or chain finality claim beyond the stored config.
- Core Phase 4 attestation state is not duplicated; clients reconcile the
  existing attestation intents/submissions with these read receipts.
- `kokonut_ops` after the chain observation increment: raw **1181.4 KiB**,
  shrink-only **1088.9 KiB**, manifest **1099.1 KiB < 4096 KiB**; contract
  check **34 service methods**.

### Artifact evidence

- The 17 December 2026 pinned Binaryen 132 `wasm-opt -Oz` packaging pass moved
  `kokonut_core` to **3624.6 KiB** (**471.4 KiB** headroom) with the budget
  unchanged. The extraction-era measurements below are historical; see
  [wasm-opt-packaging.md](wasm-opt-packaging.md).
- `kokonut_ops` after the recovery record increment: raw Wasm **987.5 KiB**;
  shrink-only **909.3 KiB**; manifest artifact **916.4 KiB < 4096 KiB**.
- `kokonut_core` after extraction: manifest artifact **4052.2 KiB**,
  **33.6 KiB headroom**, budget unchanged.
- `scripts/ci-icp-pocket-ic.sh` builds, shrinks, metadata-wraps, endpoint
  checks, and contract-checks both canisters; `icp build` validates both
  manifest artifacts.
- `cargo test -p kokonut_ops_canister --test ops_canister` (through
  `scripts/ci-icp-pocket-ic.sh resource_budgets -- --nocapture`): controller
  denial, exact replay, changed-input conflict, duplicate id, vector paging,
  alert levels, audit, controller rotation, upgrade persistence, and replay
  after upgrade.
- `scripts/ci-icp-pocket-ic.sh top_up_records -- --nocapture`: policy
  create/read/page/replay/conflict, request allowlist/minimum denial, exact
  replay, self-approval denial, independent approval/rejection, request
  paging, audit, upgrade persistence, post-upgrade replay, controller
  rotation, and revoked-controller denial.

## Phase 6 evidence used as a sample source, not a budget

`docs/refactor/icp/phase-6-budgets.md` contains one ordered PocketIC scenario.
The `phase6-budget-probe` labels include:

- `farm_activity_create` 1,823,652 instructions / 10,484,060 cycles
- `inventory_create` 1,821,293 / 10,112,566
- `harvest_record` 1,673,219 / 10,339,972
- `traceability_custody` 1,043,604 / 20,162,604
- `true_cost_entry` 1,776,100 / 10,873,943
- `true_cost_verify` 1,313,342 / 9,745,863
- `true_cost_allocation` 2,187,294 / 10,204,254
- `metric_reject` 1,687,019 / 30,225,214
- total 112,148,476 cycles

These are **scenario-specific first-write measurements**, not production
thresholds. Phase 7 requires distributions across production-like Adelphi
workloads, query/instruction, stable-page growth, evidence, workflows,
providers, chain, backup/restore, and variance before owner thresholds.

## Tests

`cargo test -p kokonut-ops`:

- threshold boundaries + invalid thresholds/limits.
- workload per-operation averages + invalid sample.
- top-up policy allowlist/min/max/cooldown; independent approval/rejection;
  self-approval denied; no execution.

## Required operational controls before production

- owner-approved limits + warning thresholds + alert delivery + escalation
  + on-call + incident owner.
- cycles balance + consumption + low-water + stable memory/Wasm heap +
  update/query instruction + traps + errors + upgrade + Wasm hash.
- outbox/workflow backlog + oldest pending + retries + dead letters +
  provider/chain backlog + evidence growth/integrity.
- independent controller/top-up authority, cooldown, audited approval, no
  automatic top-up.
- backup + restore + RPO/RTO observed facts, rollback limits, no destructive
  reinstall assumption.
- production canary + independent review + owner acceptance.

## Not claimed

- No numeric budget/SLA/RPO/RTO, no production threshold, no alert routing,
  no automatic top-up, no controller transfer, no cycles ledger, no network,
  no production, no owner acceptance.
