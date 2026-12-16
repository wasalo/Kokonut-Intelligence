# Owner-run signed-in Orca browser acceptance runbook

**Status:** runbook only. The signed-in Orca browser gate remains **open** and
blocked on a human passkey/biometric assertion. This document does not claim a
signed-in browser pass, production acceptance, live import/provider/chain
write, private pilot data, or plaintext secret. Only the owner/human completes
the passkey ceremony and records the result.

## 1. Scope and prerequisites

- **Approved browser surface:** Orca Internal Browser only. Record Firefox or
  other browsers only as supplemental, never as Orca acceptance.
- **Exact tree under test:** record the exact full 40-character `develop` head
  and the merge commits/PRs included in the local disposable build before
  starting. Any later head change requires re-running affected rows.
- **Disposable environment:** follow the local deployment procedure and
  existing browser evidence setup; use disposable local canisters and local
  Internet Identity only. Disposable canister IDs are not production
  configuration.
- **Data boundary:** synthetic `Kokonut Adelphi` organization/location data and
  synthetic principals only. No private pilot data, production credentials,
  real user identities, or plaintext secrets.
- **Human passkey gate:** the owner/human completes the local Internet Identity
  passkey prompt. If the browser holds a pending passkey/biometric request,
  stop and hand off to the human; an agent does not attempt to complete or
  bypass the ceremony.
- **No side effects:** no production deployment, mainnet/chain call, live
  provider/network call, controller transfer, secret output, or repository
  binary media. Screenshots stay outside the repository; record route, state,
  and SHA-256 only.

Reference setup and prior anonymous evidence:
[browser-acceptance.md](browser-acceptance.md),
[deployment procedure](deployment-procedure.md),
[owner decision packet](owner-decision-packet.md) OD-02,
[Phase 7 acceptance package](phase-7-acceptance-package.md).

## 2. Roles and identities

Use only synthetic disposable identities:

1. **Owner:** creates the synthetic organization/location, exercises owner
   manage actions, and checks owner review controls.
2. **Member:** a second disposable principal granted `Member`, used to check
   independent review/disposition controls and that owner-only manage controls
   are hidden.
3. **Read-only/outsider:** a signed-in principal without organization access
   or a revoked member, used to check denial/read-only states and no private
   data leakage.

Record each caller principal only in synthetic/truncated form if needed; do
not record production or private principals.

## 3. Route and workflow matrix

Each row requires an explicit observed result and console check at the exact
head. Use the rendered route and only synthetic records.

| Route | Role/workflow focus | Required states/actions to observe | Expected boundary |
|---|---|---|---|
| `/session` | Owner and Member sign-in/restore/sign-out | Local II passkey sign-in; reload session restore; profile/principal display; sign-out | Prepared local core/II settings shown; no production identity |
| `/ops/organizations` | Owner/Member/Read-only | Owner sees membership list/grant/revoke controls; member and read-only see no owner-only controls or get denied | Denied/foreign org reads expose no private data |
| `/ops/administration` | Owner | Create synthetic location/farm and inspect existing list; validation/error states | No legacy Gateway-only fields invented or silently claimed |
| `/ops/registry` | Owner/Member/Read-only | Read locations/farms; verify counts and owner-only setup controls | Tenant scoping, no foreign tenant rows |
| `/ops/observations` | Owner/Member/Read-only | Draft/submit/review/verify/reject/rework/public-gate states as available | No private evidence/public leak; independent review separation |
| `/ops/farm-operations` | Owner/Member/Read-only | Create/submit/verify/reject/rework/publish/close-exception farm activity; inventory/harvest/traceability panels; role-aware controls | No verified/public conflation; no agent review/publish |
| `/ops/forms` | Owner/Member/Read-only | Create valuation/capacity/diversion/capture records; review dispositions; exports; role-aware controls; canonical dictionary display | No credit/reward/payment; no invented scales/units |
| `/ops/true-cost` | Owner/Member/Read-only | Ledger entry/controls states, allocations/budgets/flows/reserves/reconciliation; independent review controls | No credit/payment/treasury execution |
| `/ops/geospatial` | Owner/Member/Read-only | Polygon create/list/containment/area states and validation errors | Point/geometry boundary as documented; no unbounded GIS claim |
| `/ops/metrics` | Owner/Member/Read-only | Metric draft/compute/review/public-gate and legacy list states; role-aware controls | Draft unverified values; no agent verify/publish |
| `/ops/attestations` | Owner/Member/Read-only | Attestation chain/signer/intent states available in the screen; denied/unauthorized states | No signer secret or live chain call |
| `/ops/reports` | Owner/Member/Read-only | Report review/list states; permissions/empty/error states | No unverified report claim |
| `/ops/exports` | Owner/Member/Read-only | Private export manifest/list states; no binary media download claim | Metadata-only/private boundary; no secret/private leakage |
| `/ops/governance` | Owner/Member/Read-only | Governance circles/roles/assignments/tensions/proposals/objections/reviews/decisions and role-aware controls | Independent review/self-review denial; no autonomous agent approval |
| `/ops/agents` | Owner/Member/Read-only | Agent registry/delegation/task/action states and human-review controls; denied registered-agent paths | No autonomous verify/publish/approve/spend/elevate |
| `/governance/workflows` | Owner/Member | Governance workflow/schedule/outbox states available on the route | No hidden authority switch or automatic external effect |
| `/governance/deliberation` | Owner/Member/Read-only | Delphi study creation/list/transition states; separate facilitator/participant/consent boundaries where rendered | No private participant/consent leakage |
| `/governance/recommendations` | Owner/Member/Read-only | Recommendation draft/review/rework/publish/reject states and role-aware controls | Independent review; no invented advisory semantics |
| `/governance/objectives` | Owner/Member/Read-only | Objective draft/submit/review/activate/complete states and role-aware controls | No autonomous strategy execution |
| `/governance/participate` | Participant/signed-in | Participant compatibility entry/consent/availability states as rendered | No private participant data or authority bypass |
| `/ops/import` | Owner/Member/Read-only | Create synthetic plan, dry-run, independent approve/reject, client-mediated apply/rollback, pagination/error states | No live source/SQL/target write; self-approval denied |
| `/ops/providers` | Owner/Member/Read-only | Register/update synthetic provider reference config, submit deterministic sandbox request/outcome, independent human disposition, outbox claim/transition/replay/discard/dispatch views | Deterministic sandbox only; no network/URL/credential value/external effect |
| `/ops/recovery` | Controller/operator/read-only as rendered | Controller policy/break-glass/transfer records; independent approval/denial states | No key custody, execution, or ownership transfer claim |
| `/field/capture` | Owner/Member/field synthetic | Offline queue create/sync/receipt/conflict/error states; lock/unlock where applicable | No plaintext private data/secret in logs; no live device claim |
| `/field/protocol` | Owner/Member/field synthetic | Device/consent/sync/retention/prune decision and role-aware states | No device/key/secret exposure; fail-closed where required |
| `/field/collector`, `/field/records`, `/field/supervision` | Field/read-only | Rendered route/placeholder/permission states as currently implemented | No claim of migrated legacy workflow beyond rendered behavior |
| `/ops/planning`, `/ops/programs`, `/ops/insights` | Signed-in | Rendered landing/placeholder state and Console route availability | Reserved migration landing; no feature-preservation claim |
| `/` | Public/signed-in | Public home public-safe state; ensure no private organization/location data shown after sign-in | Legacy Gateway unavailable state is local-boundary evidence only |

## 4. Evidence capture template

Add rows to [browser-acceptance.md](browser-acceptance.md) only after an owner
completes the pass; do not commit screenshot binaries.

| Route | Synthetic caller/role | Exact head | Action/state tested | Expected | Observed | Console entries | Screenshot SHA-256 | Follow-up |
|---|---|---|---|---|---|---|---|---|
| `<route>` | owner/member/read-only | `<40-char sha>` | `<action/state>` | `<expected boundary>` | `<observed result>` | `0` or listed | `<sha256 outside repo>` | `<PR/owner decision or none>` |

For every row record:

- exact head and disposable environment/canister identities (or reference to
  the local deployment record);
- whether the local passkey flow was completed by the human;
- console entries (query each route after action; record count/details);
- screenshot file path outside the repository and SHA-256;
- failures/defects with linked follow-up PR/issue, and whether the row remains
  open because of them.

## 5. Completion or explicit owner deferral

- **Pass completed:** owner updates `browser-acceptance.md` with exact head,
  date, environment, matrix results, console outcomes, screenshot SHA-256
  values, and any follow-ups; updates the owner decision packet OD-02 status
  and the cutover/evidence ledger. No agent records the pass for the owner.
- **Explicit deferral:** owner records acceptance of existing rendered/
  PocketIC evidence with the signed-in browser gate left open in OD-02,
  including scope, date, and which domain decisions remain affected. Leaving
  the gate open without an owner record does not make a domain evidence-ready.
- **Failure:** if a row shows a defect or boundary violation, open a focused
  fix PR/issue; do not mark the gate passed or delete legacy consumers while it
  is open.

## 6. Non-claims

- No signed-in Orca pass, production acceptance, mainnet/live chain/provider/
  import write, controller transfer, private pilot data, or plaintext secret is
  claimed by this runbook.
- No domain is retired and no legacy code/script/evidence is deleted by this
  runbook.
