# Harvest handling record — IH3 (OD-07/Wave 3)

**Status:** owner-selected bounded IH3 contract recorded and implemented 23 Dec
2026; **the bounded `HarvestHandlingRecord` core record, methods,
Candid/meta/TS bindings and PocketIC tests are implemented, while Inventory +
harvest remains evidence-collection / owner decision pending for remaining
gaps.** This document records the confirmed owner contract and implementation
evidence.

Source references:
`schemas/postgres/055_organic_certification.sql` (`harvest_handling_record`
and adjacent organic tables),
`rust/canisters/kokonut-core/src/lib.rs`,
`rust/canisters/kokonut-core/tests/inventory_harvest.rs`,
`docs/refactor/icp/incremental-scope-inventory-harvest.md`,
`docs/refactor/icp/retirement/inventory-harvest.md`,
`docs/refactor/icp/owner-decision-packet.md`.

## Legacy source facts

Legacy `harvest_handling_record` stores `location_id`, `harvest_event_id`,
`handling_date DATE`, `handling_type VARCHAR(100)` constrained to
`cleaning`/`sorting`/`grading`/`drying`/`processing`/`packaging`/
`storage`/`transport`, booleans `organic_segregated DEFAULT TRUE`,
`equipment_cleaned DEFAULT TRUE`, `temperature_controlled DEFAULT FALSE`,
`buyer_requirements_met DEFAULT TRUE`, `contamination_risk VARCHAR(50)`
constrained to `low`/`medium`/`high` default `low`,
`storage_conditions VARCHAR(200)`, `transport_conditions VARCHAR(200)`,
`organic_lot_number VARCHAR(100)`, `notes TEXT`, `evidence_urls JSONB`,
`metadata JSONB`, source fields and timestamps/actors. Adjacent
`055_organic_certification.sql` tables include `organic_certification_record`,
`organic_transition_plan`, `organic_input_audit`,
`organic_compliance_checklist` and `organic_readiness_assessment`.

## Owner-selected contract (23 Dec 2026)

Owner selected **Option A — bounded core `HarvestHandlingRecord`**:

| Field | Core representation | Validation / bounds |
|---|---|---|
| identity | `organization_id`, `handling_key`, `location_id`, `harvest_key` | stable IDs via existing core ID helper (1–120 UTF-8 bytes, trimmed); location validated via existing farm location check; harvest must exist in same organization |
| `handling_date` | required `String` | non-empty YYYY-MM-DD validation consistent with existing core date helper |
| `handling_type` | `HarvestHandlingType` | closed enum `Cleaning`, `Sorting`, `Grading`, `Drying`, `Processing`, `Packaging`, `Storage`, `Transport` |
| `organic_segregated`, `equipment_cleaned`, `temperature_controlled`, `buyer_requirements_met` | `Option<bool>` each | optional; `None` preserves unset distinct from true/false (no default invented) |
| `contamination_risk` | `Option<HarvestContaminationRisk>` | closed enum `Low`, `Medium`, `High`; absent remains `None` |
| `storage_conditions`, `transport_conditions` | `Option<String>` each | optional; trimmed non-empty max 200 UTF-8 bytes |
| `organic_lot_number` | `Option<String>` | optional; trimmed non-empty max 100 UTF-8 bytes |
| `notes` | `Option<String>` | optional; trimmed non-empty max 4096 UTF-8 bytes |
| `evidence_refs` | `Vec<String>` | optional/empty allowed; max 32 refs, each trimmed 1–120 UTF-8 bytes |
| `created_by` / `created_at_ns` | `Principal` / `u64` | server-set caller and time |

- Planned methods: `create_harvest_handling_record(input, idempotency_key)`,
  `get_harvest_handling_record(organization_id, handling_key)` query, and
  `list_harvest_handling_records(organization_id, after_handling_key, limit)`
  query with bounded cursor paging and `scanned`.
- Writes require `ManageRegistry` and reject registered agents; reads require
  `ReadRegistry` and reject registered agents; duplicate handling keys return
  `AlreadyExists`, foreign organizations receive `NotFound`, and multiple
  handling records per harvest are allowed. Receipt replay/conflict, audit
  action `harvest_handling_record_created`, tenant isolation and upgrade
  persistence follow existing core conventions. New appended storage map is
  planned at stable ID **77**.

## Implementation evidence (23 Dec 2026)

- Core adds `HarvestHandlingRecord`/`HarvestHandlingRecordInput`/
  `HarvestHandlingRecordPage`, `HarvestHandlingType` and
  `HarvestContaminationRisk` on appended storage map **77**; methods
  `create_harvest_handling_record`, `get_harvest_handling_record` and
  `list_harvest_handling_records` use existing farm location and harvest checks,
  `ManageRegistry`/`ReadRegistry`, registered-agent rejection, replay/conflict,
  audit, cursor paging and tenant isolation. Core methods increase from 230 to
  **233**; Candid/meta and generated TypeScript bindings are synced.
- PocketIC coverage is in
  `rust/canisters/kokonut-core/tests/inventory_harvest.rs::harvest_ih3_handling_record_validate_replay_isolation_paging_and_upgrade`.
- Budget: manifest-equivalent `kokonut_core` Wasm is **4615.9 KiB**
  (4,726,643 bytes; **504.1 KiB** headroom under the owner-raised 5120 KiB
  budget), SHA-256
  `f27c175f4d1fae7a5db6c5811b41a74566b3cda63a9841a725ddd0e45420dd61`.
- Verification: `cargo fmt --all --check`, `cargo clippy --locked -p
  kokonut_core --tests -- -D warnings`, `cargo test --locked -p kokonut_core
  --test inventory_harvest` (4 passed), `python3 -m pytest
  tests/test_icp_contract.py tests/test_icp_inventory_unit_mapping.py
  tests/test_icp_retirement_evidence.py tests/test_icp_traceability_crosswalk.py
  tests/test_icp_true_cost_crosswalk.py tests/test_icp_metric_fixtures.py
  tests/test_icp_candidate_check_mapping.py -q` (38 passed), frontend
  `npm run typecheck`, `npm run lint`, `npm test` (262 passed) and
  `npm run build`, retirement evidence/fixture checks,
  `scripts/check-tracked-secrets.sh`, `git diff --check`, and full
  `./scripts/ci-icp-pocket-ic.sh` exit 0 (233 core service methods, all four
  inventory/harvest PocketIC tests passed, 169 upgrade tests passed (3
  ignored)).

## Deferred / out of scope

- `metadata`, `source_system`, `source_id`, `source_raw`, legacy actors/
  timestamps; adjacent `055` organic certification workflow tables were
  deferred from IH3 and Phase 9 IH3b-1 now implements `OrganicCertificationRecord`/
  `OrganicTransitionPlan`/`OrganicComplianceChecklist`/`OrganicReadinessAssessment`
  in [IH3b-1 organic records](inventory-harvest-ih3b1-organic-records.md) and
  IH3b-2 `ProhibitedSubstanceRecord`/`BufferZone`/`OrganicInputAudit` in
  [IH3b-2 organic compliance](inventory-harvest-ih3b2-organic-compliance.md)
  after the required boundary measurement; organic claim
  verification formulas, binary/photo media, URL fetching, public projection,
  reporting/export parity, legacy deletion and domain retirement.

## Non-claims

- This implementation record does not add legacy schema migration, organic
  certification workflow, formulas, import, public reporting, retention policy,
  legacy deletion or domain retirement, and does not claim production or live
  integration.
- No organic certification workflow, default-value rule, consent/use-gate,
  media or reporting behavior is inferred beyond the recorded owner decision.
