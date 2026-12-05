import { IDBFactory } from "fake-indexeddb";
import { Principal } from "@icp-sdk/core/principal";
import { describe, expect, it } from "vitest";

import type { KokonutCoreActor, Observation } from "@kokonut/icp-client";

import {
  enqueueFieldCapture,
  IndexedDbFieldCaptureStore,
  newFieldCaptureIds,
  removeSubmittedFieldCapture,
  syncFieldCapture,
  syncPendingFieldCaptures,
  type FieldCaptureDraft,
} from "./fieldCaptureQueue";

const ALICE = Principal.selfAuthenticating(new Uint8Array([1]));
const BOB = Principal.selfAuthenticating(new Uint8Array([2]));

function observation(id: string): Observation {
  return {
    id,
    organization_id: "org-1",
    location_id: "loc-1",
    farm_id: "farm-1",
    source: "field notebook",
    captured_at_ns: 41n,
    created_by: ALICE,
    created_at_ns: 42n,
    submitted_by: [],
    submitted_at_ns: [],
    reviewed_by: [],
    reviewed_at_ns: [],
    review_reason: [],
    status: { Draft: null },
    evidence_digest: "ab".repeat(32),
    public_consent: false,
    public_summary: [],
  };
}

function draft(principal: string, source = " field notebook "): FieldCaptureDraft {
  return {
    principal,
    organizationId: "org-1",
    locationId: "loc-1",
    farmId: "farm-1",
    fields: {
      source,
      capturedAtNs: 41n,
      publicConsent: true,
      publicSummary: " Approved summary ",
    },
  };
}

function ids(localId = "local-1") {
  return {
    localId,
    createKey: `field-create-${localId}`,
    submitKey: `field-submit-${localId}`,
  };
}

function actorWith(overrides: Record<string, unknown>): KokonutCoreActor {
  return overrides as unknown as KokonutCoreActor;
}

let databaseId = 0;
function newStore() {
  databaseId += 1;
  return new IndexedDbFieldCaptureStore(new IDBFactory(), `field-capture-test-${databaseId}`);
}

describe("the IndexedDB capture store", () => {
  it("persists BigInt timestamps and scopes records to their principal", async () => {
    const factory = new IDBFactory();
    const firstStore = new IndexedDbFieldCaptureStore(factory, "field-capture-persistence");
    const queued = await enqueueFieldCapture(firstStore, draft(ALICE.toText()), ids(), 1);
    await enqueueFieldCapture(
      firstStore,
      { ...draft(BOB.toText()), organizationId: "org-2" },
      ids("local-bob"),
      2,
    );

    // A new store instance models a page reload against the same IndexedDB.
    const reopened = new IndexedDbFieldCaptureStore(factory, "field-capture-persistence");
    const aliceRecords = await reopened.list(ALICE.toText());
    expect(aliceRecords).toHaveLength(1);
    expect(aliceRecords[0]).toMatchObject({
      localId: queued.localId,
      capturedAtNs: 41n,
      source: "field notebook",
      publicSummary: "Approved summary",
      phase: "pending-create",
    });
    expect(await reopened.list(BOB.toText())).toHaveLength(1);
    expect(await reopened.get(ALICE.toText(), "local-bob")).toBeNull();
    expect(await reopened.get(BOB.toText(), "local-1")).toBeNull();
  });

  it("generates distinct local and idempotency keys", () => {
    const generated = newFieldCaptureIds();
    expect(generated.localId).not.toBe("");
    expect(generated.createKey).toBe(`field-create-${generated.localId}`);
    expect(generated.submitKey).toBe(`field-submit-${generated.localId}`);
    expect(generated.createKey).not.toBe(generated.submitKey);
  });

  it("removes only synced receipts", async () => {
    const store = newStore();
    await enqueueFieldCapture(store, draft(ALICE.toText()), ids(), 1);
    await expect(
      removeSubmittedFieldCapture(store, ALICE.toText(), "local-1"),
    ).rejects.toThrow("cannot be removed");

    const actor = actorWith({
      create_observation: async () => ({ Ok: observation("obs-1") }),
      submit_observation: async () => ({ Ok: observation("obs-1") }),
    });
    await syncFieldCapture(store, actor, ALICE.toText(), "local-1");
    await removeSubmittedFieldCapture(store, ALICE.toText(), "local-1");
    expect(await store.get(ALICE.toText(), "local-1")).toBeNull();
  });
});

describe("field capture sync", () => {
  it("creates and submits with the keys persisted at enqueue time", async () => {
    const store = newStore();
    await enqueueFieldCapture(store, draft(ALICE.toText()), ids(), 1);
    const calls: Array<{ method: string; args: unknown[] }> = [];
    const actor = actorWith({
      create_observation: async (...args: unknown[]) => {
        calls.push({ method: "create", args });
        return { Ok: observation("obs-1") };
      },
      submit_observation: async (...args: unknown[]) => {
        calls.push({ method: "submit", args });
        return { Ok: { ...observation("obs-1"), status: { Submitted: null } } };
      },
    });

    const result = await syncFieldCapture(store, actor, ALICE.toText(), "local-1", 2);

    expect(result.error).toBeNull();
    expect(result.record).toMatchObject({
      phase: "submitted",
      observationId: "obs-1",
      attempts: 1,
      lastError: null,
      updatedAtMs: 2,
    });
    expect(calls).toEqual([
      {
        method: "create",
        args: [
          {
            organization_id: "org-1",
            location_id: "loc-1",
            farm_id: "farm-1",
            source: "field notebook",
            captured_at_ns: 41n,
            public_consent: true,
            public_summary: ["Approved summary"],
          },
          "field-create-local-1",
        ],
      },
      { method: "submit", args: ["org-1", "obs-1", "field-submit-local-1"] },
    ]);
    expect(await store.get(ALICE.toText(), "local-1")).toEqual(result.record);
  });

  it("retries a failed create with the original key and no second local record", async () => {
    const store = newStore();
    await enqueueFieldCapture(store, draft(ALICE.toText()), ids(), 1);
    let createCalls = 0;
    let fail = true;
    const actor = actorWith({
      create_observation: async (_input: unknown, key: string) => {
        createCalls += 1;
        expect(key).toBe("field-create-local-1");
        if (fail) throw new Error("network offline");
        return { Ok: observation("obs-1") };
      },
      submit_observation: async () => ({ Ok: observation("obs-1") }),
    });

    const failed = await syncFieldCapture(store, actor, ALICE.toText(), "local-1", 2);
    expect(failed.error).toBe("network offline");
    expect(failed.record).toMatchObject({ phase: "pending-create", attempts: 1 });

    fail = false;
    const retried = await syncFieldCapture(store, actor, ALICE.toText(), "local-1", 3);
    expect(retried.error).toBeNull();
    expect(retried.record).toMatchObject({ phase: "submitted", attempts: 2 });
    expect(createCalls).toBe(2);
    expect(await store.list(ALICE.toText())).toHaveLength(1);
  });

  it("resumes at submit when create succeeded but the submit response was lost", async () => {
    const store = newStore();
    await enqueueFieldCapture(store, draft(ALICE.toText()), ids(), 1);
    let createCalls = 0;
    let submitCalls = 0;
    let failSubmit = true;
    const createdIds = new Set<string>();
    const actor = actorWith({
      create_observation: async (_input: unknown, key: string) => {
        createCalls += 1;
        const id = `obs-for-${key}`;
        createdIds.add(id);
        return { Ok: observation(id) };
      },
      submit_observation: async () => {
        submitCalls += 1;
        if (failSubmit) throw new Error("response lost");
        return { Ok: observation("obs-for-field-create-local-1") };
      },
    });

    const first = await syncFieldCapture(store, actor, ALICE.toText(), "local-1", 2);
    expect(first.record).toMatchObject({
      phase: "pending-submit",
      observationId: "obs-for-field-create-local-1",
      lastError: "response lost",
    });

    failSubmit = false;
    const second = await syncFieldCapture(store, actor, ALICE.toText(), "local-1", 3);
    expect(second.error).toBeNull();
    expect(second.record).toMatchObject({ phase: "submitted", attempts: 2 });
    expect(createCalls).toBe(1);
    expect(submitCalls).toBe(2);
    expect(createdIds).toEqual(new Set(["obs-for-field-create-local-1"]));
  });

  it("keeps a capture retryable when the final local receipt write fails", async () => {
    const store = newStore();
    await enqueueFieldCapture(store, draft(ALICE.toText()), ids(), 1);
    let createCalls = 0;
    let submitCalls = 0;
    const actor = actorWith({
      create_observation: async () => {
        createCalls += 1;
        return { Ok: observation("obs-1") };
      },
      submit_observation: async () => {
        submitCalls += 1;
        return { Ok: observation("obs-1") };
      },
    });
    const originalPut = store.put.bind(store);
    let failSubmittedWrite = true;
    store.put = async (record) => {
      if (record.phase === "submitted" && failSubmittedWrite) {
        failSubmittedWrite = false;
        throw new Error("local storage full");
      }
      await originalPut(record);
    };

    const failed = await syncFieldCapture(store, actor, ALICE.toText(), "local-1", 2);
    expect(failed.error).toBe("local storage full");
    expect(failed.record.phase).toBe("pending-submit");
    expect((await store.get(ALICE.toText(), "local-1"))?.phase).toBe("pending-submit");

    store.put = originalPut;
    const retried = await syncFieldCapture(store, actor, ALICE.toText(), "local-1", 3);
    expect(retried.error).toBeNull();
    expect(retried.record.phase).toBe("submitted");
    expect(createCalls).toBe(1);
    expect(submitCalls).toBe(2);
  });

  it("does not repeat a completed sync", async () => {
    const store = newStore();
    await enqueueFieldCapture(store, draft(ALICE.toText()), ids(), 1);
    let calls = 0;
    const actor = actorWith({
      create_observation: async () => {
        calls += 1;
        return { Ok: observation("obs-1") };
      },
      submit_observation: async () => {
        calls += 1;
        return { Ok: observation("obs-1") };
      },
    });
    await syncFieldCapture(store, actor, ALICE.toText(), "local-1", 2);
    const replay = await syncFieldCapture(store, actor, ALICE.toText(), "local-1", 3);

    expect(replay.error).toBeNull();
    expect(replay.record).toMatchObject({ phase: "submitted", attempts: 1 });
    expect(calls).toBe(2);
  });

  it("syncs only the caller's pending captures and reports each result", async () => {
    const store = newStore();
    await enqueueFieldCapture(store, draft(ALICE.toText()), ids("local-1"), 1);
    await enqueueFieldCapture(store, draft(ALICE.toText()), ids("local-2"), 2);
    await enqueueFieldCapture(store, draft(BOB.toText()), ids("local-bob"), 3);
    const actor = actorWith({
      create_observation: async (input: { farm_id: string }) => ({
        Ok: { ...observation(`obs-${input.farm_id}`), id: "obs-1" },
      }),
      submit_observation: async () => ({ Ok: observation("obs-1") }),
    });

    const results = await syncPendingFieldCaptures(store, actor, ALICE.toText());
    expect(results).toHaveLength(2);
    expect(results.every((result) => result.error === null)).toBe(true);
    expect((await store.list(ALICE.toText())).every((record) => record.phase === "submitted")).toBe(
      true,
    );
    expect((await store.list(BOB.toText()))[0].phase).toBe("pending-create");
  });
});
