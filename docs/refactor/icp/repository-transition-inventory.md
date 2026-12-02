# Repository transition inventory

**Snapshot:** 2 December 2026
**Purpose:** separate the ICP-native target from the existing PostgreSQL/Coolify
candidate, its reusable domain source, and its historical evidence while the
repository transitions. This is an inventory and disposition guide; it does
not approve a deployment change or data/code deletion.

The [ICP-native architecture PRD](../icp-native-architecture-and-implementation-prd.md)
owns the target architecture and roadmap. The
[candidate completion guide](../current-state-and-implementation.md) owns only
the existing candidate's state and evidence. Update this inventory when a
runtime, workflow, or evidence family changes disposition.

## Disposition rules

| Disposition | Meaning |
|---|---|
| **Target** | Build and operate as part of the ICP-native architecture. |
| **Transition runtime** | Maintained while the existing PostgreSQL/Coolify candidate is deployed, needed for rollback, or provides an active acceptance path. |
| **Domain reference** | Reusable semantics, constraints, or behavior that must be mapped and accepted before its implementation can be retired. |
| **Historical evidence** | Dated results and records retained for audit and provenance; do not rewrite them as current state. |
| **Review before retirement** | A candidate for later cleanup. First prove there are no production, migration, rollback, CI, documentation, or domain-parity dependents. |

## Runtime and source inventory

| Repository area | Observed contents | Current disposition | Retirement or migration condition |
|---|---|---|---|
| `icp.yaml`, root `Cargo.toml`/`Cargo.lock`, `rust-toolchain.toml`, `rust/`, `canisters/` | Rust workspace, core and frontend canister recipes, stable-memory identity slice | **Target** | Expand by PRD phase; require upgrade, authorization, and deployment acceptance before production use. |
| `apps/frontend/` | React Control Plane and separate Delphi/Field Collector clients | **Target + transition runtime** | Preserve existing OIDC/Gateway behavior until the ICP routes pass workflow and migration acceptance; then transition route ownership explicitly. |
| `services/` | 1,088 tracked files, mainly Python domain services, Gateway, workers, and adapters | **Domain reference + transition runtime** | Map each capability's inputs, outputs, writes, privacy and lifecycle rules to ICP; retire a module only after replacement parity and caller inventory. |
| `schemas/postgres/` | 747 ordered SQL migrations and projections | **Domain reference + transition runtime** | Keep append-only history while candidate data or rollback depends on it. Map constraints and semantics to the ICP model; do not translate migrations mechanically. |
| `schemas/seeds/`, `schemas/clickhouse/`, `schemas/directus/` | Canonical examples, analytical projections, and optional compatibility schema | **Domain reference / review by feature** | Retain source data semantics and provenance; classify each seed/projection against PRD scope before removing its adapter. |
| `contracts/` | Solidity sources plus 2,981 tracked files under `contracts/lib/`, including vendored EAS contracts | **Domain reference + active build dependency** | Inspect Foundry remappings, license, and CI usage before changing vendoring. Preserve chain semantics and reproducible builds. |
| Root `Dockerfile.kernel*`, `docker-compose.kernel*.yml`, and legacy Compose files | 55 tracked Compose manifests at the repository root after the analytics overlay retired below; 56 tracked Compose files once `deploy/staging/docker-compose.staging.yml` is counted | **Transition runtime + acceptance harness** | Keep while deployment, rollback, acceptance, or CI uses them. Retire only after exact consumers, data volumes, and recovery paths are closed. |
| `extensions/kokonut-hooks/`, `dashboards/directus/`, Directus Compose overlays | Optional Directus compatibility/admin integration | **Transition/reference; feature review required** | The Standard VPS profile does not require Directus. Do not infer that its APIs, hooks, dashboards, or imported data are unused; map callers and capabilities first. |
| `tests/` | 1,026 tracked files covering the candidate, SQL semantics, contracts, and adapters | **Acceptance source** | Keep tests that assert domain behavior. Port acceptance coverage to Rust/PocketIC before retiring the behavior or its last test. |
| `scripts/` | 316 tracked files: 287 at the root, 25 fixtures, 2 shared libraries, and 2 ZITADEL helpers; 205 root filenames begin with `check-` | **Mixed: transition runtime, acceptance, and review** | Trace each script to Makefile, workflow, CLI, docs, or operator use. Remove only after all callers are migrated and a replacement check is in CI. |

### Compose manifest groups

The 55 tracked root-level manifests group as follows. The retired analytics
overlay is not counted in any group: it is the 56th root-level manifest before
its deletion and is absent after it. `deploy/staging/docker-compose.staging.yml`
is also excluded, so the tracked Compose file total is 56, not 55.

| Group | Count | Examples / included families | Disposition |
|---|---:|---|---|
| Legacy, shared, and CI | 8 | `docker-compose.yml`, `docker-compose.prod.yml`, `docker-compose.worker.yml`, `docker-compose.override.yml`, `docker-compose.ci.yml`, `docker-compose.sandbox.yml`, `docker-compose.schema-bootstrap.yml`, `docker-compose.traefik.yml` | Retain while legacy integrations, tests, or recovery use them; the existing base stack is not the ICP target. |
| Kernel profiles and adapters | 25 | Candidate/core/standard/edge; analytics and role overlays; exports/local media/web3; Directus, Metabase, gRPC, MQTT, HTTP sensors, OIDC/ZITADEL, proxy, portability, sensor ML, supervisor | Transition runtime and acceptance harness. Trace selected profile and CI use before retirement. |
| Coolify candidate | 5 | `docker-compose.kernel-coolify.yml` plus build, media, network, and ZITADEL overlays | Preserve while the live Coolify candidate or its rollback path uses them. |
| ARM64/QEMU | 10 | ARM64 base/standard/analytics and Directus, gRPC, HTTP sensor, MQTT, proxy, sensor ML, and ZITADEL overlays | Preserve software portability evidence. Retire only if ARM64 support is explicitly removed from product scope. |
| Disposable recovery | 7 | Recovery base, fixture, sensor, populated-role, database-role, consumer-role, and Directus-role overlays | Keep while candidate recovery and database acceptance checks depend on them. |

An earlier tracked-text literal-name scan found references to 54 of the 55
manifest filenames that existed at that time outside the manifests themselves
and dated build artifacts. The two without a tracked literal caller were
reviewed. Re-running the scan after the analytics-overlay deletion narrows the
set, so treat the counts below as the recorded result of that specific scan
rather than a stable property of the repository.

| Manifest | Source evidence | Disposition |
|---|---|---|
| `docker-compose.kernel-recovery-analytics.yml` (retired) | Dated 12 October 2026; defined a disposable ClickHouse live-sink companion. No tracked launcher, CI, test, runbook, matching image build target, or rollback reference was found. Wasabi reported no known manual use. | **Retired.** It was an unreferenced disposable overlay with no standalone domain logic; ClickHouse-specific implementation is outside the ICP target. Event-delivery and analytics invariants remain mapped to ICP tests below. The row is retained in this table so the removal stays traceable. |
| `docker-compose.kernel-recovery-db-role.yml` | Dated 26 October 2026; defines a disposable PostgreSQL role fixture. Its runner is `scripts/fixtures/kernel-db-runtime-role-check.py`, referenced by this manifest only. Wasabi reported no known manual use. | **Retain for now.** The runner uniquely checks that the runtime login cannot connect to unrelated databases; newer role checks cover provisioning and future-table grants but not this cross-database denial. Port that assertion to current candidate acceptance or ICP security tests before retirement. |

The scan only detects literal tracked-text references. It does not establish
that a file is unused through generated commands, indirect dispatch, local
operator procedures, or external deployment automation. Wasabi reports no
known manual use of either reviewed overlay; this is not proof that external
automation does not exist. The analytics overlay was retired only after its
source-level dependency and domain-value review found no remaining consumer.
The remaining unreferenced manifest is the database-role fixture described
above.

### Script reference scan

A literal-path scan across tracked Makefile, workflow, documentation, test,
service, app, and deployment files found 55 tracked paths under `scripts/`
without an exact `scripts/<file>` reference at the time it was run. One is
`scripts/README.md`; the other 54 are scripts or fixtures. A second basename
scan found at least one tracked-text mention for 25 of the 55 paths and no
basename mention for 30. Some of the mentions are only in `scripts/README.md`
or other documentation, so they do not count as functional callers.

That figure is not exactly reproducible from the tracked tree as it stands. A
repeat of the scan (all tracked text files with `scripts/` excluded as a
haystack, exact `scripts/<path>` literal match, `docs/refactor/builds`
included) returned 48 unreferenced paths rather than 55. The difference is
scan-corpus scope, not repository change: the recorded number depends on which
non-script files count as a haystack. Treat the list below as a review queue
and re-run the scan before relying on any individual entry; do not cite 55 as a
current measurement. Dynamic module dispatch, generated commands, local
operator procedures, and external automation are outside these scans. No entry
is classified as dead code from this evidence alone.

```text
scripts/README.md
scripts/baserow_reconciliation_apply.py
scripts/bootstrap-optional-roles.sql
scripts/check-analytics-event-aggregation-disposable.py
scripts/check-clickhouse-outbox-operator-disposable.py
scripts/check-clickhouse-retention-disposable.py
scripts/check-environmental-baseline-capture-disposable.py
scripts/check-extension-learning-writes-disposable.py
scripts/check-farm-activity-operations-disposable.py
scripts/check-farm-activity-workflow-event-acl-disposable.py
scripts/check-farm-task-framework-step-scope-disposable.py
scripts/check-forecast-resource-location-scope-disposable.py
scripts/check-gateway-tenant-context-disposable.py
scripts/check-governance-proposal-lineage-created-at-disposable.py
scripts/check-governance-tension-created-at-disposable.py
scripts/check-governance-tension-location-actions-disposable.py
scripts/check-image-digests.sh
scripts/check-isolated-worker-runtime-write-boundary-disposable.py
scripts/check-landscape-capture-disposable.py
scripts/check-metric-value-kernel-disposable.py
scripts/check-mobile-credential-functions-disposable.py
scripts/check-nutrient-input-cost-currency-disposable.py
scripts/check-operator-tenant-context-disposable.py
scripts/check-price-observation-worker-disposable.py
scripts/check-prm-portfolio-metric-scope-disposable.py
scripts/check-procurement-supplier-comparison-disposable.py
scripts/check-public-ebf-scorecard-runtime-boundary-disposable.py
scripts/check-python-runtime.py
scripts/check-quality-grade-runtime-boundary-disposable.py
scripts/check-report-generator-readonly-disposable.py
scripts/check-revenue-stream-location-join-disposable.py
scripts/check-solution-lifecycle-runtime-boundary-disposable.py
scripts/check-tenant-owner-transfer-disposable.py
scripts/check-thesaurus-runtime-boundary-disposable.py
scripts/check-time-delay-runtime-boundary-disposable.py
scripts/directus_permission_snapshot.py
scripts/fixtures/directus-role-disposable-check.py
scripts/fixtures/kernel-metabase-content-inventory.py
scripts/fixtures/kernel-recovery-authorization.sql
scripts/fixtures/kernel-recovery-canonical-sensor-checks.py
scripts/fixtures/kernel-recovery-event-checks.py
scripts/fixtures/kernel-recovery-legacy-schema-grants.sql
scripts/fixtures/kernel-recovery-live-outbox-checks.py
scripts/fixtures/kernel-recovery-media.sql
scripts/fixtures/kernel-recovery-outbox-audit-checks.py
scripts/fixtures/kernel-recovery-sensor-backfill.sql
scripts/fixtures/kernel-recovery-work.sql
scripts/fixtures/saved-reporting-reader-disposable-check.py
scripts/fork-rehearsal.sh
scripts/generate_ml_anomaly_runtime_lock.py
scripts/kernel-restore-role-prerequisites.sql
scripts/lib/backup_manifest.py
scripts/setup.sh
scripts/verify-upgrade.sh
scripts/zitadel/prepare-bootstrap.sh
```

### Source-level disposition of the 55 paths

The exact-path list is a review queue, not a list of unused files. Some
callers import Python modules without the `.py` suffix, invoke helpers through
another script, or refer to SQL fixtures from Compose. Source inspection groups
the paths as follows:

| Group | Count | Dependency and value found | Disposition |
|---|---:|---|---|
| PostgreSQL disposable acceptance checks | 30 | Exercise migration-backed location scope, lifecycle, ACL, provider, reporting, and retention rules against synthetic databases. The README classifies them as isolated acceptance; no direct GitHub workflow caller was found. | Keep the domain assertions. Map each to ICP/PocketIC acceptance or explicitly retain it as candidate-only evidence before retiring the script. |
| General CI guards | 2 | `check-image-digests.sh` is invoked by `run-github-ci.sh`; `check-python-runtime.py` is invoked by both CI check and preflight scripts. | Retain while candidate images and Python services remain in CI. Replace their coverage before changing the required candidate checks. |
| Recovery fixture assets | 9 | Synthetic authorization, sensor, event/outbox, media, grant, backfill, and work fixtures preserve recovery scenarios. Several are read by guarded recovery launchers, runbooks, or Compose mounts. | Retain with the candidate recovery path. Port the recovery contract and evidence before removing its last fixture or launcher. |
| Compatibility, role, and reporting helpers | 5 | Baserow reconciliation is imported by tests; optional-role SQL is used by migration/bootstrap commands, tests, and schema checks; Directus permission snapshots are imported by tests/checks; Directus and saved-reporting scripts support isolated adapter acceptance. | Retain until import/data reconciliation, optional-role behavior, and adapter permissions are mapped to the ICP target or formally declared out of scope. |
| Operational, backup, upgrade, and developer helpers | 9 | Includes `scripts/README.md`, Metabase inventory, fork rehearsal, ML lock generation, restore-role prerequisites, backup-manifest helpers, first-run/sandbox setup, upgrade verification, and ZITADEL bootstrap. Several are called by backup/upgrade/compile/sandbox scripts, tests, or Compose. | Keep active operations and security helpers. Review the manual fork rehearsal and developer-only helpers against current feature scope; keep backup and restore prerequisites with the candidate. |

Concrete tracked callers include `services/migration/cli.py`, `seed.sh`, and
`verify-clean-bootstrap.sh` for optional-role bootstrap; backup and verification
scripts plus tests for `scripts/lib/backup_manifest.py`; the upgrade flow and
tests for `verify-upgrade.sh`; sandbox setup for `setup.sh`; tests/checks for
the Baserow and Directus permission modules; restore checks/tests for
`kernel-restore-role-prerequisites.sql`; and Compose/guarded-launcher references
for ZITADEL and recovery fixtures. These links explain why an exact-path miss
cannot be treated as a safe deletion signal.

#### Candidate acceptance checks mapped to ICP tests

These are planned test cases, not evidence of existing ICP behavior. The Rust
workspace has unit tests for `kokonut-policy` and PocketIC canister tests for
install, caller identity, cross-tenant denial, idempotency and upgrade
persistence, run by `.github/workflows/icp-foundation.yml` through
`scripts/ci-icp-pocket-ic.sh`. Every row below still remains uncovered: none of
the listed domain capabilities is implemented yet, so there is nothing for
these tests to assert against.

| Candidate check | ICP target | Required ICP test assertion |
|---|---|---|
| `check-analytics-event-aggregation-disposable.py` | Phase 6 analytics/reporting; ICP-13 event delivery | Replaying events produces one deterministic aggregate per scope and does not mix organizations or locations. |
| `check-clickhouse-outbox-operator-disposable.py` | ICP-13 durable outbox; external sink adapter | Only the authorized dispatcher can claim/ack events; duplicate delivery is idempotent and sink failure remains retryable. ClickHouse-specific SQL is replaceable. |
| `check-clickhouse-retention-disposable.py` | Phase 6 analytics; ICP-14 operations/recovery | No data is pruned without an approved retention policy; retention respects legal holds and recovery checkpoints. ClickHouse DDL is not the target contract. |
| `check-environmental-baseline-capture-disposable.py` | ICP-07 registry; ICP-09 field/evidence workflow | Baselines bind to the correct farm/location, record source and capture time, and preserve submitted evidence immutably. |
| `check-extension-learning-writes-disposable.py` | Phase 6 domain expansion; ICP-06 policy and ICP-13 workflow | An extension-learning write is caller-authorized, location-scoped, auditable, and cannot bypass the governed state transition. |
| `check-farm-activity-operations-disposable.py` | ICP-09 Adelphi field workflow | Activity drafts validate units and parent relationships, stay location-scoped, and require distinct submit/review/publish decisions. |
| `check-farm-activity-workflow-event-acl-disposable.py` | ICP-09 lifecycle; ICP-13 audit/outbox | Lifecycle events are append-only, actor-attributed, ordered, and emitted once with the accepted state transition. |
| `check-farm-task-framework-step-scope-disposable.py` | ICP-09 field workflow; ICP-13 durable tasks | A task step cannot be read or advanced outside its organization/location scope; retries do not duplicate effects. |
| `check-forecast-resource-location-scope-disposable.py` | ICP-07 geography; Phase 6 provider adapters | Forecast/resource results retain source and location lineage and cannot be attached to a different authorized location. |
| `check-gateway-tenant-context-disposable.py` | ICP-06 identity/policy; Phase 1 cross-tenant denial | Authorization derives from the caller principal and membership; caller-supplied tenant context cannot grant access. |
| `check-governance-proposal-lineage-created-at-disposable.py` | Phase 5 governance; ICP-13 audit/workflow | Proposal lineage uses immutable creation/order metadata and records each authorized transition. |
| `check-governance-tension-created-at-disposable.py` | Phase 5 governance; ICP-13 audit/workflow | Tension ordering and lineage remain stable across updates and cannot be rewritten by an unauthorized actor. |
| `check-governance-tension-location-actions-disposable.py` | Phase 5 governance; ICP-06 scope policy | Tension actions require the correct location authority, preserve actor/reason evidence, and reject cross-location actions. |
| `check-isolated-worker-runtime-write-boundary-disposable.py` | ICP-13 workflow/outbox; ICP-14 service operations | Background delivery has a bounded identity and cannot mutate unrelated domain state; denied writes leave the event available for safe handling. |
| `check-landscape-capture-disposable.py` | ICP-07 geography; ICP-09 evidence capture | Landscape observations preserve geometry validity, farm/location lineage, provenance, and immutable source evidence. |
| `check-metric-value-kernel-disposable.py` | ICP-10 Rust metric engine; Phase 3 | Versioned formulas produce deterministic expected outputs; computed values start unverified and require human review before publication. |
| `check-mobile-credential-functions-disposable.py` | ICP-05/06 identity; ICP-09 Field Collector | Device credentials are bound to a principal, device, consent and allowed location; revocation and replay denial work offline-to-sync. |
| `check-nutrient-input-cost-currency-disposable.py` | ICP-10 metrics; Phase 6 finance | Quantity, unit, currency, conversion basis and rounding are explicit and deterministic; invalid or cross-currency totals are rejected. |
| `check-operator-tenant-context-disposable.py` | ICP-06 identity/policy; Phase 1 | An operator’s membership and resource grants, not request fields or email, determine tenant access. |
| `check-price-observation-worker-disposable.py` | ICP-13 workflow; ICP-16 external providers | Provider observations are attributable, bounded, idempotent and location/tenant-safe; provider failure cannot create a verified value. |
| `check-prm-portfolio-metric-scope-disposable.py` | ICP-10 metrics; Phase 6 portfolio/reporting | Portfolio aggregates include only authorized member scopes and preserve formula/version provenance. |
| `check-procurement-supplier-comparison-disposable.py` | Phase 6 financial/domain expansion | Supplier comparisons use validated, versioned inputs and expose only authorized records; comparison output remains advisory until reviewed. |
| `check-public-ebf-scorecard-runtime-boundary-disposable.py` | ICP-10 public projection; ICP-08 privacy | Public scorecards expose only explicitly approved fields and verified claims; private source values and consent signals remain hidden. |
| `check-quality-grade-runtime-boundary-disposable.py` | Phase 6 traceability; ICP-08 evidence | Quality grades link to scoped evidence and review history; only approved projections become public. |
| `check-report-generator-readonly-disposable.py` | Phase 6 reporting; ICP-10 metrics | Report generation reads a stable authorized snapshot and cannot mutate canonical records or lifecycle state. |
| `check-revenue-stream-location-join-disposable.py` | ICP-07 relationships; Phase 6 finance | Revenue joins follow explicit farm/location relationships and reject a crop cycle or stream from another scope. |
| `check-solution-lifecycle-runtime-boundary-disposable.py` | Phase 5 supervised agents; ICP-13 workflow | Solution lifecycle writes are capability-bounded, idempotent, actor-attributed, and cannot self-approve or publish. |
| `check-tenant-owner-transfer-disposable.py` | ICP-06 organization membership; Phase 1 | Owner transfer is authorized, atomic, auditable, and leaves exactly the intended active owner/membership state. |
| `check-thesaurus-runtime-boundary-disposable.py` | Phase 6 canonical domain vocabulary; ICP-06 policy | Vocabulary reads/writes follow explicit authority; unauthorized edits cannot alter canonical terms or existing record meaning. |
| `check-time-delay-runtime-boundary-disposable.py` | ICP-13 durable workflows/timers; Phase 5 | Delayed actions survive upgrades/restarts, honor due-time and authorization checks, and cannot repeat their effect. |

This map preserves the invariant while allowing PostgreSQL ACLs, ClickHouse
queries, and worker processes to be replaced. The corresponding ICP assertions
should be added with the relevant feature epic; they should not all be forced
into the identity foundation tranche.

#### Manual-use review

Repository evidence confirms the two unreferenced Compose files are dated
recovery fixtures. Wasabi reported no known manual use of either overlay,
`fork-rehearsal.sh`, or checks documented only in `scripts/README.md`. The
repository cannot establish whether untracked automation exists. One proven
orphan, the analytics overlay, has been removed; keep the database-role
overlay until its unique cross-database connection denial is covered elsewhere.
Keep README-only acceptance checks until their domain assertions have ICP test
coverage or are explicitly retired with the candidate.

The tracked inventory contains 2,230 files under `docs/refactor/`, including
2,042 build/evidence artifacts and 170 Markdown files. The dated records remain
historical. The current-state guide and this ICP transition inventory provide
navigation; old snapshots do not establish the present candidate state.

## Workflow inventory

| Workflow | Current role | Disposition |
|---|---|---|
| `.github/workflows/ci.yml` | Required source, integration, and Kernel image gates for the existing candidate | **Transition gate.** Keep until ICP coverage replaces the relevant required checks and branch-protection requirements are deliberately updated. |
| `.github/workflows/security.yml` | Secret scanning and security checks on pushes/PRs, schedule, and manual dispatch | **Retain.** Keep as a repository-wide control; update its path coverage if new ICP security surfaces need dedicated scanning. |
| `.github/workflows/icp-foundation.yml` | Rust wasm, frontend, and generated Candid binding checks | **Target gate.** Make required only after its first green run and after branch protection is reviewed. |
| `.github/workflows/deploy-production.yml` | Manually gated PostgreSQL/Coolify production deploy from `main` | **Transition runtime; high review priority.** Confirm whether the production host and deployment remain intended before any use or retirement. |
| `.github/workflows/deploy-staging.yml` | Manual staging workflow; currently hard-disabled by `DEPLOY_STAGING_ENABLED=no` | **Review before retirement.** Keep disabled until the ICP staging design and operator ownership are established. |
| `.github/workflows/publish-kernel-images.yml`, `publish-kernel-postgis-base.yml` | Manually authorized Kernel image publication | **Transition release tooling.** Retire after no candidate deployment, rollback, or supported installation depends on these images. |

Workflow triggers and source do not prove an environment is deployed. Confirm
live usage and protected branch requirements before changing a workflow.

## Documentation and evidence

- **Target architecture:** `docs/refactor/icp-native-architecture-and-implementation-prd.md`.
- **ICP implementation status:** `docs/refactor/icp/README.md` and its ADRs.
- **Existing candidate state:** `docs/refactor/current-state-and-implementation.md`; its G1–G7 finish line is candidate-only.
- **Candidate operations and profiles:** `docs/refactor/standard-profile.md`, `profile-selection.md`, `kernel-candidate.md`, deployment, migration, and recovery runbooks. Keep them labeled as candidate procedures while they are still used.
- **Recently scope-labeled entry guides:** root `README.md`, `docs/architecture.md`, `docs/deployment.md`, `docs/deployment-topology.md`, `docs/gateway.md`, `docs/user-guide.md`, `docs/operator-guide.md`, `docs/platform-integrity.md`, `docs/migrations.md`, and `apps/frontend/README.md` now distinguish ICP target direction from existing candidate behavior.
- **Historical acceptance:** `docs/refactor/builds/` contains 2,042 tracked artifacts; other date-stamped audit, CI, provider, candidate, and rollout records also preserve provenance. Keep snapshots immutable and link them from their owning ledger.
- **Superseded or local material:** root `PRD.md` and `Kokonut-Kernel-Architecture-Refactor-Implementation-Plan.md` are ignored by Git in this checkout. Treat them as local material and do not edit or delete them during tracked-repository cleanup.
- **Remaining guide pass:** review the other `docs/refactor/*.md` files and domain guides for links or statements that elevate candidate deployment rules to target architecture. Preserve capability contracts and acceptance history while correcting scope and pointers.

## Cleanup sequence

1. Static exact-path, basename, and Compose filename scans, source-level script
   classification, and the manual-use question are complete. Wasabi reports no
   known manual use of the reviewed assets. The analytics recovery overlay is
   retired. Map the 30 candidate acceptance checks to ICP tests before
   proposing their retirement; treat README-only mentions as documentation,
   not execution callers.
2. Keep candidate deployment and security workflows operational while ICP
   foundation acceptance is established; review required branch checks before
   changing the release path.
3. For each domain capability selected by the PRD, record the legacy source
   contract, ICP implementation, parity evidence, and the candidate dependency
   that can be retired after acceptance.
4. Review large vendored or generated trees individually. Confirm licensing,
   reproducible regeneration, downstream imports, and release use before
   reducing tracked files.
5. Remove or archive candidate-only runtime assets only after candidate
   migration, rollback, backup/restore, and owner decisions permit it. Preserve
   migration history and dated evidence.

Other than the explicitly recorded analytics recovery-overlay retirement, no
code, workflow, migration, or evidence archive is approved for deletion by
this inventory. It records current usage and the proof required to make later
cleanup safe.
