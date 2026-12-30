# Celo mainnet chain configuration, verification and signer-derivation scope packet (owner approval required)

**Status:** docs-only scope packet prepared 30 Dec 2026 for owner approval.
**No canister deployment, chain configuration, verification call, signer
derivation, resolver `addAttester`, chain transaction, attestation request,
signing, submission or production acceptance is authorized, simulated or
executed by this document.** The owner-confirmed
[Celo mainnet production scope](phase-9-eas-celo-production-scope.md), the
owner-gated [production activation plan](phase-9-eas-celo-production-activation-plan.md)
and the [attester-verification scope proposal](phase-9-eas-celo-attester-verification-scope.md)
remain the controlling records. This packet covers activation-plan steps 4 and
5 only after schema registration (step 2) and the approved canister
deployment/upgrade (step 3) have completed with owner evidence.

## 1. Exact source behavior at the current baseline

All facts below are from `rust/canisters/kokonut-core/src/lib.rs` and the
generated Candid declarations at the current source baseline. Re-verify the
approved deployment head before any execution; a production deployment must
use an owner-approved release head and must not contain legacy EVM secrets.

| Item | Source-enforced behavior |
|---|---|
| Controller-only methods | `configure_attestation_chain(AttestationChainConfigInput)` (update), `verify_attestation_chain()` (update) and `get_attestation_signer()` (update) require an authenticated controller; non-controller callers receive `NotFound` |
| Public read method | `get_attestation_chain_config()` is a query returning the stored config and verification flags with no secrets |
| Stored layout | stable ID `28` holds `AttestationChainConfig`; stable ID `29` holds cached signer state; intents/signed transactions/submissions remain stable IDs `27`/`30`/`31` |
| Configuration input fields | `chain_id`, `rpc_url`, `evm_rpc_canister`, `eas_address`, `schema_registry_address`, `resolver_address`, `resolver_owner`, `eas_code_hash`, `schema_registry_code_hash`, `resolver_code_hash`, `required_confirmations`, `production_mode`, `key_name` |
| Input validation | `chain_id > 0`; non-anonymous `evm_rpc_canister`; `rpc_url` must be `https://`, non-empty host, no whitespace/trimming, no userinfo (`@`), no query (`?`), no fragment (`#`), bounded length; EVM addresses non-zero; each code hash exactly 32 bytes; `required_confirmations` between `1` and `10_000` with no source default; `key_name` one of `test_key_1`, `dfx_test_key`, `key_1`; `production_mode=true` requires `key_name=key_1` |
| Derived schema UID | Configuration stores `schema_uid = metric_schema_uid(resolver_address)` (derived, not proof of registration) and starts with every verification flag false |
| Verification check | `verify_attestation_chain` checks chain ID, EAS/SchemaRegistry/KokonutResolver code SHA-256 hashes, `SchemaRegistry.getSchema(schema_uid)` record (UID, resolver, `revocable=true`, exact `Kokonut Metric` schema text) and `KokonutResolver.owner()` against configured resolver owner. It does **not** check `allowedAttesters(signer)` |
| Verification caching | If stored config already has `verified=true`, verification returns it without another RPC call; changed inputs require deliberate reconfigure plus fresh verification |
| EVM RPC path | Uses custom-chain `multi_request` on the configured EVM RPC canister with the configured public RPC URL; source uses `10_000_000_000` cycles per read, 30-second timeout and 140,000-byte response estimate; it exposes only bounded reads, not arbitrary contract calls |
| Signer precondition | `get_attestation_signer` refuses while `config.verified=false`; derivation path is fixed by source to `["kokonut-attestation-v1", chain_id big-endian bytes]`; callers cannot choose key name or path |
| Signer derivation/result | Derives secp256k1 threshold-ECDSA public key for configured `key_name`, computes Ethereum address from uncompressed SEC1 key (`keccak256` last 20 bytes), caches public key/address/derivation path/chain ID/key name with `pending_intent_id: None`, and returns `AttestationSignerView` |
| Signer cache/conflict | Repeated call returns cached signer when chain/key/path match; if cached state differs and a pending intent exists, derivation is refused; signer state is in stable ID `29` and tested to survive upgrade |
| Public data boundary | The returned config (including `rpc_url`) and signer public key/address are public state; no private key, seed, legacy `.env.sops` key, API key or credential header may enter inputs, state, logs or agent context |

**Authority fact:** `configure_attestation_chain` and
`verify_attestation_chain` do not check `allowedAttesters`; resolver
authorization is a separate later owner-approved Safe action after signer
derivation, followed by explicit read-only `allowedAttesters(signer)=true`
verification (activation-plan step 6). The optional attester-verification
source option in the
[attester-verification scope proposal](phase-9-eas-celo-attester-verification-scope.md)
remains unapproved and is not part of this packet.

## 2. Prerequisites and owner approvals required before execution

All prerequisites must be evidenced before any call; unfilled values remain
`PENDING — owner input`. No agent supplies approval, keys, secrets,
controller identities, `DEPLOY_CONFIRM=yes` or production acceptance.

- [ ] **Schema registration evidence:** owner-approved step 2 registration
      completed and read back with exact `Kokonut Metric` UID
      `0x1730e3bcbd1165c460d3f1b37be6be20598c4cde5f7fadadefa6722fd8a14e7e`,
      resolver `0x6E1502c7a14b45aba5FC420dC92C1E3b38BD79Ad`,
      `revocable=true`, exact schema text, and all seven legacy schema records
      intact.
- [ ] **Deployment/upgrade evidence:** owner-approved step 3 deployment of the
      exact release head completed with recorded head/PR/CI/Security/ICP run
      IDs, Wasm/Candid/frontend hashes, target canister ID, controllers and
      owner-only `DEPLOY_CONFIRM=yes` evidence; confirm no legacy EVM key or
      secret entered source/canister/logs.
- [ ] **Explicit configuration and verification approval:** owner-approved
      execution scope for this exact chain configuration and verification on
      the named target canister, including all `AttestationChainConfigInput`
      values below.
- [ ] **Approved production values:** chain ID `42220`; owner-approved public
      HTTPS RPC endpoint (no credentials/query/fragment/userinfo) and
      fallback/provider boundary; approved EVM RPC canister principal (current
      scope records `7hfb6-caaaa-aaaar-qadga-cai`); EAS
      `0x72E1d8ccf5299fb36fEfD8CC4394B8ef7e98Af92`; SchemaRegistry
      `0x5ece93bE4BDCF293Ed61FA78698B594F2135AF34`; KokonutResolver
      `0x6E1502c7a14b45aba5FC420dC92C1E3b38BD79Ad`; resolver owner Safe
      `0x03779B674CbCBfc0B801c4cAc9DFaC8aACbbD5c5`; the three verified code
      SHA-256 hashes; owner-approved `required_confirmations` (source accepts
      `1..=10_000` but no default is invented); `production_mode=true`;
      `key_name=key_1`.
- [ ] **Policy inputs:** owner-approved confirmation/finality/reorg policy,
      RPC availability/rate-limit/failover boundary, EVM RPC cycles budget/
      headroom/top-up authority, monitoring/incident/recovery ownership and
      independent review inputs per
      [owner input options](phase-9-owner-input-options-proposal.md),
      [owner decision forms](phase-9-owner-decision-forms.md) and
      [readiness inputs](phase-9-readiness-inputs.md).
- [ ] **Execution authority and pending-state check:** named controller
      principal(s) authorized to invoke the controller-only methods, and a
      pre-execution confirmation that no `Approved`/`Signed`/`Submitted`
      attestation intent, signed raw transaction or pending signer state
      exists on the target canister. `configure_attestation_chain` itself does
      not check pending intents; the owner-gated procedure must stop before
      any reconfiguration while such state exists.
- [ ] **Evidence/operator owner:** named operator(s) and evidence record path
      for read-only preflight, calls and post-check observations; public
      addresses/hashes/blocks/response digests only, never secrets or private
      data.

## 3. Required read-only preflight

Before any configuration or verification call, an owner-approved read-only
preflight must record evidence (block number/timestamp, RPC references and
response digests, operator, canister/controller identity; no secrets):

1. Re-verify chain ID `42220`, current block and EAS/SchemaRegistry/
   KokonutResolver code presence and SHA-256 hashes against the approved
   values from an owner-approved endpoint.
2. Re-read `SchemaRegistry.getSchema(0x1730e3bcbd1165c460d3f1b37be6be20598c4cde5f7fadadefa6722fd8a14e7e)`
   and confirm exact UID, resolver, `revocable=true` and schema text; confirm
   all seven legacy schema records remain intact.
3. Read `KokonutResolver.owner()` and confirm `0x03779B674CbCBfc0B801c4cAc9DFaC8aACbbD5c5`;
   read resolver Safe threshold/owners and record the owner's Safe threshold
   review status; read `allowedAttesters` for known addresses (do not assume
   signer yet exists).
4. Confirm the exact deployed canister, controllers, release head
   hashes/run IDs and that `get_attestation_chain_config()` is absent or read
   its current state. If a config already exists and is verified with the same
   values, stop and record it for owner decision rather than assuming a
   no-op; if it differs, require owner-reviewed reconfigure with all pending
   state cleared.
5. Record the exact proposed `AttestationChainConfigInput` values and the
   expected derived `schema_uid`
   `0x1730e3bcbd1165c460d3f1b37be6be20598c4cde5f7fadadefa6722fd8a14e7e`;
   validate that `rpc_url` is a public HTTPS URL with no credentials/query/
   fragment and that no secret appears in any input or log.
6. Confirm the target canister has no pending/signed/submitted attestation
   state and record its current cycles/headroom from owner-approved monitoring.

Any mismatch in chain, code hash, addresses, resolver owner, schema record,
release provenance, unresolved Safe threshold, existing config state or
pending attestation state stops the action for owner review; no call is made.

## 4. Owner-approved execution and evidence

Each call is made manually through the owner-approved controller path and
recorded in the evidence record; this packet authorizes nothing by itself.

1. **Configure:** record owner approval reference and preflight evidence, then
   invoke controller-only `configure_attestation_chain` with the exact
   approved input. Record the returned `AttestationChainConfig` (all
   verification flags false at configuration, derived `schema_uid`,
   `updated_at_ns`, normalized addresses/hashes/URL) and digest of the input
   and response. A validation error means no config was stored; stop and
   preserve evidence.
2. **Verify:** invoke controller-only `verify_attestation_chain`; record the
   returned config with `chain_verified`, `eas_code_verified`,
   `schema_registry_code_verified`, `resolver_code_verified`,
   `schema_verified`, `resolver_verified` and `verified` all true plus
   `updated_at_ns`. Read back with `get_attestation_chain_config()` and record
   the persisted result. Any verification error leaves the config unverified
   and stops; do not proceed to signer derivation.
3. **Derive signer:** invoke controller-only `get_attestation_signer()`; record
   returned `chain_id=42220`, `key_name=key_1`, `derivation_path` matching
   `["kokonut-attestation-v1", 42220 big-endian]`, `public_key` (public data
   only), Ethereum `address`, `pending_intent_id=None` and `updated_at_ns`.
   Record a read-only repeat call if used to confirm the cached signer is
   identical; do not guess or copy any address from legacy keys.
4. **Handoff to separate authorization:** record the derived signer address as
   the public input to a separate owner-approved resolver-owner Safe
   `addAttester(signer)` scope/execution. This packet does not authorize that
   Safe transaction. After separate execution and confirmation, a read-only
   check must record `KokonutResolver.allowedAttesters(signer)=true`, resolver
   owner/code hash still matching and no unauthorized attester changes
   (activation-plan step 6) before any attestation request.
5. Record evidence and update the
   [exact-commit ledger](cutover-and-ledger.md) in the same PR that records
   the evidence, citing exact run IDs/observations for that exact state and
   never repointing historical run IDs.

## 5. Stop, recovery and rollback boundaries

- **Before any call:** missing approval, failed preflight, pending attestation
  state, unresolved Safe threshold review or mismatched provenance stops with
  no state change.
- **Configuration validation error:** `build_attestation_chain_config`
  validates before storing; no new config is written. Stop and require owner
  review before a corrected approved call.
- **Verification failure:** the call returns an error and does not set
  verified flags; the stored config stays unverified. Stop; do not derive the
  signer or authorize the resolver. Correct inputs require owner-reviewed
  reconfigure and fresh verification.
- **Changed inputs/cached verified config:** an already-verified config returns
  early from verification; never assume changed chain/RPC/contract values are
  verified. Deliberate reconfigure resets verification and requires fresh
  verification. Reconfigure only with no pending signer/attestation state
  under owner approval.
- **Signer derivation failure/conflict:** threshold-ECDSA failure or a
  different cached signer with a pending intent is refused; preserve evidence
  and stop. Never retry with a different key/path, inject a legacy key or
  mutate controller/key custody from this packet.
- **Canister upgrade/redeploy:** code/config/signer state must be re-read and
  evidenced after any approved upgrade; if controllers/head changed, re-run
  preflight and owner gates. No automatic rollback, reconfiguration, key
  change, resolver access change, signing, submission or revocation occurs.
- **Unrelated chain/contract change:** stop and re-run preflight before any
  further action; verification values are observations at the evidence block,
  not permanent guarantees.

## 6. Non-claims and related records

This packet is a scope proposal/preparation record only. It does not authorize
or claim canister deployment/upgrade, `configure_attestation_chain`,
`verify_attestation_chain`, `get_attestation_signer`, resolver `addAttester`,
attestation request/sign/submit/reconcile, production key/cycles/controller
custody, independent review completion, production acceptance, legacy deletion
or domain retirement. All owner inputs and gates remain open/PENDING.

Related records: [Celo mainnet production scope](phase-9-eas-celo-production-scope.md),
[Celo mainnet production activation plan](phase-9-eas-celo-production-activation-plan.md),
[schema-registration scope packet](phase-9-eas-celo-schema-registration-scope.md),
[attester-verification scope proposal](phase-9-eas-celo-attester-verification-scope.md),
[owner input options](phase-9-owner-input-options-proposal.md),
[chain operations](chain-operations.md),
[owner decision forms](phase-9-owner-decision-forms.md),
[readiness inputs](phase-9-readiness-inputs.md) and
[exact-commit ledger](cutover-and-ledger.md).
