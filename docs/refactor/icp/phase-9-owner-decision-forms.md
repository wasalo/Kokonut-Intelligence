# Phase 9 owner decision forms (preparation only)

**Status:** preparation forms for the owner-approved
[Phase 9 plan](phase-9-pilot-acceptance-plan.md); **no values are supplied,
invented or approved by this document**. All fields remain `PENDING — owner
input` until the owner records them. These forms do not authorize production
deployment/acceptance, production key/cycles/recovery/controller custody,
confidential pilot payload ingestion, mainnet/live chain writes, live
providers, real-source imports, binary media, retention/TTL/legal-hold
thresholds, signed-in Orca browser acceptance, legacy deletion or domain
retirement. No secret, private key, credential or private pilot data belongs
in this repository.

Owner directions recorded 27 Dec 2026 (see
[readiness inputs](phase-9-readiness-inputs.md)): keep production gates
closed, standard observation sync for the pilot, synthetic/disposable-only
import posture, read-only-only EAS/Celo testnet posture, prepare the
independent review package with engagement deferred, and prepare these forms.
The structured per-domain OD-01 manifest is in
[phase-9-owner-input-manifest.md](phase-9-owner-input-manifest.md) (prepared
28 Dec 2026); all fields below remain `PENDING — owner input`.

## Form 1 — Operational readiness inputs

Fill only observed/owner-selected values; local/disposable measurements are not
production thresholds or SLAs.

| Input | Owner response (`PENDING`) | Notes / evidence reference |
|---|---|---|
| Resource limits and warning/alert thresholds (cycles balance/consumption/low-water, stable memory/Wasm heap, instructions/query/trap/error, upgrade/Wasm-hash monitoring) | PENDING | No default threshold is assumed |
| Alert delivery channel, escalation path, on-call/incident owner and contact path | PENDING | No contact/delivery is configured by agent |
| Outbox/workflow backlog thresholds, oldest-pending age, retry/dead-letter thresholds, provider/chain backlog thresholds | PENDING | No automatic operational policy |
| Evidence growth/integrity monitoring thresholds and review cadence | PENDING | No threshold invented |
| Independent controller/top-up authority, cooldown, audited approval path, no-automatic-top-up confirmation | PENDING | Top-up records do not execute |
| Approved production secret store and reference-handling procedure (no secret values recorded here) | PENDING | Reference names only |
| Backup/restore rehearsal scope: disposable vs owner-authorized production-like; exact release head, module/Wasm/Candid/frontend hashes; snapshot id/size/checksum/storage reference; restore timestamps/duration; record/audit counts; replay/conflict observations; discarded-branch reconciliation; observed RPO/RTO | PENDING | Measured facts only; owner decision stop/repeat/proceed |
| Canary scope: owner-authorized identity/location/domains, rollback window, abort triggers, incident/communications owner, monitoring owner/contact path, canary observation record | PENDING | No canary is authorized or run by this form |
| Named independent security, cryptography, domain and operations reviewers; exact review head/files; findings/disposition and re-review evidence | PENDING | Reviewer-only; internal/agent review is not independent acceptance |
| Production deployment/canary authorization with `DEPLOY_CONFIRM=yes` and separate owner approval | PENDING | Agent never supplies confirmation |

## Form 2 — Crypto, recovery, controller custody and offline queue

Owner direction (27 Dec 2026): **keep production gates closed** and use
**standard observation sync** offline for the pilot. Every field below remains
PENDING until separately recorded.

| Input | Owner response (`PENDING`) | Notes / constraints |
|---|---|---|
| Production key policy: key name/mode (`production_mode=true` requires `key_1`), per-call and rolling-window cycle budgets, cycle funding plan, target-network/subnet headroom verification, key-version migration approach | PENDING | No production key/cycles enabled before approval |
| Recovery principal: organization principal vs named custodian vs approved recovery group; tenant scope; case evidence/digest; approval, expiry, revocation; incident severity, contact/availability and off-chain procedure | PENDING | Recovery grants do not submit/review/rework/grant membership |
| Controller inventory, custody, threshold, conflict-of-interest, availability/recovery contacts; break-glass drill, least privilege/logging/alerting/post-incident review and independent approvers | PENDING | No private keys in repo/CI/logs/agent context |
| Ownership-transfer dry-run, membership correction, audit, rollback and separate approval/execution procedure | PENDING | `kokonut_ops` records requests; does not execute transfers |
| Offline queue unrecoverable-passphrase behavior for field devices | PENDING | Standard observation sync pilot directed; encrypted-observation/vetKeys offline sync deferred; binary media out of scope |
| Future encrypted-observation/vetKeys end-to-end offline sync decision | PENDING | Deferred; production key/review gates apply |

## Form 3 — OD-01 real-source import manifest

Owner direction (27 Dec 2026): **synthetic/disposable only**; no live source
connection, real export or production import. This form records what the owner
must supply before any later real-source authorization. Per-domain entries and
field definitions are recorded in
[phase-9-owner-input-manifest.md](phase-9-owner-input-manifest.md); all owner
fields remain `PENDING — owner input`.

| Input | Owner response (`PENDING`) | Notes |
|---|---|---|
| Source environment/database identity and record classification (synthetic/test/owner-provided pilot/operational); private-data boundary and approval to import | PENDING | No private data in repo/fixtures/logs |
| Source id, source version/window, checksum, row count, tenant/organization and location scope | PENDING | No checksum/row count claimed until supplied |
| Field/target mapping, duplicate/conflict/reject handling, canonical payload digest rules, target-conflict policy | PENDING | Mapping must be explicit |
| Synthetic or approved staging dry-run accepted/rejected/conflict counts; independent approver (requester self-approval rejected) | PENDING | Separate sign-off required |
| Apply/reconciliation evidence, rollback/tombstone proof, replay/idempotency and backup/restore reference | PENDING | No partial-write or rollback claim until observed |
| Live execution sign-off and rollback plan | PENDING | Separate owner authorization; not implied by this form |

## Form 4 — EAS/Celo testnet scope packet

Owner direction (27 Dec 2026): **read-only only**; no RPC/signer/network/
contracts/finality/writes are authorized. Mainnet remains a separate gate.
This packet form collects scope only if the owner later selects testnet
implementation.

| Input | Owner response (`PENDING`) | Notes |
|---|---|---|
| Target network selection (for example Celo Alfajores if owner selects; mainnet separate), chain id, RPC reference and provider boundary | PENDING | No invented endpoints or default finality |
| Signer/controller authority, threshold/ECDSA path, key custody and separation | PENDING | No private keys in repo/CI/logs/agent context |
| Contract addresses, code/ABI, EAS schema/resolver/domain constants verified from source and owner | PENDING | No guessed addresses/constants |
| Durable transaction intent/approval/reconciliation flow; confirmation/finality and reorg policy; retry/duplicate prevention; failure vs confirmation distinction | PENDING | No live chain write |
| Monitoring/chain backlog, budget/cycles, incident/disable/rollback, independent security review and target-network test evidence | PENDING | No production/monitoring claim |
| Human gates confirmation: only verified/published eligible claims anchored; no chain write without separate owner-approved PR and configured write scope | PENDING | Mainnet remains separate gate; live provider not included |

## Required evidence references

- [Phase 9 readiness inputs](phase-9-readiness-inputs.md)
- [Phase 9 synthetic import rehearsal](phase-9-synthetic-import-rehearsal.md)
- [Phase 9 owner input manifest](phase-9-owner-input-manifest.md)
- [Phase 9 canary/recovery templates](phase-7-canary-recovery.md)
- [Production readiness evidence templates](production-readiness-evidence.md)
- [Controller custody and recovery](controller-recovery.md)
- [Cycle operations](cycle-operations.md)
- [Candidate import](candidate-import.md)
- [Independent review package](independent-review-package-2026-12-27.md)

## Non-claims

These forms authorize nothing and supply no values. No production key/cycles/
recovery/controller custody, production deployment/canary/restore/acceptance,
mainnet/live chain write, live provider, real-source import, binary media,
retention/TTL/legal-hold threshold, signed-in Orca browser acceptance, legacy
deletion or domain retirement is approved or claimed.
