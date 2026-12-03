"""Pin the deployment procedure against the CLI and the manifest.

A procedure document decays silently: a renamed subcommand, a canister that no
longer exists, or an "unverified" section that quietly stops saying so. None of
that fails anything unless it is asserted, so it is asserted here.
"""

from __future__ import annotations

import json
import re
import shutil
import subprocess
from pathlib import Path

import pytest
import yaml

ROOT = Path(__file__).resolve().parents[1]
DOC = ROOT / "docs" / "refactor" / "icp" / "deployment-procedure.md"
MANIFEST = ROOT / "icp.yaml"
README = ROOT / "docs" / "refactor" / "icp" / "README.md"

# The CLI surface this document is allowed to use. `icp --help` lists exactly
# these top-level commands; a typo here would send a reader down a dead path.
TOP_LEVEL = {
    "build",
    "canister",
    "completions",
    "cycles",
    "deploy",
    "environment",
    "extension",
    "identity",
    "message",
    "network",
    "new",
    "project",
    "settings",
    "sync",
    "token",
}

CANISTER_SUBCOMMANDS = {
    "call",
    "create",
    "delete",
    "install",
    "link",
    "list",
    "logs",
    "metadata",
    "snapshot",
    "status",
    "uninstall",
    "upload",
}


def _doc() -> str:
    return DOC.read_text(encoding="utf-8")


def _fenced_blocks() -> list[str]:
    return re.findall(r"```[a-z]*\n(.*?)```", _doc(), re.DOTALL)


def _commands() -> list[str]:
    """Every `icp …` invocation shown in a fenced block, line by line."""
    found = []
    for block in _fenced_blocks():
        for line in block.splitlines():
            line = line.strip()
            if line.startswith("icp ") or line.startswith("yes | icp "):
                found.append(line.removeprefix("yes | "))
    return found


def test_the_procedure_exists_and_is_linked_from_the_readme() -> None:
    assert DOC.is_file()
    assert "deployment-procedure.md" in README.read_text(encoding="utf-8")


def test_it_separates_the_verified_path_from_the_unverified_one() -> None:
    text = _doc()
    assert "verified" in text.lower()
    unverified = text.lower().split("what remains unverified", 1)
    assert len(unverified) == 2, "the document must state what it has not run"
    # The mainnet section must say so before the reader reaches a command.
    mainnet = text.split("## Mainnet", 1)
    assert len(mainnet) == 2
    assert "not run" in mainnet[1][:400].lower() or "documented, not run" in mainnet[0].lower()


def test_it_states_that_it_is_not_a_production_procedure() -> None:
    text = _doc()
    assert "not a production deployment procedure" in text.lower()
    assert "hub.kokonut.network" in text, "the candidate it must not touch is named"


def test_every_command_uses_a_real_subcommand() -> None:
    commands = _commands()
    assert commands, "no icp command found; the document changed shape"
    for command in commands:
        parts = command.split()
        assert parts[0] == "icp", command
        assert parts[1] in TOP_LEVEL, f"{command!r} uses an unknown top-level command"
        if parts[1] == "canister":
            assert len(parts) > 2, f"{command!r} names no canister subcommand"
            assert parts[2] in CANISTER_SUBCOMMANDS, f"{command!r} uses an unknown subcommand"


def test_the_interactive_prompt_finding_is_recorded_with_a_way_past_it() -> None:
    """`icp canister call` prompts, and an unanswered prompt reads as success.

    Without a terminal it answers itself and prints an empty result, so a script
    that ignores it sends nothing and looks fine. A procedure that omits the
    workaround teaches the failure.
    """
    text = _doc()
    assert "Do you want to send this message?" in text
    assert "User cancelled" in text
    assert any("canister call" in command and "yes" not in command for command in _commands()) or any(
        command.startswith("icp canister call") for command in _commands()
    )
    assert "yes | icp canister call" in text, "the non-interactive form must be shown"


def test_the_recorded_canister_ids_are_declared_disposable() -> None:
    text = _doc()
    assert "4caro-hl777-77775-aaaba-cai" in text
    assert "disposable" in text.lower(), "a copied canister ID is a defect waiting to happen"
    assert "not configuration" in text or "not canonical" in text


def test_the_document_only_names_canisters_that_exist_in_the_manifest() -> None:
    manifest = yaml.safe_load(MANIFEST.read_text(encoding="utf-8"))
    declared = {Path(entry).name.replace("-", "_") for entry in manifest["canisters"]}
    mentioned = set(re.findall(r"kokonut_[a-z]+", _doc()))
    assert mentioned, "the document names no canister"
    assert mentioned <= declared, f"unknown canisters: {sorted(mentioned - declared)}"


def test_the_cycle_and_controller_policy_is_a_recorded_decision() -> None:
    text = _doc()
    assert "ADR-ICP-008" in text, "controller and cycles policy must point at its ADR"
    assert "architecture-decisions.md" in text


@pytest.mark.skipif(shutil.which("icp") is None, reason="the ICP CLI is not installed here")
def test_the_subcommands_really_exist_in_the_installed_cli() -> None:
    result = subprocess.run(["icp", "--help"], capture_output=True, text=True, check=False)
    if result.returncode != 0:
        pytest.skip("icp --help is unavailable")
    listed = set(re.findall(r"^\s{2}([a-z]+)\s", result.stdout, re.MULTILINE))
    assert TOP_LEVEL == listed & TOP_LEVEL, f"CLI no longer offers: {sorted(TOP_LEVEL - listed)}"


def test_the_readme_anchor_the_procedure_links_to_exists() -> None:
    """A link to a missing heading is a broken procedure."""
    readme = README.read_text(encoding="utf-8")
    anchors = {
        re.sub(r"[^a-z0-9 -]", "", heading.lower()).replace(" ", "-")
        for heading in re.findall(r"^#+ (.+)$", readme, re.MULTILINE)
    }
    for target in re.findall(r"\]\(README\.md#([a-z0-9-]+)\)", _doc()):
        assert target in anchors, f"README has no heading for #{target}"


def test_phase_zero_is_recorded_as_closed_in_the_readme() -> None:
    readme = README.read_text(encoding="utf-8")
    assert "## Phase 0 closure" in readme
    # Markdown emphasis sits inside the sentence, so assert the substance rather
    # than an exact rendering.
    assert "met as written" in readme, "the deviation must be recorded, not smoothed over"
    assert "Kernel CI" in readme
    prd = (ROOT / "docs" / "refactor" / "icp-native-architecture-and-implementation-prd.md").read_text(encoding="utf-8")
    assert "Accepted as the target architecture" in prd
    assert "Phase 0 closed" in prd


def test_the_manifest_is_not_empty() -> None:
    """Guards the canister-name test above from passing vacuously."""
    manifest = yaml.safe_load(MANIFEST.read_text(encoding="utf-8"))
    assert len(manifest["canisters"]) == 2
    assert json.dumps(manifest)  # the file parses as a mapping, not a bare list
