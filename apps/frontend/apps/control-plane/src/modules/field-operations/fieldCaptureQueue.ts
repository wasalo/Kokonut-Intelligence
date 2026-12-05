import type { KokonutCoreActor } from "@kokonut/icp-client";

import { createObservation, submitObservation, type ObservationDraftFields } from "../general-operations/observationData";

const DATABASE_NAME = "kokonut-icp-field-capture";
const DATABASE_VERSION = 1;
const STORE_NAME = "captures";

export type FieldCapturePhase = "pending-create" | "pending-submit" | "submitted";

/// A durable local intent to create and submit one observation.
///
/// The create and submit idempotency keys are generated once, when the capture
/// is queued. They survive reloads and retries, so an ambiguous network failure
/// cannot create a second record. The source is a short field reference; media
/// and encrypted payload protocols are deliberately not in this slice.
export interface FieldCaptureRecord {
  principal: string;
  localId: string;
  organizationId: string;
  locationId: string;
  farmId: string;
  source: string;
  capturedAtNs: bigint;
  publicConsent: boolean;
  publicSummary: string | null;
  createKey: string;
  submitKey: string;
  phase: FieldCapturePhase;
  observationId: string | null;
  attempts: number;
  lastError: string | null;
  createdAtMs: number;
  updatedAtMs: number;
}

export interface FieldCaptureDraft {
  principal: string;
  organizationId: string;
  locationId: string;
  farmId: string;
  fields: ObservationDraftFields;
}

export interface FieldCaptureIds {
  localId: string;
  createKey: string;
  submitKey: string;
}

export interface FieldCaptureStore {
  put(record: FieldCaptureRecord): Promise<void>;
  get(principal: string, localId: string): Promise<FieldCaptureRecord | null>;
  list(principal: string): Promise<FieldCaptureRecord[]>;
  delete(principal: string, localId: string): Promise<void>;
}

function requestResult<T>(request: IDBRequest<T>): Promise<T> {
  return new Promise((resolve, reject) => {
    request.onsuccess = () => resolve(request.result);
    request.onerror = () => reject(request.error ?? new Error("IndexedDB request failed."));
  });
}

function transactionDone(transaction: IDBTransaction): Promise<void> {
  return new Promise((resolve, reject) => {
    transaction.oncomplete = () => resolve();
    transaction.onabort = () =>
      reject(transaction.error ?? new Error("IndexedDB transaction was aborted."));
    transaction.onerror = () =>
      reject(transaction.error ?? new Error("IndexedDB transaction failed."));
  });
}

/// IndexedDB-backed queue. Records are keyed by [principal, localId], so a
/// different Internet Identity principal on the same browser cannot list or
/// sync another principal's captures.
export class IndexedDbFieldCaptureStore implements FieldCaptureStore {
  private database: Promise<IDBDatabase> | null = null;

  constructor(
    private readonly factory: IDBFactory = globalThis.indexedDB,
    private readonly databaseName: string = DATABASE_NAME,
  ) {}

  private open(): Promise<IDBDatabase> {
    if (this.database !== null) {
      return this.database;
    }
    this.database = new Promise((resolve, reject) => {
      const request = this.factory.open(this.databaseName, DATABASE_VERSION);
      request.onupgradeneeded = () => {
        const database = request.result;
        if (!database.objectStoreNames.contains(STORE_NAME)) {
          const store = database.createObjectStore(STORE_NAME, {
            keyPath: ["principal", "localId"],
          });
          store.createIndex("by_principal", "principal", { unique: false });
        }
      };
      request.onsuccess = () => resolve(request.result);
      request.onerror = () => reject(request.error ?? new Error("IndexedDB open failed."));
    });
    return this.database;
  }

  async put(record: FieldCaptureRecord): Promise<void> {
    const database = await this.open();
    const transaction = database.transaction(STORE_NAME, "readwrite");
    transaction.objectStore(STORE_NAME).put(record);
    await transactionDone(transaction);
  }

  async get(principal: string, localId: string): Promise<FieldCaptureRecord | null> {
    const database = await this.open();
    const transaction = database.transaction(STORE_NAME, "readonly");
    const record = await requestResult<FieldCaptureRecord | undefined>(
      transaction.objectStore(STORE_NAME).get([principal, localId]),
    );
    return record ?? null;
  }

  async list(principal: string): Promise<FieldCaptureRecord[]> {
    const database = await this.open();
    const transaction = database.transaction(STORE_NAME, "readonly");
    const records = await requestResult<FieldCaptureRecord[]>(
      transaction.objectStore(STORE_NAME).index("by_principal").getAll(principal),
    );
    return records.sort(
      (left, right) => left.createdAtMs - right.createdAtMs || left.localId.localeCompare(right.localId),
    );
  }

  async delete(principal: string, localId: string): Promise<void> {
    const database = await this.open();
    const transaction = database.transaction(STORE_NAME, "readwrite");
    transaction.objectStore(STORE_NAME).delete([principal, localId]);
    await transactionDone(transaction);
  }
}

export function newFieldCaptureIds(): FieldCaptureIds {
  const localId = globalThis.crypto.randomUUID();
  return {
    localId,
    createKey: `field-create-${localId}`,
    submitKey: `field-submit-${localId}`,
  };
}

export async function enqueueFieldCapture(
  store: FieldCaptureStore,
  draft: FieldCaptureDraft,
  ids: FieldCaptureIds = newFieldCaptureIds(),
  nowMs: number = Date.now(),
): Promise<FieldCaptureRecord> {
  if (draft.principal.trim() === "") {
    throw new Error("An Internet Identity principal is required to queue a capture.");
  }
  const record: FieldCaptureRecord = {
    principal: draft.principal,
    localId: ids.localId,
    organizationId: draft.organizationId,
    locationId: draft.locationId,
    farmId: draft.farmId,
    source: draft.fields.source.trim(),
    capturedAtNs: draft.fields.capturedAtNs,
    publicConsent: draft.fields.publicConsent,
    publicSummary: draft.fields.publicConsent ? draft.fields.publicSummary?.trim() || null : null,
    createKey: ids.createKey,
    submitKey: ids.submitKey,
    phase: "pending-create",
    observationId: null,
    attempts: 0,
    lastError: null,
    createdAtMs: nowMs,
    updatedAtMs: nowMs,
  };
  await store.put(record);
  return record;
}

function errorMessage(error: unknown): string {
  return error instanceof Error ? error.message : "The capture could not be synced.";
}

function draftFromRecord(record: FieldCaptureRecord): ObservationDraftFields {
  return {
    source: record.source,
    capturedAtNs: record.capturedAtNs,
    publicConsent: record.publicConsent,
    publicSummary: record.publicSummary,
  };
}

export interface FieldCaptureSyncResult {
  record: FieldCaptureRecord;
  error: string | null;
}

/// Sync one durable capture. A failure leaves the record in its current phase
/// with the same idempotency keys, so the caller can retry without a
/// duplicate. A successful create advances to pending-submit even when the
/// submit call itself fails; the next attempt resumes at the submit boundary.
export async function syncFieldCapture(
  store: FieldCaptureStore,
  actor: KokonutCoreActor,
  principal: string,
  localId: string,
  nowMs: number = Date.now(),
): Promise<FieldCaptureSyncResult> {
  const existing = await store.get(principal, localId);
  if (existing === null) {
    throw new Error("The field capture does not exist for this principal.");
  }
  if (existing.phase === "submitted") {
    return { record: existing, error: null };
  }

  let record: FieldCaptureRecord = {
    ...existing,
    attempts: existing.attempts + 1,
    updatedAtMs: nowMs,
  };

  try {
    if (record.phase === "pending-create") {
      const created = await createObservation(
        actor,
        record.organizationId,
        record.locationId,
        record.farmId,
        draftFromRecord(record),
        record.createKey,
      );
      record = {
        ...record,
        phase: "pending-submit",
        observationId: created.id,
        lastError: null,
        updatedAtMs: nowMs,
      };
      await store.put(record);
    }

    if (record.observationId === null) {
      throw new Error("The capture has no observation id to submit.");
    }
    await submitObservation(
      actor,
      record.organizationId,
      record.observationId,
      record.submitKey,
    );
    const submitted: FieldCaptureRecord = {
      ...record,
      phase: "submitted",
      lastError: null,
      updatedAtMs: nowMs,
    };
    await store.put(submitted);
    return { record: submitted, error: null };
  } catch (error) {
    // `record` is still pending-submit here, even if the submit call reached
    // the canister. The retry uses the same key and is safe.
    record = {
      ...record,
      lastError: errorMessage(error),
      updatedAtMs: nowMs,
    };
    await store.put(record);
    return { record, error: record.lastError };
  }
}

export async function syncPendingFieldCaptures(
  store: FieldCaptureStore,
  actor: KokonutCoreActor,
  principal: string,
): Promise<FieldCaptureSyncResult[]> {
  const records = await store.list(principal);
  const results: FieldCaptureSyncResult[] = [];
  for (const record of records) {
    if (record.phase !== "submitted") {
      results.push(await syncFieldCapture(store, actor, principal, record.localId));
    }
  }
  return results;
}

/// Only a synced receipt may be removed. A pending capture is the only local
/// copy of its idempotency keys, so deleting it could allow a duplicate on a
/// later retry.
export async function removeSubmittedFieldCapture(
  store: FieldCaptureStore,
  principal: string,
  localId: string,
): Promise<void> {
  const record = await store.get(principal, localId);
  if (record === null) {
    return;
  }
  if (record.phase !== "submitted") {
    throw new Error("A pending field capture cannot be removed before it syncs.");
  }
  await store.delete(principal, localId);
}
