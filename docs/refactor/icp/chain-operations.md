# Chain operations (Phase 7 PR10)

**Status:** pure `kokonut-chain-ops` + tests. **Read-first records; no RPC,
provider, signer, private key, network, transaction submission, arbitrary
contract call, live Celo/Gnosis write, mainnet claim, or production.** Celo is
the configured primary EAS target; Gnosis Moloch treasury governance remains
separate from legacy Moloch v2.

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

## Tests

- Allowlist unknown/disabled/duplicate + chain id/finality/write config.
- Read request network allowlist. Receipt source/response/finality.
- Attestation chain status + reorg detection.
- Write plan independent approval + expiry + no execution.
- `cargo test -p kokonut-chain-ops`; Clippy; fmt; secrets + diff.

## Live write gate

Owner must separately authorize: chain ID, RPC, signer/controller, contract
addresses + code/ABI, EIP-712/domain/schema/resolver/protocol constants,
finality policy, idempotency, gas/cycle budgets, monitoring, reconciliation,
human disposition, incident/rollback, independent security review, target
network evidence. **No live writes in this PR.**
