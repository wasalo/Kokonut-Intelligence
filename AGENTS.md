# Repository Guidelines

## Source of truth and status

- For the target architecture and roadmap, start with [docs/refactor/icp-native-architecture-and-implementation-prd.md](docs/refactor/icp-native-architecture-and-implementation-prd.md). The [candidate completion guide](docs/refactor/current-state-and-implementation.md) tracks only the existing PostgreSQL/Coolify candidate; [docs/refactor/README.md](docs/refactor/README.md) maps both. `progress.md` is historical.
- Update only the current-state guide for execution status and completion gates. Do not treat old evidence as current deployment state.
- Distinguish legacy compatibility, Kernel source behavior, disposable/test acceptance, candidate rollout, and production acceptance. The repository still contains both a legacy Compose stack and the isolated Kernel candidate.
- This file is deliberately a short process and architecture summary. Per-feature candidate-era rules that were removed from it (Delphi facilitation, simulation scope limits, persuasive-technology guardrails, credit capacity, exact CLI invocations, the modelling-output catalogue) are retained verbatim in [docs/refactor/agents-domain-rules-reference.md](docs/refactor/agents-domain-rules-reference.md). Read that before changing those features; where the two disagree, this file wins.

## Contribution workflow

- Feature work follows branch → PR → merge through develop. Start from current develop and use feat/, fix/, or chore/ branches. Never push directly to develop or main. Fetch before you branch or merge; a stale local `develop` produces wrong divergence decisions.
- Require CI and Security checks and independent review before merging. Merge through GitHub with the repository's required linear history. Promote releases from develop to main through a reviewed PR.
- Hotfixes branch from main, use a reviewed PR to main, and are forward-merged to develop.
- `main` and `develop` are the long-lived branches. Every other branch is a
  feature or temporary branch and is not. `main` and `develop` are never deleted,
  by anyone, by any tooling.
- Delete the local branch once its pull request merges. GitHub already deletes the
  remote head branch (`delete_branch_on_merge`); `make clean-branches` reports and
  `make clean-branches-apply` deletes, and only for branches it can prove are merged.
  A squash merge rewrites the commit, so ancestry alone misses most merged branches:
  the check also asks GitHub. A branch it cannot prove merged is never deleted.

### Increment policy

A 339-commit, 531-file PR produced a merge that could only be diagnosed by trial; see [the repository rules assessment](docs/refactor/icp/repository-rules-assessment.md). Keep increments small:

- One concern per PR. If the description needs "and" to join two unrelated changes, split them.
- Keep a change set small enough to review in one sitting.
- No invented size limits. A numeric budget is a decision its owner records here; an assistant must not introduce one.
- Credential rotations always get their own PR, however small the diff, so they stay findable in `git log`.
- A storage-layout change, a new SQL migration and an authorization change each carry their own PR and their own test evidence.
- Keep the PR description current. A description of previous scope is a defect.
- Update the evidence ledger in the same PR that changes the evidence, citing the exact run IDs for the exact head. Never repoint a run ID at a different commit.
- Gall's law applies to this repository: a system that works grew from a system that worked. Prefer the smallest change that closes the issue in front of you.

## Architecture

The ICP-native PRD is the target architecture. The PostgreSQL/Coolify Kernel rules below apply only when maintaining the existing candidate or its legacy compatibility stack; they do not set the future architecture.

- PostgreSQL/PostGIS is the canonical operational store. The native application layer is the Kokonut Gateway and Python services.
- Directus is an optional compatibility/admin adapter; do not make it required by the Kernel API. ClickHouse is an optional analytical projection; PostgreSQL remains the source of truth. Metabase is optional.
- Standard runs API and general worker separately with kokonut_runtime and kokonut_worker_runtime logins. The worker currently inherits runtime ACLs; this improves identity attribution but does not narrow grants or close C1. Do not narrow grants until caller cohorts are reviewed. Keep source, test, and candidate evidence distinct.
- Standard’s supervisor launches the Gateway as a child. Preserve its configured PG_* connection while filtering unrelated worker DSNs/credentials. Do not pass the isolated-worker deny marker to the API child.
- The Coolify Compose renderer must not backfill blank sensitive-key placeholders across services. Preserve explicit overlay mappings. Raw API/worker runtime passwords belong only on the one-shot runtime-role-bootstrap; long-lived services receive their PG_PASSWORD values.
- Isolated subprocesses set KOKONUT_DENY_SHARED_DATABASE=true. Dotenv and shared connectors must honor it even if no dedicated identity is configured. Never pass shared credentials to isolated children or weaken this boundary. Isolated event, freshness, notification, and ClickHouse outbox paths use dedicated migration-backed identities and fail closed when not configured; do not fall back to shared-runtime writes.
- Runtime-role bootstrap may apply broad legacy compatibility grants only to a newly created role or a fresh migration placeholder explicitly marked for first provisioning. It must not widen an existing unmarked role or grant future relations on reprovision. Existing broad grants are not removed by this safeguard; C1 stays open pending reviewed caller migration.
- Standard may compose Edge settings with the profile planner’s standard --edge option. This is source-level support, not physical edge or production acceptance. See [docs/refactor/standard-profile.md](docs/refactor/standard-profile.md).
- The durable database-backed scheduler/worker is the owned orchestration path. Redis, Prefect, Mosquitto, gRPC, and Caddy are optional/replaceable adapters or overlays; demonstrate replacement before retiring a service.
- Python services live under services/; PostgreSQL schemas under schemas/postgres/; seeds under schemas/seeds/; Directus hooks under extensions/kokonut-hooks/; Solidity contracts under contracts/.

### ICP canister Wasm limits and repository budget

- The `kokonut_core` Wasm budget enforced by `scripts/check_icp_contract.py` is a repository self-imposed safety gate, not an ICP protocol limit. The owner set it to **8192 KiB** on 28 December 2026 (previously 5120 KiB, raised from 4096 KiB on 21 December 2026); changing a numeric budget requires an explicit owner decision recorded here and in [wasm-opt-packaging.md](docs/refactor/icp/wasm-opt-packaging.md). The 28 December decision followed the #499 reviewed-head core manifest measurement of 5,239,663 bytes (5116.9 KiB, 3.1 KiB headroom under the prior 5120 KiB budget) and a compact Harvest summary source-method attempt measuring 5,245,758 bytes locally (5122.8 KiB).
- Current official ICP limits (checked 21 December 2026 against [ICP resource limits](https://docs.internetcomputer.org/references/resource-limits)): 100 MiB Wasm total per canister, 12 MiB code section, 1 MiB custom sections across at most 16 sections, 50,000 declared functions, 1,000 globals, 1,000,000 instructions per function body, 1,000 exported update/query/composite methods, and 20,000 combined characters across exported method names. Re-check the current official docs before changing limits or planning large canisters.
- Uploading via `install_code` is also subject to the 2 MiB ingress message payload limit (3.5 MiB on the NNS subnet); modules larger than 2 MiB require gzip upload or chunked installation (`upload_chunk` in up to 1 MiB chunks plus `install_chunked_code`; current `icp` CLI chunks automatically above 2 MiB). Same-subnet inter-canister request payloads are limited to 10 MiB. These protocol limits are separate from the repository budget. See [Large Wasm modules](https://docs.internetcomputer.org/guides/canister-management/large-wasm/).

## Existing candidate database, data, and lifecycle integrity

The migration and SQL rules here govern the PostgreSQL/Coolify candidate during transition. The ICP-native implementation uses its own Candid and stable-memory versioning rules as documented in the ICP PRD.

- Migrations are ordered and checksummed. Never edit an applied migration or bypass drift detection; add a migration and preserve transactional failure behavior.
- Keep runtime-role policy aligned across migrations, reprovisioning, ACL/source reports, and disposable acceptance. Aggregate privilege counts measure reach/review coverage, not confirmed leaks. Source absence alone is not grounds to revoke a grant; use the current C1 evidence and reviewed caller map.
- Gateway routes are protected by default. Public access requires an explicit resource/action/public policy and authorization tests. Unknown routes remain protected.
- Preserve durable scheduler leases, idempotency, bounded retries, event/notification delivery state, and explicit dead-letter replay/disposal.
- Use governed lifecycle states draft, submitted, verified, published; rejected is for rework/exception paths. Keep payment, attestation, and domain state in separate fields.
- Metrics computation creates draft, unverified values. Human verification is a separate action. Agents and advisory systems may draft/submit/reject their outputs but must not verify or publish; high-risk actions require logged human approval. Preserve consent, privacy, evidence, and independent-review boundaries.
- Credit writes preserve batch/account custody and supply invariants. Retirement reserves quantity atomically and requires independent human confirmation before final balance mutation or certificate use.
- ClickHouse automated TTL pruning stays disabled until an owner-approved configurable retention policy accounts for jurisdiction and legal holds. Validate no-prune bootstrap/replay with scripts/check-clickhouse-retention-disposable.py.
- Seeds must be idempotent and correct stale canonical metadata on conflict. PostgreSQL seed/schema commands must fail on SQL errors (psql ON_ERROR_STOP=1); never hide failures with || true.

## Security and operations

- Never print, copy, or commit plaintext secrets from .env. Keep secret values in SOPS or approved secret stores; never commit private keys. Rotate exposed credentials and have an operator scrub history. Run scripts/check-tracked-secrets.sh before committing.
- Keep database services private in base Compose and use Compose service names. Do not publish host ports unless an explicit override requires them. Do not weaken Docker socket permissions to bypass sandbox restrictions; use the approved host-access path for Docker commands.
- Isolate service tiers with Compose networks. Directus accountability comes from server meta.accountability, never client payload fields. Gateway API keys are scope-enforced and fail closed; compare service keys in constant time.
- CORS is explicit and empty by default for Gateway; ignore wildcard origins. Same-origin clients need no CORS entry.
- Operational Python modules use services.common.logging.get_logger; CLI modules may print user-facing output. Retries catch transient network/timeout/connection errors only, with bounded backoff; do not retry validation or interrupt exceptions.
- ClickHouse HTTP inserts must validate interpolated values before SQL construction. Use parameterized SQL elsewhere.
- Validate feature/security changes with focused tests and the relevant disposable checks. CI’s required aggregate includes preflight, source/security/static/contract, database integration, and image gates; a run that skips mandatory gates is not passing. See [docs/ci.md](docs/ci.md).

## Governance and domain constraints

- Governance adapters are read-first. Baal/Moloch v3 exposes on-chain state only; transaction submission, execution, ragequit, or shaman calls require a human-approved flow under services/agents/safety.py. Preserve the separate legacy Moloch v2 query path; never point it at Baal contracts.
- Verify live chain state and addresses before deployment claims. Celo is the configured primary EAS target. Keep private evidence off-chain; publish hashes/CIDs/UIDs, chain labels, transaction hashes, and timestamps only. Resolver ownership and protocol constants are defined in source; do not guess or silently change them.
- Kokonut Adelphi (kokonut-adelphi) is the canonical pilot farm; do not restore Kisumu as the source of truth. Colony is the Guild execution/reputation layer; Gnosis Moloch remains treasury governance. Agent identity, x402/ERC-8004 payments, escrow, and reputation are external to Kokonut-Agentic-Marketplace.
- Public feedback requires explicit public consent, published status, and a non-empty public summary. Never expose raw private feedback or no-consent signals. Public metric/impact claims require their defined verification and evidence maturity. See source schemas and current domain docs for exact rules.
- Prefer the smallest schema/code change that fixes the issue. Document agent inputs, outputs, writes, and risk before adding capabilities. Use OpenZeppelin patterns for Solidity; run forge test and forge fmt for contract changes.

## CLI and useful checks

- Prefer the unified CLI: python3 -m services.cli --help; service subcommands forward to existing CLIs. New commands should use services/common/cli.py helpers: run(), print_json(), and context-managed get_connection().
- Run the local CI suite with ./scripts/ci-check.sh or make ci. Use ./scripts/verify-platform.sh for platform definition-of-done checks. See docs/ci.md for workflow distinctions and diagnostics.
- Kernel/refactor checks include scripts/check-requirement-groups.py, scripts/check-provider-boundaries.py, worker boundary inventory scripts, disposable migration/ACL checks, and scripts/check-kernel-standard-recovery-disposable.py. Consult this file’s history only when needed; current commands and scope are in repository docs and script help.
- Use Compose service names database and clickhouse; do not rely on generated container names. Before starting Directus from a fresh checkout, build its ignored hooks artifact with make hooks-build.

## Deployment

- Every Compose project on a shared host must pin its project name; never derive it from the directory name. See docs/deployment-topology.md for environments and host ports.
- The Standard VPS profile may coexist with other containerized applications; dedicated resources are a capacity choice, not a universal install requirement. Keep the selected profile’s optional services off unless explicitly enabled.
- Staging uses deploy/scripts/deploy-staging.sh and SOPS+age. Production uses deploy/scripts/deploy-production.sh, requires DEPLOY_CONFIRM=yes, takes a backup checkpoint first, and does not auto-rollback; follow its printed rollback procedure after a failed health check.
- Plaintext deploy environment files are gitignored; only encrypted SOPS variants are committed.
