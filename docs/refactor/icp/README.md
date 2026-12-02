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
| ICP-04 | Stable-memory identity, organization and audit records | `../../../rust/canisters/kokonut-core/src/` |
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
- The local environment currently has no `icp` CLI. Local replica, PocketIC,
  stable-memory upgrade, canister-recipe, and browser sign-in acceptance
  therefore remain open until the toolchain is provisioned and exercised.

## Progress

| Gate | Status | Notes |
|---|---|---|
| ICP-00 | Source decisions recorded | ADR choices are documented; identity-origin and deployment details still require environment validation. |
| ICP-01 | Source implemented; wasm compile passed locally | Workspace, pinned toolchain and lockfile are present. `cargo fmt`, `clippy -D warnings`, `check --target wasm32-unknown-unknown` and `test --workspace` pass locally. The workflow derives the toolchain from `rust-toolchain.toml` and runs the same four checks; CI has not run on this change yet. |
| ICP-02 | Manifests implemented; CLI acceptance open | Two canister manifests and project config are present. Local deploy/build acceptance remains open because the ICP CLI is unavailable. |
| ICP-03 | Contract and generation implemented | Candid bindings regenerate cleanly and frontend typecheck passes locally; CI has not run on this change yet. |
| ICP-04 | Source implemented; upgrade acceptance open | Stable-memory regions and versioned CBOR envelope are compiled. Persistence across upgrades is unverified. |
| ICP-05 | Client implemented; sign-in acceptance open | II auth-client factory and authenticated actor construction are typechecked. No browser sign-in was exercised. |
| ICP-06 | Minimal source slice implemented; policy unit tests pass | Caller-derived profile, organization owner membership, idempotency receipt, and audit entry compile. Nine `kokonut-policy` unit tests cover anonymous denial, owner access, non-owner owner-role access, cross-organization and cross-principal denial, and argument-only determinism. Broader roles, invitations, account linking, recovery and multi-tenant acceptance remain open. |

## Test coverage

| Layer | Status |
|---|---|
| Pure Rust unit tests | Present for `kokonut-policy` only; run by `cargo test --workspace` locally and in `icp-foundation.yml`. |
| PocketIC integration tests | Not present. No canister install, caller-identity, or upgrade-persistence test exists. |
| Stable-memory upgrade test | Not present. The versioned CBOR envelope and memory-ID registry are unexercised across an upgrade. |
| Frontend tests | Not present for `@kokonut/icp-client`; only typecheck and build are gated. |
