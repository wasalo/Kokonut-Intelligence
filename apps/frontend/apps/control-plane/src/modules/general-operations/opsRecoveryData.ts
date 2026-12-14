import {
  RecoveryAction,
  RecoveryRequestStatus,
  type BreakGlassInput,
  type BreakGlassRecord,
  type ControllerPolicy,
  type ControllerPolicyInput,
  type KokonutOpsActor,
  type OpsAuditEntry,
  type OpsAuditPage,
  type OpsCanisterError,
  type OwnershipTransferInput,
  type OwnershipTransferRecord,
} from "@kokonut/icp-client";

export {
  RecoveryAction,
  RecoveryRequestStatus,
};
export type {
  BreakGlassInput,
  BreakGlassRecord,
  ControllerPolicy,
  ControllerPolicyInput,
  OpsAuditEntry,
  OpsAuditPage,
  OpsCanisterError,
  OwnershipTransferInput,
  OwnershipTransferRecord,
};

export const OPS_PAGE_SIZE = 100;
const MAX_PAGES = 100;

export class OpsErrorFailure extends Error {
  readonly ops: OpsCanisterError;

  constructor(ops: OpsCanisterError) {
    super(describeOpsError(ops));
    this.name = "OpsErrorFailure";
    this.ops = ops;
  }
}

export function describeOpsError(error: OpsCanisterError): string {
  if ("InvalidInput" in error) return error.InvalidInput;
  if ("AnonymousCaller" in error) {
    return "Your ICP session is not authenticated. Sign in again.";
  }
  if ("NotFound" in error) {
    return "The recovery record was not found, or this principal is not a canister controller.";
  }
  if ("AlreadyExists" in error) {
    return "A recovery record with that key already exists.";
  }
  if ("IdempotencyConflict" in error) {
    return "This request conflicts with an earlier one. Start a new attempt.";
  }
  return "The ops canister could not complete the request. Try again.";
}

export function unwrapOps<T>(
  result: { Ok: T } | { Err: OpsCanisterError },
): T {
  if ("Err" in result) throw new OpsErrorFailure(result.Err);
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
    const page = await fetchPage(after, OPS_PAGE_SIZE);
    records.push(...page);
    if (page.length < OPS_PAGE_SIZE) return records;
    const next = keyOf(page[page.length - 1]!);
    if (next === "" || seen.has(next)) {
      throw new Error("The ops canister returned a repeated pagination cursor.");
    }
    seen.add(next);
    after = next;
  }
  throw new Error("The ops list exceeded the bounded page traversal limit.");
}

export async function listControllerPolicies(
  actor: KokonutOpsActor,
): Promise<ControllerPolicy[]> {
  return collectByKey(
    async (after, limit) =>
      unwrapOps(await actor.ops_list_controller_policies(after, limit)),
    (record) => record.policy_id,
  );
}

export async function createControllerPolicy(
  actor: KokonutOpsActor,
  input: ControllerPolicyInput,
  idempotencyKey: string,
): Promise<ControllerPolicy> {
  return unwrapOps(
    await actor.ops_create_controller_policy(input, idempotencyKey),
  );
}

export async function revokeControllerPolicy(
  actor: KokonutOpsActor,
  policyId: string,
  idempotencyKey: string,
): Promise<ControllerPolicy> {
  return unwrapOps(
    await actor.ops_revoke_controller_policy(policyId, idempotencyKey),
  );
}

export async function listBreakGlass(
  actor: KokonutOpsActor,
): Promise<BreakGlassRecord[]> {
  return collectByKey(
    async (after, limit) =>
      unwrapOps(await actor.ops_list_break_glass(after, limit)),
    (record) => record.request.request_id,
  );
}

export async function createBreakGlass(
  actor: KokonutOpsActor,
  input: BreakGlassInput,
  idempotencyKey: string,
): Promise<BreakGlassRecord> {
  return unwrapOps(await actor.ops_create_break_glass(input, idempotencyKey));
}

export async function decideBreakGlass(
  actor: KokonutOpsActor,
  requestId: string,
  action: "approve" | "reject" | "revoke",
  idempotencyKey: string,
): Promise<BreakGlassRecord> {
  const result =
    action === "approve"
      ? await actor.ops_approve_break_glass(requestId, idempotencyKey)
      : action === "reject"
        ? await actor.ops_reject_break_glass(requestId, idempotencyKey)
        : await actor.ops_revoke_break_glass(requestId, idempotencyKey);
  return unwrapOps(result);
}

export async function listOwnershipTransfers(
  actor: KokonutOpsActor,
): Promise<OwnershipTransferRecord[]> {
  return collectByKey(
    async (after, limit) =>
      unwrapOps(await actor.ops_list_ownership_transfers(after, limit)),
    (record) => record.request.transfer_id,
  );
}

export async function createOwnershipTransfer(
  actor: KokonutOpsActor,
  input: OwnershipTransferInput,
  idempotencyKey: string,
): Promise<OwnershipTransferRecord> {
  return unwrapOps(
    await actor.ops_create_ownership_transfer(input, idempotencyKey),
  );
}

export async function decideOwnershipTransfer(
  actor: KokonutOpsActor,
  transferId: string,
  action: "approve" | "reject",
  idempotencyKey: string,
): Promise<OwnershipTransferRecord> {
  const result =
    action === "approve"
      ? await actor.ops_approve_ownership_transfer(transferId, idempotencyKey)
      : await actor.ops_reject_ownership_transfer(transferId, idempotencyKey);
  return unwrapOps(result);
}

export async function listOpsAudit(
  actor: KokonutOpsActor,
  afterSequence: bigint | null = null,
  limit: number | null = 25,
): Promise<OpsAuditPage> {
  return unwrapOps(await actor.ops_list_audit(afterSequence, limit));
}

export interface OpsAttempt {
  fingerprint: string;
  key: string;
}

export function opsIdempotencyKey(
  previous: OpsAttempt | null,
  action: string,
  payload: unknown,
): OpsAttempt {
  const fingerprint = JSON.stringify(
    { action, payload },
    (_key, value: unknown) => (typeof value === "bigint" ? `${value}n` : value),
  );
  if (previous !== null && previous.fingerprint === fingerprint) return previous;
  return {
    fingerprint,
    key: `ops-recovery-${action}-${globalThis.crypto.randomUUID()}`,
  };
}

export function isReasonDigest(value: string): boolean {
  return /^[0-9a-f]{64}$/.test(value);
}

export function digestInput(value: string): string {
  return value.trim().toLowerCase();
}

export function parsePrincipals(value: string): string[] {
  return [
    ...new Set(
      value
        .split(/[\n,]/)
        .map((entry) => entry.trim())
        .filter((entry) => entry !== ""),
    ),
  ];
}

export function recoveryActionLabel(action: RecoveryAction): string {
  switch (action) {
    case RecoveryAction.ReadEvidence:
      return "Read evidence";
    case RecoveryAction.ReleaseEvidenceKey:
      return "Release evidence key";
    case RecoveryAction.TransferOwnership:
      return "Transfer ownership";
  }
}

export function isOpenStatus(status: RecoveryRequestStatus): boolean {
  return status === RecoveryRequestStatus.Requested;
}
