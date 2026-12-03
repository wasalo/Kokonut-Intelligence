# Kokonut Intelligence — ICP-Native Architecture & Implementation PRD

- **Status:** Accepted as the target architecture (2 December 2026); Phase 0 closed (3 December 2026)
- **Date:** 1 December 2026
- **Repository:** [wasalo/Kokonut-Intelligence](https://github.com/wasalo/Kokonut-Intelligence)
- **Target branch:** chore/finalize-kokonut-intelligence-refactor
- **Baseline commit inspected:** 70414d4c2d0bf907844f85f4ddf11948f1faa74c
- **Product:** Kokonut Network
- **Primary backend language:** Rust
- **Application network:** Internet Computer Protocol (ICP)
- **Frontend:** Existing React / TypeScript Control Plane, adapted to ICP
- **Identity:** Internet Identity
- **Document role:** Authoritative architecture, scope, and implementation roadmap for the ICP-native Kokonut Intelligence. It supersedes the prior PostgreSQL/Coolify Kernel architecture and candidate-finish-line as the target for future development. It does not rewrite historical evidence or certify, migrate, or retire an existing deployment.

---

## 1. Executive summary

Kokonut Intelligence will become an **ICP-native decentralized application and operating system for regenerative ecosystems**, with Rust powering its authoritative backend, domain logic, persistent state transitions, workflows and intelligence services.

The goal is not to deploy the current Docker-based Kernel on a different hosting provider. The goal is to build the long-term application architecture directly for ICP, using the existing repository as the source of domain knowledge, business rules, schemas, workflows, security requirements, test cases and operating experience.

ICP will become the authoritative application and coordination network for:

- Identity, organizations, memberships and permissions.
- Farm, location, plot and asset registries.
- Farm operations and field data.
- Ecological, financial and regenerative metrics.
- Evidence, provenance, review and publication workflows.
- Governance, decisions and audit history.
- Agent identities, capabilities, tasks and supervised actions.
- Application APIs, frontend delivery and scheduled execution.
- Cross-chain verification and coordination.

The existing React Control Plane is retained as the primary user experience and adapted to call ICP canisters through generated TypeScript bindings and Candid interfaces. Internet Identity replaces the proposed long-term ZITADEL/OIDC dependency. Rust becomes the core application and intelligence language. This direction supersedes the earlier PostgreSQL/Coolify Kernel target; candidate implementation and evidence remain historical/current-state records during migration, not the architecture roadmap.

The system is **on-chain-first, not indiscriminately on-chain**. Authoritative application state and business logic live in ICP canisters. Private information is encrypted before it enters replicated storage. Large binary evidence, raw satellite imagery, continuous sensor streams and specialized compute may use narrowly scoped external adapters where storing or executing everything in canisters is technically or economically unsuitable. The application must preserve cryptographic provenance for any such external input.

The first release will prove the architecture through one complete Adelphi workflow:

1. Authenticate a person with Internet Identity.
2. Resolve their Kokonut profile, organization membership and permissions.
3. Register Adelphi and its farm assets.
4. Capture and submit a field observation.
5. Calculate a versioned regenerative metric in Rust.
6. Route the result through human verification.
7. Create an evidence commitment and append-only audit record.
8. Anchor the approved claim to EAS on Celo through ICP Chain Fusion.
9. Display the record, provenance and verification status in the ICP-hosted Control Plane.

There will be no permanent PostgreSQL-to-ICP dual-write architecture. There will be no requirement to retain Directus, FastAPI, Coolify, ZITADEL, ClickHouse, Redis or Prefect in the new runtime. Existing candidate services remain available as a reference and temporary fallback while the ICP implementation is developed and accepted; no production service or data is retired by this PRD alone.

## 2. Product vision

### 2.1 Vision statement

**Kokonut Intelligence is a sovereign, verifiable intelligence and operating system for regenerative ecosystems, powered by Rust and running natively on the Internet Computer.**

It brings operational data, ecological intelligence, financial performance, evidence, governance and AI-assisted coordination into one coherent application network.

### 2.2 Product principles

1. **The canonical model is the product.** Domain semantics, metric definitions, evidence requirements, authorization rules and API contracts must not be coupled to one persistence library or frontend.
2. **ICP is the authoritative application network.** Canisters own canonical application state and execute authoritative business transitions.
3. **Rust is the backend foundation.** Domain logic should be pure and independently testable before it is adapted to canister execution.
4. **Humans and agents use the same governed objects.** Different interfaces must not create separate permission or audit systems.
5. **Evidence precedes claims.** A calculated or AI-generated result is not verified merely because it exists on-chain.
6. **Human approval remains explicit.** Agents may collect, calculate, analyze, draft and submit; they cannot silently verify, publish, attest, approve governance outcomes or spend funds.
7. **Privacy is designed before persistence.** Canister data is replicated and must not be assumed confidential. Private payloads are encrypted client-side or otherwise protected before storage.
8. **External inputs are attributable.** Every imported observation records source, time, method, version, integrity checks and relevant signer or provider identity.
9. **Upgrade safety is a product requirement.** Stable-memory schemas, upgrade authorization, data migration and recovery are designed from the first canister.
10. **Avoid premature distribution.** Start with a small number of canisters and strong Rust module boundaries. Split canisters only for a defensible security, scaling, ownership or resource reason.
11. **Open source and reproducibility matter.** Source, tests, deployment manifests, interface definitions and release provenance remain in GitHub.
12. **Interoperability is intentional.** ICP is the application authority; EVM contracts and other networks remain independent systems connected through explicit adapters.

### 2.3 What “fully on-chain” means in this PRD

The phrase means that the application’s authoritative records, authorization decisions, business rules, workflows, metric definitions, agent permissions and governed state transitions are maintained and executed by ICP canisters.

It does **not** mean every byte generated in the physical world must be written to a blockchain. Raw imagery, large files, continuous device streams, secret credentials and computationally intensive workloads may remain outside canisters. Any external data used by the application must be bound to an ICP record through content hashes, source metadata, signed statements or other appropriate verification.

ICP canister state is replicated application state on the Internet Computer. It is not the same thing as publishing every application record to an EVM chain. Public EVM attestations are an interoperability and proof surface, not the primary database.

## 3. Current repository baseline

### 3.1 Branch and architecture baseline

This PRD is based on branch chore/finalize-kokonut-intelligence-refactor at commit 70414d4c2d0bf907844f85f4ddf11948f1faa74c, inspected on 1 December 2026.

The branch establishes a deliberately smaller Kernel around:

- PostgreSQL 16 with PostGIS as the current canonical store.
- FastAPI Gateway and Python domain services as the current native application layer.
- A React Control Plane served through Cloudflare Worker Static Assets.
- Durable scheduler, worker and outbox patterns.
- Optional Directus, ClickHouse, Metabase, Redis, Prefect, Mosquitto, gRPC and Caddy adapters.
- Internet-facing operator authentication currently implemented through an optional OIDC/ZITADEL path.
- EAS on Celo and Solidity/Gnosis components as external proof and coordination integrations.

The branch also has an existing candidate/Hub environment and historical implementation data. It is not accepted as a production system with live customers, but it must not be treated as an empty repository or as permission to discard candidate records.

### 3.2 Existing work to preserve

The ICP implementation must use the current branch as its domain reference. In particular, preserve and translate:

- The canonical data dictionary and domain vocabulary.
- Ordered PostgreSQL schema migrations as a source for existing constraints and semantics.
- Metric definitions, formula semantics, verification rules and reporting contracts.
- Tenant, organization and location authorization boundaries.
- Draft, submitted, verified, rejected, rework and published lifecycle semantics.
- Append-only audit history and explicit actor attribution.
- Request-key idempotency and durable event/outbox patterns.
- Agent identity, capability manifests, task records and prohibited actions.
- Field Collector offline capture, consent, device and media requirements.
- Geospatial semantics, including the distinction between a location representative point, an optional broader location area and a farm parcel boundary.
- Existing EAS schemas, contract interfaces, deployment artifacts and chain integration behavior.
- Python domain services and tests as reference implementations for Rust parity.

The existing candidate completion guide remains authoritative for the current Docker/Kernel candidate's acceptance gates. This PRD defines the intended future ICP architecture and does not retroactively change candidate status.

### 3.3 Greenfield implementation, careful data preservation

Because there is no production customer deployment or production user population, the ICP application can be designed directly for the target architecture without maintaining a permanent compatibility layer.

However, existing non-production candidate data, including owner-provided Adelphi setup and test records, must be preserved until explicitly classified. Before any migration or retirement operation:

- Identify the source environment and exact database.
- Take a verified encrypted backup where persistent records exist.
- Classify records as synthetic, test, owner-provided pilot or operational.
- Obtain approval for the data set to be imported.
- Generate a deterministic, checksummed import manifest.
- Record source identifiers and destination identifiers.
- Reconcile counts, key relationships, hashes and critical business invariants.
- Retain the original candidate and its backups until the ICP pilot is accepted.

No existing service, deployment, database volume, secret, DNS route or Cloudflare Worker is to be deleted or repointed as part of the initial ICP implementation.

## 4. Goals and non-goals

### 4.1 Goals

- Build a Rust-first, ICP-native application foundation.
- Use Internet Identity from the first authenticated application workflow.
- Make ICP canisters the authoritative store and execution environment for the new application.
- Reuse the existing React Control Plane and domain UX where feasible.
- Establish stable, versioned Candid interfaces and generated TypeScript clients.
- Implement upgrade-safe stable-memory persistence and data migrations.
- Recreate Kokonut's organization, farm, operations, evidence and governance invariants.
- Build an explicit privacy and encryption architecture, including a vetKeys evaluation.
- Replace suitable worker and scheduler behavior with durable canister workflows.
- Integrate Celo/EAS and Gnosis/EVM systems through ICP Chain Fusion where technically supported.
- Preserve human approval requirements and agent write boundaries.
- Establish reproducible builds, automated tests, deployment controls and cycles operations.
- Prove a complete Adelphi workflow before expanding the domain surface.

### 4.2 Non-goals for the first release

- Port every existing Python service before the first pilot.
- Recreate PostgreSQL or PostGIS as a generic SQL engine.
- Reimplement ClickHouse or Metabase in full.
- Run continuous MQTT/WebSocket connections inside canisters.
- Store all raw satellite imagery, video, raster data or high-volume sensor data in canister stable memory.
- Run unbounded machine-learning or geospatial workloads inside a single canister message.
- Create one canister per user, farmer, organization or farm.
- Move every existing Solidity contract to ICP or abandon Celo/Gnosis.
- Introduce a new token or token-based governance model as a prerequisite.
- Give AI agents autonomous verification, publication, governance approval or spending authority.
- Preserve ZITADEL as a long-term authentication requirement.
- Maintain synchronous dual-write between PostgreSQL and ICP.
- Declare the application production-ready solely because the frontend loads or canisters deploy successfully.

## 5. Users and authorization actors

| Actor | Core responsibilities | Restrictions |
|---|---|---|
| Individual member | Own profile, join organizations, access permitted resources | No access outside granted scope |
| Organization administrator | Manage organization profile, membership and delegated administration | Cannot bypass independent review or system-level controls |
| Farm operator | Capture farm activity, observations, inventory and operational records | Creates drafts/submissions only where authorized |
| Field worker | Capture assigned measurements and offline records | Limited to assigned locations and workflows |
| Reviewer/verifier | Review evidence and verify eligible records or metrics | Must be distinct from prohibited proposer/creator roles where policy requires |
| Publisher | Publish approved records and public projections | Cannot rewrite evidence or approval history |
| Governance steward | Manage roles, circles, proposals and governance processes | Actions bounded by recorded authority and conflict-of-interest rules |
| Auditor/partner | Read authorized reports, attestations and evidence projections | No implicit access to private source records |
| Agent | Execute explicitly granted machine capabilities | No autonomous verification, publication, attestation, approval or spending |
| Canister/service identity | Perform bounded internal and external integration operations | Only explicit canister and method permissions; all privileged actions attributed |

A principal is an authentication identifier, not a complete Kokonut person or permission model. Kokonut Identity must associate authenticated principals with application profiles, organizations and memberships without using email addresses or display names as authoritative identifiers.

## 6. Target architecture

### 6.1 Logical architecture

The application is organized into five logical layers:

1. **Experience layer:** React Control Plane, public ecosystem views, General Operations, Field Operations, Governance, Delphi participant experience and offline Field Collector.
2. **Identity and policy layer:** Internet Identity authentication, Kokonut profiles, organization membership, roles, scopes, consent and authorization.
3. **Domain kernel:** canonical registries, farm operations, intelligence, evidence, governance, finance, agents and workflows.
4. **Persistence and verification layer:** stable-memory structures, versioned records, audit logs, content commitments, certified public projections and chain adapters.
5. **Integration layer:** farm-edge capture, satellite/weather providers, encrypted object storage and specialized compute.

### 6.2 Initial canister topology

Start with the smallest topology that provides a clean production path:

| Canister | Initial responsibility | Separation rationale |
|---|---|---|
| kokonut_frontend | React static assets and application entry points | Frontend release and asset lifecycle |
| kokonut_core | Identity mapping, organizations, farms, operations, authorization, metrics, evidence metadata, governance and agent/workflow modules | One coherent domain transaction boundary for the initial implementation |

The backend canister is a **modular monolith**, not an unstructured monolith. Each domain is an independent Rust module/crate with explicit interfaces, stable-memory ownership and tests.

Introduce additional canisters only when measurements or security requirements justify them. Likely future candidates:

- kokonut_evidence: isolated encrypted evidence metadata and evidence service boundaries.
- kokonut_chain_gateway: EVM RPC, external attestation and transaction orchestration.
- kokonut_analytics: read-optimized analytical projections and certified public summaries.
- kokonut_agent_runtime: agent registration and task execution boundary, if execution isolation becomes valuable.

These are future boundaries, not mandatory Phase 1 deployments.

Do not adopt canister-per-user or canister-per-farm. Organization and farm tenancy are domain-level authorization boundaries, not reasons to create a new canister for every tenant.

### 6.3 Inter-canister transaction design

A single canister update can enforce its own local invariants atomically. An operation involving multiple canisters or external networks is not one distributed ACID transaction. Inter-canister calls cross asynchronous message boundaries; state can change between request and callback.

Therefore:

- Keep each critical aggregate transition within one canister update whenever practical.
- Treat cross-canister calls and external chain actions as durable workflows.
- Persist an intent before dispatch.
- Use stable request IDs and idempotency keys.
- Record attempts, callback results, terminal status and retry eligibility.
- Re-check authorization and relevant state after each asynchronous boundary.
- Never assume message ordering or exactly-once external effects.
- Use explicit compensation or human review when an operation cannot be safely retried.
- Keep external chain transactions in prepared, submitted, confirmed, failed, reorged or equivalent explicit states.

The design should provide effectively-once business outcomes through durable idempotency and reconciliation, not claim exactly-once delivery.

### 6.4 Canister API contract

- Candid is the public backend interface and versioned contract.
- Generated TypeScript bindings are used by the frontend.
- API methods are explicit query or update calls.
- Update methods enforce caller authentication, authorization and domain invariants.
- Public queries expose allowlisted projections only.
- Sensitive reads use authenticated update/call patterns or appropriately designed encrypted-data flows; never assume a query method is confidential.
- Paginated APIs use bounded page sizes and stable cursors.
- Large inputs and outputs are chunked or referenced by content hash; do not exceed message payload limits.
- Interface changes are checked for Candid compatibility in CI.
- Public interfaces use explicit versioning and deprecation rules.

### 6.5 Frontend architecture

Retain the existing React/Vite Control Plane as the primary experience:

- / — public Kokonut ecosystem overview.
- /ops/* — General Operations.
- /field/* — Field Operations.
- /governance/* — Governance.

Adapt the existing operator client into an ICP client package. The new package should own:

- Internet Identity sign-in and sign-out.
- Authenticated actor creation and refresh.
- Principal and Kokonut profile resolution.
- Typed calls to Candid interfaces.
- Standardized error mapping.
- Request cancellation and bounded pagination.
- Update-call idempotency/request-key handling.
- Authentication expiry and recovery UX.
- Certified public response verification where required.

Keep the Delphi participant experience and offline Field Collector as separate clients initially because their invitation, consent, device identity and offline synchronization requirements differ. They should use the same canonical domain APIs and authorization model once their integration is migrated.

The frontend should be served from an ICP frontend canister. A custom domain and its identity derivation configuration must be established before real users are onboarded.

## 7. Identity and access architecture

### 7.1 Identity provider

Use **Internet Identity (II)** as the native authentication mechanism from the first authenticated workflow.

Do not implement a long-term ZITADEL/OIDC dependency. Do not use email or a username as the primary key. Do not infer application permissions from authentication alone.

The frontend uses the current ICP authentication SDK to obtain a delegation and creates authenticated canister actors. Backend canisters derive the caller principal from the IC execution context; they never trust a principal, user ID, role or organization ID supplied only by the browser.

### 7.2 Origin and principal strategy

Internet Identity derives application principals in an origin-dependent way. A user may therefore have different principals for different application origins unless a shared derivation origin is deliberately configured.

Before onboarding any real user:

- Select one stable canonical derivation origin before creating real accounts.
- Prefer the ICP canister's own stable `https://<canister-id>.icp.net` origin as the derivation origin, following current ICP guidance to reduce the chance that a custom-domain change creates new principals.
- Treat `hub.kokonut.network` as a branded application origin if desired, and configure it and any sibling origins to derive from the chosen canonical origin using the supported shared-session mechanism.
- Verify the selected canister origin, custom-domain mapping, browser behavior and supported SDK configuration in a working prototype before account onboarding.
- Test login, logout, session renewal and actor behavior on all intended origins.
- Document the origin decision in an ADR.
- Treat a derivation-origin change as a breaking identity migration requiring an explicit account-linking and recovery plan.

The canonical origin must be pinned before initial public onboarding. See the [official shared sessions guidance](https://docs.internetcomputer.org/guides/authentication/shared-sessions/).

### 7.3 Kokonut Identity domain

Internet Identity answers who is calling at the protocol level. Kokonut Identity answers what that actor is allowed to do.

The domain model must include:

- Kokonut person/profile record.
- One or more linked authentication principals where account linking is explicitly approved.
- Organization memberships and membership status.
- Location/farm scope.
- Role and capability assignments.
- Delegation and expiration.
- Consent records and revocation state.
- Administrative and reviewer attribution.
- Account recovery and principal replacement history.
- Security-sensitive account-linking event history.

Do not merge two principals into one person automatically. Account linking must require proof of control of both principals or an explicitly reviewed recovery procedure.

### 7.4 Authorization model

Use deny-by-default authorization.

Every protected update must verify:

1. Caller principal is authenticated.
2. Principal maps to an active Kokonut identity or explicitly authorized service identity.
3. Required organization membership is active.
4. Requested location/farm belongs to the authorized organization scope.
5. The exact capability is granted for that resource and operation.
6. The record lifecycle allows the requested transition.
7. Any required separation-of-duties or independent-review condition is satisfied.
8. The action includes its required reason, request ID and attribution.

Authorization belongs in the backend domain kernel, not only in React route guards.

## 8. Canonical domain model

The ICP model should preserve the current Kokonut data dictionary while removing dependence on SQL implementation details.

Initial domain modules:

| Module | Core entities and responsibilities |
|---|---|
| Identity | Person, principal link, credential relationship, profile, recovery event |
| Organization | Organization, membership, invitation, organization policy |
| Governance | Circle, role, authority domain, assignment, proposal, tension, decision, objection |
| Geography | Location, representative point, optional location area, farm parcel boundary, plot, geometry metadata |
| Farm registry | Farm, crop, crop cycle, planting, tree/asset, equipment, farm task |
| Operations | Activity, harvest, sales, expense, labor, inventory, maintenance, input, loss |
| Field data | Observation, sample, measurement protocol, sensor/device, capture batch, synchronization receipt |
| Ecology/MRV | Soil, water, biodiversity, habitat, carbon, climate and impact observation |
| Metrics | Metric definition, formula version, metric value, computation run, benchmark, verification |
| Evidence | Evidence bundle, content digest, encrypted blob reference, reviewer, decision and provenance |
| Finance | Ledger event, revenue, cost, budget, capital flow, true-cost valuation, reserve |
| Traceability | Batch, custody event, quality test, certificate, shipment and provenance link |
| Agents | Agent identity, capability manifest, task, action log, execution receipt |
| Workflow | Workflow definition, durable run, state transition, retry, outbox event and dead letter |
| Integrations | Provider, adapter configuration, external reference, chain transaction, attestation reference |
| Reporting | Public projection, partner report, report snapshot, export manifest |

### 8.1 Domain model requirements

- Use globally unique, stable identifiers for records.
- Preserve source IDs during an approved import.
- Every tenant-owned record has explicit organization and applicable location/farm scope.
- Enforce parent-child relationship consistency in the backend.
- Use explicit lifecycle state machines rather than arbitrary status strings.
- Record created/updated timestamps and actor attribution consistently.
- Record schema and calculation versions where historical interpretation depends on them.
- Use decimal or fixed-point representations for financial and measurement quantities where floating-point rounding would change business outcomes.
- Store unit, precision and currency explicitly.
- Preserve source observation separately from derived calculations.
- Do not overwrite verified or published values; corrections create new versions or linked correction events.
- Preserve historical evidence and decisions append-only.

### 8.2 Geospatial semantics

The current branch's separation of location points and farm boundaries is normative:

- A location's latitude/longitude represent its representative point.
- A broader location-area polygon is optional geographic context.
- A farm boundary represents the farm parcel and is independently stored.
- Farm membership is defined by the location relationship and authorization model, not by assuming every farm polygon is contained inside a city or broad location polygon.
- Plot geometry is scoped to its parent farm.
- GeoJSON uses WGS84 (EPSG:4326) at external boundaries unless a specific operation requires another coordinate reference system.
- Geometry validation must reject malformed, self-intersecting or out-of-policy polygons.
- Spatial indexes and prefilters may be introduced for bounding boxes or tiles; exact spatial predicates must be tested against known PostGIS reference results.
- The Rust/WASM geometry stack must be checked for deterministic behavior, bounded memory and instruction consumption.

Do not claim PostGIS parity until the selected Rust geometry implementation passes the required fixture and differential tests.

## 9. Rust workspace and code organization

### 9.1 Workspace goals

Create a Cargo workspace that separates pure domain logic from ICP-specific entry points.

Proposed starting layout:

~~~~text
Kokonut-Intelligence/
├── icp.yaml
├── rust/
│   ├── Cargo.toml
│   ├── crates/
│   │   ├── kokonut-domain/
│   │   ├── kokonut-identity/
│   │   ├── kokonut-policy/
│   │   ├── kokonut-geography/
│   │   ├── kokonut-metrics/
│   │   ├── kokonut-evidence/
│   │   ├── kokonut-governance/
│   │   ├── kokonut-agents/
│   │   ├── kokonut-workflows/
│   │   ├── kokonut-integrations/
│   │   ├── kokonut-storage/
│   │   └── kokonut-test-fixtures/
│   └── canisters/
│       └── kokonut-core/
│           ├── Cargo.toml
│           ├── src/
│           └── kokonut_core.did
├── apps/
│   └── frontend/
│       ├── apps/control-plane/
│       └── packages/
│           ├── icp-client/
│           ├── operator-client/
│           └── ui/
├── adapters/
│   ├── farm-edge/
│   ├── encrypted-blob-store/
│   ├── geospatial-compute/
│   └── evm-chain-fusion/
├── schemas/
│   ├── domain/
│   └── fixtures/
├── docs/
│   └── refactor/
└── .github/
    └── workflows/
~~~~

This is a target structure, not a requirement to move all current source immediately. Keep existing Python, SQL, Solidity and frontend paths until their respective migrations are complete. Avoid moving or renaming large areas of the repository during the first foundation batch.

### 9.2 Rust implementation rules

- Prefer stable, maintained Rust crates compatible with wasm32-unknown-unknown.
- Pin toolchain and dependency versions; commit Cargo.lock.
- Keep domain rules independent of ic_cdk wherever possible.
- Isolate time, caller, stable-memory and inter-canister operations behind narrow traits/adapters for unit testing.
- Use ic-cdk for canister integration, Candid for interfaces and ic-stable-structures for persistent storage.
- Keep all data that must survive upgrades in stable structures or an explicitly versioned stable representation.
- Never assume heap HashMap, Vec or other ordinary Rust memory survives a Wasm module upgrade.
- Avoid OS threads, local filesystem dependencies, environment-variable runtime configuration, unsupported native libraries and unbounded CPU operations in canisters.
- Use ICP timers instead of sleeping threads.
- Use HTTPS outcalls or a dedicated adapter for remote requests.
- Use deterministic IDs and canonical serialization for content hashes.
- Keep serialization formats and stable-memory layouts versioned.

### 9.3 Testing separation

Pure Rust domain code must run with ordinary cargo test. ICP behavior must be tested using PocketIC integration tests. Frontend behavior must be tested using the repository's TypeScript/React test and build toolchain.

Do not let the domain model depend on a running local replica to test basic validation, calculations or state transitions.

## 10. Persistence and upgrade-safe storage

### 10.1 Stable memory

Stable memory is the canonical persistence layer for ICP-owned application state.

Use ic-stable-structures and explicit memory partitioning. Expected structures include:

- StableBTreeMap for keyed registries and indexed lookup.
- StableCell for small configuration and schema-version metadata.
- StableLog or an equivalent append-only event structure for audit and workflow history.
- StableBTreeSet for bounded uniqueness and membership indexes.
- Secondary indexes for tenant, location, parent relation, status and time-window queries.

Each domain owns a documented set of stable-memory IDs. Memory IDs are allocated centrally, never reused for a different purpose, and checked in CI.

### 10.2 Serialization and schema evolution

- Public wire formats use versioned Candid interfaces.
- Stable values use a documented versioned storage encoding.
- Prefer a robust encoding such as CBOR for stable records, with explicit version envelopes and compatibility tests.
- New optional fields must deserialize safely from old values.
- Changing key types or value layouts requires a new memory region and an explicit bounded migration.
- Never reinterpret old bytes as a new type without a migration.
- Never perform unbounded full-dataset transformations in one upgrade hook.
- Large migrations run incrementally with durable progress markers, retry safety and reconciliation.
- Preserve a rollback/recovery plan before any upgrade that changes stable-memory layout.

### 10.3 Query and index design

ICP is not a relational SQL database. Query patterns must be designed explicitly.

- Identify required access paths before selecting the stable structure.
- Use bounded pagination with opaque cursors.
- Build secondary indexes for supported filters.
- Keep query projections separate from source-of-truth records when read shapes differ.
- Reconcile indexes from authoritative records.
- Measure index write amplification and memory overhead.
- Avoid unbounded scans in update/query messages.
- Partition domains or datasets only after benchmarks show a need.

No generic SQL or arbitrary client-supplied query language is part of the MVP.

## 11. Privacy, encryption and sensitive information

### 11.1 Threat model

Canister state and code execute on a replicated network. Canister memory must not be assumed confidential merely because users cannot query it through the public API.

The system must distinguish:

- Public data suitable for certified publication.
- Partner-restricted data.
- Organization-private operational data.
- Personal and sensitive records.
- Confidential financial or commercial data.
- Secret credentials and keys.
- Evidence payloads with legal, consent or safety restrictions.

### 11.2 Encryption policy

- Encrypt private records and files before writing them to replicated storage.
- Keep raw encryption keys out of canister stable memory and public interfaces.
- Use authenticated encryption with versioned algorithms and associated-data conventions.
- Bind ciphertext to tenant, record identity, schema version and evidence identity as appropriate.
- Design key rotation, principal recovery, delegated access and revoked access before onboarding private datasets.
- Apply least privilege to every decryption-key release path.
- Keep API keys, provider credentials, mail credentials and other reusable secrets in an external secret-management system or a separately reviewed threshold-secret design; do not store them as plaintext canister variables.
- Encrypt backups and exports and keep their access policy separate from the live application.

### 11.3 vetKeys evaluation

Evaluate ICP vetKeys (verifiable threshold key derivation) as a native key-management primitive for client-side encryption and controlled key release.

The evaluation must prove:

1. Key derivation is scoped to the intended canister and cryptographic context.
2. The derived key is protected in transit to the authorized client.
3. Authorization is enforced before key derivation.
4. Unauthorized principals cannot obtain keys by manipulating request parameters.
5. Key rotation and access revocation behavior are documented.
6. Recovery and multi-device behavior are tested.
7. The chosen encryption scheme has independent cryptographic review.

vetKeys is not a blanket privacy switch. It does not automatically make ordinary canister memory confidential or eliminate application authorization and client-side encryption requirements.

### 11.4 Data minimization

Do not put KYC source documents, personal identifiers, private stakeholder notes, raw worker details or unredacted sensitive evidence into public metrics or attestation payloads.

Public projections contain only data explicitly approved for publication. A hash of private evidence is not a guarantee that the content or identity cannot be inferred; assess metadata and correlation risks.

## 12. Evidence, MRV and content storage

### 12.1 Canonical evidence record

An evidence bundle should include:

- Evidence ID and tenant/location/farm scope.
- Evidence type and schema version.
- Source observation or claim reference.
- Content hash algorithm and digest.
- Encrypted blob reference when a binary exists.
- Capture and submission timestamps.
- Capture device or provider identity where appropriate.
- Consent and collection protocol reference.
- Processing method and software/model version.
- Review and verification events.
- Publication and external attestation references.

### 12.2 Content-addressed storage

The initial Adelphi workflow should store small structured observations and evidence metadata directly in ICP. For binary evidence:

- Use an abstraction such as EvidenceBlobStore.
- Evaluate direct ICP storage for small or moderate encrypted files against cycles, memory, upload limits, retrieval behavior and retention.
- Use a narrowly scoped encrypted object-store adapter for large or high-volume blobs where necessary.
- Store content digests, sizes, media types, encryption metadata and stable references in ICP.
- Verify the digest when a file is retrieved or used.
- Never treat an arbitrary URL as durable evidence identity.
- Ensure the external object provider cannot silently replace the content without detection.

The application must remain operable if one external blob provider is replaced. Do not make the business domain depend directly on a specific vendor.

### 12.3 Evidence lifecycle

The default governed lifecycle is:

~~~~text
Draft → Submitted → Verified → Published
  │        │           │
  └────────┴→ Rejected / Rework / Exception
~~~~

Domain-specific workflows may have additional states, but transitions must be explicit and audited. A computation produces a draft/unverified result. It never creates a verified or published result by itself.

## 13. Intelligence and analytics

### 13.1 Rust Intelligence Engine

Port intelligence capabilities from Python selectively, beginning with deterministic, high-value business logic:

- Metric computation and validation.
- Farm readiness and scoring.
- Ecological and financial accounting.
- True-cost accounting and capital-flow metrics.
- Traceability and provenance checks.
- Decision rules and approval preconditions.
- Reporting projections.
- Agent capability enforcement.

The existing Python services remain the reference implementation until Rust parity is demonstrated. Python is not deleted merely because the first Rust module exists.

### 13.2 Calculation parity

For every migrated calculation:

- Define input schema and required units.
- Define formula version and precision.
- Define null, missing and outlier behavior.
- Define deterministic rounding.
- Build fixtures from reviewed reference cases.
- Run the Python and Rust implementations against the same fixtures.
- Compare outputs within the domain's approved tolerance.
- Record formula version and source record IDs.
- Test historical reproducibility.

For financially material calculations, use fixed-point/decimal arithmetic where appropriate. Do not silently substitute binary floating-point behavior for established accounting semantics.

### 13.3 Analytics strategy

Do not recreate ClickHouse in a canister.

Start with bounded, domain-owned projections and summary indexes. Add dedicated analytics canisters only when query volume, memory usage or isolation requires them.

Heavy time-series processing, large geostatistics, kriging, raster operations, XGBoost, Prophet and large language-model workloads require separate feasibility benchmarks. Pure Rust algorithms may be ported where they fit ICP's instruction, memory and message budgets. Specialized compute may remain external and must return signed or verifiable result artifacts.

### 13.4 AI inference

AI is an assistive capability, not an authority layer. Evaluate ICP-native inference where model, output, latency and cycle costs fit the use case. External model providers may remain optional adapters.

AI outputs must include provenance and status such as draft, advisory or needs_review. They must never be promoted to verified facts without the required human decision.

## 14. Workflows, timers and outbox architecture

### 14.1 Durable workflow model

Persist workflow definitions, scheduled due times, execution state, leases/claims, attempts, idempotency keys, result references and terminal outcomes in stable memory.

Timers are triggers, not the source of truth. The source of truth is the durable workflow state.

Because timer registrations can be lost during canister upgrades, every upgrade must re-register eligible timers from persisted schedules. Missed work is found through bounded sweeps and replayable queue state.

### 14.2 Durable outbox

Implement a canister-native outbox for asynchronous work:

- A domain update commits the business record and its event intent together within the same canister.
- A dispatcher claims eligible events using durable leases.
- Every event has a stable ID, event type, schema version, tenant scope and idempotency key.
- Delivery attempts and outcomes are persisted.
- Retry policy uses bounded exponential backoff and a maximum-attempt/dead-letter policy.
- Consumers are idempotent.
- Poison events are isolated and surfaced for operator review.
- Replay and discard operations are separate, explicitly authorized and audited.
- External effects are reconciled rather than assumed successful.

### 14.3 Cross-canister and external action workflow

For EAS publication, notifications or other external effects:

1. Validate the requested action and caller.
2. Persist an approved intent with all relevant source record versions.
3. Dispatch the action asynchronously.
4. Persist the submitted external reference.
5. Reconcile confirmation/finality and retry conditions.
6. Complete or fail the workflow.
7. Require human intervention for ambiguous or irreversible outcomes.

Do not rely on await as a transaction boundary. Revalidate state after asynchronous calls.

## 15. Blockchain interoperability and verification

### 15.1 ICP as application authority

The ICP canisters own Kokonut's canonical application records and decision history. Existing EVM contracts remain independent protocols and integration targets.

### 15.2 Existing chain commitments

Preserve, subject to fresh deployment and contract verification:

- EAS schemas and resolver integration on Celo.
- Gnosis DAO/Guild and associated Solidity contracts.
- Existing contract authority, timelock and multisig policies.
- Existing attestation schema semantics and evidence-reference conventions.

Repository deployment artifacts are not proof of live contract state. Before enabling any write path, verify chain ID, contract address, bytecode, owner/admin, resolver configuration, schema UID, signer authority and transaction-finality policy directly against the intended network.

### 15.3 Chain Fusion integration

Use ICP's EVM integration tooling and threshold ECDSA capabilities for supported EVM operations.

The first prototype must validate custom-chain RPC configuration for Celo and Gnosis, including:

- Correct chain IDs and RPC provider behavior.
- JSON-RPC request/response support.
- Transaction signing and submission.
- Gas estimation and fee behavior.
- Nonce management.
- Confirmation and finality policy.
- Reorg and duplicate-submission recovery.
- Rate limits and cycle consumption.
- Attestation schema and resolver compatibility.
- Multisig/authority requirements.

Do not assume Celo or Gnosis is covered by a built-in provider preset. Use the supported custom EVM configuration path when required, and retain a replaceable RPC/provider policy.

### 15.4 Attestation lifecycle

- Only verified and publication-eligible records can generate attestation intents.
- The verifier and publisher must satisfy Kokonut's separation-of-duties policy.
- The attestation payload must be allowlisted and privacy-reviewed.
- Private evidence is referenced by hash or approved encrypted reference, not published in plaintext.
- Chain submission and finality are persisted as separate workflow states.
- Store chain ID, contract address, schema UID, attestation UID, transaction hash, block reference and confirmation status.
- A chain failure never rewrites the underlying verified application record as if verification did not occur.
- Corrections create new claims or explicit revocations/superseding attestations; they do not erase history.

## 16. Farm-edge and external integrations

ICP canisters cannot host persistent MQTT brokers, local farm networks or long-lived WebSocket sessions. Farm devices therefore need a narrowly scoped edge protocol.

### 16.1 Edge ingestion

The edge adapter may:

- Receive local MQTT/HTTP sensor data.
- Buffer observations while connectivity is unavailable.
- Authenticate devices and validate payload schemas.
- Assign stable device event IDs.
- Sign or otherwise authenticate batches where supported.
- Upload bounded, ordered batches to ICP.
- Retry using idempotency keys.
- Retain local delivery receipts until ICP confirms acceptance.

The edge adapter is not a second business backend. It must not become an alternative canonical database or authorization authority.

### 16.2 External providers

Weather, satellite, market and climate data adapters must preserve:

- Provider and dataset identity.
- Original observation or retrieval timestamp.
- Ingestion timestamp.
- Request parameters and geographic scope.
- Provider/model version when available.
- Data license and use restrictions.
- Integrity and validation status.
- Raw artifact digest and retrieval reference.

HTTPS outcalls are request/response integrations, not streaming transports. Their response size, timeout, cycle and public-endpoint constraints must be respected. Large data retrieval and provider workflows belong in specialized adapters.

### 16.3 External compute

A compute adapter accepts a versioned, bounded job specification and returns a result envelope containing:

- Job ID and input digest.
- Algorithm/model name and version.
- Parameters and units.
- Execution timestamp.
- Output digest and artifact reference.
- Validation report and status.
- Provider identity or execution signature where available.

ICP verifies the returned envelope and source linkage before accepting the result into the domain lifecycle. An external worker cannot mark a metric verified or publish a claim.

## 17. Functional requirements

The following identifiers are normative for implementation and acceptance tracking.

### Identity and tenancy

- **FR-ID-001:** A user can authenticate with Internet Identity.
- **FR-ID-002:** The frontend can obtain a principal and make authenticated Candid calls.
- **FR-ID-003:** The backend maps principals to Kokonut profiles.
- **FR-ID-004:** Users can belong to multiple organizations with separate membership states.
- **FR-ID-005:** Authorization is scoped by organization and, where applicable, location/farm.
- **FR-ID-006:** The system supports explicit principal linking and recovery with proof of control and audit history.
- **FR-ID-007:** No authorization decision depends solely on client-provided IDs, email or UI visibility.

### Registry and operations

- **FR-REG-001:** Authorized users can create and manage organization and farm registry records.
- **FR-REG-002:** Location points, optional location areas, farm boundaries and plot geometries remain semantically distinct.
- **FR-REG-003:** Farm operations preserve current required fields, units, parent relationships and lifecycle semantics.
- **FR-REG-004:** Every mutation records caller, scope, time, reason where required and idempotency key.
- **FR-REG-005:** Parent/child relationships are validated in the backend.

### Field data and evidence

- **FR-EVD-001:** Authorized users/devices can submit observations and evidence metadata.
- **FR-EVD-002:** Offline submissions support deterministic deduplication and reconciliation.
- **FR-EVD-003:** Private evidence is encrypted before replicated persistence.
- **FR-EVD-004:** Content hashes are verified at ingestion and retrieval.
- **FR-EVD-005:** A record cannot advance to verified or published without the required independent authority.
- **FR-EVD-006:** Evidence history is append-only.

### Intelligence and metrics

- **FR-INT-001:** Metric definitions and formula versions are stored as governed records.
- **FR-INT-002:** Metric computation creates a draft/unverified value.
- **FR-INT-003:** Every computed value records inputs, source versions, formula version and precision policy.
- **FR-INT-004:** Rust results are compared against approved Python reference fixtures.
- **FR-INT-005:** Forecasts and AI outputs are advisory until reviewed through their appropriate workflow.

### Governance and agents

- **FR-GOV-001:** Roles, authority domains, assignments, proposals and decisions are modeled explicitly.
- **FR-GOV-002:** Governance actions require the exact capability and scope.
- **FR-GOV-003:** Governance history records actor, decision, reason and linked evidence.
- **FR-AGT-001:** Agents have registered identities and explicit capability manifests.
- **FR-AGT-002:** Agent tasks and actions are durably recorded.
- **FR-AGT-003:** Agents cannot verify, publish, attest, approve governance outcomes or spend funds by default.
- **FR-AGT-004:** Delegated capabilities are scoped, time-bounded and revocable.

### Workflows and integrations

- **FR-WF-001:** Durable workflows survive canister upgrades.
- **FR-WF-002:** Timers are reconstructed from persisted workflow state after upgrades.
- **FR-WF-003:** Event delivery is idempotent and retryable.
- **FR-WF-004:** Dead-lettered and ambiguous operations are visible to authorized operators.
- **FR-INTG-001:** The platform can submit eligible verified claims to the selected EAS deployment.
- **FR-INTG-002:** Chain transaction submission, confirmation and failure are separately recorded.
- **FR-INTG-003:** Farm-edge adapters can submit authenticated, replay-safe observation batches.
- **FR-INTG-004:** External computation results are validated before domain acceptance.

### Frontend and public access

- **FR-UI-001:** The existing Control Plane is adapted to ICP without requiring a full redesign.
- **FR-UI-002:** Public pages read only curated public projections.
- **FR-UI-003:** Authenticated modules share one Internet Identity session and one typed client.
- **FR-UI-004:** Field/Delphi clients preserve their own device, consent and offline protocols.
- **FR-UI-005:** Public data responses that claim cryptographic verifiability use certified query/asset mechanisms and client-side verification where appropriate.

## 18. Non-functional requirements

| Area | Requirement |
|---|---|
| Security | Deny by default, caller-derived identity, server-side capability checks, least privilege |
| Privacy | No plaintext confidential data or reusable provider secrets in canister state |
| Persistence | All authoritative data survives canister upgrades |
| Integrity | Append-only audit and evidence history; content-addressed artifacts |
| Reliability | Idempotent mutations, durable retries, bounded recovery and reconciliation |
| Determinism | Metric and domain results reproducible from versioned inputs and formulas |
| Performance | Bounded calls, indexed queries, measured instruction and memory budgets |
| Scalability | Domain partitioning and canister splitting driven by benchmarks, not assumptions |
| Availability | Cycles reserve, monitoring, alerts, and documented recovery operations |
| Maintainability | Modular Rust workspace, typed Candid APIs, generated frontend bindings |
| Portability | Domain logic remains testable outside the IC runtime |
| Observability | Structured event status, canister metrics, cycles and workflow backlog visibility |
| Accessibility | Preserve responsive and accessible Control Plane behavior |
| Open source | Reproducible public source, dependency locks, build provenance and CI |
| Governance | Sensitive upgrades and administrative actions use explicit controller policy |

### 18.1 ICP resource constraints

The implementation must be designed around current ICP resource limits, not assume general-purpose server behavior.

At the time of authoring, the official documentation describes a 4 GiB Wasm32 heap limit, up to 500 GiB stable memory per canister, bounded message payloads and per-message instruction limits. Limits and pricing can change; link the CI/release documentation to the current upstream references and revalidate before implementation releases.

No request, timer, query or canister upgrade may rely on unbounded work. Large payloads must be chunked or referenced. Storage cost must be measured on representative Adelphi data and modeled with growth assumptions.

### 18.2 Cycles economics

- Maintain an explicit cycles budget for each deployed canister.
- Alert before a canister reaches its configured low-water threshold.
- Define an authorized top-up/recovery procedure.
- Record cycles consumption for representative update, query, storage, timer and HTTPS-outcall paths.
- Benchmark cost per field observation, metric computation, evidence operation, report and chain action.
- Forecast storage growth for structured records and encrypted files.
- Avoid committing to production unit economics before workload benchmarks.
- Do not treat free query calls as a reason to create unbounded query scans or oversized projections.

## 19. Security and governance requirements

### 19.1 Canister control

- Separate development, staging and production canister IDs.
- Use a controlled deployment principal and hardware-backed operator credentials where available.
- Keep controller lists minimal.
- Document who can install, upgrade, stop, start and delete each canister.
- Use multisig governance for sensitive production controller operations.
- Evaluate SNS governance only after the application's governance and operating model are mature.
- Do not introduce a token solely to obtain upgrade governance.
- Keep a documented emergency upgrade and vulnerability response path.
- Publish release commit, artifact hashes, canister IDs and upgrade records.

### 19.2 Code and dependency security

- Pin Rust toolchain and crates.
- Run dependency auditing and license checks.
- Scan source and generated Wasm artifacts.
- Review unsafe Rust and cryptographic code.
- Verify reproducible builds and deployed Wasm hashes.
- Require code review for authorization, stable-memory, encryption and chain integration changes.
- Test malicious inputs, cross-tenant access, replay, reentrancy-like callback flows, stale state and upgrade edge cases.

### 19.3 AI and agent safety

- Agent tools are explicit capabilities, not general administrator credentials.
- Read and write scopes are separate.
- Every agent action carries an identity, task ID, reason and originating workflow.
- Human approval gates are backend-enforced.
- Agents cannot grant themselves capabilities.
- A prompt, model output or external response is untrusted input.
- Agent secrets are not stored in ordinary canister memory.
- All irreversible actions require the appropriate explicit authorization.

## 20. Migration and implementation strategy

### 20.1 Strategy

This is a greenfield target architecture with selective reuse, not a production dual-write migration.

The existing Kernel is retained as a reference implementation and non-production fallback while the new ICP implementation is built. The team may export approved candidate data into ICP for the Adelphi pilot, but it must not operate two canonical systems indefinitely.

### 20.2 Domain migration method

For each domain:

1. Inventory the current entities, SQL constraints, functions, routes, permissions, workflows and tests.
2. Identify the actual business aggregate and invariants.
3. Define the Rust domain types and transition functions.
4. Define stable storage layout and Candid interfaces.
5. Build unit tests using current fixtures/reference behavior.
6. Build PocketIC tests for the canister boundary.
7. Import a bounded approved dataset where required.
8. Reconcile counts, references, hashes and business invariants.
9. Run acceptance with the existing system as a read-only behavioral reference.
10. Declare ICP authoritative for the accepted domain.
11. Retain rollback/export capability until the next release gate is closed.

Do not mechanically port PostgreSQL migrations into stable memory. SQL migrations are evidence of current semantics; the new stable schema has its own versioned migration mechanism.

### 20.3 No permanent dual-write

- No application request writes independently to PostgreSQL and ICP.
- No synchronous cross-system transaction is assumed.
- No silent source-of-truth ambiguity is allowed.
- Existing data is exported through a bounded, approved import.
- During comparison, the existing platform is read-only reference for the selected dataset.
- After cutover, ICP is authoritative for the migrated domain.
- A temporary export/reporting mirror may exist, but it is explicitly downstream and cannot write back to canonical state.

### 20.4 Retirement

Directus, FastAPI, PostgreSQL, Cloudflare Worker frontend hosting, Coolify, ZITADEL and other optional services are retired only after:
- Equivalent ICP domain acceptance.
- Data export and recovery validation.
- Security review.
- User workflow acceptance.
- Monitoring and cycles operational readiness.
- Explicit owner approval.

## 21. Adelphi vertical slice — first end-to-end release

### 21.1 Use case

Demonstrate a complete, real Kokonut farm workflow for Adelphi, from authentication through verified, publicly inspectable ecological evidence.

### 21.2 Scope

1. Internet Identity sign-in.
2. Kokonut profile and principal mapping.
3. Organization membership and location-scoped authorization.
4. Adelphi location and farm registration.
5. Farm parcel and optional location-area geometry semantics.
6. Field observation capture and draft submission.
7. Evidence metadata and content digest.
8. Rust metric definition and deterministic calculation.
9. Reviewer verification by a distinct authorized principal.
10. Publisher approval and publication where the lifecycle requires it.
11. Durable audit and workflow history.
12. EAS attestation intent and Chain Fusion submission on Celo.
13. Transaction confirmation and attestation reference persistence.
14. Public Control Plane presentation of the approved result and proof references.

### 21.3 Pilot exclusions

- Full legacy farm-operation parity.
- All 8 Forms of Capital calculations.
- Full geospatial/remote-sensing processing.
- Automated satellite ingestion.
- Autonomous AI agent execution.
- Public disclosure of private farmer or evidence payloads.
- New token issuance or token-based voting.
- Production-grade external storage for every evidence category.
- Migration of the entire historical PostgreSQL database.

### 21.4 Pilot acceptance criteria

The vertical slice is accepted only when:

- A user authenticates through Internet Identity on the selected canonical origin.
- An unauthenticated caller cannot invoke protected application mutations.
- A second principal without the required scope is denied.
- A user cannot access a different organization's or location's private records.
- Adelphi and its farm relationships are represented correctly.
- Location point and farm boundary remain distinct.
- A field observation is accepted once despite retry/replay.
- The metric output matches the approved reference fixture within its stated precision.
- The calculation is recorded as unverified before human review.
- A different authorized reviewer can verify it.
- An unauthorized or same-person prohibited review is denied.
- Publication follows the approved workflow and is attributed to the publisher.
- Evidence digest verification succeeds and tampering is detected.
- All state survives a canister upgrade.
- A pending workflow is restored after an upgrade.
- EAS submission records chain ID, contract, schema, transaction and confirmation state.
- Chain failure does not falsely mark the claim as attested.
- The public page displays only approved public fields.
- The public proof can be independently checked against the relevant chain and/or certified ICP response.
- Unit, PocketIC, frontend and security tests pass on the exact commit.

## 22. Delivery phases and milestones

### Phase 0 — Architecture freeze and development foundation

**Outcome:** A buildable, testable ICP/Rust workspace with a reviewed architecture and no changes to existing deployments.

Deliverables:
- This PRD reviewed and accepted as the target architecture.
- ADRs for canister topology, identity derivation origin, stable memory, data classification, encryption and EVM integration.
- Rust toolchain and Cargo workspace.
- ICP project manifest and local network configuration.
- Frontend build integration and generated TypeScript binding proof.
- Initial kokonut_core and kokonut_frontend canister shells.
- PocketIC test harness.
- Candid compatibility check.
- CI workflow for format, lint, test, build, Wasm checks and dependency audit.
- Development canister deployment procedure.
- No production canister or live application route changes.

Exit criteria:
- Clean checkout builds locally.
- Rust unit tests and basic PocketIC install/call/upgrade tests pass.
- React production build can produce the frontend canister asset bundle.
- Generated frontend bindings compile.
- CI can reproduce the build.
- Existing Kernel CI/deployment configuration remains unchanged.

### Phase 1 — Identity and canonical domain foundation

**Outcome:** A user can authenticate, receive a Kokonut identity and create a governed organization/farm registry record.

Deliverables:
- Internet Identity frontend flow.
- Stable canonical derivation origin.
- Principal-to-profile mapping.
- Organization and membership domain.
- Authorization and capability checks.
- Core stable-memory maps and schema versioning.
- Append-only audit events.
- Organization, location and farm records.
- Geospatial validation for representative point and farm boundary.
- Candid interfaces and TypeScript client.
- Basic Control Plane authentication and administration screens.

Exit criteria:
- Multi-principal and multi-organization tests pass.
- Cross-tenant access is denied.
- Stable data survives upgrade.
- Account linking cannot be performed without proving both principals or approved recovery.
- Current geospatial fixtures pass.
- No private profile payload is persisted unencrypted.

### Phase 2 — Adelphi field observation and evidence lifecycle

**Outcome:** An authenticated operator can submit field evidence and a reviewer can verify it.

Deliverables:
- Field observation schema.
- Field Collector ICP client integration.
- Idempotent submission and sync receipts.
- Evidence metadata and hash verification.
- Encrypted payload prototype.
- vetKeys security/feasibility evaluation.
- Draft/submitted/verified/rejected/rework lifecycle.
- Actor and reason attribution.
- Offline queue acceptance.
- Public/private data projection rules.

Exit criteria:
- Offline resubmission creates no duplicate record.
- Tampered evidence is rejected.
- Unauthorized reviewers are denied.
- Encrypted payload is unreadable without the approved key path.
- Audit history is append-only and survives upgrade.

### Phase 3 — Rust Intelligence Engine

**Outcome:** A versioned regenerative metric is calculated and reviewed through the ICP application.

Deliverables:
- Metric registry and formula version.
- Deterministic calculation engine.
- Units and precision handling.
- Python/Rust differential fixtures.
- Computation run records and provenance.
- Metric review and verification interface.
- Public metric projection.

Exit criteria:
- Approved Python reference cases match.
- Results are reproducible from their recorded inputs and formula version.
- Computation never marks a result verified.
- Bounded execution and cycles measurements are recorded.

### Phase 4 — EAS and Chain Fusion

**Outcome:** An approved Adelphi result can be anchored to Celo from ICP and independently reconciled.

Deliverables:
- EVM RPC canister integration.
- Custom Celo and Gnosis RPC configuration assessment.
- Threshold ECDSA signing path.
- EAS schema and resolver compatibility.
- Durable transaction intent and reconciliation workflow.
- Confirmation/finality and reorg policy.
- Chain integration monitoring.
- Multisig and signer governance.

Exit criteria:
- Correct chain and contract are verified.
- No write can occur without a verified/published eligible claim.
- Retry does not create duplicate business attestations.
- Transaction failure and confirmation are distinguishable.
- The resulting attestation can be independently read and validated.

### Phase 5 — Governance, workflows and supervised agents

**Outcome:** ICP canisters support the broader Kokonut coordination model.

Deliverables:
- Governance circles, roles, assignments and authority domains.
- Proposals, tensions, objections and decision history.
- Durable timers, scheduler and outbox.
- Notification and external-action adapters.
- Agent identity and capability registry.
- Agent tasks and action history.
- Explicit approval gates.
- Delegation, expiry and revocation.

Exit criteria:
- Upgrade and timer recovery tests pass.
- Replayed events do not duplicate business effects.
- Dead-letter operations are auditable.
- Agents cannot elevate their own permissions or bypass human gates.

### Phase 6 — Domain expansion and consolidation

**Outcome:** The ICP implementation becomes the authoritative application across the broader Kokonut Intelligence capability set.

Deliverables:
- Farm operations, inventory, harvest and traceability.
- Expanded ecological and financial metrics.
- True-cost accounting and 8 Forms of Capital.
- Additional governance and strategy capabilities.
- Analytics projections and reporting.
- External provider adapters and geospatial compute.
- Approved candidate data import.
- Production backup/recovery and monitoring.
- Domain-by-domain retirement plan for legacy services.

Exit criteria:
- Each migrated domain has functional parity acceptance.
- Approved data imports reconcile.
- No legacy write path remains authoritative for a migrated domain.
- Canister cycles, storage, query and execution budgets are measured.
- Security and operational recovery are accepted.
- Owner authorizes production rollout.

## 23. Initial engineering epics and dependency order

| Epic | Title | Key deliverables | Depends on |
|---|---|---|---|
| ICP-00 | Architecture decisions | ADRs, threat model, domain boundaries, identity-origin decision | PRD |
| ICP-01 | Rust workspace and toolchain | Workspace, formatting, linting, build, test conventions | ICP-00 |
| ICP-02 | ICP project and canisters | Manifest, local network, core/frontend canister shells | ICP-01 |
| ICP-03 | Candid and TS binding pipeline | Versioned interfaces, generated bindings, compatibility checks | ICP-02 |
| ICP-04 | Stable storage foundation | Memory ID registry, versioned serialization, stable collections, upgrade tests | ICP-02 |
| ICP-05 | Internet Identity client | Auth flow, principal, actor creation, origin handling | ICP-03 |
| ICP-06 | Kokonut Identity and policy | Profiles, membership, scopes, authorization and audit | ICP-04, ICP-05 |
| ICP-07 | Registry and geography | Organization, location, farm and geometry semantics | ICP-06 |
| ICP-08 | Evidence and privacy | Evidence model, hashing, encryption, vetKeys prototype | ICP-04, ICP-06 |
| ICP-09 | Adelphi field workflow | Capture, submit, sync, reviewer and publisher paths | ICP-07, ICP-08 |
| ICP-10 | Rust metric engine | Formula registry, calculation and parity fixtures | ICP-07 |
| ICP-11 | EVM/EAS integration | EVM RPC, Celo config, signer and durable attestation workflow | ICP-08, ICP-09, ICP-10 |
| ICP-12 | Control Plane migration | Existing React routes on ICP client and frontend canister | ICP-05, ICP-06, ICP-07 |
| ICP-13 | Workflow and agent foundation | Outbox, timer restoration, task/capability boundaries | ICP-04, ICP-06 |
| ICP-14 | Operations and release controls | Cycles, monitoring, backup, upgrades and release provenance | ICP-02 onward |

The first implementation batch should be ICP-00 through ICP-06, with a minimal registry and identity screen as the first visible vertical slice. ICP-07 through ICP-12 build the Adelphi proof.

## 24. Testing and acceptance strategy

### 24.1 Test layers

1. **Pure Rust unit tests:** domain invariants, authorization decisions, metric formulas, serialization and state transitions.
2. **Property tests:** ID ordering, bounds, lifecycle invariants, precision and idempotency.
3. **PocketIC integration tests:** canister install, query/update calls, caller identity, inter-canister behavior, timers, upgrades and stable-memory persistence.
4. **Frontend tests:** Internet Identity flow, actor lifecycle, typed client, route guards, loading/error behavior and public projections.
5. **Differential tests:** Rust calculations and geospatial results against reviewed Python/PostGIS reference fixtures.
6. **Security tests:** cross-tenant access, principal spoofing, unauthorized key derivation, replay, stale authorization, callback traps and malicious external inputs.
7. **Upgrade tests:** install N, write data, upgrade to N+1, confirm all records, indexes, audit history and workflows remain readable.
8. **Release tests:** reproducible Wasm build, artifact hashes, interface diff, controller policy and deployment-manifest review.
9. **Operational tests:** cycles low-water alert, canister stop/start recovery, timer reconstruction, outbox replay, backup/export and restore.

### 24.2 Required test fixtures

- A synthetic organization and two isolated tenants.
- Adelphi's approved pilot dataset or a synthetic fixture with the same domain shape.
- A location representative point separate from its optional area polygon.
- A farm parcel boundary and associated plots.
- Draft, submitted, verified, rejected, rework and published records.
- Evidence payloads, digest mismatch and encrypted retrieval cases.
- Multiple principals with distinct roles and scopes.
- A metric definition with versioned expected outputs.
- An EAS schema/attestation fixture and mocked chain failure/confirmation paths.
- Duplicate/replayed outbox events.
- Upgrade with pending timer and pending external action.

Personal or participant information must not appear in synthetic test fixtures. Any real pilot fixture must have explicit approval and an appropriate privacy classification.

## 25. Observability and operations

### 25.1 Canister operations

Monitor:
- Cycles balance, consumption and low-water status.
- Stable memory and Wasm heap.
- Update/query instruction consumption.
- Traps and error rates.
- Upgrade success and Wasm hash.
- Outbox and workflow backlog.
- Oldest pending/retryable task.
- Dead-letter count.
- External call latency and failure rates.
- Chain submission and confirmation backlog.
- Evidence storage growth and integrity failures.

### 25.2 Recovery

- Document controller and recovery-key custody.
- Maintain approved encrypted exports/backups for critical application data and evidence references.
- Test restore into a disposable environment.
- Keep a canister stable-memory schema and migration ledger.
- Preserve old Wasm and source release artifacts.
- Test rollback limitations before release.
- Do not assume a canister reinstall is a safe rollback; reinstall may destroy state.
- Require explicit approval before destructive canister operations.

### 25.3 Cycles and storage

Use production-like Adelphi fixtures to benchmark:
- User onboarding.
- Organization and farm writes.
- Field observation updates.
- Evidence metadata and encrypted blob storage.
- Metric computations.
- Paginated reads.
- Timer and workflow execution.
- HTTPS outcalls.
- EVM RPC and chain-key signing.

Record cost distributions and storage projections. Set alert thresholds with headroom based on observed variance. No production cost claim is accepted without a measured workload model.

## 26. CI/CD and repository workflow

GitHub remains the source-control and engineering workflow authority. ICP is the application runtime, not a replacement for GitHub.

### 26.1 CI

Add a dedicated ICP/Rust CI workflow or carefully scoped jobs to the existing CI:

- Rust formatting check.
- Clippy with project-approved warning policy.
- Unit tests.
- Dependency audit and license scan.
- Wasm compilation.
- Wasm size and validation checks.
- Candid interface compatibility/diff.
- Stable-memory ID registry check.
- PocketIC integration tests.
- Frontend typecheck and build.
- Generated-binding drift check.
- Reproducible build/provenance check where feasible.
- Secret scanning.
- Security tests for modified identity, storage and authorization modules.

The existing Python, Solidity and frontend workflows must remain operational during migration.

### 26.2 Environments

- **Local:** ICP local network/PocketIC, synthetic data, no production credentials.
- **Development:** Dedicated development canister IDs and test identity.
- **Staging:** Separate canisters, controlled test data, production-like policies and cycles.
- **Production:** Separate canisters and controllers, reviewed release artifacts, monitored cycles and explicit owner approval.

Never reuse production canister IDs, private data or controller credentials in local tests.

### 26.3 Deployments

Use the current ICP tooling and project manifest supported by the selected release. The implementation should define explicit canister configuration, build commands, asset directory, environment-specific IDs and initialization arguments.

Do not deploy to a production canister from an unreviewed branch. Deployment workflows must verify the target network, canister IDs, release commit and artifact hash before install/upgrade.

## 27. Risks and mitigations

| Risk | Impact | Mitigation |
|---|---|---|
| Rebuilding relational behavior incorrectly | Data and authorization defects | Domain-first model, invariant inventory and differential fixtures |
| Stable-memory schema mistakes | Lost or unreadable records after upgrade | Versioned storage, upgrade tests, new memory IDs for breaking layouts |
| Internet Identity origin misconfiguration | Users receive different principals | Pin canonical origin before onboarding |
| Confidential data exposed in canister state | Privacy breach | Client-side encryption, data classification and vetKeys threat model |
| Cross-canister partial execution | Duplicate or inconsistent external actions | Durable intents, idempotency, reconciliation and explicit state machines |
| Timer loss on upgrade | Missed scheduled work | Persist schedule state and re-register after upgrade |
| EVM RPC/provider constraints | Failed or delayed attestations | Custom RPC prototype, retries, finality checks and fallback provider policy |
| Cycles exhaustion | Canister stops executing | Low-water monitoring, reserve and tested top-up procedure |
| Canister becomes too large | Performance and operational constraints | Benchmarks and evidence-based domain splitting |
| Geospatial parity gap | Incorrect boundaries or impact calculations | Rust/PostGIS differential tests and bounded algorithms |
| External data manipulation | False claims or measurements | Source metadata, signatures, content hashes and human review |
| Scope expansion | Delayed first usable product | Adelphi vertical slice and explicit phase gates |
| Existing candidate data loss | Loss of pilot/history | Encrypted checkpoints, approved export and reconciliation |
| Premature legacy shutdown | Operational regression | Keep candidate isolated until ICP acceptance |

## 28. Decisions and ADRs required before implementation

The following decisions are already established by product direction:

- ICP is the long-term authoritative application network.
- Rust is the core backend language.
- Internet Identity is the initial identity provider.
- The existing React Control Plane is retained.
- No permanent PostgreSQL/ICP dual-write architecture is desired.
- The first complete proof is the Adelphi workflow.
- Existing EAS/Celo and Gnosis capabilities are preserved as integrations.
- GitHub remains the source-control and CI/CD platform.
- External infrastructure is limited to justified physical-world integration and specialized workloads.

The following ADRs must be completed in Phase 0:

| ADR | Decision to record | Required evaluation |
|---|---|---|
| ADR-ICP-001 | Initial canister topology | Frontend + modular core, future split criteria |
| ADR-ICP-002 | Canonical II derivation origin | Custom domain stability, sibling origins, account recovery |
| ADR-ICP-003 | Stable-memory serialization | CBOR/version envelopes, bounds, migration approach |
| ADR-ICP-004 | Domain aggregate boundaries | Which invariants must share one canister update |
| ADR-ICP-005 | Encryption and vetKeys | Threat model, key release, recovery, rotation |
| ADR-ICP-006 | Evidence blob storage | ICP stable memory vs encrypted external object store by class and size |
| ADR-ICP-007 | EVM RPC and Chain Fusion | Celo/Gnosis custom-chain support, provider and finality policy |
| ADR-ICP-008 | Cycles and operational governance | Budget, thresholds, top-up authority and controller policy |
| ADR-ICP-009 | Public certification | Which public reads require certified responses |
| ADR-ICP-010 | Geospatial engine | Deterministic Rust geometry implementation and parity criteria |
| ADR-ICP-011 | Workflow delivery | Durable outbox, timers, retry and reconciliation semantics |
| ADR-ICP-012 | Frontend and client migration | Existing operator-client replacement and Field/Delphi integration |

No ADR should be treated as accepted merely because this PRD describes a preferred direction. Record the concrete implementation choice, alternatives, consequences and review evidence.

## 29. Definition of done

The initial ICP foundation is complete when:

- The Rust workspace and ICP project are part of the repository.
- The frontend and core canisters build from a clean checkout.
- Internet Identity sign-in works on the selected canonical origin.
- Kokonut profiles, organizations, memberships and resource-scoped authorization work.
- Stable-memory records survive upgrade tests.
- Candid interfaces and generated TypeScript bindings are checked in CI.
- PocketIC integration tests exercise install, calls, authorization and upgrades.
- The existing React Control Plane can read and mutate an approved ICP domain workflow.
- The Adelphi vertical slice passes its full acceptance checklist.
- Encryption and evidence storage decisions have a reviewed threat model.
- The EAS/Celo integration has a confirmed prototype and clear chain authority/finality policy.
- Cycles and storage benchmarks are documented.
- Recovery and controller operations are documented and tested.
- The existing Kernel candidate and live routes remain unchanged.
- The exact release commit and deployed Wasm artifact hashes are recorded.
- The owner explicitly accepts the pilot before any production promotion or legacy retirement.

## 30. Official technical references

Use the ICP developer documentation as the current source of truth. Revalidate limits, APIs, SDK versions and pricing before implementing a release; upstream docs can change.

- [ICP developer documentation index](https://docs.internetcomputer.org/llms.txt)
- [Internet Identity authentication](https://docs.internetcomputer.org/guides/authentication/internet-identity/)
- [Shared sessions across subdomains](https://docs.internetcomputer.org/guides/authentication/shared-sessions/)
- [Rust CDK](https://docs.internetcomputer.org/languages/rust/)
- [Stable structures](https://docs.internetcomputer.org/languages/rust/stable-structures/)
- [Orthogonal persistence](https://docs.internetcomputer.org/concepts/orthogonal-persistence/)
- [Canisters and resource limits](https://docs.internetcomputer.org/references/resource-limits/)
- [Canister timers](https://docs.internetcomputer.org/concepts/timers/)
- [Inter-canister calls](https://docs.internetcomputer.org/guides/canister-calls/inter-canister-calls/)
- [Inter-canister call security](https://docs.internetcomputer.org/guides/security/inter-canister-calls/)
- [vetKeys](https://docs.internetcomputer.org/concepts/vetkeys/)
- [Data confidentiality and HTTPS outcall security](https://docs.internetcomputer.org/guides/security/https-outcalls/)
- [HTTPS outcalls](https://docs.internetcomputer.org/guides/backends/https-outcalls/)
- [Chain Fusion](https://docs.internetcomputer.org/concepts/chain-fusion/)
- [Ethereum/EVM integration](https://docs.internetcomputer.org/guides/chain-fusion/ethereum/)
- [Frontend frameworks](https://docs.internetcomputer.org/guides/frontends/frameworks/)
- [PocketIC](https://docs.internetcomputer.org/guides/testing/pocket-ic/)
- [Rust canister testing](https://docs.internetcomputer.org/languages/rust/testing/)
- [Cycles](https://docs.internetcomputer.org/concepts/cycles/)

---

**End of PRD**
