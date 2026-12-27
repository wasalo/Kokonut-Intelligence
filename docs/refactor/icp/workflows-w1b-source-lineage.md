# Workflows W1b outbox source lineage (Phase 9)

**Status:** owner-confirmed Phase 9 W1b defaults recorded 27 Dec 2026;
implemented in core 27 Dec 2026. Workflows + providers remains
evidence-collection / owner decision pending; no production/live/retirement
claim.

## Owner-confirmed contract

- Add optional `source_table: Option<String>` and `source_id: Option<String>`
  bounded 1–120 UTF-8 bytes, trimmed non-empty, serde-default-compatible on
  `OutboxEvent`; both optional absent `None`.
- Preserve fields on exact replay and existing bounded `delivered_at_ns`,
  retry/lease/status, payload digest and delivery semantics unchanged; no raw
  payload, sink tables, channel keys or external effects.
- Internal workflow schedule events set `source_table = "workflow_schedule"` and
  `source_id = run_id`; governance proposal events set
  `source_table = "governance_proposal"` and `source_id = proposal_key`.

## Evidence

- `OutboxEvent::with_source_lineage` validates bounds; `insert_workflow_outbox_event`
  applies lineage to schedule/governance events; Candid/meta and generated TS
  bindings synced; no new service method (233 core methods unchanged).
- Crosswalk fixture `tests/fixtures/icp/workflows_outbox_crosswalk.json` maps
  `clickhouse_outbox` `source_table`/`source_id` and `notification_outbox`
  `source_event_id` to the W1b outbox lineage fields.
- Unit coverage in `rust/crates/kokonut-workflow/src/lib.rs` (bounds/replay) and
  PocketIC assertion in
  `rust/canisters/kokonut-core/tests/upgrade_persistence.rs::workflow_schedule_timer_fires_once_and_replay_does_not_duplicate_event_intent`.
- Local verification: `cargo fmt --all --check`, clippy `-D warnings`,
  `cargo test -p kokonut-workflow` (32 passed), focused upgrade_persistence test
  (1 passed), `check_icp_contract.py` (233 methods), `git diff --check`.
- W3/W4/W5/W6 remain explicitly deferred; G2 live provider OD-08 deferred; G6
  browser OD-02 deferred; no telemetry/reporting or legacy deletion.

## Non-claims

No W3/W4/W5/W6 reopening, raw payload, sink/channel/worker identity, live
provider, reporting/telemetry parity, consumer cutover, production/live action,
legacy deletion or domain retirement is added or claimed.
