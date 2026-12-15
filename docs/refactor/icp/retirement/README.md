# Domain retirement evidence

This directory holds the per-domain evidence prepared under the
[domain retirement readiness plan](../domain-retirement-plan.md). A domain
document measures readiness; it does **not** mark a domain retired or authorize
legacy cutover, deletion, production deployment, or production acceptance.

## Files

- `README.md` — this guide.
- `TEMPLATE.md` — copy to `<domain>.md` for each retirement gate domain.
- `<domain>.md` — one evidence document per domain, using the exact slugs in
  [domain-retirement-plan.md](../domain-retirement-plan.md):
  - `farm-operations`
  - `inventory-harvest`
  - `traceability`
  - `metrics`
  - `true-cost`
  - `forms-capital`
  - `governance-strategy`
  - `analytics-reporting`
  - `workflows-providers`
  - `supervised-agents`

## Status fields

Each document starts with a `## Status` section containing:

```markdown
- Status: evidence-collection
- Owner decision: pending
- Last evidence head: pending
```

Allowed status values are `draft`, `evidence-collection`, `evidence-ready`, and
`owner-decision-pending`. `retired` is deliberately not accepted by the
checker; retirement is an owner-gated action recorded outside an agent-authored
evidence document.

Allowed owner decision values are `pending`, `proceed`, `repeat-evidence`,
`defer`, and `stop`. Agents leave the value `pending`; only the owner records a
decision.

`Last evidence head` is `pending` while evidence is being collected, or a full
40-character lowercase commit SHA when the evidence is ready. That head must
match the exact evidence ledger update; run IDs are never repointed across
commits.

## Required sections

The checker in
[scripts/check_icp_retirement_evidence.py](../../../../scripts/check_icp_retirement_evidence.py)
requires these level-two sections in each domain document:

1. `Status`
2. `Scope and source lineage`
3. `Parity matrix` — Markdown table with `Property`, `Status`, `Evidence`, `Gap`
4. `Consumer inventory` — Markdown table with `Consumer`, `Current dependency`,
   `ICP target`, `Cutover action`, `Rollback path`
5. `Synthetic Adelphi import evidence` — labelled evidence fields including
   fixture path, synthetic source metadata, dry-run, rejects/conflicts,
   independent approval, apply/reconciliation, rollback/tombstone,
   replay/conflict, and no-duplicate proof
6. `Rollback proof`
7. `Gap register` — Markdown table with `Gap`, `Blocking`, `Status`,
   `Link or owner decision`; `evidence-ready`/`owner-decision-pending` documents
   may not contain a row with `Blocking: yes`
8. `Evidence` — exact commands, test results, budget measurements, and
   browser/role evidence status
9. `Owner decision`

Cutover actions in the consumer inventory use one of: `migrate`, `redirect`,
`retain as reference`, `owner decision`, or `pending`. Synthetic fixtures must
be clearly labelled synthetic and must not contain private pilot data; when the
status reaches `evidence-ready`, the fixture path must exist in the repository.

## Running the check

```bash
python3 scripts/check_icp_retirement_evidence.py
python3 scripts/check_icp_retirement_evidence.py --require-all
python3 -m pytest tests/test_icp_retirement_evidence.py -q
python3 scripts/icp_retirement_fixtures.py --check
python3 -m pytest tests/test_icp_retirement_fixtures.py -q
cargo test --locked -p kokonut-import --test retirement_fixtures
```

Default mode validates every `<domain>.md` present (including at least
`TEMPLATE.md` when copied and zero domain files during setup).
`--require-all` additionally requires all ten domain documents to exist.

## Non-claims

- No document in this directory marks a domain retired unless the owner records
  that decision outside agent-authored evidence.
- No legacy file, migration, workflow, script, Compose manifest, dashboard, or
  evidence archive is deleted by evidence PRs.
- Real source imports, production cutover, backup/restore, canary, rollback,
  independent review, and production acceptance remain owner-gated.
