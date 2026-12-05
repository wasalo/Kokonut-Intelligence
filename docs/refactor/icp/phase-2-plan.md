# Phase 2 plan — Adelphi field observation and evidence lifecycle

**Status:** First vertical slice implemented 5 December 2026. Phase 2 is not
accepted: offline field collection, private media, metrics, publication and
on-chain attestation remain out of scope.

## Decisions

The owner approved three boundaries before implementation:

| Question | Decision |
|---|---|
| Review authority | A new `ReviewEvidence` capability granted to both `Owner` and `Member`; creating and submitting remain on `ManageRegistry`. |
| Public lifecycle gate | `Verified` + explicit `public_consent` + non-empty `public_summary`. No `Published` state in this slice. |
| Public UI | Include a public projection card on the observation screen, not only the owner-facing review view. |

A fourth rule follows from independent review: the creator cannot verify or
reject its own observation. A granted member can review an owner-created
observation, which proves separation of duties without inventing a second
owner role.

## First vertical slice

One observation can be created, submitted, reviewed, read privately and
projected publicly, with its evidence digest intact:

1. `create_observation` creates a `Draft` with organization, location, farm,
   source, capture time, consent and optional public summary.
2. `submit_observation` moves `Draft` to `Submitted`.
3. `verify_observation` or `reject_observation` moves `Submitted` to `Verified`
   or `Rejected`. The reviewer must be a different principal and must supply a
   non-empty reason.
4. `get_my_observation` and `list_my_observations` are caller-scoped update
   reads. `get_public_observation` is an anonymous query returning a separate
   allowlisted type.
5. `observationData.ts` owns Candid calls and maps them to UI-ready records
   with nullable lifecycle fields, `bigint` timestamps and a lowercase
   lifecycle-state union. Components do not handle Candid option tuples or
   result variants.
6. `/ops/observations` creates and submits drafts, lists lifecycle detail,
   shows independent review controls, and displays the public projection.

## Evidence integrity, idempotency and audit

- The canister computes SHA-256 over scope, source, capture time, consent and
  public summary. Private reads recompute the digest and reject altered
  evidence. The public projection never includes the private source.
- Create receipts contain the complete request digest. Lifecycle receipts
  contain organization, observation and review reason. Exact replays return
  the stored record; changed payloads and retargeted keys are conflicts.
- Authorization is checked before a receipt replay. Revoking a reviewer blocks
  an old verification key from restoring access.
- Each transition, receipt and audit event is written in one update-message
  write set. Observation maps use appended stable-memory IDs.
- Organization audit includes `observation_created`,
  `observation_submitted`, `observation_verified` and
  `observation_rejected`. Subject IDs are scoped as
  `{organization_id}/{observation_id}`.
- Public reads return `NotFound` for draft, submitted, rejected, non-consented
  or summary-less records, so the projection does not disclose private state.

## Acceptance evidence

Repository evidence at this slice:

- 27 service methods.
- 57 PocketIC tests, including the eight observation tests for lifecycle,
  independent review, cross-tenant isolation in both directions with positive
  controls, replay/conflict, public gates, cursor paging, upgrade persistence,
  revocation replay and validation.
- 77 frontend Vitest tests, including ten observation data-layer tests.
- Typecheck, `oxlint`, production build, `cargo clippy -D warnings`, Candid
  contract checks and 57 Python ICP contract tests.

Local-replica evidence on 5 December 2026:

- Browser owner flow: created a consented draft with location, farm, source,
  capture time and public summary; submitted it; saw the awaiting-reviewer
  state and the not-public projection explanation.
- A second local principal held the `Member` role and verified the submitted
  observation directly against the replica with
  `Confirmed in the field log`.
- The browser showed the verified lifecycle and public projection with the
  summary, digest and organization/location/farm IDs.
- An anonymous agent read `get_public_observation` and received the same
  allowlisted projection; the response contained no private source, creator or
  reviewer fields.

**Boundary of the browser evidence.** The independent reviewer was driven by a
second local principal, not a second Internet Identity browser session. Local
II passkey creation requires a user authenticator, so the reviewer-control
predicate is covered by Vitest and the review authorization by PocketIC.
Verifying the member UI end to end with a second local II profile remains an
open verification task; it is not silently counted as browser acceptance.

## Explicitly not claimed

- Full Field Collector offline protocol, local queues, sync, device identity or
  binary media capture.
- Encrypted payloads or vetKeys. ADR-ICP-005's requirements still gate them.
- `Published`, EAS, Celo, Chain Fusion, attestation or metric computation.
- Invitations, ownership transfer, account linking/recovery, or geometry.
- Production/mainnet deployment, custom-domain origins, or Adelphi acceptance.
