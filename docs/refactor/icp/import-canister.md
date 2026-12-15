# Candidate import canister (Phase 7 Completion)

**Status:** separate `kokonut_import` canister + core-delegated authorization +
source-agnostic plans, dry-runs, independent approval, client-receipt apply,
tombstone rollback, reconciliation, audit, paging, upgrade tests, and a typed
control-plane route. **No live source, credentials, SQL, arbitrary URL, target
writes, authority switch, production import, or autonomous agent.**

## Boundary and authority

- `kokonut_core` remains the identity/organization/membership authority.
  `configure_integration_canister(Import, principal)` is controller-only;
  `integration_authorize(Import, organization_id, location_id, principal)` is
  callable only by the configured import canister.
- `kokonut_import` stores the core principal in stable ID **0** and is
  configured with `import_configure_core_canister`.
- Every protected read/write calls core as an inter-canister **update** and
  treats the role as point-in-time. Registered agents are rejected by core
  delegation.
- `ManageGovernance` protects plan creation, dry-run, and apply recording;
  `ReadGovernance` protects reads; `ReviewGovernance` protects independent
  approval/rejection and rollback.
- The source `tenant_scope` must equal the organization id. Plans, dry-runs,
  executions, and tombstones are also location-scoped. Reads filter by the
  requested location.

## Client-mediated apply and rollback

The canister never connects to the source and never writes the target. The
client applies accepted records through existing idempotent target methods,
then supplies one `ImportTargetReceipt` per accepted record. The canister
validates record key, target kind/id, payload digest, and idempotency key for
the complete set before writing one execution record. A missing, duplicate,
or mismatched receipt rejects the whole record; there is no partial execution
record and no distributed ACID claim.

Rollback requires the original independent approver and a reason. The client
supplies target tombstone receipts for the complete applied set; the canister
records tombstones and marks the execution rolled back. Target deletion or
compensation is a client/target responsibility. Double rollback is rejected.

## Stable state

| ID | Contents |
|---:|---|
| 0 | configured core canister principal |
| 1 | import plans and source lineage |
| 2 | dry-run records |
| 3 | execution/reconciliation records |
| 4 | rollback tombstones |
| 5 | idempotency receipts |
| 6 | append-only audit events |
| 7 | audit sequence counter |

All records use `kokonut-storage` versioned CBOR envelopes. IDs are
append-only; no production state migration is claimed. The stable record bound
is checked before insertion.

## Candid surface

- `import_configure_core_canister(principal)` /
  `import_core_canister()`: controller-only core trust configuration.
- `import_create_plan(input, idempotency_key)`: owner-only plan; exact replay
  returns the original; changed input conflicts; duplicate ids reject.
- `import_get_plan` / `import_list_plans`: bounded scoped reads.
- `import_dry_run(input, idempotency_key)`: caller-supplied existing target
  identities; missing mappings and target conflicts are reported without
  writes.
- `import_approve_plan` / `import_reject_plan`: independent reviewer; the
  requester cannot decide their own plan.
- `import_apply(input, idempotency_key)`: records a complete client-supplied
  target receipt set and reconciliation. No target write.
- `import_get_execution` / `import_list_executions`: bounded scoped reads.
- `import_rollback(input, idempotency_key)`: original independent approver +
  reason + complete target receipts; writes tombstones and blocks double
  rollback.
- `import_get_tombstone` / `import_list_tombstones`: bounded scoped reads.
- `import_list_audit(after_sequence, limit)`: controller-only audit.
- `import_storage_state()`: record version bounds.

## Control-plane route

- `/ops/import` is registered in General Operations.
- `VITE_KOKONUT_IMPORT_CANISTER_ID` configures the import canister. The page
  reuses the authenticated core agent; there is no second identity.
- The page creates plans, runs dry-runs with caller-supplied existing target
  identities, shows accepted/rejected/conflict results, records independent
  approval/rejection, records complete client target receipt sets, and shows
  execution/reconciliation/tombstones. The original independent approver can
  record rollback.
- Owner-only create/dry-run/apply controls and self-review controls are hidden
  with explanations. The page never connects to a source, runs SQL, opens a
  URL, writes a target, or switches authority.
- Frontend evidence: import data-mapping/cursor/idempotency/parser tests and
  rendered role/approval/dry-run/reconciliation tests; full frontend
  typecheck, lint, **226 tests**, and production build. Orca Internal Browser
  acceptance remains an aggregate Phase 7 gate; no screenshot claim is made.

## Evidence

- Manifest artifact: `kokonut_import` **975.0 KiB < 4096 KiB**; raw
  **1051.5 KiB**, shrink-only **969.1 KiB**.
- Contract check: **16 service methods** match the Candid source and manifest
  artifact.
- PocketIC installs core + import, configures both trust directions, creates
  organization/location/member, and proves:
  - plan create/replay/conflict, member read, outsider denial;
  - dry-run accepted/rejected/conflict accounting;
  - requester self-approval denial and independent member approval;
  - complete target receipt validation, mismatched receipt rejection, and
    execution reconciliation;
  - rollback restricted to the original approver, tombstones, double-rollback
    denial;
  - audit actions and controller-only audit reads;
  - upgrade persistence for plans, executions, tombstones, and replay
    receipts;
  - revoked member denial and exact replay after re-grant.
- `scripts/ci-icp-pocket-ic.sh` builds, shrinks, metadata-wraps, endpoint
  checks, contract-checks, and tests the import artifact.

## Limits

- No live source connection, SQL, credentials, arbitrary URL, provider, or
  source query.
- No target-canister write, authority switch, permanent dual-write,
  distributed transaction, production import, or owner acceptance.
- No Orca Internal Browser screenshot or interaction claim yet; aggregate
  browser acceptance is still required.
