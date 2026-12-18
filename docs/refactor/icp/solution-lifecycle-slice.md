# Solution lifecycle first slice — identity and discovered events (OD-09)

**Status:** owner-selected first slice, clarified and implemented 18 Dec 2026;
solution lifecycle remains owner-decision pending for the transition graph,
links, gates/evaluations, downstream operations, receipts and legacy runtime
write boundary. The legacy runtime SELECT-only boundary is unchanged. No legacy
script/table/view/evidence is deleted or retired, and no production/live
integration is claimed.

## Owner-selected and clarified contract (17–18 Dec 2026)

Limited to canonical solution identity plus append-only `discovered` lifecycle
events. Transition graph, links, stage gates/evaluations, experiments,
funding, adoption, replication/learning/retirement and operation receipts are
deferred.

### `Solution`

| Field | Core representation | Validation / defaults |
|---|---|---|
| identity | `organization_id`, `solution_key` | stable core IDs, trimmed 1–120 UTF-8 bytes; `solution_key` unique per organization |
| `canonical_key` | required `String` | trimmed, non-empty, max 160 UTF-8 bytes; unique per organization |
| `name` | required `String` | trimmed, non-empty, max 255 UTF-8 bytes |
| `solution_type` | `SolutionType` | required; legacy 9 values: `Practice`, `Policy`, `Technology`, `Service`, `Governance`, `BusinessModel`, `EcologicalIntervention`, `DataProduct`, `Other` |
| `problem_statement` | required `String` | trimmed, non-empty, max 4096 UTF-8 bytes |
| `theory_of_change` | `Option<String>` | optional; trimmed, non-empty, max 4096 UTF-8 bytes |
| `baseline_alternative` | `Option<String>` | optional; trimmed, non-empty, max 4096 UTF-8 bytes |
| `current_stage` | `SolutionStage` | fixed `Discovered` in this slice |
| `reversibility` | `SolutionReversibility` | `High`/`Medium`/`Low`/`Unknown`; optional, defaults to `Medium` |
| `risk_class` | `SolutionRiskClass` | `Low`/`Medium`/`High`/`Critical`; optional, defaults to `Medium` |
| `status` | `SolutionStatus` | fixed `Active` in this slice |
| `supersedes_solution_key` | `Option<String>` | optional; when present must reference an existing solution in the same organization |
| `created_by` / `owner` | `Principal` / `Principal` | both server-set to caller Principal |
| `created_at_ns` / `updated_at_ns` | `u64` / `u64` | server-set; equal at creation |

Duplicate `solution_key` or duplicate same-organization `canonical_key` returns
`AlreadyExists`; a missing `supersedes_solution_key` reference returns
`NotFound`. No update or stage-transition method is added.

### `SolutionLifecycleEvent`

| Field | Core representation | Validation / bounds |
|---|---|---|
| identity | `organization_id`, `event_key`, `solution_key` | `event_key` unique per organization; `solution_key` must reference an existing same-organization solution |
| `to_stage` | `SolutionStage` | fixed `Discovered` |
| `rationale` | required `String` | trimmed, non-empty, max 4096 UTF-8 bytes |
| `evidence_refs` | `Vec<String>` | max 32 refs, each trimmed 1–120 UTF-8 bytes |
| `actor` / `created_at_ns` | `Principal` / `u64` | server-set caller and time |

Events are append-only via owner-only `record_solution_lifecycle_event`;
`create_solution` does not auto-append an event. Duplicate `event_key` returns
`AlreadyExists`.

### Methods, authorization and storage

- `create_solution(input, idempotency_key)`,
  `get_solution(organization_id, solution_key)` query,
  `list_solutions(organization_id, after_solution_key, limit)` query.
- `record_solution_lifecycle_event(input, idempotency_key)`,
  `list_solution_lifecycle_events(organization_id, solution_key:
  Option<String>, after_event_key, limit)` query; optional `solution_key`
  filter uses a per-solution event index so paging remains bounded.
- Writes require `ManageRegistry` and reject registered agents; reads require
  `ReadRegistry` and reject registered agents. Foreign organizations receive
  `NotFound`; create requests participate in receipt replay/conflict
  canonicalization.
- Append-only storage maps: 65 `SOLUTIONS`, 66 `SOLUTION_CANONICAL_KEYS`, 67
  `SOLUTION_LIFECYCLE_EVENTS`, 68 `SOLUTION_EVENTS_BY_SOLUTION`; audit actions
  `solution_created` and `solution_lifecycle_event_recorded`.

## Deferred / out of scope

- Stage transition graph and any non-`discovered` stage; `solution_link`; stage
  gates and gate evaluations; experiments, funding, adoption,
  replication/learning/retirement; operation receipts; legacy runtime/function
  write grants (remain SELECT-only).
- Legacy `originating_scope_type`/`originating_scope_id`, `owner_party_id`,
  `evidence_maturity`, `retired_at`, `retirement_reason`, `from_stage`,
  JSONB `evidence`/`affected_stakeholders`/`resource_commitment`/`rollback_plan`
  and party/staff mapping; formulas, reporting projections, public views,
  migration/import and legacy deletion.

## Evidence (18 Dec 2026)

- `./scripts/ci-icp-pocket-ic.sh` completed with exit 0: all eight
  manifest/contract artifacts valid, **203 core service methods**, full
  Rust/PocketIC suite including two `solution_lifecycle.rs` tests and 143
  upgrade tests (3 ignored).
- Manifest-equivalent `kokonut_core` artifact: **3900.8 KiB** (< 4096 KiB;
  **195.2 KiB** headroom), SHA-256
  `07ff28a344ccc4104009fe62c89a23528a1cd26044b05655ac5555c42e4da463`.
- Frontend `npm run typecheck` and `npm test` passed (247 tests); Python
  contract/evidence/candidate-mapping tests passed; `cargo fmt --all --check`,
  `cargo clippy --locked -p kokonut_core --tests -- -D warnings`,
  `git diff --check` and `scripts/check-tracked-secrets.sh` passed.
