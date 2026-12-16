import { useEffect, useMemo, useRef, useState, type FormEvent } from "react";
import { Actor } from "@icp-sdk/core/agent";

import {
  AdapterDeliveryState,
  createKokonutProviderActor,
  HttpMethod,
  HumanDisposition,
  ProviderKind,
  ProviderOperation,
  ProviderRetryDecision,
  type KokonutProviderActor,
  type Location,
  type Membership,
  type Organization,
  type OutboxEvent,
  type ProviderConfig,
  type ProviderConfigInput,
  type ProviderConfigRecord,
  type ProviderDispositionInput,
  type ProviderRequestInput,
  type ProviderRequestRecord,
  type WorkflowAdapterDispatch,
} from "@kokonut/icp-client";

import { configurationFromEnvironment } from "../auth/SignInPanel";
import { useIcpSessionContext } from "../auth/IcpSessionProvider";
import { getMyMembership, isOwner } from "./organizationAdminData";
import { listLocations, listOrganizations } from "./locationSetupData";
import {
  claimWorkflowOutbox,
  discardWorkflowOutboxEvent,
  dispatchWorkflowOutboxOnce,
  isDigest,
  listProviderConfigs,
  listProviderRequests,
  listWorkflowOutbox,
  markWorkflowOutboxDelivered,
  markWorkflowOutboxFailed,
  markWorkflowOutboxPoisoned,
  markWorkflowOutboxRequiresHuman,
  outboxLease,
  outboxStatusKey,
  parseHeaderNames,
  parseLeaseDurationSeconds,
  providerIdempotencyKey,
  reclaimWorkflowOutboxLease,
  recordProviderDisposition,
  replayWorkflowOutboxEvent,
  saveProviderConfig,
  submitProviderRequest,
  type ProviderAttempt,
} from "./providerOutboxData";

export type OutboxAction =
  | "delivered"
  | "failed"
  | "poisoned"
  | "requires_human"
  | "reclaim"
  | "discard"
  | "replay";

function errorMessage(error: unknown): string {
  if (error instanceof Error) return error.message;
  return "The request could not be completed.";
}

function timestamp(value: bigint | undefined): string {
  if (value === undefined) return "not recorded";
  const milliseconds = Number(value / 1_000_000n);
  if (!Number.isFinite(milliseconds) || milliseconds <= 0) return "not recorded";
  return new Date(milliseconds).toISOString();
}

function label(value: string | object): string {
  return typeof value === "string" ? value : Object.keys(value)[0] ?? "Unknown";
}

function optional(value: [] | [string] | string | undefined): string {
  if (value === undefined) return "none";
  if (typeof value === "string") return value === "" ? "none" : value;
  return value.length === 0 ? "none" : value[0]!;
}

function positiveInteger(value: FormDataEntryValue | null, labelText: string): number {
  const parsed = Number(String(value ?? "").trim());
  if (!Number.isFinite(parsed) || !Number.isInteger(parsed) || parsed < 1) {
    throw new Error(`${labelText} must be a positive whole number.`);
  }
  return parsed;
}

function optionalLimit(value: FormDataEntryValue | null): number | null {
  const raw = String(value ?? "").trim();
  if (raw === "") return null;
  return positiveInteger(raw, "Limit");
}

export function ProviderOutboxRoleSummary({
  canManage,
  canReview,
}: {
  canManage: boolean;
  canReview: boolean;
}) {
  return (
    <p className="migration-note" role="note">
      {canManage
        ? "Owner access: register/update provider configs, submit deterministic sandbox requests, and claim/transition/reconcile core workflow outbox events."
        : canReview
          ? "Member access: read provider/outbox records and record independent human dispositions. Config, request-submission, and outbox management controls are hidden."
          : "Read-only access: no provider config, request, disposition, or outbox reconciliation action is available for this principal."}
      {" "}The provider canister re-checks core delegation and requires an
      independent reviewer for human disposition.
    </p>
  );
}

export function ProviderBoundaryNote() {
  return (
    <p className="migration-note" role="note">
      Deterministic sandbox only: no network, arbitrary URL, live provider,
      credential value, chain call, or external effect. Provider records are
      client-mediated and never mutate core outbox state by implied authority.
      Publication, delivery, and reconciliation are explicit human-visible
      actions with audit and idempotency.
    </p>
  );
}

export function ProviderConfigCardView({
  record,
}: {
  record: ProviderConfigRecord;
}) {
  const config = record.config;
  return (
    <article className="farm-activity-card">
      <header>
        <div>
          <h4>{config.provider_id}</h4>
          <p>location <code>{record.location_id}</code></p>
        </div>
        <strong>{config.enabled ? "Enabled" : "Disabled"}</strong>
      </header>
      <dl>
        <div><dt>Kind</dt><dd>{label(config.kind)}</dd></div>
        <div><dt>Endpoint reference</dt><dd><code>{config.endpoint_ref}</code></dd></div>
        <div><dt>Credential reference</dt><dd><code>{optional(config.credential_ref)}</code> (reference only; never a secret value)</dd></div>
        <div><dt>Max payload bytes</dt><dd>{String(config.max_payload_bytes)}</dd></div>
        <div><dt>Timeout seconds</dt><dd>{String(config.timeout_seconds)}</dd></div>
        <div><dt>Source record + version</dt><dd><code>{config.source_record}</code> v{String(config.source_version)}</dd></div>
        <div><dt>Created by</dt><dd><code>{record.created_by}</code> · {timestamp(record.created_at_ns)}</dd></div>
        <div><dt>Updated by</dt><dd><code>{record.updated_by}</code> · {timestamp(record.updated_at_ns)}</dd></div>
      </dl>
    </article>
  );
}

export function ProviderRequestCardView({
  record,
}: {
  record: ProviderRequestRecord;
}) {
  const request = record.request;
  const spec = record.request_spec;
  const sandbox = record.response;
  const response = sandbox.provider_response;
  return (
    <article className="farm-activity-card">
      <header>
        <div>
          <h4>{request.idempotency_key}</h4>
          <p>provider <code>{request.provider_id}</code> · {label(request.operation)}</p>
        </div>
        <strong>{label(response.state)}</strong>
      </header>
      <dl>
        <div><dt>Tenant scope</dt><dd><code>{request.tenant_scope}</code></dd></div>
        <div><dt>Source record + version</dt><dd><code>{request.source_record}</code> v{String(request.source_version)}</dd></div>
        <div><dt>Payload digest + bytes</dt><dd><code>{request.payload_digest}</code> · {String(request.payload_bytes)} bytes</dd></div>
        <div><dt>Credential reference</dt><dd><code>{optional(request.credential_ref)}</code></dd></div>
        <div><dt>Request spec</dt><dd>{label(spec.method)} <code>{spec.path}</code> · headers {spec.header_names.length === 0 ? "none" : spec.header_names.join(", ")}</dd></div>
        <div><dt>Body digest</dt><dd><code>{spec.body_digest}</code></dd></div>
        <div><dt>Sandbox HTTP status</dt><dd>{String(sandbox.http_status)} · body <code>{sandbox.body_digest}</code></dd></div>
        <div><dt>External reference</dt><dd><code>{response.external_reference ?? "none"}</code></dd></div>
        <div><dt>Confirmation digest</dt><dd><code>{response.confirmation_digest ?? "none"}</code></dd></div>
        <div><dt>Failure reason</dt><dd>{response.failure_reason ?? "none"}</dd></div>
        <div><dt>Reconciliation result</dt><dd>{label(response.reconciliation_result)}</dd></div>
        <div><dt>Human disposition</dt><dd>{label(response.human_disposition)}</dd></div>
        <div><dt>Retry decision</dt><dd>{label(record.retry_decision)}</dd></div>
        <div><dt>Recorded by</dt><dd><code>{record.recorded_by}</code> · {timestamp(record.recorded_at_ns)}</dd></div>
      </dl>
      {record.human_review ? (
        <section aria-label="Recorded human review">
          <h5>Recorded human review</h5>
          <dl>
            <div><dt>Disposition</dt><dd>{label(record.human_review.disposition)}</dd></div>
            <div><dt>Reason</dt><dd>{record.human_review.reason}</dd></div>
            <div><dt>Reviewed by</dt><dd><code>{record.human_review.reviewed_by}</code> · {timestamp(record.human_review.reviewed_at_ns)}</dd></div>
          </dl>
        </section>
      ) : null}
    </article>
  );
}

export function ProviderDispositionAction({
  record,
  caller,
  pending,
  onSubmit,
}: {
  record: ProviderRequestRecord;
  caller: string;
  pending: boolean;
  onSubmit: (disposition: HumanDisposition, reason: string) => void;
}) {
  const [disposition, setDisposition] = useState<HumanDisposition>(HumanDisposition.Rejected);
  const [reason, setReason] = useState("");
  if (record.response.provider_response.human_disposition === HumanDisposition.NotRequired) {
    return (
      <p className="migration-note" role="note">
        This deterministic outcome requires no human disposition.
      </p>
    );
  }
  if (record.human_review) return null;
  if (record.recorded_by === caller) {
    return (
      <p className="migration-note" role="note">
        Human disposition requires an independent reviewer; the requester
        cannot disposition their own provider request.
      </p>
    );
  }
  const options = [
    ...(record.retry_decision === ProviderRetryDecision.Retry
      ? [HumanDisposition.ApprovedReplay]
      : []),
    HumanDisposition.Rejected,
    HumanDisposition.Discarded,
    HumanDisposition.HumanIntervention,
  ];
  return (
    <form
      onSubmit={(event) => {
        event.preventDefault();
        onSubmit(disposition, reason);
      }}
    >
      <div className="farm-activity-form-grid">
        <div className="farm-activity-field">
          <label htmlFor={`disposition-${record.request.provider_id}-${record.request.idempotency_key}`}>
            Independent disposition
          </label>
          <select
            id={`disposition-${record.request.provider_id}-${record.request.idempotency_key}`}
            value={disposition}
            onChange={(event) => setDisposition(event.target.value as HumanDisposition)}
          >
            {options.map((option) => (
              <option key={option} value={option}>{option}</option>
            ))}
          </select>
        </div>
        <div className="farm-activity-field farm-activity-field-wide">
          <label htmlFor={`disposition-reason-${record.request.provider_id}-${record.request.idempotency_key}`}>
            Disposition reason
          </label>
          <input
            id={`disposition-reason-${record.request.provider_id}-${record.request.idempotency_key}`}
            value={reason}
            onChange={(event) => setReason(event.target.value)}
            required
            maxLength={4096}
          />
        </div>
      </div>
      <button type="submit" className="primary-action" disabled={pending || reason.trim() === ""}>
        Record independent disposition
      </button>
    </form>
  );
}

export function OutboxEventCardView({
  event,
  canManage,
  pending,
  onAction,
}: {
  event: OutboxEvent;
  canManage: boolean;
  pending: boolean;
  onAction: (action: OutboxAction, event: OutboxEvent) => void;
}) {
  const status = outboxStatusKey(event);
  const lease = outboxLease(event);
  return (
    <article className="farm-activity-card">
      <header>
        <div>
          <h4>{event.event_id}</h4>
          <p>tenant <code>{event.tenant_scope}</code></p>
        </div>
        <strong>{status}</strong>
      </header>
      <dl>
        <div><dt>Business idempotency key</dt><dd><code>{event.idempotency_key}</code></dd></div>
        <div><dt>Payload digest</dt><dd><code>{event.payload_digest}</code></dd></div>
        <div><dt>Originating workflow</dt><dd><code>{optional(event.originating_workflow)}</code></dd></div>
        <div><dt>Attempts</dt><dd>{String(event.attempts)} / {String(event.retry_policy.max_attempts)}</dd></div>
        <div><dt>Due</dt><dd>{timestamp(event.due_at_ns)}</dd></div>
        <div><dt>Lease owner + expiry</dt><dd><code>{lease?.owner ?? "none"}</code> · {timestamp(lease?.expires_at_ns)}</dd></div>
        <div><dt>Poisoned</dt><dd>{event.poisoned ? "yes" : "no"}</dd></div>
        <div><dt>Terminal reason</dt><dd>{optional(event.terminal_reason)}</dd></div>
        <div><dt>Last error</dt><dd>{optional(event.last_error)}</dd></div>
        <div><dt>Updated</dt><dd>{timestamp(event.updated_at_ns)}</dd></div>
      </dl>
      {canManage && status === "Leased" && lease ? (
        <div className="farm-activity-form-actions">
          <button type="button" className="primary-action" disabled={pending} onClick={() => onAction("delivered", event)}>
            Mark delivered
          </button>
          <button type="button" className="secondary-action" disabled={pending} onClick={() => onAction("failed", event)}>
            Mark failed
          </button>
          <button type="button" className="secondary-action" disabled={pending} onClick={() => onAction("poisoned", event)}>
            Mark poisoned
          </button>
          <button type="button" className="secondary-action" disabled={pending} onClick={() => onAction("requires_human", event)}>
            Mark requires human
          </button>
          <button type="button" className="secondary-action" disabled={pending} onClick={() => onAction("reclaim", event)}>
            Reclaim expired lease
          </button>
        </div>
      ) : null}
      {canManage && status === "DeadLettered" ? (
        <div className="farm-activity-form-actions">
          <button type="button" className="secondary-action" disabled={pending} onClick={() => onAction("discard", event)}>
            Discard dead letter
          </button>
          <button type="button" className="primary-action" disabled={pending} onClick={() => onAction("replay", event)}>
            Replay event
          </button>
        </div>
      ) : null}
      {canManage && status === "Discarded" ? (
        <div className="farm-activity-form-actions">
          <button type="button" className="primary-action" disabled={pending} onClick={() => onAction("replay", event)}>
            Replay event
          </button>
        </div>
      ) : null}
      {canManage && status === "Leased" && !lease ? (
        <p className="migration-note" role="note">
          Leased event has no recorded lease; no lease-bound transition is offered.
        </p>
      ) : null}
      {canManage && !["Leased", "DeadLettered", "Discarded"].includes(status) ? (
        <p className="migration-note" role="note">
          No direct per-event transition is offered for {status}; use claim or
          deterministic dispatch for eligible events.
        </p>
      ) : null}
    </article>
  );
}

export function WorkflowDispatchCardView({
  dispatch,
}: {
  dispatch: WorkflowAdapterDispatch;
}) {
  const adapter = dispatch.adapter_record;
  return (
    <article className="farm-activity-card">
      <header>
        <div>
          <h4>Deterministic dispatch · {dispatch.event_id}</h4>
          <p>adapter {label(adapter.adapter_kind)} · {label(adapter.requested_action)}</p>
        </div>
        <strong>{label(adapter.delivery_state)}</strong>
      </header>
      <dl>
        <div><dt>Reconciliation result</dt><dd>{label(adapter.reconciliation_result)}</dd></div>
        <div><dt>Human disposition</dt><dd>{label(adapter.human_disposition)}</dd></div>
        <div><dt>Source record + version</dt><dd><code>{adapter.source_record}</code> v{String(adapter.source_version)}</dd></div>
        <div><dt>Payload digest</dt><dd><code>{adapter.payload_digest}</code></dd></div>
        <div><dt>External reference</dt><dd><code>{optional(adapter.external_reference)}</code> (local deterministic adapter only)</dd></div>
        <div><dt>Confirmation digest</dt><dd><code>{optional(adapter.confirmation_digest)}</code></dd></div>
        <div><dt>Failure reason</dt><dd>{optional(adapter.failure_reason)}</dd></div>
        <div><dt>Outbox status after dispatch</dt><dd>{outboxStatusKey(dispatch.outbox_event)}</dd></div>
      </dl>
    </article>
  );
}

export function ProviderOutboxPage() {
  const { actor: coreActor, state: sessionState } = useIcpSessionContext();
  const signedIn = sessionState.status === "signed-in";
  const caller = sessionState.status === "signed-in" ? sessionState.principal : "";
  const providerCanisterId = (
    configurationFromEnvironment().providerCanisterId ?? ""
  ).trim();
  const providerActor: KokonutProviderActor | null = useMemo(() => {
    if (!coreActor || providerCanisterId === "") return null;
    const agent = Actor.agentOf(coreActor);
    if (!agent) return null;
    return createKokonutProviderActor(providerCanisterId, { agent });
  }, [coreActor, providerCanisterId]);

  const [organizations, setOrganizations] = useState<Organization[]>([]);
  const [locations, setLocations] = useState<Location[]>([]);
  const [organizationId, setOrganizationId] = useState("");
  const [locationId, setLocationId] = useState("");
  const [membership, setMembership] = useState<Membership | null>(null);
  const [configs, setConfigs] = useState<ProviderConfigRecord[]>([]);
  const [selectedProviderId, setSelectedProviderId] = useState("");
  const [requests, setRequests] = useState<ProviderRequestRecord[]>([]);
  const [outbox, setOutbox] = useState<OutboxEvent[]>([]);
  const [dispatch, setDispatch] = useState<WorkflowAdapterDispatch | null>(null);
  const [loading, setLoading] = useState(false);
  const [pending, setPending] = useState("");
  const [error, setError] = useState("");
  const [notice, setNotice] = useState("");
  const [outboxReason, setOutboxReason] = useState("");
  const attempts = useRef(new Map<string, ProviderAttempt>());
  const requestVersion = useRef(0);

  const selectedOrganization = organizations.find(
    (organization) => organization.id === organizationId,
  );
  const canManage =
    signedIn &&
    ((selectedOrganization?.owner.toText() === caller) ||
      (membership !== null && isOwner(membership.role)));
  const canReview = signedIn && (canManage || membership !== null);

  async function run(
    tag: string,
    namespace: "provider" | "workflow",
    action: string,
    scope: string,
    payload: unknown,
    operation: (idempotencyKey: string) => Promise<void>,
  ) {
    const attemptKey = `${action}:${scope}`;
    const attempt = providerIdempotencyKey(
      attempts.current.get(attemptKey) ?? null,
      namespace,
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

  async function refresh(providerOverride?: string) {
    const request = ++requestVersion.current;
    if (!coreActor || !signedIn || organizationId === "" || locationId === "") {
      setMembership(null);
      setConfigs([]);
      setRequests([]);
      setOutbox([]);
      return;
    }
    setLoading(true);
    setError("");
    try {
      const [loadedMembership, loadedOutbox, loadedConfigs] = await Promise.all([
        getMyMembership(coreActor, organizationId).catch(() => null),
        listWorkflowOutbox(coreActor, organizationId),
        providerActor
          ? listProviderConfigs(providerActor, organizationId, locationId)
          : Promise.resolve([] as ProviderConfigRecord[]),
      ]);
      const requested = providerOverride ?? selectedProviderId;
      const nextProvider =
        loadedConfigs.some((record) => record.config.provider_id === requested)
          ? requested
          : loadedConfigs[0]?.config.provider_id ?? "";
      const loadedRequests =
        providerActor && nextProvider !== ""
          ? await listProviderRequests(
              providerActor,
              organizationId,
              locationId,
              nextProvider,
            )
          : [];
      if (request !== requestVersion.current) return;
      setMembership(loadedMembership);
      setConfigs(loadedConfigs);
      setSelectedProviderId(nextProvider);
      setRequests(loadedRequests);
      setOutbox(loadedOutbox);
    } catch (caught) {
      if (request !== requestVersion.current) return;
      setError(errorMessage(caught));
      setConfigs([]);
      setRequests([]);
      setOutbox([]);
    } finally {
      if (request === requestVersion.current) setLoading(false);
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
    if (!coreActor || !signedIn || organizationId === "") {
      setLocations([]);
      setLocationId("");
      setMembership(null);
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
      .catch(() => {
        if (active) setLocations([]);
      });
    return () => {
      active = false;
    };
  }, [coreActor, signedIn, organizationId]);

  useEffect(() => {
    void refresh();
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [coreActor, providerActor, signedIn, organizationId, locationId]);

  async function handleConfigSubmit(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    if (!providerActor || organizationId === "" || locationId === "") return;
    const form = event.currentTarget;
    const values = new FormData(form);
    const mode = String(values.get("mode") ?? "register") === "update" ? "update" : "register";
    let maxPayloadBytes: number;
    let timeoutSeconds: number;
    let sourceVersion: number;
    try {
      maxPayloadBytes = positiveInteger(values.get("maxPayloadBytes"), "Max payload bytes");
      timeoutSeconds = positiveInteger(values.get("timeoutSeconds"), "Timeout seconds");
      sourceVersion = positiveInteger(values.get("sourceVersion"), "Source version");
    } catch (caught) {
      setError(errorMessage(caught));
      return;
    }
    const credentialRef = String(values.get("credentialRef") ?? "").trim();
    const config: ProviderConfig = {
      provider_id: String(values.get("providerId") ?? "").trim(),
      kind: String(values.get("kind") ?? ProviderKind.WebhookAlert) as ProviderKind,
      enabled: values.get("enabled") === "on",
      endpoint_ref: String(values.get("endpointRef") ?? "").trim(),
      credential_ref: credentialRef === "" ? undefined : credentialRef,
      max_payload_bytes: maxPayloadBytes,
      timeout_seconds: timeoutSeconds,
      source_record: String(values.get("sourceRecord") ?? "").trim(),
      source_version: sourceVersion,
    };
    const input: ProviderConfigInput = {
      organization_id: organizationId,
      location_id: locationId,
      config,
    };
    await run(
      `config-${mode}`,
      "provider",
      `config-${mode}`,
      config.provider_id,
      input,
      async (key) => {
        await saveProviderConfig(providerActor, input, mode, key);
        await refresh(config.provider_id);
        form.reset();
        setNotice(`Provider config ${mode === "register" ? "registered" : "updated"}.`);
      },
    );
  }

  async function handleRequestSubmit(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    if (!providerActor || organizationId === "" || locationId === "") return;
    const form = event.currentTarget;
    const values = new FormData(form);
    const providerId = String(values.get("providerId") ?? selectedProviderId).trim();
    const payloadDigest = String(values.get("payloadDigest") ?? "").trim().toLowerCase();
    const bodyDigest = String(values.get("bodyDigest") ?? "").trim().toLowerCase();
    if (!isDigest(payloadDigest) || !isDigest(bodyDigest)) {
      setError("Payload digests must be 64 hexadecimal characters.");
      return;
    }
    let payloadBytes: number;
    let sourceVersion: number;
    try {
      payloadBytes = positiveInteger(values.get("payloadBytes"), "Payload bytes");
      sourceVersion = positiveInteger(values.get("sourceVersion"), "Source version");
    } catch (caught) {
      setError(errorMessage(caught));
      return;
    }
    const credentialRef = String(values.get("credentialRef") ?? "").trim();
    const input: ProviderRequestInput = {
      organization_id: organizationId,
      location_id: locationId,
      request: {
        provider_id: providerId,
        operation: String(values.get("operation") ?? ProviderOperation.Deliver) as ProviderOperation,
        tenant_scope: organizationId,
        idempotency_key: String(values.get("requestIdempotencyKey") ?? "").trim(),
        source_record: String(values.get("sourceRecord") ?? "").trim(),
        source_version: sourceVersion,
        payload_digest: payloadDigest,
        payload_bytes: payloadBytes,
        credential_ref: credentialRef === "" ? undefined : credentialRef,
      },
      request_spec: {
        method: String(values.get("method") ?? HttpMethod.Post) as HttpMethod,
        path: String(values.get("path") ?? "").trim(),
        header_names: parseHeaderNames(String(values.get("headerNames") ?? "")),
        body_digest: bodyDigest,
      },
      outcome: String(values.get("outcome") ?? AdapterDeliveryState.Confirmed) as AdapterDeliveryState,
    };
    await run(
      "provider-request",
      "provider",
      "request-submit",
      `${providerId}:${input.request.idempotency_key}`,
      input,
      async (key) => {
        await submitProviderRequest(providerActor, input, key);
        await refresh(providerId);
        setNotice("Deterministic sandbox provider request recorded. No network or external effect occurred.");
      },
    );
  }

  async function handleDisposition(
    record: ProviderRequestRecord,
    disposition: HumanDisposition,
    reason: string,
  ) {
    if (!providerActor) return;
    if (reason.trim() === "") {
      setError("Enter a disposition reason.");
      return;
    }
    const input: ProviderDispositionInput = {
      organization_id: record.organization_id,
      location_id: record.location_id,
      provider_id: record.request.provider_id,
      request_idempotency_key: record.request.idempotency_key,
      disposition,
      reason: reason.trim(),
    };
    await run(
      `disposition-${record.request.provider_id}-${record.request.idempotency_key}`,
      "provider",
      "disposition",
      `${record.request.provider_id}:${record.request.idempotency_key}`,
      input,
      async (key) => {
        await recordProviderDisposition(providerActor, input, key);
        await refresh(record.request.provider_id);
        setNotice("Independent provider human disposition recorded.");
      },
    );
  }

  async function handleClaim(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    if (!coreActor || organizationId === "") return;
    const form = event.currentTarget;
    const values = new FormData(form);
    const leaseOwner = String(values.get("leaseOwner") ?? "").trim();
    const leaseToken = String(values.get("leaseToken") ?? "").trim();
    if (leaseOwner === "" || leaseToken === "") {
      setError("Enter a lease owner and lease token.");
      return;
    }
    let duration: bigint;
    let limit: number | null;
    try {
      duration = parseLeaseDurationSeconds(String(values.get("leaseDurationSeconds") ?? ""));
      limit = optionalLimit(values.get("limit"));
    } catch (caught) {
      setError(errorMessage(caught));
      return;
    }
    setPending("outbox-claim");
    setError("");
    setNotice("");
    try {
      const claimed = await claimWorkflowOutbox(
        coreActor,
        organizationId,
        leaseOwner,
        leaseToken,
        duration,
        limit,
      );
      await refresh(selectedProviderId);
      setNotice(`Claimed ${claimed.length} eligible outbox event(s).`);
    } catch (caught) {
      setError(errorMessage(caught));
    } finally {
      setPending("");
    }
  }

  async function handleDispatch(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    if (!coreActor || organizationId === "") return;
    const values = new FormData(event.currentTarget);
    const leaseOwner = String(values.get("dispatchLeaseOwner") ?? "").trim();
    const leaseToken = String(values.get("dispatchLeaseToken") ?? "").trim();
    if (leaseOwner === "" || leaseToken === "") {
      setError("Enter a dispatch lease owner and lease token.");
      return;
    }
    let duration: bigint;
    try {
      duration = parseLeaseDurationSeconds(String(values.get("dispatchLeaseSeconds") ?? ""));
    } catch (caught) {
      setError(errorMessage(caught));
      return;
    }
    setPending("outbox-dispatch");
    setError("");
    setNotice("");
    try {
      const result = await dispatchWorkflowOutboxOnce(
        coreActor,
        organizationId,
        leaseOwner,
        leaseToken,
        duration,
      );
      setDispatch(result);
      await refresh(selectedProviderId);
      setNotice(`Dispatched ${result.event_id} through the deterministic local adapter.`);
    } catch (caught) {
      setError(errorMessage(caught));
    } finally {
      setPending("");
    }
  }

  async function handleOutboxAction(action: OutboxAction, event: OutboxEvent) {
    if (!coreActor || organizationId === "") return;
    const lease = outboxLease(event);
    const leaseRequired = action === "delivered" || action === "failed" || action === "poisoned" || action === "requires_human";
    if (leaseRequired && !lease) {
      setError("This outbox action requires a recorded lease.");
      return;
    }
    const reasonRequired = action === "failed" || action === "poisoned" || action === "requires_human" || action === "discard" || action === "replay";
    const reason = outboxReason.trim();
    if (reasonRequired && reason === "") {
      setError("Enter an outbox reason or error note before this action.");
      return;
    }
    const payload = {
      organizationId,
      eventId: event.event_id,
      action,
      leaseOwner: lease?.owner ?? null,
      leaseToken: lease?.token ?? null,
      reason,
    };
    await run(
      `outbox-${action}-${event.event_id}`,
      "workflow",
      action,
      event.event_id,
      payload,
      async (key) => {
        if (action === "delivered" && lease) {
          await markWorkflowOutboxDelivered(coreActor, organizationId, event.event_id, lease.owner, lease.token, key);
        } else if (action === "failed" && lease) {
          await markWorkflowOutboxFailed(coreActor, organizationId, event.event_id, lease.owner, lease.token, reason, key);
        } else if (action === "poisoned" && lease) {
          await markWorkflowOutboxPoisoned(coreActor, organizationId, event.event_id, lease.owner, lease.token, reason, key);
        } else if (action === "requires_human" && lease) {
          await markWorkflowOutboxRequiresHuman(coreActor, organizationId, event.event_id, lease.owner, lease.token, reason, key);
        } else if (action === "reclaim") {
          await reclaimWorkflowOutboxLease(coreActor, organizationId, event.event_id, key);
        } else if (action === "discard") {
          await discardWorkflowOutboxEvent(coreActor, organizationId, event.event_id, reason, key);
        } else if (action === "replay") {
          await replayWorkflowOutboxEvent(coreActor, organizationId, event.event_id, reason, key);
        }
        await refresh(selectedProviderId);
        setNotice(`Outbox action ${action} recorded for ${event.event_id}.`);
      },
    );
  }

  if (!signedIn) {
    return (
      <section aria-labelledby="provider-outbox-heading">
        <p className="eyebrow">Operations · workflows and providers</p>
        <h2 id="provider-outbox-heading">Sign in to use provider and outbox reconciliation</h2>
        <p className="lead">
          Provider configs, sandbox receipts, independent dispositions, and
          workflow outbox records use the same Internet Identity session as the
          control plane.
        </p>
        <a className="primary-action" href="/session">Sign in to continue</a>
      </section>
    );
  }

  if (!providerCanisterId) {
    return (
      <section aria-labelledby="provider-outbox-heading">
        <p className="eyebrow">Operations · workflows and providers</p>
        <h2 id="provider-outbox-heading">Provider canister not configured</h2>
        <p className="lead">
          Set <code>VITE_KOKONUT_PROVIDER_CANISTER_ID</code> to the deployed
          provider canister id.
        </p>
      </section>
    );
  }

  const selectedConfig = configs.find(
    (record) => record.config.provider_id === selectedProviderId,
  );
  const nextRequestKey = `request-${globalThis.crypto.randomUUID()}`;

  return (
    <section aria-labelledby="provider-outbox-heading">
      <p className="eyebrow">Operations · workflows and providers</p>
      <h2 id="provider-outbox-heading">Provider configs, sandbox receipts, and workflow outbox</h2>
      <p className="lead">
        Configure allowlisted provider references, submit deterministic sandbox
        requests, record independent human dispositions, and reconcile core
        workflow outbox events. This page never calls a network provider, opens
        a URL, stores a credential value, or silently mutates core outbox state
        from provider records.
      </p>
      <ProviderBoundaryNote />
      <ProviderOutboxRoleSummary canManage={canManage} canReview={canReview} />
      {error ? <p role="alert">{error}</p> : null}
      {notice ? <p role="status">{notice}</p> : null}
      {loading ? <p role="status">Loading provider and outbox records…</p> : null}
      {pending ? <p role="status">Recording {pending}…</p> : null}

      <div className="farm-activity-form-grid">
        <div className="farm-activity-field">
          <label htmlFor="provider-organization">Organization</label>
          <select id="provider-organization" value={organizationId} onChange={(event) => setOrganizationId(event.target.value)}>
            {organizations.map((organization) => (
              <option key={organization.id} value={organization.id}>
                {organization.name} · {organization.id}
              </option>
            ))}
          </select>
        </div>
        <div className="farm-activity-field">
          <label htmlFor="provider-location">Location</label>
          <select id="provider-location" value={locationId} onChange={(event) => setLocationId(event.target.value)}>
            {locations.map((location) => (
              <option key={location.id} value={location.id}>
                {location.name} · {location.id}
              </option>
            ))}
          </select>
        </div>
      </div>

      <section aria-labelledby="provider-configs-heading">
        <h3 id="provider-configs-heading">Provider configs</h3>
        {configs.length === 0 ? <p>No provider configs exist for this location.</p> : (
          <div className="farm-activity-list">
            {configs.map((record) => (
              <ProviderConfigCardView key={record.config.provider_id} record={record} />
            ))}
          </div>
        )}
        {canManage ? (
          <form onSubmit={(event) => void handleConfigSubmit(event)}>
            <h4>{selectedConfig ? "Update provider config" : "Register provider config"}</h4>
            <div className="farm-activity-form-grid">
              <div className="farm-activity-field">
                <label htmlFor="provider-config-mode">Operation</label>
                <select id="provider-config-mode" name="mode" defaultValue="register">
                  <option value="register">Register new config</option>
                  <option value="update">Update existing config</option>
                </select>
              </div>
              <div className="farm-activity-field">
                <label htmlFor="provider-config-id">Provider id</label>
                <input id="provider-config-id" name="providerId" required maxLength={120} defaultValue={selectedProviderId} />
              </div>
              <div className="farm-activity-field">
                <label htmlFor="provider-config-kind">Kind</label>
                <select id="provider-config-kind" name="kind" defaultValue={ProviderKind.WebhookAlert}>
                  {Object.values(ProviderKind).map((kind) => (
                    <option key={kind} value={kind}>{kind}</option>
                  ))}
                </select>
              </div>
              <label className="farm-activity-field">
                <input type="checkbox" name="enabled" defaultChecked /> Enabled
              </label>
              <div className="farm-activity-field">
                <label htmlFor="provider-config-endpoint">Endpoint reference (not a URL fetched by this page)</label>
                <input id="provider-config-endpoint" name="endpointRef" required maxLength={120} />
              </div>
              <div className="farm-activity-field">
                <label htmlFor="provider-config-credential">Credential reference (optional, never a value)</label>
                <input id="provider-config-credential" name="credentialRef" maxLength={120} />
              </div>
              <div className="farm-activity-field">
                <label htmlFor="provider-config-max">Max payload bytes (1–65536)</label>
                <input id="provider-config-max" name="maxPayloadBytes" type="number" min="1" max="65536" required defaultValue="4096" />
              </div>
              <div className="farm-activity-field">
                <label htmlFor="provider-config-timeout">Timeout seconds (1–300)</label>
                <input id="provider-config-timeout" name="timeoutSeconds" type="number" min="1" max="300" required defaultValue="30" />
              </div>
              <div className="farm-activity-field">
                <label htmlFor="provider-config-source">Source record</label>
                <input id="provider-config-source" name="sourceRecord" required maxLength={120} />
              </div>
              <div className="farm-activity-field">
                <label htmlFor="provider-config-version">Source version</label>
                <input id="provider-config-version" name="sourceVersion" type="number" min="1" required defaultValue="1" />
              </div>
            </div>
            <div className="farm-activity-form-actions">
              <button type="submit" className="primary-action" disabled={pending !== ""}>
                Save provider config
              </button>
            </div>
          </form>
        ) : null}
      </section>

      <section aria-labelledby="provider-requests-heading">
        <h3 id="provider-requests-heading">Provider requests and sandbox receipts</h3>
        <label htmlFor="provider-select">Provider</label>
        <select
          id="provider-select"
          value={selectedProviderId}
          onChange={(event) => {
            const providerId = event.target.value;
            setSelectedProviderId(providerId);
            if (providerActor && organizationId !== "" && locationId !== "") {
              void listProviderRequests(providerActor, organizationId, locationId, providerId)
                .then((loaded) => setRequests(loaded))
                .catch((caught: unknown) => setError(errorMessage(caught)));
            }
          }}
        >
          {configs.length === 0 ? <option value="">No provider configs</option> : configs.map((record) => (
            <option key={record.config.provider_id} value={record.config.provider_id}>
              {record.config.provider_id}
            </option>
          ))}
        </select>
        {requests.length === 0 ? <p>No provider requests recorded for this provider.</p> : (
          <div className="farm-activity-list">
            {requests.map((record) => (
              <div key={`${record.request.provider_id}:${record.request.idempotency_key}`}>
                <ProviderRequestCardView record={record} />
                {canReview ? (
                  <ProviderDispositionAction
                    record={record}
                    caller={caller}
                    pending={pending !== ""}
                    onSubmit={(disposition, reason) => void handleDisposition(record, disposition, reason)}
                  />
                ) : null}
              </div>
            ))}
          </div>
        )}
        {canManage ? (
          <form onSubmit={(event) => void handleRequestSubmit(event)}>
            <h4>Submit deterministic sandbox request</h4>
            <div className="farm-activity-form-grid">
              <div className="farm-activity-field">
                <label htmlFor="provider-request-provider">Provider</label>
                <select id="provider-request-provider" name="providerId" defaultValue={selectedProviderId || undefined} required>
                  {configs.length === 0 ? <option value="">No provider configs</option> : configs.map((record) => (
                    <option key={record.config.provider_id} value={record.config.provider_id}>{record.config.provider_id}</option>
                  ))}
                </select>
              </div>
              <div className="farm-activity-field">
                <label htmlFor="provider-request-operation">Operation</label>
                <select id="provider-request-operation" name="operation" defaultValue={ProviderOperation.Deliver}>
                  {Object.values(ProviderOperation).map((operation) => (
                    <option key={operation} value={operation}>{operation}</option>
                  ))}
                </select>
              </div>
              <div className="farm-activity-field">
                <label htmlFor="provider-request-key">Request idempotency key</label>
                <input id="provider-request-key" name="requestIdempotencyKey" required maxLength={120} defaultValue={nextRequestKey} />
              </div>
              <div className="farm-activity-field">
                <label htmlFor="provider-request-source">Source record</label>
                <input id="provider-request-source" name="sourceRecord" required maxLength={120} />
              </div>
              <div className="farm-activity-field">
                <label htmlFor="provider-request-version">Source version</label>
                <input id="provider-request-version" name="sourceVersion" type="number" min="1" required defaultValue="1" />
              </div>
              <div className="farm-activity-field">
                <label htmlFor="provider-request-payload-digest">Payload digest (64 hex)</label>
                <input id="provider-request-payload-digest" name="payloadDigest" required pattern="[0-9a-fA-F]{64}" />
              </div>
              <div className="farm-activity-field">
                <label htmlFor="provider-request-payload-bytes">Payload bytes</label>
                <input id="provider-request-payload-bytes" name="payloadBytes" type="number" min="1" required />
              </div>
              <div className="farm-activity-field">
                <label htmlFor="provider-request-credential">Credential reference (optional; must match config)</label>
                <input id="provider-request-credential" name="credentialRef" maxLength={120} />
              </div>
              <div className="farm-activity-field">
                <label htmlFor="provider-request-method">Method</label>
                <select id="provider-request-method" name="method" defaultValue={HttpMethod.Post}>
                  {Object.values(HttpMethod).map((method) => (
                    <option key={method} value={method}>{method}</option>
                  ))}
                </select>
              </div>
              <div className="farm-activity-field">
                <label htmlFor="provider-request-path">Relative path (allowlisted, no traversal/query)</label>
                <input id="provider-request-path" name="path" required maxLength={120} placeholder="/v1/alerts" />
              </div>
              <div className="farm-activity-field">
                <label htmlFor="provider-request-headers">Header names (comma/newline separated; no values)</label>
                <input id="provider-request-headers" name="headerNames" maxLength={120} />
              </div>
              <div className="farm-activity-field">
                <label htmlFor="provider-request-body-digest">Body digest (64 hex)</label>
                <input id="provider-request-body-digest" name="bodyDigest" required pattern="[0-9a-fA-F]{64}" />
              </div>
              <div className="farm-activity-field">
                <label htmlFor="provider-request-outcome">Sandbox outcome</label>
                <select id="provider-request-outcome" name="outcome" defaultValue={AdapterDeliveryState.Confirmed}>
                  {Object.values(AdapterDeliveryState).map((outcome) => (
                    <option key={outcome} value={outcome}>{outcome}</option>
                  ))}
                </select>
              </div>
            </div>
            <div className="farm-activity-form-actions">
              <button type="submit" className="primary-action" disabled={pending !== "" || configs.length === 0}>
                Submit sandbox request
              </button>
            </div>
          </form>
        ) : null}
      </section>

      <section aria-labelledby="workflow-outbox-heading">
        <h3 id="workflow-outbox-heading">Workflow outbox reconciliation</h3>
        <p>
          Outbox reads use core governance authorization. Claim, delivery/failure
          transitions, dead-letter replay/discard, and deterministic dispatch
          are explicit operator actions; no automatic background delivery or
          provider authority switch is implied.
        </p>
        <label htmlFor="outbox-reason">Outbox reason / error note (required for failure, poison, human intervention, discard, replay)</label>
        <textarea id="outbox-reason" value={outboxReason} onChange={(event) => setOutboxReason(event.target.value)} maxLength={4096} />
        {outbox.length === 0 ? <p>No workflow outbox events exist for this organization.</p> : (
          <div className="farm-activity-list">
            {outbox.map((event) => (
              <OutboxEventCardView
                key={event.event_id}
                event={event}
                canManage={canManage}
                pending={pending !== ""}
                onAction={(action, target) => void handleOutboxAction(action, target)}
              />
            ))}
          </div>
        )}
        {canManage ? (
          <>
            <form onSubmit={(event) => void handleClaim(event)}>
              <h4>Claim eligible outbox events</h4>
              <div className="farm-activity-form-grid">
                <div className="farm-activity-field">
                  <label htmlFor="outbox-lease-owner">Lease owner</label>
                  <input id="outbox-lease-owner" name="leaseOwner" required maxLength={120} />
                </div>
                <div className="farm-activity-field">
                  <label htmlFor="outbox-lease-token">Lease token</label>
                  <input id="outbox-lease-token" name="leaseToken" required maxLength={120} />
                </div>
                <div className="farm-activity-field">
                  <label htmlFor="outbox-lease-seconds">Lease duration seconds</label>
                  <input id="outbox-lease-seconds" name="leaseDurationSeconds" type="number" min="1" required />
                </div>
                <div className="farm-activity-field">
                  <label htmlFor="outbox-claim-limit">Claim limit (optional 1–100)</label>
                  <input id="outbox-claim-limit" name="limit" type="number" min="1" max="100" />
                </div>
              </div>
              <div className="farm-activity-form-actions">
                <button type="submit" className="secondary-action" disabled={pending !== ""}>
                  Claim outbox events
                </button>
              </div>
            </form>
            <form onSubmit={(event) => void handleDispatch(event)}>
              <h4>Dispatch next eligible event (deterministic local adapter)</h4>
              <div className="farm-activity-form-grid">
                <div className="farm-activity-field">
                  <label htmlFor="outbox-dispatch-owner">Dispatch lease owner</label>
                  <input id="outbox-dispatch-owner" name="dispatchLeaseOwner" required maxLength={120} />
                </div>
                <div className="farm-activity-field">
                  <label htmlFor="outbox-dispatch-token">Dispatch lease token</label>
                  <input id="outbox-dispatch-token" name="dispatchLeaseToken" required maxLength={120} />
                </div>
                <div className="farm-activity-field">
                  <label htmlFor="outbox-dispatch-seconds">Dispatch lease duration seconds</label>
                  <input id="outbox-dispatch-seconds" name="dispatchLeaseSeconds" type="number" min="1" required />
                </div>
              </div>
              <div className="farm-activity-form-actions">
                <button type="submit" className="secondary-action" disabled={pending !== ""}>
                  Dispatch once
                </button>
              </div>
            </form>
          </>
        ) : null}
        {dispatch ? (
          <section aria-labelledby="workflow-dispatch-heading">
            <h4 id="workflow-dispatch-heading">Last deterministic dispatch</h4>
            <WorkflowDispatchCardView dispatch={dispatch} />
          </section>
        ) : null}
      </section>
    </section>
  );
}
