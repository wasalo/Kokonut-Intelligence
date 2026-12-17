# Live-provider scope proposal (OD-08)

**Status:** owner disposition recorded 17 Dec 2026 — **keep sandbox-only /
defer live providers**. No live provider adapter, credential, network call,
external effect or provider route is approved or implemented; Workflows +
providers remains evidence-collection / owner decision pending for other gaps;
deterministic sandbox remains the only provider mode.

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

## Decision recorded (17 Dec 2026)

**Owner selected: keep deterministic sandbox-only and defer live providers.**

- No live provider adapter, endpoint allowlist activation, credential store or
  secret reference, network call, external effect, live provider route or
  payload export is approved or implemented in this tranche.
- `kokonut_provider` / Control Plane `/ops/providers` remain sandbox-only
  (`sandbox://` references); legacy provider adapters remain legacy reference
  with their rollback checkpoint and are not retired or deleted.
- Live-provider work remains deferred until a separate owner-approved PR
  supplies and approves the provider/endpoint, protocol/bounded schema,
  credential store/rotation/revocation, jurisdiction/privacy/minimization,
  reconciliation/duplicate prevention, independent human disposition,
  metering/budget/rate-limit, incident/disable/rollback, observability and
  security-review inputs listed above. No invented adapter or live semantics
  are recorded as approved.

## Current non-claims

Core/provider remain sandbox-only, no live endpoint is called, no credential
is stored, and legacy provider adapters remain legacy reference with rollback
checkpoint. This disposition is not a domain retirement decision.
