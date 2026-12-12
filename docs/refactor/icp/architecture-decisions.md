# ICP architecture decisions

These decisions implement ICP-00 from the
[ICP-native architecture PRD](../icp-native-architecture-and-implementation-prd.md).
They are scoped to the initial foundation. They preserve the current Kernel
candidate and do not constitute production deployment approval.

## ADR-ICP-001 — Initial canister topology

**Status:** Accepted for the initial foundation
**Decision:** Start with `kokonut_frontend` and one modular `kokonut_core`
canister. Identity, policy, registry, operations, evidence metadata, metrics,
governance, agents, and workflows remain separate Rust modules with explicit
stable-memory ownership.
**Alternatives:** One canister per domain or tenant; deploy frontend and
backend together as one canister.
**Reason and consequences:** Two canisters minimize controller, cross-canister
call, and upgrade complexity while preserving a frontend release boundary.
Split only when benchmarks or isolation requirements demonstrate a need.

## ADR-ICP-002 — Internet Identity derivation origin

**Status:** Accepted for the prototype; deployment validation required before
onboarding
**Decision:** Use the deployed `kokonut_frontend` canister's stable
`https://<canister-id>.icp.net` origin as the canonical principal derivation
origin. Custom domains may derive from it only after the frontend canister
serves the exact alternative-origin list and CORS response required by II.
**Alternatives:** Derive directly from `hub.kokonut.network`, or use a new
dedicated identity subdomain.
**Reason and consequences:** The canister origin is controlled by the
deployment identity and is less likely to change than a custom domain.
Changing it after onboarding would create different principals and require an
account-linking/recovery process. ZITADEL subjects and II principals remain
separate identities until an explicitly authorized linking workflow exists.

## ADR-ICP-003 — Stable-memory serialization

**Status:** Accepted for the foundation
**Decision:** Use `ic-stable-structures` with a centrally allocated memory-ID
registry. Persist records as CBOR version envelopes; store the schema version
with each value and reject unknown versions rather than guessing. Use bounded
record migrations with durable progress markers when layouts change.
**Alternatives:** Serialize all heap state in upgrade hooks; use Candid as the
stable storage format; allocate unrelated memory IDs from individual modules.

**Reason and consequences:** Stable structures avoid dataset-sized upgrade
hooks. CBOR keeps storage representation separate from the public Candid
contract. Memory IDs and serialization envelopes become durable interfaces
and require CI checks and upgrade fixtures.

**Implementation status (record version 2):** the contract now lives in the
`kokonut-storage` crate, which has no `ic-cdk` dependency so the rules are unit
tested without a replica:

- `RecordEnvelope { version, payload }` in CBOR; `CURRENT_RECORD_VERSION` and
  `FIRST_SUPPORTED_VERSION` are the only places a version number is written.
- Reads are strict. `decode_current` rejects any other version with
  `UnsupportedVersion(version)`; nothing is reinterpreted and nothing migrates
  on read.
- Migrations are an ordered `RecordMigration` chain. `migrate_record` walks it
  one version at a time, returns `Ok(None)` when a record is already current,
  and reports `MissingMigrationStep` rather than skipping a gap.
- `MigrationProgress.through_sequence` is an `Option`. A bare zero cursor would
  be indistinguishable from "record zero was migrated" and would silently skip
  the first record; this was caught by a sweep test.
- `run_bounded_migration` migrates at most a batch, stores each record before
  advancing the cursor, and returns `complete: false` on a full batch so the
  caller knows more work is pending. A failing record stops the sweep without
  advancing the cursor past it.
- The canister stores the cursor in its own memory region (ID 7) and the
  migration target in ID 8, encoded as `sequence + 1` so zero means "no sweep
  has run". `post_upgrade` runs one bounded sweep of 200 audit records and logs
  the outcome; a failed sweep leaves the cursor at the last good record.

**Record version history:** version 1 stored an audit event with a free-form
`subject_id`. Version 2 replaced it with `AuditSubject { kind, id }` so a reader
can tell an organization identifier from a principal without a lookup. The
version 1 layout is kept as `kokonut_identity::legacy::AuditEventV1` solely for
the migration; the step classifies an action deterministically and falls back
to `AuditSubjectKind::Other` rather than guessing a subject kind.

**Open:** a full upgrade that starts from a genuinely older installed Wasm is
not exercised, because no pre-migration build is published. The migration is
proven by stored version 1 fixtures going through the canister's real sweep, and
by the cursor surviving a module replacement.

## ADR-ICP-004 — Domain aggregate boundaries

**Status:** Accepted for the first foundation slice
**Decision:** A profile, organization record, owner membership, idempotency
receipt, and audit event created by one update are committed in one canister
message. Parent/child invariants are enforced in the Rust domain layer.
Cross-canister or external work becomes a durable workflow, never a presumed
distributed transaction.
**Alternatives:** Split organization, identity, audit, and membership state
across canisters immediately; use a frontend or edge service as a transaction
coordinator.
**Reason and consequences:** The initial owner-membership transition needs one
atomic boundary. Future splits require explicit intent, idempotency,
reconciliation, and compensation design. Phase 7 PR5 measured the current
boundaries in
[canister boundary measurements](canister-boundary-measurements.md):
**keep the modular monolith**; prepare evidence/chain/analytics extraction
only when measured need + owner acceptance justify it.

**Owner-approved boundary update (2026-12-11):** a Forms delegation prototype
measured **4105.7 KiB**, exceeding the fixed **4096 KiB** core budget. The owner
approved extracting the ops surface into `kokonut_ops` (core **4062.4 KiB**,
ops **573.8 KiB**) and a `kokonut_forms` canister for the Forms domain. Core
remains the canonical identity/membership authority through
`configure_forms_canister` + `forms_authorize` (stable ID **58**), with the
Forms canister as the only caller allowed to request a principal's role for a
validated organization/location. Forms writes only in the authorization
callback and must re-check after asynchronous boundaries rather than treating
a role as a permanent grant. The Forms registry manifest artifact is
**878.2 KiB**. Core stable ID **57** is reserved and must not be reused. Each
canister keeps independent stable IDs, artifact budgets, upgrade evidence, and
owner-gated deployment.

## ADR-ICP-005 — Private data, encryption, and vetKeys

**Status:** Accepted for the initial data policy; vetKeys prototype,
controller-governed key policy and controller-attested recovery implemented
with acceptance open
**Decision:** Do not store personal, confidential, or private evidence payloads
in plaintext in replicated canister memory. The initial profile stores only a
principal-derived ID and timestamps, not names, email, or private attributes.
New private payloads require a reviewed client-side authenticated-encryption
design. Evaluate vetKeys for controlled key delivery before private pilot data
is stored.
**Evaluation:** The prototype and its evidence are recorded in
[vetKeys feasibility and encrypted-evidence evaluation](vetkeys-evaluation.md).
Phase 7 threat model + independent cryptographic review brief:
[vetKeys + encrypted-evidence threat model](phase-7-vetkeys-threat-model.md).
It uses per-payload vetKeys, transport-encrypted delivery, client-side
AES-256-GCM, associated-data binding and authorized key-release methods. A
controller-only policy can select `key_1` for production mode and bound cycle
spend; a separate controller-attested recovery policy can grant read/key access
or transfer ownership. Independent cryptographic review, production
key/cycles approval, controller custody, the off-chain recovery procedure and
owner approval remain open gates; this ADR does not authorize confidential
pilot data.
**Alternatives:** Treat application authorization as confidentiality; store
plaintext and rely on protected methods; adopt vetKeys as an assumed complete
privacy solution.
**Reason and consequences:** Canister state is replicated and must not be
treated as confidential. Key release is implemented only through authorized
paths; recovery access is explicit, scoped and audited rather than an implicit
backdoor. The pilot cannot ingest confidential evidence until key recovery,
rotation, revocation, and independent cryptographic review are accepted.

## ADR-ICP-006 — Evidence blob storage

**Status:** Accepted for the initial slice; Phase 2 media decision recorded
**Decision:** Store small structured records and evidence metadata/digests in
ICP. Keep large binary evidence behind an `EvidenceBlobStore` interface and
defer selection of an external provider until size, privacy, consent, and
retention benchmarks are available. Phase 2 explicitly implements no binary
media capture: the offline queue and observation records hold metadata and
text only, not base64 blobs or object-store credentials. A future media
implementation must encrypt before upload, bind the ciphertext digest to the
observation, and keep provider-specific URLs and credentials behind the
interface. Phase 7 PR2 adds the pure
[evidence blob storage adapter](evidence-blob-storage.md) + retention/legal
holds/provider allowlist; no live provider is implemented.
**Alternatives:** Put every blob in stable memory; select R2 as a permanent
domain dependency; store evidence by arbitrary URL alone.
**Reason and consequences:** The domain remains provider-independent. This
tranche persists no binary evidence or external object credentials. Deferring
media avoids silently turning IndexedDB or stable memory into an unreviewed
blob store, and the digest boundary can be reused once a provider is selected.

## ADR-ICP-007 — EVM RPC and Chain Fusion

**Status:** Deferred to ICP-11 / Phase 4
**Decision:** Preserve Celo/EAS and Gnosis contract semantics as external
integrations. Do not submit chain transactions from the identity foundation.
Prototype custom Celo/Gnosis RPC, signing, finality, and reconciliation only
after a verified eligible claim and authority policy exist.
**Alternatives:** Treat ICP as replacing the EVM protocols; write directly to a
chain during initial data creation; assume built-in network presets suffice.

**Reason and consequences:** ICP is the application authority, while the EVM
systems remain independent. No attestation is emitted by this tranche.

## ADR-ICP-008 — Cycles and controller governance

**Status:** Accepted for development; source policy implemented, production
approval open
**Decision:** Keep local, development, staging, and production canister IDs
separate. Do not deploy production canisters or set production controllers in
ICP-00 through ICP-06. Before production, document controller custody,
multisig/recovery authority, cycles reserve, low-water alarms, and top-up
authorization. The source now has controller-only vetKD key/cycle
configuration and controller-attested organization recovery, but these do not
choose production controllers or approve production custody.
**Alternatives:** Reuse one canister ID across environments; automate top-ups
without an approved budget; use a token as a prerequisite for controller
governance.
**Reason and consequences:** The current work can compile without creating a
live control plane or operating-cost commitment. Production key selection,
cycle funding, controller custody and the off-chain recovery procedure remain
explicit external gates.

## ADR-ICP-008b — Audit read authorization

**Status:** Accepted for the identity foundation
**Decision:** Audit history is organization-private. It is served by two update
calls, `list_organization_audit(organization_id, after, limit)` and
`list_my_audit(after, limit)`, never by a query. Authorization uses the same
recorded membership check as every other organization read, and an
unauthorized caller receives `NotFound` so organization existence is not
disclosed. A page is bounded by a maximum page size of 100 and a hard scan
budget of 512 stored records; the cursor advances by the last record
*examined*, not the last record returned, so a page with few matches still
makes progress. Scope is derived from the record's subject, not from the
caller's claims: an organization page contains only events whose subject is
that organization, and the self audit contains only events the caller produced
or events about the caller's own profile.
**Alternatives:** Serve audit from a query for latency; paginate by matched
records only; authorize from an optional `organization_id` argument without a
membership lookup; expose a global audit feed.
**Reason and consequences:** Query responses can be observed or replayed outside
the UI that requested them, so private history uses authenticated update calls
until a certified-data design exists. Cursor semantics keep sparse filters from
stalling or silently skipping records. There is no per-subject index yet, so
each page does bounded linear work; adding an index is a performance change
that does not alter this contract.

## ADR-ICP-009 — Certified public data

**Status:** Accepted for initial API boundaries; projection inventory open
**Decision:** Separate public projections from source records. Only allowlisted
public projections may be served by query methods; authenticated or
organization-private reads use update methods until a reviewed certified-data
design is implemented. Public claims of verification require certified asset
or query proofs that the client actually checks.
**Alternatives:** Expose source records in ordinary queries; assume query
caller identity makes data confidential; publish all state to improve
transparency.
**Reason and consequences:** Query responses can be observed or replayed
outside their intended UI. The initial interface exposes only `whoami` as a
query and does not expose organization records through public queries.

## ADR-ICP-010 — Geospatial implementation

**Status:** Deferred pending crate and differential evaluation
**Decision:** Preserve the established semantics: location point, optional
location-area polygon, farm parcel polygon, and plot geometry are distinct.
No geometry predicate is added to the identity foundation. Before registry
geometry is implemented, select a deterministic wasm-compatible Rust
geometry stack and prove it against reviewed PostGIS fixtures for validity,
containment, area, and coordinate edge cases.
**Alternatives:** Port SQL migrations mechanically; infer city containment
from a location polygon; adopt an unmeasured geometry crate.
**Reason and consequences:** Geometry correctness and instruction budgets need
measured parity. Farm membership remains relational/authorized, not a
containment assumption.

## ADR-ICP-011 — Durable workflow delivery

**Status:** Accepted as the later orchestration direction; not implemented in
ICP-00 through ICP-06
**Decision:** Store workflow intents, leases, idempotency keys, attempts,
outcomes, and dead letters durably in stable memory. Timers only trigger work;
persisted workflow state is authoritative.
**Alternatives:** In-memory timers, exactly-once assumptions, or permanent
Redis/Prefect dependence.
**Reason and consequences:** Upgrade must reconstruct timers and reconcile
external effects. Identity and organization creation use bounded idempotency
without adding the broader outbox yet.

## ADR-ICP-012 — Frontend and client migration

**Status:** Accepted for the foundation
**Decision:** Keep the existing React/Vite Control Plane and add a typed
`@kokonut/icp-client` workspace package. Do not replace the candidate's OIDC
operator client or existing `/ops`, `/field`, and `/governance` routes in this
tranche. Delphi and offline Field Collector remain separate clients, sharing
the canonical Candid/domain contract when migrated.
**Alternatives:** Rewrite the Control Plane; make ICP the immediate production
backend for existing routes; collapse all client protocols into one app
without validating offline flows.
**Reason and consequences:** This starts II/Candid integration without
changing deployed candidate behavior or discarding client-specific consent
and offline requirements.

