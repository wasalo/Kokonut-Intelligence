# Live-provider scope proposal (OD-08)

**Status:** documentation-only proposal requested by owner 17 Dec 2026.
**No live provider adapter, credential, network call, external effect or
provider route is approved or implemented.** Workflows + providers remains
evidence-collection / owner decision pending; deterministic sandbox remains
the only provider mode.

## Owner-selected scope

Prepare a separate live-provider proposal; no live integration until explicit
owner approval. The proposal must cover, with owner-supplied facts:

- provider and endpoint identity/allowlist, protocol/API version and bounded
  request/response schemas;
- credential store/secret-reference design outside canister state (no secrets
  in canister, fixtures, logs or repo), rotation and revocation ownership;
- deterministic sandbox parity tests and a live-adapter allowlist boundary;
- data-processing jurisdiction/privacy classification and payload minimization;
- reconciliation semantics for ambiguous/irreversible external outcomes and
  duplicate prevention;
- human disposition gates (independent reviewer, self-review denial, audit);
- metering/budget/rate-limit constraints within existing 4096 KiB canister
  budget;
- incident/disable/rollback procedures, observability and security review
  sign-off.

## Current non-claims

Until a separate owner-approved PR supplies those inputs, core/provider remain
sandbox-only, no live endpoint is called, no credential is stored, and legacy
provider adapters remain legacy reference with rollback checkpoint.
