# Cycle and resource operations (Phase 7 PR6)

**Status:** resource-budget and alert-evaluation surface extracted into the
separate `kokonut_ops` canister + PocketIC tests. `kokonut_core` no longer
exposes ops methods; its stable ID **57** remains reserved. Top-up
policy/request records remain pure `kokonut-ops` and are **not integrated**.
**No automatic top-up, cycles transfer, controller action, production
thresholds, production acceptance, or live monitoring.**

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
  audit events, **3** audit counter. Core stable ID **57** is reserved and
  must never be reused.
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
- **No top-up policy, top-up request, approval, execution, cycles transfer,
  controller mutation, network call, alert delivery, or live monitoring.**

### Artifact evidence

- `kokonut_ops`: raw Wasm **621.2 KiB**; shrink-only **572.0 KiB**; manifest
  artifact **573.8 KiB < 4096 KiB**.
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
