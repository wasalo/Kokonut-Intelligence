# Phase 7 budgets and execution evidence

**Status:** PR12 local disposable PocketIC measurement + CI evidence to be
recorded on the exact PR head. **Not production, mainnet, physical device,
steady-state capacity, or an approved numeric budget/SLA.**

## Measurement conditions

- Base source `0e9ee527...` (Phase 7 PR1–11 merged through #205) + PR12
  working tree with `budget-instrumentation`.
- `cargo build --release --target wasm32-unknown-unknown -p kokonut_core
  --features budget-instrumentation --locked`.
- Instrumented raw Wasm **4344.9 KiB**; `ic-wasm shrink` **4008.4 KiB**;
  **4096 KiB budget unchanged**; headroom **87.6 KiB**.
  `canisters/kokonut-core/canister.yaml` declares `shrink: true`; PR185 aligns
  `scripts/ci-icp-pocket-ic.sh` + source-build to the same artifact.
- `api::instruction_counter`, `ic_cdk::stable::stable_size`; stable page
  **64 KiB**. PocketIC `cycle_balance` deltas per operation.
- Probe `rust/canisters/kokonut-core/tests/phase7_budget_probe.rs`,
  `#[ignore]`; run twice; values **identical**.

## Probe scenario

Fresh disposable PocketIC; org `Kokonut Adelphi`, owner. Polygon with outer
ring `(0,0),(0,6),(6,6),(6,0),(0,0)` + hole `(2,2),(2,4),(4,4),(4,2),(2,2)`.

1. `create_geo_polygon`
2. `geo_polygon_contains` at `(1,1)` (microdegrees `10_000_000`)
3. `geo_polygon_covers` at `(0,2)` (microdegrees `0,20_000_000`)
4. `get_geo_polygon_area`.

| Label | Instructions | Stable pages before→after | Delta | Cycles spent |
|---|---:|---:|---:|---:|
| `geo_polygon_create` | 1,606,868 | 1281→1537 | +256 | 9,951,190 |
| `geo_polygon_contains` | 809,935 | 1537→1537 | +0 | 0 |
| `geo_polygon_covers` | 804,963 | 1537→1537 | +0 | 0 |
| `geo_polygon_area` | 801,290 | 1537→1537 | +0 | 0 |

Cycles spent `0` in this environment for the three query paths; this is
**not** a claim that queries are free. PocketIC cycle accounting may not
charge query calls in this setup, and instruction counts are the useful
signal. No production cost claim.

## Interpretation

- Creation writes stable pages; later read queries allocate no stable pages
  in this scenario.
- Instruction counts are for one polygon shape + boundary/containment path;
  they do not cover arbitrary geometry, holes, invalid rings, CRS, spatial
  indexes, large payloads, or production workloads.
- `geo_polygon_covers` is measured separately from `contains`; both compute
  the same containment result in this implementation but are distinct
  contract methods.
- No numeric threshold, no SLA, no capacity, no production acceptance, no
  mainnet, no device, no external effects.

## Instrumentation

- `phase7_budget`, `phase7_instructions_before`, `phase7_stable_pages_before`,
  compiled only with `budget-instrumentation`.
- Instrumented `create_geo_polygon`, `geo_polygon_contains`,
  `geo_polygon_covers`, `get_geo_polygon_area`.
- `phase7_budget_probe` `#[ignore]`; `fetch_canister_logs`; `cycle_balance`.
- No new canister method, stable ID, Candid, contract change, production
  claim, or numeric budget.

## Exact local run IDs

- `/tmp/phase7-budget.log` + `/tmp/phase7-budget2.log` (identical values, run
  twice).
- GitHub Actions run IDs for exact PR head are recorded after CI; no run ID is
  invented here.

## Commands

```sh
cargo build --release --target wasm32-unknown-unknown \
  -p kokonut_core --features budget-instrumentation --locked
KOKONUT_CORE_WASM=$PWD/target/wasm32-unknown-unknown/release/kokonut_core.wasm \
POCKET_IC_BIN=$PWD/target/pocket-ic-bin/pocket-ic \
cargo test -p kokonut_core --test phase7_budget_probe --locked -- --ignored --nocapture
ic-wasm target/wasm32-unknown-unknown/release/kokonut_core.wasm \
  -o /tmp/kokonut_core_phase7_shrunk.wasm shrink
python3 scripts/check_icp_contract.py --wasm /tmp/kokonut_core_phase7_shrunk.wasm
```

No production SLA or approved numeric cap. Owner decisions from
`phase-7-plan.md` remain required before treating these measurements as
limits.
