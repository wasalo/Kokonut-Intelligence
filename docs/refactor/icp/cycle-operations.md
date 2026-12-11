# Cycle and resource operations (Phase 7 PR6)

**Status:** resource-budget slice integrated into `kokonut_core` + PocketIC
tests; top-up policy/request records remain pure `kokonut-ops` and are **not**
integrated. **No automatic top-up, cycles transfer, controller action,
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

`kokonut-ops` resource budgets now have a narrow canister surface. Top-up
policies/requests stay out of this increment: a combined budget + top-up
prototype measured **4161.0 KiB** with the old shrink-only check, already over
the unchanged **4096 KiB** budget before Candid metadata. Top-up therefore
needs a smaller design or an owner-approved boundary change, not a silent
budget increase.

- Stable ID **57** `RESOURCE_BUDGETS`; **184 service methods**.
- `ops_configure_resource_budget(budget, idempotency_key)` creates one
  immutable budget. Exact replay returns the original; changed input with the
  same key is `IdempotencyConflict`; the same id with another key is
  `AlreadyExists`.
- `ops_list_resource_budgets(after_budget_id, limit)` is the bounded
  controller-only read. The cursor is the last returned `budget_id`; pass it
  as `after_budget_id` for the next page. The response is a vector rather than
  a page record so the fixed Wasm budget is preserved.
- `ops_evaluate_resource_budget(budget_id, usage)` evaluates caller-supplied
  usage against the stored budget inputs and returns `Ok`, `Warning`, or
  `Critical`. It does not collect metrics, deliver alerts, or infer a
  threshold.
- Every method requires a non-anonymous canister controller and rejects a
  registered agent. A non-controller receives `NotFound`, including for reads.
- Configure writes an append-only audit event with subject kind `Other` and id
  `ops/resource-budget/{budget_id}`; replay adds no audit event.
  `list_my_audit` also returns ops events to a current, non-agent controller,
  so a successor controller can read a predecessor's configuration history
  after rotation. Non-controllers still see only their own actor/profile
  history; `list_organization_audit` continues to exclude `Other`.
- Budget values are **inputs** from `ResourceBudget::checked`; no defaults or
  production limits are invented. A budget cannot be overwritten. A new
  `budget_id` is required for a new configuration.
- Alert delivery, metrics collection, and production thresholds remain out of
  scope. Top-up policy/request records remain pure `kokonut-ops` and are **not
  integrated**.
- **No top-up policy, top-up request, approval, execution, cycles transfer,
  controller mutation, network call, alert delivery, or live monitoring.**

### Artifact evidence

- Raw Wasm **4388.2 KiB**; shrink-only **4048.1 KiB**; manifest `icp build`
  artifact with cargo/template/Candid metadata **4095.4 KiB < 4096 KiB**;
  headroom **0.6 KiB**, budget unchanged.
- `canisters/kokonut-core/kokonut_core.did` remains the readable source of
  truth. `canisters/kokonut-core/kokonut_core.meta.did` is the generated
  comment-free, punctuation/whitespace-compacted metadata artifact referenced
  by `canister.yaml`; `scripts/icp_candid_metadata.py --check` and
  `scripts/check_icp_contract.py` fail if it drifts.
- `scripts/ci-icp-pocket-ic.sh` embeds the same cargo/template/Candid metadata
  as the manifest recipe, so its size check is manifest-equivalent. It runs
  `ic-wasm check-endpoints` against both the readable `.did` and the compact
  metadata, proving they describe the same service as the generated bindings.
- `cargo test -p kokonut_core --test ops_budgets` (through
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
