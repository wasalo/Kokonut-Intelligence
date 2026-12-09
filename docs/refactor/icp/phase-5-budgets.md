# Phase 5 budgets evidence (PR15)

- **Date:** Wednesday, Dec 09 2026 (system date advanced from Dec 08 at PR15).
- **Base commit measured:** `b3ae1737f1ad166680c9b847764baf13a09ac22c`
  (merged PR14 + PR15 working-tree instrumentation; recorded at measurement
  time; **not** a claim about production, mainnet, or any later merged head).
- **Run ID (local disposable):** `ses_dc1bdc9bfffeAC7kWMFAk8OTLP`, local
  PocketIC run `phase5_budget_probe`, output `/tmp/phase5-budget-final.log`;
  re-measured twice (`/tmp/phase5-budget.log` + `/tmp/phase5-budget-final.log`);
  numbers reproducible + identical on rebuild.
- **CI (GitHub Actions) on exact source head `6e8ac8ba585508a3937182c856c185b97b0a773c`:**
  - `CI` run `48233262672` — `success` (preflight, source-checks, aggregate)
  - `ICP foundation` run `48233262201` — `success` (source-build, manifest-build, `icp`, contract + wasm checks)
  - `Security` run `48233262274` — `success`.
  A ledger-only commit adds no code change; run IDs are not repointed at a
  different code commit; measurements were taken at `6e8ac8ba...`.
- **PR** `#173`.
- **Artifact:** `kokonut_core.wasm`, built
  `cargo build -p kokonut_core --target wasm32-unknown-unknown --release
  --locked --features budget-instrumentation --target-dir
  target/budget-instrumentation`, then `ic-wasm shrink`;
  `KOKONUT_CORE_WASM=...kokonut_core_shrunk.wasm`,
  `POCKET_IC_BIN=target/pocket-ic-bin/pocket-ic`.
- **Repo wasm checks separately** run on `ci-icp-pocket-ic.sh` +
  `check_icp_contract.py` on the normal (non-`budget-instrumentation`)
  release artifact. Contract check **124** (PR15 adds no canister method or
  Candid type); no contract regen needed.
- **Harness:** `scripts/ci-icp-pocket-ic.sh`; PocketIC `new_pocket_ic`;
  `fetch_canister_logs`; `cycle_balance`; `set_test_controller`;
  `pic.upgrade_canister(..., Some(controller))` for >1 MiB chunked wasm;
  `pic.advance_time`; disposable test canister; no production.
- **Instrumentation:** `budget-instrumentation`; `phase5_budget`;
  `api::instruction_counter`; `ic_cdk::stable::stable_size`;
  stable page size 64 KiB. `instructions` = per-call instructions;
  `stable_pages_*` = canister stable-memory pages before/after;
  `stable_pages_delta` = pages added in call; `cycles_*` = PocketIC cycle
  balance `before`/`after` + `cycles_spent`. **No numeric budget threshold
  is invented; these are measurements, not limits; no regression bound
  approved.**

## Command

```sh
cargo build -p kokonut_core --target wasm32-unknown-unknown --release \
  --locked --features budget-instrumentation \
  --target-dir target/budget-instrumentation
ic-wasm target/budget-instrumentation/wasm32-unknown-unknown/release/kokonut_core.wasm \
  -o target/budget-instrumentation/wasm32-unknown-unknown/release/kokonut_core_shrunk.wasm shrink
KOKONUT_CORE_WASM="$PWD/target/budget-instrumentation/wasm32-unknown-unknown/release/kokonut_core_shrunk.wasm" \
POCKET_IC_BIN="$PWD/target/pocket-ic-bin/pocket-ic" \
  cargo test -p kokonut_core --locked --test upgrade_persistence \
    phase5_budget_probe -- --ignored --nocapture
```

## Required measurements (fresh disposable PocketIC; `MAX` collections
created per scenario; all measurements local test acceptance only)

| Label | Operation | `instructions` | `stable_pages_before` | `stable_pages_after` | `stable_pages_delta` | Notes |
|---|---|---:|---:|---:|---:|---|
| `governance_transition_approved` | `approve_governance_proposal` `InReview→Approved`; proposal + receipt + `approve` + event + audit + append-only `ProposalDecision::Approved` + `append_governance_workflow_event`. | 2,660,806 | 1,153 | 1,537 | 384 | Fresh disposable canister + org + member + proposal + submit + review; no required objections/reviews. `stable_pages_delta=+24 MiB` mostly stable-memory bucket initialization on first writes in a scenario, **not** production steady-state per-event cost. |
| `governance_list` | `list_governance_proposals`, `limit=None`, bounded `resolve_page_limit`, tenant `govproposal:{org}:`, `RangeBound::Excluded`, `take(limit+1)`, `scanned`, `has_more`. | 549,616 | 1,537 | 1,537 | 0 | Single matching record + no new persistence; `stable_pages_delta=0`. |
| `timer_recovery` | `recover_workflow_timers` after `advance_time` + `post_upgrade`; `process_due_workflow_schedules`; `rearm_workflow_timer`; `MAX_WORKFLOW_SWEEP=50`; bounded missed-work; atomic schedule + event check. | 339,157 | 1,921 | 1,921 | 0 | Fresh scheduled event already emitted or replay-safe; no new page; timer-only trigger; persisted schedule authoritative. |
| `outbox_replay` | `replay_workflow_outbox_event` `DeadLettered→Pending`, reset attempts + poisoned + terminal + `last_error` + lease, `due_at=now`, namespaced `receipt_key`, audit; consumer idempotency. | 1,602,608 | 1,153 | 1,153 | 0 | `mark_workflow_outbox_poisoned` `DeadLettered` + replay; no duplicate event; no external effect. `stable_pages_delta=0` (pages already allocated); bounded replay per authorized call. |
| `agent_task` | `create_agent_task`; active agent + `GovernanceSnapshotRead` + `GovernanceDraft`; bounded authorized snapshot (`MAX_WORKFLOW_SWEEP`); deterministic local draft; `input_digest`, `output_digest`, `snapshot_digest`, provenance; `Draft`; append-only `TaskCreated`, `DraftGenerated`; `receipt_key`; audit. | 3,740,524 | 2,177 | 2,945 | 768 | `stable_pages_delta=+48 MiB`. Fresh disposable canister scenario + register + org + delegation + task; no external model. Highest instruction count + stable growth in PR15; not an approved hard cap. |
| `agent_task_cycles` (cycle-only) | Same `create_agent_task`; test-side `pic.cycle_balance`. | — | — | — | — | `cycles_before=99,975,616,497,546`, `cycles_after=99,975,604,716,652`, **`cycles_spent=11,780,894`** (PocketIC test-environment cycles; not production cost; cycle balance differs per harness + wasm + replay + warm state). Also `instructions`, stable pages +768 recorded on `agent_task`. |

## `agent_task_cycles` output

```text
phase5_budget label=agent_task_cycles cycles_before=99975616497546 cycles_after=99975604716652 cycles_spent=11780894
```

## Full printed `phase5_budget` output

```text
phase5_budget label=governance_transition_approved instructions=2660806 stable_pages_before=1153 stable_pages_after=1537 stable_pages_delta=384
phase5_budget label=governance_list instructions=549616 stable_pages_before=1537 stable_pages_after=1537 stable_pages_delta=0
phase5_budget label=timer_recovery instructions=339157 stable_pages_before=1921 stable_pages_after=1921 stable_pages_delta=0
phase5_budget label=outbox_replay instructions=1602608 stable_pages_before=1153 stable_pages_after=1153 stable_pages_delta=0
phase5_budget label=agent_task instructions=3740524 stable_pages_before=2177 stable_pages_after=2945 stable_pages_delta=768
phase5_budget label=agent_task_cycles cycles_before=99975616497546 cycles_after=99975604716652 cycles_spent=11780894
```

## Interpretation + limits

- **Disposable/test acceptance only.** No production-readiness, mainnet,
  live-chain, cycle-cost SLA, instruction SLA, stable-size SLA, or approved
  numeric budget claimed.
- `stable_pages_delta` on scenario-specific measurements can include
  `ic-stable-structures` bucket/page allocation on first writes; measure
  steady-state against a pre-populated upgrade snapshot before setting any
  limit. No production capacity claim.
- `governance_transition_approved`, `governance_list`, `timer_recovery`,
  `outbox_replay`, `agent_task` match PR15 required evidence.
- `agent_task_cycles`, `agent_task` `instructions`, `stable_pages` match
  **agent task instruction + cycle + stable-page** requirements.
- `MAX_WORKFLOW_SWEEP`, `MAX`, `resolve_page_limit`, `checked`, `bounded`
  remain hard correctness bounds, not invented perf budgets.
- **No external effects.**
