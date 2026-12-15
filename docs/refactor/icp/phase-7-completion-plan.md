# Phase 7 completion plan — Integration, parity, and acceptance readiness

**Status:** owner-approved scope; implementation merged to `develop`; owner
acceptance package prepared. This is **Phase 7 Completion**; it does not
assert production acceptance. **No production deployment, live provider/chain
write, live import, legacy retirement, controller transfer, owner sign-off, or
production acceptance is claimed or authorized.**

**Baseline:** `develop` at
`f301d4aabecae2dae54b5a882a562d45610613f8` (PR #224). `kokonut-adelphi`
remains the canonical pilot. `main` is untouched.

## 1. Outcome

Finish the remaining source-level Phase 6/7 integrations so the selected
Adelphi pilot can be exercised end to end without hidden legacy dependencies,
then produce a per-domain parity and acceptance-readiness package for the
owner. Production acceptance is a separate owner decision.

The phase ends when:

- every selected kernel has canister storage, Candid, generated bindings,
  authorization, idempotency, paging, audit, upgrade evidence, and a typed
  frontend path where a human workflow exists;
- cross-tenant denial is paired with positive controls, and replay re-checks
  current authorization before reading private receipts;
- browser-visible workflows are rendered and exercised against local or
  disposable infrastructure, with accessibility and error states checked;
- per-domain parity, source-lineage, reporting/export, and consumer inventories
  are documented, including what is not yet covered;
- budgets, upgrade/recovery evidence, and the owner-gated canary/rollback
  package are refreshed for the exact release candidate;
- the owner has the evidence needed to select, reject, or defer each production
  gate. This plan does not make that selection.

## 2. Explicit non-goals

- Production deployment, mainnet, live chain writes, Baal/Gnosis writes,
  controller transfer, legacy retirement, or production acceptance.
- Live provider calls, arbitrary URLs/tools/code/credentials, or live source
  database connections. Provider and import adapters stay deterministic or
  source-agnostic until separately authorized.
- Binary media, private pilot data, plaintext secrets, or a production
  retention/jurisdiction policy.
- Autonomous agent verification, publication, attestation, approval, spending,
  self-grant, elevation, or external effects.
- Invented formulas, units, scales, rounding, consent, SLA/RPO/RTO, capacity
  thresholds, or production acceptance.
- A new canister without measured boundary evidence and owner approval. The
  **4096 KiB** artifact budget remains unchanged.
- Permanent dual-write or an authority switch hidden inside an import.

## 3. Verified baseline

### 3.1 Current artifacts and evidence

| Canister | Manifest artifact | Service methods | Stable IDs |
|---|---:|---:|---|
| `kokonut_core` | **4062.4 KiB** | 183 | 0–58; **57 reserved**, 58 Forms delegation |
| `kokonut_ops` | **688.4 KiB** | 13 | 0–5 |
| `kokonut_forms` | **1029.3 KiB** | 23 | 0–9 |

- Full PocketIC suite at the baseline: **388 passed, 0 failed, 5 ignored**.
- Frontend at the baseline: **172 tests**, typecheck, lint, production build.
- Native and wasm Clippy with `-D warnings`; bindings reproduction; contract
  checks; secrets/diff checks.
- Core has **33.6 KiB headroom**. New core functionality must not be assumed
  to fit; each integration starts with a boundary measurement.

### 3.2 Integrated already

- Identity, organizations, memberships, registry, observations, encrypted
  payloads, recovery policies, metrics, attestations, governance records,
  durable workflows/outbox, supervised agents, farm activity, inventory,
  harvest, traceability, true-cost records, and geospatial polygons in core.
- `kokonut_forms`: dictionary, valuations/lifecycle, capacity/diversion/risk,
  reporting, valuation and all-record export, `/ops/forms` workflows.
- `kokonut_ops`: budgets, alert evaluation, audit, and top-up policy/request
  records with independent controller decisions.
- Phase 7 disposable budgets and snapshot/canary/recovery rehearsal.

### 3.3 Source kernels that still need integration or reconciliation

| Kernel | Current state | Remaining source work |
|---|---|---|
| Advisory governance strategy (`#187`) | Pure `kokonut-governance::strategy` | Canister records/authorization/replay/upgrade + Candid/bindings + Delphi/recommendation UI |
| Analytics projections (`#188`) | Pure `kokonut-analytics` | Projection/report/export storage, public allowlist, rebuild/reconcile, UI |
| Provider adapters (`#189`, `#202`) | Pure typed adapter + deterministic sandbox | Workflow/outbox integration and reconciliation; no live provider |
| Candidate import (`#191`, `#205`) | Pure dry-run + in-memory execution adapter | Canister plans, approval, atomic apply, tombstone rollback, reconciliation, UI; no source connection |
| Evidence blobs (`#196`) | Pure manifest/retention/provider contracts | Canister manifest/evidence records bound to observations; no binary media/provider |
| Field protocol (`#197`) | Pure device/consent/offline/sync protocol | Canister device/consent/receipts + browser queue integration |
| Edge ingestion (`#198`) | Pure envelope/gateway protocol | Canister ingest/receipts; no network listener or bridge |
| Controller recovery (`#201`) | Pure threshold/break-glass/transfer records | `kokonut_ops` records and reads; no controller/key execution |
| Chain operations (`#204`) | Pure read-first records | Reconcile with existing Phase 4 core chain/attestation state; read-only integration only |
| Geospatial (`#203`) | **Integrated in core**, stable ID 56 | Typed frontend workflow + update stale status doc |
| True cost (`#183`, `#186`) | Integrated in core | Typed frontend workflow + reporting/export review |

### 3.4 Documentation reconciliation

- `geospatial-compute.md` now distinguishes the pure kernel (`#190`) from the
  later core polygon integration (`#203`, stable ID 56).
- `domain-retirement.md` now has a per-domain source-state matrix instead of a
  generic pending list that included already integrated domains.
- The README now carries the exact current test/contract baseline while
  preserving older slice counts as historical evidence.

## 4. Owner decisions

Recorded on 13 December 2026:

1. **Scope:** all remaining kernels and frontend workflows in §3.3.
2. **Sequencing:** delegated to the implementation agent. Governance/analytics
   go first after the documentation and boundary prerequisites, followed by
   field/evidence/edge, provider/import, and recovery/chain reconciliation.
3. **Phase name:** Phase 7 Completion.
4. **Browser acceptance:** Orca Internal Browser. Screenshots and interaction
   claims are made only when actually captured there.
5. **Fixtures:** synthetic Adelphi fixture data may be seeded for development
   and testing, including parity and import dry-run evidence. This does not
   authorize private pilot data or a live production import.

Still required before the relevant gate:

- measured topology evidence and owner approval for any new canister. Core
  delegation remains the identity/membership authority; no duplicate
  membership registry;
- independent security/cryptography reviewers for encrypted evidence,
  recovery, and release evidence;
- separate authorization for live providers, live chain writes, real data
  import, production deployment, controller transfer, legacy retirement, and
  production acceptance.

## 5. Workstreams and PR sequence

One concern per PR. Kernel, canister, and frontend changes stay separate where
they can be reviewed independently.

| Order | Branch / concern | Required evidence | Depends |
|---|---|---|---|
| 0 | `docs/icp-phase-7-completion-plan` | This plan, baseline matrix, owner decision list, no code | — |
| 1 | `docs/icp-integration-status` | Correct stale geo/domain/retirement/test-count docs against exact source and PR history | 0 |
| 2 | `chore/icp-integration-boundaries` | [Measured raw/shrunk/manifest artifacts, stable-ID map, cross-canister and ownership analysis, proposed topology](integration-boundaries.md); no split without owner approval | 0 |
| 3 | `feat/icp-true-cost-screen` | Typed client + `/ops/true-cost` or approved route, human gates, statements/controls, Vitest and render checks | 1 |
| 4 | `feat/icp-geospatial-screen` | Typed client + polygon create/list/contains/covers/area UI, planar/microdegree limits, tests | 1 |
| 5 | `feat/icp-governance-strategy` | Canister-backed Delphi studies/recommendations/advisory lifecycle, core-delegated auth, independent review, replay/paging/audit/upgrade | 2 |
| 6 | `feat/icp-governance-strategy-screen` | `/governance/deliberation` + recommendation review on ICP, participant/consent boundaries, no legacy Gateway dependency | 5 |
| 7 | `feat/icp-analytics-projections` | Projection/report snapshot/export records, verified-source gates, consent-safe public allowlist, rebuild/reconcile, bounded queries | 2 |
| 8 | `feat/icp-analytics-screen` | Typed report/projection UI + public allowlisted projection; browser render and error states | 7 |
| 9 | `feat/icp-field-protocol` | Device registration/approval/revocation, consent, offline captures, sync receipts, cross-tenant/replay/upgrade | 2 |
| 10 | `feat/icp-evidence-manifests` | Evidence records + blob manifests/chunks/digests/retention/legal holds bound to authorized observations; no binary/provider | 9 |
| 11 | `feat/icp-field-client-integration` | Browser encrypted queue uses protocol/core sync, deterministic dedupe, conflict/revocation UX, target-browser evidence | 9, 10 |
| 12 | `feat/icp-edge-ingestion` | Canister ingest endpoints + stable receipts/idempotency; deterministic edge double, no listener/bridge | 9 |
| 13 | `feat/icp-provider-outbox-integration` | Provider config/request/receipt/reconciliation records on durable outbox, deterministic sandbox outcomes, no live provider | 2 |
| 14 | `feat/icp-import-canister` | Source-agnostic import plan, dry-run, independent approval, atomic apply, tombstone rollback, reconciliation; no source connection | 2, 5–13 as selected |
| 15 | `feat/icp-import-screen` | Typed import review/approval/reconciliation UI, dry-run and conflict display, no authority switch | 14 |
| 16 | `feat/icp-ops-recovery-records` | Controller policy, break-glass, ownership-transfer records in `kokonut_ops`; threshold/expiry/revocation/audit; no execution | 2 |
| 17 | `chore/icp-chain-ops-reconciliation` | Map pure chain-ops records onto existing Phase 4 chain/attestation state; integrate only non-duplicate read-only records | 2 |
| 18 | `chore/icp-integration-budgets` | Raw/shrunk/manifest sizes, instruction/query/storage/cycle distributions, upgrade/replay/recovery evidence at exact head | 3–17 |
| 19 | `chore/icp-browser-acceptance` | Local/Orca render, accessibility, console/network checks, role/denial/error states, screenshots only if captured | 3–17 |
| 20 | `chore/icp-pilot-acceptance-package` | Per-domain parity/consumer inventory, dry-run/reconciliation/rollback evidence, refreshed canary runbook, owner checklist | 18, 19 + owner inputs |

Folding rules:

- PR 2 may require prototype branches, but prototypes are not evidence until
  rebuilt and measured at the exact head.
- If the owner selects only one track, PRs for the other tracks move to a later
  tranche rather than expanding the current PR.
- Live provider/chain/import execution is a different owner-authorized phase.
- PR 20 prepares evidence; it does not record production acceptance.

## 6. Acceptance criteria per integration

- Append-only stable IDs with documented ownership and no renumber/reuse.
- Candid source and generated bindings reproduce cleanly; contract checks pass.
- Core/ops/forms boundaries stay explicit. Any new canister is measured and
  owner-approved before merge.
- Authentication and current authorization are checked before replay data is
  returned. Revoked/expired access cannot read old receipts; re-grant restores
  exact replay only where the domain permits it.
- Cross-tenant denial is tested in both directions with positive controls.
  Anonymous, non-controller, wrong-role, and missing-record behavior follows
  the existing `NotFound`/closed-error conventions.
- Writes are idempotent, bounded, and audited exactly once. Changed input under
  the same key conflicts; duplicate ids cannot create duplicate effects.
- Lists use stable cursors and bounded limits. Reports identify page scope and
  do not imply global totals unless the source defines them.
- Human review is independent where required. Agents cannot verify, publish,
  attest, approve, spend, or execute external effects.
- Upgrade persistence covers records, receipts, counters, delegations, and
  audit. Recovery evidence reconciles externally visible IDs and sequences.
- Frontend tests cover data mapping, errors, idempotency fingerprints, role
  controls, and rendered output. Browser claims require actual browser evidence.
- No private evidence, secrets, arbitrary external calls, binary media, or
  production claims enter the change set.

## 7. Phase exit evidence

1. Exact commit, PR list, CI/Security run IDs, independent reviews, toolchain
   versions, Candid/bindings hashes, raw/shrunk/manifest artifact sizes, and
   artifact hashes.
2. Per-domain parity matrix: fields, lifecycle, permissions, evidence, replay,
   paging, audit, reporting/export, source lineage, and consumer inventory.
3. Synthetic Adelphi dry-run/reconciliation/rollback evidence with source
   checksum, mapping, counts, rejects/conflicts, and no legacy authority
   switch. Real data requires a separate owner-approved import.
4. Refreshed budgets and recovery rehearsal for every selected canister.
   Observed values are measurements, not invented thresholds.
5. Browser/accessibility/operational UX evidence for every selected human
   workflow, including denial and failure states.
6. Updated `domain-retirement.md` gates and an owner decision record for each
   selected domain: proceed, repeat evidence, defer, or stop.

## 8. Owner-gated follow-on phase

Only after this source tranche and the owner inputs in §4:

1. Approve exact release/source/mapping and production topology.
2. Supply controller/cycles/recovery/monitoring/incident ownership and
   approved thresholds.
3. Authorize any real import, provider, chain, controller, deployment, or
   legacy-cutover action separately.
4. Run the owner canary/backup/restore/incident rehearsal and record observed
   facts.
5. Obtain independent security/domain/operational review.
6. Record production acceptance and per-domain retirement explicitly. No
   agent may record them.

## Links

- [Phase 7 acceptance and owner decision package](phase-7-acceptance-package.md)
- [Phase 7 browser acceptance evidence](browser-acceptance.md)
- [Phase 7 plan](phase-7-plan.md)
- [Domain retirement and production-rollout package](domain-retirement.md)
- [Domain retirement readiness plan](domain-retirement-plan.md)
- [Canister boundary measurements](canister-boundary-measurements.md)
- [Cycle and resource operations](cycle-operations.md)
- [Forms canister](forms-canister.md)
- [Candidate import](candidate-import.md)
- [Field client protocol](field-client-protocol.md)
- [Edge ingestion](edge-ingestion.md)
- [Evidence blob storage](evidence-blob-storage.md)
- [Provider sandbox](provider-sandbox.md)
- [Provider canister](provider-canister.md)
- [Provider boundary measurement](provider-boundary-measurement.md)
- [Chain operations](chain-operations.md)
- [Controller custody and recovery](controller-recovery.md)
