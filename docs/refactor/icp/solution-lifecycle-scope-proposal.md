# Solution lifecycle runtime boundary — ICP scope proposal (OD-09)

**Status:** documentation-only source inventory and owner questions prepared
17 Dec 2026 in response to the OD-09 scope decision that solution lifecycle is
in ICP scope. **Owner selected the first slice on 17 Dec 2026 and clarified it
on 18 Dec 2026: canonical solution identity + append-only lifecycle event
creation only (recorded below), with initial stage `discovered` only;
implemented in [solution lifecycle slice](solution-lifecycle-slice.md).
Transition graph, links, gates/evaluations, experiments, funding, adoption,
replication/learning/retirement and operation receipts are deferred. No
field/lifecycle mapping beyond the selected slice, function/authorization
rewrite, grant change, candidate-script change, legacy deletion or retirement
is implemented by this document.**

Source basis: `schemas/postgres/288_solution_lifecycle.sql`,
`schemas/postgres/727_runtime_solution_lifecycle_read_only.sql`,
`scripts/check-solution-lifecycle-runtime-boundary-disposable.py`, related
bounded solution-lifecycle migrations, and
[procurement/solution lifecycle scope](procurement-solution-lifecycle-scope.md).

## Legacy source inventory (canonical base tables)

`288_solution_lifecycle.sql` defines the canonical solution identity and
lifecycle surface. Later migrations add bounded operation receipts and
location-scoped functions; they must be included in any complete source
inventory before a port.

| Table | Source columns / constraints (factual inventory) |
|---|---|
| `solution` | `id`, `canonical_key` VARCHAR(160) UNIQUE, `name` VARCHAR(255), `solution_type` (`practice`/`policy`/`technology`/`service`/`governance`/`business_model`/`ecological_intervention`/`data_product`/`other`), `problem_statement` TEXT NOT NULL, `theory_of_change`, `baseline_alternative`, `originating_scope_type` VARCHAR(30), `originating_scope_id` UUID, `owner_party_id` FK nullable, `current_stage` (17 values: `discovered`, `triaged`, `framed`, `experiment_ready`, `testing`, `validated`, `investment_ready`, `funded`, `pilot_active`, `adoption_ready`, `adopting`, `scaled`, `maintained`, `paused`, `superseded`, `retired`, `failed`) default `discovered`, `reversibility` (`high`/`medium`/`low`/`unknown`) default `medium`, `risk_class` (`low`/`medium`/`high`/`critical`) default `medium`, `evidence_maturity` FK `evidence_maturity_level(level)`, `status` (`active`/`paused`/`retired`/`superseded`) default `active`, `supersedes_solution_id` self-FK, `created_by_party_id` FK, `created_at`, `updated_at`, `retired_at`, `retirement_reason` TEXT |
| `solution_lifecycle_event` | `id`, `solution_id` FK, `from_stage` nullable, `to_stage` NOT NULL, `rationale` TEXT NOT NULL, `evidence` JSONB NOT NULL default `[]`, `affected_stakeholders` JSONB NOT NULL default `[]`, `resource_commitment` JSONB NOT NULL default `{}`, `rollback_plan` TEXT, `actor_party_id` FK nullable, `approved_by_party_id` FK nullable, `created_at` |
| `solution_link` | `id`, `solution_id` FK, `entity_type` (`opportunity`/`strategy_plan`/`strategy_choice`/`strategy_investment`/`technology_alternative`/`experiment`/`funding_case`/`pilot`/`adoption_program`/`scale_gate`/`artifact`/`evidence`), `entity_id` UUID, `relationship` (`originated_from`/`supports`/`funded_by`/`tested_by`/`deployed_by`/`scales_through`/`evidence`/`supersedes`/`depends_on`), `rationale` TEXT, `created_by_party_id` FK nullable, `created_at`, UNIQUE(`solution_id`, `entity_type`, `entity_id`, `relationship`) |
| `solution_stage_gate` | `id`, `solution_id` FK, `from_stage` NOT NULL, `to_stage` NOT NULL, `required_evidence_maturity` nullable, `required_experiment_count` INTEGER NOT NULL default 0 CHECK >=0, `requires_human_approval` BOOLEAN NOT NULL default TRUE, `requirements` JSONB NOT NULL default `{}`, `status` (`draft`/`ready`/`approved`/`failed`/`retired`) default `draft`, `approved_by_party_id` FK nullable, `approved_at`, `created_at`, UNIQUE(`solution_id`, `from_stage`, `to_stage`) |
| `solution_gate_evaluation` | `id`, `gate_id` FK, `passed` BOOLEAN NOT NULL, `observed` JSONB NOT NULL default `{}`, `evidence` JSONB NOT NULL default `[]`, `evaluated_by_party_id` FK nullable, `evaluated_at` |

## Runtime boundary facts and related migrations

- `727_runtime_solution_lifecycle_read_only.sql` revokes all table privileges
  and standalone column grants for `kokonut_runtime` on `solution` and
  `solution_lifecycle_event`, then grants `SELECT` only; comments state
  canonical mutations use bounded, signed solution-lifecycle functions while
  runtime retains SELECT only. Function-owner/separate Directus/maintenance
  grants remain unchanged.
- Related bounded migrations/checks exist for creation, submission, gate
  definition/evaluation/transition, experiment create/submit/review/
  sequential analysis, funding proposal/submission/review, replication
  completion, configuration draft review, adoption program review, learning
  reads and retirement (for example `486`–`518` and related solution-lifecycle
  files/checks). The disposable boundary check
  `scripts/check-solution-lifecycle-runtime-boundary-disposable.py` replays
  the ACL migration and exercises bounded creation, non-promotion transition,
  gate flow and retirement operations with signed `solution_lifecycle:*`
  contexts.
- No upstream computation formulas, units, currency or rounding are approved
  by this inventory; the source surface is identity, links, stage gates,
  evaluations, lifecycle events, signed human operations and audit/receipts.

## Owner selection (17 Dec 2026)

Owner selected a **first bounded implementation slice** limited to canonical
solution identity + append-only lifecycle event creation:

- **Identity fields:** stable `solution_key`, `canonical_key` (max 160 bytes),
  `name` (max 255 bytes), `solution_type`, `problem_statement`,
  optional `theory_of_change`, optional `baseline_alternative` (each max 4096
  bytes), `current_stage` fixed at `discovered`, `reversibility`, `risk_class`,
  status `Active`, optional `supersedes_solution_key`, creator and owner from
  the caller `Principal`, and server timestamps.
- **Lifecycle events:** append-only records with `event_key`, `solution_key`,
  `to_stage` fixed at `discovered`, `rationale` (max 4096 bytes) and bounded
  `evidence_refs`.
- **Explicitly deferred:** transition graph, `solution_link`, stage gates and
  gate evaluations, experiments, funding, adoption, replication/learning/
  retirement, operation receipts and legacy runtime/function writes. The
  legacy runtime SELECT-only boundary is unchanged.
- **Authorization and behavior:** writes require `ManageRegistry`; registered
  agents are rejected; replay/conflict, audit, paging and cross-tenant
  isolation are required; lifecycle events are append-only.
- **Owner clarifications (18 Dec 2026):**
  - `canonical_key` unique per organization; optional `supersedes_solution_key`
    must reference an existing same-organization solution; duplicate
    `solution_key` or `canonical_key` returns `AlreadyExists`.
  - `solution_type` required using the 9 legacy values; `reversibility` and
    `risk_class` use legacy 4-value enums with default `medium` when omitted;
    `current_stage` fixed `Discovered`; `status` fixed `Active`; `created_by`
    and `owner` both caller Principal; server `created_at_ns` and
    `updated_at_ns` equal at creation.
  - Separate owner-only `record_solution_lifecycle_event` for an existing
    solution: `event_key` unique per org, `solution_key`, `to_stage` fixed
    `Discovered`, `rationale` 1–4096 bytes, `evidence_refs` max 32 each
    1–120 bytes, server `actor: Principal` and `created_at_ns`;
    `create_solution` does not auto-append an event.
  - `get_solution`, `list_solutions`, and
    `list_solution_lifecycle_events` with optional `solution_key` filter and
    bounded per-solution event index; no update/transition methods.
- Implemented in the separate focused PR recorded in
  [solution-lifecycle-slice.md](solution-lifecycle-slice.md).

## Owner questions before a focused port/implementation PR

1. **First slice scope:** is the first ICP implementation limited to canonical
   solution identity + append-only lifecycle event (and/or links/stage gates/
   gate evaluations), or does it include the later bounded operation/receipt
   surfaces (experiments, funding, adoption, replication/learning/retirement)?
   Which tables/operations are explicitly deferred or retained as legacy
   reference?
2. **Fields/bounds/privacy:** exact selected fields and bounded types/lengths
   for text fields and enums; disposition of JSONB `evidence`,
   `affected_stakeholders`, `resource_commitment`, `requirements` and
   `observed` (bounded typed records/evidence refs vs raw JSON disallowed);
   party/owner/actor/approver/staff UUIDs → ICP Principal/membership/text
   mapping; `evidence_maturity` reference semantics; source lineage/timestamps;
   no raw names/affiliations/notes invented.
3. **Lifecycle/human gates:** exact allowed stage transition graph (including
   skip/non-promotion/pause/retire/supersede/fail rules) versus legacy
   values; who may request/approve/reject/evaluate, independent reviewer and
   self-review-denial rules, `requires_human_approval` and gate-evaluation
   semantics; whether transitions are append-only events with derived current
   stage; terminal-state guards; no lifecycle graph is inferred from legacy
   strings alone.
4. **Authorization/tenant boundary:** how `originating_scope_type`/scope
   resolves to organization/location tenant scope; mapping `solution_lifecycle:`
   signed contexts to ICP owner/member capabilities; read-only boundary for
   runtime/agents; audit/attribution, replay/idempotency/conflict, paging,
   cross-tenant denial and upgrade persistence.
5. **Consumer/reporting/port acceptance:** legacy views/consumers and any
   reporting/dashboard scope remain owner-gated; synthetic Adelphi fixture
   only for any port; focused PR(s), Candid/bindings, Rust/PocketIC tests and
   ≤4096 KiB budget evidence; no legacy migration/script/table deletion until
   separate owner acceptance.

## Non-claims

No ICP solution lifecycle schema, lifecycle transition graph, field mapping,
authorization rewrite, grant change, formula, route, report, port,
candidate-check change, legacy deletion, script retirement, domain retirement,
cutover or production acceptance is approved or claimed.
