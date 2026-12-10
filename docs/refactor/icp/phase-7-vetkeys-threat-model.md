# Phase 7 vetKeys + encrypted-evidence threat model

**Status:** PR1 threat model. **Not a production key policy, independent
cryptographic review, owner acceptance, or permission to ingest private
pilot data.** Builds on [vetKeys feasibility evaluation](vetkeys-evaluation.md)
and ADR-ICP-005.

## Assets

- Private observation source plaintext, private profile attributes, private
  evidence payloads, media where separately approved, plaintext digest,
  ciphertext digest, transport secret key, transport public key, derived
  payload key, vetKD context public key, key-release policy, recovery
  principal, controller identity, organization/membership state.
- Source records, ciphertext, stable payload IDs, audit history, public
  evidence references, idempotency keys, sync receipts, backup/restore
  material, client local state.

## Adversaries + failure modes

- Anonymous or cross-tenant caller enumerating payload IDs, ciphertext, key
  release, or public ciphertext metadata.
- Authenticated caller without `ManageRegistry` / `ReadRegistry` attempting
  upload-key or read-key release, including previous member after revocation.
- Malicious or compromised client modifying context, transport public key,
  ciphertext, AAD, payload ID, digest, or replaying old key requests.
- Malicious controller or compromised controller configuring key policy,
  recovery principal, budgets, ownership transfer, upgrade, or destructive
  operations.
- Compromised recovery principal or device; coerced recovery; lost device;
  stolen transport key; phishing Internet Identity; malicious browser
  extension; XSS/dependency compromise; local storage extraction.
- Rollback of ciphertext/policy/membership to an earlier state; replay across
  organization/payload/rework/upgrade; cross-environment replay.
- Side channels and metadata leakage: size/timing/access patterns, public
  hashes of guessable private data, public summaries, audit subjects, error
  distinctions, caller/tenant inference.
- `test_key_1`/`dfx_test_key` used in production; cycles exhaustion; budget
  policy reset abuse; unintended `key_1` release; management canister failure.
- Backup/restore/export/logging/monitoring paths that bypass authorization or
  reveal plaintext, keys, ciphertexts, or private metadata.

## Trust boundaries

1. **Browser/client:** plaintext, transport secret, derived AES key, decrypted
   source, user authentication, local encrypted queue. Untrusted storage
   surface; no guarantee after compromise.
2. **Internet Identity / canonical origin:** authentication and principal
   derivation; origin changes can change principals. Not a data authorization
   decision.
3. **Canister update/query:** authorization, payload reservation, ciphertext
   digest, policy, audit, stable state, key release, recovery. Replicated
   state is not confidential storage.
4. **vetKD management canister:** derivation under canister/context/input and
   transport public key. Availability + cycles + key-name policy.
5. **Controller/recovery:** policy, upgrades, recovery principal, ownership
   transfer. High-risk; independent controls + audit required.
6. **Backups/logs/exports/monitoring:** separate access + retention; must not
   become a plaintext or key side channel.

## Security properties required

- **Confidentiality:** private payloads only as client-side authenticated
  ciphertext in replicated state; plaintext + payload keys + transport secrets
  never in canister state/Candid/logs. `Private` projection excludes source.
- **Authorization before key release:** current `ManageRegistry`/`ReadRegistry`
  + organization + payload existence + policy + budget; `NotFound` for
  missing/foreign indistinguishable. No anonymous.
- **Context separation:** distinct organization, payload ID, context string,
  domain separator, ciphertext version, environment + key name; no
  cross-organization or cross-environment key reuse.
- **Integrity:** ciphertext digest binds stored evidence; plaintext digest
  checked after decryption; AAD binds org/payload/plaintext digest; malformed
  or wrong context/ciphertext/digest fails closed.
- **Replay/freshness:** new payload ID/ciphertext per revision; old IDs stay
  reserved; idempotency keys scoped + exact replay + changed conflict;
  no silent re-keying.
- **Revocation:** membership/policy removal blocks future release; already
  released plaintext/keys remain compromised on device; no claim of remote
  erasure.
- **Recovery:** named principal + controller attested action + bounded scope +
  audit + independent approval + expiration where policy supports; ownership
  transfer separate; no universal recovery key.
- **Availability:** bounded cycles + per-call/rolling-window budgets + failure
  before derivation; no retry storm; no unbounded ciphertext/work.
- **Auditability:** key releases, policy changes, recovery, ownership
  transfer, upgrades, decrypt failures? Avoid logging plaintext/ciphertext
  secrets. Audit actor, org, payload, action, timestamp, result.

## Required control matrix

| Threat | Required control | Evidence needed |
|---|---|---|
| Cross-tenant key/ciphertext read | current membership/capability + key scope; `NotFound`; payload ID reservation | PocketIC cross-tenant + revoked + anonymous + foreign payload |
| Transport key manipulation | verify management canister response against context public key; canonical input | browser + native/wasm verification + negative vectors |
| Ciphertext/plaintext substitution | AAD + ciphertext digest + plaintext digest + payload identity | tamper tests; wrong key/context/AAD; replay tests |
| Revision replay | fresh payload id/ciphertext; old ids reserved; idempotency conflict | PocketIC rework/replay/upgrade tests |
| Controller/policy abuse | controller-only + independent approval + audit + rate/budget bounds | controller tests + unauthorized + budget tests |
| Recovery abuse | named + scoped + time/operation-bound + approval + audit + separate ownership transfer | recovery denial/expiry + cross-tenant + owner approval |
| Production key misuse | `production_mode` requires `key_1`; fail closed if not configured; target network verification | config tests + target-network owner-run evidence |
| Cycles exhaustion | `cost_vetkd_derive_key` + per-call/window budgets; no unbounded retry | budget tests + no over-budget derivation + alerts |
| Rollback/state divergence | stable policy + migration/version + audit + restore rehearsal | upgrade + rollback + restore tests |
| Metadata/side-channel leakage | minimize public ciphertext metadata + fixed errors + no secret logs | API review + log review + traffic/metadata review |
| Backup/log/export leak | encrypted backups, separate access, retention, redaction, restore tests | backup access audit + restore + no plaintext |
| Client/device compromise | no persistent plaintext, non-exportable keys where possible, session timeout, device revocation, user guidance | browser tests + device/session tests + residual-risk acceptance |

## Key lifecycle requirements

- **Generation:** client transport secret uses platform CSPRNG; payload keys
  derive only through vetKD; no server-generated raw payload keys.
- **Storage:** transport secret + derived AES key non-persistent where
  feasible; encrypted offline queue uses a separately reviewed passphrase
  design; ciphertext + digest + public metadata only in canister.
- **Rotation:** no in-place re-key claim; fresh payload id/ciphertext for
  revisions; policy key change does not re-encrypt old payloads. Any future
  re-encryption is a new reviewed migration with source + destination policy.
- **Revocation:** membership/policy changes block future release; communicate
  residual risk of already-exported plaintext/keys.
- **Recovery:** owner-approved named principal, scoped organization,
  explicit purpose, expiry, independent approval, audit, test restore, and
  documented revocation. No universal recovery key.
- **Destruction:** crypto-erasure + retention/legal hold policy; no claim that
  replicated ciphertext or backups are destroyed by one delete.
- **Environment separation:** test/development/mainnet context + key names +
  canister IDs + origins; production `key_1` only; no cross-environment replay.

## Independent cryptographic review brief

Review must cover protocol composition, not only primitive names:

1. vetKD input/context/domain separation + transport key verification.
2. AES-GCM key derivation, nonce generation, AAD canonicalization, tag
   handling, key/nonce reuse across payloads/revisions/devices.
3. Ciphertext + plaintext digest construction and all comparisons.
4. Authorization/state/policy/idempotency/replay/upgrade interaction.
5. Recovery/controller threat model + ownership transfer + revocation.
6. Browser dependency + XSS + local storage + service worker + offline queue
   + telemetry/logging/backups.
7. Metadata leakage, error oracles, timing/size side channels.
8. Production `key_1` + cycles + target-network behavior + failure modes.
9. Multi-device/concurrency/lost-device/account-recovery semantics.
10. Backup/restore/export + retention/deletion + legal holds.

**Open gates:** independent cryptographer review, owner-approved key + recovery
procedure, target-network verification, production cycle budget, media scope,
retention/legal holds, incident response, backup/restore acceptance. Until
those close, private pilot payloads remain prohibited.

## Acceptance tests for follow-on implementation PRs

- Anonymous, member, former member, cross-tenant, foreign payload, wrong
  context, wrong transport key, wrong AAD, wrong digest, wrong ciphertext,
  wrong nonce, wrong environment, replay, revision, upgrade, policy change,
  budget exhaustion, controller failure, management canister failure,
  recovery principal scope + expiry + revocation, backup/restore/log/telemetry
  leak paths.
- Test vectors are independently reviewed, not only generated by the same
  implementation. Property/fuzz tests for parsing, digest, ciphertext,
  idempotency, replay, state transitions.
- No test prints plaintext, keys, ciphertext, or secrets.

## Explicit non-goals

- Binary media, satellite imagery, video, high-volume sensor streams, private
  profile attributes, or arbitrary private documents in this increment.
- Production key custody, production deployment, mainnet, live provider,
  arbitrary external storage, or owner acceptance.
- Claim of remote erasure, guaranteed deletion, or protection against a
  compromised endpoint after plaintext/key release.
- New cryptographic primitives or hand-rolled cryptography.
