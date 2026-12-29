# Phase 9 — EAS/Celo production scope (Celo mainnet)

**Status:** owner-confirmed production scope record prepared 28 Dec 2026 under
the [Phase 9 plan](phase-9-pilot-acceptance-plan.md). **This is a scope and
planning record only.** No schema registration, resolver `addAttester`,
canister chain configuration, deployment, live chain write, attestation
submission, production key/cycle/controller custody, independent review
completion, production acceptance or `DEPLOY_CONFIRM=yes` is authorized or
claimed by this document. All existing owner gates remain open.

## 1. Owner directions recorded 28 Dec 2026

- **Production target confirmed:** Celo mainnet, chain ID **42220**, using the
  existing deployed EAS, SchemaRegistry, KokonutResolver and resolver owner
  Safe already recorded for Kokonut. This supersedes the 27 Dec 2026
  testnet/read-only scope-preparation posture for scope recording only; live
  writes remain separately gated.
- **Signer path confirmed:** **ICP-native threshold ECDSA**. The ICP core
  cannot use the `.env.sops` EVM private key; its production attestation path
  uses controller-governed threshold ECDSA (`key_1`) and a canister-derived
  signer address. The `.env.sops` key remains a legacy reference and is never
  imported into the ICP canister, source, CI, logs or agent context.
- **Next step confirmed:** record and plan this production scope only. No
  chain transaction, schema registration, resolver whitelist change, canister
  configuration, deployment or live attestation is authorized now. Each later
  live action requires a separate owner-approved PR/execution approval and the
  configured write scope.

## 2. Read-only production verification (28 Dec 2026)

Read-only checks were performed against Celo mainnet public RPC
`https://forno.celo.org` at block **86609622**. Values below are observed
facts at that block, not a permanent contract guarantee or acceptance claim.
Re-verify code, schema and resolver state at execution time.

| Item | Observed production fact |
|---|---|
| Chain ID | `42220` (Celo mainnet) |
| EAS contract | `0x72E1d8ccf5299fb36fEfD8CC4394B8ef7e98Af92`; code present |
| EAS bytecode SHA-256 | `8f5605b69b5c490472b3753c321858a00ce8629901ee333802231173f352c862` |
| SchemaRegistry contract | `0x5ece93bE4BDCF293Ed61FA78698B594F2135AF34`; code present |
| SchemaRegistry bytecode SHA-256 | `58e6513c5d5a9631b5c900d1aa36eb1b0ebd5a6ff606fa18c6e4c425b1504abe` |
| KokonutResolver contract | `0x6E1502c7a14b45aba5FC420dC92C1E3b38BD79Ad`; code present |
| KokonutResolver bytecode SHA-256 | `aee2e9696a94e9e5d75f64b3a75d2d3ddb1002a46525b198e03a36f1fb2aa921` |
| Resolver owner | `0x03779B674CbCBfc0B801c4cAc9DFaC8aACbbD5c5` (Core Team Safe) |
| Resolver allowed attesters | Deployer `0x3394C45b5938127EB56603A6051dF26CFAF08C26` = `true`; Core Team Safe = `true` |
| Safe observed state | Threshold **1**, nonce 65, owners `0xF7E75e58Dfa8CE8f278444523d8564992F5E5322`, `0x535d64EB74a24883944c9A44c02a2733F929BFFF`, `0x0ea26051F7657d59418da186137141CeA90D0652` |
| `EAS_RESOLVER_ADDRESS` reference | Approved SOPS store `.env.sops` contains `0x6E1502c7a14b45aba5FC420dC92C1E3b38BD79Ad`, matching the source/resolver record |
| `ATTESTER_PRIVATE_KEY` public identity | Derived in memory to deployer address `0x3394C45b5938127EB56603A6051dF26CFAF08C26`; no private key, seed or secret value is printed, copied or recorded |
| Recorded legacy schemas | All seven recorded legacy Kokonut schemas (`kokonut-mrv`, `kokonut-impact`, `kokonut-financial`, `kokonut-harvest`, `kokonut-compliance`, `kokonut-bio-batch`, `kokonut-data-post`) returned with resolver `0x6E1502c7a14b45aba5FC420dC92C1E3b38BD79Ad` and `revocable=true` |
| New ICP `Kokonut Metric` schema | Closed source schema (version 1, revocable) with resolver above computes UID `0x1730e3bcbd1165c460d3f1b37be6be20598c4cde5f7fadadefa6722fd8a14e7e`; `SchemaRegistry.getSchema(uid)` returned the empty tuple, so it is **not registered** at block 86609622 |

**Security observation for owner review:** the Celo Core Team Safe threshold is
observed as **1-of-3**, while repository treasury records describe 2-of-3 on
Gnosis. This is a discrepancy in production custody posture, not a reason to
change chain state in this docs-only record. Owner reviewed this observation
on 28 Dec 2026, acknowledged the current 1-of-3 threshold as a temporary
development-velocity choice, and plans to change the threshold later. No key,
threshold or controller change is made by this record; production
configuration/live-write gates remain open.

## 3. ICP-native production path (source facts and open inputs)

### Source behavior at the current baseline

- `AttestationChainConfig` (stable ID 28) requires explicit `chain_id`,
  `rpc_url`, `evm_rpc_canister`, `eas_address`, `schema_registry_address`,
  `resolver_address`, `resolver_owner`, code hashes, `required_confirmations`,
  `production_mode` and `key_name`; configuration and verification are
  controller-only and require a public HTTPS RPC URL with no credentials or
  API-key headers.
- The core EVM RPC path uses the custom-chain path on the ICP EVM RPC canister
  (`7hfb6-caaaa-aaaar-qadga-cai`); current source budgets `10_000_000_000`
  cycles per read, 30-second timeout and a 140,000-byte response estimate. It
  exposes only bounded chain/code/schema/resolver/receipt checks, not
  arbitrary contract calls or arbitrary JSON-RPC.
- Production mode requires `key_1`; a threshold-ECDSA signer is derived for the
  canister with a fixed derivation path (stable ID 29), and signed transaction
  / submission state uses stable IDs 30–31. The legacy Python
  `ATTESTER_PRIVATE_KEY` is not an ICP signer and must not be imported.
- `required_confirmations` must be explicitly configured between 1 and 10,000;
  no default finality policy is assumed. Celo documentation states Celo L2
  sequencing follows finalized L1 origins with L1-finalization trade-offs
  (roughly two Ethereum epochs, about 12.8 minutes); the production
  confirmation/finality policy still requires owner approval.
- The existing closed metric schema is
  `string metricKey,uint32 formulaVersion,int256 value,uint8 scale,string unit,uint64 periodStartNs,uint64 periodEndNs,bytes32 inputDigest,bytes32 claimDigest`,
  named `Kokonut Metric` version 1, revocable. Its UID above is derived, not a
  registration proof.
- `MetricValueStatus` has `Draft`/`Verified`/`Rejected` (no separate published
  metric status). `request_metric_attestation` accepts a `Verified` metric only
  when it has a non-null value, required period bounds, explicit public consent
  and a non-empty public summary; the caller must hold owner-only
  `PublishAttestation` and differ from the recorded reviewer, and the location
  must belong to the same organization. No private source or summary plaintext
  is written on-chain. The legacy/dashboard "published" wording is not an
  additional core metric transition.

### Inputs still PENDING or separately gated

| Input | Current status |
|---|---|
| Production RPC provider/SLA/failover boundary | Read-only verification used public `https://forno.celo.org`; production provider boundary and availability/rate-limit policy remain PENDING owner input |
| Required confirmations, finality and reorg policy | PENDING owner/reviewer decision; source has no default finality |
| Schema registration | **Not done.** Separate owner-approved live transaction required to register `Kokonut Metric` on Celo mainnet; verify resulting UID via SchemaRegistry before configuration |
| Canister production signer address and resolver authorization | **Not derived or authorized in production.** Target canister deployment/principal and derived signer address PENDING; resolver owner Safe must execute `addAttester(signer)` via separate owner-approved flow; review Safe threshold (observed 1-of-3) first |
| ICP production key/controller custody | PENDING: `production_mode=true`/`key_1` policy, controller inventory/threshold/backup, cycles funding/headroom, top-up authority, recovery procedure |
| Independent security/cryptographic review | PENDING; no review completion or acceptance claimed |
| Backup/restore, canary, rollback, monitoring/alert/incident ownership | PENDING; no production canary/restore/rollback/threshold invented |
| Production deployment/canary and live attestation | **Not authorized.** Separate owner-approved PR, configured write scope and owner-only `DEPLOY_CONFIRM=yes` at actual deployment time required |

## 4. Required sequence before any production live write

The detailed owner-gated checklist and source-enforced dependency order are in
the [Celo mainnet production activation plan](phase-9-eas-celo-production-activation-plan.md).
No live step is authorized by that plan or this scope record.

1. Complete the open owner inputs above (RPC/provider boundary, confirmation/
   finality/reorg policy, production key/controller/cycles/recovery, monitoring
   and independent review, backup/canary/rollback, Safe threshold review).
2. Obtain separate owner approval and execute `Kokonut Metric` schema
   registration on Celo mainnet; verify the returned schema UID, resolver,
   revocability and schema text from `SchemaRegistry.getSchema`.
3. Deploy/authorize the production canister through the approved deployment
   path; controller runs `configure_attestation_chain` with the verified
   production values and `production_mode=true`/`key_1` (requires the schema
   registered in step 2), then `verify_attestation_chain` must pass (chain ID,
   all three code hashes, schema record and resolver owner). This verification
   does not check `allowedAttesters` and must precede signer derivation:
   `get_attestation_signer` requires a verified chain config.
4. Controller derives the canister threshold-ECDSA signer address
   (`get_attestation_signer`); the resolver owner Safe separately authorizes
   that signer address (`addAttester`) through a separately owner-approved
   execution, followed by read-only verification that
   `KokonutResolver.allowedAttesters(signer)` is true and the resolver
   owner/code hash still match.
5. Only then may a separately approved production runbook request, sign,
   submit and reconcile an eligible public metric claim. Confirmation requires
   successful receipt, matching `Attested` event and configured confirmation
   policy; failure/ambiguity never becomes `Confirmed`; no new nonce replaces a
   pending transaction without separate recovery review.
6. Record exact run IDs, module/Wasm/Candid/frontend hashes, transaction
   evidence and observed results; owner records production acceptance
   separately. No agent supplies `DEPLOY_CONFIRM=yes`.

## 5. Non-claims

This scope record verifies public chain state and records owner direction. It
does not authorize or claim schema registration, resolver whitelist changes,
production chain configuration, canister deployment, production key/cycles/
controller custody, independent review completion, backup/restore/canary,
live attestation submission, production acceptance, any private key/secret
handling in the repository, or any legacy domain retirement. Existing owner
gates remain open.
