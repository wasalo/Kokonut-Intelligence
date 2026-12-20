# Class C1 source-governance gap disposition (OD-03)

**Status:** documentation-only source-governance disposition; **no metadata is
selected or confirmed, no readiness class is changed, no formula or schema is
implemented, and the Metrics domain remains evidence-collection / owner
decision pending.** This document records the 15 manifest class C1 keys from
`schemas/seeds/000_metric_definitions.sql`, their layering against later seeds
`006_pilot_farm_dao.sql`/`022_metric_governance.sql`, schema facts, legacy
calculator facts, and open source-governance questions. It does not select a
canonical formula, unit, status filter or policy.

Source references: `schemas/seeds/000_metric_definitions.sql`,
`schemas/seeds/006_pilot_farm_dao.sql`,
`schemas/seeds/021_metric_versions.sql`,
`schemas/seeds/022_metric_governance.sql`,
`schemas/postgres/001_locations.sql`,
`schemas/postgres/002_crops.sql`,
`schemas/postgres/003_operations.sql`,
`schemas/postgres/004_finance.sql`,
`schemas/postgres/005_environmental.sql`,
`schemas/postgres/006_web3.sql`,
`schemas/postgres/007_modeled_outputs.sql`,
`schemas/postgres/013_prd_completion.sql`,
`schemas/postgres/017_fr_gaps.sql`,
`schemas/postgres/024_metric_governance_enforcement.sql`,
`schemas/postgres/315_temporal_semantics.sql`,
`schemas/postgres/353_crop_cycle_noi_view.sql`,
`schemas/postgres/527_location_consistent_crop_cycle_noi_inputs.sql`,
`extensions/kokonut-hooks/src/metrics-calculator.ts`,
`services/metrics/calculators/*`,
`docs/refactor/icp/metric-formula-manifest.json`,
`docs/refactor/icp/metric-readiness-classification.md`,
`docs/refactor/icp/metric-retirement-scope.md`,
`docs/refactor/icp/metric-legacy-calculator-helper-disposition.md`.

## 1. Scope and key list

The committed manifest classifies 15 of the 141 unique seeded keys as class C1
(description, formula, source tables, inclusion/exclusion, unit, data type and
update frequency present; `version`, `active`, `validation_tests`, `owner`,
`report_usage` and `deprecation_policy` missing in the manifest row). All 15
originate in `schemas/seeds/000_metric_definitions.sql` and each has one
legacy `services/metrics/calculators` module.

| Metric key | 000 seed formula | 000 unit / data_type | 000 source tables | Legacy calculator module |
|---|---|---|---|---|
| `allocated_shared_cost` | `SUM(crop_cost_allocation.allocated_amount)` | `currency` / `currency` | `crop_cost_allocation`, `expense_event` | `services/metrics/calculators/allocated_shared_cost.py` |
| `attestation_coverage` | `COUNT(published) / COUNT(eligible) * 100` | `percentage` / `percentage` | `attestation_record`, `mrv_claim` | `services/metrics/calculators/attestation_coverage.py` |
| `baseline_asset_value` | `location.baseline_asset_value` | `currency` / `currency` | `location` | `services/metrics/calculators/baseline_asset_value.py` |
| `baseline_cash_flow` | `location.baseline_cash_flow` | `currency` / `currency` | `location` | `services/metrics/calculators/baseline_cash_flow.py` |
| `baseline_cost` | `location.baseline_cost` | `currency` / `currency` | `location` | `services/metrics/calculators/baseline_cost.py` |
| `baseline_revenue` | `location.baseline_revenue` | `currency` / `currency` | `location` | `services/metrics/calculators/baseline_revenue.py` |
| `biodiversity_delta` | `after_observation.species_count - baseline.species_count` | `count` / `count` | `species_observation` | `services/metrics/calculators/biodiversity_delta.py` |
| `crop_noi` | `net_crop_revenue - direct_crop_cost - allocated_shared_cost` | `currency` / `currency` | `noi_snapshot`, `crop_cycle` | `services/metrics/calculators/crop_noi.py` |
| `crop_revenue` | `SUM(sales_event.total_amount) WHERE status = verified` | `currency` / `currency` | `sales_event`, `crop_cycle` | `services/metrics/calculators/crop_revenue.py` |
| `digital_lego_usage` | `COUNT(DISTINCT protocol_id) WHERE verified = true` | `count` / `count` | `digital_lego_usage` | `services/metrics/calculators/digital_lego.py` |
| `direct_crop_cost` | `SUM(expense_event.amount) WHERE crop_cycle_id IS NOT NULL AND allocation_method = direct` | `currency` / `currency` | `expense_event`, `crop_cycle` | `services/metrics/calculators/direct_crop_cost.py` |
| `net_crop_revenue` | `crop_revenue - SUM(return_amount + discount_amount)` | `currency` / `currency` | `sales_event`, `crop_cycle` | `services/metrics/calculators/net_crop_revenue.py` |
| `operating_margin_pct` | `crop_noi / net_crop_revenue * 100` | `percentage` / `percentage` | `noi_snapshot`, `crop_cycle` | `services/metrics/calculators/operating_margin.py` |
| `value_flowed` | `SUM(value_flow_event.amount) WHERE verified = true AND is_excluded = false` | `currency` / `currency` | `value_flow_event` | `services/metrics/calculators/value_flowed.py` |
| `wallet_retention` | `COUNT(DISTINCT wallet_id) WHERE active_in_current AND active_in_prior` | `count` / `count` | `wallet_activity_event`, `wallet_profile` | `services/metrics/calculators/wallet_retention.py` |

`schemas/seeds/000_metric_definitions.sql` also seeds `loss_rate_pct` and
`soil_carbon_delta`. Both are manifest class A (implemented) and are outside
the 15-key C1 list, but they share the same seed-layering mechanics below (for
example, `006_pilot_farm_dao.sql` redefines `loss_rate_pct` with a `* 100`
percentage formula and unit `%`, and `022_metric_governance.sql` adds its
validation text); this document records that overlap but does not re-dispose
those two implemented keys.

## 2. Seed layering and schema mechanics

1. **`000_metric_definitions.sql`** inserts 17 rows with only `metric_key`,
   `display_name`, `description`, `formula`, `source_tables`,
   `inclusion_rules`, `exclusion_rules`, `unit`, `data_type` and
   `update_frequency`, using `ON CONFLICT (metric_key) DO NOTHING`. In
   `schemas/postgres/007_modeled_outputs.sql`, `metric_definition` has
   `owner` nullable, `version INTEGER DEFAULT 1`, `active BOOLEAN DEFAULT TRUE`;
   later migrations add governance columns: `013_prd_completion.sql` adds
   `validation_tests JSONB DEFAULT '[]'`, `report_usage TEXT[] DEFAULT '{}'`
   and `deprecation_policy TEXT` (plus `definition_state`); `029` adds
   stakeholder/participatory columns and `180` adds `category`. The manifest
   row for each C1 key reflects the 000 first-occurrence record (fields not
   in the 000 INSERT are `null`, even where schema defaults or later seeds
   populate them).
2. **`006_pilot_farm_dao.sql`** re-inserts the same 17 keys with explicit IDs
   and `ON CONFLICT (metric_key) DO UPDATE`, overwriting `display_name`,
   `description`, `formula`, `source_tables`, `inclusion_rules`,
   `exclusion_rules`, `unit`, `data_type`, `owner`, `version`,
   `update_frequency`, `active` and `updated_at`. It sets `owner = 'platform'`,
   `version = 1`, `active = TRUE` for all 17 and does not include
   `validation_tests`, `report_usage` or `deprecation_policy` in its INSERT
   column list, so those columns are left as-is. Its comment says "16 governed
   metrics from PRD Section 12" while the INSERT lists 17 rows.
3. **`021_metric_versions.sql`** inserts one `metric_version` row
   (`version = 1`, copying the current `metric_definition.formula`, reason
   "Seeded from metric_definition at platform initialization") for every
   metric definition (`ON CONFLICT DO NOTHING`). Executed after 006, the copied
   formula is the 006 version.
4. **`022_metric_governance.sql`** executes 18 `UPDATE metric_definition`
   statements setting `validation_tests`, `report_usage` and
   `deprecation_policy` for 17 unique keys (all 15 C1 keys plus
   `loss_rate_pct` and `soil_carbon_delta`). `baseline_cost` is updated twice:
   the second statement overwrites the first with
   `report_usage = ARRAY['Crop NOI Dashboard', 'Eagle View Financial']` and
   validation description "Cost cannot be negative" (both keep `value >= 0`).
   All 15 C1 keys receive 022 governance values even though the manifest's C1
   rows preserve `null` for those fields.
5. **`024_metric_governance_enforcement.sql`** installs the
   `record_metric_definition_version` BEFORE UPDATE trigger: if `formula`,
   `source_tables`, `inclusion_rules`, `exclusion_rules`, `unit` or
   `data_type` differs, it bumps `NEW.version` to `OLD.version + 1` when
   `NEW.version <= OLD.version` and inserts a `metric_version` row. The 022
   updates do not touch those monitored fields (no version bump from 022); a
   006 upsert would trigger version recording if 024 is already applied when
   seeds run, and ordering of schema migrations versus seed execution is a
   source-governance question rather than an inferred runtime fact.
6. Legacy output schema (`007_modeled_outputs.sql`) defines `metric_value`
   with `value NUMERIC(15,4)`, `unit`, `computation_method`,
   `source_record_ids`, `verified BOOLEAN DEFAULT FALSE` and `metadata`; no
   per-key consent/publication/verification/rejection/retention columns are
   defined there.

## 3. Key-level layering conflicts and legacy facts

### Revenue, cost and margin keys

- **`crop_revenue`**
  - 000: formula `SUM(sales_event.total_amount) WHERE status = verified`,
    inclusion "Only verified sales", exclusion "Exclude returns and cancelled
    sales", unit `currency`, data_type `currency`.
  - 006: formula `SUM(sales_event.total_amount) WHERE status='published'`,
    inclusion "All published crop sales by crop and period", exclusion
    "Returns, discounts, and rejected sales excluded", unit `USD`, owner
    `platform`, version `1`, active `TRUE`.
  - 022: validation `value >= 0` and `source_record_ids is not empty`;
    report usage `Crop NOI Dashboard`, `Eagle View Financial`,
    `Annual Impact Report`; deprecation "Retain historical values. Deprecated
    after 2 version increments with 90 days notice."
  - Legacy `services/metrics/calculators/crop_revenue.py` queries
    `sales_event` with `status IN ('verified', 'published')`, filters
    `sale_date` by optional period, sums `total_amount`, rounds 2 decimals,
    returns `source_record_ids = []`.
- **`net_crop_revenue`**
  - 000: formula `crop_revenue - SUM(return_amount + discount_amount)`,
    inclusion "Only verified sales", exclusion "None", unit `currency`.
  - 006: formula `crop_revenue - returns - discounts`, inclusion "All
    published crop sales minus adjustments", exclusion "Rejected sales fully
    excluded", unit `USD`.
  - 022: validation `value >= 0` and `source_record_ids is not empty`; report
    usage `Crop NOI Dashboard`, `Eagle View Financial`; same deprecation text.
  - Legacy queries `sales_event` status `verified`/`published`, sums
    `total_amount` minus `return_amount + discount_amount`, filters
    `sale_date`, rounds 2, source IDs `[]`.
- **`direct_crop_cost`**
  - 000: formula `SUM(expense_event.amount) WHERE crop_cycle_id IS NOT NULL
    AND allocation_method = direct`, inclusion "Only verified/published
    expenses with direct allocation", exclusion "Exclude shared costs".
  - 006: formula `SUM(expense_event.amount) WHERE is_direct=true`, inclusion
    "Expenses with direct allocation to crop", exclusion "Shared/allocated
    costs excluded", unit `USD`. The `expense_event` table has
    `allocation_method` but no `is_direct` column; `is_direct` exists on
    `expense_category` in `004_finance.sql`.
  - 022: validation `value >= 0`; report usage `Crop NOI Dashboard`,
    `Eagle View Financial`.
  - Legacy queries `expense_event` status `verified`/`published` and
    `crop_cycle_id IS NOT NULL` only; it does not filter on
    `allocation_method` or `is_direct`, filters `expense_date`, rounds 2,
    source IDs `[]`.
- **`allocated_shared_cost`**
  - 000: formula `SUM(crop_cost_allocation.allocated_amount)`, source tables
    `crop_cost_allocation`, `expense_event`, inclusion "Only verified
    allocations", exclusion "None", unit `currency`. `crop_cost_allocation`
    has no status/verification column of its own; verification state exists
    on the joined `expense_event`.
  - 006: same formula, source table `crop_cost_allocation` only, inclusion
    "All allocated shared costs", exclusion "Unallocated shared costs
    excluded", unit `USD`.
  - 022: validation `value >= 0`; report usage `Crop NOI Dashboard`.
  - Legacy joins `crop_cost_allocation ca` to `expense_event ee` on
    `ca.expense_id = ee.id`, filters `ee.location_id` and `ee.status IN
    ('verified', 'published')`, filters `ca.created_at` by optional period,
    sums `ca.allocated_amount`, rounds 2, source IDs `[]`.
- **`crop_noi`**
  - 000: formula `net_crop_revenue - direct_crop_cost -
    allocated_shared_cost`, source tables `noi_snapshot`, `crop_cycle`,
    inclusion "Only verified data", exclusion "None", unit `currency`.
  - 006: same formula, inclusion "All crop cycles with verified financial
    data", exclusion "Incomplete cycles excluded until data is published",
    unit `USD`.
  - 022: validation `value = net_crop_revenue - direct_crop_cost -
    allocated_shared_cost` (description "NOI must match formula derivation");
    report usage `Crop NOI Dashboard`, `Eagle View Financial`, `Fortune 500`.
  - Legacy `compute_crop_noi` composes the location-level
    `compute_net_crop_revenue`, `compute_direct_crop_cost` and
    `compute_allocated_shared_cost` calculators (each with its own status and
    date filters) and subtracts their rounded values, rounding 2; it does not
    read `noi_snapshot`. Its docstring notes that the per-crop-cycle NOI lives
    in PostgreSQL view `v_crop_cycle_noi` (defined in
    `353_crop_cycle_noi_view.sql`, replaced in
    `527_location_consistent_crop_cycle_noi_inputs.sql`) and that the Directus
    hook `extensions/kokonut-hooks/src/metrics-calculator.ts` reads that view.
- **`operating_margin_pct`**
  - 000: formula `crop_noi / net_crop_revenue * 100`, source tables
    `noi_snapshot`, `crop_cycle`, inclusion "Only crops with positive
    revenue", exclusion "None", unit `percentage`.
  - 006: formula `(crop_noi / net_crop_revenue) * 100`, source table
    `noi_snapshot` only, inclusion "All crop cycles with positive net
    revenue", exclusion "Zero-revenue cycles excluded", unit `%`, data_type
    `percentage`.
  - 022: validation `value >= -100 AND value <= 100` (description "Margin must
    be between -100% and 100%"); report usage `Eagle View Financial`,
    `Crop NOI Dashboard`.
  - Legacy composes `compute_crop_noi` and `compute_net_crop_revenue`,
    computes `noi / net_revenue * 100` when `net_revenue > 0` else `0.0`,
    rounds 2, concatenates source IDs capped at 100. Separately,
    `schemas/postgres/070_financial_enhancements.sql` defines a view column
    also named `operating_margin_pct` computed from `revenue_event` /
    `expense_event` amounts (rounded 2, `ELSE 0`), creating another
    same-name definition for consumer review.

### Baseline keys (`baseline_revenue`, `baseline_asset_value`, `baseline_cash_flow`, `baseline_cost`)

- 000 defines each as `location.<field>` with source table `location`,
  inclusion "Set at onboarding", exclusion "None", unit `currency`,
  data_type `currency`, update frequency `once`.
- 006 keeps the same formulas and source table, changes unit to `USD`,
  inclusion to "All active locations with baseline data", exclusion to
  "Locations without baseline excluded", owner `platform`, version `1`, active
  `TRUE`, update frequency `once`.
- 022 sets `value >= 0` validation for all four (descriptions: baseline
  revenue/asset value/cash flow/cost cannot be negative), report usage:
  `baseline_revenue` `Fortune 500` + `Forecast Engine`, `baseline_asset_value`
  `Fortune 500`, `baseline_cash_flow` `Fortune 500` + `Forecast Engine`,
  and `baseline_cost` first `Fortune 500` + `Forecast Engine` then overwritten
  by the duplicate statement to `Crop NOI Dashboard` + `Eagle View Financial`;
  deprecation policy "Retain historical values. Deprecated after 2 version
  increments with 90 days notice."
- Schema: `001_locations.sql` stores all four as nullable `NUMERIC(15,2)`
  columns on `location`, plus `baseline_assumptions JSONB`,
  `baseline_source` and `baseline_date`. `315_temporal_semantics.sql` creates
  `location_baseline` with effective intervals (`effective_from`,
  `effective_until`, non-overlap gist constraint), backfills non-null
  location baseline columns, and defines `v_current_location_baseline`;
  its table comment says location columns remain a "current-state
  compatibility projection". `735_runtime_location_baseline_read_only.sql`
  grants runtime read-only access to `location_baseline`.
- Legacy calculators for all four read `SELECT <field> FROM location WHERE id
  = location_id`, ignore `period_start`/`period_end`, return
  `float(row[field]) if row and row[field] else 0.0` (null and zero both
  become `0.0`), return `source_record_ids = [location_id]`, and do not check
  location status, `baseline_date` or the effective-dated baseline history.
  The seed's "Pre-intervention net cash flow" definition for
  `baseline_cash_flow` sits alongside 022's `value >= 0` validation.

### Value-flow and Web3 keys

- **`value_flowed`**
  - 000: formula `SUM(value_flow_event.amount) WHERE verified = true AND
    is_excluded = false`, source `value_flow_event`, inclusion "Only verified
    flows", exclusion "Exclude failed rounds, returned funds, excluded fees,
    double-counted flows", unit `currency`, update frequency weekly.
  - 006: formula `SUM(verified, non-excluded flows)`, inclusion "All verified
    and non-excluded value flow events", exclusion "Failed rounds, returned
    funds, excluded protocol fees, and unverified flows excluded", unit `USD`.
  - 022: validation `value >= 0` and `source_record_ids is not empty`; report
    usage `Value Flow Report`, `Revenue Multiplier`.
  - Legacy filters `verified = TRUE AND (is_excluded = FALSE OR is_excluded IS
    NULL)`, filters `flow_date` by optional period, groups by `flow_type`,
    rounds 2, caps source IDs at 100, and reports excluded counts separately.
    `004_finance.sql` also defines `excluded_value_event` (exclusion types
    failed_round, returned_fund, excluded_fee, double_count, other), which the
    legacy calculator does not join.
- **`wallet_retention`**
  - 000: formula `COUNT(DISTINCT wallet_id) WHERE active_in_current AND
    active_in_prior`, source tables `wallet_activity_event`, `wallet_profile`,
    inclusion "Active wallets", exclusion "None", unit `count`, data_type
    `count`, update frequency monthly.
  - 006: formula `Active wallets in current AND prior period / total
    wallets`, source table `wallet_activity_event` only, inclusion "All
    wallets active in the measurement period", exclusion "Dormant and
    one-time wallets excluded", unit `%`, data_type `percentage`.
  - 022: validation `value >= 0 AND value <= 100` (description "Retention
    rate must be between 0 and 100 percent"); report usage `Value Flow
    Report`, `Revenue Multiplier`.
  - Legacy returns a percentage: it defaults a 60-day window split into two
    30-day windows ending at `period_end` (default current UTC date), finds
    wallets active in current and prior windows by joining `wallet_profile
    wp ON wp.owner_id = location_id` (the location ID is passed as
    `owner_id`), computes `retained / total_prior * 100` with zero fallback
    when `total_prior = 0`, rounds 2, and returns window metadata. `000` thus
    describes a distinct-wallet count while `006`/`022`/legacy describe a
    retention percentage with a legacy 30/30-day window and owner-ID join.
- **`digital_lego_usage`**
  - 000: formula `COUNT(DISTINCT protocol_id) WHERE verified = true`, source
    `digital_lego_usage`, inclusion "Verified interactions only", exclusion
    "None", unit `count`, data_type `count`, update frequency weekly.
  - 006: formula `COUNT(DISTINCT verified protocols)`, inclusion "All verified
    digital lego interactions", exclusion "Unverified and excluded
    interactions excluded", unit `count`, data_type `count`. The base
    `digital_lego_usage` table in `006_web3.sql` has no `verified` or
    `is_excluded` column; `017_fr_gaps.sql` adds `user_id` and
    `verified BOOLEAN DEFAULT FALSE` (no `is_excluded` column found in source
    search).
  - 022: validation `value >= 0` (description "Usage count cannot be
    negative"); report usage `Value Flow Report`, `Revenue Multiplier`.
  - Legacy filters `digital_lego_usage dl WHERE dl.verified = TRUE`, filters
    `usage_date` by optional period, counts distinct `dl.protocol_id`, joins
    `protocol` for names, returns a float count, caps `source_record_ids` at
    100, and reports total usages and `value_attributed`.

### Environmental and attestation keys

- **`biodiversity_delta`**
  - 000: formula `after_observation.species_count - baseline.species_count`,
    source `species_observation`, inclusion "Verified observations",
    exclusion "None", unit `count`, data_type `count`, update frequency
    quarterly.
  - 006: formula `after_count - baseline_count`, inclusion "All locations
    with baseline and follow-up observations", exclusion "Locations with only
    baseline or only follow-up excluded", unit `count`.
  - 022: validation test `metadata includes Shannon index` (description
    "Result should include biodiversity index calculation"); report usage
    `Eagle View Environmental`, `Crop Diversity Trend`.
  - Schema: `005_environmental.sql` defines `species_observation` with
    `observation_date`, `species_name`, `species_category`, `count INTEGER`
    (no status column initially); `051_gap_closures.sql` adds `status VARCHAR(50)
    DEFAULT 'draft'` with a workflow check constraint. No baseline/after
    table or baseline date marker is defined in these source schema files.
  - Legacy queries `species_observation` by location with **no status
    filter**, groups by species/category/date, selects earliest and latest
    observation dates, counts distinct species at each date, returns
    `latest - baseline` as value, and includes `baseline_shannon_index`,
    `latest_shannon_index` and `shannon_delta` in metadata using
    `H = -sum(p ln p)` rounded to 4 decimals; empty results return `0`; source
    IDs `[]`.
- **`attestation_coverage`**
  - 000: formula `COUNT(published) / COUNT(eligible) * 100`, source tables
    `attestation_record`, `mrv_claim`, inclusion "All eligible claims",
    exclusion "None", unit `percentage`, data_type `percentage`, update
    frequency monthly.
  - 006: formula `(published / eligible) * 100`, source table
    `attestation_record` only, inclusion "All eligible publishable claims",
    exclusion "Draft and rejected claims excluded", unit `%`, data_type
    `percentage`.
  - 022: validation `value >= 0 AND value <= 100` (description "Coverage must
    be between 0 and 100 percent"); report usage `Eagle View Attestations`,
    `MRV Dashboard`.
  - Legacy counts `attestation_record` grouped by status where
    `subject_id = location_id AND subject_type = 'location'` and
    `mrv_claim` grouped by status where `location_id = location_id`; defines
    eligible as `submitted + verified + published` and published as
    `published` for each, sums both populations, computes
    `total_published / total_eligible * 100` with `0.0` fallback when eligible
    is zero, rounds 2, and returns `source_record_ids = []`. Both legacy
    queries apply an unqualified `created_at` date filter; `attestation_record`
    and `mrv_claim` also have different date fields (`attested_at` versus
    `claim_date`).

## 4. Source-governance questions (owner confirmation required)

1. **Authoritative layer and precedence:** when seed `000`, upsert `006`,
   update `022`, schema defaults (`007`/`013`) and the committed manifest
   disagree, which layer is authoritative for each field? Should the manifest
   and readiness classification be regenerated to reflect effective seeded
   state (for example 006/022 values) or to preserve first-occurrence rows?
   What is the required ordering between schema migrations (notably `013` and
   `024`) and seed execution, and should `006` reruns be allowed to overwrite
   definitions after `022`?
2. **Source-record gap closure definition:** what does closing a C1 gap mean
   for each key — backfilling `000` rows, adding a new migration/seed update,
   recording owner decisions in an OD-03 proposal, or explicitly deferring?
   Resolve the duplicate `baseline_cost` update and the 000/006/022 field
   conflicts before any key is marked ready.
3. **Formula predicates and status vocabulary:** choose authoritative status
   filters (`verified` versus `published` versus both) for revenue, cost,
   allocation, NOI, value-flow and environmental populations; resolve
   `direct_crop_cost`'s `allocation_method = direct` versus `is_direct = true`
   (and the absent `expense_event.is_direct` column, plus
   `expense_category.is_direct`), and `allocated_shared_cost`'s verification
   source (`expense_event.status` versus a status on allocations).
4. **Wallet retention semantics:** decide whether `wallet_retention` is a
   distinct-wallet count (000) or a percentage (006/022/legacy), define the
   numerator/denominator and period windows (legacy defaults to 60 days split
   into two 30-day windows), and confirm the wallet-to-location join
   relationship (`wallet_profile.owner_id` versus location ID and owner
   type). Do not infer a denominator or window here.
5. **Baseline source and temporal semantics:** decide whether `baseline_*`
   metrics read the `location` compatibility columns or effective-dated
   `location_baseline`/`v_current_location_baseline`, define onboarding date
   and period semantics, confirm active-location/filter behavior, and decide
   whether `baseline_cash_flow` can be negative (its "Pre-intervention net
   cash flow" description versus 022's `value >= 0` validation). Confirm how
   null/zero baselines are represented (legacy returns `0.0` for both).
6. **NOI scope and source:** decide whether `crop_noi` and
   `operating_margin_pct` are location-level aggregate values (legacy
   calculators) or per-crop-cycle values (`v_crop_cycle_noi` and the Directus
   hook), whether `noi_snapshot` is a source or a cache, and how the separate
   `v_income_statement_period.operating_margin_pct` expression relates to the
   metric definition (if at all).
7. **Attestation population:** confirm whether `attestation_coverage` covers
   `attestation_record` only (006) or also `mrv_claim` (000/legacy), whether
   `submitted`/`verified` count as eligible, how expirations/revocations and
   status transitions are treated, whether attestation and MRV claims with
   overlapping subject/claim types double-count, and which date field
   (`created_at`, `attested_at`, `claim_date`) defines the period.
8. **Biodiversity semantics:** confirm baseline and follow-up date selection,
   whether species count is distinct species or count of observations, whether
   `051` observation status filters apply (legacy has none), and whether the
   022 Shannon-index metadata requirement is part of the metric value
   contract or only report metadata.
9. **Unit, validation and scaling:** resolve `currency` versus `USD` and
   `%` versus `percentage` vocabulary, unit/data-type mappings to ICP units,
   per-key scale/rounding modes, zero-denominator and zero-fallback behavior
   (observed across legacy calculators), and negative/out-of-range handling.
   No scale, rounding or conversion is inferred.
10. **Per-key metadata and gates:** confirm period start/end and aggregation,
    evidence/provenance requirements, privacy/consent, public-summary
    eligibility, independent verification, reject/rework, replay/conflict,
    paging, cross-tenant isolation, publication and retention for every C1
    key. Legacy calculators and `metric_value.verified` are not proof of these
    semantics.
11. **Legacy calculator disposition:** confirm whether each legacy calculator
    is retained as reference, corrected to match owner-confirmed definitions,
    or scheduled for retirement after cutover; see the companion
    [legacy calculator and helper disposition](metric-legacy-calculator-helper-disposition.md).
    No automatic canonical mapping or deletion is recorded.
12. **Implementation scope:** none of the 15 C1 keys has an ICP source record
    today; confirm whether closing these gaps requires bounded ICP source
    records or only owner-confirmed formula metadata and caller-supplied
    inputs. No schema, bindings, storage layout, report or legacy deletion is
    proposed here.

## Non-claims

- This disposition does not change the manifest or readiness classification,
  select or confirm metadata, implement or port formulas, modify seeds or
  schemas, or delete/rewrite any legacy calculator.
- The Metrics domain remains evidence-collection / owner decision pending;
  no agent records a Metrics `proceed` decision or production acceptance.