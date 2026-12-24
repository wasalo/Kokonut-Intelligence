# Harvest handling record — IH3 (OD-07/Wave 3)

**Status:** owner-selected bounded IH3 contract recorded 23 Dec 2026;
**documentation-only scope record — no core record, method, Candid/binding,
workflow or organic certification formula is implemented yet, and Inventory +
harvest remains evidence-collection / owner decision pending.** This document
records the confirmed owner contract for a separate focused implementation PR.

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

## Deferred / out of scope

- `metadata`, `source_system`, `source_id`, `source_raw`, legacy actors/
  timestamps; adjacent `055` organic certification workflow tables remain
  outside this slice and deferred to separate owner decision; organic claim
  verification formulas, binary/photo media, URL fetching, public projection,
  reporting/export parity, legacy deletion and domain retirement.

## Non-claims

- This scope record does not implement code, schema, Candid/bindings, formulas,
  import, public reporting, retention policy, legacy deletion or domain
  retirement.
- No organic certification workflow, default-value rule, consent/use-gate,
  media or reporting behavior is inferred beyond the recorded owner decision.
