# Edge ingestion protocol (Phase 7 PR4)

**Status:** pure `kokonut-edge` + `kokonut-field` protocol + tests, with
edge-ingestion receipts integrated into `kokonut_field`. **No network
listener, persistent MQTT/WebSocket, provider, arbitrary device command,
binary media, or production.** A concrete edge bridge remains separate.

## Protocol

- `EdgeProtocol` `HttpJson`, `Mqtt`, `FileDrop` labels. **No persistent
  connection or device command.**
- `EdgeEnvelope`: payload_id, device_id, org, location, protocol,
  schema_version, source_version, sequence, payload digest, payload bytes,
  captured_at, source record. Bounded payload (64 KiB), closed versions,
  64-hex digest. No payload body stored in tests.
- Stable event key `device_id:payload_id`; receipt ID includes org + device +
  sequence.
- `EdgeGateway` device registry. Unknown/revoked/out-of-scope device denied.
- `ingest` validates envelope, device active + org/location, idempotency:
  - exact same event + payload digest -> `Duplicate` with original receipt;
  - changed payload under same event -> `Conflict`, original retained;
  - no duplicate effects/receipts;
  - accepted receipts bounded in memory.
- `EdgeReceiptStatus` `Accepted`, `Duplicate`, `Conflict`, `Rejected`.
- No arbitrary command, no persistent connection, no provider URL, no
  credentials, no binary media, no production.

## Tests

- Accepted + duplicate + conflict + one effect.
- Unknown/revoked/out-of-scope + payload bounds + version.
- Protocol labels + stable event key.
- `cargo test -p kokonut-edge`; Clippy; fmt; secrets + diff.

## Follow-up

Canister APIs + stable receipts + authorization + cross-tenant + replay +
upgrade; concrete edge bridge (HTTP server/MQTT bridge) with bounded request
authentication, rate limits, no persistent canister connections; payload
schema registry; device provisioning; attestation; independent security +
target-device acceptance. No production.
