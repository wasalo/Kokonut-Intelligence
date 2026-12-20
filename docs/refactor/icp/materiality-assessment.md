# Materiality assessment core record (OD-13 T5)

**Status:** owner-selected bounded core record recorded and implemented 20 Dec
2026; True cost + controls remains evidence-collection / owner decision pending
for remaining gaps. LCA assessment and GRI indicator secondary tables, T6
reporting parity and legacy consumer cutover remain pending. No legacy table,
formula, report or export is deleted or ported by this slice.

## Owner-selected contract

Legacy `materiality_assessment` selected fields mapped to the bounded core
`MaterialityAssessment` record:

| Field | Core representation | Validation / bounds |
|---|---|---|
| identity | `organization_id`, `assessment_key`, `location_id` | stable IDs via existing core ID helper (1–120 UTF-8 bytes, trimmed) |
| `assessment_date` | required `String` | non-empty YYYY-MM-DD validation consistent with existing core date helper |
| `stakeholder_group` | `MaterialityStakeholderGroup` | closed enum `Farmers`, `Workers`, `Community`, `Funders`, `Buyers`, `Regulators`, `Other` |
| `material_topic` | required `String` | trimmed, non-empty, max 200 UTF-8 bytes |
| `topic_category` | `MaterialityTopicCategory` | closed enum `Environmental`, `Social`, `Economic`, `Governance`, `Other` |
| `importance_to_stakeholder` | required `u8` | 1–5 inclusive |
| `importance_to_business` | required `u8` | 1–5 inclusive |
| `current_performance` | `Option<u8>` | optional; when present 1–5 inclusive |
| `priority_level` | derived `MaterialityPriorityLevel` | legacy rule: `High` when both importances >=4; `Medium` when either >=3; else `Low` |
| `status` | `MaterialityAssessmentStatus` | `Draft` on create; explicit terminal `Draft -> Published` via `publish_materiality_assessment` |
| `created_by` / `created_at_ns` | `Principal` / `u64` | server-set caller and time |

- Methods: `create_materiality_assessment(input, idempotency_key)`,
  `publish_materiality_assessment(organization_id, assessment_key, reason,
  evidence_refs, idempotency_key)`, `get_materiality_assessment(organization_id,
  assessment_key)` query, and `list_materiality_assessments(organization_id,
  after_assessment_key, limit)` query with bounded cursor paging and
  `scanned`.
- `publish_materiality_assessment` requires bounded reason (1–4096 bytes) and
  bounded evidence refs (max 32 refs, each 1–120 bytes), participates in
  receipt replay/conflict canonicalization, and records audit action
  `materiality_assessment_published`; create records
  `materiality_assessment_created`.
- Writes require `ManageRegistry` and reject registered agents; reads require
  `ReadRegistry` and reject registered agents. Foreign organizations receive
  `NotFound`; storage map 75 is appended and upgrade-persisted. Multiple
  assessments per location are allowed; duplicate assessment keys return
  `AlreadyExists`.
- Candid adds `MaterialityStakeholderGroup`, `MaterialityTopicCategory`,
  `MaterialityPriorityLevel`, `MaterialityAssessmentStatus`,
  `MaterialityAssessmentInput`, `MaterialityAssessment`,
  `MaterialityAssessmentPage` and the four methods above; core service methods
  increase from 222 to **226**.

## Deferred / out of scope

- Legacy free-text `notes`; legacy `metadata`, `created_at`/`updated_at`
  and `created_by`/`updated_by` legacy actor fields (server audit fields are
  set by core).
- Legacy GRI compliance/materiality matrix report formulas, priority/category
  counts, averages and note rendering remain reporting-only and are not ported.
- LCA assessment and GRI indicator tables; no credit, payment, chain call,
  binary media, public projection or legacy deletion.

## Verification

- `cargo test --locked -p kokonut-core --test materiality_assessment`;
  `cargo test --locked -p kokonut-core --test worker_safety`;
  `cargo test --locked -p kokonut-core --test living_wage`;
  `python3 -m pytest tests/test_icp_contract.py tests/test_icp_true_cost_crosswalk.py tests/test_icp_retirement_evidence.py -q`;
  candidate crosswalk fixture `tests/fixtures/icp/true_cost_crosswalk.json`.
- Full gate: `./scripts/ci-icp-pocket-ic.sh` exit 0 with all eight manifest/contract artifacts valid, **226 core service methods**, full Rust/PocketIC suite including materiality and worker-safety tests, and **152 upgrade tests passed (3 ignored)**.
- Artifact budget: 4096 KiB unchanged; manifest-equivalent `kokonut_core`
  Wasm is **3997.7 KiB** (4,093,679 bytes; **98.3 KiB** headroom under the
  unchanged 4096 KiB budget), SHA-256
  `16233e164579c5fe213c8d9f7b24243d68c91ed03460bed0928e12be8034db02`.
- Browser/role evidence: no signed-in Orca capture; OD-02 explicit batch
  deferral 19 Dec 2026 keeps the gate open with no browser acceptance claim.
