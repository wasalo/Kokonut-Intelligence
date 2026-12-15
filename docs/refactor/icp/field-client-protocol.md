# Field/Delphi client protocol (Phase 7 PR3)

**Status:** pure `kokonut-field` protocol + tests + `kokonut_field` canister
integration + typed `/field/protocol` metadata queue. **No network, binary
media, plaintext private payload, production, persistent MQTT/WebSocket,
device command, arbitrary provider.**

## Protocol

- `DeviceRegistration`: `device_id`, org, location, public key, `Pending →
  Active → Revoked`. **Requester cannot approve own device**; independent
  approver + timestamp; revocation blocks future sync.
- `ConsentGrant`: `consent_id`, org, participant, purpose, scope,
  `Pending → Granted → Withdrawn`; grant time + optional expiry; validation
  requires same org + participant + current grant + unexpired. **No consent
  means no enqueue/sync.**
- `OfflineCapture`: capture ID, device, org, location, participant, consent,
  observation ID, payload digest (64 hex), sequence, captured time, schema +
  source version. Sequence increases per device; duplicate identity fails.
- `SyncBatch`: batch + org + device + source version + bounded captures.
- `OfflineQueue`: device registration/approval/revocation; consent
  grant/revoke; enqueue; sync.
- `SyncReceipt`: batch/device/capture/observation/digest/sequence/source +
  `Accepted`, `Duplicate`, `Conflict`, `Rejected`, reason, received time.
- **Exact replay:** same device sequence/capture + payload digest returns
  `Duplicate` with original receipt; no duplicate captures/receipts.
- **Changed payload:** same sequence/capture with different digest returns
  `Conflict`; original capture remains unchanged. No overwrite.
- **Scope:** device must be Active + org/location; capture must match batch
  org/device; consent valid. Cross-tenant/device denied.
- **Revocation:** consent withdrawn/expired -> `Rejected`; device revoked ->
  `Unauthorized`; no hidden queue drain.

## Tests

- Device registration independent approval + revoke.
- Consent requirement/expiry/scope/revocation.
- Enqueue sequence + duplicate + device/location scope.
- Sync exact duplicate + changed payload conflict + no duplicate receipt.
- Revoked device + consent block future sync.
- `cargo test -p kokonut-field`; clippy; fmt; secrets + diff.

## Not claimed

- No binary media, camera, photo, audio, video, file, GPS stream, sensor
  stream, persistent MQTT/WebSocket, push, background service, device
  command, local storage, service worker, passphrase vault, key exchange, or
  encryption transport.
- No Internet Identity recovery, production device identity, provisioning,
  MDM, attestation, jailbreak detection, hardware-backed keys, or network
  security.
- No canister integration, stable IDs, Candid, live sync, provider, or
  production.

## Follow-up

Canister APIs + stable receipts + authorization + cross-tenant + replay +
upgrade; browser encrypted offline queue + device/consent UX + background
sync + conflict resolution + verified payload digest + media decision +
independent review + target-device acceptance. Owner approves media and
production device scope separately.
