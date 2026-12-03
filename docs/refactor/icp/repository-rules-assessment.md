# Repository rules assessment

**Snapshot:** 2 December 2026, after PR #73 merged to `develop` at
`cab9f19b`.

**Purpose:** record why the PR 73 merge was diagnosable only by trial, and what
to change so the same friction does not recur. Each finding cites the observed
evidence rather than a recommendation. Ruleset changes are **proposals** here;
none are applied by this document.

## What happened

PR #73 merged `339` commits, `531` files and `+76,834 / -8,587` in one step. All
required checks were green and an independent approval was present, yet the PR
reported `mergeStateStatus: BLOCKED` with no stated reason. Two merge attempts
were needed to learn why:

1. `gh pr merge 73 --rebase` → `the base branch policy prohibits the merge`
2. `PUT /pulls/73/merge` with `merge_method=rebase` → `This branch can't be rebased`
3. The branch had `0` commits on `develop` not in the branch — it was a pure
   fast-forward, so there was nothing to rebase.
4. The merge then landed by pushing `develop` directly, and GitHub recorded
   `Bypassed rule violations for refs/heads/develop: - 2 of 2 required status
   checks are expected.`

The blocking rule was never named by the API. Four separate configuration defects
combined to produce that.

## Findings

### F1 — Bypass actors can bypass on push, not just on merge

**Evidence:** ruleset `Main and develop branch protection` declares two
`bypass_actors` entries as `{"actor_type":"User","bypass_mode":"always"}`. The
direct push to `develop` succeeded and GitHub printed the bypass.

**Problem:** `bypass_mode: always` waives **every** rule for that actor,
including `pull_request`, `required_status_checks` and `non_fast_forward`. It is
the single setting that allowed a 339-commit change to reach `develop` without a
recorded merge. It also means "required checks" are advisory for those two
accounts.

**Proposed:** `bypass_mode: pull_request`. That keeps an escape hatch for merging
a stuck PR while making direct pushes to `develop`/`main` impossible for
everyone. Only use `always` if an actor must also be able to push protected
branches, which no one should here.

### F2 — `rebase` is advertised but structurally unusable

**Evidence:** `allowed_merge_methods: ["squash","rebase","merge"]`,
`required_linear_history` enabled, and the rebase refusal above.

**Problem:** for any branch that already contains the base head — the normal
case for a fast-forward branch — GitHub cannot rebase and refuses. Meanwhile
`allow_merge_commit` is `true` but any merge commit violates
`required_linear_history`, so it can never succeed either. Three methods are
offered; exactly one (`squash`) works.

**Proposed:** either
- **squash-only** (recommended): set `allow_merge_commit: false`,
  `allow_rebase_merge: false`, `allow_squash_merge: true`, and keep
  `required_linear_history`. Set `squash_merge_commit_title: PR_TITLE` and
  `squash_merge_commit_message: PR_BODY` so the PR description becomes the
  commit message by default; or
- **linear-history off** if merge commits are wanted for large integrations,
  accepting a non-linear `develop`.

Do not leave three methods advertised when two are dead.

### F3 — Dead gate: `require_code_owner_review` with no CODEOWNERS

**Evidence:** `require_code_owner_review: true`; no `CODEOWNERS`,
`.github/CODEOWNERS` or `docs/CODEOWNERS` exists; `required_reviewers: []`.

**Problem:** a gate that reads as enforced but cannot fire. It also makes review
routing implicit: who must review a change to `rust/` versus `schemas/postgres/`
is undefined.

**Proposed:** add a `CODEOWNERS` file covering the durable interfaces
(`schemas/postgres/`, `rust/`, `canisters/`, `services/gateway/`,
`.github/workflows/`, `deploy/`, `contracts/`), or set the flag to `false` and
say plainly that one approval from any writer is the bar.

### F4 — The ICP workflow is not a required check

**Evidence:** required contexts are `CI / ci` and `Security / gitleaks`. The
`ICP foundation` workflow (job `source-build`) ran green for the first time on
`cab9f19b` (run `46939902074`) but is not required.

**Problem:** `rust/`, `canisters/` and the generated-bindings drift check are
outside every required gate. A Rust break can merge with all required checks
green. The transition inventory already recorded the condition — "make required
only after its first green run" — which is now satisfied.

**Proposed:** add `ICP foundation / source-build` to required contexts.

### F5 — Develop pushes re-run the expensive gates

**Evidence:** `scripts/ci_change_scope.py` treats an unknown revision as
expensive (`should_expensive_gates(None) == true`), and computes the push
revision as `before..after`. For a fast-forward merge of N commits that is the
entire PR range. The `CI` job on `develop` pushes runs `integration-ci` and
`kernel-image` (observed: 40m42s and 20m42s on the PR, then again on the push).

**Problem:** every merge costs a duplicate 40–90 minute run after the same code
was already validated on the PR. It is fail-closed, which is correct, but it
means `develop` is slow to become green and the result is redundant.

**Proposed:** keep the fail-closed default. If the duplication becomes costly,
add a scheduled or manual full run on `develop` and let push runs validate only
preflight and source checks, with the PR run remaining the authority for the
expensive gates. Decide by measurement, not by assumption.

### F6 — Committed generated artifacts are a recurring preflight failure

**Evidence:** `CI` on `develop` push `672c8b2d` failed preflight with
`Stale report helper query inventory:
docs/refactor/report-generator-helper-scope-inventory.json`. It passed at
`cab9f19b`, so the drift was fixed inside the branch rather than prevented.

**Problem:** `scripts/ci-preflight.sh` regenerates these inventories with
`--check` and fails on any drift. The failure is correct but arrives in CI, after
a push, with a message that does not say how to regenerate.

**Proposed:** have the preflight failure print the exact regeneration command
for each stale artifact, and add those commands to the `scripts/README.md` entry
for the owning script so the fix is one copy-paste.

### F7 — One PR carried a secret rotation and an unrelated rewrite

**Evidence:** the batch contained the `.env.sops` BetterStack token rotation, an
`AGENTS.md` rewrite (1,424 → 75 lines) and the entire ICP foundation.

**Problem:** a credential rotation should be findable in `git log` on its own.
Mixed into a 339-commit range it is invisible, and a reviewer cannot tell whether
the encryption metadata changed for a legitimate reason.

**Proposed:** credential rotations always get their own PR, however small the
diff. They are cheap to review alone and expensive to audit inside a large range.

## PR increment policy

The 339-commit PR is the root cause of the rest: every finding above is harder to
see, diagnose and reverse at that size. The policy agreed after this merge:

1. **One concern per PR.** If the description needs "and" to join two unrelated
   changes, split it.
2. **Target a reviewable diff.** Treat more than ~20 files or ~800 changed lines
   as the point to justify the size in the description or split, not as a hard
   limit to game.
3. **Keep the PR description current.** A description describing the previous
   scope is a defect. PR #73's body still described the candidate finish line
   while the content was the ICP transition.
4. **Corrections and migrations travel with their own risk note.** A storage
   layout change, a new migration and a cross-tenant authorization change each
   deserve their own PR and their own test evidence.
5. **Update the ledger in the same PR that changes the evidence.** A merged head
   with a stale "latest tested revision" line is a false claim.
6. **Fetch before deciding.** A stale local `develop` produced a wrong
   conclusion about divergence during this merge.

## Remediation order

| # | Action | Kind | Blocking a merge? |
|---|---|---|---|
| 1 | `bypass_mode: always` → `pull_request` | ruleset | no |
| 2 | Required checks gain `ICP foundation / source-build` | ruleset | no |
| 3 | Decide squash-only vs linear-history-off (F2) | ruleset + repo settings | no |
| 4 | Add `CODEOWNERS` or set `require_code_owner_review: false` (F3) | config | no |

**Item 4 is resolved in this PR.** `.github/CODEOWNERS` covers `rust/`,
`canisters/`, `schemas/postgres/`, `contracts/`, `deploy/`, `.github/workflows/`,
`services/gateway/`, `.env.sops`, `AGENTS.md`, `docs/refactor/icp/` and the
Cargo/icp manifests, owned by `wasabinetwork` and `SyntropicAgent`. All 17
patterns were verified to resolve on disk. GitHub reads CODEOWNERS from the base
branch, so `require_code_owner_review` becomes a real gate only for PRs opened
after this lands — it does not constrain the PR that adds the file.
When you change a governed surface, expect a code owner approval, and get it
last: `dismiss_stale_reviews_on_push` discards approvals on a later push.
| 5 | Preflight prints regeneration commands for stale artifacts (F6) | source | no |
| 5b | ICP-only and documentation-only changes skip the candidate database and image gates (F5) | source | no |
| 5c | The image build is gated on the real image inputs (F5) | source | no |
| 6 | Codify the increment policy in `AGENTS.md` | docs | no |
| 7 | Document required contexts and merge-method reality in `docs/ci.md` (F2, F4) | docs | no |

Items 1–4 are repository settings and are **not applied here**; they need an
owner decision because they change merge behaviour for every future PR.

Items 5–7 are source and documentation changes and land with this document:

- `scripts/ci_change_scope.py` treats ICP-native source as candidate-neutral, so
  an ICP-only change no longer pays the 63 minutes of `integration-ci` and
  `kernel-image` that cannot observe it. Stays fail-closed; see the gate parity
  section in `docs/ci.md`.

- `scripts/ci-preflight.sh` now names the failing artifact and prints the exact
  `--output` command that regenerates it. Verified by forcing a stale inventory:
  the run fails with the command, and the file was restored byte-identical.
- `AGENTS.md` carries the increment policy.
- `docs/ci.md` records the required contexts, the fact that `rebase` is refused
  for a fast-forward branch, and that `bypass_mode: always` permits direct
  protected-branch pushes.

## Owner decisions applied to ruleset 18234835

The owner's instruction was: *no additional reviewer as long as the owner is the
one merging*. Applied, with the reasoning recorded because two of these weaken a
control and the reason has to outlive the change:

| Setting | Before | After | Why |
|---|---|---|---|
| `require_extra_approval_for_unattributed_changes` | `true` | `false` | A second approval on top of a recorded review is a second click, not a second opinion. |
| `require_code_owner_review` | `true` | `false` | With one human author and one approving account the normal path is unsatisfiable: the author cannot approve their own PR. It only produced admin bypasses. |
| `required_status_checks` | 3 contexts | 4, adds `ICP foundation / manifest-build` | The manifest build is now a real gate, not an advisory job. |

`CODEOWNERS` stays. It is still correct routing metadata, and it becomes an
enforceable gate the moment a second human with write access exists. Retaining
the file costs nothing; enforcing it today produced four admin merges in a row.

Everything else stays: one approving review, stale approvals dismissed on push,
review thread resolution, linear history, squash-only, and no direct pushes.

### Making a check required requires removing `paths:` first

`ICP foundation` was path-filtered. A required check whose workflow does not run
never reports at all: it stays **Expected** and that pull request can never
merge. Adding `manifest-build` to the required set while the filter was in place
would have blocked every change outside the filter — including documentation.

A *job* that reports `skipped` does satisfy a required check. So the filter moved
inside the workflow: `classify` always runs, publishes `icp_gates`, and the two
heavy jobs are gated on it. Same savings, but the check run exists in every case.
`tests/test_icp_manifest_build_workflow.py` pins the absence of `paths:` for
exactly this reason.

That asymmetry — a missing check run blocks, a skipped job does not — is worth
remembering. It is the difference between a gate and a deadlock, and it is not
visible anywhere in the workflow file.
