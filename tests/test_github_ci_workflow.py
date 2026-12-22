"""Contracts for the required GitHub Actions CI status and parallel gates."""

import os
import subprocess
import sys
from pathlib import Path
from unittest.mock import patch

from scripts.ci_change_scope import (
    changed_paths_for_event,
    should_build_images,
    should_run_expensive_gates,
    should_run_icp_gates,
)

ROOT = Path(__file__).resolve().parents[1]
WORKFLOW = ROOT / ".github/workflows/ci.yml"
SECURITY_WORKFLOW = ROOT / ".github/workflows/security.yml"
FULL_CI_RUNNER = ROOT / "scripts/run-github-ci.sh"
FULL_TEST_SUITE_RUNNER = ROOT / "scripts/verify-full-test-suite.sh"


def _job_block(workflow: str, job_id: str, next_job_id: str) -> str:
    start = workflow.index(f"  {job_id}:\n")
    end = workflow.index(f"\n  {next_job_id}:\n", start)
    return workflow[start:end]


def test_parallel_image_gate_keeps_the_required_ci_status_as_aggregate() -> None:
    workflow = WORKFLOW.read_text(encoding="utf-8")
    preflight = _job_block(workflow, "preflight", "source-checks")
    source_checks = _job_block(workflow, "source-checks", "full-ci")
    full_ci = _job_block(workflow, "full-ci", "kernel-image")
    kernel_image = _job_block(workflow, "kernel-image", "ci")
    aggregate = workflow.split("\n  ci:\n", 1)[1]
    aggregate = "  ci:\n" + aggregate

    assert "name: ci" in aggregate
    assert (
        "if: ${{ always() && !cancelled() && !(github.event_name == 'workflow_dispatch' && inputs.profile_collection) }}"
        in aggregate
    )
    assert "needs: [preflight, source-checks, full-ci, kernel-image]" in aggregate
    assert "cancel-in-progress: ${{ github.event_name == 'pull_request' }}" in workflow
    assert "PREFLIGHT_RESULT: ${{ needs.preflight.result }}" in aggregate
    assert "SOURCE_CHECKS_RESULT: ${{ needs.source-checks.result }}" in aggregate
    assert "FULL_CI_RESULT: ${{ needs.full-ci.result }}" in aggregate
    assert "KERNEL_IMAGE_RESULT: ${{ needs.kernel-image.result }}" in aggregate
    assert '"$SOURCE_CHECKS_RESULT" != "success"' in aggregate
    assert '"$PREFLIGHT_RESULT" != "success"' in aggregate
    assert '"$FULL_CI_RESULT" != "success"' in aggregate
    assert '"$KERNEL_IMAGE_RESULT" != "success"' in aggregate

    assert "scripts/run-github-ci.sh --source-only" in source_checks
    source_job_settings = source_checks.split("steps:", 1)[0]
    assert "runner.temp" not in source_job_settings
    assert "CI_DIAGNOSTICS_DIR: ${{ runner.temp }}/kokonut-ci-source-" in source_checks
    assert "scripts/run-github-ci.sh --integration-only" in full_ci
    assert "scripts/build-kernel-multiarch.sh" not in full_ci
    assert "Set up ARM emulation" not in full_ci
    assert "Set up ARM emulation" in kernel_image
    assert "Set up Docker Buildx" in kernel_image
    assert "scripts/build-kernel-multiarch.sh" in kernel_image

    assert "name: preflight" in preflight
    assert "scripts/ci-preflight.sh" in preflight
    assert "needs:" not in preflight
    assert "fetch-depth: 0" in preflight
    assert "scripts/ci_change_scope.py" in preflight
    assert "outputs:" in preflight
    for expensive_job in (source_checks, full_ci, kernel_image):
        assert "needs: preflight" in expensive_job
    assert "needs.preflight.outputs.expensive_gates == 'true'" in full_ci
    assert "needs.preflight.outputs.expensive_gates == 'true'" in kernel_image
    assert "EXPENSIVE_GATES: ${{ needs.preflight.outputs.expensive_gates }}" in aggregate
    assert '"$FULL_CI_RESULT" != "skipped"' in aggregate
    assert '"$KERNEL_IMAGE_RESULT" != "skipped"' in aggregate


def test_expensive_ci_scope_stays_fail_closed_on_code_and_unknown_input() -> None:
    status_doc = "docs/refactor/current-state-and-implementation.md"

    assert not should_run_expensive_gates([status_doc])
    # One non-neutral path is enough, whatever it is paired with.
    assert should_run_expensive_gates([status_doc, "services/gateway/router.py"])
    assert should_run_expensive_gates([status_doc, "requirements.txt"])
    assert should_run_expensive_gates(["services/gateway/router.py"])
    assert should_run_expensive_gates([])
    assert should_run_expensive_gates(None)


def test_icp_only_changes_skip_the_candidate_database_and_image_gates() -> None:
    # These paths are not built by any candidate Dockerfile, Compose manifest or
    # build script, so the PostgreSQL/ClickHouse and Kernel image gates cannot
    # observe them. Running them cost roughly 63 minutes per ICP-only PR.
    for icp_only in [
        ["rust/canisters/kokonut-core/src/lib.rs"],
        ["rust/crates/kokonut-storage/src/lib.rs"],
        ["canisters/kokonut-core/kokonut_core.did"],
        ["Cargo.toml"],
        ["Cargo.lock"],
        ["rust-toolchain.toml"],
        ["icp.yaml"],
        ["apps/frontend/packages/icp-client/src/actor.ts"],
        ["docs/refactor/icp/repository-rules-assessment.md"],
        [".github/workflows/icp-foundation.yml"],
        ["scripts/ci-icp-pocket-ic.sh"],
        ["scripts/install-binaryen.sh"],
        ["recipes/rust-wasm-opt.hbs"],
    ]:
        assert not should_run_expensive_gates(icp_only), icp_only

    # A whole ICP-only change set is neutral as a set, not just per file.
    assert not should_run_expensive_gates(
        [
            "rust/canisters/kokonut-core/src/lib.rs",
            "rust/crates/kokonut-storage/src/lib.rs",
            "canisters/kokonut-core/kokonut_core.did",
            "Cargo.lock",
            "icp.yaml",
            "apps/frontend/packages/icp-client/src/core.ts",
            "docs/refactor/icp/README.md",
        ]
    )


def test_one_candidate_path_makes_the_gate_expensive_again() -> None:
    # Fail closed: a single non-neutral path is enough to run everything.
    assert should_run_expensive_gates(["rust/canisters/kokonut-core/src/lib.rs", "services/gateway/router.py"])
    assert should_run_expensive_gates(["canisters/kokonut-core/kokonut_core.did", "services/gateway/router.py"])
    assert should_run_expensive_gates(["Cargo.lock", "requirements.txt"])
    assert should_run_expensive_gates(["docs/ci.md", "apps/delphi-participant/index.html"])


def test_the_frontend_is_skipped_only_because_no_expensive_gate_can_see_it() -> None:
    """The premise is checked against the repository, not assumed.

    An earlier version of this file asserted that frontend manifests "stay
    expensive until the candidate retires", on the reasoning that they change the
    Control Plane bundle the candidate serves. That was wrong about which artifact
    the gates observe: the Kernel image has no COPY line for the frontend, and the
    integration suite never reads it. A frontend PR was paying 42 minutes for a
    gate that could not see the code it was validating.

    If either fact changes, this test fails and the classification must be
    revisited - a COPY line or a frontend test inside `run-github-ci.sh` would make
    the expensive gates real observers again.
    """
    dockerfiles = sorted(ROOT.glob("Dockerfile.kernel*"))
    assert dockerfiles, "the Kernel Dockerfiles must exist for this premise to hold"
    copies = [line for path in dockerfiles for line in path.read_text(encoding="utf-8").splitlines()]
    assert not [line for line in copies if line.strip().startswith(("COPY", "ADD")) and "apps/frontend" in line], (
        "a Kernel image now COPYs the frontend, so frontend changes can alter the image and must run kernel-image again"
    )

    integration = (ROOT / "scripts" / "run-github-ci.sh").read_text(encoding="utf-8")
    assert "apps/frontend" not in integration and "control-plane" not in integration, (
        "the integration suite now reads the frontend, so frontend changes must run it again"
    )

    # And the consequence, in both directions.
    assert not should_run_expensive_gates(["apps/frontend/package.json"])
    assert not should_build_images(["apps/frontend/apps/control-plane/package.json"])


def test_gate_workflows_other_than_the_icp_one_stay_expensive() -> None:
    # A change to a gate must be validated by that gate.
    assert should_run_expensive_gates([".github/workflows/ci.yml"])
    assert should_run_expensive_gates([".github/workflows/security.yml"])
    assert should_run_expensive_gates(["scripts/run-github-ci.sh"])


def _isolated_env() -> dict[str, str]:
    """An environment with GitHub Actions' event context removed."""
    return {
        key: value
        for key, value in os.environ.items()
        if key not in {"GITHUB_EVENT_PATH", "GITHUB_EVENT_NAME", "GITHUB_OUTPUT", "GITHUB_BASE_REF"}
    }


def test_the_classifier_writes_only_key_value_lines_to_stdout() -> None:
    # CI redirects stdout into "$GITHUB_OUTPUT", which rejects any line that is
    # not key=value. Progress output must therefore go to stderr.
    classifier = ROOT / "scripts/ci_change_scope.py"

    # Hermetic: on a CI runner GITHUB_EVENT_PATH and GITHUB_EVENT_NAME are set,
    # so an inherited environment makes this an integration test against the
    # runner's own checkout, where a shallow clone may lack the base commit.
    result = subprocess.run(
        [sys.executable, str(classifier)],
        check=False,
        capture_output=True,
        cwd=ROOT,
        env=_isolated_env(),
        text=True,
    )

    assert result.returncode == 0
    lines = [line for line in result.stdout.splitlines() if line]
    assert lines, "the classifier must emit its output lines"
    keys = set()
    for line in lines:
        key, separator, value = line.partition("=")
        assert separator == "=", f"stdout line is not key=value: {line!r}"
        assert key in {"expensive_gates", "image_gates", "icp_gates"}, key
        assert value in {"true", "false"}
        keys.add(key)
    assert keys == {"expensive_gates", "image_gates", "icp_gates"}
    assert "expensive_gates=true" in lines, "an unknown event must fail closed"
    assert "image_gates=true" in lines, "an unknown event must fail closed"
    assert "icp_gates=true" in lines, "an unknown event must fail closed"


def test_an_unresolvable_revision_fails_closed_instead_of_raising() -> None:
    # A shallow clone can lack the base commit. The contract is "run the
    # expensive gates", not "crash the PR", so the classifier reports the change
    # set as unknown and says why on stderr.
    unknown = changed_paths_for_event(
        "pull_request",
        {
            "pull_request": {
                "base": {"sha": "0" * 40},
                "head": {"sha": "1" * 40},
            }
        },
    )
    assert unknown is None
    assert should_run_expensive_gates(unknown) is True
    assert should_build_images(unknown) is True
    assert should_run_icp_gates(unknown) is True


def test_documentation_only_changes_skip_the_candidate_gates() -> None:
    # A Markdown edit cannot change a database or an image. The gates that do
    # validate documentation - preflight inventories and source checks - always
    # run and are not controlled by this classifier.
    for docs_only in [
        ["docs/ci.md"],
        ["docs/architecture.md", "docs/gateway.md"],
        ["docs/refactor/runtime-sql-inventory.json"],
        ["README.md"],
        ["AGENTS.md"],
        ["README.md", "docs/ci.md", "AGENTS.md"],
    ]:
        assert not should_run_expensive_gates(docs_only), docs_only


def test_documentation_inside_a_code_directory_stays_expensive() -> None:
    # A README travels with the code it documents.
    assert should_run_expensive_gates(["services/gateway/README.md"])
    assert should_run_expensive_gates(["scripts/README.md"])
    # `apps/frontend/README.md` is not here: the whole frontend tree is outside both
    # expensive gates, so a README inside it travels with code those gates do not see.


def test_one_code_path_makes_a_docs_heavy_change_expensive() -> None:
    assert should_run_expensive_gates(["docs/ci.md", "services/gateway/router.py"])
    assert should_run_expensive_gates(["README.md", ".github/workflows/ci.yml"])
    assert should_run_expensive_gates(["AGENTS.md", "schemas/postgres/756_example.sql"])


def test_the_expensive_gates_skip_the_frontend_tree() -> None:
    """Neither expensive gate can observe the frontend, so neither should run.

    The evidence is in the repository, not assumed: `scripts/run-github-ci.sh`
    contains no frontend reference, and `Dockerfile.kernel*` has zero COPY lines
    for `apps/frontend/`. Paying 42 minutes of database integration for a browser
    application is the waste this asserts against.
    """
    for outside in [
        ["apps/frontend/apps/control-plane/src/modules/general-operations/LocationSetupPage.tsx"],
        ["apps/frontend/apps/control-plane/package.json"],
        ["apps/frontend/package.json"],
        ["apps/frontend/package-lock.json"],
        ["apps/frontend/packages/icp-client/src/actor.ts"],
        ["apps/frontend/packages/ui/src/Button.tsx"],
        ["apps/frontend/.oxlintrc.json"],
    ]:
        assert not should_run_expensive_gates(outside), outside
        assert not should_build_images(outside), outside
        # Skipping the expensive gates is only safe because another gate sees it.
        assert should_run_icp_gates(outside), outside


def test_a_frontend_change_among_candidate_paths_still_runs_the_gates() -> None:
    assert should_run_expensive_gates(["apps/frontend/package.json", "services/gateway/router.py"])


def test_the_image_build_skips_changes_outside_the_image_inputs() -> None:
    # These paths are not COPY'd into any Kernel image (verified against the
    # Dockerfile.kernel* COPY lines and the release-input lock).
    for outside in [
        ["tests/test_gateway.py"],
        ["docs/ci.md"],
        ["rust/canisters/kokonut-core/src/lib.rs"],
        ["canisters/kokonut-core/kokonut_core.did"],
        ["contracts/src/Treasury.sol"],
        ["apps/frontend/package.json"],
        ["apps/frontend/apps/control-plane/src/main.tsx"],
        ["AGENTS.md", "tests/test_gateway.py"],
    ]:
        assert not should_build_images(outside), outside


def test_the_image_build_runs_for_every_image_input() -> None:
    for inside in [
        ["services/gateway/router.py"],
        ["schemas/postgres/756_example.sql"],
        ["config/kernel/release-input-lock.json"],
        ["requirements/kernel-runtime.lock"],
        ["proto/kernel.proto"],
        ["apps/operator-console/index.html"],
        ["apps/delphi-participant/index.html"],
        ["VERSION"],
        ["pyproject.toml"],
        ["Dockerfile.kernel"],
        ["docker-compose.kernel-standard.yml"],
        # The gate itself, so a change to the classifier is exercised.
        ["scripts/ci_change_scope.py"],
        [".github/workflows/ci.yml"],
    ]:
        assert should_build_images(inside), inside


def test_the_image_build_fails_closed_on_unknown_input() -> None:
    assert should_build_images(None)
    assert should_build_images([])
    # One image input among unrelated paths is enough.
    assert should_build_images(["tests/test_x.py", "services/gateway/router.py"])


def test_the_workflow_wires_the_image_classifier_into_the_required_aggregate() -> None:
    workflow = WORKFLOW.read_text(encoding="utf-8")
    preflight = _job_block(workflow, "preflight", "source-checks")
    kernel_image = _job_block(workflow, "kernel-image", "ci")
    aggregate = _job_block(workflow, "ci", "collection-diagnostics")

    assert "image_gates: ${{ steps.change-scope.outputs.image_gates }}" in preflight
    assert "needs.preflight.outputs.image_gates == 'true'" in kernel_image
    assert "IMAGE_GATES: ${{ needs.preflight.outputs.image_gates }}" in aggregate
    # A skipped image build must be the expected outcome, not a silent pass.
    assert '"$KERNEL_IMAGE_RESULT" != "skipped"' in aggregate
    # And a required build must not be skipped.
    assert '"$KERNEL_IMAGE_RESULT" != "success"' in aggregate


def test_an_icp_looking_prefix_does_not_match_a_sibling_path() -> None:
    from scripts.ci_change_scope import is_candidate_neutral

    assert is_candidate_neutral("rust/canisters/kokonut-core/src/lib.rs")
    assert is_candidate_neutral("scripts/icp_candid_metadata.py")
    assert is_candidate_neutral("scripts/normalize-generated-bindings.py")
    assert not is_candidate_neutral("rust-toolchain.toml.bak")
    assert not is_candidate_neutral("services/gateway/rust/adapter.rs")
    assert not is_candidate_neutral("apps/frontend/packages/icp-client-notes.md")


def test_pull_request_change_scope_uses_base_to_head_merge_base() -> None:
    event = {
        "pull_request": {
            "base": {"sha": "a" * 40},
            "head": {"sha": "b" * 40},
        }
    }
    with patch("scripts.ci_change_scope.subprocess.run") as run:
        run.return_value.returncode = 0
        run.return_value.stdout = "docs/refactor/current-state-and-implementation.md\n"
        assert changed_paths_for_event("pull_request", event) == ["docs/refactor/current-state-and-implementation.md"]

    command = run.call_args.args[0]
    assert command[-1] == f"{'a' * 40}...{'b' * 40}"
    assert "--no-renames" in command


def test_unrecognized_events_fail_closed_to_expensive_gates() -> None:
    assert changed_paths_for_event("workflow_dispatch", {}) is None
    assert should_run_expensive_gates(changed_paths_for_event("workflow_dispatch", {}))


def test_manual_collection_profile_is_capped_and_outside_required_gate() -> None:
    workflow = WORKFLOW.read_text(encoding="utf-8")
    runner = FULL_TEST_SUITE_RUNNER.read_text(encoding="utf-8")
    profiler = (ROOT / "scripts/profile_pytest_collection.py").read_text(encoding="utf-8")
    dispatch = workflow.split("\n  workflow_dispatch:\n", 1)[1].split("\n\npermissions:", 1)[0]
    preflight = _job_block(workflow, "preflight", "source-checks")
    aggregate = _job_block(workflow, "ci", "collection-diagnostics")
    diagnostics = workflow.split("\n  collection-diagnostics:\n", 1)[1]

    assert "profile_collection:" in dispatch
    assert "default: false" in dispatch
    assert "type: boolean" in dispatch
    assert "github.event_name != 'workflow_dispatch' || !inputs.profile_collection" in preflight
    assert "github.event_name == 'workflow_dispatch' && inputs.profile_collection" in diagnostics
    assert "needs: [preflight, source-checks, full-ci, kernel-image]" in aggregate
    assert "collection-diagnostics" not in aggregate.split("needs:", 1)[1].splitlines()[0]
    assert 'KOKONUT_PYTEST_PROFILE_SHARD: "55"' in diagnostics
    assert 'KOKONUT_PYTEST_SHARDS: "96"' in diagnostics
    assert "Prepare disposable CI environment" in diagnostics
    assert "rm -f .env.sops" in diagnostics
    assert 'python-version: "3.12"' in diagnostics
    assert "python -m pip freeze" in diagnostics
    assert "scripts/verify-full-test-suite.sh" in diagnostics
    assert 'PROFILE_SHARD="${KOKONUT_PYTEST_PROFILE_SHARD:-}"' in runner
    assert 'SHARD_COUNT="${KOKONUT_PYTEST_SHARDS:-96}"' in runner
    assert 'exec "$PYTHON_BIN" "$SCRIPT_DIR/profile_pytest_collection.py"' in runner
    assert "pytest_test_sharding.py" in profiler
    assert '"--collect-only"' in profiler
    assert "resource.RLIMIT_AS" in profiler
    assert "memory.events" in profiler
    assert '"-X", "importtime"' in profiler
    assert "worker-test-module-import" in profiler
    assert "worker-test-import-order" in profiler
    assert "service-test-import-order" in profiler
    assert '"--assert=plain"' in profiler
    assert '"no:unittest"' in profiler
    assert '"no:anyio"' in profiler
    assert '"no:platformdirs"' in profiler
    assert "_worker_collection_variants" in profiler
    assert "ast.unparse" in profiler
    assert "TemporaryDirectory" in profiler
    assert "call-only" in profiler
    assert "mocks-no-call-and-indexer" in profiler

    result = subprocess.run(
        [sys.executable, str(ROOT / "scripts/profile_pytest_collection.py"), "--help"],
        check=False,
        capture_output=True,
        cwd=ROOT,
        text=True,
    )
    assert result.returncode == 0
    assert "--address-space-limit-mib" in result.stdout


def test_full_ci_no_longer_waits_for_multiarch_build_before_running_tests() -> None:
    runner = FULL_CI_RUNNER.read_text(encoding="utf-8")

    assert "build-kernel-multiarch.sh" not in runner
    assert "=== Full Python suite (strict database mode) ===" in runner
    assert 'RUN_MODE="${1:-all}"' in runner
    assert "all|--source-only|--integration-only)" in runner


def test_source_and_integration_modes_do_not_repeat_each_others_gates() -> None:
    runner = FULL_CI_RUNNER.read_text(encoding="utf-8")

    assert 'if [ "$RUN_MODE" != --integration-only ]; then' in runner
    assert 'if [ "$RUN_MODE" = --source-only ]; then' in runner
    assert "All source and contract CI checks completed successfully." in runner
    assert 'if [ "$RUN_MODE" = all ]; then' in runner
    assert 'if [ "$RUN_MODE" != --source-only ]; then' in runner


def test_full_ci_caches_locked_python_and_node_dependencies() -> None:
    workflow = WORKFLOW.read_text(encoding="utf-8")
    source_checks = _job_block(workflow, "source-checks", "full-ci")
    full_ci = _job_block(workflow, "full-ci", "kernel-image")

    assert "actions/setup-node@53b83947a5a98c8d113130e565377fae1a50d02f" in full_ci
    assert "cache: npm" in full_ci
    assert "cache-dependency-path: extensions/kokonut-hooks/package-lock.json" in full_ci
    assert "actions/setup-python@5fda3b95a4ea91299a34e894583c3862153e4b97" in full_ci
    assert 'python-version: "3.12"' in full_ci
    assert "cache: pip" in full_ci
    assert "cache-dependency-path: requirements.txt" in full_ci
    assert "cache-dependency-path: |" in source_checks
    assert "requirements/ci-tools.txt" in source_checks


def test_ci_preflight_runs_fast_stale_inventory_gates_before_expensive_jobs() -> None:
    script = (ROOT / "scripts/ci-preflight.sh").read_text(encoding="utf-8")

    assert "set -euo pipefail" in script
    assert "Kernel release input lock" in script
    assert "check-kernel-release-inputs.py" in script
    assert "report_generator_inventory.py --check" in script
    assert "report_generator_query_scope_inventory.py --check" in script
    assert "report_generator_helper_scope_inventory.py --check" in script
    assert "runtime_sql_inventory.py --check" in script
    assert "docker" not in script
    assert "pip install" not in script


def test_python_tooling_is_isolated_from_application_dependencies() -> None:
    runner = FULL_CI_RUNNER.read_text(encoding="utf-8")
    tools = (ROOT / "requirements/ci-tools.txt").read_text(encoding="utf-8")

    assert 'CI_TOOLS_VENV="$CI_STATE_DIR/ci-tools"' in runner
    assert (
        '"$CI_TOOLS_VENV/bin/python" -m pip install --only-binary=:all: --retries 5 --timeout 60 -r requirements/ci-tools.txt'
        in runner
    )
    assert 'CI_TOOLS_BIN="$CI_TOOLS_VENV/bin"' in runner
    assert 'export PATH="$CI_TOOLS_VENV/bin:$PATH"' not in runner
    assert 'PATH="$CI_TOOLS_BIN:$PATH" ./scripts/verify-ci-toolchain.sh' in runner
    assert '"$CI_TOOLS_BIN/ruff" check' in runner
    assert 'APP_VENV="$CI_STATE_DIR/app"' in runner
    assert 'python3 -m venv "$APP_VENV"' in runner
    bootstrap_install = runner.index(
        "python -m pip install --upgrade --only-binary=:all: --retries 5 --timeout 60 pip setuptools"
    )
    requirements_install = runner.index(
        "python -m pip install --only-binary=:all: --retries 5 --timeout 60 -r requirements.txt"
    )
    site_packages = runner.index('APP_SITE_PACKAGES="$(python -c')
    requirements_audit = runner.index(
        'PIPAPI_PYTHON_LOCATION="$APP_VENV/bin/python" "$CI_TOOLS_BIN/pip-audit" --path "$APP_SITE_PACKAGES" --ignore-vuln GHSA-rr9w-vmjp-9cg9'
    )
    assert runner.count("--ignore-vuln") == 1
    assert "--ignore-vuln GHSA-rr9w-vmjp-9cg9" in runner
    assert bootstrap_install < requirements_install < site_packages < requirements_audit
    assert 'sysconfig.get_path("purelib")' in runner
    cryptography_floor = "cryptography>=50.0.0,<51.0.0"
    assert cryptography_floor in (ROOT / "requirements.txt").read_text(encoding="utf-8")
    assert cryptography_floor in (ROOT / "requirements/oidc.txt").read_text(encoding="utf-8")
    assert 'PATH="$CI_TOOLS_BIN:$PATH" ./scripts/static-analysis.sh' in runner
    assert "python -m pip check" in runner
    assert "slither-analyzer==0.11.5" in tools
    assert "semgrep==1.170.0" in tools
    assert "ruff==0.17.3" in tools
    assert "pip-audit==2.10.1" in tools


def test_postgis_pull_overlaps_dependency_setup_and_database_starts_once() -> None:
    runner = FULL_CI_RUNNER.read_text(encoding="utf-8")
    fast_gate = (ROOT / "scripts/ci-check.sh").read_text(encoding="utf-8")

    pull = runner.index('"${CI_COMPOSE[@]}" pull database')
    app_dependencies = runner.index(
        "python -m pip install --only-binary=:all: --retries 5 --timeout 60 -r requirements.txt"
    )
    source_gate = runner.index("./scripts/ci-check.sh --source-only")
    wait = runner.index('if ! wait "$DB_PULL_PID"')
    database_start = runner.index('"${CI_COMPOSE[@]}" up -d database')
    later_infrastructure = runner.split("echo '=== Starting isolated CI infrastructure ==='", 1)[1].split(
        "ci_phase_start 'Database extensions and schema setup'", 1
    )[0]

    assert pull < app_dependencies < source_gate < wait < database_start
    assert runner.count('"${CI_COMPOSE[@]}" up -d database') == 1
    assert '"${CI_COMPOSE[@]}" up -d clickhouse cache' in later_infrastructure
    assert "down -v" not in later_infrastructure
    assert "./scripts/ci-check.sh --database-only" in runner
    assert 'CHECK_MODE="${1:-all}"' in fast_gate
    assert "all|--source-only|--database-only)" in fast_gate
    assert 'if [ "$CHECK_MODE" = --database-only ]; then' in fast_gate
    assert 'if [ "$CHECK_MODE" = all ]; then' in fast_gate
    assert 'check "Clean PostgreSQL bootstrap"' in fast_gate
    assert 'pull database > >(tee "$DB_PULL_LOG") 2>&1 &' in runner
    assert 'cat "$DB_PULL_LOG"' not in runner


def test_ci_dependency_bootstrap_is_bounded_visible_and_skips_redundant_runner_apt() -> None:
    runner = FULL_CI_RUNNER.read_text(encoding="utf-8")

    assert 'if [ "${GITHUB_ACTIONS:-false}" != true ] && command -v apt-get' in runner
    assert 'run_ci_timeout 10m "${APT_PREFIX[@]}" apt-get' in runner
    assert "Acquire::http::Timeout=30" in runner
    assert "Acquire::https::Timeout=30" in runner
    assert "apt output is visible" in runner
    assert "Skipping apt bootstrap: hosted runners and non-apt hosts use Python wheels." in runner
    assert "run_ci_timeout()" in runner
    assert "run_ci_timeout 25m python -m pip install --only-binary=:all:" in runner
    assert 'run_ci_timeout 20m "$CI_TOOLS_VENV/bin/python" -m pip install --only-binary=:all:' in runner
    # Aderyn was retired after its published installer artifacts were withdrawn.
    assert "npm install --global" not in runner
    assert "@cyfrin/aderyn" not in runner
    assert 'run_ci_timeout 30s "${CI_COMPOSE[@]}" ps --all' in runner
    assert 'run_ci_timeout 2m "${CI_COMPOSE[@]}" logs' in runner
    assert 'run_ci_timeout 2m "${CI_COMPOSE[@]}" down -v --remove-orphans' in runner
    assert "docker compose --progress plain -f docker-compose.yml -f docker-compose.ci.yml" in runner


def test_ci_reports_phase_timings_and_uploads_failure_diagnostics() -> None:
    workflow = WORKFLOW.read_text(encoding="utf-8")
    runner = FULL_CI_RUNNER.read_text(encoding="utf-8")
    test_runner = (ROOT / "scripts/verify-full-test-suite.sh").read_text(encoding="utf-8")
    source_checks = _job_block(workflow, "source-checks", "full-ci")
    full_ci = _job_block(workflow, "full-ci", "kernel-image")

    assert "ci_finish_phase" in runner
    assert "GITHUB_STEP_SUMMARY" in runner
    assert "::error title=CI runner failed::" in runner
    assert '"$RUN_MODE" "$CI_PHASE"' in runner
    assert "uploaded diagnostics" in runner
    assert "compose-logs.txt" in runner
    assert 'tee "$RUNNER_TEMP/kokonut-ci-run.log"' in full_ci
    assert "status=${PIPESTATUS[0]}" in full_ci
    assert "kokonut-ci-run.log" in full_ci
    assert "actions/upload-artifact@cf430e030ddbb5b0abf93d22962f4752f3646cd9" in full_ci
    assert "if: failure()" in full_ci
    assert "retention-days: 7" in full_ci
    assert '"$PYTEST_BIN" -m pytest -v -rs --durations=25' in test_runner
    assert "pytest_test_sharding.py" in test_runner
    assert 'SHARD_COUNT="${KOKONUT_PYTEST_SHARDS:-96}"' in test_runner
    assert "kokonut-ci-source.log" in source_checks
    assert "artifacts/static-analysis/" in source_checks
    assert "if: failure()" in source_checks


def test_security_workflow_retries_pinned_gitleaks_download() -> None:
    workflow = SECURITY_WORKFLOW.read_text(encoding="utf-8")

    assert "cancel-in-progress: ${{ github.event_name == 'pull_request' }}" in workflow
    assert "fetch-depth: 0" in workflow
    assert "--retry 5 --retry-delay 2 --retry-max-time 120" in workflow
    assert "--connect-timeout 30 --max-time 180" in workflow
    assert "sha256sum --check" in workflow
    assert "gitleaks git --config .gitleaks.toml --redact --verbose --log-opts='--all' ." in workflow


def test_ci_builds_directus_hooks_before_starting_directus() -> None:
    runner = FULL_CI_RUNNER.read_text(encoding="utf-8")
    hooks_build = runner.index("make hooks-build")
    directus_start = runner.index('"${CI_COMPOSE[@]}" up -d --wait directus')
    hook_tests = runner.index("make hooks-test")

    assert runner.index("=== Building Directus extension hooks ===") < hooks_build
    assert hooks_build < directus_start
    assert 'if [ "$RUN_MODE" = --source-only ]; then' in runner[:hook_tests]


def test_hooks_build_publishes_compiled_bundle_for_container_uid() -> None:
    makefile = (ROOT / "Makefile").read_text(encoding="utf-8")
    hooks_build = makefile.split("hooks-build:\n", 1)[1].split("\nhooks-test:", 1)[0]

    assert "(umask 022 && npm run build)" in hooks_build
    assert "find dist -type d -exec chmod 0755 {} +" in hooks_build
    assert "find dist -type f -exec chmod 0644 {} +" in hooks_build


def test_full_test_suite_runner_emits_heartbeat_without_masking_failure(tmp_path: Path) -> None:
    fake_python = tmp_path / "fake-python"
    fake_python.write_text("#!/bin/sh\nsleep 2\nexit 7\n", encoding="utf-8")
    fake_python.chmod(0o755)
    environment = os.environ.copy()
    environment.update(
        {
            "PYTHON_BIN": sys.executable,
            "PYTEST_BIN": str(fake_python),
            "KOKONUT_PYTEST_SHARDS": "1",
            "PYTEST_HEARTBEAT_INTERVAL_SECONDS": "1",
            "TMPDIR": str(tmp_path),
        }
    )

    result = subprocess.run(
        ["bash", str(ROOT / "scripts/verify-full-test-suite.sh")],
        capture_output=True,
        check=False,
        cwd=ROOT,
        env=environment,
        text=True,
    )

    assert result.returncode == 7
    assert "Full Python test shard 1/1 is still running" in result.stdout
    runner = (ROOT / "scripts/verify-full-test-suite.sh").read_text(encoding="utf-8")
    assert "ps -axo pid=,ppid=,rss=,etime=,comm=" in runner
    assert "/proc/meminfo" in runner


def test_collection_profile_mode_executes_only_the_diagnostic_tool(tmp_path: Path) -> None:
    fake_python = tmp_path / "fake-python"
    fake_python.write_text(
        '#!/bin/sh\nprintf \'%s\\n\' "$@" > "$PROFILE_ARGS_LOG"\n',
        encoding="utf-8",
    )
    fake_python.chmod(0o755)
    args_log = tmp_path / "profile-args.log"
    environment = os.environ.copy()
    environment.update(
        {
            "PYTHON_BIN": str(fake_python),
            "KOKONUT_PYTEST_PROFILE_SHARD": "55",
            "KOKONUT_PYTEST_SHARDS": "96",
            "KOKONUT_PYTEST_PROFILE_MEMORY_LIMIT_MIB": "8192",
            "PROFILE_ARGS_LOG": str(args_log),
        }
    )

    result = subprocess.run(
        ["bash", str(ROOT / "scripts/verify-full-test-suite.sh")],
        capture_output=True,
        check=False,
        cwd=ROOT,
        env=environment,
        text=True,
    )

    assert result.returncode == 0
    args = args_log.read_text(encoding="utf-8").splitlines()
    assert args[0].endswith("scripts/profile_pytest_collection.py")
    assert args[1:] == [
        "--shard-count",
        "96",
        "--shard-number",
        "55",
        "--address-space-limit-mib",
        "8192",
    ]


def test_full_suite_runner_assigns_every_test_file_once_across_sequential_shards(tmp_path: Path) -> None:
    fake_python = tmp_path / "fake-python"
    fake_python.write_text(
        "#!/usr/bin/env python3\n"
        "import os\n"
        "import sys\n"
        "from pathlib import Path\n"
        "test_files = [arg for arg in sys.argv[1:] if arg.startswith('tests/') and arg.endswith('.py')]\n"
        "with Path(os.environ['PYTEST_TEST_FILE_LOG']).open('a', encoding='utf-8') as output:\n"
        "    for test_file in test_files:\n"
        "        output.write(f\"{os.environ['KOKONUT_PYTEST_SHARD_INDEX']}\\t{test_file}\\n\")\n"
        "if os.environ.get('PYTEST_FAIL_SHARD') == os.environ['KOKONUT_PYTEST_SHARD_INDEX']:\n"
        "    raise SystemExit(7)\n",
        encoding="utf-8",
    )
    fake_python.chmod(0o755)
    test_file_log = tmp_path / "test-files.log"
    environment = os.environ.copy()
    environment.update(
        {
            "PYTHON_BIN": sys.executable,
            "PYTEST_BIN": str(fake_python),
            "KOKONUT_PYTEST_SHARDS": "3",
            "PYTEST_TEST_FILE_LOG": str(test_file_log),
            "PYTEST_FAIL_SHARD": "1",
            "TMPDIR": str(tmp_path),
        }
    )

    result = subprocess.run(
        ["bash", str(ROOT / "scripts/verify-full-test-suite.sh")],
        capture_output=True,
        check=False,
        cwd=ROOT,
        env=environment,
        text=True,
    )

    assert test_file_log.exists(), (
        f"runner returned {result.returncode}; stdout={result.stdout}; stderr={result.stderr}"
    )
    records = [line.split("\t", 1) for line in test_file_log.read_text(encoding="utf-8").splitlines()]
    logged_shards = [shard_index for shard_index, _ in records]
    logged_test_files = [test_file for _, test_file in records]
    test_root = ROOT / "tests"
    ignored_directories = {
        ".pytest_cache",
        "__pycache__",
        ".venv",
        "venv",
        "env",
        ".tox",
        ".nox",
        "build",
        "dist",
        "node_modules",
    }
    expected_test_files = sorted(
        {
            path.relative_to(ROOT).as_posix()
            for pattern in ("test_*.py", "*_test.py")
            for path in test_root.rglob(pattern)
            if path.is_file()
            and not any(
                directory.startswith(".") or directory in ignored_directories
                for directory in path.relative_to(test_root).parts[:-1]
            )
        }
    )

    assert result.returncode == 7
    assert logged_shards == sorted(logged_shards)
    assert set(logged_shards) == {"0", "1", "2"}
    assert logged_test_files == expected_test_files
    assert len(logged_test_files) == len(set(logged_test_files))


def test_the_icp_gates_run_for_every_foundation_input() -> None:
    for inside in [
        ["rust/canisters/kokonut-core/src/lib.rs"],
        ["canisters/kokonut-core/kokonut_core.did"],
        ["canisters/kokonut-frontend/canister.yaml"],
        ["icp.yaml"],
        ["Cargo.lock"],
        ["rust-toolchain.toml"],
        ["apps/frontend/package.json"],
        ["apps/frontend/apps/control-plane/src/ControlPlaneApp.tsx"],
        ["docs/refactor/icp/README.md"],
        ["scripts/check_icp_contract.py"],
        ["scripts/ci-icp-pocket-ic.sh"],
        ["scripts/icp_candid_metadata.py"],
        ["scripts/install-binaryen.sh"],
        ["scripts/normalize-generated-bindings.py"],
        ["recipes/rust-wasm-opt.hbs"],
    ]:
        assert should_run_icp_gates(inside), inside


def test_the_icp_gates_skip_changes_that_cannot_touch_the_foundation() -> None:
    for outside in [
        ["docs/ci.md"],
        ["AGENTS.md"],
        ["services/gateway/router.py"],
        ["schemas/postgres/750_example.sql"],
        ["contracts/src/Treasury.sol"],
        ["extensions/kokonut-hooks/src/index.ts"],
    ]:
        assert not should_run_icp_gates(outside), outside


def test_one_icp_input_among_unrelated_paths_still_runs_the_gates() -> None:
    assert should_run_icp_gates(["docs/ci.md", "canisters/kokonut-core/kokonut_core.did"])


def test_the_icp_gates_fail_closed() -> None:
    assert should_run_icp_gates(None)
    assert should_run_icp_gates([])
