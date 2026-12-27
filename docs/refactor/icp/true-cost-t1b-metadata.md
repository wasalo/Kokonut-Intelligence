# True cost T1b ledger metadata implementation (Phase 9)

**Status:** owner-confirmed Phase 9 defaults recorded 27 Dec 2026; bounded T1b
metadata implemented in core 27 Dec 2026. True cost + controls remains
evidence-collection / owner decision pending; no production/live/domain
retirement claim.

## Owner-confirmed scope

- Add optional `source_system: Option<String>` max 100 UTF-8 bytes and
  `source_id: Option<String>` max 255 bytes to `TrueCostEntryInput`/
  `TrueCostEntry`, trimmed non-empty and absent `None`; these are separate from
  existing `source_record`/`source_version` and are not encoded into numeric
  `source_version`.
- Add optional server-recorded `updated_by: Option<Principal>` on
  `TrueCostEntry` (derived from caller on create and transitions; no caller
  input override); existing `updated_at_ns` remains canonical timestamp.
- Keep legacy `metadata`/`source_raw` reference-only/deferred (no raw JSON);
  existing `period_start_ns`/`period_end_ns` remain canonical period and no
  silent observation-date conversion is applied.

## Implementation evidence

- Added optional bounded string fields `source_system`/`source_id` and
  `updated_by` principal to core true-cost records; `record_true_cost_entry`
  validates string bounds and replay/conflict, sets `updated_by` to caller and
  preserves both lineage fields; review/rework/publish transitions preserve
  `source_system`/`source_id` and update `updated_by` to the transition caller.
  No new service method was added (**233 core methods** unchanged); Candid/meta
  and generated TypeScript bindings are synced.
- PocketIC coverage extends
  `rust/canisters/kokonut-core/tests/true_cost_accounting.rs::true_cost_ledger_verified_only_statement_allocation_budget_capital_flow_reserve_reconciliation_replay_paging_upgrade`
  and updates helper inputs; local verification: `cargo fmt --all --check`,
  `cargo clippy --locked -p kokonut_core --tests -- -D warnings`,
  `cargo test --locked -p kokonut_core --test true_cost_accounting` (1 passed),
  contract/retirement fixture checks, frontend typecheck + `trueCostData` Vitest
  (5 passed), tracked-secret scan and `git diff --check`. Manifest artifact
  size/hash and 5120 KiB budget are measured by ICP foundation CI at the
  reviewed head.

## Non-claims

- No `source_raw`/arbitrary metadata, observation-date conversion, float or
  rounding change, new currency, formula, reporting/export/cockpit parity,
  consumer cutover, legacy deletion, domain retirement, production or live
  integration is added or claimed. G2/G3/G4 and reporting scope remain tracked
  separately.
