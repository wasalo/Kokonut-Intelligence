# Independent cryptographic and security review package (prepared 27 Dec 2026)

**Status:** review package prepared for owner engagement; **engagement is
deferred by owner direction (27 Dec 2026)** and **no independent cryptographic
or security review has been completed**. No production key/cycle/recovery/
controller custody, confidential pilot payload ingestion, production
deployment/canary/acceptance, live provider/chain action, real-source import,
browser acceptance, legacy deletion or domain retirement is authorized or
claimed. Internal/agent tests and review are engineering evidence only.

## Exact review head and freeze

- **Prepared base (recorded 29 Dec 2026 at #517; source has since advanced
  with owner-selected Option B2 attester verification merged in #539):** the
  hashes below are the #517 merge
  `ffd417c557cfe144d19604b825d6a0a37243fe84` baseline from the original
  package (initial #495 package 27 Dec 2026; prior refreshes followed metrics
  #499, Harvest #504 and outbox/provider #511 work; #515/#517 changed analytics
  source/Candid/bindings and analytics frontend UI). Docs-only changes through
  #552 (`e4bd44e03125e908517e5d8576dab5d2db9fccf8`) leave those listed hashes
  unchanged, but the Option B2 implementation merged in #539
  (`4b8f0edfb25476972806270ccdebe8ca0caa2f0a`) changes
  `rust/canisters/kokonut-core/src/lib.rs` and
  `rust/canisters/kokonut-core/tests/upgrade_persistence.rs`; those two table
  hashes are updated to the current tree and verified against the current
  source, and all listed hashes must be recomputed for the exact review head
  before a reviewer is named. Exact reviewer-frozen head/file hashes and any
  later changes must be recorded by the owner when a reviewer is named;
  recompute at engagement.
- Reviewers must be independent cryptographers/security reviewers with
  protocol-composition scope, not only primitive names. Reviewer name/date/
  exact head/findings/disposition/re-review evidence remain PENDING.
- Until the owner engages reviewers and records findings/disposition,
  production key/cycle use and confidential pilot payload ingestion remain
  prohibited.

## File hashes (SHA-256, current Option B2 source tree at #539; unchanged files from #517 source tree)

| File | SHA-256 |
|---|---|
| `rust/crates/kokonut-identity/src/observation.rs` | `20777b3b746a938bbf1f6d6253acb3b7cc29adc83582519b434c407a744cef7a` |
| `rust/crates/kokonut-identity/src/recovery.rs` | `b1c03bbc2457d7e09105719f083139d471cd1390b414b3f852a90be508c54251` |
| `rust/canisters/kokonut-core/src/lib.rs` | `3b3c98295f4f204f06b4675e6ca059fcd877d207e49d716a034f0e5433492940` |
| `rust/canisters/kokonut-core/tests/upgrade_persistence.rs` | `a9f6662f215b90ed360165e6c3dd7ae8863f04b5cc84fadce5180d48d3e7157c` |
| `rust/canisters/kokonut-ops/src/lib.rs` | `d4a3fce2978cb06a8c563b72ee46e85e59b9080b28cf34007cf6508db840fcfd` |
| `rust/crates/kokonut-policy/src/lib.rs` | `7eeb10b68d3279fa55605b4232128971944c10135a12ba2ae07d7697ce1ff2f2` |
| `apps/frontend/apps/control-plane/src/modules/general-operations/encryptedObservationData.ts` | `7b72214590686560dfbc2c640e70ea069919fec74b7e7d2adc1ba2cfbae56b9c` |
| `apps/frontend/apps/control-plane/src/modules/field-operations/fieldCaptureCrypto.ts` | `c662926d81d52a7a5b1d74d61574e83484b26b0045e94c7f5752c0fe6a18020d` |
| `apps/frontend/apps/control-plane/src/modules/field-operations/fieldCaptureQueue.ts` | `7257ff7cd73842b9614fb7df2083a65fd3aee0f5f5dc4c0c86b117200ccc11cb` |
| `docs/refactor/icp/phase-7-vetkeys-threat-model.md` | `2513f2874fc1a5e5ed7054fffe61343f4f6bbe3f3c70806f28259f5e6b303d1b` |
| `docs/refactor/icp/independent-review-preparation.md` | `eb1220dfb7814c9af50291d1f8296948689655d43aad63493d13bf3df38ebae9` |

Supporting review context: [vetKeys evaluation](vetkeys-evaluation.md),
[Phase 7 vetKeys threat model](phase-7-vetkeys-threat-model.md),
[Phase 9 readiness inputs](phase-9-readiness-inputs.md) and
[owner decision forms](phase-9-owner-decision-forms.md). Historical PR/test
counts in `independent-review-preparation.md` are review inputs only, not
current-run evidence.

## Scope and invariants to challenge

### Encrypted observation replay and key scope

- Exact payload-id/ciphertext/plaintext-digest/idempotency-key reuse; changed
  input conflicts; reserved old payload ids; upload-key derivation not becoming
  a key oracle for unauthorized callers.
- Replay recognition before fresh-payload checks, including completed encrypted
  rework replay; changed reason/target under an existing idempotency key
  conflicts.

### vetKeys protocol and production policy

- `kokonut-observation-payload-v1` context/input domain separation;
  transport-key verification; only transport-encrypted vetKeys leave the
  canister; plaintext, transport secrets and raw payload keys never enter
  canister state or Candid.
- AES-GCM associated data binds organization, payload id and plaintext digest;
  ciphertext/plaintext digest verification; upload/read authorization and
  revocation; `key_1` production policy, per-call/rolling-window cycle
  reservations and upgrade persistence.

### Recovery/controller path

- Controller-only recovery policy; per-organization scoped recovery read/key
  access only while policy exists; no submit/review/rework/membership grant;
  policy clearing/revocation; ownership-transfer membership correction/audit;
  upgrade persistence.
- Off-chain recovery case procedure, recovery principal policy and controller
  custody remain owner design inputs (all PENDING).

### Offline queue

- Passphrase-derived non-exportable key, compensating PBKDF2-SHA-256
  parameters and no passphrase/key persistence; encrypted verifier check
  before use (including empty queue); AES-256-GCM IV/AAD and plaintext digest
  placement; lock/sign-out/reload key discard; stale plaintext migration
  refusal; sync/unlock behavior.
- Owner direction: standard observation sync for the pilot; encrypted-
  observation/vetKeys offline sync and binary media are deferred;
  unrecoverable-passphrase behavior remains PENDING.

### Cross-cutting

- Dependency/XSS/local-storage/service-worker/log/backup/metadata-leakage and
  production target-network failure modes; protocol composition, not only
  primitive names. No private data/secrets in repo/CI/logs/agent context.

## Reproduction commands (engineering evidence only)

```bash
cargo fmt --all --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --locked --workspace
./scripts/ci-icp-pocket-ic.sh
python3 scripts/check_icp_contract.py
cd apps/frontend
npm run typecheck
npm run lint
npm run test
npm run build
```

## Prior attempt and open gates

The external-agent attempt recorded in
[independent-review-preparation.md](independent-review-preparation.md) produced
no review and is not acceptance evidence. Open gates remain: independent
cryptographic review; independent security review; production key/cycle
funding/headroom/migration approval; owner-approved off-chain recovery
procedure/principal policy; controller custody/break-glass/ownership-transfer
procedure; offline unrecoverable-passphrase policy; future end-to-end encrypted
offline sync/binary media; production/mainnet deployment, custom-domain and
physical-device acceptance.

## Non-claims

This package is preparation only. It does not name or engage a reviewer,
complete independent review, approve findings, authorize production or
confidential pilot payload ingestion, or change any existing owner gate.
