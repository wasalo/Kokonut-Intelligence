# Phase 7 integration boundaries and topology

**Status:** topology approved for Phase 7 Completion and implemented in the
merged canisters, including the owner-approved `kokonut_provider` extraction;
live provider execution remains a separate owner-gated decision. **This
document does not authorize production deployment, stable-ID migration, or any
external effect.**

**Original boundary-measurement head:** `c8951c01b45d9d229f90374112302a38f15df3ac`
(PR #225). **Phase 7 Completion measured head:** `057e0ee9a842cf5988c63cb721d623befa72cf1f`
(PR #240). **Provider extraction measured head:**
`2b2eaa39b38340b32d60751b5be8f0702291abdf` (PR #247 head; merged as
`9a466c63a90a38be36adf2267c470298119092db`). **Method:**
`scripts/ci-icp-pocket-ic.sh` on the pinned toolchain, including raw Wasm,
`ic-wasm shrink`, and the manifest-equivalent metadata-wrapped artifact.
**Budget:** **8192 KiB** per canister (owner-raised 28 December 2026 from
5120 KiB, which was raised from 4096 KiB on 21 December 2026; see
[wasm-opt-packaging.md](wasm-opt-packaging.md)). References to 5120/4096 KiB
below are historical measurements/decisions at the stated heads.

## 1. Measured baseline

| Canister | Raw Wasm | Shrunk | Manifest artifact | Headroom | Methods |
|---|---:|---:|---:|---:|---:|
| `kokonut_core` | 4352.7 KiB | 4015.7 KiB | **4062.4 KiB** | **33.6 KiB** | 183 |
| `kokonut_ops` | 744.3 KiB | 685.0 KiB | **688.4 KiB** | 3407.6 KiB | 13 |
| `kokonut_forms` | 1108.5 KiB | 1020.1 KiB | **1029.3 KiB** | 3066.7 KiB | 23 |

Full suite at this head: **388 passed, 0 failed, 5 ignored**. Contract checks:
183 core, 13 ops, 23 forms methods. The frontend baseline is 172 tests.

Core cannot absorb the remaining domains as one undifferentiated block. The
ops and Forms extractions are the precedent: split only where ownership,
security, or scaling is defensible, and keep core as the identity/membership
authority.

## 2. Topology decision requested

Approve the following **proposed** placement for implementation. A canister is
created only when its PR is ready; this document is not a deployment action.

| Capability | Proposed home | Reason | Authority and effects |
|---|---|---|---|
| Generic integration delegation | `kokonut_core` | Reuse one bounded mechanism instead of duplicating Forms-style methods for every canister | Controller configures a domain canister; only that canister can request point-in-time organization/location role checks |
| Advisory strategy/Delphi | **new `kokonut_strategy`** | Advisory records are separable from core governance writes; independent upgrade and budget | Core-delegated reads/writes; human lifecycle gates; no proposal/treasury execution |
| Analytics/reporting | **new `kokonut_analytics`** | Read-heavy projections and exports have a different scaling and rebuild lifecycle | Core-delegated reads; explicit public allowlist; no source-domain writes |
| Field, evidence manifests, edge receipts | **new `kokonut_field`** | Device identity, consent, offline replay, and private evidence are a distinct trust boundary | Core-delegated org/location checks; device/consent checks; client-mediated observation writes |
| Candidate import | **new `kokonut_import`** | Approval, dry-run, execution, and tombstone state are a high-risk migration boundary | Core-delegated requester/approver; independent approval; client-mediated target writes; no source connection |
| Controller recovery records | existing `kokonut_ops` | Operational, controller-only records fit the extracted ops boundary | Controller-only threshold/expiry/revocation records; no controller/key execution |
| Read-only chain observations | existing `kokonut_ops`, after reconciliation with Phase 4 core state | Keeps generic chain observations separate from the core attestation signer | Controller-only read allowlists/receipts; no signer, RPC, or writes |
| Provider/outbox execution | **new `kokonut_provider`** (owner-approved) | Attaching the provider sandbox to core exceeded the 4096 KiB budget; provider configs/requests/receipts/reconciliation are separable | Core-delegated authorization; deterministic sandbox only; client-mediated reconciliation; no core outbox mutation |

No canister-per-user, per-farm, or per-organization topology is proposed. No
existing stable map is moved or renumbered by this document.

## 3. Core delegation budget

The preferred core addition is one generic integration registry and one
internet-facing authorization method, rather than Forms-specific copies:

- append-only core stable ID **59**: `INTEGRATION_CANISTERS`, keyed by a closed
  integration-domain enum (`strategy`, `analytics`, `field`, `import`,
  `provider`);
- `configure_integration_canister(domain, principal)`: controller-only;
- `integration_authorize(domain, organization_id, location_id, principal)`:
  callable only by the configured canister for that domain, returning the
  same point-in-time `MembershipRole` semantics as `forms_authorize`.

The generic delegation implementation was measured before the strategy
canister build and refreshed at the final Phase 7 head after the ECDSA
dependency update:

| Core artifact | Raw | Shrunk | Manifest | Headroom |
|---|---:|---:|---:|---:|
| Baseline (PR #225) | 4352.7 KiB | 4015.7 KiB | 4062.4 KiB | 33.6 KiB |
| Delegation + agent denial (185 methods, initial measurement) | 4376.6 KiB | 4037.3 KiB | 4084.3 KiB | 11.7 KiB |
| Delegation + agent denial (185 methods, final `057e0ee9`) | 4377.2 KiB | 4037.9 KiB | 4084.8 KiB | 11.2 KiB |
| Delegation + `Provider` integration domain (185 methods, provider extraction) | 4377.3 KiB | 4038.0 KiB | **4085.0 KiB** | **11.0 KiB** |

The generic design fits, but the remaining core headroom is now **11.0 KiB** at
the provider extraction head. Further core additions must be treated as
exceptional. If a later change exceeds the current **8192 KiB** budget
(owner-raised 28 December 2026), stop and propose a reviewed extraction before
merging. Do not weaken the artifact gate or silently move
core state.

The integration canisters are measured independently:

| Canister | Raw | Shrunk | Manifest | Headroom | Methods |
|---|---:|---:|---:|---:|---:|
| `kokonut_strategy` | 1096.8 KiB | 1010.8 KiB | **1018.2 KiB** | **3077.8 KiB** | 27 |
| `kokonut_analytics` | 896.6 KiB | 824.9 KiB | **830.3 KiB** | **3265.7 KiB** | 16 |
| `kokonut_field` | 1161.7 KiB | 1070.6 KiB | **1078.9 KiB** | **3017.1 KiB** | 24 |
| `kokonut_import` | 1051.5 KiB | 969.1 KiB | **975.0 KiB** | **3121.0 KiB** | 16 |
| `kokonut_ops` (recovery + read-only chain records) | 1181.4 KiB | 1088.9 KiB | **1099.1 KiB** | **2996.9 KiB** | 34 |
| `kokonut_provider` | 923.4 KiB | 850.8 KiB | **856.0 KiB** | **3240.0 KiB** | 12 |

The existing Forms delegation (`configure_forms_canister` / `forms_authorize`,
stable ID 58) remains unchanged. A later consolidation is allowed only as its
own compatibility-reviewed PR.

### Client-mediated writes

New canisters must not invent distributed ACID transactions:

- Field captures are authorized/receipted by `kokonut_field`; the authenticated
  participant's client submits the observation to core with the same stable
  idempotency key and records the reconciliation result back in field.
- Import plans and approvals live in `kokonut_import`; the authorized client
  applies accepted records to the target canister using existing idempotent
  methods and records target receipts/tombstones back in import. A target
  conflict stops the affected apply and is reconciled, not hidden.
- Analytics rebuilds record source versions/digests and stale/missing state;
  they never write source domains.
- Every cross-canister flow has bounded retries, explicit conflict/human
  states, replay tests, and reconciliation. "Exactly once" delivery is not
  claimed.

## 4. Proposed stable-ID ownership

New canisters start at ID 0 inside their own storage namespace. IDs are
append-only and never renumbered or reused. Exact record layouts are finalized
in each canister PR.

| Canister | Initial ID range | Planned records |
|---|---|---|
| `kokonut_strategy` | 0–7 | Core principal, studies, recommendations, minority reports, objectives, idempotency receipts, audit events, audit counter |
| `kokonut_analytics` | 0–6 | Core principal, projections, report snapshots, export manifests, idempotency receipts, audit events, audit counter |
| `kokonut_field` | 0–11 | Core principal, devices, consent grants, captures, sync receipts, evidence records (5), idempotency receipts, audit events, audit counter, device sequence high-water marks, storage providers (10), edge receipts (11) |
| `kokonut_import` | 0–7 | Core principal (0), plans/mappings (1), dry-runs (2), executions/reconciliation (3), tombstones (4), idempotency receipts (5), audit events (6), audit counter (7) |
| `kokonut_ops` | append 6+ | **6–8 controller recovery records; 9–11 read-only chain configs/receipts/reorgs implemented**; existing IDs 0–5 unchanged |
| `kokonut_provider` | 0–5 | Core principal (0), provider configs (1), typed requests/sandbox receipts (2), idempotency receipts (3), audit events (4), audit counter (5) |
| `kokonut_core` | append 59+ | Integration canister registry only if the measured generic delegation design fits; `Provider` variant appended to the approved domain enum |

## 5. Security and ownership matrix

| Canister | Private data | Human gates | External effects |
|---|---|---|---|
| Strategy | Advisory text, evidence references, participant-linked Delphi state | Creator/submitter cannot verify or reject own recommendation; publish/verify separation | None |
| Analytics | Private projection/report source references; public output only through explicit allowlist | Verification/publication remain separate; public requires consent + non-empty summary | None |
| Field | Device keys/references, consent, capture digests, encrypted evidence metadata | Device approval and consent are independent; revoked/expired device or consent blocks sync | None; client submits observation |
| Import | Source checksums/mappings/dry-run results; no source credentials | Requester cannot approve own plan; rollback requires original independent approver + reason | None; client applies to target |
| Ops recovery/chain records | Controller policy references and chain observation digests | Threshold independent approvals; no self-approval; expiry/revocation | None |

All protected reads/writes re-check current authority before returning replay
receipts. Unknown routes stay protected. Public analytics projections are the
only intentionally public surface and must fail closed on draft, unverified,
no-consent, empty-summary, or cross-tenant state.

## 6. Provider/outbox decision gate

Provider integration is not allowed to become an arbitrary HTTP bridge:

1. The provider PR first measures the smallest core change that attaches the
   existing typed/sandbox adapter to `dispatch_workflow_outbox_once` and its
   durable delivery state. With only **11.0 KiB** of core headroom at the
   provider extraction head, a provider integration must not be assumed to fit.
2. If the manifest stays within **4096 KiB**, core remains the outbox/provider
   boundary and no new canister is created.
3. If it does not fit, the PR stops and proposes a separate extraction with
   measured state-migration, caller-cohort, and cross-canister reconciliation
   evidence. A provider canister must not poll or mutate core outbox state by
   implied authority.
4. Live providers remain a separate owner-selected adapter/credential/
   reconciliation decision regardless of topology.

The [provider boundary measurement](provider-boundary-measurement.md) is
complete: the smallest core probe measured **4117.8 KiB** against the
**4084.3 KiB** baseline, exceeding **4096 KiB** by **21.8 KiB** before its
Candid was even added. The owner approved the separate `kokonut_provider`
extraction for deterministic sandbox records only; it is implemented in
[provider-canister.md](provider-canister.md). The core `Provider` integration
domain was appended to stable ID 59 and measured within the unchanged budget
(**4085.0 KiB**, **11.0 KiB** headroom). Core outbox code remains unchanged;
live provider and production effects remain a separate owner gate.

## 7. Required evidence for each new canister

- `icp.yaml`/canister recipe, Candid, generated bindings, CI classification,
  and the same raw/shrink/manifest artifact checks as core/ops/forms.
- Stable IDs, versioned records, bounded payloads, idempotency, replay/conflict,
  paging, audit, upgrade persistence, and recovery/reconciliation tests.
- Core delegation configuration/rotation/audit tests and cross-tenant denial
  with positive controls.
- Multi-canister PocketIC tests for authorization and client-mediated writes;
  no duplicate effects and no hidden cross-canister atomicity claim.
- Orca Internal Browser evidence for human workflows, including denial, error,
  and empty states. No screenshot claim without an actual capture.
- Exact head, PR, CI/Security run IDs, artifact hashes, and independent review.

## 8. Approval requested

The implementation sequence assumes approval of the **placement** in §2, not
of production or external effects. If a placement is rejected, the affected
track pauses while the boundary PR is revised; other tracks may proceed only
when their placement is approved.