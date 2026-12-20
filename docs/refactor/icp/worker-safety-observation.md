# Worker-safety observation core record (OD-13 T5)

**Status:** owner-selected bounded core record recorded and implemented 19 Dec
2026; True cost + controls remains evidence-collection / owner decision pending
for remaining gaps. LCA assessment, GRI indicator and materiality assessment
secondary tables, T6 reporting parity and legacy consumer cutover remain
pending. No legacy table, formula, report or export is deleted or ported by
this slice.

## Owner-selected contract

Legacy `worker_safety_observation` selected fields mapped to the bounded core
`WorkerSafetyObservation` record:

| Field | Core representation | Validation / bounds |
|---|---|---|
| identity | `organization_id`, `observation_key`, `location_id` | stable IDs via existing core ID helper (1–120 UTF-8 bytes, trimmed) |
| `observation_date` | required `String` | non-empty YYYY-MM-DD validation consistent with existing core date helper |
| `incident_type` | `WorkerSafetyIncidentType` | closed enum `Injury`, `NearMiss`, `Illness`, `Exposure`, `Other` |
| `severity` | `WorkerSafetySeverity` | closed enum `Minor`, `Moderate`, `Serious`, `Critical` |
| `days_lost` | required `u32` | non-negative; legacy NULL/default 0 maps to 0 |
| `medical_cost_cents` | required `i64` | non-negative integer USD cents; legacy NULL/default 0 maps to 0; no float or conversion/rounding |
| `status` | `WorkerSafetyObservationStatus` | `Open` on create; explicit strictly forward-only updates in order `Open -> Investigating -> Resolved -> Closed` |
| `created_by` / `created_at_ns` | `Principal` / `u64` | server-set caller and time |

- Methods: `create_worker_safety_observation(input, idempotency_key)`,
  `update_worker_safety_observation_status(organization_id, observation_key,
  new_status, reason, evidence_refs, idempotency_key)`,
  `get_worker_safety_observation(organization_id, observation_key)` query,
  and `list_worker_safety_observations(organization_id,
  after_observation_key, limit)` query with bounded cursor paging and
  `scanned`.
- `update_worker_safety_observation_status` rejects same or backward
  transitions, requires bounded reason (1–4096 bytes) and bounded evidence refs
  (max 32 refs, each 1–120 bytes), participates in receipt replay/conflict
  canonicalization, and records audit action
  `worker_safety_observation_status_updated`; create records
  `worker_safety_observation_created`.
- Writes require `ManageRegistry` and reject registered agents; reads require
  `ReadRegistry` and reject registered agents. Foreign organizations receive
  `NotFound`; storage map 74 is appended and upgrade-persisted. Multiple
  observations per location are allowed; duplicate observation keys return
  `AlreadyExists`.
- Candid adds `WorkerSafetyIncidentType`, `WorkerSafetySeverity`,
  `WorkerSafetyObservationStatus`, `WorkerSafetyObservationInput`,
  `WorkerSafetyObservation`, `WorkerSafetyObservationPage` and the four
  methods above; core service methods increase from 218 to **222**.

## Deferred / out of scope

- Legacy free-text/private fields `affected_worker`, `description`,
  `root_cause` and `corrective_action`; legacy `metadata`,
  `source_system`, `source_id`, `source_raw`, `updated_at` and
  `updated_by`.
- Legacy human-capital safety-score formula/thresholds (resolved/closed counts
  and severity penalties) remain reporting-only and are not ported.
- LCA assessment, GRI indicator and materiality assessment tables; no credit,
  payment, chain call, binary media, public projection or legacy deletion.

## Verification

- `cargo test --locked -p kokonut-core --test worker_safety`;
  `cargo test --locked -p kokonut-core --test living_wage`;
  `python3 -m pytest tests/test_icp_contract.py tests/test_icp_true_cost_crosswalk.py tests/test_icp_retirement_evidence.py -q`;
  candidate crosswalk fixture `tests/fixtures/icp/true_cost_crosswalk.json`.
- Full gate: `./scripts/ci-icp-pocket-ic.sh` exit 0 with all eight manifest/contract artifacts valid, **222 core service methods**, full Rust/PocketIC suite including worker-safety acceptance tests, and **151 upgrade tests passed (3 ignored)**.
- Artifact budget: 4096 KiB unchanged; manifest-equivalent `kokonut_core`
  Wasm is **3907.3 KiB** (4,001,084 bytes; **188.7 KiB** headroom under the
  unchanged 4096 KiB budget), SHA-256
  `627393f7eeac4a839542c198e751b239a846c37b3da464064242630da27fdf8a`.
- Browser/role evidence: no signed-in Orca capture; OD-02 explicit batch
  deferral 19 Dec 2026 keeps the gate open with no browser acceptance claim.
