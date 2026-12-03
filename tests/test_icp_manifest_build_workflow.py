"""Pin the manifest-build gate.

`cargo build` proves the crates compile. It says nothing about `icp.yaml`, the
canister recipes, or the paths those recipes resolve — and all three were broken
while every test was green. This job is the only place that runs the toolchain
the manifest declares, so it must not be quietly weakened or removed.
"""

from __future__ import annotations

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


def test_the_build_runs_the_declared_manifest() -> None:
    # `_steps_text` collects run bodies, so the command stands alone on its line.
    assert re.search(r"^\s*icp build\s*$", _steps_text(), re.MULTILINE)


def test_the_produced_module_is_validated_not_just_built() -> None:
    """Exit 0 is not evidence; the artifact has to satisfy the contract gate."""
    text = _steps_text()
    assert ".icp/cache/artifacts/.refs" in text, "the built module is found through the artifact refs"
    assert "kokonut_core" in text
    assert "check_icp_contract.py --wasm" in text
    assert "kokonut_frontend" in text, "both canisters must be proven built"


def test_telemetry_is_disabled() -> None:
    assert _job()["env"]["DO_NOT_TRACK"] == "1"


def test_the_manifest_and_its_inputs_trigger_the_job() -> None:
    workflow = _workflow()
    for event in ("pull_request", "push"):
        paths = workflow[True][event]["paths"]
        for required in ("canisters/**", "icp.yaml", "apps/frontend/apps/control-plane/**"):
            assert required in paths, f"{event} does not trigger on {required}"


def test_the_shell_in_every_step_parses() -> None:
    """A YAML-valid workflow can still contain a shell syntax error."""
    for step in _job()["steps"]:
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
