# Pinned wasm-opt packaging pass

**Status:** owner-selected 17 December 2026 and implemented as a packaging
change; **owner budget updates raised the core canister Wasm budget from 4096
KiB to 5120 KiB on 21 December 2026 and then to 8192 KiB on 28 December 2026;
the pinned pass adds a Binaryen inlining size bound on 22 December 2026 so
generated functions stay below the ICP 1,000,000 instruction complexity
limit.** No domain is retired, no legacy asset is deleted, and no production
deployment or acceptance is claimed.

## Owner selection

The owner selected the measured `wasm-opt -Oz` pass after the default
`ic-wasm shrink` packaging path reached **4095.6 KiB** for `kokonut_core`, only
**0.4 KiB** below the unchanged budget. The selected implementation is a pinned
Binaryen **132** `wasm-opt -Oz` step aligned across the canister recipe and the
PocketIC acceptance artifact path, with full contract, endpoint and upgrade
verification.

## Owner budget update (21 December 2026)

After batch-eight core `kokonut_core` measured **4091.6 KiB** (4,189,767
bytes), leaving only **4.4 KiB** headroom under the prior 4096 KiB budget, the
owner approved raising the core per-canister Wasm budget to **5120 KiB**
(5,242,880 bytes). At that measured head this leaves **1028.4 KiB** headroom.
Only the numeric budget gate and its active documentation change; the pinned
Binaryen 132 `wasm-opt -Oz` packaging recipe, `ic-wasm shrink`, metadata
compaction, Candid contract and all runtime behavior remain unchanged. The
other canisters remain below the same budget. No domain retirement, legacy
deletion, production deployment or acceptance is claimed.

## Owner budget update (28 December 2026)

At the #499 reviewed head (`7ccdfe34`), `kokonut_core` measured **5,239,663
bytes / 5116.9 KiB** in the manifest-equivalent ICP foundation CI artifact
(run `52215070648`), leaving **3.1 KiB** headroom under the prior 5120 KiB
budget (5,242,880 bytes). A compact Harvest summary companion source-method
attempt measured **5,245,758 bytes / 5122.8 KiB locally**, exceeding the prior
budget before analytics work. The owner explicitly approved raising the
`kokonut_core` Wasm budget to **8192 KiB** (8,388,608 bytes) on 28 December
2026 for remaining Phase 9 reporting source methods within the official ICP
protocol limits (see `AGENTS.md`). Only the numeric contract-check gate and
active budget documentation change; the pinned Binaryen 132 `wasm-opt -Oz`
packaging recipe, `ic-wasm shrink`, metadata compaction, Candid contract and
all runtime behavior remain unchanged. No domain retirement, legacy deletion,
production deployment or acceptance is claimed.

## Function complexity inlining bound (22 December 2026)

After the batch-fifteen metric payloads reached 114 variants, Binaryen 132
`-Oz` full inlining combined the serde `MetricInputPayload` deserializer
chain into one core function of **1,004,100** complexity, exceeding the ICP
per-function limit of **1,000,000**. Both the recipe and the PocketIC script
now pass `--inline-max-combined-binary-size=50000` before `-Oz`. On the same
artifact, the largest generated function drops to 115,467 bytes (53,402
wasm-opt operations) and PocketIC installs and runs the core canister
successfully; total core artifact size changes by only a few KiB. The pinned
Binaryen 132 version, feature flags, shrink and metadata stages are unchanged.

## Implementation

- `recipes/rust-wasm-opt.hbs` is a checked-in local recipe derived from the
  official `@dfinity/rust@v3.4.0` recipe. It keeps the official Cargo build,
  Candid metadata, optional `ic-wasm shrink` and compression behavior, then
  runs `wasm-opt -Oz` after the metadata and shrink steps. All eight Rust
  canister manifests use it; the frontend keeps its static-site recipe.
- The recipe requires exactly `wasm-opt version 132 (version_132)`. A missing or
  different version fails the build instead of silently producing a different
  artifact.
- `scripts/install-binaryen.sh` downloads and verifies the pinned Binaryen 132
  archive for Linux x86_64, Darwin arm64 and Darwin x86_64. It verifies the
  SHA-256 before extracting, caches the result under
  `target/binaryen-version_132`, and prints the `bin` directory on stdout.
- `.github/workflows/icp-foundation.yml` installs the pinned Binaryen before
  `icp build` in `manifest-build`. `scripts/ci-icp-pocket-ic.sh` installs the
  same tool and applies the same `wasm-opt` command to every manifest-equivalent
  artifact before endpoint and contract checks.
- Local recipe templates resolve from the project root; recipe commands still
  run with the canister directory as their working directory. `icp project show`
  expands the checked-in recipe, including the pinned version check and
  `wasm-opt` step.

## Pinned archives

| Platform | Archive | SHA-256 |
|---|---|---|
| Linux x86_64 | `binaryen-version_132-x86_64-linux.tar.gz` | `195ddc94f9bc89f45abdabb0b9eea86023d727ba90eac8b35b80f2544fc30572` |
| Darwin arm64 | `binaryen-version_132-arm64-macos.tar.gz` | `98aad827847af7ef990ed7098d885725c8e5b5aae75073403635617ae4e259aa` |
| Darwin x86_64 | `binaryen-version_132-x86_64-macos.tar.gz` | `40c3de90bb3766bd0282a895e139a6f50253dba49b4f5bb89e66faca162d832e` |

Other platforms fail closed until a verified archive is added. No checksum is
inferred.

## Measured artifacts

Built through `icp build` with Binaryen 132 `wasm-opt -Oz` and validated with
`scripts/check_icp_contract.py --wasm`. The budget at the 17 December 2026
measurement was **4096 KiB**; the current owner-approved budget is
**8192 KiB** (see [Owner budget update](#owner-budget-update-28-december-2026)).

| Canister | Manifest artifact | Headroom |
|---|---:|---:|
| `kokonut_core` | **3624.6 KiB** | 471.4 KiB |
| `kokonut_ops` | **975.2 KiB** | 3120.8 KiB |
| `kokonut_forms` | **910.8 KiB** | 3185.2 KiB |
| `kokonut_analytics` | **742.5 KiB** | 3353.5 KiB |
| `kokonut_strategy` | **904.4 KiB** | 3191.6 KiB |
| `kokonut_field` | **963.3 KiB** | 3132.7 KiB |
| `kokonut_import` | **870.4 KiB** | 3225.6 KiB |
| `kokonut_provider` | **766.0 KiB** | 3330.0 KiB |

The core artifact SHA-256 is
`24a95ea885ce1e9a77e5b7a481795e0c6aca228d7c12d966b2823e178767723a`.
The optimized artifact is byte-identical whether the metadata and shrink steps
are executed in the official recipe order or the PocketIC script's equivalent
order.

## Verification

```bash
bin="$(scripts/install-binaryen.sh)"
export PATH="$bin:$PATH"
icp project show
icp build kokonut_core kokonut_ops kokonut_forms kokonut_analytics \
  kokonut_strategy kokonut_field kokonut_import kokonut_provider
./scripts/ci-icp-pocket-ic.sh
```

Observed on 17 December 2026:

- `wasm-opt --version` reported `wasm-opt version 132 (version_132)`.
- `icp project show` expanded the local recipe for all eight Rust canisters.
- `icp build` built all eight optimized artifacts; `kokonut_core` measured
  **3,711,567 bytes (3624.6 KiB)** and matched the independently produced
  optimized hash.
- `scripts/check_icp_contract.py --wasm` passed for the optimized core artifact
  (**188 service methods**).
- The PocketIC acceptance script installed the same pinned Binaryen 132,
  applied the same optimization before endpoint and contract checks, and
  completed with exit code 0: all eight manifest-equivalent artifacts passed
  endpoint/contract checks and the Rust workspace test suite passed.

## Non-claims

- No production deployment, mainnet action, live provider/chain/import, domain
  retirement, legacy deletion or production acceptance is claimed.
- The 17 December 2026 packaging change did not raise, lower or replace the
  then-current 4096 KiB budget; the separate owner budget updates raise it to
  5120 KiB (21 December 2026) and then 8192 KiB (28 December 2026).
- CI run IDs are recorded in the evidence ledger after the reviewed head and
  merge commit exist; this document does not pre-claim a passing run.
