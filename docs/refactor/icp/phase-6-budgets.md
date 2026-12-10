# Phase 6 budgets and execution evidence

**Status:** PR14 (`chore/icp-phase-6-budgets`) local disposable PocketIC
measurement + CI evidence to be recorded. **Not production, mainnet, physical
device, steady-state capacity, or an approved numeric budget/SLA.**

## Measurement conditions

- Base source commit: `7455962d8d516ab5128d31e1a36ef7b68c750172`
  (Phase 6 PR1–13 merged through #191). Measurements were taken on the PR14
  working tree with `budget-instrumentation`; the source may be the same at
  measurement time. The exact PR head is recorded in the PR and in CI.
- `cargo build --release --target wasm32-unknown-unknown -p kokonut_core
  --features budget-instrumentation --locked`.
- **Artifact:** raw instrumented Wasm **4245 KiB**; `ic-wasm shrink` **3917
  KiB**. `canisters/kokonut-core/canister.yaml` declares `shrink: true`;
  4096 KiB budget unchanged. PocketIC probes used the instrumented raw file
  with `budget-instrumentation` output; the normal manifest-equivalent
  non-instrumented artifact is checked in CI by PR185.
- `scripts/ci-icp-pocket-ic.sh` validates `ic-wasm shrink` + contract.
  `phase6_budget_probe` is `#[ignore]`; **not part of normal tests**.
- `POCKET_IC_BIN=target/pocket-ic-bin/pocket-ic`,
  `KOKONUT_CORE_WASM=target/wasm32-unknown-unknown/release/kokonut_core.wasm`,
  `cargo test -p kokonut_core --test phase6_budget_probe -- --ignored
  --nocapture`.
- **Source:** `api::instruction_counter`, `ic_cdk::stable::stable_size`;
  stable page **64 KiB**. PocketIC `cycle_balance` delta per operation.
- Reproducibility: probe run twice; instruction, stable-page, cycle values
  **identical** on both runs.

## Probe scenario

Fresh disposable PocketIC; `Kokonut Adelphi`, location, owner + independent
reviewer; metric formula registration. Order:

1. `create_farm_activity`
2. `create_inventory_item`
3. `record_harvest`
4. `create_batch`
5. `transfer_custody`
6. `record_true_cost_entry`
7. `verify_true_cost_entry`
8. `record_cost_allocation`
9. `compute_metric` + `reject_metric_value`
10. total scenario `cycle_balance`.

Stable-page deltas are scenario-specific **first-write allocation** effects,
not per-record steady-state cost. Later writes can allocate fresh pages. No
query execution budget claim, no storage capacity claim, no production SLA.

## Measured instructions + stable pages

| Label | Instructions | Stable pages before→after | Delta | Cycles spent (PocketIC) |
|---|---:|---:|---:|---:|
| `farm_activity_create` | 1,823,652 | 1281→1537 | +256 | 10,484,060 |
| `inventory_create` | 1,821,293 | 1537→1793 | +256 | 10,112,566 |
| `harvest_record` | 1,673,219 | 1793→1921 | +128 | 10,339,972 |
| `traceability_custody` | 1,043,604 | 2049→2177 | +128 | 20,162,604 |
| `true_cost_entry` | 1,776,100 | 2177→2305 | +128 | 10,873,943 |
| `true_cost_verify` | 1,313,342 | 2305→2305 | +0 | 9,745,863 |
| `true_cost_allocation` | 2,187,294 | 2305→2433 | +128 | 10,204,254 |
| `metric_reject` | 1,687,019 | 2945→2945 | +0 | 30,225,214 |
| **`probe_cycles` total** | — | — | — | **112,148,476** |

Note: `traceability_custody` occurs before true-cost entries; page ordering
reflects the scenario sequence, including batch creation. `probe_cycles`
starts before farm activity and ends after metric rejection. Cycle values are
the probe's balance deltas, not a per-message production cost guarantee.

## Interpretation

- First writes allocate stable-structure pages; `+0` reads/verification show
  no growth in this scenario after committed writes.
- Highest measured instruction count: `true_cost_allocation` **2,187,294**.
  Highest measured stable-page allocation: farm activity + inventory **+256
  pages each** in this ordered scenario.
- `metric_reject_cycles` includes metric computation + rejection in the probe
  cycle delta; do not compare as a pure rejection-only production cost.
- No numeric threshold, no SLA, no capacity, no production acceptance, no
  mainnet, no device, no external effects.

## Instrumentation

- `#[cfg(feature="budget-instrumentation")]` `phase6_budget`,
  `phase6_instructions_before`, `phase6_stable_pages_before`.
- Instrumented: `create_farm_activity`, `create_inventory_item`,
  `record_harvest`, `record_true_cost_entry`, `true_cost_transition` (used by
  verify/reject/rework/publish), `record_cost_allocation`,
  `commit_traceability_event` (custody/quality/certificate/shipment/provenance),
  `reject_metric_value`.
- Normal builds compile instrumentation out; **no new canister method**, no
  Candid change, no stable ID, no contract-shape change. Contract check remains
  **175**.
- Probe: `rust/canisters/kokonut-core/tests/phase6_budget_probe.rs`,
  `#[ignore]`; `fetch_canister_logs`; `cycle_balance`; generated values.

## Exact local run IDs

- `/tmp/phase6-budget-final.log` + `/tmp/phase6-budget-final2.log`
  (identical values, run twice).
- Session run ID: PR14 local session (`chore/icp-phase-6-budgets`). GitHub
  Actions run IDs for the exact PR head are recorded after CI; no run ID is
  invented here.

## Commands

```sh
cargo build --release --target wasm32-unknown-unknown \
  -p kokonut_core --features budget-instrumentation --locked
KOKONUT_CORE_WASM=$PWD/target/wasm32-unknown-unknown/release/kokonut_core.wasm \
POCKET_IC_BIN=$PWD/target/pocket-ic-bin/pocket-ic \
cargo test -p kokonut_core --test phase6_budget_probe --locked -- --ignored --nocapture
ic-wasm target/wasm32-unknown-unknown/release/kokonut_core.wasm \
  -o /tmp/kokonut_core_phase6_shrunk.wasm shrink
python3 scripts/check_icp_contract.py --wasm /tmp/kokonut_core_phase6_shrunk.wasm
```

No production SLA or approved numeric cap. Owner decisions from
`phase-6-plan.md` remain required before treating these measurements as
limits.
