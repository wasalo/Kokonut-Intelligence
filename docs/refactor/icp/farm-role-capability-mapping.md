# Farm activity role → ICP capability mapping (OD-06/G3)

**Status:** owner-selected mapping recorded 16 Dec 2026. This document maps
legacy per-operator FarmActivity role scopes to existing ICP owner/member
capabilities; it does **not** add per-action role templates, location-scoped
operator grants, or remove legacy roles/routes. Farm operations remains
evidence-collection / owner decision pending; legacy Gateway roles and routes
remain available under the rollback checkpoint until owner cutover.

Source basis: `services/gateway/farm_activity_roles.py`,
`services/gateway/operator_auth.py`,
`rust/crates/kokonut-policy/src/lib.rs` (`Capability`,
`capabilities_for`), and the FarmActivity core methods in
`rust/canisters/kokonut-core/src/lib.rs`.

## ICP capabilities (existing, unchanged)

- **Owner:** read access, authoring (`ManageRegistry`), review
  (`ReviewEvidence`), publication, membership/governance administration.
- **Member:** read access and `ReviewEvidence`; no registry authoring,
  publication, membership administration, or audit log read.
- Registered agents are rejected for farm activity authoring/review/read.
- Independent review guards in core still reject creator/submitter
  self-review (for example `verify`, `reject`, `rework`); editor identity is
  preserved as creator/submitter and is not rewritten by draft edits.

## Core operation → capability

| Core FarmActivity operation | Capability | Effective ICP role |
|---|---|---|
| `get_farm_activity`, `list_farm_activity` | `ReadRegistry` | owner or member |
| `create_farm_activity` | `ManageRegistry` | owner only |
| `edit_farm_activity` (Draft-only allowlisted current core fields) | `ManageRegistry` | owner only |
| `submit_farm_activity` | `ManageRegistry` | owner only |
| `verify_farm_activity`, `reject_farm_activity`, `request_farm_activity_rework` | `ReviewEvidence` | owner or member, with creator/submitter separation |
| `publish_farm_activity`, `close_farm_activity_exception` | `ReviewEvidence` | owner or member, with existing lifecycle/creator guards |

## Legacy role scope mapping

Every legacy template scope is accounted for below. "Owner only" means the
legacy duty can only be performed by an organization owner under current ICP
capabilities; a legacy field worker/supervisor would require an owner
membership (or a future owner-approved role model) after cutover.

| Legacy role | Legacy scopes | ICP mapping | Notes / deferred parts |
|---|---|---|---|
| `field_worker` | `farm_activity.read`, `farm_activity.read_detail`, `farm_activity.create_draft`, `farm_activity.edit_draft`, `mobile_collection_review.read_detail` | Reads → `ReadRegistry` (owner/member); `create_draft`/`edit_draft` → `ManageRegistry` (owner only) | `mobile_collection_review.read_detail` is a Field Collector intake scope with no core FarmActivity record; remains legacy intake/import scope under OD-06 deferral (no new use-gate/intake model) |
| `supervisor` | `farm_activity.read`, `farm_activity.read_detail`, `farm_activity.submit` | Reads → `ReadRegistry` (owner/member); `submit` → `ManageRegistry` (owner only) | Core create/edit/submit all use owner authoring capability |
| `manager` | `farm_activity.read`, `read_detail`, `verify`, `reject`, `rework`, `publish`, `close_exception` | Reads → `ReadRegistry` (owner/member); review actions → `ReviewEvidence` (owner/member) | Existing independent-review/self-review and lifecycle guards apply; no separate per-action grants |
| `finance` | `farm_activity.read`, `read_detail` | `ReadRegistry` (owner/member) | Read-only mapping only; finance reporting/cost consumers remain OD-04/OD-13 scope |
| `auditor` | `farm_activity.read`, `read_detail` | `ReadRegistry` (owner/member) | This mapping grants farm activity reads only; organization audit-log read is `ReadOrganizationAudit` (owner only) and is not implied by this legacy template |
| `analyst` | `farm_activity.read_published`, `farm_activity.read_published_detail` | `ReadRegistry` (owner/member) with explicit limitation | Core has no published-only field filter or public FarmActivity projection; authorized readers see protected records for the organization. Reporting/consumer cutover and any public projection remain open owner reporting scope; no published-only enforcement is claimed |

## Consumer cutover and non-claims

- Gateway operator auth/roles (`operator_auth.py`, `farm_activity_roles.py`)
  and Gateway farm-activity routes remain legacy reference until owner cutover;
  this mapping records how legacy scopes map to ICP capabilities but does not
  rewrite OIDC grants or delete legacy code.
- Directus hooks and Field Collector intake stay as recorded in the consumer
  inventory; no use-gate/source_raw semantics are invented here.
- `tests/test_icp_farm_role_capability_mapping.py` verifies that every legacy
  role/scope template appears in this mapping and that the policy capability
  roles match the mapping.
- No domain retirement, legacy deletion, cutover, production acceptance, new
  role template, or public/reporting parity is claimed.
