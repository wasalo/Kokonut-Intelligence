# Phase 7 browser acceptance evidence (Orca Internal Browser)

**Status:** partial browser evidence captured on a disposable local replica at
the Phase 7 Completion `develop` head
`057e0ee9a842cf5988c63cb721d623befa72cf1f`. **No production acceptance,
production deployment, live chain/provider/import write, private pilot data, or
plaintext secret is claimed.** This evidence does not close the browser gate
for signed-in human workflows; that gate remains blocked on a human passkey
interaction and is recorded below. PR #246 (docs-only) and PR #247 (provider
canister, no frontend workflow) did not add a rendered route to this surface.

## Environment

- Browser: Orca Internal Browser (built-in tab surface), not an external browser
  automation.
- Exact tree under test: `develop` at
  `057e0ee9a842cf5988c63cb721d623befa72cf1f` (PR #240 merged).
- Local disposable ICP replica with synthetic canisters. All seven backend
  canisters were upgraded from the manifest-equivalent artifacts freshly built
  at this exact head, and the installed local module hashes matched those
  artifacts. Their IDs are disposable and are not recorded as production
  configuration.
- Frontend built with the disposable local core, ops, forms, analytics,
  strategy, field, and import canister IDs, `VITE_KOKONUT_HOST=http://127.0.0.1:8000`,
  and the local Internet Identity backend/frontend settings through the
  localhost proxy. The local proxy serves only the disposable local II frontend
  on `localhost:3001`; it exposes no production service.
- Local Internet Identity 2026-12-10 release (backend/frontend wasm downloaded
  from the official dfinity/internet-identity GitHub release, SHA-256 verified),
  served through the localhost reverse proxy so the passkey origin is a secure
  localhost context.
- No private pilot data was used. The only identity name previously proposed
  was `Synthetic Adelphi Owner 2`.

## Supplemental local II sign-in (Firefox, not Orca acceptance)

The owner subsequently signed in manually using Firefox against the same
disposable local configuration. The session page rendered the local core and II
configuration and showed:

```text
Signed in as nl73t-3p…r-fae
No profile exists for this principal yet.
```

That confirms the local II sign-in path in a second browser, but Firefox is
**not** the approved Orca Internal Browser acceptance surface. It is recorded
only as supplemental context; no signed-in owner/member workflow is claimed as
browser-verified, and no profile, organization, or location was created by
this observation.

## Captured routes and states

All captures below are at the exact head and were taken in Orca's Internal
Browser. Console capture was started with Orca's capture command; console
entries were queried for each route and **zero entries** were recorded during
the captured unauthenticated render.

| Route | Captured state at `057e0ee9` | Screenshot SHA-256 |
|---|---|---|
| `/` | Public home; public directory shows "Public data is temporarily unavailable" because the legacy Gateway directory is unavailable on this ICP-only local deployment (error state) | `86c9b08669d6ed11a4dd4054c06c85fba71a9370114873f4f658c2a7f641b00d` |
| `/session` | Session configured for the disposable local core and local II; sign-in button visible | `4d7937eb3563154ab008b0a99ca654b13a5f936d1f53aa6a96f4326f09e075b3` |
| `/governance/deliberation` | Sign-in required ("Sign in to use strategy records"); no strategy records exposed anonymously | `8ca2a539e0b7fa64852db9507286b68f9639820856ca44602defa54d1b831d2a` |
| `/governance/recommendations` | Sign-in required; review API not exposed anonymously | `ec7e6c8a7fcd5b542295d8785f6c05472adf78a0b5ec39f619cdd04b4d8e344a` |
| `/governance/objectives` | Sign-in required | `808dee4931a1e65e14f403b6078b35596df50e87fb2af9ce6be5b8ecd5d20290` |
| `/ops/analytics` | Public allowlist form rendered without session; private section shows "Sign in to manage private projections"; read-only access notice | `b5662bd8e415789e32eb70ff1ea3b13b9cb1ee6163a77de36235e6ceafc6ec52` |
| `/ops/import` | Sign-in required ("Sign in to use candidate import") | `ac6a3b9dac65f0e3a4a26f533b4a1b3ea6b548bd798565e9169a4c33b731464a` |
| `/ops/recovery` | Sign-in required ("Sign in to view controller recovery records") | `1da1aaa9975a60086a2e7e7d567638c634fbd7210435d8cb538ca98c1595955a` |
| `/field/protocol` | Sign-in required ("Sign in to use the field protocol") | `df5e78ea7a489c0883128f1f1c77bf26c8abda9b3656c3a74c1464760897d801` |
| `/ops/forms` | Sign-in required ("Sign in to view Forms of Capital") | `ccaf6cfeba059be74daff1b4ba90028437cea97f17f5efdd69427c00ed26259c` |
| `/ops/true-cost` | Sign-in required ("Sign in to view true-cost accounting") | `2ccbc40150b8e8b330cde11131fae21302017294321a453da3e99a4c905ae239` |
| `/ops/geospatial` | Sign-in required ("Sign in to view geospatial records") | `2c7c64cc479de3a98e28ab35579b6afdd7d0d9b6df5aca2c6870068c27ea586a` |

Screenshots remain outside the repository (binary media is not committed) in
the capture session's evidence directory; their SHA-256 values are recorded
above. Chrome-style accessibility snapshots confirmed semantic headings,
labeled forms/controls, and explicit sign-in/error text on the checked routes.

## Signed-in workflow gate — blocked on human passkey

A previous local Internet Identity attempt reached the passkey request in the
local browser. An II identity passkey was initially created for the earlier
disposable replica, but the browser/replica reset lost that anchor. On recovery,
a new II identity creation reached the passkey request and the browser held a
pending `passkeyRequest`; the agent cannot complete passkey, biometric, or
security-key prompts. This capture pass did not retry the passkey ceremony.

Therefore the following are **not claimed** as browser-verified:

- signed-in owner creation of synthetic Adelphi organization/location data;
- owner create/submit and role-specific control visibility on strategy,
  analytics, field, import, recovery, forms, true-cost, and geospatial screens;
- member/independent-review separation rendered in a real browser;
- in-browser sync/receipt/conflict flows;
- keyboard-only and screen-reader acceptance beyond semantic snapshots.

These role and lifecycle controls are covered by Vitest render/data tests,
PocketIC authorization/replay/upgrade tests, and the typed canister checks. A
human reviewer can complete the local II passkey assertion and continue the
owner/member pass; once done, this document must be updated with the exact head
and captured results. No signed-in browser claim exists until that happens.

## How to complete the blocked pass

The owner-run route/role/evidence checklist and completion/deferral template
are in [browser-acceptance-runbook.md](browser-acceptance-runbook.md).

1. Keep the local disposable replica running on `127.0.0.1:8000` and the
   localhost II proxy on `localhost:3001` (the proxy only serves the local II
   frontend canister; it does not expose production services).
2. Build and sync the local frontend with the disposable local canister IDs and
   local II settings, as in the local deployment procedure.
3. Open `/session` in Orca Internal Browser and choose **Sign in with Internet
   Identity**.
4. Complete the passkey prompt for the synthetic local identity. Do not use
   production credentials or real pilot data.
5. Create a synthetic organization named `Kokonut Adelphi` and a synthetic
   location, then exercise the owner routes and capture updated screenshots.
6. Add a second disposable principal as a member to exercise independent review
   and denial states, or record explicitly that those states remain covered by
   tests.

## Non-claims

- No production deployment, mainnet/live chain write, live provider/import, or
  controller transfer was exercised.
- No binary media, private pilot data, or plaintext secrets entered the
  repository.
- The public home directory error (`/api/v1/locations` unavailable) reflects
  the local ICP-only deployment without the legacy Gateway API; it is evidence
  of the current local boundary, not a production health claim.
