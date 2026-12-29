# Phase 9 synthetic import rehearsal — current-head evidence

**Status:** local synthetic/disposable rehearsal refreshed 29 Dec 2026 at
`develop` `77aaf013484c0c9ea71a6863b86e74e34baab99a` (after docs-only PR #522;
latest source-code merge is PR #517 `ffd417c557cfe144d19604b825d6a0a37243fe84`,
including summary visibility/retraction changes; the `kokonut-import` kernel and
synthetic fixtures are unchanged). This local run has no separate CI run
IDs; the base tree's reviewed-head/merge/run row is #522 in the
[exact-commit ledger](cutover-and-ledger.md). This rehearsal uses only the ten
clearly labelled synthetic Adelphi fixtures under
`tests/fixtures/icp-retirement/adelphi/` and the pure `kokonut-import` kernel
with its in-memory `ImportStore`. **No live source connection, credentials,
SQL, arbitrary URL, real export, target-canister write, production import,
private pilot data or owner acceptance is claimed or authorized.** Owner
direction (27 Dec 2026): synthetic/disposable only; real-source inputs remain
`PENDING — owner input` in the
[Phase 9 owner input manifest](phase-9-owner-input-manifest.md).

## 1. Commands and observed results

Run from the repository root at the head above:

| Command | Observed result |
|---|---|
| `python3 scripts/check_icp_retirement_evidence.py --require-all` | `ICP retirement evidence check passed: 10 domain document(s) valid` |
| `python3 scripts/icp_retirement_fixtures.py --check` | `ICP retirement fixture check passed: 10 synthetic domain fixtures valid` |
| `cargo test --locked -p kokonut-import --test retirement_fixtures` | `1 passed; 0 failed; 0 ignored` |
| `cargo test --locked -p kokonut-import` | `8 passed` unit tests, `1 passed` integration test, `0 failed` |
| `python3 -m pytest tests/test_icp_retirement_evidence.py tests/test_icp_retirement_fixtures.py tests/test_icp_candidate_check_mapping.py -q` | `13 passed` |

The fixture validation script verifies each fixture's schema, synthetic label,
tenant scope, source metadata, canonical synthetic checksum, mapping/record
shape, expected counts and rollback expectations. The Rust integration test
drives the real `kokonut-import` plan/dry-run/approval/apply/reconciliation/
rollback kernel against all ten fixtures. This local rehearsal does not
re-run the full CI or PocketIC suite; exact reviewed-head CI manifests remain
in the [exact-commit ledger](cutover-and-ledger.md).

## 2. Synthetic fixture baseline

Every fixture has `schema_version: 1`, `synthetic: true`,
`fixture_kind: synthetic-adelphi`, tenant scope `org-synthetic-adelphi`,
source version `1` and row count `2`:

| Domain | Synthetic source id | Canonical synthetic checksum | Rows | Baseline accepted | Rejected | Conflicts | Rollback tombstones |
|---|---|---|---:|---:|---:|---:|---:|
| Analytics + reporting | `synthetic-adelphi-analytics-reporting` | `a8d1766b60e798010fae0cdb722ac0c7ed5762436c15d8d528b540e9471c552f` | 2 | 2 | 0 | 0 | 2 |
| Farm operations | `synthetic-adelphi-farm-operations` | `ff34221604a82068adf34dde653867319c54f595857822d00b6af988e8da8ec6` | 2 | 2 | 0 | 0 | 2 |
| 8 Forms of Capital | `synthetic-adelphi-forms-capital` | `bcfd6fe988bb64e595752eb6874cc1791733e33d10df8f913be2938608d9c3c3` | 2 | 2 | 0 | 0 | 2 |
| Governance + strategy | `synthetic-adelphi-governance-strategy` | `05d4127c0f0592e8ac01e6b945a3b9134efcc1ff592c0aee807d68d4874ef859` | 2 | 2 | 0 | 0 | 2 |
| Inventory + harvest | `synthetic-adelphi-inventory-harvest` | `a8bd9c8bbc0e607aaaed311f10e15281468fb11086a76c4372390c3e9b7ccd15` | 2 | 2 | 0 | 0 | 2 |
| Metrics | `synthetic-adelphi-metrics` | `42fef75b9bd7eb4b5a8d11fbbdd67ca6f725216dc6b5b9915fa0123ae3e46e29` | 2 | 2 | 0 | 0 | 2 |
| Supervised agents | `synthetic-adelphi-supervised-agents` | `768e09b6e499364d2bb4fe5d5f8d4289272b00f32da51990dcc004a6da3f701c` | 2 | 2 | 0 | 0 | 2 |
| Traceability | `synthetic-adelphi-traceability` | `6b60b6866f37b6662e5461e578a56bc07104054e3f015af8a263190009e36069` | 2 | 2 | 0 | 0 | 2 |
| True cost + controls | `synthetic-adelphi-true-cost` | `ef61df1aabdaad6e181560d0b1c45412d05f3b6c0129ab9083a3885f55770c0c` | 2 | 2 | 0 | 0 | 2 |
| Workflows + providers | `synthetic-adelphi-workflows-providers` | `ee306010189c1b18150cec401246b71bb7835881dc33102a7bc13ad60957d3d2` | 2 | 2 | 0 | 0 | 2 |

## 3. Drill behavior confirmed for every fixture

- **Plan and dry-run:** plan creation succeeds; baseline dry-run reports
  `2 accepted, 0 rejected, 0 conflicts`; every result is `Pending`; unapproved
  dry-run cannot apply; deterministic replay returns the identical dry-run
  result.
- **Independent approval:** requester self-approval is rejected; the
  independent synthetic reviewer approves and the dry-run becomes applicable.
- **Atomic apply and reconciliation:** the in-memory `ImportStore` applies two
  records, reports `reconciles=true`, rejects duplicate plan apply and leaves
  zero partial records when an apply-time target conflict occurs.
- **Rollback and tombstones:** requester rollback is rejected; the original
  independent reviewer rollback reports `2 rolled back`, two stored tombstones,
  `applied=0`, `reconciles=true`, zero remaining records, and rejects a second
  rollback.
- **Conflict case:** existing target ids produce `1 accepted, 0 rejected,
  1 conflict`; the conflicted dry-run cannot apply and writes nothing.
- **Rejection case:** the missing mapping produces `1 accepted, 1 rejected,
  0 conflicts`; the rejected dry-run cannot apply and writes nothing.
- **Replay identity:** changing a record payload digest under the same plan key
  changes the replay key.

The drill is limited to the in-memory `ImportStore` adapter and the synthetic
fixtures. It is not evidence for live source behavior, client target-receipt
apply, canister `kokonut_import` state, real data quality, production rollback,
backup/restore or owner approval. The separate canister receipt/reconciliation
evidence remains recorded in [import-canister.md](import-canister.md); no new
canister or PocketIC run is claimed by this rehearsal.

## 4. Related Phase 9 preparation records

- [Phase 9 readiness inputs](phase-9-readiness-inputs.md) — owner directions
  and `PENDING — owner input` fields.
- [Phase 9 owner input manifest](phase-9-owner-input-manifest.md) — structured
  per-domain real-source import manifest (all owner fields `PENDING`).
- [Phase 9 owner decision forms](phase-9-owner-decision-forms.md) — crypto,
  operations, import and EAS/Celo testnet forms.
- [Phase 9 Adelphi acceptance matrix](phase-9-adelphi-acceptance-matrix.md) —
  per-domain evidence and owner decision status.
- [Domain retirement evidence](retirement/README.md) — ten per-domain decision
  packets, all `evidence-collection` / `owner decision: pending`.
- [Exact-commit ledger](cutover-and-ledger.md) — reviewed-head evidence and
  CI/Security/ICP run IDs.

## 5. Non-claims

This rehearsal is synthetic and disposable only. It does not authorize or
claim a real source export, checksum/row-count mapping for private data, SQL or
source connection, credentials, import plan/apply/reconciliation/rollback
against real targets, canister `kokonut_import` new test evidence, production
deployment/acceptance, retention/TTL/legal-hold policy, browser acceptance,
live provider/chain action, legacy deletion or domain retirement.
