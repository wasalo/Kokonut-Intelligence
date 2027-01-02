# Celo mainnet attestation attester-verification scope proposal (owner confirmation required)

**Status:** owner-selected **Option B2** recorded 31 Dec 2026; focused
implementation merged in #539
(`4b8f0edfb25476972806270ccdebe8ca0caa2f0a`) after review on exact head
`ca2c4666c0b9ba1965bb1d3cab8ae46bca67acf6` (see §3). **No live-action
authorization is implied.** No deployment, chain configuration, resolver
change, schema registration, key/cycle custody or live attestation is
authorized by this record. The confirmed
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
  review. It would change the core method count (then 264) and likely require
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

## 3. Owner decision recorded and implementation contract

Owner selected **Option B2** on 31 Dec 2026 (owner response to the scoped
B2 proposal): implement B1 plus fresh `allowedAttesters(signer)` gates on
**both** `sign_attestation_intent` and `submit_attestation_intent` for the
canister signing/submission path. Raw-transaction access through
`get_my_attestation_signature` remains unchanged.

- [ ] **Option A:** no source change; external read-only verification only
      (not selected).
- [ ] **Option B1:** implement only the controller-only read-only status method
      (subsumed by selected Option B2).
- [x] **Option B2:** implement B1 plus gates on **both**
      `sign_attestation_intent` and `submit_attestation_intent` for the canister
      submission path; raw-transaction access through
      `get_my_attestation_signature` remains unchanged (selected 31 Dec 2026).
- [ ] Defer this decision (not selected).

### Implemented B2 contract

- **Status method:** controller-only `verify_attestation_attester()` update
  returns `AttestationAttesterStatus { chain_id : nat64; resolver_address :
  text; signer_address : text; allowed : bool }`. It requires a stored
  `verified=true` chain config and a cached signer whose chain/key/fixed
  derivation path match the config; it never derives a signer and never
  accepts a caller-supplied signer address. It performs bounded read-only EVM
  RPC checks through the configured public-HTTPS RPC path for the resolver
  code SHA-256 hash, resolver owner, and `allowedAttesters(signer)` boolean;
  wrong code hash/owner, malformed/non-boolean ABI, missing/mismatched signer
  or RPC/provider failures return typed errors. It performs no transaction,
  signing, persistence/state mutation or resolver mutation; no new stable ID or
  cache field is added. The method is an update only because the bounded EVM
  RPC read is asynchronous.
- **Signing gate:** `sign_attestation_intent` performs a fresh
  `verify_attestation_attester_status` check before reading the nonce/signing
  or returning an already-signed transaction; missing/unauthorized signer or
  mismatched cached signer/transaction returns an error and does not expose raw
  transaction bytes. Fresh signing still derives the threshold-ECDSA signer on
  first use through `get_attestation_signer`; replay of an existing signed
  transaction uses only the cached signer matching the verified chain and never
  derives or replaces it. Gas/fee bounds validation still happens before the
  attester RPC check.
- **Submission gate:** `submit_attestation_intent` performs a fresh check
  immediately before `eth_sendRawTransaction` for non-terminal submissions;
  terminal `Confirmed`/`Failed`/`Reorged` records still return without
  re-broadcast. No caching/freshness exception is used.
- **Unchanged raw-tx disclosure boundary:** callers with `ReadRegistry` can
  still read an already-signed transaction through
  `get_my_attestation_signature` and broadcast it outside the canister; the
  resolver still rejects unauthorized attestations on-chain, which may incur
  gas. A stronger guarantee requires a separate owner-approved access/disclosure
  scope decision.
- **Guard/tests:** controller-only/verified-config/cached-signer guards,
  wrong-owner/wrong-code/RPC/malformed-ABI failure tests, allowed-false status,
  sign refusal/no raw bytes, sign replay refusal, cached-signer mismatch replay
  refusal without derivation or replacement, submit fresh-check refusal before
  broadcast, no persistence on refusal, raw-tx read unchanged, and upgrade
  persistence tests use the existing deterministic EVM RPC mock and PocketIC
  patterns.
- **Candid/bindings and budget:** Candid adds one result type and one service
  method (core **264 → 265** methods); generated TS bindings are refreshed.
  Local manifest-equivalent core artifact is **5,280,974 bytes / 5157.2 KiB**
  (**3034.8 KiB headroom** under the owner-approved 8192 KiB budget; no budget
  increase requested). Merged in #539 (`4b8f0edf`) after independent review on
  exact head `ca2c4666`; reviewed-head runs passed: CI `53048726907`, Security
  `53048726915`, ICP foundation `53048726884` (including `manifest-build` job
  `164273736359`, whose built core module `d628e547…wasm` measured 5,279,775
  bytes; exact-commit ledger row and outcomes recorded through #563).
- **No live action:** no live chain write, resolver/Safe change, schema
  registration, deployment, signing/submission of a production attestation,
  secret/private-key handling or owner acceptance is claimed.

## 4. Non-claims and references

This record includes a focused owner-selected source implementation merged in
#539 only. It does not authorize or claim schema registration, resolver
`addAttester`/`removeAttester`, chain configuration, deployment, production
key/cycles/controller custody, live attestation submission, independent review
completion, production acceptance or domain retirement. All live owner inputs
and gates remain open.

Related records: [Celo mainnet production scope](phase-9-eas-celo-production-scope.md),
[Celo mainnet production activation plan](phase-9-eas-celo-production-activation-plan.md),
[chain operations](chain-operations.md),
[owner decision forms](phase-9-owner-decision-forms.md),
[readiness inputs](phase-9-readiness-inputs.md) and
[exact-commit ledger](cutover-and-ledger.md).
