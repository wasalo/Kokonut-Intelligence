import {
  ImportApprovalStatus,
  ImportRecordStatus,
  type ImportApplyInput,
  type ImportDecisionInput,
  type ImportDryRunInput,
  type ImportDryRunRecord,
  type ImportErrorCanister,
  type ImportExecutionRecord,
  type ImportMapping,
  type ImportPlanInput,
  type ImportPlanRecord,
  type ImportRecord,
  type ImportRollbackInput,
  type ImportSource,
  type ImportTargetReceipt,
  type ImportTombstone,
  type KokonutImportActor,
  type TargetIdentity,
} from "@kokonut/icp-client";

import {
  idempotencyKeyForPayload,
  type IcpIdempotencyAttempt,
} from "../icpIdempotency";

export {
  ImportApprovalStatus,
  ImportRecordStatus,
};
export type {
  ImportApplyInput,
  ImportDecisionInput,
  ImportDryRunInput,
  ImportDryRunRecord,
  ImportErrorCanister,
  ImportExecutionRecord,
  ImportMapping,
  ImportPlanInput,
  ImportPlanRecord,
  ImportRecord,
  ImportRollbackInput,
  ImportSource,
  ImportTargetReceipt,
  ImportTombstone,
  TargetIdentity,
};

export const IMPORT_PAGE_SIZE = 100;
const MAX_PAGES = 100;

export class ImportErrorFailure extends Error {
  readonly import: ImportErrorCanister;

  constructor(error: ImportErrorCanister) {
    super(describeImportError(error));
    this.name = "ImportErrorFailure";
    this.import = error;
  }
}

export function describeImportError(error: ImportErrorCanister): string {
  if ("InvalidInput" in error) return error.InvalidInput;
  if ("AnonymousCaller" in error) {
    return "Your ICP session is not authenticated. Sign in again.";
  }
  if ("NotFound" in error) {
    return "The import record was not found, or you do not have access to it.";
  }
  if ("AlreadyExists" in error) {
    return "An import record with that key already exists.";
  }
  if ("IdempotencyConflict" in error) {
    return "This request conflicts with an earlier one. Start a new attempt.";
  }
  return "The import canister could not complete the request. Try again.";
}

export function unwrapImport<T>(
  result: { Ok: T } | { Err: ImportErrorCanister },
): T {
  if ("Err" in result) throw new ImportErrorFailure(result.Err);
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
    const page = await fetchPage(after, IMPORT_PAGE_SIZE);
    records.push(...page);
    if (page.length < IMPORT_PAGE_SIZE) return records;
    const next = keyOf(page[page.length - 1]!);
    if (next === "" || seen.has(next)) {
      throw new Error("The import canister returned a repeated pagination cursor.");
    }
    seen.add(next);
    after = next;
  }
  throw new Error("The import list exceeded the bounded page traversal limit.");
}

export async function listPlans(
  actor: KokonutImportActor,
  organizationId: string,
  locationId: string,
): Promise<ImportPlanRecord[]> {
  return collectByKey(
    async (after, limit) =>
      unwrapImport(
        await actor.import_list_plans(organizationId, locationId, after, limit),
      ),
    (record) => record.plan.plan_key,
  );
}

export async function createPlan(
  actor: KokonutImportActor,
  input: ImportPlanInput,
  idempotencyKey: string,
): Promise<ImportPlanRecord> {
  return unwrapImport(await actor.import_create_plan(input, idempotencyKey));
}

export async function dryRun(
  actor: KokonutImportActor,
  input: ImportDryRunInput,
  idempotencyKey: string,
): Promise<ImportDryRunRecord> {
  return unwrapImport(await actor.import_dry_run(input, idempotencyKey));
}

export async function decidePlan(
  actor: KokonutImportActor,
  input: ImportDecisionInput,
  action: "approve" | "reject",
  idempotencyKey: string,
): Promise<ImportPlanRecord> {
  const result =
    action === "approve"
      ? await actor.import_approve_plan(input, idempotencyKey)
      : await actor.import_reject_plan(input, idempotencyKey);
  return unwrapImport(result);
}

export async function applyImport(
  actor: KokonutImportActor,
  input: ImportApplyInput,
  idempotencyKey: string,
): Promise<ImportExecutionRecord> {
  return unwrapImport(await actor.import_apply(input, idempotencyKey));
}

export async function listExecutions(
  actor: KokonutImportActor,
  organizationId: string,
  locationId: string,
): Promise<ImportExecutionRecord[]> {
  return collectByKey(
    async (after, limit) =>
      unwrapImport(
        await actor.import_list_executions(
          organizationId,
          locationId,
          after,
          limit,
        ),
      ),
    (record) => record.plan_key,
  );
}

export async function rollbackImport(
  actor: KokonutImportActor,
  input: ImportRollbackInput,
  idempotencyKey: string,
): Promise<ImportExecutionRecord> {
  return unwrapImport(await actor.import_rollback(input, idempotencyKey));
}

export async function listTombstones(
  actor: KokonutImportActor,
  organizationId: string,
  locationId: string,
  planKey: string,
): Promise<ImportTombstone[]> {
  return collectByKey(
    async (after, limit) =>
      unwrapImport(
        await actor.import_list_tombstones(
          organizationId,
          locationId,
          planKey,
          after,
          limit,
        ),
      ),
    (record) => record.record_key,
  );
}

export type ImportAttempt = IcpIdempotencyAttempt;

export function importIdempotencyKey(
  previous: ImportAttempt | null,
  action: string,
  payload: unknown,
): ImportAttempt {
  return idempotencyKeyForPayload(previous, "import", action, payload);
}

export function isDigest(value: string): boolean {
  return /^[0-9a-f]{64}$/.test(value);
}

function fields(line: string, expected: number, label: string): string[] {
  const parts = line.split("|").map((part) => part.trim());
  if (parts.length !== expected || parts.some((part) => part === "")) {
    throw new Error(`${label} lines must have ${expected} non-empty fields.`);
  }
  return parts;
}

function lines(value: string): string[] {
  return value
    .split("\n")
    .map((line) => line.trim())
    .filter((line) => line !== "");
}

export function parseMappings(value: string): ImportMapping[] {
  return lines(value).map((line) => {
    const [mappingKey, sourceKind, sourceId, targetKind, targetId] = fields(
      line,
      5,
      "Mapping",
    );
    return {
      mapping_key: mappingKey!,
      source_kind: sourceKind!,
      source_id: sourceId!,
      target_kind: targetKind!,
      target_id: targetId!,
    };
  });
}

export function parseRecords(value: string): ImportRecord[] {
  return lines(value).map((line) => {
    const [recordKey, sourceKind, sourceId, targetKind, payloadDigest, sourceVersion] =
      fields(line, 6, "Record");
    const version = Number(sourceVersion);
    if (!Number.isInteger(version) || version < 1) {
      throw new Error("Record source_version must be a positive integer.");
    }
    if (!isDigest(payloadDigest!.toLowerCase())) {
      throw new Error(`Record ${recordKey} payload digest must be 64 hex characters.`);
    }
    return {
      record_key: recordKey!,
      source_kind: sourceKind!,
      source_id: sourceId!,
      target_kind: targetKind!,
      payload_digest: payloadDigest!.toLowerCase(),
      source_version: version,
    };
  });
}

export function parseTargetIdentities(value: string): TargetIdentity[] {
  return lines(value).map((line) => {
    const [targetKind, targetId] = fields(line, 2, "Existing target");
    return { target_kind: targetKind!, target_id: targetId! };
  });
}

export function parseTargetReceipts(value: string): ImportTargetReceipt[] {
  return lines(value).map((line) => {
    const [recordKey, targetKind, targetId, payloadDigest, idempotencyKey] = fields(
      line,
      5,
      "Target receipt",
    );
    if (!isDigest(payloadDigest!.toLowerCase())) {
      throw new Error(`Receipt ${recordKey} payload digest must be 64 hex characters.`);
    }
    return {
      record_key: recordKey!,
      target_kind: targetKind!,
      target_id: targetId!,
      payload_digest: payloadDigest!.toLowerCase(),
      idempotency_key: idempotencyKey!,
    };
  });
}
