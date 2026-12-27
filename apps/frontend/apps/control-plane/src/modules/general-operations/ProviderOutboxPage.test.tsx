import { readFileSync } from "node:fs";
import { join } from "node:path";
import { renderToString } from "react-dom/server";
import { describe, expect, it } from "vitest";

import {
  AdapterDeliveryState,
  HttpMethod,
  HumanDisposition,
  ProviderKind,
  ProviderOperation,
  ProviderRetryDecision,
  ProviderReconciliationResult,
  type OutboxEvent,
  type ProviderConfigRecord,
  type ProviderRequestRecord,
  type WorkflowAdapterDispatch,
} from "@kokonut/icp-client";

import {
  OutboxEventCardView,
  ProviderBoundaryNote,
  ProviderConfigCardView,
  ProviderDispositionAction,
  ProviderOutboxRoleSummary,
  ProviderRequestCardView,
  WorkflowDispatchCardView,
} from "./ProviderOutboxPage";

const HASH_A = "a".repeat(64);
const HASH_B = "b".repeat(64);

const configRecord: ProviderConfigRecord = {
  organization_id: "org-1",
  location_id: "location-1",
  config: {
    provider_id: "alert-webhook",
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

function requestRecord(
  overrides: Partial<ProviderRequestRecord> = {},
): ProviderRequestRecord {
  return {
    organization_id: "org-1",
    location_id: "location-1",
    request: {
      provider_id: "alert-webhook",
      operation: ProviderOperation.Deliver,
      tenant_scope: "org-1",
      idempotency_key: "request-1",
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
        provider_id: "alert-webhook",
        tenant_scope: "org-1",
        idempotency_key: "request-1",
        source_record: "alert-source",
        source_version: 1,
        payload_digest: HASH_A,
        state: AdapterDeliveryState.Confirmed,
        external_reference: "sandbox://alert-webhook/request-1",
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
    ...overrides,
  };
}

function humanRequest(recordedBy = "alice"): ProviderRequestRecord {
  const base = requestRecord();
  return {
    ...base,
    recorded_by: recordedBy,
    retry_decision: ProviderRetryDecision.Retry,
    response: {
      ...base.response,
      http_status: 500,
      provider_response: {
        ...base.response.provider_response,
        state: AdapterDeliveryState.RetryableFailure,
        failure_reason: "temporary failure",
        reconciliation_result: ProviderReconciliationResult.RequiresHuman,
        human_disposition: HumanDisposition.Required,
      },
    },
  };
}

function outbox(status: "Leased" | "DeadLettered" | "Delivered"): OutboxEvent {
  return {
    event_id: "event-1",
    tenant_scope: "org-1",
    idempotency_key: "idem-1",
    schema_version: 1,
    payload_digest: HASH_A,
    originating_workflow: ["workflow-run-1"],
    status: { [status]: null } as OutboxEvent["status"],
    attempts: 1,
    retry_policy: {
      max_attempts: 3,
      initial_backoff_ns: 1n,
      max_backoff_ns: 2n,
    },
    due_at_ns: 1n,
    lease:
      status === "Leased"
        ? [{ owner: "worker-1", token: "lease-token", expires_at_ns: 10n }]
        : [],
    terminal_reason: status === "Delivered" ? ["confirmed"] : [],
    last_error: status === "DeadLettered" ? ["permanent failure"] : [],
    poisoned: status === "DeadLettered",
    created_at_ns: 1n,
    updated_at_ns: 2n,
  delivered_at_ns: [],
  source_table: [],
  source_id: [],
  };
}

const dispatchFixture: WorkflowAdapterDispatch = {
  event_id: "event-1",
  outbox_event: outbox("Delivered"),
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

const noop = () => {};

describe("provider and outbox workflow rendering", () => {
  it("states owner, member, and read-only boundaries and sandbox-only scope", () => {
    expect(
      renderToString(<ProviderOutboxRoleSummary canManage={true} canReview={true} />),
    ).toContain("Owner access");
    const member = renderToString(
      <ProviderOutboxRoleSummary canManage={false} canReview={true} />,
    );
    expect(member).toContain("Member access");
    expect(member).toContain("outbox management controls are hidden");
    expect(
      renderToString(<ProviderOutboxRoleSummary canManage={false} canReview={false} />),
    ).toContain("Read-only access");
    const boundary = renderToString(<ProviderBoundaryNote />);
    expect(boundary).toContain("Deterministic sandbox only");
    expect(boundary).toContain("no network");
    expect(boundary).toContain("credential value");
    expect(boundary).toContain("never mutate core outbox state");
  });

  it("renders provider configs and sandbox receipts without exposing credential values", () => {
    const configHtml = renderToString(
      <ProviderConfigCardView record={configRecord} />,
    );
    expect(configHtml).toContain("alert-webhook");
    expect(configHtml).toContain("WebhookAlert");
    expect(configHtml).toContain("secret://endpoint-ref");
    expect(configHtml).toContain("secret://credential-ref");
    expect(configHtml).toContain("reference only; never a secret value");
    expect(configHtml).toContain("4096");

    const requestHtml = renderToString(
      <ProviderRequestCardView record={requestRecord()} />,
    );
    expect(requestHtml).toContain("request-1");
    expect(requestHtml).toContain("sandbox://alert-webhook/request-1");
    expect(requestHtml).toContain("Confirmed");
    expect(requestHtml).toContain("Post");
    expect(requestHtml).toContain("/v1/alerts");
  });

  it("requires an independent disposition for human-review provider outcomes", () => {
    const notRequired = renderToString(
      <ProviderDispositionAction
        record={requestRecord()}
        caller="bob"
        pending={false}
        onSubmit={noop}
      />,
    );
    expect(notRequired).toContain("requires no human disposition");

    const requester = renderToString(
      <ProviderDispositionAction
        record={humanRequest("alice")}
        caller="alice"
        pending={false}
        onSubmit={noop}
      />,
    );
    expect(requester).toContain("independent reviewer");
    expect(requester).not.toContain("Record independent disposition");

    const reviewer = renderToString(
      <ProviderDispositionAction
        record={humanRequest("alice")}
        caller="bob"
        pending={false}
        onSubmit={noop}
      />,
    );
    expect(reviewer).toContain("Record independent disposition");
    expect(reviewer).toContain("ApprovedReplay");
  });

  it("renders role-aware outbox transitions and deterministic dispatch evidence", () => {
    const leased = renderToString(
      <OutboxEventCardView
        event={outbox("Leased")}
        canManage={true}
        pending={false}
        onAction={noop}
      />,
    );
    expect(leased).toContain("Mark delivered");
    expect(leased).toContain("Mark failed");
    expect(leased).toContain("Mark poisoned");
    expect(leased).toContain("Mark requires human");
    expect(leased).toContain("Reclaim expired lease");

    const readOnly = renderToString(
      <OutboxEventCardView
        event={outbox("Leased")}
        canManage={false}
        pending={false}
        onAction={noop}
      />,
    );
    expect(readOnly).not.toContain("Mark delivered");

    const dead = renderToString(
      <OutboxEventCardView
        event={outbox("DeadLettered")}
        canManage={true}
        pending={false}
        onAction={noop}
      />,
    );
    expect(dead).toContain("Discard dead letter");
    expect(dead).toContain("Replay event");

    const delivered = renderToString(
      <OutboxEventCardView
        event={outbox("Delivered")}
        canManage={true}
        pending={false}
        onAction={noop}
      />,
    );
    expect(delivered).toContain("No direct per-event transition");

    const dispatchHtml = renderToString(
      <WorkflowDispatchCardView dispatch={dispatchFixture} />,
    );
    expect(dispatchHtml).toContain("Deterministic dispatch");
    expect(dispatchHtml).toContain("local-test://event-1");
    expect(dispatchHtml).toContain("GovernanceNotification");
  });
});

describe("provider and outbox registration", () => {
  it("registers /ops/providers in General Operations", () => {
    const moduleSource = readFileSync(
      join(
        process.cwd(),
        "apps/control-plane/src/modules/general-operations/GeneralOperationsModule.tsx",
      ),
      "utf8",
    );
    expect(moduleSource).toContain('to: "/ops/providers"');
    expect(moduleSource).toContain('path="providers"');
    expect(moduleSource).toContain("ProviderOutboxPage");
  });
});
