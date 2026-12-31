# Phase 9 — Celo mainnet production activation plan (owner-gated)

**Status:** planning-only companion to the owner-confirmed
[EAS/Celo production scope](phase-9-eas-celo-production-scope.md), prepared
29 Dec 2026 under the [Phase 9 plan](phase-9-pilot-acceptance-plan.md).
**No schema registration, resolver `addAttester`, canister chain configuration,
production deployment, live attestation submission, production key/cycle/
controller custody or `DEPLOY_CONFIRM=yes` is performed, authorized or claimed
by this document.** Each live step below requires a separate owner-approved
PR/execution approval and configured write scope. No agent supplies
`DEPLOY_CONFIRM=yes`, private keys, secrets or production acceptance.

This plan records the source-enforced dependency order, required owner inputs,
read-only preflight checks, evidence fields, stop conditions and non-claims for
activating the already confirmed Celo mainnet (`42220`) ICP-native
threshold-ECDSA `key_1` production path. Confirmed addresses, code hashes,
schema UID and observed facts remain in
[EAS/Celo production scope](phase-9-eas-celo-production-scope.md); no numeric
threshold, confirmation policy, key budget or operational SLA is introduced
here.

## 1. Confirmed scope facts and invariants

- **Network:** Celo mainnet, chain ID `42220`.
- **Verified read-only at block `86609622`** (re-verify at execution time):
  EAS `0x72E1d8ccf5299fb36fEfD8CC4394B8ef7e98Af92` (code SHA-256
  `8f5605b69b5c490472b3753c321858a00ce8629901ee333802231173f352c862`),
  SchemaRegistry `0x5ece93bE4BDCF293Ed61FA78698B594F2135AF34` (code SHA-256
  `58e6513c5d5a9631b5c900d1aa36eb1b0ebd5a6ff606fa18c6e4c425b1504abe`),
  KokonutResolver `0x6E1502c7a14b45aba5FC420dC92C1E3b38BD79Ad` (code SHA-256
  `aee2e9696a94e9e5d75f64b3a75d2d3ddb1002a46525b198e03a36f1fb2aa921`);
  resolver owner Safe `0x03779B674CbCBfc0B801c4cAc9DFaC8aACbbD5c5`; allowed
  attesters currently include deployer
  `0x3394C45b5938127EB56603A6051dF26CFAF08C26` and the owner Safe; all seven
  legacy recorded schemas registered with the resolver and `revocable=true`;
  new `Kokonut Metric` schema UID
  `0x1730e3bcbd1165c460d3f1b37be6be20598c4cde5f7fadadefa6722fd8a14e7e` is
  **not registered**.
- **Signer path:** ICP-native threshold ECDSA `key_1`; production mode requires
  `production_mode=true` and `key_name=key_1`. The legacy `.env.sops`
  `ATTESTER_PRIVATE_KEY` is never imported into the ICP canister, source,
  CI, logs or agent context; its public identity is not an ICP signer.
- **Resolver Safe:** observed threshold `1-of-3` at the verification block was
  acknowledged by the owner as a temporary development-velocity choice with a
  later threshold change planned; no Safe change is made by this plan. The
  owner must review the threshold/owners before treating resolver authorization
  as production custody.
- **Core state/methods:** attestation chain config, signer, signed transaction,
  submission/reconciliation state live in existing stable IDs 27–31; relevant
  controller-only methods are `configure_attestation_chain`,
  `verify_attestation_chain`, `get_attestation_signer`,
  `sign_attestation_intent`, `submit_attestation_intent`,
  `reconcile_attestation_intent`; publisher method is
  `request_metric_attestation`; read helpers include
  `get_attestation_chain_config`, `get_my_attestation_intent`,
  `list_my_attestation_intents`, `get_my_attestation_signature` and
  `get_my_attestation_submission`.

## 2. Source-enforced dependency order

The following ordering comes from the current core source and corrects any
assumption that the signer can be derived before chain verification:

1. **Schema registration must precede `verify_attestation_chain`.**
   `configure_attestation_chain` derives `schema_uid = metric_schema_uid(resolver)`,
   stores the configured addresses/hashes and starts unverified. It requires a
   public HTTPS RPC URL with no credentials or API-key headers and an explicit
   bounded `required_confirmations` value (no source default). Tests or local
   values are not production inputs.
2. **`verify_attestation_chain` verifies configuration against chain state.**
   It is controller-only, reads chain ID, the three contract code hashes, the
   SchemaRegistry schema record (`schema_uid`, resolver, `revocable=true`,
   exact `Kokonut Metric` schema text) and the resolver owner. It **does not
   check `allowedAttesters(signer)`**. A cached `verified=true` config returns
   early; reconfigure deliberately if any input changes. Any mismatch leaves
   the config unverified and stops activation.
3. **Signer derivation requires a verified chain config.**
   `get_attestation_signer` is controller-only and rejects while
   `config.verified` is false. It derives and caches the fixed path
   secp256k1 threshold-ECDSA signer for the configured chain/key. Therefore
   schema registration and configure+verify must complete before the canister
   signer address exists, and resolver `addAttester(signer)` must be a later,
   separate owner-approved live action.
4. **Allowed-attester verification must be explicit before submission.**
   Because `verify_attestation_chain` does not check `allowedAttesters`,
   activation requires a separate read-only verification that
   `KokonutResolver.allowedAttesters(signer)` is `true` (and that the resolver
   owner and code hash still match) before any attestation submission. Source
   Option B2 adds controller-only `verify_attestation_attester()` and fresh
   checks on both `sign_attestation_intent` and `submit_attestation_intent`;
   these are source guards only, not live chain state or owner acceptance.
5. **Attestation intent eligibility is source-enforced.**
   `request_metric_attestation` requires owner-only `PublishAttestation`, a
   `Verified` metric value (no separate Published metric status), non-null
   value, required period start/end bounds, explicit public consent, non-empty
   public summary, a location belonging to the same organization, and a
   publisher distinct from the recorded metric reviewer. The intent is
   content-addressed from the claim digest; changed input under the same
   idempotency key conflicts.
6. **Signing and broadcast are separate controller steps.**
   `sign_attestation_intent` requires a verified chain config and an `Approved`
   intent matching the configured chain/EAS/resolver/schema, accepts
   controller-supplied gas/fee bounds with no source defaults, derives/caches
   the signer, binds the data digest and persists the exact signed raw
   transaction before any broadcast. Only one unresolved pending signer intent
   is allowed at a time. `submit_attestation_intent` is the only step that
   submits the stored raw transaction; retries reuse the same raw bytes.
   Ambiguous submission is never retried with a new nonce without separate
   reviewed recovery.
7. **Confirmation requires receipt, configured depth and expected EAS event.**
   `reconcile_attestation_intent` checks the receipt transaction hash,
   destination EAS, sender signer address, receipt status, configured
   confirmation depth and expected `Attested` event matching schema/attester;
   it records `attestation_uid` only after those checks. Missing receipt after
   confirmation becomes `Reorged`, unexpected/failing receipt becomes `Failed`
   or `Ambiguous`, and no state becomes `Confirmed` by inference. Confirmation
   depth is a local block-depth check; it is an owner-approved policy and is
   not automatically proof of Ethereum/Celo settlement finality (see
   [owner input options](phase-9-owner-input-options-proposal.md)).
8. **Public projection and evidence remain separate.** On-chain data contains
   only the fixed schema fields/digests; private source, private evidence,
   secrets and raw records never enter on-chain data, repository logs or agent
   context. Independent proof verification and production/domain acceptance
   remain separate owner gates.

## 3. Owner approval gates before any live step

All of the following must be recorded by the owner before the corresponding
step; unfilled values remain `PENDING — owner input`:

1. **Inputs and review:** Form 1 operational/threshold/monitoring/backup/
   canary/rollback/reviewer inputs, Form 2 production key/cycles/controller/
   recovery/offline decisions, Form 4 RPC/provider/finality/reorg/monitoring
   inputs and the independent security/cryptographic/domain/operations review
   findings/disposition. No agent invents numeric thresholds, budgets, SLA,
   RPO/RTO or finality values.
2. **Schema registration approval:** separate owner-approved PR/execution
   approval for registering `Kokonut Metric` on Celo mainnet, including the
   exact schema text, resolver, revocability and verification of the returned
   UID. Registration remains not performed until this approval.
3. **Canister deployment/upgrade approval:** exact release head, required
   CI/Security/ICP run IDs, module/Wasm/Candid/frontend hashes, target canister
   and controllers, and owner-only `DEPLOY_CONFIRM=yes` supplied at actual
   deployment time.
4. **Resolver authorization approval:** separate owner-approved execution for
   the resolver owner Safe to execute `addAttester(signer)` (and Safe threshold/
   owner review). The signer address is derived only after verified chain
   configuration; it is never guessed or copied from the legacy EVM key.
5. **Live attestation approval:** separate owner-approved PR/execution for one
   eligible public metric attestation, including the selected organization/
   location/metric value, publisher/reviewer separation, owner-selected gas/
   fee bounds, confirmation policy and monitoring/incident owner. No agent
   supplies approval, signing bounds or confirmation.

## 4. Step-by-step activation plan and evidence

Each step is manually owner-gated; no command here executes a live write. Record
exact inputs, observations, failures and approvals in an owner evidence record
without secrets or private source data.

| Step | Action (owner-gated) | Required verification / evidence before continuing | Stop condition |
|---|---|---|---|
| 0 | Record owner approvals from §3; confirm target network, RPC/provider/failover, finality/confirmation policy, Safe threshold review, controllers/cycles/key custody, monitoring/incident/backup/rollback and independent review inputs | Owner-authored record/PR referencing [forms](phase-9-owner-decision-forms.md), [readiness inputs](phase-9-readiness-inputs.md), [options](phase-9-owner-input-options-proposal.md) and review package; every live step has its own approval and write scope | Any missing approval/input, unresolved Safe threshold or unstaged review blocks the live step |
| 1 | Read-only preflight against Celo mainnet from an approved endpoint; no transaction | Record block number/timestamp, chain ID `42220`, EAS/SchemaRegistry/KokonutResolver addresses and code hashes, resolver owner and Safe threshold/owners, `allowedAttesters` for deployer/Safe/current status, all seven legacy schema records, derived `Kokonut Metric` UID and its empty `getSchema` result; record RPC URL/response digests and operator | Any chain/code/address/owner/schema mismatch or already-registered unexpected schema state stops activation for owner review |
| 2 | Owner-approved `Kokonut Metric` schema registration on Celo mainnet via the separately approved owner path ([schema-registration scope packet](phase-9-eas-celo-schema-registration-scope.md)) | Record transaction hash, block/receipt/confirmation evidence, executing authority and schema registration result; read back `SchemaRegistry.getSchema(0x1730e3bcbd1165c460d3f1b37be6be20598c4cde5f7fadadefa6722fd8a14e7e)` and verify exact UID, resolver `0x6E1502…`, `revocable=true` and exact schema text; confirm all legacy schema records remain intact | Transaction failure/ambiguity, UID mismatch, wrong resolver/revocability/text or any unrelated schema change stops before configuration |
| 3 | Deploy or upgrade the approved production canister at the owner-approved release head ([production deployment scope packet](phase-9-eas-celo-production-deployment-scope.md)) | Record exact head/PR/CI/Security/ICP run IDs, Wasm/Candid/frontend hashes, tool versions, canister ID, controllers and `DEPLOY_CONFIRM=yes` evidence; verify upgrade/state and that no legacy EVM key or secret entered source/canister/logs | Any provenance/hash mismatch, missing approval, secret exposure concern or failed deploy stops; no production claim from deployment alone |
| 4 | Controller-only `configure_attestation_chain` with verified production values, then `verify_attestation_chain` ([chain-config and signer scope packet](phase-9-eas-celo-chain-config-and-signer-scope.md)) | Record exact input values (chain ID, public HTTPS RPC, EVM RPC canister, EAS/SchemaRegistry/resolver addresses, resolver owner, three code hashes, owner-approved `required_confirmations`, `production_mode=true`, `key_name=key_1`); record config query result with all `*_verified`/`verified` flags true and verification timestamp | Any verification error (chain ID/code hash/schema/resolver owner) leaves config unverified and stops; do not proceed to signer or addAttester |
| 5 | Controller-only `get_attestation_signer` to derive/caches the canister threshold-ECDSA signer ([chain-config and signer scope packet](phase-9-eas-celo-chain-config-and-signer-scope.md)) | Record signer address, public key (public data only), chain/key/derivation path and timestamp; confirm no secret or legacy key is involved; owner separately approves resolver-owner Safe `addAttester(signer)` execution and records Safe transaction/execution evidence | Derivation failure, pending-intent conflict or signer/config mismatch stops; no guessed signer and no legacy deployer key import |
| 6 | After owner-approved resolver Safe `addAttester(signer)` execution, read-only verify resolver state ([resolver-attester scope packet](phase-9-eas-celo-resolver-attester-scope.md)) | Query/observe `allowedAttesters(signer)=true`, resolver owner still matches, code hash still matches and no unauthorized attester change; optionally record controller-only `verify_attestation_attester` status under owner-approved execution evidence; record exact block/transaction/evidence; this is separate from `verify_attestation_chain` which does not check allowed attesters; Option B2 source also re-checks fresh before sign/submit | `allowedAttesters(signer)` false, wrong resolver owner/code, or unapproved attester change stops before any attestation request |
| 7 | Owner publisher calls `request_metric_attestation` for one eligible value ([attestation-execution scope packet](phase-9-eas-celo-attestation-execution-scope.md)) | Verify metric is `Verified`, value non-null, period bounds present, `public_consent=true`, non-empty `public_summary`, location belongs to same organization, publisher holds owner-only `PublishAttestation` and differs from metric reviewer; record intent id, claim digest, schema UID, chain/EAS/resolver, status `Approved`, audit/replay evidence; confirm no duplicate conflict | Ineligible/incomplete metric, same-person reviewer/publisher, missing consent/summary/period, wrong org/location or conflict stops; never weaken eligibility |
| 8 | Controller-only `sign_attestation_intent` with owner-approved gas/fee bounds | Record signing request bounds, signer address, nonce, data digest matching intent's `eas_data`, signing hash, transaction hash, destination EAS and signed-at time; confirm no broadcast occurred and only one pending signer intent exists; exact replay returns original | Any field mismatch, another pending intent, unapproved bounds or signing failure stops; no re-sign with different nonce/payload |
| 9 | Controller-only `submit_attestation_intent` of the exact stored raw transaction | Record raw transaction hash submission result, submission status (`Submitted`/`Ambiguous`), attempts, first-submitted timestamp and audit event; a different/ambiguous response is recorded as `Ambiguous`, never `Confirmed` | Any send error/different hash/no acknowledgement becomes `Ambiguous` and stops for reviewed recovery; no replacement nonce without separate approval |
| 10 | Controller-only `reconcile_attestation_intent` until terminal observation | Record receipt/block number and hash, sender/destination checks, receipt status, configured confirmation depth evidence, matching `Attested` event evidence, `attestation_uid`, status (`Confirmed`/`Failed`/`Ambiguous`/`Reorged`), last-checked/confirmed timestamps, attempts and audit actions; if receipt disappears after confirmation record `Reorged`; if expected event missing record `Failed` | Any non-`Confirmed` terminal/ambiguous result stops; preserve all evidence and require separately reviewed recovery, no automatic replacement/revocation |
| 11 | Independent verification and owner acceptance evidence | Independent read-only verification of chain ID, tx/receipt/event/attestation UID, schema/resolver/allowed attester and public projection/allowlist boundary; record exact release head/run IDs/artifact hashes and operator identities; owner records production acceptance/domain decision separately; update the [exact-commit evidence ledger](cutover-and-ledger.md) in the same PR that records the acceptance evidence, citing exact run IDs for that exact head and never repointing historical runs | Missing independent verification, public/private leakage, unverified event or unavailable evidence blocks acceptance; no retirement/deletion claim |

## 5. Recovery and rollback boundaries

- **Before any live write:** a failed preflight/approval stops with no chain or
  deployment change.
- **Schema registration failure/ambiguity:** preserve transaction/receipt
  evidence; do not configure canister verification or continue until owner/
  operator reconciles the registration state. Schema deregistration or resolver
  changes are separate owner-approved actions; the contract exposes no assumed
  automatic rollback.
- **Configuration/verification failure:** stop before signer derivation and
  resolver authorization; reconfigure with corrected verified values under
  owner approval. Do not reuse an unverified config.
- **Signing/submission ambiguity:** the signed raw transaction is already
  persisted; retries reuse the same raw bytes and do not create a new nonce.
  A replacement transaction, nonce recovery, revocation or resolver
  `removeAttester` action requires separate reviewed owner approval and proof
  that the prior transaction cannot produce an attestation.
- **Confirmed then reorged:** `Reorged` is recorded, the pending signer state
  is preserved and no automatic re-attestation occurs; owner/operator must
  review chain evidence, incident/monitoring records and any separately
  approved recovery. No confirmed state is assumed to survive reorg.
- **Rollback of code/config:** follow the owner-approved release rollback
  procedure at the exact head; do not delete or rewrite historical chain or
  audit evidence, and do not delete legacy assets or retire a domain here.
- **No automatic nonce reuse, top-up transfer, key/controller mutation,
  revocation, schema change or external effect** is performed by this plan or
  by any agent.

## 6. Non-claims and required cross-links

This document is planning only. It does not register `Kokonut Metric`, change
the resolver Safe or `allowedAttesters`, configure the canister, deploy/upgrade
the production canister, derive a production signer address, request/sign/
submit/reconcile an attestation, fund cycles, activate `key_1`, change
controller custody or record production acceptance. All owner inputs and gates
in [owner decision forms](phase-9-owner-decision-forms.md),
[readiness inputs](phase-9-readiness-inputs.md),
[owner input manifest](phase-9-owner-input-manifest.md) and
[production scope](phase-9-eas-celo-production-scope.md) remain in force.

Related records: [chain operations](chain-operations.md),
[schema-registration scope packet](phase-9-eas-celo-schema-registration-scope.md),
[chain-config and signer scope packet](phase-9-eas-celo-chain-config-and-signer-scope.md),
[resolver-attester scope packet](phase-9-eas-celo-resolver-attester-scope.md),
[production deployment scope packet](phase-9-eas-celo-production-deployment-scope.md),
[attestation-execution scope packet](phase-9-eas-celo-attestation-execution-scope.md),
[attester-verification scope proposal](phase-9-eas-celo-attester-verification-scope.md),
[owner input options](phase-9-owner-input-options-proposal.md),
[production readiness evidence](production-readiness-evidence.md),
[Phase 7 canary/recovery](phase-7-canary-recovery.md),
[independent review package](independent-review-package-2026-12-27.md) and
[exact-commit ledger](cutover-and-ledger.md).
