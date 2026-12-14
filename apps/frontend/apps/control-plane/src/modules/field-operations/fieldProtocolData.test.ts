import { describe, expect, it } from "vitest";

import {
  ConsentStatus,
  DeviceStatus,
  SyncStatus,
  type DeviceRegistration,
  type KokonutFieldActor,
  type SyncReceipt,
} from "@kokonut/icp-client";

import {
  decideDevice,
  describeFieldError,
  fieldIdempotencyKey,
  isFieldDigest,
  listDevices,
  nextSequence,
  payloadDigest,
  syncBatch,
  unwrapField,
  FieldErrorFailure,
} from "./fieldProtocolData";

function ok<T>(value: T): { Ok: T } {
  return { Ok: value };
}

function device(index: number): DeviceRegistration {
  return {
    device_id: `device-${index}`,
    organization_id: "org-1",
    location_id: "location-1",
    public_key: "synthetic-public-key",
    status: DeviceStatus.Pending,
    requested_by: "requester",
    approved_by: undefined,
    registered_at_ns: 1n,
    approved_at_ns: undefined,
    revoked_at_ns: undefined,
  };
}

function receipt(sequence: bigint, status = SyncStatus.Accepted): SyncReceipt {
  return {
    receipt_id: `receipt-${sequence}`,
    organization_id: "org-1",
    device_id: "device-1",
    capture_id: `capture-${sequence}`,
    observation_id: `observation-${sequence}`,
    payload_digest: "a".repeat(64),
    sequence,
    source_version: 1,
    status,
    reason: undefined,
    received_at_ns: 1n,
  };
}

describe("fieldProtocolData typed client", () => {
  it("unwraps closed field errors", () => {
    expect(unwrapField(ok(42))).toBe(42);
    const invalid = { __kind__: "InvalidInput", InvalidInput: "bad device" } as const;
    expect(() => unwrapField({ Err: invalid })).toThrow(FieldErrorFailure);
    expect(describeFieldError(invalid)).toBe("bad device");
    expect(
      describeFieldError({ __kind__: "NotFound", NotFound: null }),
    ).toContain("not found");
    expect(
      describeFieldError({
        __kind__: "IdempotencyConflict",
        IdempotencyConflict: null,
      }),
    ).toContain("conflicts");
  });

  it("follows stable device cursors", async () => {
    const calls: Array<{ after: string | null; limit: number | null }> = [];
    const actor = {
      field_list_devices: (
        _organization: string,
        _location: string,
        after: string | null,
        limit: number | null,
      ) => {
        calls.push({ after, limit });
        if (calls.length === 1) {
          return Promise.resolve(
            ok(Array.from({ length: 100 }, (_, index) => device(index))),
          );
        }
        return Promise.resolve(ok([device(100)]));
      },
    } as unknown as KokonutFieldActor;
    await expect(listDevices(actor, "org-1", "location-1")).resolves.toHaveLength(101);
    expect(calls).toEqual([
      { after: null, limit: 100 },
      { after: "device-99", limit: 100 },
    ]);
  });

  it("routes device decisions to the closed methods", async () => {
    const calls: string[] = [];
    const actor = {
      field_approve_device: () => {
        calls.push("approve");
        return Promise.resolve(ok(device(1)));
      },
      field_revoke_device: () => {
        calls.push("revoke");
        return Promise.resolve(ok(device(1)));
      },
    } as unknown as KokonutFieldActor;
    const input = {
      organization_id: "org-1",
      location_id: "location-1",
      device_id: "device-1",
    };
    await decideDevice(actor, input, "approve", "key-approve-0001");
    await decideDevice(actor, input, "revoke", "key-revoke-0001");
    expect(calls).toEqual(["approve", "revoke"]);
  });

  it("forwards a complete sync batch and returns deterministic receipts", async () => {
    let received: { batch: unknown; key: string } | null = null;
    const actor = {
      field_sync_batch: (batch: unknown, key: string) => {
        received = { batch, key };
        return Promise.resolve(
          ok([
            receipt(1n),
            receipt(2n, SyncStatus.Duplicate),
            receipt(3n, SyncStatus.Conflict),
          ]),
        );
      },
    } as unknown as KokonutFieldActor;
    const batch = {
      batch_id: "batch-1",
      organization_id: "org-1",
      device_id: "device-1",
      source_version: 1,
      captures: [],
    };
    const result = await syncBatch(actor, batch, "field-sync-0001");
    expect(received).toEqual({ batch, key: "field-sync-0001" });
    expect(result.map((entry) => entry.status)).toEqual([
      SyncStatus.Accepted,
      SyncStatus.Duplicate,
      SyncStatus.Conflict,
    ]);
  });

  it("computes deterministic SHA-256 payload digests", async () => {
    const first = await payloadDigest("synthetic payload");
    const second = await payloadDigest("synthetic payload");
    const changed = await payloadDigest("changed payload");
    expect(first).toBe(second);
    expect(first).not.toBe(changed);
    expect(isFieldDigest(first)).toBe(true);
    expect(isFieldDigest("ABC")).toBe(false);
  });

  it("derives the next device sequence from receipts", () => {
    expect(nextSequence([])).toBe(1n);
    expect(nextSequence([receipt(2n), receipt(9n), receipt(4n)])).toBe(10n);
  });

  it("reuses field idempotency keys only for the same payload", () => {
    const first = fieldIdempotencyKey(null, "sync", { sequence: 1n });
    expect(fieldIdempotencyKey(first, "sync", { sequence: 1n })).toBe(first);
    expect(
      fieldIdempotencyKey(first, "sync", { sequence: 2n }).key,
    ).not.toBe(first.key);
    expect(first.key).toMatch(/^field-sync-/);
  });
});

// Keep the enum import used for fixture status construction.
const _consentStatuses: ConsentStatus[] = [ConsentStatus.Granted];
void _consentStatuses;
