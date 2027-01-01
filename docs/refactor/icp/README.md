# ICP foundation

This directory tracks implementation of the ICP-native roadmap from the
[ICP-native architecture PRD](../icp-native-architecture-and-implementation-prd.md),
including the Phase 1 foundation and the subsequent Adelphi vertical slices.
The PRD governs future architecture and roadmap; the
[candidate completion guide](../current-state-and-implementation.md) records
only the existing Kernel candidate's status and evidence.
The [repository transition inventory](repository-transition-inventory.md)
maps candidate and reference assets that remain during migration.

## Repository governance

[Repository rules assessment](repository-rules-assessment.md) records the
ruleset and workflow defects that made the PR #73 merge diagnosable only by
trial, with the evidence for each. It also states the PR increment policy now in
`AGENTS.md`. Ruleset remediation is proposed there, not applied by this
directory.

## Initial implementation scope

| Epic | Scope | Initial evidence |
|---|---|---|
| ICP-00 | Architecture decisions | [ADRs](architecture-decisions.md) |
| ICP-01 | Rust workspace and pinned toolchain | `../../../rust/`, `../../../Cargo.toml` |
| ICP-02 | Frontend/core canister project | `../../../icp.yaml`, `../../../canisters/` |
| ICP-03 | Candid contract and generated TS bindings | `../../../canisters/kokonut-core/kokonut_core.did`, `../../../apps/frontend/packages/icp-client/src/generated/` |
| ICP-04 | Stable-memory identity, organization and audit records, and the versioned record contract | `../../../rust/canisters/kokonut-core/src/`, `../../../rust/crates/kokonut-storage/` |
| ICP-05 | Internet Identity client and actor construction | `../../../apps/frontend/packages/icp-client/src/` |
| ICP-06 | Principal profile, organization owner membership, caller-derived authorization and a scoped audit read path | `../../../rust/crates/kokonut-identity/`, `../../../rust/crates/kokonut-policy/`, `../../../rust/canisters/kokonut-core/src/` |

This tranche creates the source foundation for a small authenticated identity
vertical slice. It does not deploy canisters, change the existing production
routes, migrate candidate data, or claim the Adelphi pilot is accepted.

## Toolchain prerequisites

`icp build` is the check that the declared manifest actually works. It needs
more than a Rust toolchain, and the failure modes are not obvious:

| Tool | Why | Missing means |
|---|---|---|
| `icp` 1.9.0 (`dfinity/icp-cli`) | Reads `icp.yaml` and runs the canister recipes | commands do not exist |
| `ic-wasm` (`cargo install ic-wasm`) | Every Rust recipe post-processes the built module | `ic-wasm not found`, build fails at step 1 |
| `wasm-opt` (Binaryen **132**) | The checked-in Rust recipe runs a pinned `wasm-opt -Oz` pass after Candid metadata and shrink | `wasm-opt not found` or a version-mismatch failure; no artifact is produced |

Install `icp` from the [official releases](https://github.com/dfinity/icp-cli/releases).
Prebuilt archives ship for `linux-x64`, `linux-arm64`, `darwin-arm64` and
`win32-x64` only. **Intel macOS (`darwin-x64`) is not a supported platform:**
`npm install -g @icp-sdk/icp-cli` installs a shim that exits with
`Unsupported platform: darwin-x64`, so build from source instead:

```bash
git clone --depth 1 https://github.com/dfinity/icp-cli
cd icp-cli && cargo build --release --locked   # binary at target/release/icp
```

Install the pinned Binaryen 132 archive and put its `bin` directory on
`PATH`. The installer verifies the platform archive checksum and caches it under
`target/binaryen-version_132`:

```bash
bin="$(scripts/install-binaryen.sh)"
export PATH="$bin:$PATH"
wasm-opt --version   # wasm-opt version 132 (version_132)
```

Verify the foundation end to end:

```bash
icp build       # all canisters; exit 0 is the acceptance
icp environment list
```

### Recipe build steps run with the canister directory as the working directory

This is not the project root, and getting it wrong is silent: `npm ci --prefix
apps/frontend` looks for `canisters/kokonut-frontend/apps/frontend`, finds no
lockfile, and reports `npm error The npm ci command can only install with an
existing package-lock.json` while the same command succeeds when run by hand
from the root. Paths inside `canisters/*/canister.yaml` are therefore relative
to that file, and `tests/test_icp_frontend_recipe.py` pins them.

### Rust canisters use the pinned local wasm-opt recipe

All eight Rust canister manifests reference
`file://recipes/rust-wasm-opt.hbs`. The recipe is a checked-in copy of the
official `@dfinity/rust@v3.4.0` steps plus a pinned Binaryen 132
`wasm-opt -Oz` pass after Candid metadata and `ic-wasm shrink`. It requires
exactly `wasm-opt version 132 (version_132)`; a missing or different version
fails the build. The frontend keeps the static-site recipe. Local recipe
templates resolve from the project root even though their commands run from the
canister directory.

`scripts/ci-icp-pocket-ic.sh` installs the same pinned Binaryen archive and
applies the same optimization before endpoint and contract checks, so the
PocketIC artifact matches the manifest artifact. See
[pinned wasm-opt packaging](wasm-opt-packaging.md) for checksums, measured
sizes and the unchanged budget.

## Decisions that need live validation

- The Internet Identity derivation origin is specified as the stable
  `kokonut_frontend` canister origin (`https://<canister-id>.icp.net`). It must
  be recorded in the release configuration before onboarding any real user.
- `hub.kokonut.network` must not be added as an alternative origin until the
  ICP frontend is deployed, the well-known alternative-origin document is
  served with the required CORS headers, and sign-in has been verified end to
  end. Existing ZITADEL accounts are not automatically linked to II principals.
- Mainnet canisters are not deployed by this implementation tranche.
- `icp` 1.9.0 is installed and the local recipe build/deploy path is verified
  (see the [deployment procedure](deployment-procedure.md)). Local Internet
  Identity sign-in and session restore are now verified in the browser, including
  the local replica's root-key policy; mainnet and custom-domain origin behavior
  remain unverified. PocketIC acceptance does not depend on the CLI:
  `scripts/ci-icp-pocket-ic.sh` downloads the pinned PocketIC server, builds the
  wasm and runs the canister tests without the ICP CLI. The script validates
  and tests the manifest-equivalent Candid-metadata, `ic-wasm shrink` and pinned
  Binaryen 132 `wasm-opt -Oz` artifact, matching the checked-in Rust recipe; it
  does not lower the core Wasm budget (8192 KiB; owner-raised 28 Dec 2026
  from 5120 KiB, itself raised 21 Dec 2026 from 4096 KiB) or rely on the
  unshrunk Cargo output. See
  [pinned wasm-opt packaging](wasm-opt-packaging.md).

## Progress

| Gate | Status | Notes |
|---|---|---|
| ICP-00 | Source decisions recorded | ADR choices are documented; identity-origin and deployment details still require environment validation. |
| ICP-01 | Source implemented; local gates pass | Workspace, pinned toolchain and lockfile are present. `cargo fmt`, `clippy -D warnings` on host and wasm32, `check --target wasm32-unknown-unknown` and the full test suite pass locally. The workflow derives the toolchain from `rust-toolchain.toml` and runs the same checks; CI has not run on this change yet. |
| ICP-02 | Manifests implemented; CLI acceptance closed | Two canister manifests and project config are present. The official CLI was installed and run here: `icp build` exits 0 for both canisters (1,066,454 B / 353,357 B) and is now a required CI check. The frontend recipe was broken — it resolved `apps/frontend` against the canister directory — and is fixed. Local deploy, call, upgrade and frontend serving were run end to end; see the [deployment procedure](deployment-procedure.md). |
| ICP-03 | Contract and generation implemented | Candid bindings regenerate cleanly and frontend typecheck passes locally; CI has not run on this change yet. |
| ICP-04 | Implemented; persistence and migration verified | The `kokonut-storage` crate owns the envelope, strict version checks, the ordered migration chain and the bounded resumable sweep. Two PocketIC tests upgrade the installed Wasm and confirm profile, organization, membership, idempotency receipts and the organization counter survive; a third proves the durable migration cursor survives and does not drift. Canister unit tests drive a real stored version 1 audit record through the actual `post_upgrade` sweep and assert the record is rewritten at version 2 and readable. |
| ICP-05 | Client implemented; sign-in acceptance open | II auth-client factory and authenticated actor construction are typechecked. No browser sign-in was exercised. |
| ICP-010 | Spike complete; boundary geometry **rejected** for Phase 1 | [Measurement and decision](spikes/adr-icp-010-geometry-spike.md). Reviewed PostGIS fixtures (PostGIS 3.4.3 / PostgreSQL 16.4) committed with the generator that produced them, and a spike-only crate differential-testing `geo` 0.29 against them. Planar area and containment agree broadly; **validity is not expressible**, and that blind spot produces area 16 against PostGIS's 8 on an unclosed ring, plus an agreement on a bowtie that cannot be told apart from correctness. Wasm cost 92,364 bytes (+7.1% against `kokonut_core`). Instruction budget not measured. Phase 1 stays point-only; the ADR stays Deferred |
| ICP-09 | Observation, encrypted evidence, offline capture, rework, vetKey policy and recovery slices implemented | Owner-created/submitted evidence has independent `ReviewEvidence`, SHA-256 tamper detection, idempotent receipts, typed data access, `/ops/observations`, and a consent-gated public projection. `/field/capture` adds a principal-scoped IndexedDB queue with stable create/submit keys and sync receipts. The offline queue encrypts source and public summary at rest with a passphrase-derived non-exportable AES-256-GCM key, verifies the passphrase before use, and migrates legacy plaintext records. Orca's embedded browser verified legacy migration, ciphertext-only IndexedDB storage, wrong-passphrase refusal, and lock/unlock behavior; no new canister sync was claimed in that pass. The vetKeys prototype adds per-payload client-side AES-256-GCM, transport-encrypted key release, ciphertext digest binding, and authorized payload reads; rework rotates encrypted payloads and preserves previous review reasons. Controller-only policy adds `key_1` production mode and per-call/rolling-window cycle reservations. Controller-attested recovery adds per-organization read/key access and audited ownership transfer with old-owner removal and membership-role correction. Fifty-one service methods, 74 PocketIC tests, 122 frontend tests. **Acceptance remains open:** independent cryptographic review of both encryption designs, production key/cycles and recovery-policy approval, binary media and mainnet/device acceptance. |
| ICP-07c | Farm registry administration added | The registry screen lists organizations, locations and farms with total farm counts derived locally from `list_my_farms`. It creates locations through `create_my_location` and farms through `create_my_farm`, with per-attempt idempotency keys. A location can exist without a farm; the atomic setup method remains for the setup flow. Verified in the browser: an existing location with farms, a new location created and selected, and a farm added to that new location. Twenty service methods, forty-nine PocketIC tests, sixty-seven frontend tests. |
| ICP-07b | Organization and membership administration added | `list_organization_members` and `revoke_membership` are owner-only (`ManageMembers`), bounded, idempotent and audited; the recorded owner cannot be revoked. The organization screen lists/creates organizations, shows the caller's role, lists members, grants `Member`, and revokes. A pre-existing contract bug surfaced during the browser pass: Rust encodes `MembershipRole` as `Owner`/`Member` while the `.did` declared lowercase, so every membership read failed to decode. The `.did` now matches the wire format. Twenty service methods, forty-nine PocketIC tests, sixty-four frontend tests. **7c (farm registry administration) landed separately.** |
| ICP-07a-3 | Local replica and browser verification complete | The browser pass found and fixed two deployment defects: the asset canister served its default 404 for client routes (now `_redirects` serves the SPA shell with an `/assets/*` 404 rule first), and AuthClient verified local delegations against the mainnet root key (now `resolveIcpAuthAgentOptions` gives it the same loopback host/root-key policy as the actor). Verified in the browser against the local replica: local Internet Identity sign-in, session restore after reload, the organization list, an atomic location + first farm, the existing-location list with total farm counts, and a second farm added to that location. Local II requires `backend_origin` to be the **backend** canister origin, `dev_csp = true`, and the auth client's `identityProvider.canisterId` to be the backend canister. Mainnet and custom-domain behavior remain unverified. |
| ICP-07a-2 | Location Setup moved to the ICP session and registry | Four PRs: a shared ICP session/actor provider (with session restore and a restoring state), an atomic `create_my_location_with_farm` write, a typed registry data layer, and the `LocationSetupPage` rewrite. The screen reads the three caller-scoped lists, creates a location and first farm atomically, and adds a farm to an existing location. Gateway-only fields (boundaries, farm type/area/description, owner-decision references, starter scopes) are explicitly out of the Phase 1 record rather than silently dropped; the legacy workflow remains at `/operator/`. Twenty service methods, forty-nine PocketIC tests, sixty-seven frontend tests. |
| ICP-07a-1 | Caller-scoped list reads added | `list_my_organizations`, `list_my_locations` and `list_my_farms` are update calls with bounded cursor pages (default 25, maximum 100). Organization visibility is derived from ownership/membership while walking the shared map under `ORGANIZATION_SCAN_BUDGET`; location and farm lists authorize with the same `may_read_registry` rule as the single-record reads and scan only the organization's key prefix, so a foreign organization and a missing one both return `NotFound`. Every denial is paired with a positive read, and cross-tenant isolation is asserted in both directions. Twenty service methods, forty-nine PocketIC tests. **7a-2 (the `LocationSetupPage` data-layer rewrite) and 7a-3 (local-replica/browser verification) landed separately.** |
| ICP-06++ | Non-owner member grants added | `add_member(organization, principal, role, key)` is the only operation in this canister where a caller names a subject other than itself, so it has its own capability (`ManageMembers`, owner-only) rather than riding on an administrative umbrella. `MembershipRole` gained `Member` — registry reads plus independent `ReviewEvidence`, but no registry writes, audit reads, or membership grants. `Owner` is **not grantable** through `add_member`: `organization.owner` is the single field that makes an owner, so a granted owner membership would be a second record that disagrees with it and wins. Refused with that reason rather than silently downgraded, because a caller that asked for ownership and received membership would believe it had been given more. Seven PocketIC tests, every denial paired with a positive in the same test. Twenty-seven service methods, fifty-seven PocketIC tests. **Still absent:** invitations, ownership transfer, account linking and recovery. |
| ICP-06+ | `Location` and `Farm` records added (point-only) | `Location` and `Farm` are Candid records with `ReadRegistry` / `ManageRegistry` capabilities, four canister methods (`create_my_location`, `get_my_location`, `create_my_farm`, `get_my_farm`), slug indexes scoped by organization, idempotency receipts namespaced per operation, and audit subject kinds `location` / `farm`. Twenty service methods. Forty-nine PocketIC tests, including the slug index and the counter surviving an upgrade, and a foreign location id failing to accept a farm. Point-only by test rather than by comment: a test reads the record's own field names and fails if a boundary, polygon or geometry field appears, naming ADR-ICP-010 as the gate. Member grants landed separately as increment 4c. |
| ICP-06 | Multi-principal and multi-organization acceptance added | Caller-derived profile, organization owner membership, idempotency receipt, and audit entry compile. Nineteen `kokonut-policy` unit tests and forty-nine PocketIC canister tests cover anonymous denial per capability (unit, `whoami`, and with or without a membership), owner access, non-owner owner-role access, cross-organization and cross-principal denial in both directions, unregistered-principal refusal, input validation before any write, idempotency replay and conflict, counter continuity across upgrades, and two principals with two organizations reading only their own organization, membership and audit. Scope limit recorded rather than implied: every membership is the owner membership created with the organization — there is no add-member method, so the non-owner *grant* path is covered only by policy unit tests. Broader roles, invitations, account linking and recovery remain open. |

## Phase 0 closure

Every Phase 0 deliverable now has evidence. The last gap was the development
canister deployment procedure, which did not exist.

| Deliverable | Evidence |
|---|---|
| PRD accepted as target architecture | Recorded in the PRD's status line |
| ADRs 001–010 | [architecture decisions](architecture-decisions.md); 008b and 011 added beyond the required set |
| Rust toolchain and Cargo workspace | `1.94.0` pinned once in `rust-toolchain.toml`, derived by CI rather than repeated |
| ICP manifest and local network | `icp.yaml`; `ic`, `local` environments resolve |
| Frontend build and generated bindings | `icp build` produces the asset bundle; regeneration is diff-gated |
| `kokonut_core` and `kokonut_frontend` shells | Both build and both install locally |
| PocketIC harness | 62 tests at Phase 0 closure, 74 now, including install, call, observation lifecycle, vetKeys and upgrade |
| Candid compatibility check | `check_icp_contract.py`; drift proven in both directions on this repo |
| CI for format, lint, test, build, Wasm and audit | `ci`, `icp`, `gitleaks` are required; `icp` aggregates both foundation builds |
| Development canister deployment procedure | [deployment procedure](deployment-procedure.md) — local path run verbatim, mainnet path marked unverified |
| No production canister or route changes | `deploy/` and `docker-compose.kernel*` untouched |

One exit criterion is explicitly **not** met as written: *"Existing Kernel CI and
deployment configuration remains unchanged."* Deployment configuration is
untouched, but `.github/workflows/ci.yml` did change during this work — a lint step
and the aggregate restructuring. Reading that criterion loosely would be
convenient; it is recorded here as a deviation rather than hidden.

What Phase 0 does not claim: no mainnet deployment, no browser sign-in, no cycles
policy applied to a live canister. Those are Phase 1 and are listed as unverified
in the deployment procedure.

## Phase 1 plan

Phase 1's working plan is [phase 1 plan](phase-1-plan.md): the baseline it is built
from, the three decisions taken on delegated authority and their reasoning, each
exit criterion's real status, and eight increments ordered so a merge is traceable
to the claim it moves.

Two of the six exit criteria are currently **vacuously met** — account linking and
the absence of an unencrypted private payload — because the features they describe
do not exist. That is the correct state and it is not the same as satisfied;
`tests/test_icp_phase_1_plan.py` pins both absences so that adding linking, or a
field on `Profile`, fails a test and forces the control rather than silently voiding
a criterion.

## Phase 2 plan

Phase 2's working plan is [phase 2 plan](phase-2-plan.md), with the
[vetKeys evaluation](vetkeys-evaluation.md). The implemented slices cover
owner-created evidence, independent review, tamper-evident digests, typed data
access, consent-gated public projection, offline metadata capture with stable
idempotency keys and encrypted local source/summary storage,
encrypted-source payloads, rejected-observation rework,
controller-governed vetKey policy and controller-attested recovery. The
documents record the approved `ReviewEvidence` boundary, the absence of a
`Published` state, the evidence counts, the exact limit of the local browser
verification and the independent review and production gates that remain. The
[independent-review preparation brief](independent-review-preparation.md) maps
the Phase 2 stack to its security invariants, reproduction commands and
external review limits.

## Phase 3 plan

Phase 3's working plan is [phase 3 plan](phase-3-plan.md). It proposes a
narrow Rust metric-engine vertical slice: two versioned formulas, deterministic
fixed-point execution, Python differential fixtures, computation provenance,
independent review and a consent-gated public projection. The plan keeps the
legacy calculator catalogue, EVM/EAS, governance/agents and production rollout
out of scope. The standalone `kokonut-metric` kernel is implemented with
`loss_rate_pct` and `first_time_through_yield_pct`, canonical input digests,
12 Python-reference cases and fixed-point half-even rounding. The computation
slice adds controller-only formula registration, authorized draft computation,
stable run/value maps, idempotent receipts, private reads and upgrade
persistence. Independent review now requires `ReviewEvidence` and a different
principal, with replay-safe verification, audit events and a public projection
that fails closed for draft, non-consented or cross-tenant records. The
`/ops/metrics` screen is implemented with a typed data layer and Orca browser
verification of draft computation, independent verification and the public
projection; the legacy gateway metric list remains at `/ops/metrics/legacy`.
The feature-gated [budget probe](metric-budget.md) records instruction counts,
stable-page growth, cycle deltas and the enforced input limits. All five
implementation PRs (#140–#144) are merged; the final source evidence is 51
service methods, 74 PocketIC tests and 122 frontend tests.

## Phase 4 plan

Phase 4's working plan is [phase 4 plan](phase-4-plan.md). It starts the
Celo EAS/Chain Fusion slice from the Phase 3 verified metric: a new versioned
EAS schema preserves fixed-point scale and formula version, an owner-only
`PublishAttestation` capability requires a publisher different from the
reviewer, and deterministic claim/ABI fixtures bind the public proof without
exposing private sources or identifiers. The plan separates durable approved
intents, custom Celo RPC reads, threshold ECDSA signing and reconciliation into
small PRs. It is mock-first: no Celo testnet/mainnet write, schema registration,
production key/controller/cycles approval or live attestation is claimed.

All implementation PRs are merged: #148 deterministic claim/schema/ABI,
#149 owner-only publisher capability, #150 durable intents, #151 Celo RPC
configuration/read verification, #152 threshold signer identity, #153 exact
EIP-1559 signing, #154 submission/reconciliation, #155 typed operator screen,
#156 execution/storage budgets and #157 exact public-summary proof
normalization. Final source evidence is 63 Candid
methods, stable IDs 27–31, 88 passing PocketIC tests plus two ignored budget
probes, and 134 frontend tests. The browser independently re-derives the claim
digest from the public metric projection and checks the complete frozen EAS
payload; the Orca pass exercised the local mocked approve → sign → submit →
reconcile flow. The [attestation budget](attestation-budget.md) records
instruction, cycle, stable-page and payload/response measurements.

**Acceptance remains open:** independent security/cryptographic review, live
Celo chain/schema/resolver/bytecode verification, schema registration,
production key/controller custody, cycles/RPC funding and finality policy, and
testnet/mainnet/device acceptance. No live attestation or production readiness
is claimed.

## Phase 5 plan

Phase 5's working plan is [phase 5 plan](phase-5-plan.md). It sequences
governance records first, durable workflows/outbox second, and supervised
agents third. The owner decisions keep governance roles as records before
grants, limit the first governance surface to organization/location-scoped
circles, roles, assignments, authority domains, tensions and proposals, and
restrict agents to deterministic local draft/submit tasks behind human gates.
The plan starts stable IDs at 32, separates authorization, storage, timer
recovery, outbox and agent execution into small PRs, and keeps Baal writes,
live notifications, model providers, production deployment and autonomous
agent action out of scope. PR15 execution + storage evidence:
[phase-5-budgets](phase-5-budgets.md).

## Phase 7 budgets

Disposable PocketIC [phase-7-budgets](phase-7-budgets.md): geospatial
polygon create/contains/covers/area instructions + stable pages + cycles.
**Not production.**

## Phase 7 canary + recovery rehearsal

[phase-7-canary-recovery](phase-7-canary-recovery.md): owner-gated canary +
incident/rollback runbook + disposable PocketIC snapshot restore. Controller-only
snapshot create/list/load, discarded-branch rollback, owner-audit rollback,
replay/conflict, no duplicate effects, upgrade, and counter/slug/receipt/
audit-sequence reconciliation. **No production canary, restore, controller
transfer, RPO/RTO target, or acceptance.**

## Phase 6 budgets

Disposable PocketIC [phase-6-budgets](phase-6-budgets.md): instruction +
stable-page + cycle measurements for farm activity, inventory, harvest,
traceability, true-cost, allocation, metric rejection. **Not production.**

## Geospatial compute

[Geospatial compute](geospatial-compute.md) (`kokonut-geo`): deterministic
microdegree integer geometry + PostGIS containment/covers fixtures, plus core
canister polygon records at stable ID **56** (`#203`) with authorization,
idempotency, paging, audit, and upgrade tests, plus the `/ops/geospatial`
typed workflow. **No registry attachment or production.**

## Metric formula manifest

Repository-wide [metric formula manifest](metric-formula-manifest.md) +
[machine-readable JSON](metric-formula-manifest.json). Seeded canonical +
extended `metric_definition` formulas, legacy calculators, ad hoc helpers,
implemented ICP formulas, evidence/unit/source/version + verification fields,
unknowns, and per-formula migration gates. Source inventory only; no formula
invented.

## Domain retirement and production rollout

Owner-gated [domain retirement + production-rollout package](domain-retirement.md).
The owner-approved next PR sequence is the
[domain retirement readiness plan](domain-retirement-plan.md): complete
per-domain parity/consumer inventories, synthetic Adelphi import/rollback
evidence, gap fixes, and an owner decision packet while leaving retirement and
production acceptance owner-gated. **No production deployment, mainnet, live
import, legacy retirement, owner sign-off, or production acceptance is
claimed.**

## Candidate import execution

[Candidate import execution](candidate-import.md): `kokonut-import` dry-run +
in-memory execution adapter + separate `kokonut_import` canister for
source-agnostic plans, independent approval, client-receipt apply/rollback
records, reconciliation, and audit with a typed `/ops/import` route. **No live
source, credentials, SQL, target writes, authority switch, permanent
dual-write, production.**

## Chain operations

[Chain operations](chain-operations.md): read-first chain configs, allowlisted
reads, receipts, finality, reorg detection, attestation status, owner-gated
write plans. **No RPC, signer, network, transaction submission, private key,
live writes, production.**

## Provider sandbox adapters

[Provider sandbox adapters](provider-sandbox.md): typed request descriptors,
deterministic transport double, response verification, retry/human decisions.
The measured core attachment exceeds the artifact budget; the owner approved
the separate [provider canister](provider-canister.md) for configs, typed
requests, deterministic sandbox receipts, independent disposition,
reconciliation, idempotency, audit, paging, and upgrade tests under
core-delegated authorization. **No live provider, network, arbitrary
URL/headers/credentials, production, or external effect.**

## Controller custody and recovery

[Controller custody and recovery](controller-recovery.md): threshold
controller policies, break-glass requests, ownership-transfer records,
expiry, revocation, independent approvals. **No key custody, live transfer,
execution, production.**

## Cycle and resource operations

[Cycle and resource operations](cycle-operations.md): extracted
controller-only `kokonut_ops` canister with resource budget configuration +
bounded reads + alert evaluation + audit + top-up policy/request records +
controller recovery policies, break-glass requests, and ownership-transfer
records. **Thresholds are inputs; no top-up execution, automatic top-up,
controller transfer, recovery execution, production thresholds, or SLA.**

## Forms canister

[Forms of Capital canister](forms-canister.md): separate `kokonut_forms`
canister + canonical dictionary + valuation registry/lifecycle + capacity,
diversion, capture-risk, bounded page reporting, and valuation + all-record
JSON export manifests with core-delegated authorization, idempotency, audit,
paging, upgrade tests, and a `/ops/forms` control-plane route. **No
production.**

## Field protocol canister

[Field protocol canister](field-canister.md): separate `kokonut_field`
canister for device registration/approval, participant consent, offline
captures, deterministic sync receipts, evidence manifests/provider
allowlists, and edge-ingestion receipts with core-delegated authorization,
idempotency, audit, paging, upgrade tests, and a typed `/field/protocol`
device/consent/sync route. **No observation writes, binary media, network
listener, provider execution, or production.**

## Analytics canister

[Analytics canister](analytics-canister.md): separate `kokonut_analytics`
canister for projections, report snapshots, export manifests, and
reconciliation with core-delegated authorization, consent-safe public
projection, idempotency, audit, paging, upgrade tests, and a typed
`/ops/analytics` route. **No arbitrary SQL, private source inference, provider,
chain write, or production.**

## Strategy canister

[Strategy canister](strategy-canister.md): separate `kokonut_strategy` canister
for advisory Delphi studies, recommendations, minority reports, and strategy
objectives with core-delegated authorization, independent review, idempotency,
audit, paging, upgrade tests, and typed `/governance/deliberation`,
`/governance/recommendations`, and `/governance/objectives` routes. **No
proposal execution, treasury action, external provider, chain write, or
production.**

## Canister boundary measurements

[Canister boundary measurements](canister-boundary-measurements.md): historical
PR5 raw/shrunk Wasm, stable ID map, source surface, and recommended **no-split**
modular monolith with evidence/chain/analytics extraction triggers. Current
artifact budget evidence is in [cycle-operations.md](cycle-operations.md).
The Phase 7 Completion [integration boundaries](integration-boundaries.md)
record the measured topology implemented for strategy, analytics, field,
import, ops recovery/chain records, and the owner-gated provider extraction.
**No production deployment or external effect is authorized by the proposal.**

## Edge ingestion

[Edge ingestion protocol](edge-ingestion.md): authenticated device payloads,
stable event IDs, idempotent receipts, bounded payloads, narrow protocol.
**No persistent MQTT/WebSocket, arbitrary device command, network listener,
production.**

## Field client protocol

[Field client protocol](field-client-protocol.md): device identity, consent,
offline captures, deterministic dedupe + sync receipts, conflicts, revocation.
**No network, binary media, persistent MQTT/WebSocket, production.**

## Evidence blob storage

[Evidence blob storage adapter](evidence-blob-storage.md): content-addressed
manifests + encrypted metadata + retention/legal holds + provider allowlists.
**No live provider, credentials, binary media, automatic pruning, private
pilot data, production.**

## Phase 7 vetKeys threat model

[Phase 7 vetKeys + encrypted-evidence threat model](phase-7-vetkeys-threat-model.md):
assets, adversaries, trust boundaries, key lifecycle, control matrix, and
independent cryptographic review brief. **Not production key policy or
permission to ingest private data.**

## Phase 9 plan

The owner-approved [Phase 9 pilot acceptance and release readiness plan](phase-9-pilot-acceptance-plan.md)
(26 Dec 2026) shifts to Adelphi pilot acceptance and release readiness while
closing the remaining Phase 8 gaps through bounded, owner-confirmed slices.
It authorizes reporting implementation scopes for remaining domain gaps,
keeps OD-02 browser acceptance deferred, and sequences crypto/operational
readiness plus chain/import preparation inputs. It does not retire any domain,
delete legacy assets, or authorize production, mainnet/live chain, live
providers or real-source import. Preparation records:
[readiness inputs](phase-9-readiness-inputs.md),
[owner decision forms](phase-9-owner-decision-forms.md),
[synthetic import rehearsal](phase-9-synthetic-import-rehearsal.md),
[owner input manifest](phase-9-owner-input-manifest.md) and
[Adelphi acceptance matrix](phase-9-adelphi-acceptance-matrix.md); all unfilled
owner values remain `PENDING — owner input`.

## Phase 8 plan

The owner-approved [Phase 8 domain closure and retirement readiness plan](phase-8-domain-closure-plan.md)
sequences the post-metrics phase: Metrics evidence closure, owner-selected
domain gap slices beginning with True cost LCA/GRI, and owner-gated
retirement/production decisions. It does not retire any domain or authorize
production. Remaining Phase 8 slices are continued in the Phase 9 plan.

## Phase 7 plan

**Proposed** [Phase 7 plan](phase-7-plan.md) — Production pilot acceptance and
ecosystem integration. The ICP-native PRD defines Phases 0–6 only; Phase 7 is
an owner decision. No production, mainnet, legacy retirement, owner sign-off,
or production acceptance is claimed.

The [Phase 7 completion plan](phase-7-completion-plan.md) sequences the
remaining source integrations, frontend/browser parity, documentation
reconciliation, boundary measurements, and owner acceptance-readiness
evidence. It is a proposed tranche, not production authorization.

The [Phase 7 acceptance and owner decision package](phase-7-acceptance-package.md)
records the merged source state, per-domain parity, evidence, remaining browser
gate, and owner decisions. Partial browser evidence is recorded in
[browser-acceptance.md](browser-acceptance.md). **No production acceptance is
claimed.**

## Phase 6 plan

Phase 6 planning: [phase-6-plan](phase-6-plan.md). Phase 5 PR0–PR15 merged;
target per ICP-native PRD *Phase 6 — Domain expansion and consolidation*.
Proposed first concrete integration `kokonut-adelphi` farm operations +
inventory + harvest + traceability with domain-by-domain parity + legacy
retirement + measured budgets + owner-authorized production rollout.
Nothing claimed as production.

## Test coverage

**Current baseline (31 Dec 2026):** `python3 scripts/check_icp_contract.py`
passes **265 core service methods**; all **141** seeded metric keys are
implemented. Historical reviewed-head core manifest-equivalent artifact at #517
reviewed head `6149f152` (ICP foundation run `52468058346`) is **5,270,612
bytes / 5147.1 KiB** (264 core methods). The owner-selected Option B2
attester-verification slice is merged through #539: #539 reviewed head
`ca2c4666` ICP foundation run `53048726884` passed the contract check at 265
methods and its `manifest-build` job built the core module `d628e547…wasm` at
**5,279,775 bytes**; the local manifest-equivalent measurement is **5,280,974
bytes / 5157.2 KiB** (**3034.8 KiB headroom** under the owner-approved 8192
KiB budget; 265 core / 26 Forms / 15 provider / 28 analytics methods). The
exact-commit ledger records reviewed-head CI/Security/ICP runs through #549 in
[cutover-and-ledger.md](cutover-and-ledger.md). The source tree last changed
at the #539 merge `4b8f0edfb25476972806270ccdebe8ca0caa2f0a` (Option B2
attester verification); prior source merge was #517
`ffd417c557cfe144d19604b825d6a0a37243fe84`
(Partner/Public summary visibility and owner-only summary retraction:
[evidence](partner-public-summary-visibility-reporting.md)); `develop` is at
`8d893243` after docs/ledger-only merges through #550 and the exact-commit
ledger records reviewed heads through #549. Phase 9 preparation records are
the [readiness inputs](phase-9-readiness-inputs.md),
[owner decision forms](phase-9-owner-decision-forms.md),
[synthetic import rehearsal](phase-9-synthetic-import-rehearsal.md),
[owner input manifest](phase-9-owner-input-manifest.md) and
[acceptance matrix](phase-9-adelphi-acceptance-matrix.md); Celo production
activation is decomposed into owner-gated [activation plan](phase-9-eas-celo-production-activation-plan.md)
and scope packets for schema registration, production deployment, chain
configuration/signer derivation, resolver attester authorization and
attestation execution. Owner-selected Option B2 attester verification is
implemented and merged in #539 (controller-only `verify_attestation_attester`
plus fresh sign/submit gates; raw-tx disclosure unchanged); live actions
remain unauthorized. All unfilled owner inputs remain `PENDING — owner input`. The earlier Phase 7 baseline (**396
PocketIC tests, 237 frontend tests, 185 core methods**) is historical; current
per-suite totals and exact-head run IDs are recorded in the latest domain
evidence and [cutover-and-ledger.md](cutover-and-ledger.md). Rows below
preserve historical slice evidence and are not current totals.

| Layer | Status |
|---|---|
| Pure Rust unit tests | `kokonut-policy`: twenty-one authorization tests, including independent `ReviewEvidence` and owner-only attestation publication. `kokonut-storage`: eighteen tests for the record contract. `kokonut-identity`: nineteen tests for registry validation, encrypted key-input/digest domains and the version 1 to 2 audit migration. `kokonut-metric`: eleven formula tests plus exact Python differential fixtures. `kokonut-attestation`: eleven kernel tests plus schema/ABI and transaction differential fixtures. `kokonut_core`: twelve canister unit tests including a real sweep over stored version 1 bytes, audit paging arithmetic, observation tamper rejection and encrypted ciphertext digest rejection. |
| PocketIC integration tests | Ninety tests in `rust/canisters/kokonut-core/tests/upgrade_persistence.rs` (88 passing, plus the ignored metric and attestation budget probes): install, caller identity, cross-tenant denial, idempotency, input validation, upgrade persistence, the storage version contract, migration-cursor durability, post-sweep writes, the scoped audit read path, the Phase 1 acceptance suite — two principals owning two organizations, one principal owning two, per-principal membership scoping, and per-principal audit scoping after both principals write into the same canister — the registry suite: location and farm create/read, per-organization slug uniqueness and cross-organization reuse, idempotency replay and conflict, a non-finite coordinate rejected while a valid one beside it still succeeds, a foreign location id failing to accept a farm, and locations, farms, slug indexes and counters surviving an upgrade — the caller-scoped list suite: owner and member lists, empty lists, cross-tenant exclusion in both directions, foreign and missing organizations returning `NotFound`, cursor paging without foreign records, and anonymous denial paired with positive reads — the atomic setup suite: both records created together, replay and conflict, no partial records or consumed ids on failure, and cross-tenant/member denial paired with positive controls — and the membership administration suite: owner list/revoke, member denial, cross-tenant revocation denial, replay/conflict, owner-revocation refusal, and principal-cursor paging — and the observation lifecycle suite: independent review, separation of duties, both cross-tenant directions with positive controls, create/review replay and conflict, public projection gates, pagination, upgrade persistence, revocation replay, digest tamper rejection, vetKeys key release and ciphertext/payload-id uniqueness, multi-device transport keys, encrypted key rotation, plaintext/encrypted rework,
controller-only vetKey policy and cycle-budget enforcement, controller-attested
recovery read/key access including plaintext source visibility, recovery cross-tenant denial in both directions,
policy clearing, audited ownership transfer with old-owner removal and
membership-role correction, and recovery policy upgrade persistence, and the
metric computation suite: controller-only closed-formula registration,
authorized draft computation, exact replay, idempotency conflict, period/consent
validation, member reads, cross-tenant denial with positive controls, invalid
input writing no values, and definitions/values/receipts/counters surviving an
upgrade, independent metric review with replay/conflict and self-review denial,
public projection gates for draft/non-consented/cross-tenant records, metric
verification audit visibility, and review/public state surviving an upgrade,
and the Phase 4 attestation suite: deterministic claim/schema/ABI fixtures,
owner-only publisher authorization, publisher/reviewer separation,
content-addressed intents, Celo RPC chain/code/schema/resolver verification,
threshold-ECDSA signer derivation, exact EIP-1559 signing, durable
submission/reconciliation, ambiguous sends, reverted receipts, reorg recovery,
one pending nonce lineage and upgrade persistence. |
| Migration contract | Strict reject of unknown versions, ordered chain, bounded resumable sweep and durable cursor, all unit tested; the canister sweep is tested end to end on stored version 1 records. |
| Frontend tests | 134 Vitest tests: `icp-client` configuration/derivation-origin rules (including the AuthClient agent's loopback host and root-key policy), the ICP session state machine (anonymous and principal-mismatch refusal, restore, actor lifecycle), the location-setup data layer (pagination, error mapping, request mapping, idempotency keys, farm counts), the organization administration data layer (organization/membership reads, principal-cursor paging, grant/revoke payloads, role labels), the farm registry data layer (location creation, sub-region encoding, canister errors), the observation data layer (UI-ready nullable lifecycle records, create/submit/review payloads, cursor pagination, public projection, reviewer controls), and the field capture suite (real IndexedDB persistence, principal isolation, stable create/submit keys, create/submit retry boundaries, final local-write failure, owner-only capture, JSON-safe registry caching, passphrase-vault verification, encrypted source/summary round trips, context binding, and legacy plaintext migration), the encrypted payload suite (authenticated associated data, tenant/payload mismatch, digest verification, algorithm rejection, prepared-payload retry identity and payload mapping), and the rework suite (state and attribution mapping, missing rework records and request trimming), the vetKey production-policy data layer (configuration and usage mapping), and the recovery data layer (policy mapping, recovery observation pagination, and ownership recovery), the metric data layer (closed formula mapping, typed loss/first-time-through inputs, cursor pagination, review-reason trimming, public projection mapping, exact scaled-value formatting and bigint idempotency fingerprints), and the attestation data layer (chain/signer/intent/signing/submission/reconciliation mapping, cursor paging, exact claim canonicalization and ABI re-encoding against all Python fixtures, digest-only and substituted-payload tamper rejection), and the deployed SPA fallback rules. Typecheck, `oxlint` and the production build are gated. |
| Deployment procedure | `tests/test_icp_deployment_procedure.py` holds the document to the CLI surface and to `icp.yaml`: every command uses a real subcommand, the interactive-prompt trap is recorded with the way past it, recorded canister IDs are marked disposable, the verified and unverified paths stay separated, and the Phase 0 deviation stays written down. |

`scripts/ci-icp-pocket-ic.sh` provisions the PocketIC server binary, the pinned
Binaryen 132 `wasm-opt` archive and the wasm, then runs the whole suite. It
needs `cargo`, `curl`, `gzip`, `tar` and `sha256sum`/`shasum`; no ICP CLI, `dfx`
or Docker.

### Deliberate test gaps

- No upgrade test starts from a genuinely older *installed* Wasm, because no
  pre-migration build is published. Migration is proven instead by stored
  version 1 fixtures going through the canister's real sweep.
- The audit read path is authorized per organization, but there is no
  per-subject index: a page walks the global sequence and filters, bounded by
  `AUDIT_SCAN_BUDGET`. That is correct and bounded but does linear work per page;
  a secondary index keyed by subject is the next step if audit volume grows.
- Audit reads are update calls (ADR-ICP-009), so they are not certifiable by a
  browser today. Serving them as certified queries needs a reviewed
  certified-data design.
- Only audit records have a version 2 layout. Profile, organization, membership
  and idempotency records remain at version 1 and have no migration step.

These are recorded rather than implied to be covered.
