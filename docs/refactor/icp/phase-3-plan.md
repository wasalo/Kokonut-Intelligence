# Phase 3 plan — Rust metric engine vertical slice

**Status:** All five implementation PRs are merged to `develop` (#140 kernel,
#141 computation, #142 review/projection, #143 metric screen, #144 budget
probe). The Phase 3 source slice is complete. Independent security review,
production key/cycles and recovery-policy approval, and mainnet/device
acceptance remain open.

## Outcome

Prove one versioned regenerative metric from a typed source snapshot through
deterministic Rust calculation, independent human review and a consent-gated
public projection.

The sprint deliberately stops at two formulas. The goal is to prove the metric
contract, provenance and review boundary, not to migrate the legacy metric
catalogue.

## Scope

### Formulas

Use two existing metric keys with different edge behavior:

| Metric key | Formula | Empty-denominator behavior |
|---|---|---|
| `loss_rate_pct` | `(gross_harvest - net_harvest) / gross_harvest * 100`, where `net_harvest` is the Python-compatible sum of `max(quantity - loss_amount, 0)` | `0` when `gross_harvest` is zero |
| `first_time_through_yield_pct` | `published_without_rejection / published * 100` | `null` when `published` is zero |

Both formulas use integer/rational inputs and an explicit fixed-point output
(scale 2). Rounding is half-even and is part of the formula version, not an
implementation accident. `rework_rate_pct` is a fast-follow because it shares
the lifecycle-count input shape; it is not required for this sprint.

The Python reference is the existing `services/metrics/calculators/` behavior.
A fixture generator must record the approved cases and exact expected values.
Where Python's binary-float `round` differs from canonical decimal half-even
on a tie, the difference must be documented and decided explicitly; a
tolerance or silently rewritten expected value is not acceptable.

### Rust kernel

Add a small `kokonut-metric` crate, separate from the canister, containing:

- `MetricDefinition`, `FormulaVersion`, `MetricInput`, `ComputationRun` and
  `MetricValue` types;
- a closed formula registry keyed by `(metric_key, version)` — no arbitrary
  expression or user-supplied formula language;
- deterministic integer/rational arithmetic with checked overflow and explicit
  units/scale;
- canonical input encoding and a SHA-256 input digest so a run can be
  reproduced from its recorded inputs and formula version;
- bounded source-record references for provenance, kept private;
- pure unit and property tests for zero denominators, rounding, overflow,
  version mismatch and digest stability.

### Canister contract

Append stable-memory IDs after the current maximum (22); never renumber
existing maps. The implementation PR must record the exact IDs.

Proposed methods:

- `register_metric_definition` — controller-only formula/version registration;
- `compute_metric` — authorized draft computation with an idempotency key;
- `get_my_metric_value` / `list_my_metric_values` — caller-scoped private reads;
- `verify_metric_value` — independent reviewer action;
- `get_public_metric_value` — anonymous allowlisted projection.

Authorization follows the existing capability model:

- computation requires `ManageRegistry`;
- verification requires `ReviewEvidence` and a reviewer different from the
  principal that computed the value;
- computation never marks a value verified;
- public reads require `Verified`, explicit `public_consent` and a non-empty
  `public_summary`, matching the observation projection rule. No `Published`
  state is introduced;
- public output contains only metric key, formula version, value, unit, period,
  verification timestamp, input digest and public summary. Raw source records,
  source ids and private metadata stay out of the projection.

### Frontend

Add a typed metric data layer and an `/ops/metrics` screen:

- choose a registered metric and period;
- submit a typed source snapshot and show the resulting draft;
- display formula version, input digest, value, unit and provenance;
- show independent review controls only when the caller may review;
- show the public projection and explain why a draft or non-consented value is
  not public;
- keep Candid option/variant handling out of components, as in the observation
  data layer.

## PR sequence

Each PR is independently reviewable and lands through `develop`.

| Order | Branch / concern | Evidence |
|---|---|---|
| 0 | `docs/icp-phase-3-sprint-plan` — this plan | Merged as #139; final status recorded here |
| 1 | `feat/icp-metric-kernel` — deterministic types, formula registry, two formulas and Python differential fixtures | Merged: 11 Rust unit tests, 1 differential test over 12 Python-generated cases, and 2 fixture-integrity Python tests |
| 2 | `feat/icp-metric-computation` — stable registry/run/value maps, Candid methods, authorization, idempotency and upgrade persistence | Merged: 49 service methods, 72 PocketIC tests, generated bindings; controller-only closed-formula registration, draft computation, exact replay/conflict, validation, member reads, cross-tenant denial, and upgrade persistence |
| 3 | `feat/icp-metric-review-projection` — independent verification and public projection | Merged: 51 service methods, 74 PocketIC tests; self-review/non-member/anonymous denial, exact review replay/conflict, public gates, audit visibility and upgrade persistence |
| 4 | `feat/icp-metric-screen` — typed client and `/ops/metrics` | Merged: 122 Vitest tests, typecheck, lint, build and Orca browser pass; draft computation, independent CLI review and public projection verified, plus bigint idempotency-fingerprint regression coverage |
| 5 | `chore/icp-metric-budgets` — execution and storage measurements | Merged: feature-gated probe and script; compute/verify instruction counts, stable-page growth, cycle deltas and enforced input limits in [metric-budget.md](metric-budget.md) |

Do not combine the kernel, canister authorization and UI into one large PR.

## Acceptance criteria

- The same formula version and canonical input produce the same value and
  input digest across runs and upgrades.
- Approved Python reference cases match exactly, including zero-denominator and
  rounding cases. Any legacy float-rounding difference is documented.
- A computation creates a draft only. The computer cannot verify its own value.
- A different authorized reviewer can verify; anonymous, cross-tenant and
  unauthorized callers are denied with positive controls.
- Public projection fails closed for draft, non-consented or summary-less
  values and exposes no raw source records.
- Stable data, formula versions, runs and review state survive upgrade.
- Execution is bounded and measured. The final PR records instruction/cycles
  costs and the input-size limits used.

## Final verification

- 51 Candid service methods match the canister source and Wasm module.
- 74 PocketIC tests pass; the feature-gated budget probe is ignored in the
  default suite and run separately by `scripts/measure-icp-metric-budget.sh`.
- 122 frontend Vitest tests pass, plus typecheck, lint and production build.
- 12 Python-reference metric cases match the Rust kernel exactly; fixture
  integrity tests fail if the committed JSON drifts from the generator.
- Orca's embedded browser computed a draft, showed the independent review and
  rendered the public projection on the local replica. The pass also caught and
  fixed the bigint idempotency-fingerprint defect.

## Out of scope

- Migrating all 20 legacy calculators or accepting arbitrary formulas.
- EVM/EAS integration, attestation emission or Chain Fusion (Phase 4).
- Governance circles, durable outbox/timers and supervised agents (Phase 5).
- Binary media, production deployment, custom domains and mainnet acceptance.
- ICP-12 Control Plane migration and ICP-13 workflow foundation; they remain
  separate roadmap items rather than hidden scope in this sprint.

## Risks and decisions

| Risk / decision | Handling |
|---|---|
| Python float rounding versus Rust determinism | Fixture-first comparison, explicit half-even mode, no tolerance; document any legacy tie difference. |
| Formula governance | Closed Rust formula registry; controller-only registration; no expression DSL. |
| Source-data provenance | Canonical input digest and bounded source references; public projection excludes raw sources. |
| Scope growth to the legacy catalogue | Two formulas only; additional metrics need separate reviewed PRs. |
| Public over-claiming | `Verified` plus consent and summary; no `Published` state and no attestation. |

## Owner decisions to confirm

1. The two initial metric keys and formula versions.
2. Half-even scale-2 rounding as the canonical metric output contract.
3. `ManageRegistry` for computation, `ReviewEvidence` for independent review,
   and controller-only formula registration.
4. The observation-style public projection rule for metric values.