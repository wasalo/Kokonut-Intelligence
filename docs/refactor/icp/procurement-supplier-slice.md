# Procurement supplier slice — profiles and quality assessments (OD-09)

**Status:** owner-selected first slice recorded and implemented 17 Dec 2026;
Procurement/solution lifecycle remains owner-decision pending for the remaining
tables, formulas, views, consumers and solution lifecycle graph. No legacy
script/table/view/evidence is deleted or retired, and no production/live
integration is claimed.

## Owner-selected and clarified contract (17 Dec 2026)

Only `supplier_profile` and `supplier_quality_assessment` are in this first
slice. Other procurement tables (`supply_agreement`, `purchase_order`,
`purchase_order_item`, `group_buy`, `group_buy_participation`), supplier
comparison/efficiency/bulk-savings formulas, public views and consumers remain
deferred or reporting-only.

### `SupplierProfile`

| Field | Core representation | Validation / defaults |
|---|---|---|
| identity | `organization_id`, `supplier_key` | stable core IDs, trimmed 1–120 UTF-8 bytes |
| `name` | required `String` | trimmed, non-empty, max 255 UTF-8 bytes |
| `supplier_type` | `Option<String>` | optional; trimmed, non-empty, max 100 UTF-8 bytes |
| `product_categories` | `Vec<String>` | max 32 entries; each trimmed, non-empty, 1–120 UTF-8 bytes; empty list allowed |
| `quality_rating` | `u32` basis points | `0–10000`; when omitted defaults to legacy `5000` (`0.5`) |
| `reliability_score` | `u32` basis points | `0–10000`; when omitted defaults to legacy `5000` (`0.5`) |
| `delivery_lead_time_days` | `u32` non-negative days | when omitted defaults to legacy `7` |
| `payment_terms` | `Option<String>` | optional; trimmed, non-empty, max 100 UTF-8 bytes |
| `status` | `SupplierStatus` | `Active`/`Inactive`/`Suspended`/`Blacklisted`; optional, defaults to `Active` |

No additional supplier server timestamp/actor fields, contact/address/partner/
minimum-order/metadata/source fields are added in this slice.

### `SupplierQualityAssessment`

| Field | Core representation | Validation / bounds |
|---|---|---|
| identity | `organization_id`, `assessment_key`, `supplier_key` | stable core IDs; supplier must exist in the same organization |
| `assessment_date` | required `String` | non-empty, YYYY-MM-DD length validation consistent with existing core date helper |
| five scores | `Option<u32>` basis points | `delivery_timeliness_score`, `product_quality_score`, `pricing_fairness_score`, `communication_score`, `overall_score`; each optional `0–10000` |
| `notes` | `Option<String>` | optional; trimmed, non-empty, max 4096 UTF-8 bytes |
| `actor` / `created_at_ns` | `Principal` / `u64` | server-set caller and time |

Assessments are append-only (`create`/`get`/`list` only); no update/delete
mutation is added.

### Methods, authorization and storage

- `create_supplier_profile(input, idempotency_key)`,
  `get_supplier_profile(organization_id, supplier_key)` query,
  `list_supplier_profiles(organization_id, after_supplier_key, limit)` query.
- `create_supplier_quality_assessment(input, idempotency_key)`,
  `get_supplier_quality_assessment(organization_id, assessment_key)` query,
  `list_supplier_quality_assessments(organization_id, supplier_key:
  Option<String>, after_assessment_key, limit)` query; optional supplier filter
  uses a per-supplier index so paging remains bounded.
- Writes require `ManageRegistry` and reject registered agents; reads require
  `ReadRegistry` and reject registered agents. Foreign organizations receive
  `NotFound`; duplicate supplier/assessment keys return `AlreadyExists`; create
  requests participate in receipt replay/conflict canonicalization.
- Append-only storage maps: 62 `SUPPLIER_PROFILES`, 63
  `SUPPLIER_QUALITY_ASSESSMENTS`, 64 `SUPPLIER_ASSESSMENT_BY_SUPPLIER`; audit
  actions `supplier_profile_created` and
  `supplier_quality_assessment_created`.
- Only create/get/list paging and upgrade persistence are implemented; no
  supplier update or status transition method is in this slice.

## Deferred / out of scope

- `supply_agreement`, `purchase_order`, `purchase_order_item`, `group_buy`,
  `group_buy_participation`, public procurement views and analytics consumers.
- Supplier comparison, procurement efficiency and bulk-savings formulas,
  legacy float/rounding/zero-guard rules and legacy contact/address/partner/
  staff/metadata/source fields.
- Solution lifecycle first slice remains separately owner-selected; no solution
  identity/event code, legacy deletion, migration/import, reporting parity,
  status transition, credit/payment, chain call or binary media is included.

## Evidence (17-18 Dec 2026)

- `./scripts/ci-icp-pocket-ic.sh` completed with exit 0: all eight
  manifest/contract artifacts valid, **198 core service methods**, full
  Rust/PocketIC suite including two `supplier_registry.rs` tests and 143
  upgrade tests (3 ignored).
- Manifest-equivalent `kokonut_core` artifact: **3779.2 KiB** (< 4096 KiB;
  **316.8 KiB** headroom), SHA-256
  `04862cdaf4dfac8b73deec1e3b3ea263a2946120d2c42b8e70b39d66db8691a9`.
- Frontend `npm run typecheck` and `npm test` passed (247 tests); Python
  contract/evidence/candidate-mapping tests passed; `cargo fmt --all --check`,
  `cargo clippy --locked -p kokonut_core --tests -- -D warnings`,
  `git diff --check` and `scripts/check-tracked-secrets.sh` passed.
