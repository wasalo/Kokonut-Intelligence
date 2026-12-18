# Procurement / supplier comparison — ICP scope proposal (OD-09)

**Status:** documentation-only source inventory and owner questions prepared
17 Dec 2026 in response to the OD-09 scope decision that procurement/supplier
comparison is in ICP scope. **Owner selected the first slice on 17 Dec 2026:
`supplier_profile` + `supplier_quality_assessment` only (recorded and clarified
below); implemented in
[procurement supplier slice](procurement-supplier-slice.md); other five
tables, public views and computation formulas are deferred / reporting-only. No
field/formula/currency conversion, candidate-script change, legacy deletion or
script retirement is implemented by this document.**

Source basis: `schemas/postgres/082_procurement.sql`,
`services/analytics/procurement.py`,
`scripts/check-procurement-supplier-comparison-disposable.py`, and
[procurement/solution lifecycle scope](procurement-solution-lifecycle-scope.md).

## Legacy source inventory (starting tables)

| Table | Source columns / constraints (factual inventory) |
|---|---|
| `supplier_profile` | `id`, `partner_id` (FK nullable), `name`, `supplier_type`, `product_categories` (TEXT[]), `quality_rating` NUMERIC(3,2) 0–1 default 0.5, `reliability_score` NUMERIC(3,2) 0–1 default 0.5, `delivery_lead_time_days` INTEGER default 7, `minimum_order_qty` NUMERIC(12,2), `minimum_order_unit`, `payment_terms`, contact fields (`contact_name`/`contact_phone`/`contact_email`), `address`, `status` (`active`/`inactive`/`suspended`/`blacklisted`), `metadata` JSONB, timestamps |
| `supply_agreement` | `id`, `supplier_id` (FK), `location_id` (FK nullable), `agreement_name`, `product_category`, `negotiated_price_per_unit` NUMERIC(12,4), `price_unit`, `minimum_order_qty` NUMERIC(12,2), `currency` default `USD`, `valid_from`, `valid_until`, `payment_terms`, `delivery_terms`, `quality_requirements`, `status` (`draft`/`active`/`expired`/`terminated`), `metadata`, timestamps |
| `purchase_order` | `id`, `location_id` (FK nullable), `supplier_id` (FK), `agreement_id` (FK nullable), `order_number` (UNIQUE), `order_type` (`individual`/`group_buy`), `group_buy_id` (FK nullable), `order_date`, `expected_delivery`, `actual_delivery`, `total_amount` NUMERIC(15,2), `currency` default `USD`, `discount_pct` NUMERIC(5,2) default 0, `shipping_cost` NUMERIC(12,2) default 0, `notes`, `status` (`draft`/`submitted`/`confirmed`/`shipped`/`delivered`/`invoiced`/`paid`/`cancelled`), `metadata`, timestamps, `created_by` |
| `purchase_order_item` | `id`, `order_id` (FK), `inventory_event_id` (FK nullable), `product_name`, `product_category`, `quantity` NUMERIC(12,4), `unit`, `unit_price` NUMERIC(12,4), `discount_pct`, `total_price` NUMERIC(15,2), `quality_grade`, `organic_certified` default FALSE, `notes`, `metadata`, `created_at` |
| `group_buy` | `id`, `organizer_location_id` (FK nullable), `group_buy_name`, `product_category`, `target_quantity` NUMERIC(12,2), `unit`, `volume_discount_threshold` NUMERIC(12,2), `volume_discount_pct` NUMERIC(5,2), `current_quantity` NUMERIC(12,2) default 0, `participant_count` INTEGER default 0, `start_date`, `end_date`, `status` (`open`/`closed`/`ordered`/`delivered`/`cancelled`), `metadata`, timestamps, `created_by` |
| `group_buy_participation` | `id`, `group_buy_id` (FK), `location_id` (FK), `committed_quantity` NUMERIC(12,2), `unit`, `order_id` (FK nullable), `status` (`committed`/`ordered`/`delivered`/`cancelled`), `metadata`, timestamps, UNIQUE(`group_buy_id`, `location_id`) |
| `supplier_quality_assessment` | `id`, `supplier_id` (FK), `assessment_date`, `delivery_timeliness_score`/`product_quality_score`/`pricing_fairness_score`/`communication_score`/`overall_score` (NUMERIC(3,2) 0–1 nullable), `assessed_by` (FK staff nullable), `notes`, `metadata`, `created_at` |

Legacy views: `v_public_procurement_summary` (order/supplier/location/item-count
projection filtered by verified/published farm registry existence) and
`v_group_buy_status` (group-buy target/current quantities and computed
`discount_achieved` boolean `current_quantity >= volume_discount_threshold`
when threshold non-null). No public view or public projection is approved for
ICP by this proposal.

## Legacy computation facts (not approved formulas)

`services/analytics/procurement.py` uses Python floats and `round(..., 2)`/`round(..., 1)`:

- **`compute_supplier_comparison`**: starts from active `supplier_profile`,
  left joins non-`cancelled` `purchase_order`, optional location and
  product-category filters (category via `EXISTS` on `purchase_order_item`),
  latest `supplier_quality_assessment.overall_score` by `assessment_date DESC
  LIMIT 1`; returns supplier fields plus `order_count`, `total_spend`,
  `avg_order_value`, `avg_discount_pct`, ordered by `quality_rating DESC,
  reliability_score DESC`. No tie-breaker is defined for equal assessment
  dates or equal ratings.
- **`compute_procurement_efficiency`**: counts total/paid/cancelled orders,
  sums/averages order amounts and discounts; cycle days
  `AVG(EXTRACT(EPOCH FROM (actual_delivery - order_date)) / 86400)` only for
  non-null actual delivery; on-time = `actual_delivery <= expected_delivery`,
  late = `actual_delivery > expected_delivery`; completion
  `paid/total*100` and on-time `on_time/(on_time+late)*100` rounded 1 with
  zero-guard 0; spend/avg/discount rounded 2; cycle days rounded 1; group buys
  joined counts distinct `group_buy` rows with statuses
  `open`/`closed`/`ordered`/`delivered`.
- **`compute_bulk_savings`**: group buy plus non-cancelled participating
  orders with participation committed quantity; `total_actual` sums
  `purchase_order.total_amount`; `total_discount` sums
  `total_amount * discount_pct / 100`; `total_shipping` sums `shipping_cost`;
  `estimated_individual = total_actual + total_discount +
  total_shipping * participant_count`; `savings = estimated_individual -
  total_actual`; `savings_pct = savings / estimated_individual * 100`
  (zero-guard 0); `total_shipping_savings = savings - total_discount`; all
  money/pct rounded 2. Legacy `create_group_buy` performs a direct insert and
  commit; no core mutation is approved here.
- Disposable check `check-procurement-supplier-comparison-disposable.py`
  exercises the supplier-comparison query against a disposable PostgreSQL
  fixture; no ICP equivalent exists today.

## Owner selection (17 Dec 2026)

Owner selected a **first bounded implementation slice** limited to
`supplier_profile` + `supplier_quality_assessment`:

- **Scope:** `supplier_profile` and `supplier_quality_assessment` only.
  `supply_agreement`, `purchase_order`, `purchase_order_item`, `group_buy`,
  `group_buy_participation`, legacy views and consumers are deferred / out of
  the first slice.
- **Supplier fields:** stable key, `name` (max 255 bytes), optional
  `supplier_type` (max 100 bytes), bounded `product_categories`,
  `quality_rating` and `reliability_score` as integer basis points `0–10000`,
  `delivery_lead_time_days`, `payment_terms` (max 100 bytes), and status
  `Active`/`Inactive`/`Suspended`/`Blacklisted`. Contact, address, metadata,
  source-raw, minimum-order and partner-reference fields are not selected.
- **Assessment fields:** stable key, supplier key, assessment date, five
  optional scores as integer basis points (`delivery_timeliness_score`,
  `product_quality_score`, `pricing_fairness_score`, `communication_score`,
  `overall_score`), `notes` (max 4096 bytes), actor and timestamp.
- **Authorization and behavior:** writes require `ManageRegistry`; registered
  agents are rejected; replay/conflict, audit, paging and cross-tenant
  isolation are required.
- **Formulas:** supplier comparison, procurement efficiency and bulk-savings
  computations remain reporting-only and are not ported.
- **Owner clarifications (17 Dec 2026):**
  - `product_categories` max 32 entries, each trimmed non-empty 1–120 UTF-8
    bytes; empty list allowed.
  - Preserve legacy defaults when omitted: `quality_rating`/`reliability_score`
    `5000` basis points, `delivery_lead_time_days` non-negative `u32` default
    `7`, `status` default `Active` (all four selected enum values accepted);
    `supplier_type`/`payment_terms` optional.
  - First slice is create/get/list only; supplier profiles and assessments are
    immutable/append-only; no supplier update or status transition method yet.
  - Supplier record adds no extra server timestamp/actor metadata; assessment
    carries server-set `actor` Principal + `created_at_ns`, optional
    `supplier_key` filter for org-scoped assessment paging, YYYY-MM-DD length
    validation on `assessment_date`, optional notes 1–4096 bytes.
- Implemented in the separate focused PR recorded in
  [procurement-supplier-slice.md](procurement-supplier-slice.md); no schema or
  formula is implemented by this proposal document.

## Owner questions before a focused port/implementation PR

1. **Record scope:** which of the seven tables belong in ICP scope for the
   first slice — e.g. supplier profile + quality assessments + supplier
   comparison only, or also supply agreements, purchase orders/items and group
   buys/participations? Is any table explicitly deferred/legacy-reference?
2. **Fields/bounds/privacy:** exact selected columns and bounded types
   (strings lengths, list bounds, enums versus strings), disposition of
   `metadata`/JSON arrays/contact/address/notes and staff/partner references;
   no introduction of PII/contact fields without consent/privacy rules.
3. **Units/scales/rounding:** integer representation for USD amounts and
   optional multi-currency (`currency` default USD; no FX conversion approved),
   quantities, discounts and 0–1 quality/reliability/assessment scores (for
   example basis points vs scaled integer — owner must choose); exact
   rounding or precision-rejection rule; no float money.
4. **Lifecycle/human gates/authorization:** whether supplier/order/agreement/
   group-buy/assessment mutations are in scope or read-only/comparison-only;
   exact status transition rules and terminal states, independent human
   review/approval, actor permissions, organization/location tenant scoping
   (including suppliers/orders with nullable location), replay/conflict,
   paging, audit and cross-tenant denial.
5. **Formula/reporting disposition:** whether supplier comparison,
   procurement efficiency and bulk savings computations are core methods,
   reporting-only, deferred, or rejected; how legacy tie-breaking, zero
   guards, float/rounding and latest-assessment selection are handled; public
   view/export/dashboard consumers remain owner-gated.
6. **Port acceptance:** focused PR(s), synthetic fixture only, Rust/PocketIC
   tests, Candid/bindings and ≤4096 KiB budget evidence; no legacy script,
   table, view or evidence deletion before separate owner acceptance.

## Non-claims

No ICP procurement/supplier schema, formula, currency/scale policy, route,
report, port, candidate-check change, legacy deletion, script retirement,
domain retirement, cutover or production acceptance is approved or claimed.
