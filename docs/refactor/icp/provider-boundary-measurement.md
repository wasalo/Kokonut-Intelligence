# Provider/outbox boundary measurement (Phase 7 Completion)

**Status:** measured gate complete; the smallest core provider-sandbox probe
**does not fit** the unchanged **4096 KiB** budget. On 15 December 2026 the
owner approved the separate `kokonut_provider` extraction under the scope
below; it is implemented in [provider-canister.md](provider-canister.md). **No
live provider, network, arbitrary URL, credential, or external effect is
authorized or claimed.**

## Question

`integration-boundaries.md` requires the provider PR to first measure the
smallest core change that attaches the existing typed/sandbox adapter to the
durable outbox. Core had **11.7 KiB** headroom after generic integration
delegation. The question is whether a minimal provider-sandbox attachment can
remain in core without weakening the artifact gate.

## Method

- Branch base: current `develop` with the generic integration delegation.
- Toolchain: `cargo 1.94.0`, `rustc 1.94.0`, `ic-wasm 1.0.0`.
- Baseline: build `kokonut_core`, `ic-wasm shrink`, then reproduce the
  `@dfinity/rust@v3.4.0` metadata sequence (`cargo:version`, `template:type`,
  `candid:service` with `kokonut_core.meta.did`).
- Probe: append one 79-line measurement-only update method that reads an
  existing outbox event, builds a typed `ProviderRequest` and
  `ProviderAllowlist`, and executes `DeterministicSandbox`. It adds no stable
  IDs, writes, network, or credentials.
- The probe is deliberately not a candidate interface: its Candid was not
  added to the `.did`, so the probe manifest uses the existing Candid metadata.
  That makes the probe artifact **smaller** than a valid candidate would be;
  the raw and shrunk Wasm still measure the code-size cost.
- No probe code is retained in this branch.

## Measurements

| Artifact | Raw | Shrunk | Manifest-equivalent | Headroom |
|---|---:|---:|---:|---:|
| Baseline `develop` | 4376.6 KiB | 4037.3 KiB | **4084.3 KiB** | **11.7 KiB** |
| Provider-sandbox probe | 4413.3 KiB | 4070.8 KiB | **4117.8 KiB** | **−21.8 KiB** |

The probe adds **36.7 KiB raw**, **33.5 KiB shrunk**, and at least **33.5
KiB** to the manifest-equivalent artifact. The probe manifest already exceeds
the budget by **21.8 KiB** before its Candid is added. A valid candidate would
be larger.

SHA-256 of the measured manifest-equivalent artifacts:

- baseline `4084.3 KiB`:
  `c8cf8190257fa85bd3195b123b8705552a206e8002a280a8a8e79e4e8d454433`
- probe `4117.8 KiB`:
  `757d0595b52824c69a6c734cb544ad17be43f49baa8689b8dbf7012f8999a15a`

The baseline matches the previously recorded generic-delegation artifact
exactly. This is a measurement, not a production threshold.

## Decision

**Stop the core provider integration.** Do not merge the probe, do not add
provider methods to core, and do not weaken the 4096 KiB gate.

## Proposed extraction for owner approval

Create a separate `kokonut_provider` canister in its own measured PR:

- It owns provider configs, typed requests, sandbox receipts, reconciliation,
  idempotency, and audit in its own stable namespace. Core's existing workflow
  outbox remains unchanged; the provider canister never polls or mutates core
  outbox state by implied authority.
- Because no live provider integration exists, there is no provider state to
  migrate. Existing core outbox callers stay on their current paths. The new
  canister is opt-in and does not create permanent dual-write.
- Add a closed `Provider` integration domain to core stable ID 59 only if a
  separate core measurement stays within the remaining **11.7 KiB**. If the
  enum/registry extension does not fit, stop again and revise the extraction;
  do not silently reuse another domain.
- The provider canister re-checks current organization/location authority
  through core delegation on every protected read/write and before returning
  replay receipts. Registered agents remain denied by core.
- Cross-canister behavior is client-mediated: an authorized client reads core
  outbox state through existing methods, submits the typed provider request
  with stable idempotency keys, and records the provider receipt/reconciliation
  back through the appropriate human-gated path. No distributed atomicity or
  exactly-once delivery is claimed.
- Provider records use deterministic sandbox outcomes only until a separately
  owner-authorized live adapter, credential store, endpoint policy, and
  reconciliation procedure exist.
- The extraction PR must measure its own raw/shrunk/manifest artifact and the
  core enum change, include cross-tenant/replay/upgrade tests, and document
  caller cohorts and any future migration before implementation.

## Owner decision

On 15 December 2026 the owner **approved** the proposed `kokonut_provider`
extraction for the deterministic-sandbox-only scope above. Core's `Provider`
integration domain was added to stable ID 59 and measured within the budget;
the separate canister is documented in
[provider-canister.md](provider-canister.md). Live provider, live network,
credential, endpoint, or production effects remain separately owner-gated; no
production acceptance is claimed.
