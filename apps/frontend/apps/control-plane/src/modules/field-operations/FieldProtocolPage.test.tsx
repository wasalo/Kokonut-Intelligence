import { renderToString } from "react-dom/server";
import { describe, expect, it } from "vitest";

import {
  ConsentStatus,
  DeviceStatus,
  SyncStatus,
  type ConsentRecord,
  type DeviceRegistration,
  type SyncReceipt,
} from "@kokonut/icp-client";

import {
  ConsentCardView,
  DeviceCardView,
  FieldRoleSummary,
  parseFieldQueue,
  serializeQueue,
  SyncReceiptCardView,
  type QueueState,
} from "./FieldProtocolPage";

const caller = "owner-principal";
const requester = "requester-principal";

function device(overrides: Partial<DeviceRegistration> = {}): DeviceRegistration {
  return {
    device_id: "device-1",
    organization_id: "org-1",
    location_id: "location-1",
    public_key: "synthetic-key",
    status: DeviceStatus.Pending,
    requested_by: requester,
    approved_by: undefined,
    registered_at_ns: 1n,
    approved_at_ns: undefined,
    revoked_at_ns: undefined,
    ...overrides,
  };
}

function consent(overrides: Partial<ConsentRecord["consent"]> = {}): ConsentRecord {
  return {
    location_id: "location-1",
    consent: {
      consent_id: "consent-1",
      organization_id: "org-1",
      participant_id: caller,
      purpose: "field observations",
      scope: "capture",
      status: ConsentStatus.Granted,
      granted_at_ns: 1n,
      expires_at_ns: undefined,
      revoked_at_ns: undefined,
      ...overrides,
    },
  };
}

function receipt(status: SyncStatus): SyncReceipt {
  return {
    receipt_id: `receipt-${status}`,
    organization_id: "org-1",
    device_id: "device-1",
    capture_id: "capture-1",
    observation_id: "observation-1",
    payload_digest: "a".repeat(64),
    sequence: 1n,
    source_version: 1,
    status,
    reason: status === SyncStatus.Conflict ? "payload changed under stable event ID" : undefined,
    received_at_ns: 1n,
  };
}

const noop = () => {};

describe("field protocol workflow rendering", () => {
  it("states owner and member device/consent boundaries", () => {
    expect(renderToString(<FieldRoleSummary canManage={true} />)).toContain(
      "Owner access",
    );
    const member = renderToString(<FieldRoleSummary canManage={false} />);
    expect(member).toContain("Member access");
    expect(member).toContain("Device approval and revocation are hidden");
  });

  it("requires independent approval for a device", () => {
    const ownRequest = renderToString(
      <DeviceCardView
        device={device({ requested_by: caller })}
        caller={caller}
        canManage={true}
        pending={false}
        onApprove={noop}
        onRevoke={noop}
      />,
    );
    expect(ownRequest).not.toContain("Approve device");
    expect(ownRequest).toContain("cannot approve their own device");

    const otherRequest = renderToString(
      <DeviceCardView
        device={device()}
        caller={caller}
        canManage={true}
        pending={false}
        onApprove={noop}
        onRevoke={noop}
      />,
    );
    expect(otherRequest).toContain("Approve device");

    const active = renderToString(
      <DeviceCardView
        device={device({ status: DeviceStatus.Active })}
        caller={caller}
        canManage={true}
        pending={false}
        onApprove={noop}
        onRevoke={noop}
      />,
    );
    expect(active).toContain("Revoke device");
  });

  it("lets only the participant withdraw their own consent", () => {
    const own = renderToString(
      <ConsentCardView
        record={consent()}
        caller={caller}
        pending={false}
        onRevoke={noop}
      />,
    );
    expect(own).toContain("Withdraw consent");
    const other = renderToString(
      <ConsentCardView
        record={consent({ participant_id: "somebody-else" })}
        caller={caller}
        pending={false}
        onRevoke={noop}
      />,
    );
    expect(other).not.toContain("Withdraw consent");
  });

  it("renders accepted, duplicate, conflict, and rejected receipt semantics", () => {
    expect(renderToString(<SyncReceiptCardView receipt={receipt(SyncStatus.Accepted)} />)).toContain(
      "Accepted",
    );
    const duplicate = renderToString(
      <SyncReceiptCardView receipt={receipt(SyncStatus.Duplicate)} />,
    );
    expect(duplicate).toContain("No duplicate capture or effect");
    const conflict = renderToString(
      <SyncReceiptCardView receipt={receipt(SyncStatus.Conflict)} />,
    );
    expect(conflict).toContain("no overwrite");
    const rejected = renderToString(
      <SyncReceiptCardView receipt={receipt(SyncStatus.Rejected)} />,
    );
    expect(rejected).toContain("capture was rejected");
  });

  it("round-trips bigint queue state without storing a private payload", () => {
    const queue: QueueState = {
      drafts: [
        {
          capture_id: "capture-1",
          device_id: "device-1",
          organization_id: "org-1",
          location_id: "location-1",
          participant_id: caller,
          consent_id: "consent-1",
          observation_id: "observation-1",
          payload_digest: "a".repeat(64),
          sequence: 7n,
          captured_at_ns: 1_700_000_000_000_000_000n,
          schema_version: 1,
          source_version: 1,
        },
      ],
      pending: null,
      receipts: [receipt(SyncStatus.Accepted)],
    };
    const serialized = serializeQueue(queue);
    expect(serialized).not.toContain("private payload");
    const restored = parseFieldQueue(serialized);
    expect(restored.drafts[0]?.sequence).toBe(7n);
    expect(restored.drafts[0]?.captured_at_ns).toBe(1_700_000_000_000_000_000n);
    expect(restored.receipts[0]?.sequence).toBe(1n);
    expect(parseFieldQueue("not-json")).toEqual({
      drafts: [],
      pending: null,
      receipts: [],
    });
  });
});
