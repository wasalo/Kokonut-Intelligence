import { describe, expect, it } from "vitest";

import {
  AdapterDeliveryState,
  HttpMethod,
  HumanDisposition,
  ProviderKind,
  ProviderOperation,
  ProviderRetryDecision,
  ProviderReconciliationResult,
  type KokonutCoreActor,
  type KokonutProviderActor,
  type OutboxEvent,
  type ProviderConfigRecord,
  type ProviderRequestRecord,
  type WorkflowAdapterDispatch,
} from "@kokonut/icp-client";

import {
  claimWorkflowOutbox,
  describeProviderError,
  dispatchWorkflowOutboxOnce,
  isDigest,
  listProviderConfigs,
  listProviderRequests,
  listWorkflowOutbox,
  markWorkflowOutboxDelivered,
  outboxLease,
  outboxStatusKey,
  parseHeaderNames,
  parseLeaseDurationSeconds,
  providerIdempotencyKey,
  recordProviderDisposition,
  replayWorkflowOutboxEvent,
  saveProviderConfig,
  submitProviderRequest,
  unwrapProvider,
  ProviderErrorFailure,
} from "./providerOutboxData";

const HASH_A = "a".repeat(64);
const HASH_B = "b".repeat(64);

function ok<T>(value: T): { Ok: T } {
  return { Ok: value };
}

function config(index: number): ProviderConfigRecord {
  return {
    organization_id: "org-1",
    location_id: "location-1",
    config: {
      provider_id: `provider-${index}`,
      kind: ProviderKind.WebhookAlert,
      enabled: true,
      endpoint_ref: "secret://endpoint-ref",
      credential_ref: "secret://credential-ref",
      max_payload_bytes: 4096,
      timeout_seconds: 30,
      source_record: "alert-source",
      source_version: 1,
    },
    created_by: "alice",
    created_at_ns: 1n,
    updated_by: "alice",
    updated_at_ns: 2n,
  };
}

function request(index: number): ProviderRequestRecord {
  return {
    organization_id: "org-1",
    location_id: "location-1",
    request: {
      provider_id: "provider-1",
      operation: ProviderOperation.Deliver,
      tenant_scope: "org-1",
      idempotency_key: `request-${index}`,
      source_record: "alert-source",
      source_version: 1,
      payload_digest: HASH_A,
      payload_bytes: 128,
      credential_ref: "secret://credential-ref",
    },
    request_spec: {
      method: HttpMethod.Post,
      path: "/v1/alerts",
      header_names: ["content-type"],
      body_digest: HASH_B,
    },
    response: {
      http_status: 200,
      body_digest: HASH_B,
      provider_response: {
        provider_id: "provider-1",
        tenant_scope: "org-1",
        idempotency_key: `request-${index}`,
        source_record: "alert-source",
        source_version: 1,
        payload_digest: HASH_A,
        state: AdapterDeliveryState.Confirmed,
        external_reference: `sandbox://provider-1/request-${index}`,
        confirmation_digest: "c".repeat(64),
        failure_reason: undefined,
        reconciliation_result: ProviderReconciliationResult.Confirmed,
        human_disposition: HumanDisposition.NotRequired,
        observed_at_ns: 1n,
      },
    },
    retry_decision: ProviderRetryDecision.NoRetry,
    recorded_by: "alice",
    recorded_at_ns: 2n,
    human_review: undefined,
  };
}

function outboxEvent(index: number): OutboxEvent {
  return {
    event_id: `event-${index}`,
    tenant_scope: "org-1",
    idempotency_key: `idem-${index}`,
    schema_version: 1,
    payload_digest: HASH_A,
    originating_workflow: ["workflow-run-1"],
    status: { Leased: null },
    attempts: 1,
    retry_policy: {
      max_attempts: 3,
      initial_backoff_ns: 1n,
      max_backoff_ns: 2n,
    },
    due_at_ns: 1n,
    lease: [{ owner: "worker-1", token: "lease-token", expires_at_ns: 10n }],
    terminal_reason: [],
    last_error: [],
    poisoned: false,
    created_at_ns: 1n,
    updated_at_ns: 2n,
  delivered_at_ns: [],
  source_table: [],
  source_id: [],
  };
}

function dispatch(): WorkflowAdapterDispatch {
  const delivered = outboxEvent(1);
  return {
    event_id: "event-1",
    outbox_event: { ...delivered, status: { Delivered: null }, lease: [] },
    adapter_record: {
      adapter_kind: { GovernanceNotification: null },
      event_id: "event-1",
      tenant_scope: "org-1",
      idempotency_key: "idem-1",
      schema_version: 1,
      source_record: "governance_proposal_1",
      source_version: 1,
      requested_action: "governance_notification",
      payload_digest: HASH_A,
      external_reference: ["local-test://event-1"],
      confirmation_digest: ["c".repeat(64)],
      delivery_state: { Confirmed: null },
      failure_reason: [],
      reconciliation_result: { Confirmed: null },
      human_disposition: { NotRequired: null },
    },
  };
}

describe("providerOutboxData typed client", () => {
  it("unwraps closed provider errors", () => {
    expect(unwrapProvider(ok(42))).toBe(42);
    const invalid = { __kind__: "InvalidInput", InvalidInput: "bad config" } as const;
    expect(() => unwrapProvider({ Err: invalid })).toThrow(ProviderErrorFailure);
    expect(describeProviderError(invalid)).toBe("bad config");
    expect(
      describeProviderError({ __kind__: "NotFound", NotFound: null }),
    ).toContain("not found");
  });

  it("paginates provider configs and requests with stable cursors", async () => {
    const configCalls: Array<{ after: string | null; limit: number }> = [];
    const providerActor = {
      provider_list_configs: (
        _organization: string,
        _location: string,
        after: string | null,
        limit: number,
      ) => {
        configCalls.push({ after, limit });
        if (configCalls.length === 1) {
          return Promise.resolve(
            ok(Array.from({ length: 100 }, (_, index) => config(index))),
          );
        }
        return Promise.resolve(ok([config(100)]));
      },
      provider_list_requests: (
        _organization: string,
        _location: string,
        _provider: string,
        after: string | null,
        _limit: number,
      ) => {
        if (after === null) {
          return Promise.resolve(
            ok(Array.from({ length: 100 }, (_, index) => request(index))),
          );
        }
        return Promise.resolve(ok([request(100)]));
      },
    } as unknown as KokonutProviderActor;
    await expect(listProviderConfigs(providerActor, "org-1", "location-1")).resolves.toHaveLength(101);
    expect(configCalls).toEqual([
      { after: null, limit: 100 },
      { after: "provider-99", limit: 100 },
    ]);
    await expect(
      listProviderRequests(providerActor, "org-1", "location-1", "provider-1"),
    ).resolves.toHaveLength(101);
    await expect(
      listProviderRequests(providerActor, "org-1", "location-1", " "),
    ).resolves.toEqual([]);
  });

  it("routes config save, request submit, and independent disposition with keys", async () => {
    const calls: string[] = [];
    const providerActor = {
      provider_register_config: (_input: unknown, key: string) => {
        calls.push(`register:${key}`);
        return Promise.resolve(ok(config(1)));
      },
      provider_update_config: (_input: unknown, key: string) => {
        calls.push(`update:${key}`);
        return Promise.resolve(ok(config(1)));
      },
      provider_submit_request: (_input: unknown, key: string) => {
        calls.push(`request:${key}`);
        return Promise.resolve(ok(request(1)));
      },
      provider_record_disposition: (_input: unknown, key: string) => {
        calls.push(`disposition:${key}`);
        return Promise.resolve(ok(request(1)));
      },
    } as unknown as KokonutProviderActor;
    const configInput = {
      organization_id: "org-1",
      location_id: "location-1",
      config: config(1).config,
    };
    await saveProviderConfig(providerActor, configInput, "register", "provider-register-0001");
    await saveProviderConfig(providerActor, configInput, "update", "provider-update-0001");
    await submitProviderRequest(
      providerActor,
      {
        organization_id: "org-1",
        location_id: "location-1",
        request: request(1).request,
        request_spec: request(1).request_spec,
        outcome: AdapterDeliveryState.Confirmed,
      },
      "provider-request-0001",
    );
    await recordProviderDisposition(
      providerActor,
      {
        organization_id: "org-1",
        location_id: "location-1",
        provider_id: "provider-1",
        request_idempotency_key: "request-1",
        disposition: HumanDisposition.Rejected,
        reason: "independent review",
      },
      "provider-disposition-0001",
    );
    expect(calls).toEqual([
      "register:provider-register-0001",
      "update:provider-update-0001",
      "request:provider-request-0001",
      "disposition:provider-disposition-0001",
    ]);
  });

  it("paginates core outbox events and routes explicit reconciliation actions", async () => {
    const coreActor = {
      list_workflow_outbox: (
        _organization: string,
        after: [] | [string],
        limit: [] | [number],
      ) => {
        expect(limit).toEqual([100]);
        if (after.length === 0) {
          return Promise.resolve(
            ok({
              entries: Array.from({ length: 100 }, (_, index) => outboxEvent(index)),
              next_after_event_id: ["event-99"],
              scanned: 101,
            }),
          );
        }
        expect(after).toEqual(["event-99"]);
        return Promise.resolve(
          ok({ entries: [outboxEvent(100)], next_after_event_id: [], scanned: 1 }),
        );
      },
      claim_workflow_outbox: (
        _organization: string,
        owner: string,
        token: string,
        duration: bigint,
        limit: [] | [number],
      ) => {
        expect([owner, token, duration, limit]).toEqual([
          "worker-1",
          "lease-token",
          60_000_000_000n,
          [10],
        ]);
        return Promise.resolve(ok([outboxEvent(1)]));
      },
      mark_workflow_outbox_delivered: () => Promise.resolve(ok(outboxEvent(1))),
      replay_workflow_outbox_event: () => Promise.resolve(ok(outboxEvent(1))),
      dispatch_workflow_outbox_once: () => Promise.resolve(ok(dispatch())),
    } as unknown as KokonutCoreActor;
    const events = await listWorkflowOutbox(coreActor, "org-1");
    expect(events).toHaveLength(101);
    expect(outboxStatusKey(events[0]!)).toBe("Leased");
    expect(outboxLease(events[0]!)?.owner).toBe("worker-1");
    await claimWorkflowOutbox(
      coreActor,
      "org-1",
      " worker-1 ",
      " lease-token ",
      60_000_000_000n,
      10,
    );
    await markWorkflowOutboxDelivered(
      coreActor,
      "org-1",
      "event-1",
      "worker-1",
      "lease-token",
      "workflow-delivered-0001",
    );
    await replayWorkflowOutboxEvent(
      coreActor,
      "org-1",
      "event-1",
      "retry after fix",
      "workflow-replay-0001",
    );
    const result = await dispatchWorkflowOutboxOnce(
      coreActor,
      "org-1",
      "worker-1",
      "lease-token",
      60_000_000_000n,
    );
    expect(result.adapter_record.external_reference).toEqual(["local-test://event-1"]);
  });

  it("validates digests, headers, lease durations, and idempotency fingerprints", () => {
    expect(isDigest(HASH_A)).toBe(true);
    expect(isDigest("abc")).toBe(false);
    expect(parseHeaderNames("content-type, x-request-id\nidempotency-key")).toEqual([
      "content-type",
      "x-request-id",
      "idempotency-key",
    ]);
    expect(parseLeaseDurationSeconds("30")).toBe(30_000_000_000n);
    expect(() => parseLeaseDurationSeconds("0")).toThrow("positive whole number");
    const first = providerIdempotencyKey(null, "provider", "request", { a: 1 });
    const replay = providerIdempotencyKey(first, "provider", "request", { a: 1 });
    const changed = providerIdempotencyKey(first, "provider", "request", { a: 2 });
    expect(replay.key).toBe(first.key);
    expect(changed.key).not.toBe(first.key);
  });
});
