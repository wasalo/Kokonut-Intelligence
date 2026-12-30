# Celo mainnet resolver Safe `addAttester(signer)` scope packet (owner approval required)

**Status:** docs-only scope packet prepared 30 Dec 2026 for owner approval.
**No resolver change, Safe transaction, `addAttester` call, chain transaction,
canister call or live action is authorized, simulated, signed or executed by
this document. The signer address below is PENDING and must not be guessed.**
The owner-confirmed
[Celo mainnet production scope](phase-9-eas-celo-production-scope.md), the
owner-gated [production activation plan](phase-9-eas-celo-production-activation-plan.md)
and the [attester-verification scope proposal](phase-9-eas-celo-attester-verification-scope.md)
remain the controlling records. This packet covers activation-plan step 6: a
separate owner-approved resolver-owner Safe execution after schema registration
(step 2), approved deployment (step 3) and approved chain configuration,
verification and signer derivation (steps 4–5; see the
[chain configuration and signer scope packet](phase-9-eas-celo-chain-config-and-signer-scope.md)).

## 1. Exact contract and authority facts

Source: `contracts/src/KokonutResolver.sol` and
`contracts/test/KokonutResolver.t.sol`. On-chain observations are at Celo
mainnet block `86609622` from the
[production scope](phase-9-eas-celo-production-scope.md); re-verify at
execution time.

| Item | Confirmed value / source fact |
|---|---|
| Network | Celo mainnet, chain ID `42220` |
| KokonutResolver | `0x6E1502c7a14b45aba5FC420dC92C1E3b38BD79Ad`; verified code SHA-256 `aee2e9696a94e9e5d75f64b3a75d2d3ddb1002a46525b198e03a36f1fb2aa921` at block `86609622` |
| Resolver owner | `0x03779B674CbCBfc0B801c4cAc9DFaC8aACbbD5c5` (Core Team Safe); observed threshold `1-of-3`, nonce `65` at block `86609622` |
| Owner Safe threshold caveat | Owner acknowledged the observed `1-of-3` threshold as a temporary development-velocity choice with a later threshold change planned; owner must review/complete the Safe threshold/owner decision before treating resolver authorization as production custody. This packet does not change the threshold, owners or resolver ownership |
| Resolver authorization gate | `allowedAttesters(address)` public mapping; `onAttest`/`onRevoke` return `allowedAttesters[attestation.attester]`; EAS callbacks require EAS caller; `isPayable()` returns false |
| Existing allowed attesters | Deployer `0x3394C45b5938127EB56603A6051dF26CFAF08C26` = `true`; Core Team Safe = `true` at block `86609622`; verify current state before and after |
| Owner-only mutators | `addAttester(address attester) external onlyOwner` and `removeAttester(address attester) external onlyOwner`; both reject the zero address (`"Zero address"`) and emit `AttesterAdded`/`AttesterRemoved`; non-owner calls revert |
| `addAttester` semantics | Sets `allowedAttesters[attester] = true` and emits `AttesterAdded(address indexed attester)`; the contract does **not** reject an already-allowed address, so a duplicate call would still emit an event. Preflight must stop if the derived signer is already allowed so the owner can decide rather than send a duplicate event |
| Derived signer | **PENDING — not yet derived in production.** The only approved source is controller-only `get_attestation_signer()` on the owner-approved deployed canister after verified chain configuration; the public result records `chain_id`, `key_name=key_1`, fixed derivation path, public key and Ethereum address. Never copy or derive a production signer from the legacy `.env.sops` EVM key |
| Relation to verification | `verify_attestation_chain` verifies chain/code/schema/resolver owner but does **not** check `allowedAttesters(signer)`. Until/unless the owner separately approves and implements a source option in the [attester-verification scope proposal](phase-9-eas-celo-attester-verification-scope.md), activation requires this separate read-only `allowedAttesters(signer)` check after Safe execution |
| Ownership/other calls caveat | `KokonutResolver` inherits OpenZeppelin `Ownable` (owner-only ownership management exists in source) and exposes `removeAttester`. This packet authorizes neither ownership/threshold changes nor `removeAttester`; any such call, or any other resolver call, is a separate owner-approved action and not an automatic rollback |

## 2. Prerequisites and owner approvals required before execution

All prerequisites must be evidenced before any Safe transaction is proposed,
signed or executed; unfilled values remain `PENDING — owner input`. No agent
supplies approval, Safe owner keys/signatures, private keys/secrets,
`DEPLOY_CONFIRM=yes` or production acceptance.

- [ ] **Step 2 evidence:** `Kokonut Metric` schema registered and read back
      with exact UID
      `0x1730e3bcbd1165c460d3f1b37be6be20598c4cde5f7fadadefa6722fd8a14e7e`,
      resolver `0x6E1502c7a14b45aba5FC420dC92C1E3b38BD79Ad`,
      `revocable=true`, exact schema text and all seven legacy schema records
      intact.
- [ ] **Step 3 evidence:** approved production canister deployment/upgrade
      completed with exact release head/PR/CI/Security/ICP run IDs,
      Wasm/Candid/frontend hashes, target canister ID, controllers and
      `DEPLOY_CONFIRM=yes` evidence; no legacy EVM key/secret entered source,
      canister, logs or agent context.
- [ ] **Steps 4–5 evidence:** owner-approved `configure_attestation_chain` and
      `verify_attestation_chain` completed with all verification flags true,
      and controller-only `get_attestation_signer()` recorded the fixed
      `key_1` signer address/public key for chain `42220` on the named target
      canister. Record the signer address here only after that evidence:
      **signer address: PENDING — owner-approved derived result required**.
- [ ] **Explicit resolver authorization approval:** separate owner-approved
      PR/execution scope for the resolver-owner Safe to call
      `KokonutResolver.addAttester(signer)` on Celo mainnet for the exact
      derived signer address, including confirmation that no other resolver
      call, attester change, owner change or threshold change is part of this
      execution.
- [ ] **Safe threshold/owner review:** owner records the threshold/owner
      review outcome for Safe `0x03779B674CbCBfc0B801c4cAc9DFaC8aACbbD5c5`
      (current observed `1-of-3` acknowledged temporary). If unresolved, the
      resolver authorization stops for owner decision; no threshold or owner
      change is made by this packet.
- [ ] **Safe execution authority and tooling:** owner-selected Safe
      proposer/confirmer/executor path, approved Safe tooling/interface,
      exact safeTxHash and calldata verification procedure. Public addresses,
      Safe nonce and transaction evidence only; never private keys, signer
      material, Safe owner secrets or credential-bearing RPC URLs.
- [ ] **RPC/provider and policy inputs:** owner-approved public HTTPS Celo
      mainnet endpoint/fallback boundary; confirmation/finality/reorg policy;
      gas/fee funding and spending authority; monitoring/incident owner;
      operational prerequisites per
      [owner input options](phase-9-owner-input-options-proposal.md),
      [owner decision forms](phase-9-owner-decision-forms.md) and
      [readiness inputs](phase-9-readiness-inputs.md).
- [ ] **No conflicting pending state:** confirm no pending/signed/submitted
      attestation intent or signed raw transaction on the target canister and
      no conflicting Safe transaction at the current Safe nonce; record the
      current Safe nonce before proposing.

## 3. Required read-only preflight

Before proposing any Safe transaction, an owner-approved read-only preflight
must record evidence (block number/timestamp, RPC references/response digests,
operator, Safe nonce; no secrets or private data):

1. Verify chain ID `42220`, code present and KokonutResolver code SHA-256
   matching `aee2e9696a94e9e5d75f64b3a75d2d3ddb1002a46525b198e03a36f1fb2aa921`;
   read `KokonutResolver.owner()` and confirm
   `0x03779B674CbCBfc0B801c4cAc9DFaC8aACbbD5c5`.
2. Read the Safe owners, threshold and nonce and record the owner's
   threshold/owner review reference. Read `allowedAttesters` for the derived
   signer and existing attesters; require signer `false` and record current
   deployer/Safe statuses. If signer is already `true`, stop for owner review
   (do not send a duplicate `addAttester` event).
3. Re-read the `Kokonut Metric` schema record and all seven legacy schema
   records; confirm resolver/revocability/text unchanged from step 2 evidence.
4. Re-read the target canister's `get_attestation_chain_config()` (public) and
   confirm the approved release/config/verified flags match the owner evidence;
   confirm the recorded signer address/public key/chain/key/derivation path
   match the owner-approved `get_attestation_signer()` evidence from step 5
   and no pending attestation state exists.
5. Prepare the proposed Safe transaction in owner-approved Safe tooling for
   display and verification:
   - `to` = KokonutResolver `0x6E1502c7a14b45aba5FC420dC92C1E3b38BD79Ad`;
   - `value` = `0`; `operation` = `CALL` (no delegatecall, multisend or extra
     calls);
   - `data` = ABI-encoded `addAttester(signer)` for the exact derived signer
     address; decode and verify the target function and argument match;
   - Safe nonce = current observed nonce; record the safeTxHash calculated by
     the approved tooling.
   Do not guess the signer address, selector/calldata, fee/gas parameters or
   Safe transaction hash. Fee/gas values come from the owner-approved
   execution path and funding authority; this packet invents no fee/gas policy.
6. Confirm no secrets appear in calldata, RPC URLs, logs or evidence. Record
   any mismatch as a stop condition; no Safe transaction is proposed.

## 4. Owner-approved execution and evidence

1. Owner approves the exact Safe transaction scope, signer address, calldata,
   Safe nonce, threshold review reference, execution authority and evidence
   record. This packet authorizes nothing by itself.
2. Through the owner-approved Safe path, propose/confirm/execute the single
   `KokonutResolver.addAttester(signer)` call according to the current Safe
   threshold and approved process. Record the safeTxHash, Safe nonce,
   proposal/confirmation/execution evidence, executor, Celo transaction hash,
   block number/hash, receipt status, gas used/fee evidence and
   confirmation/finality evidence. Public transaction/Safe evidence only.
3. If the Safe proposal/execution reverts, fails, is rejected or is
   ambiguous/pending, stop and reconcile using read-only Celo and Safe evidence.
   Do not replace, nonce-bump, resubmit or retry blindly without separate
   reviewed owner recovery. A zero-address revert or non-owner rejection means
   the call did not change resolver state; preserve evidence and stop.
4. Post-confirmation read-only verification at the recorded block:
   - `KokonutResolver.allowedAttesters(signer)` is `true`;
   - `KokonutResolver.owner()` remains
     `0x03779B674CbCBfc0B801c4cAc9DFaC8aACbbD5c5`;
   - KokonutResolver code SHA-256 remains unchanged;
   - the `AttesterAdded(signer)` event is present in the transaction receipt/
     logs with the resolver as emitter;
   - existing deployer/Safe attester statuses and all seven legacy schema
     records are unchanged, and no unapproved attester/owner/code change
     occurred;
   - Safe nonce advanced as expected and the Safe transaction matches the
     approved safeTxHash/calldata.
5. Only after this read-only verification passes may the separately
   owner-approved attestation runbook (activation-plan steps 7–10) be
   considered. Record the evidence and update the
   [exact-commit ledger](cutover-and-ledger.md) in the same PR that records the
   evidence, citing exact run IDs/transaction evidence for that exact state
   and never repointing historical run IDs.

## 5. Stop, recovery and rollback boundaries

- **Before proposing:** missing approval, unresolved Safe threshold/owner
  review, failed preflight, signer already allowed, mismatched signer/config,
  wrong Safe nonce or pending attestation state stops with no Safe transaction.
- **Wrong signer/calldata/nonce detected:** stop before execution; never
  broadcast a corrected transaction by reusing or racing the Safe nonce
  without a separately reviewed owner process.
- **Reverted/failed Safe execution:** no resolver state change; preserve
  Safe/Celo evidence and require owner review before any retry or correction.
- **Ambiguous/pending execution:** preserve safeTxHash/transaction evidence,
  reconcile read-only and do not resend with a different nonce or replacement
  transaction without separate reviewed owner approval.
- **Wrong attester added or signer compromised:** stop all attestation
  preparation; any `removeAttester`, correction, rotation, owner change,
  threshold change or Safe execution is a separate owner-approved action with
  its own evidence. No automatic removal, revocation, key change, resolver
  redeploy or rollback is performed by this packet.
- **Resolver owner/threshold/code change or unrelated chain change:** stop,
  re-run preflight and re-confirm allowedAttesters before continuing; do not
  assume the preflight observations remain valid. `verify_attestation_chain`
  caching/verified config does not substitute for this read-only check.
- **No automatic attestation request, signing, submission, reconciliation,
  revocation, schema change, deployment, top-up transfer, key/controller
  mutation or legacy retirement** is performed by this packet.

## 6. Non-claims and related records

This packet is a scope proposal/preparation record only. It does not authorize
or claim signer derivation, resolver `addAttester` or `removeAttester`, any
Safe transaction, resolver ownership/threshold change, chain transaction,
canister configuration/deployment, attestation request/sign/submit/reconcile,
production key/cycles/controller custody, independent review completion,
production acceptance, legacy deletion or domain retirement. All owner inputs
and gates remain open/PENDING.

Related records: [Celo mainnet production scope](phase-9-eas-celo-production-scope.md),
[Celo mainnet production activation plan](phase-9-eas-celo-production-activation-plan.md),
[schema-registration scope packet](phase-9-eas-celo-schema-registration-scope.md),
[chain-config and signer scope packet](phase-9-eas-celo-chain-config-and-signer-scope.md),
[attester-verification scope proposal](phase-9-eas-celo-attester-verification-scope.md),
[owner input options](phase-9-owner-input-options-proposal.md),
[chain operations](chain-operations.md),
[owner decision forms](phase-9-owner-decision-forms.md),
[readiness inputs](phase-9-readiness-inputs.md) and
[exact-commit ledger](cutover-and-ledger.md).
