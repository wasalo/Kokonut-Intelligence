# Phase 4 plan — Celo EAS attestation vertical slice

**Status:** Source implementation complete; production gates open. Phase 3's
deterministic metric kernel, independent review, public projection and budget
evidence are merged. All Phase 4 source/local PRs (#148–#157) are merged. This
plan does not authorize a live chain write.

## Outcome

Anchor one eligible, independently reviewed Adelphi metric value to Celo through
ICP, then reconcile and independently verify the resulting EAS attestation.

The first sprint is **Celo-first, metric-first and mock-first**:

- the claim is a verified Phase 3 metric with explicit consent, a non-empty
  public summary and a non-null value;
- a new versioned EAS schema preserves fixed-point scale and formula version;
- an owner-only publisher capability authorizes an attestation intent, and the
  publisher must differ from the metric reviewer;
- local tests use deterministic chain/signing adapters. No Celo testnet or
  mainnet write, production key, controller, cycles or custody approval is part
  of this sprint.

## Owner decisions recorded

| Question | Decision |
|---|---|
| First attestable claim | Verified metric value, not an observation |
| On-chain schema | New versioned metric schema; do not overload `Kokonut Impact` with ambiguous scaled values |
| Attestation authority | New `PublishAttestation` capability, owner-only initially; publisher differs from reviewer |
| Acceptance boundary | Source and local deterministic adapters only; live Celo acceptance remains a later gate |

## Why a new schema

The legacy `Kokonut Impact` schema is:

```text
string locationId, string metric, int256 value, string unit, string period, string evidenceHash, string payloadCid
```

It has no formula version or scale. Reusing its `value` field for the Phase 3
scaled integer would make `1234` ambiguously mean either `1234` or `12.34`.
Changing the unit string would silently rewrite the meaning of an existing
schema. The new schema makes the fixed-point contract explicit.

The proposed schema text, subject to ABI/schema fixture validation, is:

```text
string metricKey,uint32 formulaVersion,int256 value,uint8 scale,string unit,uint64 periodStartNs,uint64 periodEndNs,bytes32 inputDigest,bytes32 claimDigest
```

- `value` is the integer stored by the metric engine, and the displayed value
  is `value / 10^scale`. For the initial formulas `scale = 2`.
- Both period bounds are required for attestation eligibility. This avoids a
  sentinel that pretends an absent period is a real timestamp.
- `inputDigest` is the existing deterministic metric input digest. Raw source
  records and private metadata are never included.
- `claimDigest` is a domain-separated SHA-256 commitment to the organization,
  location and metric-value IDs, the complete public projection (including the
  public summary), chain ID, EAS address and schema UID. It binds the on-chain
  proof to the approved public claim without publishing private IDs or summary
  text on-chain.
- The EAS recipient and reference UID are zero, expiration is zero and the
  schema is revocable. Revocation is a later, separately authorized workflow.
- The schema UID is configuration, not a guessed constant. It depends on the
  exact schema text, resolver and revocable flag and must be read back from the
  intended SchemaRegistry before any live submission.

## Scope

### Pure attestation contract

Add a small `kokonut-attestation` crate, independent of the canister:

- a typed eligible-metric/public-claim input;
- a closed schema descriptor and version;
- canonical claim encoding and SHA-256 digest;
- deterministic EAS ABI encoding, including checked integer conversion and
  bounded strings;
- schema-UID calculation and validation;
- golden fixtures generated or cross-checked with the repository's Python
  `eth_abi` encoder and, where useful, Foundry;
- no RPC client, private key, canister storage or user-supplied schema language.

### Authorization and publication boundary

Add `PublishAttestation` to the capability model and grant it only to
`MembershipRole::Owner` in this slice. Anonymous callers, members, foreign
memberships and cross-tenant callers are denied with positive controls.

An attestation intent requires all of the following:

- the metric exists in the caller's organization and is `Verified`;
- its value is non-null, has a bounded period and has explicit public consent
  and a non-empty public summary;
- the caller has `PublishAttestation`;
- the publisher is not the principal that reviewed the metric;
- the location belongs to the same organization;
- the complete request is idempotent and the exact approved payload digest is
  stored before any signing or submission.

If the owner reviewed a metric, this owner-only policy leaves no eligible
publisher and fails closed. A separately grantable publisher role can be added
later with its own authorization PR; it is not implied by this plan.

The controller is a technical key/configuration authority, not an implicit
publisher. Controllers do not gain domain publish rights merely by controlling
the canister.

### Durable intent and chain state

Append stable-memory IDs after the current maximum of 26; never renumber
existing maps. The intent PR records the exact IDs. The expected allocation is:

| ID | Purpose |
|---|---|
| 27 | Attestation intents |
| 28 | Chain/EAS/schema/signer configuration |
| 29 | Threshold-ECDSA signer identity and pending-intent marker |
| 30 | Signed transaction records |
| 31 | Submission/reconciliation records |

Intent ids are content-addressed as `attestation-<claim_digest>`, so the
implementation needs no counter map. A second request for the same metric and
chain/schema context returns the existing intent even under a different
idempotency key; a changed claim under the same key is still an idempotency
conflict. Idempotency receipts reuse the existing namespaced receipt map. An
intent freezes the metric identity, claim digest, schema, chain and publisher
at approval time. Later calls cannot substitute a different metric, payload,
recipient, schema or chain under the same key.

The externally visible lifecycle is explicit:

```text
Approved -> Signed -> Submitted -> Confirmed
                    |            |
                    |            -> Reorged
                    -> Ambiguous
                    -> Failed
```

- `Approved` means a human publisher authorized the exact claim; it does not
  mean an attestation exists.
- `Signed` stores the exact signed transaction and hash before any broadcast.
  Re-signing an intent with a different nonce or payload is refused.
- `Submitted` records the transaction hash; it is not proof of inclusion.
- `Confirmed` requires a successful receipt, the expected EAS `Attested` event
  and the configured confirmation policy.
- A failed transaction, inconsistent RPC responses, a missing receipt after
  confirmation, or an ambiguous send outcome never becomes `Confirmed` by
  inference.
- Retries resubmit the same signed transaction. A new nonce or replacement
  transaction requires a separately reviewed recovery action and proof that
  the old transaction cannot produce an attestation.
- One unresolved signer transaction is allowed at a time in this slice. This
  deliberately trades throughput for a single nonce lineage that can be
  reconciled after upgrades and ambiguous callbacks.

### EVM RPC adapter

Use the ICP EVM RPC canister's custom-chain path for Celo rather than assuming
a built-in provider preset:

- configuration records chain ID, RPC endpoint, EVM RPC canister principal,
  EAS address, SchemaRegistry address, resolver address, schema UID, required
  confirmations and signing key name;
- configuration is controller-only, bounded and contains no API keys,
  credentials or private headers because canister state is replicated;
- read methods verify chain ID, contract code and schema/resolver state before
  enabling submission;
- every RPC outcome handles success, consistent RPC error and inconsistent
  providers. Inconsistent responses fail closed;
- the adapter exposes only the calls required for config verification,
  transaction submission, receipt/block reads and attestation reads. It is not
  an arbitrary JSON-RPC or arbitrary contract-call proxy.

The local acceptance path uses a deterministic EVM RPC test double. The plan
records no live Celo RPC result. Legacy addresses in the Python seed/config are
inputs to verify, not proof of current chain state.

### Threshold ECDSA and transaction signing

- Derive one canister-controlled secp256k1 signer for the attestation domain;
  do not accept a caller-provided derivation path, key name or signer address.
- Use the local test key in tests. Production `key_1`, controller custody,
  funding and the final derivation path remain external approvals.
- Build and sign the exact EAS `attest` transaction for the approved intent.
  The signed bytes, transaction hash, nonce, gas fields and chain ID are stored
  before broadcast.
- Verify the signature and recovered signer in tests. No method signs arbitrary
  caller-provided bytes or submits arbitrary calldata.
- Select maintained, pinned Rust dependencies for Keccak, RLP/EIP-1559
  transaction encoding and secp256k1 recovery during the signing PR. Record the
  choice, Wasm cost and `cargo audit` result; do not use an unpinned git
  dependency or the legacy Python private-key signer.

The current ICP documentation describes `sign_with_ecdsa` plus the EVM RPC
canister's `eth_sendRawTransaction`; those are the intended integration
surfaces. The implementation must still prove compatibility with this
workspace's pinned `ic-cdk` and PocketIC versions before claiming the path.

### Reconciliation and independent proof

Reconciliation reads the transaction receipt and block height through the
adapter and checks:

- the receipt belongs to the stored transaction hash;
- execution status is successful;
- the configured confirmation/finality policy is met;
- an `Attested` event came from the configured EAS contract;
- schema, attester and indexed/non-indexed event data match the approved
  intent and claim digest;
- the attestation UID and transaction reference are persisted and auditable.

A receipt that disappears after the accepted confirmation policy moves the
intent to `Reorged`; it is not silently treated as attested. Ambiguous external
outcomes require an explicit reconciliation or operator action.

The public UI reads only the existing public metric projection and the
attestation proof projection. The attestation proof contains chain ID, EAS
address, schema UID, attestation UID, transaction hash, confirmation state and
timestamp; it contains no private source records, summary plaintext, signer
path or private metadata. The browser must be able to recompute `claimDigest`
from the public projection and compare it with the on-chain payload.

## PR sequence

Each PR is independently reviewable and lands through `develop`. Authorization,
storage and signing changes carry their own test evidence.

| Order | Branch / concern | Evidence |
|---|---|---|
| 0 | `docs/icp-phase-4-sprint-plan` — this plan | Documentation and owner decisions only |
| 1 | `feat/icp-attestation-payload` — pure claim/schema/ABI kernel | Merged #148: exact Python differential fixtures, digest stability, scale/optional-value/period validation, schema-UID tests; no canister or RPC |
| 2 | `feat/icp-publisher-capability` — authorization only | Merged #149: owner allow, member/anonymous/foreign/cross-tenant denial with positive controls; no attestation storage |
| 3 | `feat/icp-attestation-intents` — durable approved intents | Merged #150: stable ID 27, 54 service methods, 78 PocketIC tests; content-addressed ids, eligibility, publisher/reviewer separation, exact replay/conflict, private reads, audit and upgrade persistence |
| 4 | `feat/icp-celo-rpc-config` — custom Celo RPC read path | Merged #151: stable ID 28, 57 service methods, 81 PocketIC tests; controller-only config, no-secret validation, chain/code/schema/resolver verification, all RPC result variants, deterministic mock-canister tests; no signing |
| 5a | `feat/icp-attestation-signer-address` — threshold-ECDSA identity and address | Merged #152: stable ID 29, 58 service methods, 83 PocketIC tests; verified-chain/controller gating, fixed derivation path, cached address/public key, upgrade persistence |
| 5b | `feat/icp-attestation-transaction-signing` — exact EIP-1559 transaction signing | Merged #153: stable ID 30, 60 service methods, 85 PocketIC tests; controller-provided gas/fee bounds, pending nonce read, signature/recovery verification, no broadcast, signed bytes/hash persisted before send |
| 6 | `feat/icp-attestation-reconciliation` — submit and finality workflow | Merged #154: stable ID 31, 63 service methods, 88 PocketIC tests; mock success/failure/inconsistent/duplicate/ambiguous/reorg paths, one nonce lineage, upgrade recovery, no false `Confirmed` |
| 7 | `feat/icp-attestation-screen` — typed client and proof UI | Merged #155 plus exact-summary follow-up #157: typed data layer, attestation controls, pending/confirmed/failed states, independent browser claim/ABI verification, 134 Vitest tests and a local mocked Orca pass |
| 8 | `chore/icp-attestation-budgets` — execution and storage evidence | Merged #156: [attestation budget](attestation-budget.md) with request/signature/submit/reconcile instruction, cycle, stable-page and payload/response measurements |

Do not combine the payload kernel, authorization, stable state, signing and
reconciliation into one large PR.

## Acceptance criteria

- The exact schema text, ABI encoding, claim digest and schema UID are
  reproduced from reviewed fixtures without tolerance or rewritten expected
  values.
- A draft, unverified, non-consented, summary-less, null-valued or unbounded-
  period metric cannot create an intent.
- Computation, review and publication authority remain distinct. The reviewer
  cannot publish the same value, and anonymous/member/cross-tenant callers are
  denied with positive controls.
- An exact intent replay returns the original record; changed claim, metric,
  schema, chain or publisher data under the same key conflicts.
- Approval alone never marks a value attested. Failure and ambiguity never
  become confirmation by inference.
- Retrying submission cannot create a second business attestation from a
  second nonce. A pending/signed/submitted intent survives upgrade and can be
  reconciled afterward.
- The confirmed proof is independently checked against the configured chain,
  EAS contract, schema, attester, transaction and public metric projection.
- Public proof responses expose no private source, organization-private
  metadata, secret RPC material, key path or raw signed transaction.
- Candid, generated bindings, Rust, PocketIC, frontend, security and budget
  checks pass on the exact commit. Orca verifies the local mocked flow without
  claiming a live chain write.

## Out of scope

- Celo mainnet or testnet deployment, schema registration and attestation
  broadcast in this source/local sprint.
- Production key selection, controller custody, cycles funding, low-water
  alarms and multisig/recovery approval.
- Gnosis writes. The PRD's custom Gnosis RPC/configuration assessment remains a
  separate follow-up; Celo is the configured primary EAS target.
- Legacy schema migration, all legacy calculators, arbitrary EAS schemas or
  arbitrary EVM contract calls.
- Revocation, schema administration from the browser, automatic nonce
  replacement, unattended ambiguous-transaction recovery and multi-signer
  throughput.
- Binary media, private evidence publication and changes to FastAPI/Gateway.
- Phase 1 increment 8, Phase 5 governance/agents/outbox, Phase 6 domain
  expansion, and production/mainnet/device acceptance.

## Risks and decisions

| Risk / decision | Handling |
|---|---|
| Legacy scaled-value ambiguity | New schema with explicit scale and formula version; exact differential fixtures |
| Private data leakage on a public chain | Allowlisted payload, `claimDigest` rather than private IDs/summary, privacy review and tests |
| Publisher/reviewer collusion or role concentration | Publisher must differ from reviewer; owner-only initially; future publisher role needs its own PR |
| Duplicate attestations after retry | Persist signed bytes/hash, one unresolved nonce lineage, same-transaction retry only, explicit reconciliation |
| Reorg or inconsistent RPC response | Confirmation policy, event matching and fail-closed `Reorged`/`Ambiguous` states |
| Custom Celo RPC assumptions | Verify chain/code/schema/resolver through the EVM RPC custom path; legacy config is not evidence |
| Dependency and Wasm growth | Pin/audit dependencies, record measurements, reject arbitrary-call or general-purpose EVM surface |
| Test key escaping into production | Controller-only config, explicit key name, production approval gate and no production deployment in this sprint |

## Source evidence at completion

- PRs #148–#157 are merged through `develop`. Stable IDs 27–31 are additive;
  no earlier map was renumbered.
- The generated Candid contract exposes 63 service methods. The local PocketIC
  acceptance suite reports 90 tests: 88 passed and two ignored budget probes
  (`metric_budget_probe` and `attestation_budget_probe`).
- The frontend suite reports 134 Vitest tests, with typecheck, lint and
  production build. The Rust kernel/differential/transaction tests, `cargo
  clippy -D warnings`, Candid/Wasm contract checks and `cargo audit` pass on
  the final evidence runs. `cargo audit` exits 0; its 32 allowed
  unmaintained/unsound/yanked warnings remain recorded as dependency-review
  input rather than being described as a clean audit. Follow-up #157 preserves
  the exact public-summary bytes when browser and Rust whitespace rules differ.
- The [attestation budget](attestation-budget.md) records 1,700,936 request,
  9,240,692 signing, 2,078,585 submission and 2,021,524 reconciliation
  instructions on the local instrumented build, plus cycles, stable pages and
  payload/response sizes.
- Orca's embedded browser exercised the local mocked operator flow: approve,
  sign, submit, reconcile to `Confirmed`, clear the pending signer state and
  display a public proof only after the browser re-derived the canonical claim
  digest and re-encoded the complete EAS payload. The temporary mock was
  removed and the real frontend was rebuilt and re-opened.

## External gates that remain open

Independent security/cryptographic review, live chain/schema/resolver/bytecode
verification, production key and signer custody, controller/multisig approval,
cycles and RPC budgets, confirmation/finality policy approval, testnet/mainnet
acceptance, schema registration and production recovery procedures. Nothing in
this plan authorizes confidential pilot data or a production attestation.