# ICP attestation execution budget

**Status:** Local PocketIC measurement, not production or mainnet acceptance.
The probe uses a feature-instrumented Wasm build; normal builds do not include
the instrumentation. It uses the test threshold-key subnet, `test_key_1`, one
verified Adelphi loss-rate metric, the exact EIP-1559 transaction signer and the
deterministic mock EVM RPC canister. No Celo RPC endpoint is contacted.

## Reproduce

```bash
./scripts/measure-icp-attestation-budget.sh
```

The script builds `kokonut_core` with `--features budget-instrumentation` into
`target/budget/`, runs the ignored `attestation_budget_probe`, prints the
operation logs and checks that every operation emitted its measurement. It
requires a PocketIC server at `target/pocket-ic-bin/pocket-ic` or
`POCKET_IC_BIN`; `scripts/ci-icp-pocket-ic.sh` provisions it.

The instrumentation records `ic_cdk::api::performance_counter(0)` around the
successful request, signing, submission and reconciliation paths, together with
stable pages before and after the write path. The probe records the canister
cycle balance around the same calls and measures the transaction, JSON and
Candid payloads.

## Measured on 8 December 2026

Local PocketIC, `loss_rate_pct` version 1 with gross harvest 1,500 and net
harvest 1,400, public summary `Public loss rate`, required confirmation depth
1, a 250,000 gas limit, 30 gwei maximum fee and 2 gwei priority fee.

| Operation | Instructions | Stable pages before → after | Cycle-balance delta |
|---|---:|---:|---:|
| Approve claim and create intent | 1,700,936 | 2,561 → 2,561 (0) | 9,726,436 |
| Sign exact EIP-1559 transaction | 9,240,692 | 2,561 → 2,689 (+128) | 10,033,128,471 |
| Submit signed transaction | 2,078,585 | 2,689 → 2,817 (+128) | 20,383,577 |
| Reconcile receipt, block and Attested event | 2,021,524 | 2,817 → 2,817 (0) | 28,149,868 |

The setup also recorded the first-ever attestation intent on a fresh canister
at 1,757,413 instructions and stable-page growth from 2,433 to 2,561 (+128).
The measured request row is a second, distinct intent on the same canister; it
is the steady-state path. A stable page is 64 KiB, so each +128-page step is
8 MiB of memory-manager growth, not the cost of one intent or signature.

Interpretation:

- Instruction counts cover the whole update method, including Candid decoding,
  authorization, stable reads/writes, audit and response encoding.
- Signing is the dominant operation. It includes the nonce RPC read, exact
  transaction encoding, threshold ECDSA signing, recovery verification and
  persistence of the signed bytes before broadcast.
- Submission uses the stored raw transaction and does not create a replacement
  nonce. Reconciliation includes the receipt read, confirmation-depth read and
  the expected EAS `Attested` event checks.
- The cycle deltas are local PocketIC balance differences. They include the
  test threshold-signing and storage environment and are useful for comparing
  operation shapes, not as mainnet price quotes.

## Payload and response sizes

| Item | Measured size |
|---|---:|
| Closed-schema EAS ABI payload (`eas_data`) | 416 bytes |
| Signed EIP-1559 transaction (`raw_transaction`) | 532 bytes |
| `eth_sendRawTransaction` JSON-RPC request body | 1,138 bytes |
| Deterministic receipt JSON-RPC response body | 734 bytes |
| Candid `MultiRpcResult<String>` send response | 507 bytes |
| Candid `MultiRpcResult<String>` receipt response | 1,176 bytes |
| ECDSA signature | 64 bytes |
| Signing hash / transaction hash | 32 bytes each |

## Bounds enforced by the implementation

| Input or response | Bound |
|---|---:|
| Metric key | 64 bytes, lowercase ASCII letters/digits/underscore |
| Public summary (off-chain, bound through `claimDigest`) | 512 bytes |
| Source records per metric input | 100 |
| Closed-schema EAS ABI payload at the maximum metric-key length | 448 bytes |
| EIP-1559 transaction data | 131,072 bytes |
| EIP-1559 gas limit | 10,000,000 |
| EIP-1559 maximum fee / priority fee | 10,000,000,000,000 wei |
| RPC URL | 2,048 bytes |
| RPC JSON response | 262,144 bytes |
| Contract code read for verification | 65,536 bytes |
| Required confirmations | 1–10,000 |
| Attestation private list page | 100 records |
| Idempotency key | 128 bytes |

The 416-byte measured EAS payload is the ABI tuple, not the complete
transaction calldata. The signed transaction is 532 bytes because it also
contains the EAS `attest` call envelope, nonce, gas/fee fields and signature.
The raw transaction is stored before broadcast and reused unchanged on retry.

## Open budget work

- Repeat the measurements on the target network after production deployment
  and owner-approved production key/cycles/controller custody.
- Measure the production EVM RPC canister's actual request/response costs and
  the live Celo finality policy rather than treating the mock as a price quote.
- Set owner-approved cycles low-water alarms and top-up policy under ICP-14.
- Re-measure if the schema, source-reference bound, confirmation policy or
  transaction recovery workflow changes.