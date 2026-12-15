# Strategy and Delphi canister (Phase 7 Completion)

**Status:** separate `kokonut_strategy` canister + core-delegated
authorization + Delphi studies/recommendations/minority reports/strategy
objectives + PocketIC tests + typed control-plane routes. **No proposal
execution, treasury action, external provider, chain write, production, or
autonomous agent.**

## Boundary and authority

- `kokonut_core` remains the identity/organization/membership authority.
  `configure_integration_canister(Strategy, principal)` is controller-only;
  `integration_authorize(Strategy, organization_id, location_id, principal)`
  is callable only by the configured strategy canister.
- `kokonut_strategy` stores the core principal in stable ID **0**. The
  strategy controller configures it with
  `strategy_configure_core_canister`.
- Every protected read/write calls core as an inter-canister **update** and
  treats the role as point-in-time. A registered agent is rejected by core
  delegation even if a membership row exists.
- `ReadGovernance` protects reads; `ManageGovernance` protects
  create/submit/open/close/activate/complete; `ReviewGovernance` protects
  verify/reject/rework/publish/approve. The kernel independently enforces
  creator/submitter separation where required.
- A study must carry a location for authorization. Objectives carry a
  location in their wrapper record. Recommendations and minority reports
  inherit the study's location.

## Stable state

| ID | Contents |
|---:|---|
| 0 | configured core canister principal |
| 1 | Delphi studies |
| 2 | Delphi recommendations |
| 3 | Delphi minority reports |
| 4 | strategy objectives |
| 5 | idempotency receipts |
| 6 | append-only audit events |
| 7 | audit sequence counter |

All records use `kokonut-storage` versioned CBOR envelopes. Stable IDs are
append-only; no production state migration is claimed.

## Candid surface

- `strategy_configure_core_canister(principal)` /
  `strategy_core_canister()`: controller-only core trust configuration.
- `strategy_create_study(input, idempotency_key)`: owner-only create; exact
  replay returns the original; changed input conflicts; duplicate id is
  `AlreadyExists`.
- `strategy_list_studies(organization_id, location_id, after, limit)`:
  bounded member/owner reads through core delegation. The cursor is the last
  returned `study_key`.
- `strategy_open_study` / `strategy_close_study`: owner-only study lifecycle.
- `strategy_create_recommendation` / `strategy_list_recommendations`:
  recommendation create/read within a study.
- `strategy_submit_recommendation`, `strategy_verify_recommendation`,
  `strategy_reject_recommendation`, `strategy_rework_recommendation`,
  `strategy_publish_recommendation`: human lifecycle with independent review
  and replay safety.
- `strategy_create_minority_report`, `strategy_list_minority_reports`,
  `strategy_submit_minority_report`, `strategy_verify_minority_report`,
  `strategy_publish_minority_report`: minority-position lifecycle.
- `strategy_create_objective`, `strategy_list_objectives`,
  `strategy_submit_objective`, `strategy_approve_objective`,
  `strategy_reject_objective`, `strategy_activate_objective`,
  `strategy_complete_objective`: strategy-objective lifecycle with
  independent approval.
- `strategy_list_audit(after_sequence, limit)`: controller-only audit.
- `strategy_storage_state()`: record version bounds.

## Control-plane workflow

- `VITE_KOKONUT_STRATEGY_CANISTER_ID` configures the strategy canister. The
  browser reuses the authenticated core agent; there is no second identity or
  legacy Gateway fallback.
- `/governance/deliberation` creates and opens/closes studies, creates and
  submits recommendations and minority reports, and shows their lifecycle.
- `/governance/recommendations` is the independent recommendation review
  queue. `/governance/objectives` covers objective submit, independent
  approval/rejection, activation, and completion.
- Owner-only controls are hidden for members. Creator/submitter review controls
  are hidden with an explanatory note, while the canister remains the final
  separation-of-duties authority. Errors, disabled states, evidence references,
  review reasons, and current delegation requirements are rendered.
- Frontend evidence: strategy data-mapping/cursor/idempotency tests and
  rendered role/lifecycle tests; full frontend typecheck, lint, **193 tests**,
  and production build. Orca Internal Browser acceptance remains an aggregate
  Phase 7 gate; no screenshot claim is made here.

## Evidence

- Manifest artifact: `kokonut_strategy` **1018.2 KiB < 4096 KiB**; raw
  **1096.8 KiB**, shrink-only **1010.8 KiB**.
- Contract check: **27 service methods** match the Candid source and manifest
  artifact.
- PocketIC installs core + strategy, configures both trust directions, creates
  organization/location/member, and proves:
  - owner create, member/outsider denial, exact replay, changed-input
    conflict, duplicate id;
  - study open/close authorization;
  - recommendation submit/verify/publish, self-review denial, independent
    review, and list reads;
  - minority submit/verify/publish;
  - objective submit/approve/activate/complete;
  - audit actions and controller-only audit reads;
  - upgrade persistence for records and receipts;
  - revoked member replay denial and exact replay after re-grant.
- `scripts/ci-icp-pocket-ic.sh` builds, shrinks, metadata-wraps, endpoint
  checks, contract-checks, and tests the strategy artifact.

## Limits

- No Orca Internal Browser screenshot or interaction claim yet; aggregate
  browser acceptance is still required.
- No proposal execution, strategy auto-execution, treasury/Baal/Gnosis write,
  external model/provider, chain write, token/credit, binary media, private
  pilot data, production deployment, or owner acceptance.
- No cross-canister atomicity claim. Core delegation is point-in-time and the
  caller re-checks after asynchronous boundaries.