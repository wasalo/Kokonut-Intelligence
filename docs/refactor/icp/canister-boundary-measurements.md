# Canister boundary measurements (Phase 7 PR5)

**Status:** historical PR5 measurement + proposal for ADR-ICP-004. **No
split, no new canister, no production, no owner acceptance, no threshold
invented.** Later integrations changed artifact sizes and stable IDs; current
packaging evidence is in [wasm-opt-packaging.md](wasm-opt-packaging.md), and
earlier extraction-era budget evidence is in
[cycle-operations.md](cycle-operations.md).

## Packaging update (17 December 2026)

The owner-selected pinned Binaryen 132 `wasm-opt -Oz` packaging pass is
implemented in [wasm-opt-packaging.md](wasm-opt-packaging.md). `kokonut_core`
now measures **3624.6 KiB** with **471.4 KiB** headroom; the **4096 KiB** budget
is unchanged. The measurements below are historical and are not repointed.

## Measurements

Captured on the `develop` tree after Phase 7 PR4. These values are the
historical basis for the no-split decision, not the current artifact state:

| Measurement | Value |
|---|---:|
| `kokonut_core` raw Wasm | **4242.1 KiB** |
| `ic-wasm shrink` Wasm | **3914.4 KiB** |
| Manifest `shrink:true` budget | **4096 KiB, unchanged** |
| Wasm types | 100 |
| Wasm functions | 11,549 |
| Wasm data sections | 2 / 213,848 bytes |
| `check_icp_contract` service methods | **175** |
| Stable memory IDs in use | **0–55** (see allocation below) |
| Phase 6 probe stable pages | 1281→2945 in one scenario |

Raw Cargo Wasm exceeds 4096 KiB; the manifest-equivalent `ic-wasm shrink`
artifact is **3914.4 KiB**, leaving **181.6 KiB** headroom under the unchanged
budget. PR185 aligned `scripts/ci-icp-pocket-ic.sh` + source-build to validate
the same `shrink:true` artifact. **Shrinking is a packaging step, not a domain
boundary argument.** The raw growth is a warning to measure, not a reason to
raise the budget or split cosmetically.

### Stable memory allocation

| IDs | Domain |
|---|---|
| 0–8 | profiles, organizations, memberships, idempotency, audit, counters, migration |
| 9–14 | locations, farms, slug indexes, counters |
| 15–19 | observations + payload/rework indexes |
| 20–22 | vetKey config/usage + recovery policies |
| 23–26 | metric definitions/runs/values/counter |
| 27–31 | attestation intents + chain config + signer + signed transactions + submissions |
| 32–40 | governance circles, roles, assignments, authority domains, tensions, proposals, objections, reviews, decisions |
| 41–42 | workflow schedules + outbox |
| 43–46 | agent registrations, delegations, tasks, actions |
| 47 | farm activity |
| 48–50 | inventory items/events + harvest |
| 51–52 | traceability batches/events |
| 53–55 | true-cost ledger/allocations/controls |

Stable IDs remain append-only; a split must preserve historical IDs/export/
migration semantics. No renumber/reuse.

### Source size (Rust lines, workspace crates)

| Crate | Lines |
|---|---:|
| `kokonut-governance` | 3562 |
| `kokonut-workflow` | 2242 |
| `kokonut-attestation` | 1456 |
| `kokonut-identity` | 1391 |
| `kokonut-true-cost` | 881 |
| `kokonut-farm` | 879 |
| `kokonut-metric` | 874 |
| `kokonut-agent` | 860 |
| `kokonut-field` | 793 |
| `kokonut-policy` | 704 |
| `kokonut-import` | 694 |
| `kokonut-storage` | 687 |
| `kokonut-analytics` | 601 |
| `kokonut-forms` | 588 |
| `kokonut-evidence` | 559 |
| `kokonut-geo` | 521 |
| `kokonut-geo-eval` | 344 |
| `kokonut-edge` | 339 |

Line counts indicate module/dependency surface, not runtime cost. They do not
justify a split by themselves.

## Owner-approved boundary update (2026-12-11)

- The Forms delegation prototype measured **4105.7 KiB** in core, over the
  unchanged **4096 KiB** budget. The owner approved two domain canisters:
  `kokonut_ops` for resource/top-up records and `kokonut_forms` for the Forms
  domain.
- Ops extraction: core manifest artifact **4062.4 KiB**; `kokonut_ops`
  **573.8 KiB**. Core stable ID **57** remains reserved and is not reused.
  There is no production ops state to migrate.
- Forms uses core as the canonical identity/membership authority through
  `configure_forms_canister` + `forms_authorize` (core stable ID **58**). The
  Forms canister is the only caller allowed to request a principal's role for a
  validated organization/location; it writes only in the authorization callback
  and has no second membership authority. The Forms registry manifest artifact
  is **959.2 KiB**.
- This is a measured resource/ownership boundary, not a cosmetic split. Each
  new canister keeps its own stable IDs, tests, artifact budget, upgrade
  evidence, and owner-gated deployment.

## Decision options

### Option A — Keep modular monolith (current recommendation)

Keep `kokonut_core` for the selected pilot domains while:

- no measured instruction/storage/query bottleneck has been owner-accepted;
- phase 6 domains need atomic local workflows + shared audit/idempotency;
- splitting would create unmeasured inter-canister failure/compensation paths;
- manifest-equivalent artifact remains under budget with headroom;
- `kokonut-governance` and `kokonut-workflow` boundaries are explicit crates
  with tests, even if deployed together.

**Risk:** raw artifact growth, blast radius, independent scaling/release
wishes. Mitigate with budgets, module ownership, typed interfaces, and
rehearsed extraction plans.

### Option B — Extract `kokonut_evidence` when encrypted blob integration starts

**Trigger:** evidence storage + access + retention + key release needs a
distinct security boundary, larger media, independent scaling, or separate
controller/provider custody.

**Required before extraction:** ADR-ICP-006 + threat model, source/version
export, stable ID mapping, encrypted manifest schema, cross-canister auth +
replay + idempotency + compensation + reconciliation, failure tests, cycle +
storage budgets, independent security review, owner approval.

### Option C — Extract `kokonut_chain_gateway` before live provider/chain writes

**Trigger:** live EVM RPC, attestation submission, signing, provider secrets,
chain-specific retries/finality, or a requirement to isolate chain trust from
core governance/state.

**Required before extraction:** typed provider/chain allowlist, no arbitrary
URLs/contracts, signer/controller isolation, request/response bounds,
reconciliation + human disposition, replay + idempotency + compensation,
secret handling, independent security review, owner authorization for each
write path.

### Option D — Extract `kokonut_analytics` only for accepted read scaling

**Trigger:** read-optimized projections need independent scaling/availability,
certified public summaries, or rebuild/reconciliation isolation.

**Required before extraction:** source digests + projection/snapshot/export
manifests, tenant + public consent + summary + verification, deterministic
rebuild + stale/missing reconciliation, no private source leakage, recovery,
read consistency model, independent review.

## Recommendation

**Do not split `kokonut_core` in Phase 7 PR5.** Keep the modular monolith for
the selected pilot domains. Prepare extraction designs for evidence, chain
gateway, and analytics, but gate each extraction on measured need and explicit
inter-canister protocol evidence. The current raw/shrunk sizes, stable IDs,
line counts, and phase 6 instruction/stable-page/cycle values are insufficient
to prove a split is required.

## Measurements still required before any split

- Per-domain instruction + query + update + storage distributions on
  production-like Adelphi data, not one ordered probe.
- Stable-page growth per record and over upgrades; heap vs stable memory;
  fragmentation + migration costs.
- Cross-canister latency/failure modes, retries, idempotency, compensation,
  reconciliation, cycles, deadlock/timeout behavior.
- Security/ownership boundary need; controller + recovery + key custody.
- Release independence + team ownership + incident blast radius.
- Backup/restore + export/import + version skew + no duplicate/no loss.
- Owner-approved threshold; no numeric threshold inferred from this document.

## Links

- [ADR-ICP-004](architecture-decisions.md#adr-icp-004--domain-aggregate-boundaries)
- [Phase 6 budgets](phase-6-budgets.md)
- [Phase 7 plan](phase-7-plan.md)
- [evidence blob storage](evidence-blob-storage.md)
- [provider adapters](../crates/kokonut-workflow/src/provider.rs)
