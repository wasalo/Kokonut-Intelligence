import {
  ConsentStatus,
  DeviceStatus,
  SyncStatus,
  type ConsentInput,
  type ConsentRecord,
  type ConsentRevokeInput,
  type DeviceActionInput,
  type DeviceInput,
  type DeviceRegistration,
  type FieldAuditEntry,
  type FieldAuditPage,
  type FieldCanisterError,
  type KokonutFieldActor,
  type OfflineCapture,
  type SyncBatch,
  type SyncReceipt,
} from "@kokonut/icp-client";

import {
  idempotencyKeyForPayload,
  type IcpIdempotencyAttempt,
} from "../icpIdempotency";

export {
  ConsentStatus,
  DeviceStatus,
  SyncStatus,
};
export type {
  ConsentInput,
  ConsentRecord,
  ConsentRevokeInput,
  DeviceActionInput,
  DeviceInput,
  DeviceRegistration,
  FieldAuditEntry,
  FieldAuditPage,
  FieldCanisterError,
  OfflineCapture,
  SyncBatch,
  SyncReceipt,
};

export const FIELD_PAGE_SIZE = 100;
const MAX_PAGES = 100;

export class FieldErrorFailure extends Error {
  readonly field: FieldCanisterError;

  constructor(field: FieldCanisterError) {
    super(describeFieldError(field));
    this.name = "FieldErrorFailure";
    this.field = field;
  }
}

export function describeFieldError(error: FieldCanisterError): string {
  if ("InvalidInput" in error) return error.InvalidInput;
  if ("AnonymousCaller" in error) {
    return "Your ICP session is not authenticated. Sign in again.";
  }
  if ("NotFound" in error) {
    return "The field record was not found, or you do not have access to it.";
  }
  if ("AlreadyExists" in error) {
    return "A field record with that key already exists in this scope.";
  }
  if ("IdempotencyConflict" in error) {
    return "This request conflicts with an earlier one. Start a new attempt.";
  }
  return "The field canister could not complete the request. Try again.";
}

export function unwrapField<T>(
  result: { Ok: T } | { Err: FieldCanisterError },
): T {
  if ("Err" in result) throw new FieldErrorFailure(result.Err);
  return result.Ok;
}

async function collectByKey<T>(
  fetchPage: (after: string | null, limit: number) => Promise<T[]>,
  keyOf: (record: T) => string,
): Promise<T[]> {
  const records: T[] = [];
  const seen = new Set<string>();
  let after: string | null = null;
  for (let pageIndex = 0; pageIndex < MAX_PAGES; pageIndex += 1) {
    const page = await fetchPage(after, FIELD_PAGE_SIZE);
    records.push(...page);
    if (page.length < FIELD_PAGE_SIZE) return records;
    const next = keyOf(page[page.length - 1]!);
    if (next === "" || seen.has(next)) {
      throw new Error("The field canister returned a repeated pagination cursor.");
    }
    seen.add(next);
    after = next;
  }
  throw new Error("The field list exceeded the bounded page traversal limit.");
}

export async function listDevices(
  actor: KokonutFieldActor,
  organizationId: string,
  locationId: string,
): Promise<DeviceRegistration[]> {
  return collectByKey(
    async (after, limit) =>
      unwrapField(
        await actor.field_list_devices(organizationId, locationId, after, limit),
      ),
    (record) => record.device_id,
  );
}

export async function registerDevice(
  actor: KokonutFieldActor,
  input: DeviceInput,
  idempotencyKey: string,
): Promise<DeviceRegistration> {
  return unwrapField(await actor.field_register_device(input, idempotencyKey));
}

export async function decideDevice(
  actor: KokonutFieldActor,
  input: DeviceActionInput,
  action: "approve" | "revoke",
  idempotencyKey: string,
): Promise<DeviceRegistration> {
  const result =
    action === "approve"
      ? await actor.field_approve_device(input, idempotencyKey)
      : await actor.field_revoke_device(input, idempotencyKey);
  return unwrapField(result);
}

export async function listConsents(
  actor: KokonutFieldActor,
  organizationId: string,
  locationId: string,
): Promise<ConsentRecord[]> {
  return collectByKey(
    async (after, limit) =>
      unwrapField(
        await actor.field_list_consents(organizationId, locationId, after, limit),
      ),
    (record) => record.consent.consent_id,
  );
}

export async function createConsent(
  actor: KokonutFieldActor,
  input: ConsentInput,
  idempotencyKey: string,
): Promise<ConsentRecord> {
  return unwrapField(await actor.field_create_consent(input, idempotencyKey));
}

export async function revokeConsent(
  actor: KokonutFieldActor,
  input: ConsentRevokeInput,
  idempotencyKey: string,
): Promise<ConsentRecord> {
  return unwrapField(await actor.field_revoke_consent(input, idempotencyKey));
}

export async function syncBatch(
  actor: KokonutFieldActor,
  batch: SyncBatch,
  idempotencyKey: string,
): Promise<SyncReceipt[]> {
  return unwrapField(await actor.field_sync_batch(batch, idempotencyKey));
}

export async function listCaptures(
  actor: KokonutFieldActor,
  organizationId: string,
  locationId: string,
  deviceId: string,
): Promise<OfflineCapture[]> {
  return collectByKey(
    async (after, limit) =>
      unwrapField(
        await actor.field_list_captures(
          organizationId,
          locationId,
          deviceId,
          after,
          limit,
        ),
      ),
    (record) => record.capture_id,
  );
}

export async function listSyncReceipts(
  actor: KokonutFieldActor,
  organizationId: string,
  locationId: string,
  deviceId: string,
): Promise<SyncReceipt[]> {
  const receipts: SyncReceipt[] = [];
  const seen = new Set<string>();
  let after = 0n;
  for (let pageIndex = 0; pageIndex < MAX_PAGES; pageIndex += 1) {
    const page = unwrapField(
      await actor.field_list_sync_receipts(
        organizationId,
        locationId,
        deviceId,
        after,
        FIELD_PAGE_SIZE,
      ),
    );
    receipts.push(...page);
    if (page.length < FIELD_PAGE_SIZE) return receipts;
    const next = page.reduce(
      (maximum, receipt) => receipt.sequence > maximum ? receipt.sequence : maximum,
      after,
    );
    if (next <= after || seen.has(next.toString())) {
      throw new Error("The field canister returned a repeated sequence cursor.");
    }
    seen.add(next.toString());
    after = next;
  }
  throw new Error("The field receipt list exceeded the bounded page traversal limit.");
}

export async function listFieldAudit(
  actor: KokonutFieldActor,
  afterSequence: bigint | null = null,
  limit: number | null = 25,
): Promise<FieldAuditPage> {
  return unwrapField(await actor.field_list_audit(afterSequence, limit));
}

export type FieldAttempt = IcpIdempotencyAttempt;

export function fieldIdempotencyKey(
  previous: FieldAttempt | null,
  action: string,
  payload: unknown,
): FieldAttempt {
  return idempotencyKeyForPayload(previous, "field", action, payload);
}

export function isFieldDigest(value: string): boolean {
  return /^[0-9a-f]{64}$/.test(value);
}

export async function payloadDigest(value: string): Promise<string> {
  const bytes = new TextEncoder().encode(value);
  const digest = await globalThis.crypto.subtle.digest("SHA-256", bytes);
  return [...new Uint8Array(digest)]
    .map((byte) => byte.toString(16).padStart(2, "0"))
    .join("");
}

export function nextSequence(receipts: SyncReceipt[]): bigint {
  return receipts.reduce(
    (maximum, receipt) => receipt.sequence > maximum ? receipt.sequence : maximum,
    0n,
  ) + 1n;
}
