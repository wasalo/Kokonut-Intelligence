"""Classify changes that can safely skip database and image acceptance.

The candidate-era gates (`full-ci` and `kernel-image`) exercise PostgreSQL,
ClickHouse, Redis, Directus, the Gateway, gRPC and the AMD64/ARM64 Kernel
images. No Dockerfile, Compose manifest or build script in that path references
`rust/`, `canisters/` or `Cargo`, so ICP-native source cannot affect them.

Without this distinction an ICP-only pull request paid roughly 63 minutes of
database and multi-architecture image work for code those gates never touch,
while the gate that does cover it (`ICP foundation`) ran in about 3 minutes.
That mismatch is the parity gap recorded in
`docs/refactor/icp/repository-rules-assessment.md`.

Documentation is neutral too. PostgreSQL, ClickHouse, Redis, Directus, the
Gateway, gRPC and the Kernel images cannot be affected by a Markdown edit, and
the gates that *do* validate documentation — preflight (generated inventories)
and source checks — always run and are not controlled by this classifier.

The classification stays fail-closed. An empty diff, an unresolvable revision,
an unrecognised event, or any single path outside the neutral set runs the
expensive gates. Only a change set composed entirely of candidate-neutral paths
skips them.
"""

from __future__ import annotations

import json
import subprocess
import sys
from pathlib import Path
from typing import Sequence

# Documentation that records candidate status without changing behaviour.
STATUS_ONLY_PATHS = frozenset({"docs/refactor/current-state-and-implementation.md"})

# ICP-native source and configuration, none of which the candidate gates build.
ICP_ONLY_PATHS = frozenset(
    {
        "Cargo.toml",
        "Cargo.lock",
        "rust-toolchain.toml",
        "icp.yaml",
        ".github/workflows/icp-foundation.yml",
        "scripts/ci-icp-pocket-ic.sh",
        "scripts/icp_candid_metadata.py",
        "scripts/install-binaryen.sh",
        "scripts/normalize-generated-bindings.py",
    }
)

# Deliberately narrow. Files under `.github/workflows/` other than the ICP workflow
# are not here, because a change to a gate must be validated by that gate. The
# frontend is not here either: it is not candidate-neutral - it is still the
# candidate UI - but no expensive gate can observe it, which is a separate claim
# recorded in `FRONTEND_ONLY_PREFIXES` below.
ICP_ONLY_PREFIXES = (
    "rust/",
    "canisters/",
    "recipes/",
    "apps/frontend/packages/icp-client/",
    "docs/refactor/icp/",
)

# The frontend tree is a browser application. Neither expensive gate can observe it:
# `scripts/run-github-ci.sh` contains no frontend reference, and `Dockerfile.kernel*`
# has zero COPY lines for it. A control-plane change therefore pays 42 minutes of
# database integration for a gate that cannot read the code, which is why Phase 1's
# control-plane increments would each have cost that for nothing.
#
# This is not the same claim as `ICP_ONLY_PREFIXES`: the control plane is still the
# candidate's UI, so it is *not* candidate-neutral. It is simply unobservable by
# these two gates. Typecheck, lint and the production build still run in
# `source-checks`, so the frontend is guarded by the gate that can see it.
FRONTEND_ONLY_PREFIXES = ("apps/frontend/",)

# Documentation cannot affect a database or an image build. Only the docs tree and
# root-level Markdown qualify: a README inside a code directory such as
# `services/gateway/README.md` travels with that code and stays expensive.
DOCS_ONLY_PREFIXES = ("docs/",)

# Paths baked into the Kernel candidate images. Derived from the COPY/ADD lines
# in Dockerfile.kernel* and from scripts/check-kernel-release-inputs.py, not from
# guesswork: a change outside this set cannot alter the built image. Notably
# absent are tests/, rust/, canisters/, contracts/ and apps/frontend/.
IMAGE_INPUT_PREFIXES = (
    "apps/delphi-participant/",
    "apps/operator-console/",
    "config/",
    "proto/",
    "requirements/",
    "schemas/",
    "services/",
)

IMAGE_INPUT_PATHS = frozenset(
    {
        "VERSION",
        "pyproject.toml",
        # The gate itself and everything it runs.
        ".github/workflows/ci.yml",
        "scripts/build-kernel-multiarch.sh",
        "scripts/check-kernel-release-inputs.py",
        "scripts/ci_change_scope.py",
    }
)

# Inputs that can change the ICP foundation: the Rust workspace, the canisters
# and their contracts, the frontend the canister embeds, and the gate itself.
# A change outside this set cannot break the foundation build.
ICP_INPUT_PREFIXES = (
    "rust/",
    "canisters/",
    "recipes/",
    "apps/frontend/",
    "docs/refactor/icp/",
)

ICP_INPUT_PATHS = frozenset(
    {
        "Cargo.toml",
        "Cargo.lock",
        "rust-toolchain.toml",
        "icp.yaml",
        ".github/workflows/icp-foundation.yml",
        "scripts/check_icp_contract.py",
        "scripts/ci-icp-pocket-ic.sh",
        "scripts/icp_candid_metadata.py",
        "scripts/install-binaryen.sh",
        "scripts/normalize-generated-bindings.py",
        "scripts/ci_change_scope.py",
        "tests/test_icp_contract.py",
        "tests/test_icp_frontend_recipe.py",
        "tests/test_icp_manifest_build_workflow.py",
        "tests/test_icp_wasm_opt_packaging.py",
    }
)

CANDIDATE_NEUTRAL_PATHS = STATUS_ONLY_PATHS | ICP_ONLY_PATHS

ZERO_SHA = "0" * 40


def is_candidate_neutral(path: str) -> bool:
    """True when the candidate database and image gates cannot be affected."""
    if path in CANDIDATE_NEUTRAL_PATHS:
        return True
    if path.startswith(ICP_ONLY_PREFIXES):
        return True
    if path.startswith(DOCS_ONLY_PREFIXES):
        return True
    return path.endswith(".md") and "/" not in path


def touches_icp_inputs(path: str) -> bool:
    """True when the path can change the ICP foundation build."""
    return path in ICP_INPUT_PATHS or path.startswith(ICP_INPUT_PREFIXES)


def should_run_icp_gates(changed_paths: Sequence[str] | None) -> bool:
    """Whether the ICP foundation jobs are needed for this change set.

    This replaces path filters on the workflow. A filtered workflow never
    creates its check runs at all, so a required check stays "Expected" and
    blocks every pull request the filter excludes - a docs-only pull request
    would wait forever. A job that reports `skipped` does satisfy a required
    check, so the filter has to live inside the workflow instead.

    Fail closed: an unknown change set runs the gates.
    """
    if not changed_paths:
        return True
    normalized = {Path(path).as_posix() for path in changed_paths}
    if not normalized:
        return True
    return any(touches_icp_inputs(path) for path in normalized)


def touches_image_inputs(path: str) -> bool:
    """True when the path is baked into a Kernel candidate image."""
    if path in IMAGE_INPUT_PATHS:
        return True
    if path.startswith(IMAGE_INPUT_PREFIXES):
        return True
    if path.startswith("Dockerfile.kernel"):
        return True
    return path.startswith("docker-compose.kernel")


def should_build_images(changed_paths: Sequence[str] | None) -> bool:
    """Whether the multi-architecture image build is needed for this change set.

    Fail closed: an unknown change set builds the images. The build is skipped
    only when every changed path is provably outside the image inputs.
    """
    if not changed_paths:
        return True
    normalized = {Path(path).as_posix() for path in changed_paths}
    if not normalized:
        return True
    return any(touches_image_inputs(path) for path in normalized)


def skips_expensive_gates(path: str) -> bool:
    """True when neither the database nor the image gate can observe this path."""
    if is_candidate_neutral(path):
        return True
    return path.startswith(FRONTEND_ONLY_PREFIXES)


def should_run_expensive_gates(changed_paths: Sequence[str] | None) -> bool:
    """Fail closed unless no expensive gate could observe this change set."""
    if not changed_paths:
        return True
    normalized = {Path(path).as_posix() for path in changed_paths}
    return not normalized or not all(skips_expensive_gates(path) for path in normalized)


def changed_paths_for_event(event_name: str, event: dict) -> list[str] | None:
    """Return changed paths for supported GitHub events, or None if unknown."""
    if event_name == "pull_request":
        pull_request = event.get("pull_request", {})
        base_sha = pull_request.get("base", {}).get("sha")
        head_sha = pull_request.get("head", {}).get("sha")
        revision = f"{base_sha}...{head_sha}"
    elif event_name == "push":
        base_sha = event.get("before")
        head_sha = event.get("after")
        revision = f"{base_sha}..{head_sha}"
    else:
        return None

    if not base_sha or not head_sha or base_sha == ZERO_SHA or base_sha == head_sha:
        return None

    result = subprocess.run(
        ["git", "diff", "--name-only", "--no-renames", revision],
        capture_output=True,
        check=False,
        text=True,
    )
    if result.returncode != 0:
        # The documented contract is fail closed: an unclassifiable change set
        # runs the expensive gates. Raising here would instead block every PR on
        # an infrastructure problem, such as a shallow clone without the base
        # commit, and the failure would say nothing about the change itself.
        print(
            f"could not classify changed paths, treating them as unknown: {result.stderr.strip()}",
            file=sys.stderr,
            flush=True,
        )
        return None
    paths = [line for line in result.stdout.splitlines() if line]
    return paths or None


def main() -> int:
    from os import environ

    event_path = environ.get("GITHUB_EVENT_PATH")
    event_name = environ.get("GITHUB_EVENT_NAME", "")
    event = json.loads(Path(event_path).read_text(encoding="utf-8")) if event_path else {}
    changed = changed_paths_for_event(event_name, event)
    run_expensive = should_run_expensive_gates(changed)
    if changed:
        neutral = [path for path in changed if skips_expensive_gates(path)]
        # Progress goes to stderr: stdout is redirected into "$GITHUB_OUTPUT",
        # which only accepts key=value lines.
        print(
            f"{len(neutral)}/{len(changed)} changed paths are outside the database "
            "and image gates",
            file=sys.stderr,
            flush=True,
        )
    print(f"expensive_gates={'true' if run_expensive else 'false'}")
    print(f"image_gates={'true' if should_build_images(changed) else 'false'}")
    print(f"icp_gates={'true' if should_run_icp_gates(changed) else 'false'}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
