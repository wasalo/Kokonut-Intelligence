# Controller custody and recovery (Phase 7 PR7)

**Status:** pure `kokonut-ops::recovery` records + tests. **No key custody,
private key, live controller transfer, execution, canister control, production
acceptance.** Canister + owner procedure are separate.

## Records

- `ControllerPolicy`: `policy_id`, org, controller set, threshold, recovery
  principal, `reason_digest`, configured_by/time, optional expiry, revocation.
  Duplicate/anonymous controllers rejected; threshold >0 and <= controller
  count; policy must be active; revocation.
- `BreakGlassRequest`: `request_id`, org, policy, case digest, requester,
  approvals, allowed `RecoveryAction`, expiry, status. `Requested → Approved →
  Revoked/Executed` (execution is not implemented); rejection. Requires
  independent controller approvals meeting threshold; requester cannot
  approve; duplicate approvals rejected; action allowlist; expiry.
- `OwnershipTransferRequest`: current owner, new owner, reason digest,
  requester, approvals, status, expiry. Requires threshold + independent
  controllers; **does not execute ownership transfer**.
- `RecoveryAction`: `ReadEvidence`, `ReleaseEvidenceKey`, `TransferOwnership`.
  No arbitrary action.

## Security semantics

- Threshold + independent controller approvals; requester cannot approve.
- Policy must be active + same org; request must be unexpired.
- Expiry + revocation block authorization.
- `reason_digest` is 64 hex; private case file stays off-chain.
- `RecoveryRequestStatus` has `Executed` enum value for downstream record
  compatibility only; this crate never executes.
- Existing `kokonut-identity` `RecoveryPolicy` remains the evidence-access
  policy. This module is the operational governance around it.

## Tests

- Controller threshold, duplicate controllers, expiry, revocation.
- Break-glass threshold, requester approval denied, action allowlist,
  expiry, revocation.
- Ownership transfer threshold + no execution.
- `cargo test -p kokonut-ops`; Clippy; fmt; secrets + diff.

## Owner procedure required before production

1. Controller inventory + custody + threshold + conflict-of-interest +
   availability + recovery contacts.
2. Recovery case file schema + off-chain digest + evidence + approval +
   expiry + revocation + incident severity.
3. Break-glass drill + least privilege + logging + alerting + post-incident
   review + independent approvers.
4. Ownership transfer dry-run + membership correction + audit + rollback +
   separate owner approval.
5. Backup/restore + loss-of-controller + compromise + replacement + legal +
   jurisdiction + retention.
6. Production key/controller secret handling; no private keys in repo/CI/
   logs/agent context.

**No live controller transfer, key custody, execution, production, owner
acceptance, or automatic recovery.**
