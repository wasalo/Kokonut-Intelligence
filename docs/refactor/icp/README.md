# ICP foundation

This directory tracks implementation of ICP-00 through ICP-06 from the
[ICP-native architecture PRD](../icp-native-architecture-and-implementation-prd.md).
The PRD governs future architecture and roadmap; the
[candidate completion guide](../current-state-and-implementation.md) records
only the existing Kernel candidate's status and evidence.
The [repository transition inventory](repository-transition-inventory.md)
maps candidate and reference assets that remain during migration.

## Initial implementation scope

| Epic | Scope | Initial evidence |
|---|---|---|
| ICP-00 | Architecture decisions | [ADRs](architecture-decisions.md) |
| ICP-01 | Rust workspace and pinned toolchain | `../../../rust/`, `../../../Cargo.toml` |
| ICP-02 | Frontend/core canister project | `../../../icp.yaml`, `../../../canisters/` |
| ICP-03 | Candid contract and generated TS bindings | `../../../canisters/kokonut-core/kokonut_core.did`, `../../../apps/frontend/packages/icp-client/src/generated/` |
| ICP-04 | Stable-memory identity, organization and audit records, and the versioned record contract | `../../../rust/canisters/kokonut-core/src/`, `../../../rust/crates/kokonut-storage/` |
| ICP-05 | Internet Identity client and actor construction | `../../../apps/frontend/packages/icp-client/src/` |
| ICP-06 | Principal profile, organization owner membership and caller-derived authorization | `../../../rust/crates/kokonut-identity/`, `../../../rust/crates/kokonut-policy/`, `../../../rust/canisters/kokonut-core/src/` |

This tranche creates the source foundation for a small authenticated identity
vertical slice. It does not deploy canisters, change the existing production
routes, migrate candidate data, or claim the Adelphi pilot is accepted.

## Decisions that need live validation

- The Internet Identity derivation origin is specified as the stable
  `kokonut_frontend` canister origin (`https://<canister-id>.icp.net`). It must
  be recorded in the release configuration before onboarding any real user.
- `hub.kokonut.network` must not be added as an alternative origin until the
  ICP frontend is deployed, the well-known alternative-origin document is
  served with the required CORS headers, and sign-in has been verified end to
  end. Existing ZITADEL accounts are not automatically linked to II principals.
- Mainnet canisters are not deployed by this implementation tranche.
- The local environment has no `icp` CLI, so canister-recipe build/deploy
  acceptance and browser sign-in remain open. PocketIC acceptance no longer
  depends on it: `scripts/ci-icp-pocket-ic.sh` downloads the pinned PocketIC
  server, builds the wasm and runs the canister tests without the ICP CLI.

## Progress

| Gate | Status | Notes |
|---|---|---|
| ICP-00 | Source decisions recorded | ADR choices are documented; identity-origin and deployment details still require environment validation. |
| ICP-01 | Source implemented; local gates pass | Workspace, pinned toolchain and lockfile are present. `cargo fmt`, `clippy -D warnings` on host and wasm32, `check --target wasm32-unknown-unknown` and the full test suite pass locally. The workflow derives the toolchain from `rust-toolchain.toml` and runs the same checks; CI has not run on this change yet. |
| ICP-02 | Manifests implemented; CLI acceptance open | Two canister manifests and project config are present. Local deploy/build acceptance remains open because the ICP CLI is unavailable. |
| ICP-03 | Contract and generation implemented | Candid bindings regenerate cleanly and frontend typecheck passes locally; CI has not run on this change yet. |
| ICP-04 | Implemented; persistence and migration verified | The `kokonut-storage` crate owns the envelope, strict version checks, the ordered migration chain and the bounded resumable sweep. Two PocketIC tests upgrade the installed Wasm and confirm profile, organization, membership, idempotency receipts and the organization counter survive; a third proves the durable migration cursor survives and does not drift. Canister unit tests drive a real stored version 1 audit record through the actual `post_upgrade` sweep and assert the record is rewritten at version 2 and readable. |
| ICP-05 | Client implemented; sign-in acceptance open | II auth-client factory and authenticated actor construction are typechecked. No browser sign-in was exercised. |
| ICP-06 | Minimal source slice implemented; unit and canister tests pass | Caller-derived profile, organization owner membership, idempotency receipt, and audit entry compile. Nine `kokonut-policy` unit tests and six PocketIC canister tests cover anonymous denial (unit and `whoami`), owner access, non-owner owner-role access, cross-organization and cross-principal denial, unregistered-principal refusal, input validation before any write, idempotency replay and conflict, and counter continuity across upgrades. Broader roles, invitations, account linking and recovery remain open. |

## Test coverage

| Layer | Status |
|---|---|
| Pure Rust unit tests | `kokonut-policy`: nine authorization tests. `kokonut-storage`: eighteen tests for the record contract. `kokonut-identity`: five tests for the version 1 to 2 audit migration. `kokonut_core`: five canister unit tests including a real sweep over stored version 1 bytes. |
| PocketIC integration tests | Nine tests in `rust/canisters/kokonut-core/tests/upgrade_persistence.rs`: install, caller identity, cross-tenant denial, idempotency, input validation, upgrade persistence, the storage version contract, migration-cursor durability and post-sweep writes. |
| Migration contract | Strict reject of unknown versions, ordered chain, bounded resumable sweep and durable cursor, all unit tested; the canister sweep is tested end to end on stored version 1 records. |
| Frontend tests | Not present for `@kokonut/icp-client`; only typecheck and build are gated. |

`scripts/ci-icp-pocket-ic.sh` provisions the PocketIC server binary and the
wasm, then runs the whole suite. It needs `cargo`, `curl` and `gzip` only; no
ICP CLI, `dfx` or Docker.

### Deliberate test gaps

- No upgrade test starts from a genuinely older *installed* Wasm, because no
  pre-migration build is published. Migration is proven instead by stored
  version 1 fixtures going through the canister's real sweep.
- There is no read path for audit events yet, so audit append behavior is
  asserted through the record bytes and the migration cursor rather than a
  public query. Adding an audit query is the natural next increment.
- Only audit records have a version 2 layout. Profile, organization, membership
  and idempotency records remain at version 1 and have no migration step.

These are recorded rather than implied to be covered.
