# Celo mainnet Kokonut Metric schema registration scope packet (owner approval required)

**Status:** docs-only scope packet prepared 30 Dec 2026 for owner approval.
**No schema registration, chain transaction, resolver change, chain
configuration, deployment or live attestation is authorized, simulated,
signed or executed by this document.** The confirmed
[Celo mainnet production scope](phase-9-eas-celo-production-scope.md), the
owner-gated [production activation plan](phase-9-eas-celo-production-activation-plan.md)
and the [attester-verification scope proposal](phase-9-eas-celo-attester-verification-scope.md)
remain the controlling records. Registration is a separate owner-approved live
action under production scope §4 step 2.

## 1. Exact contract and schema facts (source and prior read-only verification)

| Item | Confirmed value / source |
|---|---|
| Network | Celo mainnet, chain ID `42220` |
| SchemaRegistry | `0x5ece93bE4BDCF293Ed61FA78698B594F2135AF34`; verified code SHA-256 `58e6513c5d5a9631b5c900d1aa36eb1b0ebd5a6ff606fa18c6e4c425b1504abe` at block `86609622` |
| Resolver | KokonutResolver `0x6E1502c7a14b45aba5FC420dC92C1E3b38BD79Ad`; verified code SHA-256 `aee2e9696a94e9e5d75f64b3a75d2d3ddb1002a46525b198e03a36f1fb2aa921`; owner Safe `0x03779B674CbCBfc0B801c4cAc9DFaC8aACbbD5c5` |
| EAS | `0x72E1d8ccf5299fb36fEfD8CC4394B8ef7e98Af92`; verified code SHA-256 `8f5605b69b5c490472b3753c321858a00ce8629901ee333802231173f352c862` at block `86609622` |
| Schema name / version | `Kokonut Metric` / version `1` (source constants in `rust/crates/kokonut-attestation/src/schema.rs`) |
| Schema text | `string metricKey,uint32 formulaVersion,int256 value,uint8 scale,string unit,uint64 periodStartNs,uint64 periodEndNs,bytes32 inputDigest,bytes32 claimDigest` |
| Resolver field | KokonutResolver `0x6E1502c7a14b45aba5FC420dC92C1E3b38BD79Ad` |
| Revocable | `true` |
| Derived UID | `keccak256(abi.encodePacked(schema, resolver, revocable))` = `0x1730e3bcbd1165c460d3f1b37be6be20598c4cde5f7fadadefa6722fd8a14e7e` |
| Current registration state | `SchemaRegistry.getSchema(uid)` empty/not registered at block `86609622`; re-verify read-only before any execution |
| Legacy schemas | All seven recorded legacy schemas registered with the same resolver and `revocable=true` at block `86609622`; must remain intact |

Source contract facts (repository `contracts/lib/eas-contracts/contracts/SchemaRegistry.sol`
and `ISchemaRegistry.sol`): `register(string schema, ISchemaResolver resolver,
bool revocable) external returns (bytes32)` derives the UID from
`schema + resolver + revocable`, reverts with `AlreadyExists` if that UID is
already present, emits `Registered(bytes32 indexed uid, address indexed
registerer, SchemaRecord schema)`, and stores an immutable `SchemaRecord`
(`uid`, `resolver`, `revocable`, `schema`). `getSchema(bytes32 uid)` returns
that record. There is no update/delete/deregister function in the interface;
a wrong registration cannot be edited in place.

**Important authority fact:** `SchemaRegistry.register` has no owner/role
guard in the contract; any transaction sender can call it for a new schema.
This packet does **not** select the executor/authority: the owner must name the
approved executor/account and transaction path, and separately approve any
signing/fee/secret handling. The resolver owner Safe is checked by
`verify_attestation_chain` as the resolver owner; resolver `addAttester` is a
separate later action after signer derivation.

## 2. Owner approvals required before this live step

All of these must be recorded by the owner before execution; unfilled values
remain `PENDING — owner input`. No agent supplies approval, `DEPLOY_CONFIRM`,
private keys, gas/fee policy or secrets.

- [ ] **Explicit schema registration approval:** owner-approved PR/execution
      authorization for this exact schema text, name/version, resolver address,
      revocable flag and derived UID on Celo mainnet.
- [ ] **Transaction executor/authority and path:** owner-selected account/
      authority (existing Safe, deployer, or other approved executor) and
      execution tooling; record only public addresses/tx evidence, never
      private keys or secrets. Do not import the legacy `.env.sops` key into
      the ICP canister/source/logs/agent context.
- [ ] **RPC/provider boundary:** owner-approved public HTTPS Celo mainnet
      endpoint and fallback boundary; record URL/digests and rate-limit/SLA
      references; no credential-bearing URLs/headers.
- [ ] **Confirmation/finality and reorg policy:** owner/reviewer-approved
      policy for deciding when this registration transaction is recorded as
      confirmed/finalized; local block depth is not proof of settlement
      finality (see [owner input options](phase-9-owner-input-options-proposal.md)).
- [ ] **Funding/gas/fees and incident/rollback owner:** approved fee/gas
      spending authority and budget, monitoring/incident contact, and
      acknowledgement that schema registration is immutable on-chain and
      cannot be reversed by this packet.
- [ ] **Operational prerequisites:** owner-approved monitoring/incident/backup/
      rollback and independent review inputs per
      [activation plan](phase-9-eas-celo-production-activation-plan.md) §3;
      absence blocks activation but does not by itself authorize any live
      transaction.

## 3. Required pre-execution read-only preflight

Before requesting any transaction, an owner-approved read-only preflight must
record evidence (block number/timestamp, RPC references/response digests,
operator, no secrets/private data):

1. Chain ID `42220` and current block from the approved endpoint.
2. Code present at EAS, SchemaRegistry and KokonutResolver addresses and code
   SHA-256 hashes matching the verified values in §1.
3. Recompute/verify `Kokonut Metric` UID from the exact schema text, resolver
   and `revocable=true`; confirm it equals the expected UID.
4. `SchemaRegistry.getSchema(uid)` returns the empty/not-registered record;
   if it is already registered, stop and verify the exact record against §1
   before any owner decision (do not resend `register`, which would revert
   `AlreadyExists`).
5. Read all seven legacy schema records and confirm resolver/revocability/text
   are unchanged from the recorded production baseline.
6. Read resolver owner and Safe owners/threshold (current observed 1-of-3
   acknowledged temporary by owner; owner decides whether threshold review is
   complete) and `allowedAttesters` for known addresses; record exact block.
7. Record the proposed transaction fields (from, to=SchemaRegistry, value,
   data=ABI-encoded `register(exact schema text, KokonutResolver, true)`),
   fee/gas values supplied by the owner-approved execution path, and the
   expected UID; do not invent a fee/gas policy here.

Any mismatch (chain, code hash, UID, resolver, revocability, schema text,
unexpected existing registration or legacy schema change) stops the action
for owner review; no transaction is sent.

## 4. Owner-approved execution and evidence

1. Owner approves the exact transaction scope and executor; record approval
   reference and exact preflight evidence. This packet authorizes nothing by
   itself.
2. Execute the single `SchemaRegistry.register(schema, resolver, true)` call
   through the owner-approved path. Record transaction hash, block/receipt,
   `Registered` event evidence, registerer/executor, gas used/fee evidence and
   confirmation/finality evidence.
3. If the transaction reverts or the outcome is ambiguous/pending, stop and
   reconcile using read-only RPC evidence. Do not resend with a different
   nonce, replace, or retry blindly without separate reviewed owner recovery.
   `AlreadyExists` means the UID is already present; read back the exact record
   and escalate to the owner rather than attempting replacement.
4. Post-confirmation read-only verification:
   - `getSchema(0x1730e3bcbd1165c460d3f1b37be6be20598c4cde5f7fadadefa6722fd8a14e7e)`
     returns exact UID, resolver `0x6E1502c7a14b45aba5FC420dC92C1E3b38BD79Ad`,
     `revocable=true`, and exact schema text;
   - all seven legacy schema records remain unchanged;
   - record exact block/block hash, transaction hash, event/log evidence,
     RPC references and operator identity in an owner evidence record; no
     secret values or private data.
5. Record the evidence and update the
   [exact-commit ledger](cutover-and-ledger.md) in the same PR that records the
   acceptance evidence, citing exact run IDs/transaction evidence for that
   exact state; never repoint historical run IDs.

## 5. Stop, recovery and rollback boundaries

- **Before sending:** any missing owner approval, failed preflight or
  unexpected existing schema state stops with no chain change.
- **Schema registration is immutable:** the SchemaRegistry interface has no
  update/delete/deregister function. A wrong schema/resolver/revocability
  registration cannot be fixed by editing the record; owner/reviewer must
  decide whether to register a new schema/UID with a separately approved
  action. No agent attempts an on-chain workaround.
- **Reverted transaction:** no schema state change; preserve logs/receipt
  evidence; owner decides whether to retry with a new owner-approved
  transaction after cause review.
- **Ambiguous/pending transaction:** preserve the signed transaction/hash and
  reconcile read-only; no automatic replacement, nonce change or duplicate
  registration attempt without separate reviewed owner recovery.
- **Unrelated chain/contract changes:** stop and re-run preflight; do not
  assume verification values remain valid.
- **No automatic rollback, resolver change, `addAttester`, canister
  configuration, deployment or attestation** is performed by this packet.

## 6. Non-claims and related records

This packet is a scope proposal/preparation record only. It does not authorize
or claim schema registration, a chain transaction, executor/fee/gas policy,
resolver `addAttester`, chain configuration, canister deployment, production
key/cycles/controller custody, live attestation submission, independent review
completion, production acceptance, legacy deletion or domain retirement. All
owner inputs and gates remain open/PENDING.

Related records: [Celo mainnet production scope](phase-9-eas-celo-production-scope.md),
[Celo mainnet production activation plan](phase-9-eas-celo-production-activation-plan.md),
[attester-verification scope](phase-9-eas-celo-attester-verification-scope.md),
[owner input options](phase-9-owner-input-options-proposal.md),
[chain operations](chain-operations.md),
[owner decision forms](phase-9-owner-decision-forms.md),
[readiness inputs](phase-9-readiness-inputs.md) and
[exact-commit ledger](cutover-and-ledger.md).
