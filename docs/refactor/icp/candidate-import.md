# Candidate import execution (Phase 7 PR11)

**Status:** pure `kokonut-import` dry-run + in-memory execution adapter +
tests. **No live source, credentials, SQL, arbitrary URL, production, legacy
authority switch, permanent dual-write, private/public leak.** Canister +
source adapter are separate.

## Flow

1. `ImportSource` `source_id`, `source_version`, `checksum`, tenant, row_count,
   private flag.
2. `ImportMapping` source kind/id -> target kind/id.
3. `ImportRecord` payload digest + source version.
4. `ImportPlan` bounds + duplicate mapping/record/source identity + source
   version + row_count checks.
5. `ImportDryRun` missing mapping + target conflict; accepted/rejected/
   conflict counts; replay keys; **no writes**.
6. `ImportApproval` independent approver, requester cannot self-approve;
   approval required; rejected/unapproved cannot apply.
7. `ImportStore.apply` only approved + accepted + no reject/conflict;
   **atomic preflight** checks all targets before any write; existing target
   conflict -> no partial writes.
8. `ImportReconciliation` applied count + replay keys + `reconciles`.
9. Rollback requires **original independent approver** + reason; removes
   imported records; writes **tombstones**; no authority switch, no physical
   delete claim, no double rollback.

## Execution adapter limits

- `ImportStore` is an in-memory test adapter. `AppliedImportRecord`,
  `ImportTombstone`, `executions` map.
- `apply` idempotency: plan already executed -> reject; no duplicate effects.
- Rollback checks original independent approver + target tombstones +
  replay keys; preserves source lineage.
- No source connection, source query, credential, SQL, authority switch, or
  production import. Live execution requires owner-approved source + mapping +
  checksum + dry-run + reconciliation + backup + rollback + owner sign-off.

## Tests

- Source/mapping/record validation + duplicate identities.
- Dry-run + conflict + missing mapping + private marker.
- Independent approval + self denied.
- **Atomic apply** no partial writes + conflict.
- Idempotent execution rejection + no duplicate.
- Rollback original approver + tombstones + reconciliation + no double rollback.
- `cargo test -p kokonut-import`; Clippy; fmt; secrets + diff.

## Links

- [Phase 7 plan](phase-7-plan.md)
- [Domain retirement](domain-retirement.md)
