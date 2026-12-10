# Cycle and resource operations (Phase 7 PR6)

**Status:** pure `kokonut-ops` + tests. **No automatic top-up, cycles
transfer, controller action, production thresholds, production acceptance,
or live monitoring.** Canister/controller + monitoring adapter separate.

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
