"""Pin the manifest-build gate.

`cargo build` proves the crates compile. It says nothing about `icp.yaml`, the
canister recipes, or the paths those recipes resolve — and all three were broken
while every test was green. This job is the only place that runs the toolchain
the manifest declares, so it must not be quietly weakened or removed.
"""

from __future__ import annotations

import json
import re
import subprocess
from pathlib import Path

import yaml

ROOT = Path(__file__).resolve().parents[1]
WORKFLOW = ROOT / ".github" / "workflows" / "icp-foundation.yml"


def _workflow() -> dict:
    return yaml.safe_load(WORKFLOW.read_text(encoding="utf-8"))


def _job() -> dict:
    return _workflow()["jobs"]["manifest-build"]


def _steps_text() -> str:
    return "\n".join(run for step in _job()["steps"] for run in [step.get("run", "")])


def test_the_job_exists_and_is_not_optional() -> None:
    job = _job()
    assert job["runs-on"].startswith("ubuntu")
    assert "timeout-minutes" in job


def test_the_cli_version_is_pinned_and_verified() -> None:
    """A pinned version is not enough; the archive must be checked."""
    text = _steps_text()
    version = _job()["env"]["ICP_CLI_VERSION"]
    assert re.fullmatch(r"\d+\.\d+\.\d+", version), version
    assert "v${ICP_CLI_VERSION}" in text
    assert "sha256sum -c" in text, "the downloaded archive must be verified"
    # Piping a download into a shell would defeat the checksum.
    assert "| sh" not in text


def test_ic_wasm_is_installed_before_the_build() -> None:
    steps = _job()["steps"]
    names = [step.get("name", "") for step in steps]
    wasm = next(i for i, n in enumerate(names) if "ic-wasm" in n)
    build = next(i for i, n in enumerate(names) if "manifest" in n)
    assert "ic-wasm" in str(steps[wasm].get("with", {})), "ic-wasm must come from the installer action"
    assert wasm < build


def test_pinned_binaryen_is_installed_before_the_build() -> None:
    steps = _job()["steps"]
    names = [step.get("name", "") for step in steps]
    binaryen = next(i for i, n in enumerate(names) if "Binaryen" in n or "wasm-opt" in n)
    build = next(i for i, n in enumerate(names) if "manifest" in n)
    run = steps[binaryen].get("run", "")
    assert "scripts/install-binaryen.sh" in run
    assert "GITHUB_PATH" in run, "the installed wasm-opt must be on PATH for the recipe"
    assert '$bin/wasm-opt" --version' in run
    assert binaryen < build


def test_the_build_runs_the_declared_manifest() -> None:
    # `_steps_text` collects run bodies, so the command stands alone on its line.
    assert re.search(r"^\s*icp build\s*$", _steps_text(), re.MULTILINE)


def test_the_produced_module_is_validated_not_just_built() -> None:
    """Exit 0 is not evidence; the artifact has to satisfy the contract gate."""
    text = _steps_text()
    assert ".icp/cache/artifacts/.refs" in text, "the built module is found through the artifact refs"
    assert "kokonut_core" in text
    assert "check_icp_contract.py --wasm" in text
    assert "kokonut_ops" in text, "the ops canister must be proven built"
    assert "kokonut_forms" in text, "the forms canister must be proven built"
    assert "kokonut_analytics" in text, "the analytics canister must be proven built"
    assert "kokonut_strategy" in text, "the strategy canister must be proven built"
    assert "kokonut_field" in text, "the field canister must be proven built"
    assert "kokonut_import" in text, "the import canister must be proven built"
    assert "kokonut_provider" in text, "the provider canister must be proven built"
    assert "kokonut_frontend" in text, "all canisters must be proven built"


def test_telemetry_is_disabled() -> None:
    assert _job()["env"]["DO_NOT_TRACK"] == "1"


def test_the_workflow_is_not_path_filtered() -> None:
    """A filtered workflow creates no check runs, so a required check blocks.

    `paths:` on a required workflow means an excluded pull request waits on a
    check that will never report. Scoping has to happen inside the workflow.
    """
    for event in ("pull_request", "push"):
        assert "paths" not in _workflow()[True][event], event


def test_the_heavy_jobs_are_gated_on_the_classifier() -> None:
    workflow = _workflow()
    classify = workflow["jobs"]["classify"]
    assert classify["outputs"]["icp_gates"] == "${{ steps.change-scope.outputs.icp_gates }}"
    assert "ci_change_scope.py" in str(classify["steps"])
    for name in ("source-build", "manifest-build"):
        job = workflow["jobs"][name]
        assert job["needs"] == "classify", name
        assert job["if"] == "${{ needs.classify.outputs.icp_gates == 'true' }}", name


def test_the_frontend_is_linted_before_it_is_built() -> None:
    """`tsc` checks types; it says nothing about the lint rules."""
    # The frontend steps live on the source-build job, not the manifest job.
    steps = _workflow()["jobs"]["source-build"]["steps"]
    text = "\n".join(step.get("run", "") for step in steps)
    typecheck = text.index("npm run typecheck")
    lint = text.index("npm run lint")
    build = text.index("npm run build:control-plane")
    assert typecheck < lint < build


def test_the_frontend_tests_actually_run_in_ci() -> None:
    """A test script that nothing invokes is a test that does not exist.

    `npm run test` is asserted to run, and to run *before* the build: a failing
    assertion should stop the job at the cheapest step that can catch it, not after a
    production bundle has been produced.
    """
    steps = _workflow()["jobs"]["source-build"]["steps"]
    text = "\n".join(step.get("run", "") for step in steps)
    lint = text.index("npm run lint")
    test = text.index("npm run test")
    build = text.index("npm run build:control-plane")
    assert lint < test < build


def test_the_test_script_runs_the_suite_non_interactively() -> None:
    """`vitest` without `run` watches, so a CI step would hang instead of reporting."""
    workspace = (ROOT / "apps" / "frontend").resolve()
    package = json.loads((workspace / "package.json").read_text(encoding="utf-8"))
    assert package["scripts"]["test"] == "vitest run"


def test_the_derivation_origin_decision_is_covered_by_tests() -> None:
    """The security claim in `config.ts` is only a claim until its tests exist."""
    workspace = (ROOT / "apps" / "frontend").resolve()
    source = (workspace / "packages/icp-client/src/config.test.ts").read_text(encoding="utf-8")
    for claim in [
        "alternative-origin-not-acknowledged",
        "insecure-origin",
        "userinfo-in-authority",
        "not-absolute",
        "canister-id-empty",
        "never inferred from the current origin",
        "throws on an invalid value instead of dropping it",
    ]:
        assert claim in source, f"config tests no longer cover: {claim}"


def test_oxlint_is_pinned_and_configured() -> None:
    workspace = (ROOT / "apps" / "frontend").resolve()
    package = json.loads((workspace / "package.json").read_text(encoding="utf-8"))
    version = package["devDependencies"]["oxlint"]
    assert re.fullmatch(r"\d+\.\d+\.\d+", version), version
    assert package["scripts"]["lint"] == "oxlint apps packages"
    config = json.loads((workspace / ".oxlintrc.json").read_text(encoding="utf-8"))
    assert config["categories"]["correctness"] == "error"
    assert any("generated" in pattern for pattern in config["ignorePatterns"]), "generated bindings must not be linted"


def test_the_required_context_is_an_always_running_aggregate() -> None:
    """A skipped job does not satisfy a ruleset required check — it deadlocks.

    Both builds report `skipped` when the ICP inputs are unchanged. The required
    context is therefore `icp`, which always runs and asserts the correct outcome
    for either branch — the same reason `ci` aggregates the database and image
    jobs instead of requiring them directly.
    """
    job = _workflow()["jobs"]["icp"]
    assert job["if"] == "${{ always() && !cancelled() }}", "the aggregate must always report"
    assert set(job["needs"]) == {"classify", "source-build", "manifest-build"}

    text = "\n".join(step.get("run", "") for step in job["steps"])
    assert '"$CLASSIFY_RESULT" != "success"' in text
    # Inputs changed: both builds must be success, not skipped.
    assert '"$SOURCE_BUILD_RESULT" != "success"' in text
    assert '"$MANIFEST_BUILD_RESULT" != "success"' in text
    # Inputs unchanged: both builds must be skipped, and a run is a failure.
    assert '"$SOURCE_BUILD_RESULT" != "skipped"' in text
    assert '"$MANIFEST_BUILD_RESULT" != "skipped"' in text


def test_the_aggregate_cannot_pass_by_silence() -> None:
    """Every branch of the aggregate must end in an explicit verdict."""
    job = _workflow()["jobs"]["icp"]
    text = "\n".join(step.get("run", "") for step in job["steps"])
    # Three failure branches: classify, inputs-changed, inputs-unchanged.
    assert text.count("exit 1") == 3, "each failure branch needs its own exit"
    assert "skipped as expected" in text
    assert "source and manifest builds passed" in text


def test_the_shell_in_every_step_parses() -> None:
    """A YAML-valid workflow can still contain a shell syntax error."""
    for step in [s for job in _workflow()["jobs"].values() for s in job["steps"]]:
        script = step.get("run")
        if not script:
            continue
        # `${{ ... }}` is an expression placeholder, not shell syntax.
        sanitized = re.sub(r"\$\{\{[^}]*\}\}", "PLACEHOLDER", script)
        result = subprocess.run(
            ["bash", "-n"],
            input=sanitized,
            capture_output=True,
            text=True,
            check=False,
        )
        assert result.returncode == 0, f"step {step.get('name')!r}: {result.stderr}"
