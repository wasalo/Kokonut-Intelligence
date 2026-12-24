# LCA assessment core record (OD-13 T5)

**Status:** owner-selected bounded core record contract recorded 23 Dec 2026;
**documentation-only scope record — no formula, schema, Candid, binding or core
method is implemented yet, and True cost + controls remains evidence-collection
/ owner decision pending.** This document records the confirmed owner contract
and non-claims for the next focused implementation PR. GRI indicator is
separately owner-disposed reporting-only/deferred in
[GRI indicator disposition](gri-indicator-disposition.md).

Source references:
`schemas/postgres/062_true_cost_accounting.sql`,
`schemas/seeds/062_true_cost_accounting.sql`,
`services/analytics/life_cycle.py`,
`services/analytics/gri_reporting.py`,
`docs/refactor/icp/true-cost-t5-owner-decision-packet.md`,
`docs/refactor/icp/true-cost-t5-secondary-tables-proposal.md`,
`docs/refactor/icp/retirement/true-cost.md`,
`docs/refactor/icp/incremental-scope-true-cost.md`,
`docs/refactor/icp/phase-8-domain-closure-plan.md`,
`docs/refactor/icp/owner-decision-packet.md`.

## Source facts

- Legacy `lca_assessment` has `location_id` (required), optional
  `crop_cycle_id`, `assessment_date DATE NOT NULL DEFAULT CURRENT_DATE`,
  `lifecycle_stage VARCHAR(100)` constrained to `input_production`,
  `cultivation`, `harvest`, `processing`, `transport`, `packaging`,
  `disposal`, `other`; `input_type VARCHAR(200) NOT NULL`; `quantity
  NUMERIC(12,4) NOT NULL DEFAULT 0`; free-form `unit VARCHAR(50) NOT NULL`;
  nullable `carbon_footprint_kg_co2e`, `water_footprint_liters`,
  `energy_footprint_kwh` and `waste_generated_kg` each `NUMERIC(12,4)
  DEFAULT 0`; `source_record_ids JSONB DEFAULT '[]'`; `status VARCHAR(50)
  NOT NULL DEFAULT 'draft'` constrained to `draft`, `verified`,
  `published`; `metadata JSONB`, `source_system`/`source_id`/`source_raw`,
  `created_at`/`updated_at`, `created_by`/`updated_by`.
- Legacy consumers `services/analytics/life_cycle.py` compute per-unit and
  summary/intensity reporting (stage grouping, float/rounding, zero-denominator
  fallbacks). Those formulas are reporting-only and are not part of this core
  record.

## Owner-selected contract (23 Dec 2026)

Owner selected **Option A — bounded core LCA assessment record** mapped to the
core `LcaAssessment` record:

| Field | Core representation | Validation / bounds |
|---|---|---|
| identity | `organization_id`, `assessment_key`, `location_id` | stable IDs via existing core ID helper (1–120 UTF-8 bytes, trimmed) |
| `crop_cycle_id` | `Option<String>` | optional bounded reference (1–120 UTF-8 bytes, trimmed) when present |
| `assessment_date` | required `String` | non-empty YYYY-MM-DD validation consistent with existing core date helper |
| `lifecycle_stage` | `LcaLifecycleStage` | closed enum `InputProduction`, `Cultivation`, `Harvest`, `Processing`, `Transport`, `Packaging`, `Disposal`, `Other` |
| `input_type` | required `String` | trimmed, non-empty, max 200 UTF-8 bytes |
| `unit` | required `String` | trimmed, non-empty, max 50 UTF-8 bytes; source-defined label preserved without unit conversion or semantic invention |
| `quantity_scaled` | required `u64` | exact `10^-4` fixed-point; zero allowed; legacy `NUMERIC(12,4)` bound `0..=999_999_999_999` (max `99,999,999.9999`); reject above bound; no float |
| `carbon_footprint_kg_co2e_scaled` | `Option<u64>` | optional; when present exact `10^-4`, zero allowed, bound `0..=999_999_999_999`; absent remains `None` (no invented zero for missing source value) |
| `water_footprint_liters_scaled` | `Option<u64>` | as above |
| `energy_footprint_kwh_scaled` | `Option<u64>` | as above |
| `waste_generated_kg_scaled` | `Option<u64>` | as above |
| `source_record_ids` | `Vec<String>` | optional/empty allowed; max 32 refs, each trimmed 1–120 UTF-8 bytes |
| `status` | `LcaAssessmentStatus` | `Draft` on create; strict forward-only adjacent updates `Draft -> Verified -> Published` via `update_lca_assessment_status`; reject same, backward, skipped and published terminal updates |
| `created_by` / `created_at_ns` | `Principal` / `u64` | server-set caller and time |

- **Methods planned for the focused implementation PR:**
  `create_lca_assessment(input, idempotency_key)`,
  `update_lca_assessment_status(organization_id, assessment_key, new_status,
  reason, evidence_refs, idempotency_key)`,
  `get_lca_assessment(organization_id, assessment_key)` query, and
  `list_lca_assessments(organization_id, after_assessment_key, limit)` query
  with bounded cursor paging and `scanned`.
- `update_lca_assessment_status` requires bounded reason (1–4096 bytes) and
  bounded evidence refs (max 32 refs, each 1–120 bytes), participates in
  receipt replay/conflict canonicalization, records audit action
  `lca_assessment_status_updated`, and create records
  `lca_assessment_created`.
- Writes require `ManageRegistry` and reject registered agents; reads require
  `ReadRegistry` and reject registered agents. Foreign organizations receive
  `NotFound`; the next free appended storage map (currently stable ID **76**)
  is used and upgrade-persisted. Multiple assessments per location are
  allowed; duplicate assessment keys return `AlreadyExists`.
- Candid is planned to add `LcaLifecycleStage`, `LcaAssessmentStatus`,
  `LcaAssessmentInput`, `LcaAssessment`, `LcaAssessmentPage` and the four
  methods above, with generated bindings synced; no public projection or
  reporting method is added.

## Deferred / out of scope

- Legacy `metadata`, `source_system`, `source_id`, `source_raw`,
  `created_at`/`updated_at`, `created_by`/`updated_by`; no raw JSON,
  private free text or unbounded fields.
- Legacy per-unit footprints, stage summary, carbon/water/energy/waste
  reporting formulas, float/rounding and zero-denominator fallbacks; these
  remain reporting-only under G3/OD-04/T6.
- GRI indicator core record/dynamic SQL consumer: owner selected Option B
  reporting-only/deferred in
  [GRI indicator disposition](gri-indicator-disposition.md).
- No table/row migration, legacy schema change, host/domain formula port,
  public view, report/export parity, chain call, binary media, credit/payment/
  treasury execution, legacy deletion, domain retirement or production
  acceptance.

## Non-claims

- This owner-selected scope record does not implement code, schema, formulas,
  Candid/bindings, import, public report, retention policy, legacy deletion or
  domain retirement.
- No formula, unit conversion, unit scale, rounding, lifecycle transition
  beyond the confirmed contract, authorization or reporting policy is inferred
  beyond the recorded owner decision.
