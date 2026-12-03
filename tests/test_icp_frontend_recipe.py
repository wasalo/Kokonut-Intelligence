"""Pin the paths in the frontend canister recipe.

The static-site recipe runs its build steps with the canister directory as the
working directory, not the project root. That is not visible anywhere in the
manifest, and getting it wrong fails late with a confusing npm message: the
command looks for a lockfile under ``canisters/kokonut-frontend/apps/frontend``
and reports that the project has none, even though the same command run by hand
from the repository root succeeds.

These tests encode the discovery so the paths cannot drift back to being
root-relative.
"""

from __future__ import annotations

import json
import re
from pathlib import Path

import yaml

ROOT = Path(__file__).resolve().parents[1]
CANISTER_DIR = ROOT / "canisters" / "kokonut-frontend"
MANIFEST = CANISTER_DIR / "canister.yaml"


def _configuration() -> dict:
    manifest = yaml.safe_load(MANIFEST.read_text(encoding="utf-8"))
    return manifest["recipe"]["configuration"]


def _prefixed_paths() -> list[str]:
    """Every path the build steps address through `npm --prefix`."""
    paths = []
    for command in _configuration().get("build", []):
        paths.extend(re.findall(r"--prefix\s+(\S+)", command))
    return paths


def test_the_manifest_declares_a_build_and_an_asset_directory() -> None:
    configuration = _configuration()
    assert configuration["build"], "the recipe needs build steps"
    assert configuration["dir"], "the recipe needs an asset directory"


def test_every_prefix_resolves_from_the_canister_directory() -> None:
    prefixes = _prefixed_paths()
    assert prefixes, "no --prefix path found; the recipe changed shape"
    for prefix in prefixes:
        resolved = (CANISTER_DIR / prefix).resolve()
        assert resolved.is_dir(), f"{prefix} does not resolve from the canister directory"


def test_the_prefixes_are_not_root_relative() -> None:
    """A root-relative path is the defect this file exists to prevent."""
    for prefix in _prefixed_paths():
        assert not (ROOT / prefix).exists(), (
            f"{prefix} also resolves from the repository root, so it is not proven to be canister-relative"
        )


def test_the_install_target_has_a_lockfile_for_npm_ci() -> None:
    for prefix in _prefixed_paths():
        resolved = (CANISTER_DIR / prefix).resolve()
        assert (resolved / "package-lock.json").is_file(), (
            f"{prefix} has no package-lock.json, so `npm ci` cannot install"
        )


def test_the_named_npm_scripts_exist() -> None:
    workspace = (CANISTER_DIR / "../../apps/frontend").resolve()
    scripts = json.loads((workspace / "package.json").read_text(encoding="utf-8"))["scripts"]
    named = []
    for command in _configuration().get("build", []):
        match = re.search(r"npm run (\S+)", command)
        if match:
            named.append(match.group(1))
    assert named, "no npm script named in the recipe"
    for script in named:
        assert script in scripts, f"{script} is not a script in apps/frontend/package.json"


def test_the_asset_directory_is_the_control_plane_build_output() -> None:
    """`dir` is what gets uploaded, so it must be the built output, not the source."""
    assets = (CANISTER_DIR / _configuration()["dir"]).resolve()
    assert assets.name == "dist", f"expected a dist directory, got {assets.name}"
    assert assets.parent.name == "control-plane"


def test_the_recipe_type_is_pinned_to_an_exact_version() -> None:
    manifest = yaml.safe_load(MANIFEST.read_text(encoding="utf-8"))
    recipe = manifest["recipe"]["type"]
    assert re.fullmatch(r"@dfinity/static-site@v\d+\.\d+\.\d+", recipe), recipe
