# ICP metric execution budget

**Status:** Local PocketIC measurement, not production or mainnet acceptance.
The probe uses a feature-instrumented Wasm build; normal builds do not include
the instrumentation.

## Reproduce

```bash
./scripts/measure-icp-metric-budget.sh
```

The script builds `kokonut_core` with `--features budget-instrumentation` into
`target/budget/`, then runs the ignored `metric_budget_probe` PocketIC test
against that Wasm. It requires a PocketIC server at
`target/pocket-ic-bin/pocket-ic` or `POCKET_IC_BIN`; running
`scripts/ci-icp-pocket-ic.sh` once provisions it.

The instrumentation logs `ic_cdk::api::performance_counter(0)` around the
successful compute and verify update methods. The test also records the
canister cycle balance immediately before and after each computation. The
instrumentation is feature-gated and absent from default builds.

## Measured on 7 December 2026

Local PocketIC, `kokonut-metric` formulas version 1, `loss_rate_pct` with gross
harvest 1,500 and net harvest 1,400. The first computation used one source
reference; the second used the maximum 100.

| Operation | Source records | Instructions | Stable pages before → after | Cycle-balance delta |
|---|---:|---:|---:|---:|
| Compute (first value) | 1 | 1,910,943 | 1,793 → 2,177 (+384) | 10,428,244 |
| Verify | 1 | 1,165,775 | not logged | not measured |
| Compute (second value) | 100 | 3,811,864 | 2,177 → 2,177 (0) | 18,060,191 |
| Verify | 100 | 2,314,537 | not logged | not measured |

Interpretation:

- Instruction counts cover the whole update method, including Candid decoding,
  authorization, stable reads/writes, audit and response encoding. They are not
  just the formula arithmetic.
- The first computation grew stable memory by 384 pages (24 MiB at 64 KiB per
  page). That is memory-manager growth, not the cost of one metric record. The
  second computation with the maximum source-reference count grew no pages.
- The cycle deltas are local PocketIC balance differences around the compute
  call. They include execution and storage effects and are useful for comparing
  input sizes, not as mainnet price quotes.
- Verification cost grows with the stored input because the value record
  includes the typed source snapshot. The source-reference bound is therefore
  also a read/verification cost bound.

## Limits enforced by the implementation

| Input | Bound |
|---|---|
| Source records per metric input | 100 |
| Source record kind | 64 bytes, non-empty and trimmed |
| Source record id | 128 bytes, non-empty and trimmed |
| Metric values per private list page | 100 |
| Public summary | 512 bytes, non-empty when present |
| Idempotency key | 128 bytes |
| Metric display name | 120 bytes |
| Harvest/count inputs | `nat64` |
| Computed percentage value | `int64` at scale 2 |

The number of stored metric values is bounded by stable memory and cycles, not
by a separate application counter. Adding a retention or pruning policy is
out of scope for this sprint.

## Open budget work

- Repeat the measurement on the target network after production deployment.
- Measure query costs for private and public reads at realistic page sizes.
- Set owner-approved cycles low-water alarms and top-up policy under ICP-14.
- Re-measure if the formula registry grows beyond the two initial formulas or
  if the source-reference bound changes.