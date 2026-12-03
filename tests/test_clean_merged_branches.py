"""The branch cleanup deletes only branches it can prove are merged.

Deletion is irreversible and a squash merge rewrites the commit, so a merged
branch is *not* an ancestor of develop — the ancestor test alone would miss every
pull request this repository has ever merged. The evidence is either ancestry or
a MERGED pull request, and everything else is kept.

These tests run the real script in a throwaway repository. A stub `gh` on PATH
stands in for the network, so the "pull request merged" path is exercised without
one, and the fail-closed case is exercised by giving the script a PATH with no
`gh` at all.
"""

from __future__ import annotations

import os
import re
import shutil
import subprocess
from pathlib import Path

import pytest

ROOT = Path(__file__).resolve().parents[1]
SCRIPT = ROOT / "scripts" / "clean-merged-branches.sh"

GIT_ENV = {
    # A credential prompt in CI would hang until the job times out rather than
    # failing, so nothing here may ever ask.
    "GIT_TERMINAL_PROMPT": "0",
    "GIT_ASKPASS": "true",
    "GIT_CONFIG_NOSYSTEM": "1",
    "GIT_AUTHOR_NAME": "T",
    "GIT_AUTHOR_EMAIL": "t@example.com",
    "GIT_COMMITTER_NAME": "T",
    "GIT_COMMITTER_EMAIL": "t@example.com",
}


def _git(repo: Path, *args: str) -> str:
    result = subprocess.run(
        ["git", *args],
        cwd=repo,
        capture_output=True,
        text=True,
        check=True,
        env={**os.environ, **GIT_ENV},
    )
    return result.stdout.strip()


def _run(
    repo: Path, *args: str, gh: Path | None = None, path_without_gh: Path | None = None
) -> subprocess.CompletedProcess[str]:
    assert not (gh and path_without_gh), "pick a stub gh or no gh, not both"
    if path_without_gh is not None:
        path = str(path_without_gh)
    elif gh is not None:
        path = f"{gh.parent}{os.pathsep}{os.environ['PATH']}"
    else:
        path = os.environ["PATH"]
    return subprocess.run(
        [str(SCRIPT), *args],
        cwd=repo,
        env={**os.environ, **GIT_ENV, "PATH": path, "HOME": str(repo)},
        capture_output=True,
        text=True,
        check=False,
    )


def _branches(repo: Path) -> set[str]:
    return set(_git(repo, "for-each-ref", "refs/heads", "--format=%(refname:short)").splitlines())


@pytest.fixture()
def no_gh(tmp_path: Path) -> Path:
    """A PATH directory holding git and a shell, but deliberately no `gh`."""
    directory = tmp_path / "no-gh"
    directory.mkdir()
    for tool in ("git", "bash", "sh"):
        # `command` is a shell builtin, not an executable: subprocess cannot run
        # it. On Linux this raised FileNotFoundError and the test errored at
        # setup; it only looked fine on macOS.
        target = shutil.which(tool)
        assert target, f"{tool} is required by the script"
        (directory / tool).symlink_to(target)
    assert shutil.which("gh", path=str(directory)) is None, "this fixture must hide gh"
    return directory


@pytest.fixture()
def stub_gh(tmp_path: Path) -> Path:
    """A `gh` that reports MERGED for exactly one branch."""
    directory = tmp_path / "stub-gh"
    directory.mkdir()
    gh = directory / "gh"
    gh.write_text(
        "#!/usr/bin/env bash\n"
        'if [[ "$1 $2" == "pr list" ]]; then\n'
        '  case "$*" in *squash-merged*) echo MERGED ;; *) echo "" ;; esac\n'
        "  exit 0\n"
        "fi\n"
        "exit 1\n"
    )
    gh.chmod(0o755)
    return gh


@pytest.fixture()
def repo(tmp_path: Path) -> Path:
    """develop on origin, plus a linear-merged, a squash-merged and an unmerged branch."""
    origin = tmp_path / "origin.git"
    origin.mkdir()
    _git(origin, "init", "--bare", "-q", "-b", "develop")

    work = tmp_path / "work"
    work.mkdir()
    _git(work, "init", "-q", "-b", "develop")
    _git(work, "remote", "add", "origin", str(origin))
    (work / "file.txt").write_text("base\n")
    _git(work, "add", ".")
    _git(work, "commit", "-q", "-m", "base")
    _git(work, "push", "-q", "-u", "origin", "develop")

    # linear: a real ancestor of develop.
    _git(work, "checkout", "-q", "-b", "linear", "develop")
    (work / "a.txt").write_text("a\n")
    _git(work, "add", ".")
    _git(work, "commit", "-q", "-m", "a")
    _git(work, "checkout", "-q", "develop")
    _git(work, "merge", "-q", "--no-ff", "-m", "merge a", "linear")
    _git(work, "push", "-q", "origin", "develop")

    # squash-merged: diverged and never merged, so not an ancestor. Its PR is MERGED.
    _git(work, "checkout", "-q", "-b", "squash-merged", "develop")
    (work / "b.txt").write_text("b\n")
    _git(work, "add", ".")
    _git(work, "commit", "-q", "-m", "b")
    _git(work, "checkout", "-q", "develop")

    # unmerged: no ancestor and no merged pull request.
    _git(work, "checkout", "-q", "-b", "unmerged", "develop")
    (work / "c.txt").write_text("c\n")
    _git(work, "add", ".")
    _git(work, "commit", "-q", "-m", "c")
    _git(work, "checkout", "-q", "develop")

    # main: the other long-lived branch. Never a deletion candidate.
    _git(work, "branch", "-q", "main", "develop")

    return work


def test_a_dry_run_deletes_nothing(repo: Path, stub_gh: Path) -> None:
    before = _branches(repo)
    result = _run(repo, gh=stub_gh)
    assert result.returncode == 0, result.stderr
    assert _branches(repo) == before
    assert "would" in result.stdout
    assert "rerun with --apply" in result.stdout


def test_it_deletes_an_ancestor_and_a_squash_merged_branch(repo: Path, stub_gh: Path) -> None:
    result = _run(repo, "--apply", gh=stub_gh)
    assert result.returncode == 0, result.stderr
    remaining = _branches(repo)
    assert "linear" not in remaining, "an ancestor is merged evidence on its own"
    assert "squash-merged" not in remaining, "a MERGED pull request is merged evidence"
    assert "develop" in remaining


def test_it_keeps_a_branch_it_cannot_prove_is_merged(repo: Path, stub_gh: Path) -> None:
    result = _run(repo, "--apply", gh=stub_gh)
    assert "unmerged" in _branches(repo)
    assert "keep   unmerged (no evidence it is merged)" in result.stdout


def test_it_never_deletes_main_or_develop(repo: Path, stub_gh: Path) -> None:
    """main and develop are the working branches; everything else is temporary."""
    # Even with a pulled-together case for a MERGED pull request, both survive.
    result = _run(repo, "--apply", gh=stub_gh)
    remaining = _branches(repo)
    assert "develop" in remaining, "develop must never be deleted"
    assert "main" in remaining, "main must never be deleted"
    assert "keep   develop (protected)" in result.stdout
    assert "keep   main (protected)" in result.stdout


def test_the_protected_set_is_exactly_main_and_develop() -> None:
    """A protected list that drifts is how a working branch gets deleted."""
    text = SCRIPT.read_text(encoding="utf-8")
    match = re.search(r"^PROTECTED=\((.*)\)$", text, re.MULTILINE)
    assert match, "the protected list must stay a single literal"
    assert set(match.group(1).split()) == {"develop", "main"}


def test_the_checked_out_branch_is_kept(repo: Path, stub_gh: Path) -> None:
    _git(repo, "checkout", "-q", "squash-merged")
    result = _run(repo, "--apply", gh=stub_gh)
    assert "squash-merged" in _branches(repo)
    assert "keep   squash-merged (checked out)" in result.stdout


def test_protection_is_decided_before_merge_evidence(repo: Path, stub_gh: Path) -> None:
    """A protected branch must not be deleted even if it looks merged."""
    result = _run(repo, "--apply", gh=stub_gh)
    assert "delete develop" not in result.stdout
    assert "delete main" not in result.stdout


def test_it_fails_closed_when_gh_is_unavailable(repo: Path, no_gh: Path) -> None:
    result = _run(repo, "--apply", path_without_gh=no_gh)
    assert result.returncode == 0, result.stderr
    remaining = _branches(repo)
    # Without gh a squash merge cannot be proven, so the branch must survive.
    assert "squash-merged" in remaining
    assert "unmerged" in remaining
    # Ancestry still holds, so the linear branch is still safe to delete.
    assert "linear" not in remaining


def test_it_rejects_an_unknown_argument(repo: Path) -> None:
    result = _run(repo, "--force")
    assert result.returncode == 2
    assert "usage" in result.stderr


def test_the_script_is_executable_and_parses() -> None:
    assert SCRIPT.is_file()
    assert os.access(SCRIPT, os.X_OK), "the script must be executable"
    parsed = subprocess.run(["bash", "-n", str(SCRIPT)], capture_output=True, text=True, check=False)
    assert parsed.returncode == 0, parsed.stderr
