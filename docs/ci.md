# CI gates

The active workflow is `.github/workflows/ci.yml`. It runs on pull requests and
pushes targeting `main` and `develop`, plus manual dispatch. All jobs use
GitHub-hosted `ubuntu-24.04`; the database-backed integration job uses the
isolated Compose project `ki-ci` and runner-local high ports.

The workflow has dependency-free preflight followed by three gates:

| Job | What it checks | Limit |
|---|---|---:|
| `preflight` | Release-input hashes and fast source inventories before expensive work starts. | 10 minutes |
| `source-checks` | Ruff security scan, Python dependency audit, fast-fail imports/CLI/hooks, Cloudflare health-monitor state-machine tests, static analysis, Solidity, and Directus hook tests through `scripts/run-github-ci.sh --source-only`. | 45 minutes |
| `integration-ci` | Strict database-backed integration and full test checks through `scripts/run-github-ci.sh --integration-only`; PostgreSQL, ClickHouse, and related services run under `ki-ci`. | 90 minutes |
| `kernel-image` | Locked AMD64 and ARM64 Kernel image builds and image checks. | 45 minutes |

The source, integration, and image jobs run in parallel after preflight. The
required `CI / ci` status is an aggregate that waits for preflight and every
gate, then fails if any result is not `success`. This keeps the status check
stable while exposing the failing stage directly. CI builds test images and
does not publish or deploy them.

CI is fail-closed: missing required tools, database connectivity failures,
missing schema objects, and infrastructure-related skips do not count as
successful acceptance. Review the workflow and scripts for exact tool versions
and current job steps rather than relying on a copied list here.

### Dependency audit exception

The `source-checks` job runs `pip-audit` against the application interpreter and
site-packages. One owner-approved temporary exception is configured in
`scripts/run-github-ci.sh`: `--ignore-vuln GHSA-rr9w-vmjp-9cg9`
(CVE-2026-137940, Pillow ImageMath integer division/modulo crash). Pillow
13.0.0 is the latest release and the advisory lists no fixed version; Pillow is
pulled transitively via matplotlib/prophet. The exception is scoped to that
single advisory and must be removed once a fixed Pillow release is adopted; all
other advisories remain blocking and `requirements.txt` is unchanged.

### Finding logs and failure diagnostics

Every run exposes per-job, per-step logs in the GitHub Actions run page. Open
the failed job and expand the failed step first. On failure, the workflow also
uploads `kokonut-ci-compose-diagnostics` for integration failures and
`kokonut-ci-source-diagnostics` for source-check failures; these artifacts are
retained for seven days. Artifacts supplement the step logs and may not include
the underlying database diagnostic when a wrapper reports only a `psql` exit
status.

For a strict local host-side run, use:

```bash
./scripts/verify-local-test-suite.sh
```

This uses the CI-only Compose override to publish PostgreSQL/ClickHouse on
loopback high ports for tests running on the host. The base Compose configuration
keeps the databases private. `scripts/ci-check.sh` and `make ci` are repository
commands; they may start or use the legacy integration stack and are not a
Kernel candidate deployment command.

`./scripts/ci-check.sh` is the fast-fail local check, not the complete hosted
workflow. For local source-only or integration-only runs, use the corresponding
`--source-only` or `--integration-only` mode of
`scripts/run-github-ci.sh`; review that script before running because the
integration mode starts and removes its isolated Compose resources.

The shared static-analysis gate is `scripts/static-analysis.sh`: Slither scans
Solidity and Semgrep applies the configured Python rule packs. Foundry format,
build, and contract tests run as a separate source-check phase. The CI no
longer installs Aderyn: Cyfrin withdrew its published binaries and package
artifacts on 13 November 2026, so the pinned installer became unavailable
([release notice](https://github.com/Cyfrin/aderyn/releases/tag/aderyn-v0.6.8)).
Required GitHub status checks and rulesets are repository controls, not
inferred from a local pass. Workflow triggers, deployment workflows, and
protection setup are documented in [GitHub Actions](github-actions.md).

Foundry dependencies are committed vendor trees under `contracts/lib/`, not
Git submodules. Their exact revisions are pinned in `contracts/foundry.lock`.

## Required checks and merge method

The required status contexts on `main` and `develop` are:

| Context | Workflow |
|---|---|
| `CI / ci` | `.github/workflows/ci.yml`, an aggregate over preflight, source checks, integration and Kernel image |
| `Security / gitleaks` | `.github/workflows/security.yml` |

`ICP foundation / source-build` (`.github/workflows/icp-foundation.yml`) passed
its first green run at `cab9f19b` on 2 December 2026 and is **not yet a required
context**. Adding it is tracked in the
[repository rules assessment](refactor/icp/repository-rules-assessment.md).

### Merge method

Choose the method from what GitHub will actually accept, not from the list of
enabled methods:

- **`rebase` is refused** when the PR head already contains the base head. GitHub
  reports `This branch can't be rebased` because there are no commits to replay.
  This is the normal case for a branch that has not diverged from `develop`.
- **`merge` (merge commit) is refused** because `required_linear_history` is
  enabled.
- **`squash` is the only method that reliably succeeds** in the current
  configuration.

If `gh pr merge` reports `the base branch policy prohibits the merge`, it does
not name the unmet requirement. Read the cause from the REST error instead of
guessing:

~~~~bash
gh api -X PUT repos/<owner>/<repo>/pulls/<n>/merge -f merge_method=rebase
~~~~

A green, approved PR that is still `BLOCKED` is usually a merge-method
incompatibility, not a missing gate.

### Bypass actors

The `Main and develop branch protection` ruleset declares bypass actors with
`bypass_mode: always`, which waives the `pull_request` and
`required_status_checks` rules for those accounts. A direct push to `develop` or
`main` by such an account succeeds and GitHub records
`Bypassed rule violations`. Do not treat a protected branch as unreachable
because it is protected; verify the bypass configuration when it matters.

## Gate parity with the ICP roadmap

The pipeline grew before the ICP target existed, so most of its runtime is spent
on the PostgreSQL/Coolify candidate. Measured wall-clock on run `46960807298`:

| Job | Duration | Surface it covers |
|---|---:|---|
| `preflight` | 35s | Release-input hashes, generated inventories, change-scope classification |
| `gitleaks` | 31s | Repository-wide secret scan |
| `source-build` (`ICP foundation`) | 3m09s | Rust workspace, wasm, Candid drift, PocketIC |
| `source-checks` | 3m29s | Ruff security scan, Python audit, imports/CLI/hooks, static analysis, Solidity, Directus hooks |
| `kernel-image` | 20m42s | AMD64/ARM64 **candidate** Kernel images |
| `integration-ci` | 42m42s | PostgreSQL/PostGIS, ClickHouse, Redis, Directus, Gateway, gRPC — **candidate** runtime |

`integration-ci` and `kernel-image` are 63 minutes of the critical path and both
exercise the candidate only. No Dockerfile, Compose manifest or build script in
that path references `rust/`, `canisters/` or `Cargo`, so ICP-native source
cannot affect them.

### Candidate-neutral changes now skip the expensive gates

`scripts/ci_change_scope.py` used to skip `full-ci` and `kernel-image` only when
**every** changed file was the single canonical status document. An ICP-only
change therefore paid the full 63 minutes for gates it could not affect.

The classifier now treats these as candidate-neutral:

- `rust/`, `canisters/`, `recipes/`, `apps/frontend/packages/icp-client/`, `docs/refactor/icp/`
- `Cargo.toml`, `Cargo.lock`, `rust-toolchain.toml`, `icp.yaml`
- `.github/workflows/icp-foundation.yml`, `scripts/ci-icp-pocket-ic.sh`,
  `scripts/install-binaryen.sh`
- the canonical status document (unchanged behaviour)

Documentation is neutral as well: the `docs/` tree and root-level Markdown. A
Markdown edit cannot change a database or an image, and the gates that do
validate documentation — preflight inventories and source checks — always run and
are not controlled by this classifier.

The **frontend tree** (`apps/frontend/`) is skipped as well, and the reason is
narrower than "it is new code": neither expensive gate can observe it. Both facts
are checked in the repository rather than believed —
`Dockerfile.kernel*` has zero `COPY` lines for `apps/frontend/`, and
`scripts/run-github-ci.sh` contains no frontend reference. A control-plane change
therefore paid 42 minutes of database integration for a gate that never read the
code it was validating.

Skipping is only safe because another gate sees it: `ICP foundation / source-build`
runs `npm ci`, the binding regeneration diff, `npm run typecheck`, `npm run lint` and
the production build for exactly these paths. The frontend is guarded by the gate
that can observe it, not abandoned.

Deliberately **not** neutral: anything under `services/`, `schemas/`, `config/`,
`proto/`, `requirements/`, the `apps/delphi-participant/` and
`apps/operator-console/` trees, `Dockerfile.kernel*`, and `docker-compose.kernel*` —
these are the inputs the image is actually built from. A change to a gate other than
`icp-foundation.yml` is also not neutral, because a change to a gate must be
validated by that gate. Documentation inside a *candidate* code directory such as
`services/gateway/README.md` or `scripts/README.md` travels with the code it
documents.

`tests/test_github_ci_workflow.py` proves the frontend premise from the Dockerfile
and the integration script, so adding a `COPY apps/frontend` line fails a test and
forces the classification back rather than silently leaving a real input unguarded.

Classification stays fail-closed. An empty diff, an unresolvable revision, an
unrecognised event, or any single non-neutral path runs the expensive gates. A
test pins that, and a second pins that stdout carries only `key=value` lines
because CI redirects it into `$GITHUB_OUTPUT`.

### Required contexts

Four contexts must be green before `develop` or `main` accepts a merge:

```
CI / ci
ICP foundation / source-build
ICP foundation / manifest-build
Security / gitleaks
```

`ICP foundation` is not path-filtered, and must not be. A required check whose
workflow never runs stays **Expected** forever and blocks that pull request
permanently. A job that reports `skipped`, by contrast, satisfies the check. So
the ICP workflow scopes work with a `classify` job (`icp_gates`) instead of
`paths:`, and a documentation-only pull request gets a green skipped check rather
than a deadlock. `tests/test_icp_manifest_build_workflow.py` pins this.

### Linting

`npm run lint` runs `oxlint` with the `correctness` category as an error, plus
`no-shadow`. The wider `suspicious`/`perf` categories were evaluated and rejected
on evidence: 57 findings, 49 of them `no-array-sort` on freshly built arrays such
as `Object.keys(x).sort()`, where in-place sorting cannot be observed. Generated
bindings are excluded. `tsc --noEmit` checks types and says nothing about these
rules, so both run.

### The image build is gated separately from the database gates

`expensive_gates` decides whether the database integration suite runs at all.
The 20-minute multi-architecture image build has its own `image_gates` output,
because it depends on a much narrower input set. The inputs are taken from the
`COPY`/`ADD` lines in `Dockerfile.kernel*` and from
`config/kernel/release-input-lock.json`, not from assumption:

| Runs the image build | Skips it |
|---|---|
| `services/`, `schemas/`, `config/`, `requirements/`, `proto/`, `apps/operator-console/`, `apps/delphi-participant/`, `VERSION`, `pyproject.toml`, `Dockerfile.kernel*`, `docker-compose.kernel*`, and the gate's own files | `tests/`, `rust/`, `canisters/`, `contracts/`, `apps/frontend/`, documentation |

`image_gates` also fails closed: an unknown change set builds the images. The
required `CI / ci` aggregate asserts a **skipped** image build is the expected
outcome when the inputs are unchanged, so a silent skip cannot pass as success.

Changing `.github/workflows/ci.yml` requires updating its recorded hash in
`config/kernel/release-input-lock.json`. The preflight gate fails with
`locked input changed` and the expected and actual digests, which is the
intended tamper check rather than an obstacle:

```bash
shasum -a 256 .github/workflows/ci.yml   # then update sha256_inputs in the lock
```

### A skipped test is a failure, except for a missing database

`scripts/verify-full-test-suite.sh` rejects skipped tests. The only tolerated
skip is a missing database: the reason must contain `no database available` or
`table not available`. Any other skip fails the build, and
`CI_STRICT_DB=1` rejects even the database ones.

```
ERROR: full test suite contains non-database skipped tests:
SKIPPED [1] tests/…: the ICP CLI is not installed here
```

This is deliberate and it is easy to trip by accident. A `skipif` reads as
harmless hygiene and passes locally, where the missing thing usually *is* present.
On CI it is either a hard failure or — worse, if the reason happens to match the
database pattern — coverage that never runs while the suite stays green.

So: a test that cannot run on a runner must not exist, or must be given an
allowed reason honestly. If the check needs a tool the integration runner does not
have, run it in the workflow that installs that tool rather than skipping here.
Guarding a document against CLI drift is done statically for this reason; see the
top-level and subcommand sets in `tests/test_icp_deployment_procedure.py`.

### What is still missing for ICP parity

| Gap | Effect | Blocker |
|---|---|---|
| `ICP foundation / source-build` is not a required context | Rust, canister and bindings-drift regressions can merge with the required aggregate green | Ruleset change; needs owner approval |
| `source-checks` has no Rust lint | `cargo fmt`/`clippy` run only inside the path-filtered ICP workflow | None; a candidate-neutral ICP-only change gets them, a mixed change gets both |
| No canister deploy or local-network workflow | The ICP-02 development deployment procedure is unexercised in CI | No `icp` CLI on the runner or in this environment |
| No certified-query or security test for the ICP surfaces | `security.yml` scans secrets, not canister authorization | Needs the PocketIC security tests before it can gate anything |

### Next increments

One concern per PR, per the increment policy in `AGENTS.md`:

1. Make `ICP foundation / source-build` required (ruleset, owner approval).
2. Split `source-checks` so Rust lint can run where it is cheap.
3. Re-baseline the candidate evidence ledger onto the merged head.
4. Only after ICP acceptance: retire `integration-ci` and `kernel-image`. Do not
   retire them because an ICP-only PR no longer runs them — a candidate PR still
   does.
