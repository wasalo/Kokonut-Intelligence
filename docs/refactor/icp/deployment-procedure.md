# Development canister deployment procedure

Phase 0 deliverable: the procedure that installs the canisters in `icp.yaml` on a
development network.

**Status.** The local-network path below was run end to end on 2026-12-03 and the
output is reproduced verbatim. The mainnet path is **documented, not run** — see
[what remains unverified](#what-remains-unverified).

## What this is not

This is not a production deployment procedure. Phase 0 forbids production changes,
and nothing here touches the deployed candidate at `hub.kokonut.network`, its
Compose stacks or its routes. The local canisters are disposable: `.icp/cache/` is
gitignored, the IDs are not recorded anywhere, and none of them are canonical.

## Prerequisites

- `icp` **1.9.0** and `ic-wasm` — see
  [toolchain prerequisites](README.md#toolchain-prerequisites). Without `ic-wasm`
  the build fails at step 1 of 4 with `ic-wasm not found`.
- Cycles account only for mainnet. The local network seeds ICP and cycles
  automatically, so a first local deploy needs nothing but the two binaries.

## Local network — verified

```bash
icp network list                 # local, ic
icp network start local -d       # background; gateway on :8000
icp deploy --environment local
```

Verbatim output of the deploy:

```
Installing canisters:
Syncing canisters:
[kokonut_frontend] synced 12 asset(s) to canister; canister reports state hash 899c764149ddd6eb87e7f3dc069bc61fdb6eb363820b9d96e92ab007e74bc5e6
Created canister kokonut_core with ID 4caro-hl777-77775-aaaba-cai
Created canister kokonut_frontend with ID 4fbx2-kt777-77775-aaabq-cai
Deployed canisters:

Frontends (serving http_request):
  kokonut_frontend: http://kokonut_frontend.local.localhost:8000/

Backends (Candid UI):
  kokonut_core: http://4mc4g-43777-77775-aaaaa-cai.localhost:8000/?id=4caro-hl777-77775-aaaba-cai
```

Those IDs belong to one disposable run. They are not configuration and must not be
copied into a document, a test or a teammate's notes.

`icp deploy` is idempotent: rerunning it reconciles against the recorded IDs rather
than creating a second canister.

## Confirming the canisters respond — verified

```bash
yes | icp canister call --environment local kokonut_core whoami
# (principal "2vxsx-fae")

curl -sS http://kokonut_frontend.local.localhost:8000/
# http=200 bytes=1151
# <title>Kokonut Intelligence · A clearer view of a regenerative network</title>
```

`(principal "2vxsx-fae")` is the anonymous principal, because the default identity
on this machine is `anonymous`. That is expected locally and is proof the
authorization path answers, not proof that a profile was created — writes require
a real identity.

### Sprint 7a local verification — 4 December 2026

The merged 7a-1/7a-2 code was built and deployed to the local replica with the
frontend pointed at the local core canister and the local Internet Identity
provider:

```bash
VITE_KOKONUT_CORE_CANISTER_ID=<local core canister id> \
VITE_KOKONUT_HOST=http://127.0.0.1:8000 \
VITE_KOKONUT_IDENTITY_CANISTER_ID=<local II backend canister id> \
VITE_KOKONUT_IDENTITY_PROVIDER_URL=http://<local II frontend canister id>.localhost:8000/authorize \
  icp deploy --environment local
```

Read the core/frontend ids from `.icp/cache/mappings/local.ids.json`; they are
per-network and can swap between runs. The frontend served HTTP 200, and its
built bundle contains `create_my_location_with_farm` and the session-restoring
UI. A disposable local identity exercised the canister directly:

```
create_my_profile                    -> Ok
create_organization("Adelphi", key)  -> org-0000000000000000
create_my_location_with_farm(...)    -> loc-0000000000000000 + farm-0000000000000000
list_my_organizations(null, null)    -> the organization
list_my_locations(org, null, null)   -> the location
list_my_farms(org, null, null)       -> the farm
```

The browser pass then completed against the local replica:

- `/session` and `/ops/administration` serve the SPA shell with HTTP 200, while
  `/assets/does-not-exist.js` is an honest 404;
- local Internet Identity sign-in and session restore after reload;
- the organization list from `list_my_organizations`;
- an atomic location + first farm created through the screen;
- the existing-location list, including total farm counts from
  `list_my_farms`;
- a second farm added to that existing location through `create_my_farm`.

A temporary, uncommitted harness created the profile and organization for the
browser principal; the screen itself was exercised through its real UI. The
harness was reverted after the pass.

### Sprint 7b organization and membership verification — 5 December 2026

The 7b backend and organization screen were deployed with the local Internet
Identity provider. The browser pass covered:

- the organization list and the caller's owner role;
- creating an organization;
- granting a membership to another principal;
- revoking that membership and seeing the directory return to owner-only.

**A pre-existing `.did` bug surfaced here.** Rust encodes `MembershipRole` as
`Owner`/`Member`, while the committed `.did` had lowercase variants. The role
now matches the wire format, and the browser verified role decoding. On an
existing canister whose old `.did` was lowercase, `icp deploy` can report a
Candid compatibility failure. That is metadata drift, not a wire-format change:
the Rust enum already used the capitalized names. Use `--yes` only for this
disposable local network after confirming the committed `.did` and the Rust
source agree; do not use it to dismiss a real incompatibility.

### Sprint 7c farm registry verification — 5 December 2026

The 7c data layer and farm registry screen were deployed with the local Internet
Identity provider. The browser pass covered:

- an existing location with its farms listed and the total count shown;
- a new location created and selected;
- a farm added to that new location, with the farm listed under it.

This also verifies the distinction between the setup and registry flows:
`create_my_location_with_farm` is the atomic setup path, while the registry uses
`create_my_location` for a location without a farm and `create_my_farm` for the
follow-up farm write.

### Phase 2 observation and evidence verification — 5 December 2026

The observation backend, data layer and `/ops/observations` screen were deployed
with the local Internet Identity provider. The verified path was:

- an organization owner created a consented observation draft with a location,
  farm, source, capture time and public summary, then submitted it for review;
- a distinct local principal held the organization's `Member` role and verified
  the observation with a review reason;
- the owner browser then showed the verified lifecycle and the public
  projection card;
- an anonymous agent read `get_public_observation` and received only the
  allowlisted summary, evidence digest, review timestamp and scoped IDs. The
  private source, creator and reviewer were absent.

The owner create/submit/public-card path was exercised through the browser.
The independent review was submitted directly to the local replica by the
second principal. Creating a second local Internet Identity browser profile
requires an interactive passkey, so the member UI was not counted as a second
browser acceptance pass; its reviewer-control predicate is covered by Vitest
and the canister authorization by PocketIC. That boundary is also recorded in
the [Phase 2 plan](phase-2-plan.md).

The temporary verification harness was removed, and the disposable local
canister state was not promoted.

### Phase 2 offline field capture verification — 5 December 2026

The `/field/capture` route was exercised against the same local replica:

- the registry choices were loaded and cached for the signed-in principal;
- with the browser in offline mode, a capture against a cached farm was saved
  to the IndexedDB queue with its `field-create-<uuid>` and
  `field-submit-<uuid>` keys visible;
- the queued record survived the harness's failed offline navigation
  (`ERR_INTERNET_DISCONNECTED`) in IndexedDB; after reconnecting and
  reloading, the same create key was displayed and the capture auto-synced;
- the receipt showed `Submitted`, the observation id, one attempt and no error;
- a manual `Sync now` reported `The queue is up to date`, and the observation
  list contained exactly one `Offline rain gauge 1` record.

The harness's offline mode blocks the full document request, so an offline
HTTP reload itself was not accepted. Queue survival was verified across the
failed offline navigation and the subsequent connected reload, while the
IndexedDB-backed Vitest suite covers every create/submit retry boundary with
the original keys.

### Phase 2 encrypted offline queue verification — 6 December 2026

Orca's embedded browser opened the local `/field/capture` route in the existing
signed-in session:

- the metadata-only `Offline rain gauge 1` record from the previous pass was
  migrated to an encrypted payload when the queue passphrase was created;
- IndexedDB held only `ciphertext` and `iv` for the record, with no `source`
  property and `publicSummary: null`; the vault held `version`, `salt`,
  `iterations` and `verifier`, but no passphrase;
- a wrong passphrase was rejected, locking hid the source and disabled sync,
  and the correct passphrase restored the source and capture form;
- a fresh capture with a public summary was saved while offline. Its record had
  a 195-byte ciphertext and a 12-byte IV with no plaintext source or summary.
  The test record was removed and the browser returned online;
- the page reported `Session unavailable`, so this pass does not claim a new
  canister sync. The existing submitted receipt remained readable and the
  queue reported `The queue is up to date`.

### Phase 2 encrypted evidence and rework verification — 5 December 2026

The vetKeys and rework branches were deployed to the same local replica:

- an owner created an observation with the vetKeys prototype. The list showed
  only `encrypted source`, and the selected record displayed a
  ciphertext-digest marker rather than the source;
- after a browser reload, the authorized reader selected the record and
  decrypted the source through the vetKey path;
- a second local principal decrypted the same 77-byte ciphertext with its own
  transport key, and the plaintext digest matched;
- two transport keys for one principal recovered the same 48-byte vetKey and
  the same plaintext;
- a rejected plaintext observation was revised with a reason, resubmitted and
  independently verified. The previous review reason remained visible in the
  rework record, and the revised observation reached `Verified`.

PocketIC runs with a test threshold-key subnet cover the key-release
authorization, cross-tenant denial, payload-id uniqueness, encrypted rework
rotation, revocation and upgrade persistence. This is `test_key_1` prototype
evidence, not production or mainnet acceptance. The
[vetKeys evaluation](vetkeys-evaluation.md) records the open independent-review
and key-policy gates.

### Phase 3 metric engine verification — 7 December 2026

The metric kernel, computation, review/projection and `/ops/metrics` screen
were deployed to the local replica. Formula definitions were registered by the
controller identity:

- Orca's embedded browser computed a loss-rate draft from gross harvest 1,500
  and net harvest 1,400. The screen showed `6.67%`, formula version 1, the
  canonical input digest and the draft status.
- The first attempt exposed a real UI defect: the idempotency fingerprint used
  `JSON.stringify` on `bigint` fields, so computation failed before reaching
  the canister. The fingerprint now tags and stringifies bigint values, with a
  regression test. The fixed frontend was rebuilt, redeployed and retested.
- The owner could not verify its own value. A second principal was granted
  `Member` and verified the value through the canister with
  `Reviewed in Orca pass`.
- The browser then showed the value as `verified` and rendered the public
  projection: `6.67%`, `Public loss rate`, formula version 1, the input digest
  and the review timestamp. The legacy gateway metric list remains available
  at `/ops/metrics/legacy`.

The independent review itself was driven by the second principal through the
CLI, not by a second browser session. The browser verified the resulting
review state and public projection; it did not exercise the review button as
the member.

## `icp canister call` prompts and has no flag to suppress it

1.9.0 prints `Do you want to send this message? [y/N]` and, without a terminal,
  answers itself: `User cancelled.` — an empty result that reads like success.
There is no `--yes`, `--force` or `--no-confirm` in this version. Piping `yes` is
the only non-interactive path found, and `--yes` is rejected with a usage error.
A script that skips this line silently sends nothing.

## Upgrade — verified

```bash
icp deploy --mode upgrade --environment local
```

Verbatim output:

```
[kokonut_frontend] 12 asset(s) already up to date
Deployed canisters:
  ...
```

The canister is still callable afterwards, and stable memory survives the upgrade —
proved by `tests/upgrade_persistence.rs` in the PocketIC harness (15 tests), which
is the reason that harness exists. Upgrade is the risky half of any deploy: a
`reinstall` discards state, so `--mode upgrade` is the only mode appropriate for a
network holding anything you want to keep.

## Stop the network

```bash
icp network stop
# Stopping background network (PID: 74538)...
# Network stopped successfully
```

## Mainnet — documented, not run

No step below has been executed. An assistant cannot run them: they need a
controller identity the owner holds and a funded cycles account.

```bash
icp identity default <owner-identity>     # must control the canister
icp cycles balance                        # confirm funding before creating
icp deploy --environment ic
```

Controller and cycles policy is a recorded decision, not an improvised one — see
ADR-ICP-008 in [architecture decisions](architecture-decisions.md): budget,
thresholds, top-up authority and controller set. Read it before the first mainnet
install, because the controller set is the only thing that can change the canister
afterwards.

## Local Internet Identity — measured, and where it stops

`icp` 1.9.0 cannot deploy a released wasm: `deploy`'s recipes are plugin-based for our own
source and refuse anything else. `dfx` can, so it was installed for this alone —
**`dfx 0.33.1`, deprecated by its own warning on every command**. Remove it if II is not
pursued; it is a toolchain addition for one job.

Both canisters deploy on the `icp` local replica (`:8000`):

```
internet_identity_backend    xi2pc-dl777-77777-aaaaq-cai   stats -> record
internet_identity_frontend   xgyck-y3777-77777-aaabq-cai   serves its bundle, 200
```

The frontend's real interface, read from its own `icp:public candid:service` section:

```
service : (InternetIdentityFrontendInit) -> {
    http_request : (HttpRequest) -> (HttpResponse) query;
    http_request_update : (HttpRequest) -> (HttpResponse);
};
```

**Two methods.** It is an HTTP asset canister and nothing else — so `list_assets` does not
exist on it, and a probe for that method returned "no such method" rather than an answer.
Init args are `(InternetIdentityFrontendInit)`. The working local configuration
is:

```text
record {
  backend_canister_id = principal "<II backend canister id>";
  backend_origin = "http://<II backend canister id>.localhost:8000";
  fetch_root_key = opt true;
  dev_csp = opt true;
}
```

`backend_origin` must be the **backend** canister's origin, not the frontend's:
the frontend fetches `/.config.did.bin` from that origin. `dev_csp` is required
because the production CSP allows `connect-src 'self' https:` and the local
replica is plain HTTP. Install it with `dfx` (the recipe CLI cannot deploy a
released wasm):

```bash
yes | dfx canister install <II frontend canister id> \
  --network http://127.0.0.1:8000 \
  --mode reinstall \
  --wasm internet_identity_frontend.wasm.gz \
  --argument '(record {
    backend_canister_id = principal "<II backend canister id>";
    backend_origin = "http://<II backend canister id>.localhost:8000";
    fetch_root_key = opt true;
    dev_csp = opt true;
  })'
```

The app's `VITE_KOKONUT_IDENTITY_CANISTER_ID` is the **backend** canister id,
while `VITE_KOKONUT_IDENTITY_PROVIDER_URL` is the **frontend** canister's
`/authorize` URL. They are different canisters. AuthClient also needs the
configured replica host and loopback root-key policy, which
`resolveIcpAuthAgentOptions` now supplies; without it the ceremony completes and
then fails certificate verification.

**Earlier measurement, now explained.** The previous pass saw a `.wasm` request
answered with `index.html` and stopped before a passkey ceremony. The current
release's failing request was `/.config.did.bin`, and the cause was
configuration, not a missing asset: `backend_origin` pointed at the frontend and
the production CSP blocked the HTTP backend. With the arguments above, the
passkey ceremony completed and the app restored the session after reload.

## What remains unverified

| Item | Why it is unverified |
|---|---|
| Mainnet create and install | Needs the owner's controller identity and cycles |
| Cycles budget, thresholds, top-up | ADR-ICP-008 policy, no live canister to apply it to |
| II derivation origin on a custom domain | Needs DNS; ADR-ICP-002 records the decision, not a live browser test |
| Recovery and controller rotation | Only meaningful against a real deployment |

These are Phase 1 concerns and are listed here so that Phase 0 closes on evidence
rather than on a procedure that merely looks complete.
