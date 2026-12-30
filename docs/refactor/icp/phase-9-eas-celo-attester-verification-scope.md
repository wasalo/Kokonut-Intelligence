# Celo mainnet attestation attester-verification scope proposal (owner confirmation required)

**Status:** docs-only scope proposal prepared 29 Dec 2026 for owner
confirmation. **Not implemented, not approved, and not a live-action
authorization.** No source, Candid, bindings, stable ID, deployment, chain
configuration, resolver change, schema registration or live attestation is
changed by this document. The confirmed
[Celo mainnet production scope](phase-9-eas-celo-production-scope.md) and the
owner-gated [production activation plan](phase-9-eas-celo-production-activation-plan.md)
remain the controlling records.

## 1. Problem observed in current source

- `configure_attestation_chain` stores `schema_uid` derived from the resolver
  and starts `verified=false`; `verify_attestation_chain` checks chain ID, EAS/
  SchemaRegistry/KokonutResolver code hashes, the SchemaRegistry schema record
  and the resolver owner, then sets `verified=true`.
- `verify_attestation_chain` **does not check
  `KokonutResolver.allowedAttesters(signer)`**. The resolver's
  `onAttest`/`onRevoke` gate uses `allowedAttesters[attestation.attester]`, so
  an unauthorized signer would fail on-chain even though the chain config is
  verified.
- `get_attestation_signer` requires `config.verified == true` and derives/caches
  the canister threshold-ECDSA signer. Therefore the signer address exists only
  after chain verification, and the resolver owner Safe `addAttester(signer)`
  is necessarily a later, separate owner-approved live action.
- The activation plan therefore requires a separate read-only verification that
  `allowedAttesters(signer)` is true (and resolver owner/code hash still match)
  before any attestation request/sign/submit. Today that check is an off-chain
  operator step with no on-canister query; a manual omission or a later resolver
  revocation/removal of the signer could go unnoticed until submission fails
  on-chain. A resolver owner change alone does not necessarily block submission
  while the signer remains allowed because `onAttest`/`onRevoke` gate only on
  `allowedAttesters[attestation.attester]`, but it changes who controls future
  authorization and may go unnoticed without explicit owner evidence.

## 2. Options for owner confirmation

### Option A — keep external read-only verification only (no source change)

Operator verifies `allowedAttesters(signer)`, resolver owner and resolver code
hash through an approved read-only Celo RPC observation and records the block/
evidence before requesting, signing or submitting an attestation. No core
method, Candid type, state field or budget change.

- **Pros:** zero code/Candid/state change; no new RPC call path; owner controls
  operational checklist.
- **Cons:** manual evidence is easy to omit or become stale after a resolver
  revocation/removal of the signer (and, for governance evidence, a resolver
  owner change); not enforced by the canister before signing or submission.

### Option B1 — add a read-only controller-only status method (proposed)

Add one read-only verification/update method (working name:
`verify_attestation_attester`; exact name/bounds to be confirmed) that:

- is controller-only and requires a stored, `verified=true` chain config and a
  derived/cached signer state (the signer address is never supplied by the
  caller and never guessed);
- performs one bounded read-only EVM RPC call to the configured
  KokonutResolver for `allowedAttesters(signer)`, using the existing public-HTTPS
  RPC configuration and read budget (current source fact: bounded read budget
  in `EVM_RPC_READ_CYCLES`, timeout and response bound; no credential-bearing
  URL/header and no arbitrary contract call);
- also checks/returns the configured resolver owner/code-hash comparison only
  as existing bounded read behavior, or returns a typed result indicating
  `allowed` and config/signer context, with a clear error on wrong resolver,
  ABI decode failure, RPC failure or mismatched signer/config;
- performs **no** transaction, signing, state mutation, top-up, key release or
  resolver mutation (or, if the owner prefers a cached last-checked fact, that
  persistence must be explicitly confirmed as a separate storage field with
  upgrade/replay semantics — not assumed here).

- **Pros:** makes the required check a typed, auditable, controller-only source
  call with deterministic error handling and testability; reduces manual
  omission risk while keeping read-only semantics.
- **Cons:** adds one core service method and Candid response type; requires
  EVM RPC mock/PocketIC tests, Candid/bindings sync, budget measurement and
  review. It would change core method count (currently 264) and likely require
  a new Candid result/record type.

### Option B2 — gate both signing and submission on a fresh attester check

In addition to B1, gate **both** `sign_attestation_intent` and
`submit_attestation_intent` on a fresh successful `allowedAttesters(signer)`
check (the sign call must not return raw transaction bytes when unauthorized,
and the submit call must re-check immediately before broadcast because a
sign-only check can go stale and a submit-only gate still leaves signing
returning raw bytes). Any caching must define freshness/invalidation semantics
or be omitted in favor of a fresh check at each call.

- **Pros:** enforces the check on both canister signing and canister submission
  paths; prevents those calls from succeeding with a revoked/unauthorized
  signer if the RPC check succeeds. This covers the canister submission path
  only: an already-signed raw transaction can still be obtained earlier through
  `get_my_attestation_signature` (callers with `ReadRegistry`, not just
  controllers) and broadcast directly outside the canister. The resolver still
  rejects an unauthorized attestation on-chain, but such a broadcast can incur
  gas. A stronger guarantee would require a separate scope decision on
  raw-transaction access/disclosure.
- **Cons:** changes authorization/write-path behavior and introduces an extra
  RPC dependency and cached-state invalidation semantics (resolver revocation,
  owner change, config update, pending-intent recovery); requires a more
  detailed owner-approved contract and security review. Not recommended for
  initial production activation without reviewer agreement.

## 3. Suggested owner decision (pending)

Owner confirms one option in an owner-authored record/PR:

- [ ] **Option A:** no source change; external read-only verification only
      (activation plan stays as written).
- [ ] **Option B1:** implement only the controller-only read-only status method
      in a later owner-approved PR (recommended if automated verification is
      desired); exact method name, result type and whether any cached state is
      stored remain for that PR's scope confirmation.
- [ ] **Option B2:** implement B1 plus gates on **both**
      `sign_attestation_intent` and `submit_attestation_intent` for the canister
      submission path; raw-transaction access through
      `get_my_attestation_signature` remains unchanged unless separately scoped
      (requires additional owner-approved contract, failure/retry/invalidation
      invariants and review; a partial gate on only one call is not B2).
- [ ] Defer this decision until independent security/cryptographic review
      feedback and production key/controller/recovery decisions are recorded.

No checkbox is pre-checked. If Option B1/B2 is selected, the implementation
will be a separate focused PR with:
- owner-confirmed method/record contract and Candid diff;
- for B2, explicit documentation/tests that gates cover the canister
  sign/submit calls while raw-transaction disclosures through
  `get_my_attestation_signature` remain unchanged unless the owner separately
  scopes an access change;
- controller-only/verified-config/signer-state guards and wrong-owner/code/
  resolver/RPC/ABI failure tests using the existing deterministic EVM RPC mock
  pattern and PocketIC upgrade/state checks where applicable;
- no live chain write, no resolver/Safe change, no schema registration, no
  secret/private-key handling and no new stable ID unless confirmed;
- measured core artifact size within the current owner-approved 8192 KiB
  budget (current reviewed-head core **5,270,612 bytes / 5147.1 KiB** at #517
  reviewed head `6149f152`, run `52468058346`; no budget increase requested);
- exact-head CI/Security/ICP evidence and ledger refresh.

## 4. Non-claims and references

This is a scope proposal only. It does not authorize or claim schema
registration, resolver `addAttester`/`removeAttester`, chain configuration,
deployment, production key/cycles/controller custody, live attestation
submission, independent review completion, production acceptance or domain
retirement. All owner inputs and gates remain open.

Related records: [Celo mainnet production scope](phase-9-eas-celo-production-scope.md),
[Celo mainnet production activation plan](phase-9-eas-celo-production-activation-plan.md),
[chain operations](chain-operations.md),
[owner decision forms](phase-9-owner-decision-forms.md),
[readiness inputs](phase-9-readiness-inputs.md) and
[exact-commit ledger](cutover-and-ledger.md).
