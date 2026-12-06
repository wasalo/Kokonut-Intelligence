import { IDBFactory } from "fake-indexeddb";
import { Principal } from "@icp-sdk/core/principal";
import { describe, expect, it } from "vitest";

import type { KokonutCoreActor, Observation } from "@kokonut/icp-client";

import { decryptFieldCaptureSecrets } from "./fieldCaptureCrypto";
import {
  encryptLegacyFieldCapture,
  enqueueEncryptedFieldCapture,
  IndexedDbFieldCaptureStore,
  newFieldCaptureIds,
  removeSubmittedFieldCapture,
  syncFieldCapture,
  syncPendingFieldCaptures,
  type FieldCaptureDraft,
  type FieldCaptureRecord,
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

async function newKey(): Promise<CryptoKey> {
  return globalThis.crypto.subtle.generateKey({ name: "AES-GCM", length: 256 }, false, [
    "encrypt",
    "decrypt",
  ]);
}

function context(record: FieldCaptureRecord) {
  return {
    principal: record.principal,
    localId: record.localId,
    organizationId: record.organizationId,
    locationId: record.locationId,
    farmId: record.farmId,
    capturedAtNs: record.capturedAtNs,
    publicConsent: record.publicConsent,
  };
}

let databaseId = 0;
function newStore() {
  databaseId += 1;
  return new IndexedDbFieldCaptureStore(new IDBFactory(), `field-capture-test-${databaseId}`);
}

describe("the IndexedDB capture store", () => {
  it("persists encrypted payloads and scopes records to their principal", async () => {
    const factory = new IDBFactory();
    const firstStore = new IndexedDbFieldCaptureStore(factory, "field-capture-persistence");
    const key = await newKey();
    const queued = await enqueueEncryptedFieldCapture(
      firstStore,
      draft(ALICE.toText()),
      key,
      ids(),
      1,
    );
    await enqueueEncryptedFieldCapture(
      firstStore,
      { ...draft(BOB.toText()), organizationId: "org-2" },
      key,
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
      publicSummary: null,
      phase: "pending-create",
    });
    expect(aliceRecords[0].source).toBeUndefined();
    expect(aliceRecords[0].encryptedPayload).toBeDefined();
    await expect(
      decryptFieldCaptureSecrets(key, context(aliceRecords[0]), aliceRecords[0].encryptedPayload!),
    ).resolves.toEqual({
      source: "field notebook",
      publicSummary: "Approved summary",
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

  it("migrates a legacy plaintext record into the encrypted payload", async () => {
    const store = newStore();
    const legacy: FieldCaptureRecord = {
      principal: ALICE.toText(),
      localId: "legacy-1",
      organizationId: "org-1",
      locationId: "loc-1",
      farmId: "farm-1",
      source: "legacy private source",
      publicSummary: "legacy public summary",
      capturedAtNs: 41n,
      publicConsent: true,
      createKey: "field-create-legacy-1",
      submitKey: "field-submit-legacy-1",
      phase: "pending-create",
      observationId: null,
      attempts: 0,
      lastError: null,
      createdAtMs: 1,
      updatedAtMs: 1,
    };
    await store.put(legacy);
    const key = await newKey();

    const migrated = await encryptLegacyFieldCapture(store, legacy, key);
    expect(migrated.source).toBeUndefined();
    expect(migrated.publicSummary).toBeNull();
    expect(migrated.encryptedPayload).toBeDefined();
    const stored = await store.get(ALICE.toText(), "legacy-1");
    expect(stored?.source).toBeUndefined();
    await expect(
      decryptFieldCaptureSecrets(key, context(migrated), migrated.encryptedPayload!),
    ).resolves.toEqual({
      source: "legacy private source",
      publicSummary: "legacy public summary",
    });

    const otherKey = await newKey();
    const unchanged = await encryptLegacyFieldCapture(store, migrated, otherKey);
    expect(unchanged.encryptedPayload).toEqual(migrated.encryptedPayload);
  });

  it("removes only synced receipts", async () => {
    const store = newStore();
    const key = await newKey();
    await enqueueEncryptedFieldCapture(store, draft(ALICE.toText()), key, ids(), 1);
    await expect(
      removeSubmittedFieldCapture(store, ALICE.toText(), "local-1"),
    ).rejects.toThrow("cannot be removed");

    const actor = actorWith({
      create_observation: async () => ({ Ok: observation("obs-1") }),
      submit_observation: async () => ({ Ok: observation("obs-1") }),
    });
    await syncFieldCapture(store, actor, ALICE.toText(), "local-1", 2, key);
    await removeSubmittedFieldCapture(store, ALICE.toText(), "local-1");
    expect(await store.get(ALICE.toText(), "local-1")).toBeNull();
  });
});

describe("field capture sync", () => {
  it("creates and submits with the keys persisted at enqueue time", async () => {
    const store = newStore();
    const key = await newKey();
    await enqueueEncryptedFieldCapture(store, draft(ALICE.toText()), key, ids(), 1);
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

    const result = await syncFieldCapture(store, actor, ALICE.toText(), "local-1", 2, key);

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
    const key = await newKey();
    await enqueueEncryptedFieldCapture(store, draft(ALICE.toText()), key, ids(), 1);
    let createCalls = 0;
    let fail = true;
    const actor = actorWith({
      create_observation: async (_input: unknown, idempotencyKey: string) => {
        createCalls += 1;
        expect(idempotencyKey).toBe("field-create-local-1");
        if (fail) throw new Error("network offline");
        return { Ok: observation("obs-1") };
      },
      submit_observation: async () => ({ Ok: observation("obs-1") }),
    });

    const failed = await syncFieldCapture(store, actor, ALICE.toText(), "local-1", 2, key);
    expect(failed.error).toBe("network offline");
    expect(failed.record).toMatchObject({ phase: "pending-create", attempts: 1 });

    fail = false;
    const retried = await syncFieldCapture(store, actor, ALICE.toText(), "local-1", 3, key);
    expect(retried.error).toBeNull();
    expect(retried.record).toMatchObject({ phase: "submitted", attempts: 2 });
    expect(createCalls).toBe(2);
    expect(await store.list(ALICE.toText())).toHaveLength(1);
  });

  it("resumes at submit when create succeeded but the submit response was lost", async () => {
    const store = newStore();
    const key = await newKey();
    await enqueueEncryptedFieldCapture(store, draft(ALICE.toText()), key, ids(), 1);
    let createCalls = 0;
    let submitCalls = 0;
    let failSubmit = true;
    const createdIds = new Set<string>();
    const actor = actorWith({
      create_observation: async (_input: unknown, idempotencyKey: string) => {
        createCalls += 1;
        const id = `obs-for-${idempotencyKey}`;
        createdIds.add(id);
        return { Ok: observation(id) };
      },
      submit_observation: async () => {
        submitCalls += 1;
        if (failSubmit) throw new Error("response lost");
        return { Ok: observation("obs-for-field-create-local-1") };
      },
    });

    const first = await syncFieldCapture(store, actor, ALICE.toText(), "local-1", 2, key);
    expect(first.record).toMatchObject({
      phase: "pending-submit",
      observationId: "obs-for-field-create-local-1",
      lastError: "response lost",
    });

    failSubmit = false;
    const second = await syncFieldCapture(store, actor, ALICE.toText(), "local-1", 3, key);
    expect(second.error).toBeNull();
    expect(second.record).toMatchObject({ phase: "submitted", attempts: 2 });
    expect(createCalls).toBe(1);
    expect(submitCalls).toBe(2);
    expect(createdIds).toEqual(new Set(["obs-for-field-create-local-1"]));
  });

  it("keeps a capture retryable when the final local receipt write fails", async () => {
    const store = newStore();
    const key = await newKey();
    await enqueueEncryptedFieldCapture(store, draft(ALICE.toText()), key, ids(), 1);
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

    const failed = await syncFieldCapture(store, actor, ALICE.toText(), "local-1", 2, key);
    expect(failed.error).toBe("local storage full");
    expect(failed.record.phase).toBe("pending-submit");
    expect((await store.get(ALICE.toText(), "local-1"))?.phase).toBe("pending-submit");

    store.put = originalPut;
    const retried = await syncFieldCapture(store, actor, ALICE.toText(), "local-1", 3, key);
    expect(retried.error).toBeNull();
    expect(retried.record.phase).toBe("submitted");
    expect(createCalls).toBe(1);
    expect(submitCalls).toBe(2);
  });

  it("stores only encrypted source and summary and decrypts them for sync", async () => {
    const key = await newKey();
    const store = newStore();
    const queued = await enqueueEncryptedFieldCapture(
      store,
      draft(ALICE.toText()),
      key,
      ids(),
      1,
    );
    expect(queued.source).toBeUndefined();
    expect(queued.publicSummary).toBeNull();
    expect(queued.encryptedPayload).toBeDefined();
    expect(queued.encryptedPayload!.ciphertext).not.toEqual(
      new TextEncoder().encode("field notebook"),
    );

    let sourceAtSync = "";
    let summaryAtSync: string | null = null;
    const actor = actorWith({
      create_observation: async (input: {
        source: string;
        public_summary: [] | [string];
      }) => {
        sourceAtSync = input.source;
        summaryAtSync = input.public_summary[0] ?? null;
        return { Ok: observation("obs-1") };
      },
      submit_observation: async () => ({ Ok: observation("obs-1") }),
    });

    const result = await syncFieldCapture(store, actor, ALICE.toText(), "local-1", 2, key);
    expect(result.error).toBeNull();
    expect(result.record.phase).toBe("submitted");
    expect(sourceAtSync).toBe("field notebook");
    expect(summaryAtSync).toBe("Approved summary");
  });

  it("refuses to sync an encrypted capture without the vault key", async () => {
    const key = await newKey();
    const store = newStore();
    await enqueueEncryptedFieldCapture(store, draft(ALICE.toText()), key, ids(), 1);
    const actor = actorWith({
      create_observation: async () => ({ Ok: observation("obs-1") }),
      submit_observation: async () => ({ Ok: observation("obs-1") }),
    });

    const result = await syncFieldCapture(store, actor, ALICE.toText(), "local-1");
    expect(result.error).toBe("Unlock the offline queue before syncing this capture.");
    expect(result.record).toMatchObject({ phase: "pending-create", attempts: 0 });
  });

  it("does not repeat a completed sync", async () => {
    const store = newStore();
    const key = await newKey();
    await enqueueEncryptedFieldCapture(store, draft(ALICE.toText()), key, ids(), 1);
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
    await syncFieldCapture(store, actor, ALICE.toText(), "local-1", 2, key);
    const replay = await syncFieldCapture(store, actor, ALICE.toText(), "local-1", 3, key);

    expect(replay.error).toBeNull();
    expect(replay.record).toMatchObject({ phase: "submitted", attempts: 1 });
    expect(calls).toBe(2);
  });

  it("syncs only the caller's pending captures and reports each result", async () => {
    const store = newStore();
    const key = await newKey();
    await enqueueEncryptedFieldCapture(store, draft(ALICE.toText()), key, ids("local-1"), 1);
    await enqueueEncryptedFieldCapture(store, draft(ALICE.toText()), key, ids("local-2"), 2);
    await enqueueEncryptedFieldCapture(store, draft(BOB.toText()), key, ids("local-bob"), 3);
    const actor = actorWith({
      create_observation: async (input: { farm_id: string }) => ({
        Ok: { ...observation(`obs-${input.farm_id}`), id: "obs-1" },
      }),
      submit_observation: async () => ({ Ok: observation("obs-1") }),
    });

    const results = await syncPendingFieldCaptures(store, actor, ALICE.toText(), key);
    expect(results).toHaveLength(2);
    expect(results.every((result) => result.error === null)).toBe(true);
    expect(
      (await store.list(ALICE.toText())).every((record) => record.phase === "submitted"),
    ).toBe(true);
    expect((await store.list(BOB.toText()))[0].phase).toBe("pending-create");
  });
});