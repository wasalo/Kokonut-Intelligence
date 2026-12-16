import {
  type KokonutCoreActor,
  type KokonutProviderActor,
  type Lease,
  type OutboxEvent,
  type ProviderCanisterError,
  type ProviderConfigInput,
  type ProviderConfigRecord,
  type ProviderDispositionInput,
  type ProviderRequestInput,
  type ProviderRequestRecord,
  type WorkflowAdapterDispatch,
} from "@kokonut/icp-client";

import {
  collectPages,
  fromCandidOpt,
  REGISTRY_PAGE_SIZE,
  toCandidOpt,
  unwrap,
} from "./locationSetupData";
import {
  idempotencyKeyForPayload,
  type IcpIdempotencyAttempt,
} from "../icpIdempotency";

export {
  AdapterDeliveryState,
  HttpMethod,
  HumanDisposition,
  ProviderKind,
  ProviderOperation,
  ProviderRetryDecision,
} from "@kokonut/icp-client";
export type {
  OutboxEvent,
  OutboxStatus,
  ProviderCanisterError,
  ProviderConfig,
  ProviderConfigInput,
  ProviderConfigRecord,
  ProviderDispositionInput,
  ProviderHumanReview,
  ProviderRequest,
  ProviderRequestInput,
  ProviderRequestRecord,
  ProviderRequestSpec,
  ProviderResponse,
  SandboxResponse,
  WorkflowAdapterDispatch,
} from "@kokonut/icp-client";

export const PROVIDER_PAGE_SIZE = 100;
const MAX_PAGES = 100;

export class ProviderErrorFailure extends Error {
  readonly provider: ProviderCanisterError;

  constructor(error: ProviderCanisterError) {
    super(describeProviderError(error));
    this.name = "ProviderErrorFailure";
    this.provider = error;
  }
}

export function describeProviderError(error: ProviderCanisterError): string {
  if ("InvalidInput" in error) return error.InvalidInput;
  if ("AnonymousCaller" in error) {
    return "Your ICP session is not authenticated. Sign in again.";
  }
  if ("NotFound" in error) {
    return "The provider record was not found, or you do not have access to it.";
  }
  if ("AlreadyExists" in error) {
    return "A provider config with that provider id already exists.";
  }
  if ("IdempotencyConflict" in error) {
    return "This request conflicts with an earlier one. Start a new attempt.";
  }
  return "The provider canister could not complete the request. Try again.";
}

export function unwrapProvider<T>(
  result: { Ok: T } | { Err: ProviderCanisterError },
): T {
  if ("Err" in result) throw new ProviderErrorFailure(result.Err);
  return result.Ok;
}

async function collectProviderPages<T>(
  fetchPage: (after: string | null, limit: number) => Promise<T[]>,
  keyOf: (record: T) => string,
): Promise<T[]> {
  const records: T[] = [];
  const seen = new Set<string>();
  let after: string | null = null;
  for (let pageIndex = 0; pageIndex < MAX_PAGES; pageIndex += 1) {
    const page = await fetchPage(after, PROVIDER_PAGE_SIZE);
    records.push(...page);
    if (page.length < PROVIDER_PAGE_SIZE) return records;
    const next = keyOf(page[page.length - 1]!);
    if (next === "" || seen.has(next)) {
      throw new Error("The provider canister returned a repeated pagination cursor.");
    }
    seen.add(next);
    after = next;
  }
  throw new Error("The provider list exceeded the bounded page traversal limit.");
}

export async function listProviderConfigs(
  actor: KokonutProviderActor,
  organizationId: string,
  locationId: string,
): Promise<ProviderConfigRecord[]> {
  return collectProviderPages(
    async (after, limit) =>
      unwrapProvider(
        await actor.provider_list_configs(
          organizationId,
          locationId,
          after,
          limit,
        ),
      ),
    (record) => record.config.provider_id,
  );
}

export async function saveProviderConfig(
  actor: KokonutProviderActor,
  input: ProviderConfigInput,
  mode: "register" | "update",
  idempotencyKey: string,
): Promise<ProviderConfigRecord> {
  const result =
    mode === "register"
      ? await actor.provider_register_config(input, idempotencyKey)
      : await actor.provider_update_config(input, idempotencyKey);
  return unwrapProvider(result);
}

export async function listProviderRequests(
  actor: KokonutProviderActor,
  organizationId: string,
  locationId: string,
  providerId: string,
): Promise<ProviderRequestRecord[]> {
  const provider = providerId.trim();
  if (provider === "") return [];
  return collectProviderPages(
    async (after, limit) =>
      unwrapProvider(
        await actor.provider_list_requests(
          organizationId,
          locationId,
          provider,
          after,
          limit,
        ),
      ),
    (record) => record.request.idempotency_key,
  );
}

export async function submitProviderRequest(
  actor: KokonutProviderActor,
  input: ProviderRequestInput,
  idempotencyKey: string,
): Promise<ProviderRequestRecord> {
  return unwrapProvider(await actor.provider_submit_request(input, idempotencyKey));
}

export async function recordProviderDisposition(
  actor: KokonutProviderActor,
  input: ProviderDispositionInput,
  idempotencyKey: string,
): Promise<ProviderRequestRecord> {
  return unwrapProvider(
    await actor.provider_record_disposition(input, idempotencyKey),
  );
}

export async function listWorkflowOutbox(
  actor: KokonutCoreActor,
  organizationId: string,
): Promise<OutboxEvent[]> {
  return collectPages<OutboxEvent, string>(async (cursor) => {
    const page = unwrap(
      await actor.list_workflow_outbox(
        organizationId,
        toCandidOpt(cursor),
        toCandidOpt(REGISTRY_PAGE_SIZE),
      ),
    );
    return {
      entries: page.entries,
      next: fromCandidOpt(page.next_after_event_id),
    };
  });
}

export async function claimWorkflowOutbox(
  actor: KokonutCoreActor,
  organizationId: string,
  leaseOwner: string,
  leaseToken: string,
  leaseDurationNs: bigint,
  limit: number | null = null,
): Promise<OutboxEvent[]> {
  return unwrap(
    await actor.claim_workflow_outbox(
      organizationId,
      leaseOwner.trim(),
      leaseToken.trim(),
      leaseDurationNs,
      toCandidOpt(limit),
    ),
  );
}

export async function markWorkflowOutboxDelivered(
  actor: KokonutCoreActor,
  organizationId: string,
  eventId: string,
  leaseOwner: string,
  leaseToken: string,
  idempotencyKey: string,
): Promise<OutboxEvent> {
  return unwrap(
    await actor.mark_workflow_outbox_delivered(
      organizationId,
      eventId,
      leaseOwner,
      leaseToken,
      idempotencyKey,
    ),
  );
}

export async function markWorkflowOutboxFailed(
  actor: KokonutCoreActor,
  organizationId: string,
  eventId: string,
  leaseOwner: string,
  leaseToken: string,
  error: string,
  idempotencyKey: string,
): Promise<OutboxEvent> {
  return unwrap(
    await actor.mark_workflow_outbox_failed(
      organizationId,
      eventId,
      leaseOwner,
      leaseToken,
      error,
      idempotencyKey,
    ),
  );
}

export async function markWorkflowOutboxPoisoned(
  actor: KokonutCoreActor,
  organizationId: string,
  eventId: string,
  leaseOwner: string,
  leaseToken: string,
  reason: string,
  idempotencyKey: string,
): Promise<OutboxEvent> {
  return unwrap(
    await actor.mark_workflow_outbox_poisoned(
      organizationId,
      eventId,
      leaseOwner,
      leaseToken,
      reason,
      idempotencyKey,
    ),
  );
}

export async function markWorkflowOutboxRequiresHuman(
  actor: KokonutCoreActor,
  organizationId: string,
  eventId: string,
  leaseOwner: string,
  leaseToken: string,
  reason: string,
  idempotencyKey: string,
): Promise<OutboxEvent> {
  return unwrap(
    await actor.mark_workflow_outbox_requires_human(
      organizationId,
      eventId,
      leaseOwner,
      leaseToken,
      reason,
      idempotencyKey,
    ),
  );
}

export async function reclaimWorkflowOutboxLease(
  actor: KokonutCoreActor,
  organizationId: string,
  eventId: string,
  idempotencyKey: string,
): Promise<OutboxEvent> {
  return unwrap(
    await actor.reclaim_workflow_outbox_lease(
      organizationId,
      eventId,
      idempotencyKey,
    ),
  );
}

export async function discardWorkflowOutboxEvent(
  actor: KokonutCoreActor,
  organizationId: string,
  eventId: string,
  reason: string,
  idempotencyKey: string,
): Promise<OutboxEvent> {
  return unwrap(
    await actor.discard_workflow_outbox_event(
      organizationId,
      eventId,
      reason,
      idempotencyKey,
    ),
  );
}

export async function replayWorkflowOutboxEvent(
  actor: KokonutCoreActor,
  organizationId: string,
  eventId: string,
  reason: string,
  idempotencyKey: string,
): Promise<OutboxEvent> {
  return unwrap(
    await actor.replay_workflow_outbox_event(
      organizationId,
      eventId,
      reason,
      idempotencyKey,
    ),
  );
}

export async function dispatchWorkflowOutboxOnce(
  actor: KokonutCoreActor,
  organizationId: string,
  leaseOwner: string,
  leaseToken: string,
  leaseDurationNs: bigint,
): Promise<WorkflowAdapterDispatch> {
  return unwrap(
    await actor.dispatch_workflow_outbox_once(
      organizationId,
      leaseOwner.trim(),
      leaseToken.trim(),
      leaseDurationNs,
    ),
  );
}

export function outboxStatusKey(event: OutboxEvent): string {
  return Object.keys(event.status)[0] ?? "Unknown";
}

export function outboxLease(event: OutboxEvent): Lease | null {
  return event.lease.length === 0 ? null : event.lease[0]!;
}

export function variantKey(value: object): string {
  return Object.keys(value)[0] ?? "Unknown";
}

export function defensivelyOptional(
  value: [] | [string] | undefined,
): string | undefined {
  return value && value.length > 0 ? value[0] : undefined;
}

export function isDigest(value: string): boolean {
  return /^[0-9a-f]{64}$/i.test(value.trim());
}

export function parseHeaderNames(value: string): string[] {
  return value
    .split(/[\n,]/)
    .map((header) => header.trim())
    .filter((header) => header !== "");
}

export function parseLeaseDurationSeconds(value: string): bigint {
  const seconds = Number(value.trim());
  if (!Number.isFinite(seconds) || !Number.isInteger(seconds) || seconds <= 0) {
    throw new Error("Lease duration must be a positive whole number of seconds.");
  }
  return BigInt(seconds) * 1_000_000_000n;
}

export type ProviderAttempt = IcpIdempotencyAttempt;

export function providerIdempotencyKey(
  previous: ProviderAttempt | null,
  namespace: "provider" | "workflow",
  action: string,
  payload: unknown,
): ProviderAttempt {
  return idempotencyKeyForPayload(previous, namespace, action, payload);
}
