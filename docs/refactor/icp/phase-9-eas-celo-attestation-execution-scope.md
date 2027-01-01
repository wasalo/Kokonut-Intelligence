# Celo mainnet first live attestation request, signing, submission and reconciliation scope packet (owner approval required)

**Status:** docs-only scope packet prepared 30 Dec 2026 for owner approval.
**No `request_metric_attestation`, `sign_attestation_intent`,
`submit_attestation_intent`, `reconcile_attestation_intent`, chain transaction,
gas/fee authorization, RPC write, canister deployment or production acceptance
is authorized, simulated or executed by this document.** The owner-confirmed
[Celo mainnet production scope](phase-9-eas-celo-production-scope.md), the
owner-gated [production activation plan](phase-9-eas-celo-production-activation-plan.md)
and the [attester-verification scope proposal](phase-9-eas-celo-attester-verification-scope.md)
remain the controlling records. This packet covers activation-plan steps 7–10
only after steps 2–6 (schema registration, deployment, verified chain
configuration, signer derivation, resolver Safe `addAttester(signer)` and
read-only `allowedAttesters(signer)=true` verification) are complete with owner
evidence.

## 1. Exact source behavior at the current baseline

All facts below are from `rust/canisters/kokonut-core/src/lib.rs` and
`rust/crates/kokonut-attestation/src/` at the current source baseline. Re-verify
the approved deployment head before any execution; the exact candidate metric,
organization, location, publisher, reviewer, gas/fee bounds and confirmation
policy remain owner inputs.

| Stage / method | Source-enforced behavior |
|---|---|
| `request_metric_attestation(MetricAttestationRequest, idempotency_key)` | Update; authenticated caller; requires organization `PublishAttestation` (owner-only capability); request has `organization_id`, `value_id`, `chain_id`, `eas_address`, `resolver_address`; idempotency key must be 8–128 ASCII letters/digits/`-`/`_`/`.` |
| Eligibility checks at request | Metric must be `Verified`; recorded reviewer must exist and differ from caller; `public_consent=true`; `public_summary` present/non-empty after trim and <=512 UTF-8 bytes; value non-null; period start/end present and non-zero with start <= end; `reviewed_at_ns` present and non-zero; location must exist in the same organization; metric key <=64 lowercase ASCII letters/digits/underscore; `formula_version>0`; closed schema v1 supports `MetricUnit::Percent` and scale `2` only; `input_digest` decodes as 32-byte hex |
| Intent addressing/replay | Claim digest binds the claim/context (`CLAIM_DOMAIN`/closed ABI schema); intent id is `attestation-<claim_digest>`; request receipt is keyed by caller + idempotency key and binds `metric-attestation-request-v1:<claim_digest>`; same key + changed digest is `IdempotencyConflict`; same claim/context under another key returns the existing intent instead of creating a second path; duplicate existing intent is not rewritten |
| Intent result | New intent records org/location/value/metric key/formula/value/unit/scale/period bounds/input digest/public summary/reviewer/reviewed_at/publisher/chain/EAS/resolver/schema UID/claim digest/`eas_data`, status `Approved`, created timestamp, audit `attestation_intent_approved`; `eas_data` is the closed ABI tuple of schema fields and digests (public summary and raw source records are not written on-chain; claim digest binds the public summary) |
| Read helpers | `get_my_attestation_intent`, `list_my_attestation_intents`, `get_my_attestation_signature` and `get_my_attestation_submission` require organization `ReadRegistry`; they return stored state only and perform no signature/broadcast/chain write |
| `verify_attestation_attester()` (Option B2 source guard) | Controller-only update; requires stored verified chain config and cached signer matching config; performs bounded EVM RPC reads of resolver code hash, resolver owner and `allowedAttesters(signer)`; returns `AttestationAttesterStatus { chain_id, resolver_address, signer_address, allowed }`; no transaction/signing/persistent state mutation; errors fail closed on wrong code/owner/ABI/RPC/missing or mismatched signer |
| `sign_attestation_intent(AttestationSigningRequest)` | Update; controller-only (non-controller gets `NotFound`); request has `organization_id`, `intent_id`, `gas_limit`, `max_fee_per_gas_wei`, `max_priority_fee_per_gas_wei`; requires verified config and matching intent config; after gas/fee bounds validation performs fresh `allowedAttesters(signer)` check (plus resolver code/owner) and requires `allowed=true` before nonce read/signing; a signed record replay uses only the cached signer matching the verified chain (never derives/replaces it), fresh-checks before returning stored bytes (returns original unchanged if authorized; refuses raw bytes if unauthorized or mismatched) |
| Sign preconditions | Intent must be `Approved`; chain config must be `verified=true`; intent chain/EAS/resolver/schema UID must match config; `get_attestation_signer()` must succeed and `pending_intent_id` must be `None` or this intent id; only one unresolved pending signer intent is allowed. The sign method calls `get_attestation_signer()` internally (an update that can derive/persist signer state if the cache is missing/mismatched), so signer derivation is not a read-only preflight action |
| Transaction bounds | Source `Eip1559Transaction::new` rejects `gas_limit` outside `1..=10_000_000`, `max_fee_per_gas_wei` outside `1..=10_000_000_000_000`, `max_priority_fee_per_gas_wei > max_fee_per_gas_wei`, data over `131_072` bytes, zero chain/destination or other invalid values; there are no source defaults for gas/fee fields; the owner selects actual production values within these source bounds |
| Signing path | Reads pending nonce via configured EVM RPC `eth_getTransactionCount(signer, "pending")`; builds EIP-1559 type-2 transaction with destination EAS, value `0`, data = intent `eas_data`, empty access list; derives signing hash, calls threshold ECDSA with configured signer key/path, checks 64-byte signature and recovery id against signer public key, derives transaction hash, persists exact signed raw transaction and updates intent `Signed` + signer `pending_intent_id`; audit `attestation_intent_signed`; **does not broadcast** |
| `submit_attestation_intent(organization_id, intent_id)` | Update; controller-only; requires stored signed transaction and verified config; if submission is terminal (`Confirmed`/`Failed`/`Reorged`) returns it without sending; otherwise performs a fresh `allowedAttesters(signer)` check (plus resolver code/owner) and refuses before broadcast if unauthorized/mismatched; then calls configured EVM RPC `eth_sendRawTransaction` with exact stored raw bytes; returned hash matching signed hash becomes `Submitted`; different hash or RPC error becomes `Ambiguous` with failure text; increments attempts, records first/last timestamp and audit `attestation_intent_submitted`/`attestation_submission_ambiguous`; never creates a replacement nonce or different raw transaction |
| `reconcile_attestation_intent(organization_id, intent_id)` | Update; controller-only; requires signed transaction, submission with matching transaction hash and verified config; if already `Reorged` returns it; reads `eth_getTransactionReceipt` and validates receipt transaction hash, destination EAS, sender signer and block number/hash |
| Reconcile outcomes | Missing receipt after `Confirmed` becomes `Reorged` (failure `"transaction receipt disappeared"`); missing receipt otherwise updates last-checked only; a `Confirmed` receipt whose block hash/number changed becomes `Reorged`; receipt status `0` becomes `Failed` (`"transaction reverted on chain"`); missing/unknown receipt status becomes `Ambiguous`; receipt with status `1` reads latest block and computes local confirmations (`latest - receipt block + 1`), stays `Submitted` below configured `required_confirmations`, then requires the expected EAS `Attested(address,address,bytes32,bytes32)` event: EAS emitter, 4 topics (event hash, zero topic, signer topic, schema UID), 32-byte data UID; match becomes `Confirmed` with attestation UID/timestamp and clears pending; no matching event becomes `Failed` (`"expected Attested event was not found"`) |
| Confirmation semantics | Confirmation is a local block-depth check plus event validation, not automatic proof of protocol settlement finality; post-confirmation receipt/block changes or disappearance mark `Reorged`; no state becomes `Confirmed` by inference and no automatic re-attestation/replacement occurs |
| Public/private boundary | Intent/submission/signature views require organization `ReadRegistry`; chain data contains only the closed schema fields/digests, never private sources, raw records, secrets or private credentials; owner-approved evidence records public addresses/hashes/transaction/block/event facts only |

## 2. Prerequisites and owner approvals required before execution

All prerequisites must be evidenced before any call; unfilled values remain
`PENDING — owner input`. No agent supplies approval, private keys/secrets,
controller or publisher identities, gas/fee bounds, `DEPLOY_CONFIRM=yes`,
production acceptance or a chosen metric/claim.

- [ ] **Activation prerequisites:** owner evidence for schema registration
      (exact `Kokonut Metric` UID
      `0x1730e3bcbd1165c460d3f1b37be6be20598c4cde5f7fadadefa6722fd8a14e7e`),
      approved production deployment/release head, verified chain
      configuration, derived `key_1` signer, owner-approved resolver Safe
      `addAttester(signer)` execution, and current read-only
      `KokonutResolver.allowedAttesters(signer)=true` with resolver owner/code
      unchanged. Record any owner decision on the optional attester-verification
      source option from the
      [attester-verification scope proposal](phase-9-eas-celo-attester-verification-scope.md);
      until then the external read-only check is required.
- [ ] **Explicit live attestation approval:** separate owner-approved
      PR/execution scope selecting exactly one eligible public metric value,
      organization, location, publisher principal, reviewer principal (distinct
      from publisher), chain `42220`, EAS `0x72E1d8ccf5299fb36fEfD8CC4394B8ef7e98Af92`,
      resolver `0x6E1502c7a14b45aba5FC420dC92C1E3b38BD79Ad` and schema UID above.
      The selected metric/claim is **PENDING — owner input**; no value or summary
      is chosen by this packet.
- [ ] **Metric eligibility confirmation:** verify the selected metric is
      `Verified`, has a recorded reviewer distinct from the publishing owner,
      `public_consent=true`, non-empty public summary, non-null value, both
      period bounds, an in-organization location, and a public summary/claim
      that is approved for public disclosure. Never select private feedback,
      no-consent data, raw source records, secrets or unverified values.
- [ ] **Owner-approved transaction bounds:** select production `gas_limit`,
      `max_fee_per_gas_wei` and `max_priority_fee_per_gas_wei` within the
      source-enforced bounds (no defaults invented here), plus fee/gas funding
      authority, RPC/provider boundary and confirmation/finality/reorg policy
      per [owner input options](phase-9-owner-input-options-proposal.md),
      [owner decision forms](phase-9-owner-decision-forms.md) and
      [readiness inputs](phase-9-readiness-inputs.md).
- [ ] **Execution authority:** named publishing owner principal holding
      `PublishAttestation`; named controller principal(s) for sign, submit and
      reconcile; operator/evidence owner; monitoring/incident/recovery owner;
      independent review inputs per activation plan §3. No agent/key supplies
      these roles.
- [ ] **Pending-state and duplicate check:** record that no `Signed`/`Submitted`/
      `Approved` attestation intent, signed raw transaction or pending signer
      state conflicts with this claim; confirm no existing intent for the same
      claim/context and no pending Safe transaction or chain write unrelated to
      this scope. The exact idempotency key (source-valid 8–128 character
      format) is an owner input and is recorded before the request.

## 3. Required read-only preflight

Before any state-changing call, an owner-approved read-only preflight must
record evidence (block number/timestamp, RPC references/response digests,
canister/controller/publisher identities, operator; no secrets or private
data):

1. Re-verify Celo mainnet chain ID `42220`, EAS/SchemaRegistry/KokonutResolver
   addresses and code hashes, resolver owner, `allowedAttesters(signer)=true`,
   schema record (`Kokonut Metric` UID/resolver/revocable/exact text), and all
   seven legacy schemas unchanged; record the exact block.
2. Re-read the target canister's public `get_attestation_chain_config()` and
   the approved release/CI/Security/ICP evidence; confirm `verified=true`,
   `production_mode=true`, `key_name=key_1`, configured chain `42220`, exact
   EAS/resolver/schema UID, and compare against the recorded owner-approved
   step 5 `get_attestation_signer()` evidence (address, public key, chain/key,
   derivation path). Do **not** call controller-only `get_attestation_signer()`
   as a read-only preflight check: the source method is an update that derives
   and persists signer state when the cache is missing or mismatched. If a new
   signer read is needed, it is a separately owner-approved state-changing
   execution step, not preflight; use existing read helpers/recorded evidence
   to confirm no conflicting pending signer/attestation state. Controller-only
   `verify_attestation_attester()` may be used under owner-approved execution
   evidence to capture the typed resolver attester status (read-only semantics;
   no persistent state mutation), but it does not replace the owner preflight
   evidence or authorize signing/submission.
3. Read the selected metric through owner-approved organization-scoped read
   paths and confirm all eligibility facts in §2; record public metric fields,
   `input_digest`, public summary approval reference, reviewer/publisher
   separation, location membership and claim digest/eas_data digest as public
   evidence; do not log private source data.
4. Confirm the selected public summary contains no private data/secret and is
   explicitly public-consent approved; record the owner disclosure approval.
5. Record the proposed `MetricAttestationRequest`, idempotency key, intent id
   (only as expected content-addressed evidence; do not create state),
   owner-approved gas/fee bounds and confirmation policy; verify no existing
   intent for the same claim/context and no pending signer or submission state.
6. Confirm the owner-approved RPC URL is public HTTPS without credentials/
   query/fragment/userinfo, the approved EVM RPC canister matches the
   deployment evidence, and the target canister has monitoring/cycles/headroom
   per owner-approved inputs.
7. Record the proposed call sequence (request → sign → submit → reconcile),
   named callers, stop conditions and evidence record path. Any mismatch,
   missing approval, pending conflict or privacy concern stops before a call.

## 4. Owner-approved execution and evidence

Each call is made manually by the named authorized caller through the
owner-approved path and recorded; this packet authorizes nothing by itself.

1. **Request intent:** publishing owner calls
   `request_metric_attestation` with the exact approved request and
   idempotency key. Record returned intent id, org/location/value, metric
   key/formula/value/unit/scale/period bounds, input/claim digests, schema UID,
   public summary/reviewer/publisher, `eas_data` digest, status `Approved`,
   created timestamp and audit evidence. An idempotency conflict or unexpected
   existing intent stops for owner review rather than creating another path.
2. **Sign only (no broadcast):** named controller calls
   `sign_attestation_intent` with the exact owner-approved gas/fee bounds.
   Record returned organization/intent, chain ID, signer address, destination
   EAS, nonce, gas/fee bounds, value `0`, `data_digest`, signing hash,
   transaction hash, signature/recovery metadata, signed-at timestamp and
   audit `attestation_intent_signed`. Confirm no `eth_sendRawTransaction` or
   submission record was created by signing, only one pending signer intent
   exists, and exact replay returns the original record unchanged.
3. **Submit exact stored raw transaction:** named controller calls
   `submit_attestation_intent` for the exact org/intent. Record returned
   status (`Submitted`/`Ambiguous`), transaction hash, attempts, first/last
   timestamps, failure text if any and audit action. `Submitted` means the RPC
   acknowledged the exact signed hash; `Ambiguous` or any send error/different
   hash stops further submission/replacement and moves to reviewed
   reconciliation — never replace, nonce-bump or re-sign.
4. **Reconcile to terminal observation:** named controller calls
   `reconcile_attestation_intent` through the owner-approved reconciliation
   procedure until a terminal observation is recorded. Record receipt
   transaction hash/block number/block hash, sender/receiver checks, receipt
   status, latest block, computed local confirmations and configured policy,
   matching `Attested` event topics/data, attestation UID if present, status
   (`Submitted`/`Confirmed`/`Failed`/`Ambiguous`/`Reorged`), timestamps,
   attempts and audit actions. Below required confirmations stays `Submitted`
   (no premature `Confirmed`); `Ambiguous` and `Submitted` remain on the
   reconciliation path and are resolvable by receipt/block/event observation;
   a missing receipt/block change after confirmation becomes `Reorged`.
   Terminal `Confirmed` is recorded only after receipt, confirmation-depth and
   expected-event checks; terminal `Failed`/`Reorged` stops for separate owner
   recovery. If reconciliation remains `Ambiguous` because the receipt/status
   or RPC observation is unavailable, keep it on the reconciliation path (not
   terminal), preserve evidence and avoid replacement/nonce/re-sign without
   separate owner approval.
5. **Independent verification and evidence:** record a read-only independent
   check of chain ID, transaction/receipt/event and UID, schema/resolver/
   allowed attester state, and public projection/allowlist boundaries; record
   exact release head/run IDs/artifact hashes and operator identities. Update
   the [exact-commit ledger](cutover-and-ledger.md) in the same PR that records
   the acceptance evidence, citing exact run IDs/transaction evidence for that
   exact state and never repointing historical run IDs. Owner production/domain
   acceptance remains a separate decision.

## 5. Stop, recovery and rollback boundaries

- **Before requesting:** missing approval/privacy confirmation, ineligible or
  unverified metric, missing period/summary/consent, same reviewer/publisher,
  existing intent conflict, failed preflight, missing allowed attester or
  resolver/code/owner mismatch stops with no state change.
- **Request conflict/replay:** same idempotency key with a changed claim digest
  is `IdempotencyConflict`; do not reuse the key with altered inputs. An
  existing intent under another key is returned rather than duplicated; do not
  continue a partially completed prior flow without owner review.
- **Signing error/conflict:** validation failure, unverified config, wrong
  chain/EAS/resolver/schema, pending different intent, RPC nonce failure,
  threshold-signing failure or signature recovery mismatch stops; preserve
  evidence and require owner review before another signing attempt. Never
  import a legacy EVM key, use another key/path or re-sign with a different
  nonce/payload without separate approval.
- **Submission ambiguity:** the raw transaction is already persisted; preserve
  hash/attempt evidence, reconcile read-only and do not broadcast a replacement
  or new nonce without separately reviewed owner recovery. Retries reuse exact
  stored raw bytes; terminal `Confirmed`/`Failed`/`Reorged` states are not
  re-sent by submit.
- **Non-confirmed terminal state:** terminal `Failed` or `Reorged` stops; no
  automatic re-attestation, revocation, replacement transaction, key change,
  resolver change or public-projection mutation occurs. Preserve all
  state/audit/chain evidence and require separate owner-approved recovery.
  `Submitted` and `Ambiguous` remain on the reconciliation path and are not
  treated as terminal; if reconciliation cannot resolve them, preserve
  evidence and require owner review rather than replacing the transaction.
- **Confirmed then changed:** receipt disappearance or block change after
  confirmation records `Reorged`; no automatic retry. Owner/operator must
  review chain/monitoring/incident evidence and any separately approved
  recovery; local confirmation depth is not a universal finality claim.
- **Privacy/secret incident:** stop, do not broadcast/queries with credentials
  or private data, preserve no-secret evidence and escalate to owner/incident
  owner. Never print or copy keys, private source data or secrets into logs,
  repository or agent context.
- **No automatic top-up transfer, key/controller mutation, resolver/Safe call,
  schema change, revocation, legacy deletion or domain retirement** is
  performed by this packet.

## 6. Non-claims and related records

This packet is a scope proposal/preparation record only. It does not authorize
or claim metric intent creation, signing, submission, reconciliation, gas/fee
spending, chain transaction, resolver/schema/deployment change, production
key/cycles/controller custody, independent review completion, production
acceptance, legacy deletion or domain retirement. All owner inputs and gates
remain open/PENDING.

Related records: [Celo mainnet production scope](phase-9-eas-celo-production-scope.md),
[Celo mainnet production activation plan](phase-9-eas-celo-production-activation-plan.md),
[schema-registration scope packet](phase-9-eas-celo-schema-registration-scope.md),
[chain-config and signer scope packet](phase-9-eas-celo-chain-config-and-signer-scope.md),
[resolver-attester scope packet](phase-9-eas-celo-resolver-attester-scope.md),
[attester-verification scope proposal](phase-9-eas-celo-attester-verification-scope.md),
[attestation execution budget](attestation-budget.md),
[owner input options](phase-9-owner-input-options-proposal.md),
[chain operations](chain-operations.md),
[owner decision forms](phase-9-owner-decision-forms.md),
[readiness inputs](phase-9-readiness-inputs.md) and
[exact-commit ledger](cutover-and-ledger.md).
