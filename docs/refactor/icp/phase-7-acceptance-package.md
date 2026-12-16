# Phase 7 acceptance and owner decision package

**Status:** prepared for owner review at `develop` head
`9a466c63a90a38be36adf2267c470298119092db` (PR #247, owner-approved provider
extraction), on top of the Phase 7 Completion implementation head
`057e0ee9a842cf5988c63cb721d623befa72cf1f` (PR #240). **This document does not
record production acceptance, a production canary, live import/provider/chain
writes, controller transfer, or legacy retirement.** No agent may record those.
`kokonut-adelphi` remains the canonical pilot; no Kisumu source-of-truth
restoration is included.

## 1. Exact source under review

Final `develop` head: `9a466c63a90a38be36adf2267c470298119092db` (PR #247);
Phase 7 Completion implementation head:
`057e0ee9a842cf5988c63cb721d623befa72cf1f` (PR #240).

Required checks at the provider PR head
`2b2eaa39b38340b32d60751b5be8f0702291abdf` (merged as `9a466c63`):

| Workflow | Run ID | Result |
|---|---:|---|
| CI | `49478221588` | success |
| Security | `49478221678` | success |
| ICP foundation | `49478221580` | success |

Phase 7 Completion implementation head `057e0ee9` required checks: CI
`49453149056`, Security `49453149030`, ICP foundation `49453149213` — all
successful.

Phase 7 Completion prerequisites merged before this head:

| PR | Concern | Merge commit on `develop` |
|---|---|---|
| #224 | Phase 7 completion plan | `f301d4aabecae2dae54b5a882a562d45610613f8` |
| #225 | Documentation reconciliation | `c8951c01b45d9d229f90374112302a38f15df3ac` |
| #226 | Integration boundary measurement | `42615f189abe77ca2cac12b81d28e86d5600fee9` |
| #227 | True-cost control-plane workflow | `77a0c00dbe7e2befc23d345e309859def12a3570` |
| #228 | Geospatial control-plane workflow | `e7a80edb6d23fcba1e7472ec2345fa8e2976b32a` |

Phase 7 Completion implementation PRs merged into `develop`:

| PR | Concern | Merge commit on `develop` |
|---|---|---|
| #229 | Generic integration-canister delegation | `e3309d8a781638de44ba537687cbc9c7c15cc50d` |
| #230 | Deny registered agents in integration delegation | `4eea84a6769e6d250bdaebe26ef6943305998c50` |
| #231 | Strategy and Delphi canister | `70fb13af3f050688f2602cac8bb270d71ff0ee4b` |
| #232 | Analytics projection canister | `84b5e6e952cd3b17dee3690bc14d2050a1c0ef91` |
| #233 | Ops controller recovery records | `b727786848241b19c77a64efbc75c8acc91b6e12` |
| #234 | Field protocol canister | `77df2b0cf1cf274be65b05dfdaf7500a46f5b2e4` |
| #235 | Evidence manifests in field canister | `640e134a560e7b5b2cdca62c1ed290beb10a6610` |
| #236 | Edge-ingestion receipts in field canister | `382337ee22e08b528d2bd23ab14c00468ef24d8f` |
| #237 | Strategy governance workflows | `7daeb740309093966dd38270f48e0e121d1c6179` |
| #238 | Analytics projection workflows | `22b554a95fc9ae98794cde4889fea50132e70bd5` |
| #239 | Field protocol client workflow | `79e58adbd33d7b48e9279accdbbded6bf1109fa8` |
| #240 | Controller recovery workflow | `057e0ee9a842cf5988c63cb721d623befa72cf1f` |
| #241 | Candidate import canister | `f362831370d059a847e25f65156c942072d2bd82` |
| #242 | Candidate import workflows | `b8d3927170f0e873cb9bd18bf48cc935c57cf1e2` |
| #243 | Read-only chain observation records | `5e84a3534f89b6c5df919b3b7b693b4d610378cb` |
| #244 | Provider outbox boundary measurement | `d6c5d070a49cf86ed3ab57107efcd49c500b5242` |
| #245 | ECDSA dependency advisory update | `4427c11cd7c1739d234bb42388545c0ff6e05ad8` |
| #246 | Phase 7 acceptance package and browser evidence (docs-only) | `e3b00bba83f3d057cc936c798975c1a7759d0c81` |
| #247 | Provider canister extraction (final head) | `9a466c63a90a38be36adf2267c470298119092db` |

Each PR was merged through `develop` after required checks and the required
review; auto-merge is not available in this repository, so each pushed head
was approved on the exact commit that merged.

## 2. Verification and measured artifacts at the exact head

- `scripts/ci-icp-pocket-ic.sh`: **396 passed, 0 failed, 5 ignored** at the
  provider PR head `2b2eaa39b38340b32d60751b5be8f0702291abdf` (implementation
  commit `f9876882d983428b1175c549db32d1406ca7eca3`).
- Frontend at the provider PR head: **237 tests**, `typecheck`, `lint`, and the
  production build passed.
- Contract checks: **185 core, 34 ops, 23 forms, 27 strategy, 16 analytics,
  24 field, 16 import, and 12 provider** service methods match source and Wasm.

All measured canisters are below the unchanged **4096 KiB** per-canister
artifact budget. Measurements are manifest-equivalent `shrink: true` metadata
artifacts from `scripts/ci-icp-pocket-ic.sh`:

| Canister | Raw | Shrunk | Manifest | Headroom | Methods | Manifest SHA-256 |
|---|---:|---:|---:|---:|---:|---|
| `kokonut_core` | 4377.3 KiB | 4038.0 KiB | **4085.0 KiB** | **11.0 KiB** | 185 | `bb44ef5548bd3b1064365e96a072ce0770a6957ed5f417d56612cd4ecfe53b33` |
| `kokonut_ops` | 1181.4 KiB | 1088.9 KiB | **1099.1 KiB** | **2996.9 KiB** | 34 | `0ec62f1b93785196e157451d7c24df596deb277b194559ef7e2bd2f9bd9fdc6d` |
| `kokonut_forms` | 1108.5 KiB | 1020.1 KiB | **1029.3 KiB** | **3066.7 KiB** | 23 | `14f5ab2c21a8e167ad0b13fc7bd7c4571faddc2b8ad2f799bdade3a30c0872a6` |
| `kokonut_strategy` | 1096.8 KiB | 1010.8 KiB | **1018.2 KiB** | **3077.8 KiB** | 27 | `4ba5d751a540190b920d1fc9a29a67edfe62516e7104319424f770ba199b8de2` |
| `kokonut_analytics` | 896.6 KiB | 824.9 KiB | **830.3 KiB** | **3265.7 KiB** | 16 | `3c9a1eda9e3088114fa9b0bb22dde9e6d349ca55700207da0c8dcb31b26d7d5b` |
| `kokonut_field` | 1161.7 KiB | 1070.6 KiB | **1078.9 KiB** | **3017.1 KiB** | 24 | `5c5f9719bf23746b25f4eee5458342ed827f440f25f456c0ff5be61178d12e47` |
| `kokonut_import` | 1051.5 KiB | 969.1 KiB | **975.0 KiB** | **3121.0 KiB** | 16 | `ec85ed17ba2e9f3584f807e1276a3a2866eec81f8e27bfc66d3a7843cd773225` |
| `kokonut_provider` | 923.4 KiB | 850.8 KiB | **856.0 KiB** | **3240.0 KiB** | 12 | `fef6f67ae57a152cba759245d74726dfbf87fc2536a73a3d78214d335ad7d790` |

Canister topology, stable-ID ownership, and client-mediated write boundaries
are in [integration-boundaries.md](integration-boundaries.md). The measured
provider/outbox core probe exceeded the artifact budget; the owner approved the
separate `kokonut_provider` extraction for deterministic sandbox records only,
implemented in [provider-canister.md](provider-canister.md) and PR #247. Core
outbox state remains unchanged; live provider remains owner-gated in
[provider-boundary-measurement.md](provider-boundary-measurement.md).

## 3. Per-domain parity and consumers

`kokonut-adelphi` is the canonical pilot throughout. Browser and synthetic
fixture retention follows the Phase 7 completion plan; no private pilot data is
used.

| Domain | Source/kernel | Canister/workflow | Consumer | Remaining |
|---|---|---|---|---|
| Identity, membership, registry, observations | core | `/session`, `/ops/organizations`, `/ops/administration`, `/ops/observations` | control plane | signed-in browser pass; production import and owner acceptance |
| True cost | core | `/ops/true-cost` | control plane | signed-in browser pass; production |
| Geospatial | core | `/ops/geospatial` | control plane | signed-in browser pass; production |
| Forms of Capital | forms | `/ops/forms` | control plane | signed-in browser pass; production |
| Strategy/Delphi | strategy | `/governance/deliberation`, `/governance/recommendations`, `/governance/objectives` | governance | signed-in browser pass; production |
| Analytics | analytics | `/ops/analytics` | general operations + public allowlist | signed-in browser pass; production |
| Field/evidence/edge | field | `/field/capture`, `/field/protocol` | field operations | signed-in browser pass; independent cryptographic review; production |
| Candidate import | import | `/ops/import` | general operations | signed-in browser pass; live source is a separate owner decision |
| Controller recovery | ops | `/ops/recovery` | general operations | signed-in browser pass; owner procedure and key custody |
| Chain observations | chain-ops + core | read-only `/ops` records (no write UI) | operations | client reconciliation; live chain is owner-gated |
| Provider/outbox | workflow sandbox + provider | `kokonut_provider` records + `/ops/providers` reconciliation | control plane | live provider is owner-gated; signed-in browser pass; production |
| Metrics, attestations, governance and durable workflows/agents | core | existing control-plane and operations routes | control plane | browser capture for remaining signed-in routes; production |

All domains preserve append-only stable IDs, idempotency/replay/conflict
handling, paging, cross-tenant isolation, revocation/expiry, human gates, and
no duplicate effects. Field and import cross-canister writes are
client-mediated with stable idempotency keys and reconciliation; no distributed
ACID claim is made.

## 4. Browser evidence

Partial evidence is recorded in [browser-acceptance.md](browser-acceptance.md);
the owner-run route/role/evidence procedure is in
[browser-acceptance-runbook.md](browser-acceptance-runbook.md):
Orca Internal Browser rendered 12 routes at the exact head with zero console
entries, including unauthenticated, configuration, and public/error states.
Screenshots remain outside the repository (no binary media is committed) and
their SHA-256 values are recorded in that document.

Signed-in owner/member workflow capture is blocked on a human passkey assertion
and is **not claimed**. A supplemental local Firefox sign-in by the owner
reached `Signed in as nl73t-3p…r-fae` with `No profile exists for this principal
yet.`; Firefox is not the approved Orca Internal Browser surface, so that
observation is recorded as supplemental only and not as Orca browser
acceptance. The signed-in browser gate remains open for owner, member,
review-separation, field sync/receipt/conflict, and error/denial states beyond
the already captured anonymous render; a human must complete the local II
passkey flow in Orca and update the evidence with the exact head and results.

## 5. Owner decisions still required

The consolidated questions and response record are in the
[owner decision packet](owner-decision-packet.md).

1. Complete the blocked signed-in Orca browser pass with a human passkey
   assertion, or explicitly accept the recorded test/PocketIC coverage for
   those signed-in states with the browser gate left open.
2. Approve or reject the production canary, source/import mapping, provider
   adapter, chain target, and cycles/controller ownership.
3. Approve the live-provider gate if a live provider is pursued: provider,
   endpoint, credential store, sandbox, data processing/jurisdiction,
   reconciliation, human disposition, budget, incident ownership, and security
   review. The deterministic-sandbox-only extraction was approved on
   15 December 2026 and implemented by PR #247.
4. Provide production secrets through the approved secret store only.
5. Obtain independent security, cryptography, domain, and operations review.
6. Record the per-domain proceed/repeat-evidence/defer/stop decision and
   production acceptance where the owner chooses. No agent records these.

## 6. Rollback and incident prerequisites

The disposable PocketIC snapshot/restore, rollback, replay/conflict, and upgrade
rehearsals are in [phase-7-canary-recovery.md](phase-7-canary-recovery.md);
they are not production restore evidence. Before any production canary or
cutover the owner must supply and record:

- backup and restore rehearsal observations and observed RPO/RTO (not invented
  here);
- canary selection, abort conditions, rollback procedure, and rollback window;
- controller/key custody and recovery contacts, with no private key in the
  repository or CI;
- monitoring thresholds, alert routing, incident ownership, and retention
  policy as owner inputs.

Cycle and resource records are documented in
[cycle-operations.md](cycle-operations.md); controller recovery and chain
operation limits are in [controller-recovery.md](controller-recovery.md) and
[chain-operations.md](chain-operations.md). Domain-level retirement gates are
in [domain-retirement.md](domain-retirement.md).

## 7. Non-claims

- No production deployment, production canary, mainnet/live chain write,
  Baal/Gnosis write, live provider/import call, arbitrary URL/tool/code/
  credential, or controller transfer was exercised.
- No legacy retirement, production thresholds, SLA/RPO/RTO, or production
  acceptance is claimed or authorized by this package.
- No private pilot data, plaintext secrets, or binary media entered the
  repository.
- No autonomous agent verification, publication, attestation, approval,
  spending, self-grant, elevation, or external effect is claimed.
