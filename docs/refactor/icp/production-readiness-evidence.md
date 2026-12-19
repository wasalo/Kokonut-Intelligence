# Production readiness evidence and independent review packets

**Status:** owner-run templates only. **No production canary, restore,
rollback, deployment, live import/provider/chain write, controller transfer,
independent review completion, RPO/RTO target, alert threshold, or production
acceptance is claimed or authorized.** All fields below remain `PENDING —
owner/reviewer input only`.

This template complements [phase-7-canary-recovery.md](phase-7-canary-recovery.md),
[owner-decision-packet.md](owner-decision-packet.md) OD-10,
[domain-retirement.md](domain-retirement.md), and the
[retirement cutover runbook](cutover-and-ledger.md). Local disposable
rehearsals and source tests are useful evidence but are not production backup,
independent review, or production acceptance.

## 1. Evidence scope and non-negotiable boundaries

Record the scope of each evidence item explicitly:

- **Disposable/local:** PocketIC or isolated local replica with synthetic data,
  distinct canister IDs, no client traffic, no production secrets.
- **Production-like rehearsal:** an owner-authorized isolated environment using
  owner-provided data/configuration; owner records environment and backup
  references without printing secrets.
- **Production:** owner-authorized deployment/canary/cutover with owner-supplied
  `DEPLOY_CONFIRM=yes`, secrets, cycles/controller custody, backup checkpoint,
  rollback window, monitoring/incident ownership, and production acceptance.
  No agent performs or claims this.

Do not put private pilot data, plaintext secrets, private keys, credential
values, or binary media in this repository. Record references, hashes,
checksums, counts, timestamps, and observed outcomes only.

## 2. Owner authorization and prerequisites checklist

All checkboxes are `PENDING — owner input` until the owner records them:

- [ ] Owner authorizes the exact rehearsal/canary scope and whether it is
      disposable, production-like, or production; owner-only gates remain
      separate from implementation PRs.
- [ ] Exact release commit/PR and required CI/Security/ICP run IDs; no run ID is
      repointed to another commit.
- [ ] Current [owner decision packet](owner-decision-packet.md) inputs resolved
      or explicitly deferred for the selected scope (OD-01 canonical source,
      OD-02 browser pass, OD-03 metrics metadata, OD-04 reporting/export,
      OD-05–OD-14 domain mappings/scopes, OD-08 live provider, OD-09 acceptance
      scope).
- [ ] Owner-approved canonical source version/window/checksum, record counts,
      mapping, dry-run accepted/rejected/conflict counts, reconciliation and
      rollback/tombstone results for selected domains; real import requires
      separate owner authorization.
- [ ] Pre-canary checkpoint: ICP stable snapshot/module/Wasm hash, Candid and
      bindings hashes, frontend asset hashes, migration/seed ledger, outbox/
      dead-letter/export state, legacy candidate checkpoint if cutover, and
      secret-recovery references (no secret values printed).
- [ ] Synthetic canary identity/location and selected pilot domains; no
      real-user private data, no-consent data, or private evidence.
- [ ] Owner-selected rollback window, abort triggers, incident owner,
      communications path, monitoring/alert owner, and contact path.
- [ ] Production secrets through the approved secret store; controller/key
      custody, cycles/top-up authority and recovery references recorded by
      owner.
- [ ] Independent security, cryptography, domain, and operations reviewers
      named and scoped; review findings and disposition recorded in §5.
- [ ] Observational measurements and thresholds are owner-supplied from
      production-like observations; nothing in this template is a default SLA,
      RPO/RTO, capacity limit, or alert threshold.

## 3. Disposable rehearsal and production-gate evidence templates

### 3.1 Backup and restore rehearsal record

| Field | Observed value / reference | Evidence source |
|---|---|---|
| Scope (disposable/local or owner-authorized isolated production-like) | PENDING | owner record |
| Exact release head + PR/test run IDs | PENDING | PR/CI record |
| Environment/network/canister IDs (disposable or owner-approved) | PENDING | deployment record |
| Module/Wasm hashes, Candid/bindings/frontend hashes, tool versions | PENDING | release provenance |
| Snapshot/backup identifier, size, checksum, storage/recovery reference | PENDING | owner checkpoint record |
| Source version/window/checksum/record counts/mapping | PENDING | owner source record |
| Restore start/end timestamps and observed duration (no target claimed) | PENDING | operator log |
| Record counts before/after: organizations, locations, farms, memberships, domain records, metrics, forms, true-cost, projections/exports, outbox/dead-letter | PENDING | canister/DB read counts |
| Audit count/high-water sequence before/after | PENDING | audit read |
| Idempotency receipts/replay and changed-input conflict observations | PENDING | replay log/tests |
| Discarded-branch organization/location IDs, audit sequences, counters, idempotency references; how reuse was prevented or owner-accepted | PENDING | reconciliation record |
| Upgrade/recovery behavior and failures/incidents | PENDING | operator log |
| Observed RPO/RTO facts (measured, not invented) | PENDING | operator measurement |
| Independent review reference and finding disposition | PENDING | §5 |
| Owner decision (stop / repeat / proceed to next gate) | PENDING | owner record |

Reference disposable evidence for the technical snapshot/restore rehearsal is
in [phase-7-canary-recovery.md](phase-7-canary-recovery.md); it does not prove
production backup/restore, cross-canister/off-chain consistency, or retention.

### 3.2 Canary observation record

| Field | Observed value / reference | Evidence source |
|---|---|---|
| Owner-authorized canary scope/identity/location/domains | PENDING | owner authorization |
| Start/end timestamps and release/module/frontend hashes | PENDING | operator log |
| Traps/upgrade failures/rejected calls | PENDING | canister logs/telemetry |
| Cycle burn, top-up records, stable pages/memory growth, instruction/query measurements | PENDING | owner monitoring read |
| Outbox lease age, retries, dead-letters, replay/idempotency conflicts | PENDING | core/provider reads |
| Cross-tenant denials, agent denials, audit append behavior, public consent/allowlist failures | PENDING | audit/test observations |
| Import/reconciliation counts and export/artifact status | PENDING | owner read |
| Abort trigger encountered and owner action | PENDING | incident record |
| Independent review reference and owner continuation/abort decision | PENDING | owner record |

All thresholds/alert values in this record are owner inputs; local measurements
are not automatically production thresholds.

### 3.3 Rollback / incident record

| Field | Observed value / reference | Evidence source |
|---|---|---|
| Trigger/cause and detection timestamp | PENDING | incident log |
| Owner stop-writes/redirect action and time | PENDING | operator record |
| Preserved state/logs/receipts/checkpoint before reversal | PENDING | evidence archive reference |
| Restore/prior-module/legacy-redirect path selected | PENDING | owner runbook record |
| In-flight imports/outbox/dead-letters/provider/chain reconciliation before writes resume | PENDING | reconciliation record |
| Duplicate-effect/public-private-leak/divergence checks | PENDING | verification record |
| Discarded-branch IDs/sequences/counters handling | PENDING | reconciliation record |
| Observed RPO/RTO facts and data delta | PENDING | operator measurement |
| Independent human review and finding closure | PENDING | §5 |
| Owner rollback success decision and follow-up PR | PENDING | owner record |

No rollback success or production recovery is claimed without owner
verification.

## 4. Independent review packets

Reviewers record exact head, scope, date, findings, and disposition. Internal
or agent review does not substitute for independent human review.

### 4.1 Security review packet

- Authorization boundaries and current membership/caller-derived authority;
  owner/member capabilities; revoked/expired/foreign access denial; no
  hidden dual-write or authority switch.
- Cross-tenant isolation with positive controls across core, forms, analytics,
  field, import, provider, ops and strategy; public projection/consent/
  allowlist fail-closed behavior; no private evidence leakage.
- Replay/idempotency/conflict, bounded input/storage/text/evidence limits,
  overflow/rounding safety, no partial writes; upgrade/migration versioning.
- Workflow outbox/lease/retry/dead-letter/replay/poisoned ordering; provider
  deterministic-sandbox-only boundary; no network/URL/credential value/external
  effect; independent human disposition.
- Import plan/dry-run/self-approval denial/apply/rollback/conflict behavior;
  client-mediated boundaries; no private data in repo/CI/logs.
- Supervised-agent deny-by-default, closed capabilities, no autonomous
  verify/publish/approve/spend/elevate; registered-agent denial in domain
  writes.
- Secrets/scanning/SBOM/dependency evidence, controller/ops boundaries,
  failure modes and observability hooks.
- **Reviewer/date/head/finding disposition:** PENDING — reviewer only.

### 4.2 Cryptography review packet

- VetKeys context/input encoding, transport encryption, AES-GCM associated data
  and plaintext digest binding, payload-id/key rotation, read/upload
  authorization and revocation behavior; no plaintext/key/secret in canister
  state or Candid.
- Production-mode `key_1` requirement, per-call/rolling-window cycle reservation
  before key derivation, policy/usage persistence and upgrade behavior.
- Controller-attested recovery policy/access scope, ownership transfer and
  member correction, creator-attribution preservation, off-chain recovery
  procedure/custody; any residual trust assumptions.
- Offline queue key derivation (PBKDF2/AES-GCM parameters), non-exportable
  key handling, verifier/wrong-passphrase behavior, lock/sign-out/zeroization,
  legacy migration and binary-media boundary.
- Chain/attestation posture: no mainnet write/signer/secret claim; dependency
  versions, KMS/HSM or secret store references if owner selects them.
- **Reviewer/date/head/finding disposition:** PENDING — reviewer only.

### 4.3 Domain review packet

- Canonical `kokonut-adelphi`; no Kisumu source-of-truth restoration; no
  invented formulas, units, scales, rounding, consent, thresholds, or public
  claims.
- Metrics: full 141-key scope, [readiness classification](metric-readiness-classification.md),
  owner-confirmed metadata, independent verify/reject/rework and public gate.
- True cost: checked cents statement/controls, allocations/budgets/flows/
  reserves/reconciliation, no credit/payment/treasury execution.
- Forms of Capital: canonical dictionary and legacy dictionary discrepancy
  owner decision, valuation/evidence records, no credit/reward/payment.
- Farm/inventory/harvest/traceability: field/unit/consent/use-gate/lifecycle
  decisions, bounded evidence/no private leakage; no invented relationships.
- Governance/strategy: human gates, role scopes, Delphi consent/participant
  boundaries, immutable decision history; no autonomous authority.
- Analytics/reporting: projection/snapshot/export digest lineage, public
  allowlist/consent, report/retention/artifact owner disposition.
- Workflows/providers and supervised agents: durable orchestration,
  deterministic provider sandbox, human disposition, no autonomous action.
- **Reviewer/date/head/finding disposition:** PENDING — reviewer only.

### 4.4 Operations review packet

- Backup/restore rehearsal, checkpoint custody, discard-branch reconciliation,
  canary selection/abort/rollback window, incident and communication ownership.
- Monitoring/alert ownership, observed thresholds from production-like runs,
  cycles/top-up policy records (no execution claim), controller/key custody,
  secrets store and rotation, deployment/rollback runbook, release provenance.
- Retention/legal-hold and jurisdiction decisions; no automatic TTL pruning or
  invented legal conclusion.
- On-call/access continuity, failed-release preservation, rollback authority,
  and separation between evidence collection and production acceptance.
- **Reviewer/date/head/finding disposition:** PENDING — reviewer only.

## 5. Review finding disposition template

| Finding ID | Packet | Blocking? | Description/evidence | Fix PR or acceptance rationale | Reviewer acceptance | Owner disposition |
|---|---|---|---|---|---|---|
| `<id>` | security/crypto/domain/operations | yes/no/PENDING | `<observed issue + link>` | `<PR/evidence or PENDING>` | PENDING | PENDING |

No agent closes a reviewer finding or fills an owner disposition. Open
blocking findings stay blockers for the affected gate.

## 6. Owner production sign-off record

Keep this unchecked and pending until the owner records a separate explicit
production acceptance:

- [ ] Exact production release commit/module/frontend hashes and run IDs
      recorded; checks green; no repointed run IDs.
- [ ] Selected domains, canonical source evidence, cutover/no-legacy-writer
      checklist and rollback window satisfied.
- [ ] Backup/restore, canary, rollback/incident evidence recorded with observed
      facts (no invented RPO/RTO/SLA) and independent review findings closed or
      explicitly accepted by owner.
- [ ] Production secrets, cycles, controllers, recovery contacts, monitoring/
      incident ownership, and legal/retention decisions recorded in approved
      stores.
- [ ] `DEPLOY_CONFIRM=yes` supplied only by owner at actual deployment time.
- [ ] Owner production acceptance and per-domain retirement decision recorded
      separately; no agent marks acceptance or retirement.

## 7. Non-claims

- Template and review brief only: no production canary, restore, rollback,
  deploy, live import/provider/chain write, controller transfer, independent
  review completion, or production acceptance is claimed.
- No RPO/RTO, SLA, alert threshold, retention period, jurisdiction conclusion,
  or production capacity is invented.
- No domain is retired and no legacy code/script/evidence is deleted.
