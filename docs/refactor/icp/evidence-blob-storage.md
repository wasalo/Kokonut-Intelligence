# Evidence blob storage adapter (Phase 7 PR2)

**Status:** pure `kokonut-evidence` manifest/adapter contracts + tests, with
manifest/provider-allowlist records integrated into `kokonut_field`. **No
live storage provider, credentials, arbitrary URL, binary media, plaintext,
private pilot data, automatic pruning, production, or retention policy
acceptance.** The canister stores caller-supplied manifest commitments; it
does not receive or verify ciphertext chunks.

## Scope

- `BlobManifest` binds `blob_id`, client plaintext digest, computed ciphertext
  digest, Merkle root + chunk digests, chunk size/count, total bytes, encryption
  metadata, creation time.
- `EncryptionMetadata` `Aes256Gcm`, opaque `key_ref`, `nonce`, AAD digest.
  No key bytes, nonce generation, primitive, or plaintext.
- `RetentionPolicy` `retain_until_ns`, `jurisdiction`, `legal_hold`, reason.
  `PruneDecision` = `BlockedLegalHold`, `BlockedRetention`, `Eligible`.
  **Eligibility never deletes**; legal hold blocks; no retention window blocks
  forever. No configurable TTL policy implemented.
- `BlobTombstone` records reason + approved_by + timestamp; audit-preserving;
  no physical delete semantics claimed.
- `EvidenceRecord` organization, optional location, evidence ref, source +
  version, manifest, retention, creator; cross-tenant `NotFound`.
- `StorageProviderKind` `CanisterStable`, `EncryptedObjectStore`,
  `ExternalContentAddressed`; `StorageProviderConfig` + allowlist; opaque
  endpoint/credential references only; bounded provider count + blob size;
  unknown/disabled rejected.
- `StorageAllowlist` duplicate rejection; no provider network.

## Tests

`cargo test -p kokonut-evidence`:

- manifest binds chunks + ciphertext + plaintext + Merkle root; tamper +
  wrong chunks fail; chunk counts/bounds; invalid digest/nonce/key refs.
- retention + legal hold blocks pruning even expired; no retention window
  blocks; eligibility does not delete.
- provider allowlist unknown/disabled/duplicate/oversize rejected; no URLs
  fetched.
- cross-tenant + evidence ref authorization; tombstone; invalid chunk size +
  empty + oversize + invalid digest.

## Limits + follow-up

- No binary media capture, chunking implementation in browser, upload
  protocol, resumable upload, encryption, nonce generation, provider SDK, or
  media playback.
- No actual provider selection, credential store, network, retention policy,
  jurisdiction, legal holds, deletion/erasure/backup acceptance, production.
- Future PR requires owner-selected provider + encryption/privacy review +
  client chunking + idempotent upload + version binding + consent +
  cross-tenant + replay + upgrade + measured storage + cost + restore. No
  arbitrary URL/credentials in canister state.

## Links

- [ADR-ICP-006](architecture-decisions.md#adr-icp-006--evidence-blob-storage)
- [vetKeys + encrypted-evidence threat model](phase-7-vetkeys-threat-model.md)
- [Phase 7 plan](phase-7-plan.md)
