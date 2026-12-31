# Celo mainnet production canister deployment/upgrade scope packet (owner approval required)

**Status:** docs-only scope packet prepared 30 Dec 2026 for owner approval.
**No canister deployment, install, upgrade, reinstall, cycles top-up, controller
change, schema registration, chain configuration, resolver change, attestation
or production acceptance is authorized, simulated, signed or executed by this
document.** The owner-confirmed
[Celo mainnet production scope](phase-9-eas-celo-production-scope.md), the
owner-gated [production activation plan](phase-9-eas-celo-production-activation-plan.md)
and the [attester-verification scope proposal](phase-9-eas-celo-attester-verification-scope.md)
remain the controlling records. This packet covers activation-plan step 3 only:
the owner-approved production canister deployment/upgrade at an exact release
head after schema-registration evidence (step 2) and before chain configuration,
verification, signer derivation and resolver authorization (steps 4–6).

## 1. Exact source and procedure facts

| Item | Confirmed source fact |
|---|---|
| ICP project manifest | `icp.yaml` lists nine canisters: `kokonut_core`, `kokonut_ops`, `kokonut_forms`, `kokonut_analytics`, `kokonut_strategy`, `kokonut_field`, `kokonut_import`, `kokonut_provider` and `kokonut_frontend` |
| Rust build recipe | Each Rust canister manifest references the checked-in `recipes/rust-wasm-opt.hbs` recipe with Candid metadata, `ic-wasm shrink` and pinned Binaryen 132 `wasm-opt -Oz`; the frontend uses the static-site recipe |
| Budget and contract gates | `recipes/rust-wasm-opt.hbs` enforces the pinned `wasm-opt` version; `scripts/check_icp_contract.py` checks Candid/artifact methods; the repository core Wasm budget is the owner-approved **8192 KiB** gate (not an ICP protocol limit) |
| Verified local deployment path | [Development canister deployment procedure](deployment-procedure.md) records local `icp deploy --environment local` as verified; `icp deploy --mode upgrade --environment local` is verified and stable state survives upgrade; `reinstall` discards state |
| Mainnet path | `deployment-procedure.md` records `icp deploy --environment ic` as **documented, not run**; it requires an owner controller identity and a funded cycles account; controller/cycles policy is ADR-ICP-008 and is owner input |
| Production executor | No ICP production deployment script exists in the repository. `deploy/scripts/deploy-production.sh` and `deploy/scripts/deploy-staging.sh` are legacy/candidate Compose deployment scripts, not the ICP canister deployment path; do not conflate them with canister deployment |
| Upgrade semantics | For any target canister holding state, an upgrade must preserve stable memory/stable IDs; `reinstall` discards state and is not acceptable for a state-holding production canister. Fresh install is permitted only for an owner-confirmed empty/new target |
| Production target set | Target canister IDs, controllers, environment/profile and deployment identity/path are **PENDING — owner input**; no production canister ID or controller identity is assumed here |
| Secrets boundary | Deployment uses owner-held controller identity and cycles authority outside the repository; no private key, seed, credential, `.env.sops` EVM key or secret value may enter source, build artifacts, canister state, logs, evidence records or agent context |

**Important authority distinction:** the deployment step proves code/artifact
provenance and canister lifecycle state only. It does not register the
`Kokonut Metric` schema, verify chain configuration, derive the production
signer, authorize resolver `addAttester`, or authorize any attestation. Those
remain separate owner-gated actions with their own evidence.

## 2. Prerequisites and owner approvals required before execution

All prerequisites must be evidenced before any install/upgrade; unfilled values
remain `PENDING — owner input`. No agent supplies approval, controller identity,
keys, secrets, cycles funding, `DEPLOY_CONFIRM=yes` or production acceptance.

- [ ] **Step 2 evidence:** owner-approved `Kokonut Metric` schema registration
      completed and read back with exact UID
      `0x1730e3bcbd1165c460d3f1b37be6be20598c4cde5f7fadadefa6722fd8a14e7e`,
      resolver `0x6E1502c7a14b45aba5FC420dC92C1E3b38BD79Ad`,
      `revocable=true`, exact schema text and all seven legacy schema records
      intact.
- [ ] **Explicit deployment/upgrade approval:** separate owner-approved
      PR/execution scope naming the exact release head, target canister(s),
      environment/profile, deployment mode (fresh install or upgrade), executor
      path and rollback checkpoint.
- [ ] **Release provenance:** exact release head commit, PR number, CI/Security/
      ICP foundation run IDs, Candid source/generated bindings diff confirmation,
      Wasm module hashes, frontend asset hash and tool versions (Rust toolchain,
      `icp` version, `ic-wasm`, Binaryen 132); artifact sizes within the
      owner-approved 8192 KiB core budget and no unreviewed source delta.
- [ ] **Target and controller inputs:** owner-approved production canister IDs
      for each deployed canister, controller set/threshold/custody per Form 2,
      deployment identity/executor principal, cycles funding/headroom/top-up
      authority and target-network environment values; no private keys,
      identities or secrets in the repository.
- [ ] **Owner-only deployment confirmation:** owner supplies `DEPLOY_CONFIRM=yes`
      at actual deployment time through the approved deployment path; an agent
      never supplies, echoes or substitutes this confirmation.
- [ ] **Operational prerequisites:** owner-approved monitoring/incident owner,
      backup/restore and rollback checkpoint (for an existing state-holding
      canister), canary/drill scope and independent review inputs per
      [activation plan](phase-9-eas-celo-production-activation-plan.md) §3,
      [owner input options](phase-9-owner-input-options-proposal.md),
      [owner decision forms](phase-9-owner-decision-forms.md) and
      [readiness inputs](phase-9-readiness-inputs.md). Missing operational
      prerequisites block activation; they do not authorize deployment.
- [ ] **No-secret check:** confirm no legacy `.env.sops` EVM key, private key,
      seed, credential or secret-bearing environment/header is included in the
      build inputs, canister arguments, logs or evidence. Public canister IDs,
      controllers and artifact hashes only in evidence.

## 3. Required read-only preflight

Before any deployment/upgrade action, an owner-approved read-only preflight
must record evidence (timestamp, tool versions, block/network references where
relevant, operator, public canister/controller identifiers; no secrets):

1. Confirm the exact release head, PR/CI/Security/ICP run IDs, Candid/bindings
   diff, Wasm/Candid/frontend hashes and tool versions match the owner-approved
   deployment scope; confirm the core artifact is within the 8192 KiB gate and
   no unreviewed source delta exists.
2. Read the current target canister state read-only through the approved path:
   canister IDs, module/Wasm hash, controllers, cycles balance/headroom,
   upgrade/status facts and (for an existing state-holding canister) an
   owner-approved state/record/audit checkpoint reference. Record exact
   pre-deployment observations.
3. Verify the owner-approved deployment mode: for any existing state-holding
   canister require upgrade semantics; do not use `reinstall`. Record the
   owner-approved snapshot/backup and rollback reference before mutation.
4. Confirm the approved deployment identity/executor path, environment/profile
   and `DEPLOY_CONFIRM=yes` reference are present; confirm no secret/credential
   appears in the proposed arguments, environment or logs.
5. Confirm schema registration evidence from step 2 is complete and immutable,
   and record the proposed post-deploy read-only verification checks (module
   hash, controllers, state persistence and health/read-only response checks
   approved for the target network).

Any provenance/hash mismatch, missing approval/confirmation, unexpected
canister state, unresolved controller/cycles custody, secret concern or
preflight ambiguity stops with no deployment action.

## 4. Owner-approved execution and evidence

1. Execute the single owner-approved deployment/upgrade through the named
   executor path with `DEPLOY_CONFIRM=yes` supplied by the owner at execution
   time. Record exact command/tool invocation or approved execution reference
   (public metadata only), start/end timestamps, deployment identity public
   principal, environment, target canister IDs, mode and `DEPLOY_CONFIRM=yes`
   evidence reference.
2. Record install/upgrade result per target: canister ID, module/Wasm hash
   observed after deploy, controller set observed after deploy, cycles
   balance/headroom, frontend asset hash/state if deployed, and tool output
   summaries without secrets or private data. For an upgrade, verify stable
   state survived using owner-approved read-only checks (record counts/selected
   public reads and audit/sequence continuity as approved; no private-data
   dump).
3. Perform the owner-approved post-deploy read-only verification: canister
   status/module hash and controllers match the approved scope, expected health
   or read-only calls respond, no unexpected canister/controller/cycles change,
   and no legacy EVM key or secret is present in state/logs/evidence. Any
   mismatch, health failure, state loss, secret concern or ambiguous outcome
   stops.
4. Record evidence and update the
   [exact-commit ledger](cutover-and-ledger.md) in the same PR that records the
   deployment evidence, citing exact run IDs/artifact hashes/observations for
   that exact state and never repointing historical run IDs. Update production
   acceptance only through separate owner decision (this packet does not claim
   it).

## 5. Stop, recovery and rollback boundaries

- **Before execution:** any missing approval/confirmation, failed provenance
  check, unresolved controller/cycles custody, missing backup/rollback
  reference, secret concern or failed preflight stops with no canister change.
- **Failed install/upgrade or failed health check:** preserve deployment logs,
  artifact hashes and observations; do not delete/reinstall the canister, alter
  controllers, top up cycles automatically or retry blindly. Owner decides
  whether to repeat with a new owner-approved execution after cause review.
- **Ambiguous/pending deployment outcome:** preserve the invoked command/result
  and public canister state evidence; reconcile read-only; do not issue a
  replacement install/upgrade, reinstall or controller change without separate
  reviewed owner recovery.
- **Rollback:** an owner-approved rollback to the prior approved release head
  is a separate deployment action with its own approval, artifact provenance,
  compatible-upgrade check and backup/checkpoint evidence. No automatic
  rollback, state discard or data deletion is performed by this packet.
- **Canister deletion/controllers/cycles:** no canister deletion, controller
  replacement, controller transfer, cycles top-up/spend authorization or
  principal change is performed here; those remain separate owner-gated actions
  per ADR-ICP-008 and Form 2.
- **No automatic schema registration, chain configuration, verification,
  signer derivation, resolver `addAttester`, attestation request/sign/submit/
  reconcile, legacy deletion or domain retirement** is performed by this
  packet.

## 6. Non-claims and related records

This packet is a scope proposal/preparation record only. It does not authorize
or claim canister deployment/upgrade, fresh install, reinstall, cycles funding,
controller change, schema registration, chain configuration, signer
derivation, resolver authorization, attestation, production key/cycles/controller
custody, independent review completion, production acceptance, legacy deletion
or domain retirement. All owner inputs and gates remain open/PENDING.

Related records: [Celo mainnet production scope](phase-9-eas-celo-production-scope.md),
[Celo mainnet production activation plan](phase-9-eas-celo-production-activation-plan.md),
[schema-registration scope packet](phase-9-eas-celo-schema-registration-scope.md),
[chain-config and signer scope packet](phase-9-eas-celo-chain-config-and-signer-scope.md),
[resolver-attester scope packet](phase-9-eas-celo-resolver-attester-scope.md),
[attestation-execution scope packet](phase-9-eas-celo-attestation-execution-scope.md),
[attester-verification scope proposal](phase-9-eas-celo-attester-verification-scope.md),
[development canister deployment procedure](deployment-procedure.md),
[owner input options](phase-9-owner-input-options-proposal.md),
[owner decision forms](phase-9-owner-decision-forms.md),
[readiness inputs](phase-9-readiness-inputs.md) and
[exact-commit ledger](cutover-and-ledger.md).
