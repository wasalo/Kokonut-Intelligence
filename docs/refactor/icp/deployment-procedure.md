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
frontend pointed at the local core canister:

```bash
VITE_KOKONUT_CORE_CANISTER_ID=<local core canister id> \
VITE_KOKONUT_HOST=http://127.0.0.1:8000 \
  icp deploy --environment local
```

The frontend served HTTP 200, and its built bundle contains
`create_my_location_with_farm` and the new session-restoring UI. A disposable
local identity then exercised the canister directly:

```
create_my_profile                    -> Ok
create_organization("Adelphi", key)  -> org-0000000000000000
create_my_location_with_farm(...)    -> loc-0000000000000000 + farm-0000000000000000
list_my_organizations(null, null)    -> the organization
list_my_locations(org, null, null)   -> the location
list_my_farms(org, null, null)       -> the farm
```

The browser pass is **pending**, not failed: the paired browser is offline
(`paired-offline`; the extension is not connected), so no passkey ceremony has
run and no browser claim is made. The next step is to open the browser profile
with the browse extension and let it reconnect.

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
Init args are `(InternetIdentityFrontendInit)`; `backend_canister_id`, `backend_origin` and
`fetch_root_key` are the three that matter locally, and all three must name **one** replica.

**Where it stops:** the page loads, the CSP is II's own policy, and a `.wasm` request is
answered with `index.html` (`Wrong magic number: "<!DO"`). That is one path missing from the
embedded asset map, not an empty canister. No method on this interface returns the map, so
the next step is comparing the release's `dist/` listing against the URL the page requests —
not a CLI probe. **No passkey ceremony has completed.**

## What remains unverified

| Item | Why it is unverified |
|---|---|
| Mainnet create and install | Needs the owner's controller identity and cycles |
| Cycles budget, thresholds, top-up | ADR-ICP-008 policy, no live canister to apply it to |
| II derivation origin on a custom domain | Needs DNS; ADR-ICP-002 records the decision, not a live browser test |
| Recovery and controller rotation | Only meaningful against a real deployment |

These are Phase 1 concerns and are listed here so that Phase 0 closes on evidence
rather than on a procedure that merely looks complete.
