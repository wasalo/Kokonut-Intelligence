import { useEffect, useMemo, useRef, useState, type FormEvent } from "react";
import { Actor } from "@icp-sdk/core/agent";

import {
  ConsentStatus,
  createKokonutFieldActor,
  DeviceStatus,
  SyncStatus,
  type ConsentRecord,
  type DeviceRegistration,
  type KokonutFieldActor,
  type Location,
  type Membership,
  type OfflineCapture,
  type Organization,
  type SyncBatch,
  type SyncReceipt,
} from "@kokonut/icp-client";

import { configurationFromEnvironment } from "../auth/SignInPanel";
import { useIcpSessionContext } from "../auth/IcpSessionProvider";
import { getMyMembership, isOwner } from "../general-operations/organizationAdminData";
import { listLocations, listOrganizations } from "../general-operations/locationSetupData";
import {
  createConsent,
  decideDevice,
  FieldErrorFailure,
  fieldIdempotencyKey,
  isFieldDigest,
  listCaptures,
  listConsents,
  listDevices,
  listSyncReceipts,
  nextSequence,
  payloadDigest,
  registerDevice,
  revokeConsent,
  syncBatch,
  type FieldAttempt,
} from "./fieldProtocolData";

export interface PendingBatch {
  batch: SyncBatch;
  idempotencyKey: string;
}

export interface QueueState {
  drafts: OfflineCapture[];
  pending: PendingBatch | null;
  receipts: SyncReceipt[];
}

const EMPTY_QUEUE: QueueState = { drafts: [], pending: null, receipts: [] };

function errorMessage(error: unknown): string {
  if (error instanceof FieldErrorFailure) return error.message;
  return error instanceof Error ? error.message : "The request could not be completed.";
}

function timestamp(value: bigint | undefined): string {
  if (value === undefined) return "not recorded";
  const milliseconds = Number(value / 1_000_000n);
  if (!Number.isFinite(milliseconds) || milliseconds <= 0) return "not recorded";
  return new Date(milliseconds).toISOString();
}

function queueKey(principal: string, organizationId: string, locationId: string, deviceId: string): string {
  return `kokonut-icp-field-protocol:${principal}:${organizationId}:${locationId}:${deviceId}`;
}

export function serializeQueue(queue: QueueState): string {
  return JSON.stringify(queue, (_key, value: unknown) =>
    typeof value === "bigint" ? `${value}n` : value,
  );
}

function bigintValue(value: bigint | string): bigint {
  if (typeof value === "bigint") return value;
  return BigInt(value.endsWith("n") ? value.slice(0, -1) : value);
}

function reviveCapture(value: OfflineCapture): OfflineCapture {
  return {
    ...value,
    sequence: bigintValue(value.sequence),
    captured_at_ns: bigintValue(value.captured_at_ns),
    schema_version: Number(value.schema_version),
    source_version: Number(value.source_version),
  };
}

function reviveReceipt(value: SyncReceipt): SyncReceipt {
  return {
    ...value,
    sequence: bigintValue(value.sequence),
    source_version: Number(value.source_version),
    received_at_ns: bigintValue(value.received_at_ns),
  };
}

export function parseFieldQueue(raw: string | null): QueueState {
  if (raw === null) return EMPTY_QUEUE;
  try {
    const parsed = JSON.parse(raw) as QueueState;
    return {
      drafts: Array.isArray(parsed.drafts) ? parsed.drafts.map(reviveCapture) : [],
      pending:
        parsed.pending === null || parsed.pending === undefined
          ? null
          : {
              idempotencyKey: parsed.pending.idempotencyKey,
              batch: {
                ...parsed.pending.batch,
                source_version: Number(parsed.pending.batch.source_version),
                captures: parsed.pending.batch.captures.map(reviveCapture),
              },
            },
      receipts: Array.isArray(parsed.receipts)
        ? parsed.receipts.map(reviveReceipt)
        : [],
    };
  } catch {
    return EMPTY_QUEUE;
  }
}

function loadQueue(key: string): QueueState {
  if (typeof window === "undefined") return EMPTY_QUEUE;
  return parseFieldQueue(window.localStorage.getItem(key));
}

function storeQueue(key: string, queue: QueueState): void {
  if (typeof window === "undefined") return;
  window.localStorage.setItem(key, serializeQueue(queue));
}

export function FieldRoleSummary({
  canManage,
}: {
  canManage: boolean;
}) {
  return (
    <p className="migration-note" role="note">
      {canManage
        ? "Owner access: register devices and independently approve or revoke devices requested by other principals."
        : "Member access: request devices and manage only your own consent. Device approval and revocation are hidden."}
      {" "}Consent is always participant-scoped; an owner cannot grant it for
      somebody else. The canister re-checks current delegation on every call.
    </p>
  );
}

export function DeviceCardView({
  device,
  caller,
  canManage,
  pending,
  onApprove,
  onRevoke,
}: {
  device: DeviceRegistration;
  caller: string;
  canManage: boolean;
  pending: boolean;
  onApprove: () => void;
  onRevoke: () => void;
}) {
  const selfRequest = device.requested_by === caller;
  return (
    <article className="farm-activity-card">
      <header>
        <div>
          <h4>{device.device_id}</h4>
          <p>location <code>{device.location_id}</code></p>
        </div>
        <strong>{device.status}</strong>
      </header>
      <dl>
        <div><dt>Public key</dt><dd><code>{device.public_key}</code></dd></div>
        <div><dt>Requested by</dt><dd><code>{device.requested_by}</code></dd></div>
        <div><dt>Approved by</dt><dd><code>{device.approved_by ?? "not recorded"}</code></dd></div>
        <div><dt>Registered</dt><dd>{timestamp(device.registered_at_ns)}</dd></div>
        <div><dt>Approved</dt><dd>{timestamp(device.approved_at_ns)}</dd></div>
        <div><dt>Revoked</dt><dd>{timestamp(device.revoked_at_ns)}</dd></div>
      </dl>
      <div className="farm-activity-form-actions">
        {canManage && device.status === DeviceStatus.Pending && !selfRequest && (
          <button type="button" className="primary-action" onClick={onApprove} disabled={pending}>
            Approve device
          </button>
        )}
        {canManage && device.status === DeviceStatus.Active && (
          <button type="button" className="secondary-action" onClick={onRevoke} disabled={pending}>
            Revoke device
          </button>
        )}
      </div>
      {canManage && device.status === DeviceStatus.Pending && selfRequest && (
        <p className="migration-note" role="note">
          A requester cannot approve their own device. Another owner must approve it.
        </p>
      )}
    </article>
  );
}

export function ConsentCardView({
  record,
  caller,
  pending,
  onRevoke,
}: {
  record: ConsentRecord;
  caller: string;
  pending: boolean;
  onRevoke: () => void;
}) {
  const consent = record.consent;
  const own = consent.participant_id === caller;
  return (
    <article className="farm-activity-card">
      <header>
        <div>
          <h4>{consent.consent_id}</h4>
          <p>{consent.purpose} · scope {consent.scope}</p>
        </div>
        <strong>{consent.status}</strong>
      </header>
      <dl>
        <div><dt>Participant</dt><dd><code>{consent.participant_id}</code></dd></div>
        <div><dt>Location</dt><dd><code>{record.location_id}</code></dd></div>
        <div><dt>Granted</dt><dd>{timestamp(consent.granted_at_ns)}</dd></div>
        <div><dt>Expires</dt><dd>{timestamp(consent.expires_at_ns)}</dd></div>
        <div><dt>Withdrawn</dt><dd>{timestamp(consent.revoked_at_ns)}</dd></div>
      </dl>
      {own && consent.status === ConsentStatus.Granted && (
        <button type="button" className="secondary-action" onClick={onRevoke} disabled={pending}>
          Withdraw consent
        </button>
      )}
    </article>
  );
}

export function SyncReceiptCardView({ receipt }: { receipt: SyncReceipt }) {
  return (
    <article className="farm-activity-card">
      <header>
        <div>
          <h4>{receipt.capture_id}</h4>
          <p>sequence {String(receipt.sequence)} · observation <code>{receipt.observation_id}</code></p>
        </div>
        <strong>{receipt.status}</strong>
      </header>
      <dl>
        <div><dt>Receipt</dt><dd><code>{receipt.receipt_id}</code></dd></div>
        <div><dt>Payload digest</dt><dd><code>{receipt.payload_digest}</code></dd></div>
        <div><dt>Reason</dt><dd>{receipt.reason ?? "none"}</dd></div>
        <div><dt>Received</dt><dd>{timestamp(receipt.received_at_ns)}</dd></div>
      </dl>
      {receipt.status === SyncStatus.Conflict && (
        <p className="migration-note" role="alert">
          The payload changed under a stable capture identity. The original
          capture remains unchanged; no overwrite occurred.
        </p>
      )}
      {receipt.status === SyncStatus.Duplicate && (
        <p className="migration-note" role="status">
          Exact replay recognized. No duplicate capture or effect was created.
        </p>
      )}
      {receipt.status === SyncStatus.Rejected && (
        <p className="migration-note" role="alert">
          The capture was rejected. Check current consent and device state.
        </p>
      )}
    </article>
  );
}

export function FieldProtocolPage() {
  const { actor: coreActor, state } = useIcpSessionContext();
  const signedIn = state.status === "signed-in";
  const caller = state.status === "signed-in" ? state.principal : "";
  const fieldCanisterId = (
    configurationFromEnvironment().fieldCanisterId ?? ""
  ).trim();
  const fieldActor: KokonutFieldActor | null = useMemo(() => {
    if (!coreActor || fieldCanisterId === "") return null;
    const agent = Actor.agentOf(coreActor);
    if (!agent) return null;
    return createKokonutFieldActor(fieldCanisterId, { agent });
  }, [coreActor, fieldCanisterId]);

  const [organizations, setOrganizations] = useState<Organization[]>([]);
  const [locations, setLocations] = useState<Location[]>([]);
  const [organizationId, setOrganizationId] = useState("");
  const [locationId, setLocationId] = useState("");
  const [membership, setMembership] = useState<Membership | null>(null);
  const [devices, setDevices] = useState<DeviceRegistration[]>([]);
  const [consents, setConsents] = useState<ConsentRecord[]>([]);
  const [deviceId, setDeviceId] = useState("");
  const [queue, setQueue] = useState<QueueState>(EMPTY_QUEUE);
  const [serverReceipts, setServerReceipts] = useState<SyncReceipt[]>([]);
  const [serverCaptures, setServerCaptures] = useState<OfflineCapture[]>([]);
  const [payloadText, setPayloadText] = useState("");
  const [payloadDigestValue, setPayloadDigestValue] = useState("");
  const [loading, setLoading] = useState(false);
  const [pending, setPending] = useState("");
  const [error, setError] = useState("");
  const [notice, setNotice] = useState("");
  const attempts = useRef(new Map<string, FieldAttempt>());
  const requestVersion = useRef(0);

  const selectedOrganization = organizations.find(
    (organization) => organization.id === organizationId,
  );
  const canManage =
    signedIn &&
    ((selectedOrganization?.owner.toText() === caller) ||
      (membership !== null && isOwner(membership.role)));
  const activeDevices = devices.filter(
    (device) => device.status === DeviceStatus.Active,
  );
  const grantedConsents = consents.filter(
    (record) => record.consent.status === ConsentStatus.Granted,
  );
  const currentQueueKey =
    caller !== "" && organizationId !== "" && locationId !== "" && deviceId !== ""
      ? queueKey(caller, organizationId, locationId, deviceId)
      : "";

  async function run(
    tag: string,
    action: string,
    scope: string,
    payload: unknown,
    operation: (idempotencyKey: string) => Promise<void>,
  ) {
    if (!fieldActor) return;
    const attemptKey = `${action}:${scope}`;
    const attempt = fieldIdempotencyKey(
      attempts.current.get(attemptKey) ?? null,
      action,
      payload,
    );
    attempts.current.set(attemptKey, attempt);
    setPending(tag);
    setError("");
    setNotice("");
    try {
      await operation(attempt.key);
      attempts.current.delete(attemptKey);
    } catch (caught) {
      setError(errorMessage(caught));
    } finally {
      setPending("");
    }
  }

  async function refresh() {
    const request = ++requestVersion.current;
    if (!coreActor || !fieldActor || !organizationId || !locationId) {
      setDevices([]);
      setConsents([]);
      setMembership(null);
      return;
    }
    setLoading(true);
    setError("");
    try {
      const [loadedMembership, loadedDevices, loadedConsents] = await Promise.all([
        getMyMembership(coreActor, organizationId).catch(() => null),
        listDevices(fieldActor, organizationId, locationId),
        listConsents(fieldActor, organizationId, locationId),
      ]);
      if (request !== requestVersion.current) return;
      setMembership(loadedMembership);
      setDevices(loadedDevices);
      setConsents(loadedConsents);
      setDeviceId((current) =>
        loadedDevices.some(
          (device) =>
            device.device_id === current && device.status === DeviceStatus.Active,
        )
          ? current
          : loadedDevices.find((device) => device.status === DeviceStatus.Active)
              ?.device_id ?? "",
      );
    } catch (caught) {
      if (request !== requestVersion.current) return;
      setError(errorMessage(caught));
      setDevices([]);
      setConsents([]);
    } finally {
      if (request === requestVersion.current) setLoading(false);
    }
  }

  async function refreshDeviceRecords(selectedDevice = deviceId) {
    if (!fieldActor || !organizationId || !locationId || !selectedDevice) {
      setServerReceipts([]);
      setServerCaptures([]);
      return;
    }
    try {
      const [receipts, captures] = await Promise.all([
        listSyncReceipts(fieldActor, organizationId, locationId, selectedDevice),
        listCaptures(fieldActor, organizationId, locationId, selectedDevice),
      ]);
      setServerReceipts(receipts);
      setServerCaptures(captures);
    } catch (caught) {
      setError(errorMessage(caught));
    }
  }

  useEffect(() => {
    if (!coreActor || !signedIn) {
      setOrganizations([]);
      setOrganizationId("");
      return;
    }
    let active = true;
    void listOrganizations(coreActor)
      .then((loaded) => {
        if (!active) return;
        setOrganizations(loaded);
        setOrganizationId((current) =>
          loaded.some((organization) => organization.id === current)
            ? current
            : loaded[0]?.id ?? "",
        );
      })
      .catch((caught: unknown) => {
        if (active) setError(errorMessage(caught));
      });
    return () => {
      active = false;
    };
  }, [coreActor, signedIn]);

  useEffect(() => {
    if (!coreActor || !signedIn || !organizationId) {
      setLocations([]);
      setLocationId("");
      return;
    }
    let active = true;
    void listLocations(coreActor, organizationId)
      .then((loaded) => {
        if (!active) return;
        setLocations(loaded);
        setLocationId((current) =>
          loaded.some((location) => location.id === current)
            ? current
            : loaded[0]?.id ?? "",
        );
      })
      .catch((caught: unknown) => {
        if (active) setError(errorMessage(caught));
      });
    return () => {
      active = false;
    };
  }, [coreActor, signedIn, organizationId]);

  useEffect(() => {
    void refresh();
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [coreActor, fieldActor, organizationId, locationId]);

  useEffect(() => {
    if (currentQueueKey === "") {
      setQueue(EMPTY_QUEUE);
      return;
    }
    setQueue(loadQueue(currentQueueKey));
  }, [currentQueueKey]);

  useEffect(() => {
    void refreshDeviceRecords();
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [fieldActor, organizationId, locationId, deviceId]);

  function updateQueue(next: QueueState) {
    setQueue(next);
    if (currentQueueKey !== "") storeQueue(currentQueueKey, next);
  }

  async function handleRegisterDevice(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    if (!fieldActor || !organizationId || !locationId) return;
    const form = event.currentTarget;
    const values = new FormData(form);
    const input = {
      organization_id: organizationId,
      location_id: locationId,
      device_id: String(values.get("deviceId") ?? "").trim(),
      public_key: String(values.get("publicKey") ?? "").trim(),
    };
    await run("device-register", "device-register", input.device_id, input, async (key) => {
      await registerDevice(fieldActor, input, key);
      await refresh();
      form.reset();
      setNotice("Device requested. It remains Pending until another owner approves it.");
    });
  }

  async function handleDeviceDecision(
    device: DeviceRegistration,
    action: "approve" | "revoke",
  ) {
    if (!fieldActor) return;
    const input = {
      organization_id: device.organization_id,
      location_id: device.location_id,
      device_id: device.device_id,
    };
    await run(
      `device-${action}-${device.device_id}`,
      `device-${action}`,
      device.device_id,
      input,
      async (key) => {
        await decideDevice(fieldActor, input, action, key);
        await refresh();
        setNotice(action === "approve" ? "Device approved." : "Device revoked. Future sync is blocked.");
      },
    );
  }

  async function handleCreateConsent(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    if (!fieldActor || !organizationId || !locationId || caller === "") return;
    const form = event.currentTarget;
    const values = new FormData(form);
    const expiryText = String(values.get("expiresAt") ?? "").trim();
    let expiresAt: bigint | undefined;
    if (expiryText !== "") {
      const milliseconds = Date.parse(expiryText);
      if (!Number.isFinite(milliseconds)) {
        setError("Enter a valid consent expiry.");
        return;
      }
      expiresAt = BigInt(milliseconds) * 1_000_000n;
    }
    const input = {
      organization_id: organizationId,
      location_id: locationId,
      consent_id: String(values.get("consentId") ?? "").trim(),
      participant_id: caller,
      purpose: String(values.get("purpose") ?? "").trim(),
      scope: String(values.get("scope") ?? "").trim(),
      expires_at_ns: expiresAt,
    };
    await run("consent-create", "consent-create", input.consent_id, input, async (key) => {
      await createConsent(fieldActor, input, key);
      await refresh();
      form.reset();
      setNotice("Consent granted by the participant.");
    });
  }

  async function handleRevokeConsent(record: ConsentRecord) {
    if (!fieldActor) return;
    const input = {
      organization_id: record.consent.organization_id,
      location_id: record.location_id,
      consent_id: record.consent.consent_id,
    };
    await run(
      `consent-revoke-${input.consent_id}`,
      "consent-revoke",
      input.consent_id,
      input,
      async (key) => {
        await revokeConsent(fieldActor, input, key);
        await refresh();
        setNotice("Consent withdrawn. Future sync using it is blocked.");
      },
    );
  }

  function handleAddCapture(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    if (!organizationId || !locationId || !deviceId || caller === "") return;
    const form = event.currentTarget;
    const values = new FormData(form);
    const digest = String(values.get("payloadDigest") ?? "").trim().toLowerCase();
    if (!isFieldDigest(digest)) {
      setError("Payload digest must be 64 hexadecimal characters.");
      return;
    }
    const capturedAtMs = Date.parse(String(values.get("capturedAt") ?? ""));
    if (!Number.isFinite(capturedAtMs)) {
      setError("Enter a valid capture time.");
      return;
    }
    let sequence: bigint;
    try {
      sequence = BigInt(String(values.get("sequence") ?? "1"));
    } catch {
      setError("Sequence must be an integer of at least 1.");
      return;
    }
    const capture: OfflineCapture = {
      capture_id: String(values.get("captureId") ?? "").trim(),
      device_id: deviceId,
      organization_id: organizationId,
      location_id: locationId,
      participant_id: caller,
      consent_id: String(values.get("consentId") ?? ""),
      observation_id: String(values.get("observationId") ?? "").trim(),
      payload_digest: digest,
      sequence,
      captured_at_ns: BigInt(capturedAtMs) * 1_000_000n,
      schema_version: Number(values.get("schemaVersion") ?? "1"),
      source_version: Number(values.get("sourceVersion") ?? "1"),
    };
    if (capture.sequence < 1n || capture.schema_version < 1 || capture.source_version < 1) {
      setError("Sequence and versions must be at least 1.");
      return;
    }
    if (queue.drafts.some((draft) => draft.capture_id === capture.capture_id)) {
      setError("That capture id is already in the local queue.");
      return;
    }
    updateQueue({ ...queue, drafts: [...queue.drafts, capture] });
    form.reset();
    setNotice("Capture added to the local metadata queue. No private payload was stored.");
  }

  function removeDraft(captureId: string) {
    updateQueue({
      ...queue,
      drafts: queue.drafts.filter((capture) => capture.capture_id !== captureId),
    });
  }

  async function handleSync() {
    if (!fieldActor || !organizationId || !deviceId) return;
    let pendingBatch = queue.pending;
    if (pendingBatch === null) {
      if (queue.drafts.length === 0) {
        setError("Add at least one capture before syncing.");
        return;
      }
      const batch: SyncBatch = {
        batch_id: `batch-${globalThis.crypto.randomUUID()}`,
        organization_id: organizationId,
        device_id: deviceId,
        source_version: 1,
        captures: queue.drafts,
      };
      pendingBatch = {
        batch,
        idempotencyKey: `field-sync-${globalThis.crypto.randomUUID()}`,
      };
      updateQueue({ ...queue, pending: pendingBatch });
    }
    const batchToSync = pendingBatch;
    setPending("field-sync");
    setError("");
    setNotice("");
    try {
      const receipts = await syncBatch(
        fieldActor,
        batchToSync.batch,
        batchToSync.idempotencyKey,
      );
      const remaining = queue.drafts.filter(
        (capture) =>
          !batchToSync.batch.captures.some(
            (synced) => synced.capture_id === capture.capture_id,
          ),
      );
      updateQueue({
        drafts: remaining,
        pending: null,
        receipts: [...receipts, ...queue.receipts],
      });
      await refreshDeviceRecords(deviceId);
      setNotice(
        `${receipts.length} receipt${receipts.length === 1 ? "" : "s"} recorded. Accepted and duplicate receipts are safe to retry; conflicts never overwrite the original.`,
      );
    } catch (caught) {
      setError(errorMessage(caught));
    } finally {
      setPending("");
    }
  }

  if (!signedIn) {
    return (
      <section aria-labelledby="field-protocol-heading">
        <p className="eyebrow">Field Operations · ICP protocol</p>
        <h2 id="field-protocol-heading">Sign in to use the field protocol</h2>
        <p className="lead">Device, consent, and sync calls require the same Internet Identity session as the control plane.</p>
        <a className="primary-action" href="/session">Sign in to continue</a>
      </section>
    );
  }

  if (!fieldCanisterId) {
    return (
      <section aria-labelledby="field-protocol-heading">
        <p className="eyebrow">Field Operations · ICP protocol</p>
        <h2 id="field-protocol-heading">Field canister not configured</h2>
        <p className="lead">
          Set <code>VITE_KOKONUT_FIELD_CANISTER_ID</code> to the deployed field
          canister id.
        </p>
      </section>
    );
  }

  return (
    <section aria-labelledby="field-protocol-heading">
      <p className="eyebrow">Field Operations · ICP protocol</p>
      <h2 id="field-protocol-heading">Devices, consent, and offline sync</h2>
      <p className="lead">
        Register an independently approved device, grant participant consent,
        and sync deterministic capture metadata. This queue stores IDs,
        sequences, and digests only; private payloads stay in the encrypted
        field queue. Core observation creation/submission remains a separate
        client step using the same observation id.
      </p>
      <p>
        <a className="secondary-action" href="/field/capture">
          Open the encrypted field queue
        </a>
      </p>
      <FieldRoleSummary canManage={canManage} />
      {error && <p role="alert">{error}</p>}
      {notice && <p role="status">{notice}</p>}
      {loading && <p role="status">Loading field records…</p>}
      {pending && <p role="status">Recording {pending}…</p>}

      <div className="farm-activity-form-grid">
        <div className="farm-activity-field">
          <label htmlFor="field-organization">Organization</label>
          <select id="field-organization" value={organizationId} onChange={(event) => setOrganizationId(event.target.value)}>
            {organizations.map((organization) => (
              <option key={organization.id} value={organization.id}>
                {organization.name} · {organization.id}
              </option>
            ))}
          </select>
        </div>
        <div className="farm-activity-field">
          <label htmlFor="field-location">Location</label>
          <select id="field-location" value={locationId} onChange={(event) => setLocationId(event.target.value)}>
            {locations.map((location) => (
              <option key={location.id} value={location.id}>
                {location.name} · {location.id}
              </option>
            ))}
          </select>
        </div>
      </div>

      <section aria-labelledby="device-heading">
        <h3 id="device-heading">Devices</h3>
        <form onSubmit={(event) => void handleRegisterDevice(event)}>
          <div className="farm-activity-form-grid">
            <div className="farm-activity-field">
              <label htmlFor="device-id">Device id</label>
              <input id="device-id" name="deviceId" required maxLength={120} />
            </div>
            <div className="farm-activity-field">
              <label htmlFor="device-public-key">Public key or label</label>
              <input id="device-public-key" name="publicKey" required maxLength={120} />
            </div>
          </div>
          <div className="farm-activity-form-actions">
            <button type="submit" className="primary-action" disabled={pending !== ""}>
              Request device
            </button>
          </div>
        </form>
        {devices.length === 0 ? <p>No devices for this location.</p> : (
          <div className="farm-activity-list">
            {devices.map((device) => (
              <DeviceCardView
                key={device.device_id}
                device={device}
                caller={caller}
                canManage={canManage}
                pending={pending !== ""}
                onApprove={() => void handleDeviceDecision(device, "approve")}
                onRevoke={() => void handleDeviceDecision(device, "revoke")}
              />
            ))}
          </div>
        )}
      </section>

      <section aria-labelledby="consent-heading">
        <h3 id="consent-heading">Participant consent</h3>
        <form onSubmit={(event) => void handleCreateConsent(event)}>
          <div className="farm-activity-form-grid">
            <div className="farm-activity-field">
              <label htmlFor="consent-id">Consent id</label>
              <input id="consent-id" name="consentId" required maxLength={120} />
            </div>
            <div className="farm-activity-field">
              <label htmlFor="consent-participant">Participant</label>
              <input id="consent-participant" value={caller} readOnly />
            </div>
            <div className="farm-activity-field">
              <label htmlFor="consent-purpose">Purpose</label>
              <input id="consent-purpose" name="purpose" required maxLength={1024} />
            </div>
            <div className="farm-activity-field">
              <label htmlFor="consent-scope">Scope</label>
              <input id="consent-scope" name="scope" required maxLength={120} />
            </div>
            <div className="farm-activity-field">
              <label htmlFor="consent-expiry">Expiry (optional)</label>
              <input id="consent-expiry" name="expiresAt" type="datetime-local" />
            </div>
          </div>
          <div className="farm-activity-form-actions">
            <button type="submit" className="primary-action" disabled={pending !== ""}>
              Grant my consent
            </button>
          </div>
        </form>
        {consents.length === 0 ? <p>No consent records for this participant and location.</p> : (
          <div className="farm-activity-list">
            {consents.map((record) => (
              <ConsentCardView
                key={record.consent.consent_id}
                record={record}
                caller={caller}
                pending={pending !== ""}
                onRevoke={() => void handleRevokeConsent(record)}
              />
            ))}
          </div>
        )}
      </section>

      <section aria-labelledby="sync-heading">
        <h3 id="sync-heading">Offline capture queue</h3>
        <div className="farm-activity-form-grid">
          <div className="farm-activity-field">
            <label htmlFor="sync-device">Active device</label>
            <select id="sync-device" value={deviceId} onChange={(event) => setDeviceId(event.target.value)}>
              {activeDevices.map((device) => (
                <option key={device.device_id} value={device.device_id}>
                  {device.device_id}
                </option>
              ))}
            </select>
          </div>
        </div>
        {activeDevices.length === 0 && (
          <p>An active, independently approved device is required before sync.</p>
        )}
        <form onSubmit={handleAddCapture}>
          <div className="farm-activity-form-grid">
            <div className="farm-activity-field">
              <label htmlFor="capture-id">Capture id</label>
              <input id="capture-id" name="captureId" required maxLength={120} />
            </div>
            <div className="farm-activity-field">
              <label htmlFor="capture-consent">Consent</label>
              <select id="capture-consent" name="consentId" required>
                {grantedConsents.map((record) => (
                  <option key={record.consent.consent_id} value={record.consent.consent_id}>
                    {record.consent.consent_id} · expires {timestamp(record.consent.expires_at_ns)}
                  </option>
                ))}
              </select>
            </div>
            <div className="farm-activity-field">
              <label htmlFor="capture-observation">Core observation id</label>
              <input id="capture-observation" name="observationId" required maxLength={120} />
            </div>
            <div className="farm-activity-field">
              <label htmlFor="capture-sequence">Sequence</label>
              <input
                key={`sequence-${nextSequence(serverReceipts)}-${queue.drafts.length}`}
                id="capture-sequence"
                name="sequence"
                type="number"
                min="1"
                required
                defaultValue={nextSequence(serverReceipts).toString()}
              />
            </div>
            <div className="farm-activity-field">
              <label htmlFor="capture-time">Captured at</label>
              <input id="capture-time" name="capturedAt" type="datetime-local" step="1" required />
            </div>
            <div className="farm-activity-field">
              <label htmlFor="capture-schema">Schema version</label>
              <input id="capture-schema" name="schemaVersion" type="number" min="1" defaultValue="1" required />
            </div>
            <div className="farm-activity-field">
              <label htmlFor="capture-source-version">Source version</label>
              <input id="capture-source-version" name="sourceVersion" type="number" min="1" defaultValue="1" required />
            </div>
            <div className="farm-activity-field farm-activity-field-wide">
              <label htmlFor="capture-payload">Payload text for local digest only</label>
              <textarea id="capture-payload" value={payloadText} onChange={(event) => setPayloadText(event.target.value)} />
            </div>
            <div className="farm-activity-field farm-activity-field-wide">
              <label htmlFor="capture-payload-digest">Payload digest (64 hex)</label>
              <input id="capture-payload-digest" name="payloadDigest" value={payloadDigestValue} onChange={(event) => setPayloadDigestValue(event.target.value)} required pattern="[0-9a-fA-F]{64}" />
            </div>
          </div>
          <div className="farm-activity-form-actions">
            <button
              type="button"
              className="secondary-action"
              onClick={() => {
                void payloadDigest(payloadText).then(setPayloadDigestValue);
              }}
            >
              Hash payload locally
            </button>
            <button
              type="submit"
              className="primary-action"
              disabled={!deviceId || grantedConsents.length === 0 || pending !== ""}
            >
              Add capture to queue
            </button>
          </div>
        </form>
        <h4>Local queue ({queue.drafts.length})</h4>
        {queue.pending && (
          <p className="migration-note" role="status">
            A batch is pending with idempotency key <code>{queue.pending.idempotencyKey}</code>.
            Retry sends the identical batch; new drafts wait for the next batch.
          </p>
        )}
        {queue.drafts.length === 0 ? <p>No captures waiting locally.</p> : (
          <ul>
            {queue.drafts.map((capture) => (
              <li key={capture.capture_id}>
                <code>{capture.capture_id}</code> · sequence {String(capture.sequence)} · observation <code>{capture.observation_id}</code>{" "}
                <button type="button" className="secondary-action" onClick={() => removeDraft(capture.capture_id)}>
                  Remove
                </button>
              </li>
            ))}
          </ul>
        )}
        <div className="farm-activity-form-actions">
          <button type="button" className="primary-action" onClick={() => void handleSync()} disabled={pending !== "" || !deviceId}>
            {queue.pending ? "Retry pending batch" : "Sync queued captures"}
          </button>
        </div>

        <h4>Latest local receipts</h4>
        {queue.receipts.length === 0 ? <p>No local sync receipts yet.</p> : (
          <div className="farm-activity-list">
            {queue.receipts.map((receipt) => (
              <SyncReceiptCardView key={`${receipt.receipt_id}:${receipt.status}`} receipt={receipt} />
            ))}
          </div>
        )}
        <h4>Server receipts ({serverReceipts.length})</h4>
        {serverReceipts.length === 0 ? <p>No server receipts for this device.</p> : (
          <div className="farm-activity-list">
            {serverReceipts.map((receipt) => (
              <SyncReceiptCardView key={receipt.receipt_id} receipt={receipt} />
            ))}
          </div>
        )}
        <h4>Accepted field captures ({serverCaptures.length})</h4>
        {serverCaptures.length === 0 ? <p>No accepted captures for this device.</p> : (
          <ul>
            {serverCaptures.map((capture) => (
              <li key={capture.capture_id}>
                <code>{capture.capture_id}</code> · sequence {String(capture.sequence)} · consent <code>{capture.consent_id}</code> · digest <code>{capture.payload_digest}</code>
              </li>
            ))}
          </ul>
        )}
      </section>
    </section>
  );
}
