#!/usr/bin/env bash
# Delete local branches whose work is already on develop or main.
#
# GitHub deletes the remote head branch on merge (`delete_branch_on_merge`), but
# the local copy survives, so every merged pull request leaves one behind. This
# mirrors the remote behaviour.
#
# Deletion is irreversible and a squash merge rewrites the commit, so a merged
# branch is *not* an ancestor of develop. The evidence is therefore one of:
#
#   1. the branch is an ancestor of origin/develop or origin/main, or
#   2. a pull request from that branch is MERGED (ask GitHub).
#
# Anything else is kept and reported. A branch that cannot be proven merged is
# never deleted, including when `gh` is unavailable - fail closed, because the
# cost of keeping a branch is a stale name and the cost of deleting a live one
# is lost work.
#
#   scripts/clean-merged-branches.sh           # report only
#   scripts/clean-merged-branches.sh --apply   # delete
set -euo pipefail

PROTECTED=(develop main)
APPLY=false
if [[ ${1:-} == "--apply" ]]; then
  APPLY=true
elif [[ -n ${1:-} ]]; then
  echo "usage: $0 [--apply]" >&2
  exit 2
fi

git fetch --prune --quiet origin

current="$(git rev-parse --abbrev-ref HEAD)"

is_ancestor() {
  local branch=$1 base
  for base in origin/develop origin/main; do
    git rev-parse --verify --quiet "$base" >/dev/null || continue
    if git merge-base --is-ancestor "$branch" "$base" 2>/dev/null; then
      return 0
    fi
  done
  return 1
}

pr_state() {
  command -v gh >/dev/null 2>&1 || return 0
  gh pr list --head "$1" --state all --json state --jq '.[0].state // ""' 2>/dev/null || true
}

deleted=0 kept=0
while read -r branch; do
  [[ -z $branch ]] && continue
  for protected in "${PROTECTED[@]}"; do
    if [[ $branch == "$protected" ]]; then
      echo "keep   $branch (protected)"
      kept=$((kept + 1))
      continue 2
    fi
  done
  if [[ $branch == "$current" ]]; then
    echo "keep   $branch (checked out)"
    kept=$((kept + 1))
    continue
  fi

  if is_ancestor "$branch"; then
    reason="merged into develop or main"
  elif [[ "$(pr_state "$branch")" == "MERGED" ]]; then
    reason="pull request merged"
  else
    echo "keep   $branch (no evidence it is merged)"
    kept=$((kept + 1))
    continue
  fi

  if $APPLY; then
    git branch -D "$branch" >/dev/null
    echo "delete $branch ($reason)"
  else
    echo "would  $branch ($reason)"
  fi
  deleted=$((deleted + 1))
done < <(git for-each-ref refs/heads --format='%(refname:short)')

if $APPLY; then
  echo "deleted $deleted, kept $kept"
else
  echo "would delete $deleted, keep $kept (rerun with --apply)"
fi
