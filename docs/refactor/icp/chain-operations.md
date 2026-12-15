# Chain operations (Phase 7 PR10)

**Status:** pure `kokonut-chain-ops` + tests + read-only observation records
integrated into `kokonut_ops`. **No RPC, provider, signer, private key,
network, transaction submission, arbitrary contract call, live Celo/Gnosis
write, mainnet claim, or production.** Celo is the configured primary EAS
target; Gnosis Moloch treasury governance remains separate from legacy Moloch
v2.

## Records

- `ChainNetwork` `Celo`, `CeloAlfajores`, `Gnosis`, `Sepolia`.
- `ChainConfig` chain_id, opaque `rpc_ref`, finality confirmations, enabled,
  `writes_enabled`, source + version. **No default finality threshold.**
  Writes require an enabled chain and separate owner authorization.
- `ChainReadAllowlist` unique networks + enabled configs; unknown/disabled
  denied.
- `ChainReadOperation` `ReadBlock`, `ReadTransaction`, `ReadAttestation`,
  `ReadContractState`. **No arbitrary contract call**.
- `ChainReadRequest` request ID, network, operation, target, optional block,
  idempotency, source + version; checked against allowlist.
- `ChainReadReceipt` block number/hash, optional state root, confirmations,
  response digest, source + version, observed time. Requires matching
  request + source + requested block + configured finality threshold.
- `ChainFinality` Pending/Confirmed/Finalized. **Finality is derived from
  configured confirmations; no universal finality claim.**
- `ChainReorg` old/new block hashes + reason; same hash rejected.
- `AttestationChainRecord` UID, network, tx hash, block, confirmations,
  `AttestationChainStatus`, source + version, observed time. Detects block
  hash mismatch as reorg; no automatic re-attestation.
- `ChainWritePlan` `SubmitAttestation`, `RevokeAttestation`; payload digest,
  idempotency, requested_by, expiry, independent approver, status. **No
  execute method; approval does not submit a transaction.**
- `ChainWriteStatus` Requested/Approved/Rejected; `authorize_execution`
  checks approved + unexpired but is not a network action.

## Read-only ops integration

The `kokonut_ops` canister now stores the non-duplicate read-only parts of this
kernel in append-only stable IDs **9–11**:

- `ops_configure_chain_read(config, idempotency_key)` creates one immutable
  read config. `writes_enabled` is not accepted; the config is always
  read-only. `rpc_ref` is an opaque reference and is never resolved.
- `ops_list_chain_reads(after_config_id, limit)` is a bounded controller-only
  read.
- `ops_record_chain_receipt(input, idempotency_key)` validates a receipt
  against the stored config, source, requested block, and configured finality.
  It records the request, receipt, derived finality, observer, and timestamp.
  It does not perform an RPC read.
- `ops_list_chain_receipts(after_request_id, limit)` is a bounded
  controller-only read. Exact replay returns the original; changed input
  conflicts; a duplicate request id under a new key rejects.
- `ops_record_chain_reorg(input, idempotency_key)` records old/new block
  hashes and a reason; equal hashes reject.
  `ops_list_chain_reorgs(after_reorg_key, limit)` is bounded.
- All methods are controller-only. Audit actions are
  `ops_chain_config_recorded`, `ops_chain_receipt_recorded`, and
  `ops_chain_reorg_recorded`; replay adds no audit event.
- `AttestationChainRecord` is not duplicated: core Phase 4 attestation
  intents/submissions remain the source of truth. A client may reconcile them
  with these read receipts. `ChainWritePlan` is not integrated; core signing
  and owner-gated submission remain the only write path.

### Artifact evidence

- `kokonut_ops` after the chain observation increment: raw Wasm **1181.4
  KiB**; shrink-only **1088.9 KiB**; manifest artifact **1099.1 KiB <
  4096 KiB**.
- Contract check: **34 service methods** match the Candid source and manifest
  artifact.

## Tests

- Allowlist unknown/disabled/duplicate + chain id/finality/write config.
- Read request network allowlist. Receipt source/response/finality.
- Attestation chain status + reorg detection.
- Write plan independent approval + expiry + no execution.
- `cargo test -p kokonut-chain-ops`; Clippy; fmt; secrets + diff.
- PocketIC `ops_canister`: controller-only config, exact replay, conflict,
  duplicate id, receipt finality, reorg validation, audit, and upgrade
  persistence.

## Live write gate

Owner must separately authorize: chain ID, RPC, signer/controller, contract
addresses + code/ABI, EIP-712/domain/schema/resolver/protocol constants,
finality policy, idempotency, gas/cycle budgets, monitoring, reconciliation,
human disposition, incident/rollback, independent security review, target
network evidence. **No live writes in this PR.**
