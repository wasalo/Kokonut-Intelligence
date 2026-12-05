# Phase 1 plan — identity and canonical domain foundation

**Status:** Decisions recorded 3 December 2026. Increments 1–4, 4c, 6a–6g,
7a-1, 7a-2, 7a-3, 7b and 7c implemented; increment 5 spike complete with a
**reject** decision; **increment 6 is qualified, not closed** (local sign-in is
now verified; mainnet and custom-domain origin behavior remain unverified); 8
is not started.

Phase 1's outcome is that a user can authenticate, receive a Kokonut identity and
create a governed organization/farm registry record. This document is the working
plan, not an acceptance record: it says what is left and, where Phase 1's exit
criteria are already true, whether they are true *for a reason*.

## Baseline this plan is built from

Verified in the repository at `54e3077b`, not read off the PRD:

| Piece | State |
|---|---|
| Crates | `kokonut-identity`, `kokonut-policy`, `kokonut-storage` |
| Canister methods | Nine: `whoami`, `create_my_profile`, `get_my_profile`, `create_organization`, `get_my_organization`, `get_my_membership`, `list_organization_audit`, `list_my_audit`, `storage_state` |
| Policy | One function (`may_read_organization`). Roles are free-form `role : text`; `capability` appears zero times |
| Domain | `Profile`, `Organization`, `Membership`. No `Location`, no `Farm` |
| Encryption | No crypto or vetKeys code |
| Linking and recovery | Absent |
| Frontend | `icp-client` has `auth.ts` and `actor.ts`; the control plane makes 26 `requestOperatorJson` calls, so the UI is still on the candidate Gateway rather than the canister |

## Decisions

Three questions were put to the owner and delegated back. Recorded here because a
delegated decision is still a decision, and the reasoning has to outlive it.

| Question | Decision | Reason |
|---|---|---|
| Boundary polygons in Phase 1? | **Point-only** records land in increment 4. Boundary validity, containment and area are gated on the increment 5 spike and land only if that spike measures parity against the reviewed PostGIS fixtures. | ADR-ICP-010 is *"Deferred pending crate and differential evaluation"* and requires proving a wasm-compatible geometry stack for validity, containment, area and coordinate edge cases. Geometry correctness and instruction budget are currently **unknown numbers**. Implementing predicates before measuring is how a parity claim becomes fiction. |
| Private profile payload now? | **No.** `Profile` stays `principal_id` + `created_at_ns` for Phase 1. | ADR-ICP-005 defers the vetKeys evaluation. A private payload before encryption exists would both violate the ADR and make the "no private profile payload is persisted unencrypted" criterion false rather than vacuously true. Absence is the control until the ADR is accepted. |
| Vacuously-met criteria? | **Recorded as vacuous with trigger conditions**, not counted as satisfied. | See below. |

## Exit criteria, with their real status

| Criterion | Status | Why |
|---|---|---|
| Multi-principal and multi-organization tests pass | **Open** | Cross-tenant denial is covered; the positive multi-principal, multi-tenant path is not. Increment 3. |
| Cross-tenant access is denied | **Met** | Six PocketIC canister tests plus policy unit tests |
| Stable data survives upgrade | **Met** | Fifteen PocketIC tests including upgrade, migration cursor and post-sweep writes |
| Account linking cannot be performed without proving both principals or approved recovery | **Vacuously met** | Linking does not exist, so it cannot be performed at all. Nothing is proven about a feature that is absent |
| Current geospatial fixtures pass | **Vacuous, and now deliberately so** | The increment 5 spike ([measurement](spikes/adr-icp-010-geometry-spike.md)) measured a wasm-compatible pure-Rust stack against reviewed PostGIS fixtures and **rejected** boundary geometry for Phase 1: validity is not expressible, and that blind spot yields area 16 against PostGIS's 8. There are no geometry fixtures to pass because there is no geometry — a state this spike chose, not one it inherited |
| No private profile payload is persisted unencrypted | **Vacuously met** | `Profile` carries no private payload. This is the correct state, but it is absence, not encryption |

Vacuously met is not a euphemism for met. Both of these would flip to false the
moment someone adds the feature without its control, and neither currently carries
anything that would catch that:

- Adding `create_account_link` without a proof-of-both-principals flow would break
  criterion 4 silently, because no test asserts the absence.
- Adding a `display_name` to `Profile` would break criterion 6 silently, for the
  same reason.

Increment 1 is therefore the tests that make those two absences deliberate and
observed, not incidental.

## Increments

One concern per pull request. Each names the criterion it moves, so a merge is
traceable to a claim.

| # | Increment | Moves | Depends on |
|---|---|---|---|
| **1** | Record the vacuous criteria and their trigger conditions, pinned by test | truth of the checklist | — |
| **2** | Typed `Capability` model; Candid `role : text` → `MembershipRole` variant; deny-by-default policy functions | "authorization and capability checks" | 1 |
| **3** | Multi-principal, multi-organization PocketIC acceptance suite | "multi-principal and multi-organization tests pass" | 2 |
| **4** | ✅ `Location` and `Farm` records, point-only validation (latitude/longitude range, slug shape, per-organization uniqueness), canister methods, `.did`, regenerated bindings | "organization, location and farm records" | 3 |
| **4c** | ✅ `add_member` — the non-owner *grant* path, with its own capability check and its own denial pair | the increment 3 scope limit | 4 |
| **5** | ✅ ADR-ICP-010 spike — [measurement and decision](spikes/adr-icp-010-geometry-spike.md). **Rejected** for Phase 1: the candidate stack measures well on area and containment but cannot express validity, and that blind spot produces a wrong area (16 against PostGIS's 8) and an agreement on an invalid shape that is indistinguishable from correctness. Instruction budget still unmeasured | "current geospatial fixtures pass" — stays vacuous, now deliberately | 4 |
| **6** | Internet Identity sign-in in the control plane: derivation origin from configuration, principal display, `whoami` and `get_my_profile` through the actor | "Internet Identity frontend flow", part of "basic authentication screens" | a deployed canister |
| **7** | Organization, location and farm administration screens on the canister | "administration screens" | 6 |
| **8** | Private profile payload — **only if** private fields are wanted; requires ADR-ICP-005 enforcement and the vetKeys decision | criterion 6, for a real reason | security decision, not scheduled |

Increments 2–4 are Rust and need no deployment. Increment 5 is a measurement with
a decision at the end, and may legitimately conclude that boundary geometry belongs
in Phase 2. Increments 6–7 need the local deployment path recorded in the
[deployment procedure](deployment-procedure.md).

## Sequencing rationale

Capabilities before records, because a registry record without a capability check is
a record with no owner. Records before screens, because a screen built against an
absent canister method teaches the UI to mock its own backend.

Increment 3 sits before the domain work on purpose: multi-tenancy is a property of
the authorization model, and it is cheaper to prove on three record types than on
five.

**Increment 3's scope limit, recorded rather than implied.** It proves two
principals and two organizations are independent across the organization,
membership and audit reads — including both denial directions, because the previous
suite asserted one. It does **not** prove the non-owner *grant* path: there is no
add-member method, so every membership in the PocketIC suite is the owner membership
created with the organization, and a member's access is covered only by
`kokonut-policy` unit tests. Criterion "multi-principal and multi-organization tests
pass" is therefore met for owner-only membership. Member grants need an add-member
method, which belongs with increment 4's records and its capability check.

## Increment 4: what landed, and what I promised that did not

Increment 4 landed point-only `Location` and `Farm` records with two new capabilities
(`ReadRegistry`, `ManageRegistry`), four canister methods, Candid types, regenerated
bindings and eight PocketIC tests. Thirteen service methods, twenty-seven PocketIC
tests.

**What did not land in that PR is the member grant, and this plan said it would.**
Increment 3's scope limit ends with *"Member grants need an add-member method, which
belongs with increment 4's records and its capability check."* Increment 4 added
records and a capability check and **no add-member method**, so every membership in
the PocketIC suite at that point was still the owner membership created with the
organization.

That was the second deferral of the same item, and the first one had stated the
condition under which it would not recur. It is recorded here because the honest
record of a slipped commitment is worth more than a plan that reads as if it was
followed.

**It is now closed by increment 4c**, and the deferral is recorded rather than
erased. 4c added what the deferral was waiting for and what it named:

- `MembershipRole::Member`, because with `Owner` as the only variant `add_member`
  could grant nothing except ownership — a grant path whose only grant is escalation
  is not evidence that granting is safe.
- `Capability::ManageMembers`, owner-only and separate from `ManageRegistry`: a role
  that can edit records is not thereby a role that can decide who else may read them.
- `add_member`, which refuses `Owner` with the reason. `organization.owner` is the
  single field that makes an owner, so a granted owner membership would be a second
  record disagreeing with it — and the disagreement would resolve in favour of the
  grant.
- Seven PocketIC tests, every denial paired with a positive in the same test.

**The criterion that stays qualified is a different one.** "Multi-principal and
multi-organization tests pass" is now met for owner *and* non-owner memberships.
What remains open is revocation, invitations, ownership transfer, account linking
and recovery — named, not implied, and each is its own authorization decision.

## Increment 6: measured to the last hop I could take

Seven links, each found by running something rather than reading it:

| Link | Finding | Fixed |
|---|---|---|
| 6a | derivation origin was not configuration at all | `resolveIcpAuthOptions` refuses to infer |
| 6c | module invented `identity.ic0.app`; the SDK ships `https://id.ai/authorize` | default removed, not corrected |
| 6c | the origin-only parser rejected the real provider, which has a `/authorize` path | a provider URL is a URL, not an origin |
| 6d | `HttpAgent` defaults to `https://icp-api.io`; a local canister answers 404 there | `VITE_KOKONUT_HOST` |
| 6e | local calls raise `TrustError` without a fetched root key | `shouldFetchRootKey`, loopback only |
| 6f | a PR claimed the panel rendered its host; it did not | rendered, verified by accessibility snapshot |
| 6g | the 404 was **Vite's** — `Keep-Alive: timeout=5`, origin echo, empty body | `/api/v2` proxied |

**The criterion "Internet Identity frontend flow" is not met, and this is why:** it needs
a running Internet Identity to sign in at, and the local replica cannot host one through
`icp` 1.9.0 — `deploy`'s recipes are plugin-based for our own source and refuse a
released wasm. `dfx` was installed to deploy II's backend, which works
(`stats` → record). II's **frontend** is a separate asset canister that takes typed
install arguments; installing it with `(null)` traps (`IC0503`), and I do not have its
`.did`. So there is no sign-in page, and no passkey ceremony has been completed here.

What is verified: the canister answers `whoami` and `get_my_profile`; the panel renders
the host it calls; a closed II channel surfaces as an error rather than a hang (the real
SDK's `Channel was closed before a response was received`, not a fake's message).

**What would close it:** II's frontend `.did` and its install arguments, or a mainnet
core deployment. Neither is implied by the seven fixes above, and none of them should be
described as if the ceremony had run.

## Increment 7a-1: caller-scoped list reads

Increment 7 is split so the authorization boundary lands before the screen. 7a-1
adds `list_my_organizations`, `list_my_locations` and `list_my_farms`; the
`LocationSetupPage` data-layer rewrite (7a-2) and local-replica/browser
verification (7a-3) are not part of it.

All three are update calls because the results are organization-private
(ADR-ICP-009), and all three derive visibility from the caller rather than from a
client-supplied principal:

- `list_my_organizations` walks the shared organization map under
  `ORGANIZATION_SCAN_BUDGET` and keeps only records the caller owns or belongs to.
  Its cursor is the last organization *examined*, so a caller whose organizations
  are sparse can resume a page that contains fewer than `limit` entries.
- `list_my_locations` and `list_my_farms` authorize with the same
  `may_read_registry` rule as the single-record reads and scan only the
  organization's key prefix. A foreign organization and a missing one both return
  `NotFound`, so neither list is an existence oracle.
- Pages are bounded (default 25, maximum 100) and carry an opaque continuation
  cursor. Every denial is paired with a positive read in the same test, and
  cross-tenant isolation is asserted in both directions.

## Increment 7a-2: the location setup screen on the canister

7a-2 landed as four PRs: a shared ICP session/actor provider, an atomic
location-and-farm setup write, a typed registry data layer, and the
`LocationSetupPage` rewrite. The screen reads `list_my_organizations`,
`list_my_locations` and `list_my_farms`, creates a location and its first farm
through `create_my_location_with_farm`, and adds a farm to an existing location
through `create_my_farm`.

The atomic write exists because the Gateway flow it replaces promised one
transaction. Two independent updates could leave a location without its farm;
the canister method validates everything before the first write and writes both
records, their slug indexes, the idempotency receipt and both audit events in
one update.

**This is a Phase 1 screen, not a feature-parity port.** Boundaries, farm
type/area/description, owner-decision references and starter scopes are not in
the ICP record, so the page says so rather than silently discarding them. The
full Gateway workflow remains at `/operator/`. The page also drops the
Gateway's UUID/`org_key` and active-farm-count assumptions: canister ids are
`org-…`/`loc-…`/`farm-…`, and farm counts are totals derived from
`list_my_farms`, never labelled active or verified.

## Increment 7a-3: local replica and browser verification

The local replica path is now exercised end to end. The SPA fallback was the
first defect the browser found: the certified asset canister answered its
default 404 for `/session` and every other client-side route, so the sign-in
link never loaded the app. `apps/frontend/apps/control-plane/public/_redirects`
now serves `/index.html` with a 200 for unmatched paths, with an `/assets/*` 404
rule first so a stale bundle URL is not answered with HTML.

The second defect was trust: AuthClient verified the local delegation against
the mainnet root key. `resolveIcpAuthAgentOptions` now gives AuthClient the same
host and loopback-only root-key policy the actor already had.

Verified in the browser against the local replica:

- local Internet Identity sign-in and session restore after reload;
- the organization list from `list_my_organizations`;
- an atomic location + first farm created through the screen;
- the existing-location list, including total farm counts from
  `list_my_farms`;
- a second farm added to that existing location through `create_my_farm`.

The local Internet Identity frontend also needed the correct init arguments:
`backend_origin` is the **backend** canister origin, `dev_csp = true` allows the
local HTTP replica, and the auth client's `identityProvider.canisterId` is the
backend canister, not the frontend canister. The deployment procedure records
the working configuration. Mainnet and custom-domain behavior remain
unverified.

## Increment 7b: organization and membership administration

7b adds the organization half of the administration surface. The backend adds
`list_organization_members` and `revoke_membership`, both owner-only through the
existing `ManageMembers` capability. The list scans only the organization's
membership key prefix and pages by principal. Revocation is idempotent, audited
as `member_revoked`, and refuses the recorded owner: `organization.owner` is the
authority, so removing that membership row would not remove ownership and would
only make the UI lie.

The screen creates and lists organizations, shows the caller's role, lists
members, grants the `Member` role, and revokes it. It uses the same shared
session/actor and typed data-layer pattern as Location Setup, with per-attempt
idempotency keys for create, grant and revoke.

**A pre-existing contract bug surfaced here.** Rust encodes `MembershipRole` as
`Owner`/`Member`, while the hand-maintained `.did` declared lowercase
`owner`/`member`. The generated TypeScript bindings therefore rejected every
membership read. The `.did` now matches the wire format, and the browser pass
verified role decoding, organization creation, member grant and revocation.

Verified in the browser against the local replica:

- the organization list and the caller's owner role;
- creating an organization;
- granting a membership to another principal;
- revoking that membership and seeing the directory return to owner-only.

## Increment 7c: farm registry administration

7c completes the registry half of the administration surface. The page lists
organizations, locations and farms, with total farm counts derived from
`list_my_farms` rather than any claim of active or verified counts. It creates a
location through `create_my_location`, adds a farm to the selected location
through `create_my_farm`, and reuses the existing per-attempt idempotency-key
handling for both writes.

The screen also shows the detail that distinguishes the setup flow from the
registry: a location can exist without a farm. The atomic
`create_my_location_with_farm` setup method remains for the setup flow, while
`create_my_location` and `create_my_farm` serve the registry directly.

Verified in the browser against the local replica:

- an existing location with its farms listed and total count shown;
- a new location created and selected;
- a farm added to that new location, with the farm listed under it.

## Increment 8: gated by ADR-ICP-005's own text, not by scheduling

ADR-ICP-005 is **Deferred** on vetKeys and states the gate itself:

> The pilot cannot ingest confidential evidence until key recovery, rotation,
> revocation, and independent cryptographic review are accepted.

Four prerequisites, none of them implemented: key recovery, rotation, revocation, and
independent cryptographic review. "No decryption-key release path is implemented in this
tranche" is the same sentence from the other side.

So the criterion **"no private profile payload is persisted unencrypted" is vacuously met,
and absence is the control.** `Profile` carries `principal` and `created_at`, no name, no
email, no attributes. Adding a `display_name` would flip that criterion from vacuously-true
to **false** in one line, with nothing to catch it — which is why increment 1 pinned the
absence with a test rather than trusting the type to stay small.

**Increment 8 does not start until the four prerequisites are accepted.** It is not waiting
on effort, and it is not waiting on the pilot.

## A note on `git add -A` in a docs PR

A 5 MB released Internet Identity binary landed on `develop` inside commit `8d581e0b`
whose subject is `docs(icp): record increment 6 as qualified`. It was staged by an
unqualified `git add -A` and reviewed as "docs".

**A PR that says "docs" does not mean the diff is prose.** Stage by path when the change
is documentation, or check `git status` before `git add -A` — the one time it mattered,
nothing had.

## Correction: there is no live system to protect

An earlier version of this plan treated the candidate Gateway as a live system and
proposed gating increment 7 behind a flag to avoid disturbing production routes.
The owner has since clarified that **the candidate was in development and was never
production ready**, so there is no deployed system whose behaviour has to stay
byte-identical.

The flag is therefore a preference, not a constraint: a reversible switch is still
useful while the control plane moves between two backends. But no increment in this
plan is blocked on protecting a live system, and none should be delayed on that
ground.

## What Phase 1 will not claim

- No boundary geometry unless increment 5 measures parity. Point-only locations are
  not farm boundaries and must not be described as such.
- No encryption and no private profile payload.
- No account linking or recovery, and therefore no claim that linking is safe.
- No mainnet deployment: the deployment procedure records that path as unverified.
