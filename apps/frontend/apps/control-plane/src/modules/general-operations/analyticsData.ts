import {
  ExportFormat,
  ExportStatus,
  ProjectionKind,
  ProjectionStatus,
  ProjectionVisibility,
  type AnalyticsAuditEntry,
  type AnalyticsAuditPage,
  type AnalyticsCanisterError,
  type ExportManifest,
  type ExportManifestInput,
  type KokonutAnalyticsActor,
  type Projection,
  type ProjectionInput,
  type ProjectionSourceDigest,
  type ProjectionTransitionInput,
  type PublicProjection,
  type ReconcileInput,
  type ReconciliationResult,
  type ReportSnapshot,
  type SnapshotInput,
} from "@kokonut/icp-client";

import {
  idempotencyKeyForPayload,
  type IcpIdempotencyAttempt,
} from "../icpIdempotency";

export {
  ExportFormat,
  ExportStatus,
  ProjectionKind,
  ProjectionStatus,
  ProjectionVisibility,
};
export type {
  AnalyticsAuditEntry,
  AnalyticsAuditPage,
  AnalyticsCanisterError,
  ExportManifest,
  ExportManifestInput,
  Projection,
  ProjectionInput,
  ProjectionSourceDigest,
  ProjectionTransitionInput,
  PublicProjection,
  ReconcileInput,
  ReconciliationResult,
  ReportSnapshot,
  SnapshotInput,
};

export const ANALYTICS_PAGE_SIZE = 100;
const MAX_PAGES = 100;

export class AnalyticsErrorFailure extends Error {
  readonly analytics: AnalyticsCanisterError;

  constructor(analytics: AnalyticsCanisterError) {
    super(describeAnalyticsError(analytics));
    this.name = "AnalyticsErrorFailure";
    this.analytics = analytics;
  }
}

export function describeAnalyticsError(error: AnalyticsCanisterError): string {
  if ("InvalidInput" in error) return error.InvalidInput;
  if ("AnonymousCaller" in error) {
    return "Your ICP session is not authenticated. Sign in again.";
  }
  if ("NotFound" in error) {
    return "The analytics record was not found, or you do not have access to it.";
  }
  if ("AlreadyExists" in error) {
    return "An analytics record with that key already exists in this scope.";
  }
  if ("IdempotencyConflict" in error) {
    return "This request conflicts with an earlier one. Start a new attempt.";
  }
  return "The analytics canister could not complete the request. Try again.";
}

export function unwrapAnalytics<T>(
  result: { Ok: T } | { Err: AnalyticsCanisterError },
): T {
  if ("Err" in result) throw new AnalyticsErrorFailure(result.Err);
  return result.Ok;
}

async function collectByKey<T>(
  fetchPage: (after: string | null, limit: number) => Promise<T[]>,
  keyOf: (record: T) => string,
): Promise<T[]> {
  const records: T[] = [];
  const seenCursors = new Set<string>();
  let after: string | null = null;
  for (let pageIndex = 0; pageIndex < MAX_PAGES; pageIndex += 1) {
    const page = await fetchPage(after, ANALYTICS_PAGE_SIZE);
    records.push(...page);
    if (page.length < ANALYTICS_PAGE_SIZE) return records;
    const next = keyOf(page[page.length - 1]!);
    if (next === "" || seenCursors.has(next)) {
      throw new Error("The analytics canister returned a repeated pagination cursor.");
    }
    seenCursors.add(next);
    after = next;
  }
  throw new Error("The analytics list exceeded the bounded page traversal limit.");
}

export async function listProjections(
  actor: KokonutAnalyticsActor,
  organizationId: string,
  locationId: string,
): Promise<Projection[]> {
  return collectByKey(
    async (after, limit) =>
      unwrapAnalytics(
        await actor.analytics_list_projections(
          organizationId,
          locationId,
          after,
          limit,
        ),
      ),
    (record) => record.projection_key,
  );
}

export async function getProjection(
  actor: KokonutAnalyticsActor,
  organizationId: string,
  locationId: string,
  projectionKey: string,
): Promise<Projection> {
  return unwrapAnalytics(
    await actor.analytics_get_projection(
      organizationId,
      locationId,
      projectionKey,
    ),
  );
}

export async function createProjection(
  actor: KokonutAnalyticsActor,
  input: ProjectionInput,
  idempotencyKey: string,
): Promise<Projection> {
  return unwrapAnalytics(
    await actor.analytics_create_projection(input, idempotencyKey),
  );
}

export type ProjectionAction = "verify" | "reject" | "publish" | "retract";

export function isSummaryProjectionKind(kind: ProjectionKind): boolean {
  return (
    kind === ProjectionKind.TrueCostStatementSummary ||
    kind === ProjectionKind.VerifiedMetricValuesSummary ||
    kind === ProjectionKind.HarvestLossSummary ||
    kind === ProjectionKind.TraceabilityBatchCertificateSummary ||
    kind === ProjectionKind.FormsCapitalSummary ||
    kind === ProjectionKind.WorkflowOutboxSummary ||
    kind === ProjectionKind.ProviderOperationsSummary
  );
}

export function locationReconciliationSourceLines(
  projections: Projection[],
  locationId: string,
): string {
  return projections
    .filter((projection) => projection.location_id === locationId)
    .map((projection) => `${projection.projection_key}=${projection.source_digest}`)
    .join("\n");
}

export async function transitionProjection(
  actor: KokonutAnalyticsActor,
  input: ProjectionTransitionInput,
  action: ProjectionAction,
  idempotencyKey: string,
): Promise<Projection> {
  const result =
    action === "verify"
      ? await actor.analytics_verify_projection(input, idempotencyKey)
      : action === "reject"
        ? await actor.analytics_reject_projection(input, idempotencyKey)
        : action === "publish"
          ? await actor.analytics_publish_projection(input, idempotencyKey)
          : await actor.analytics_retract_projection(input, idempotencyKey);
  return unwrapAnalytics(result);
}

export async function publicProjection(
  actor: KokonutAnalyticsActor,
  organizationId: string,
  projectionKey: string,
): Promise<PublicProjection | null> {
  return actor.analytics_public_projection(organizationId, projectionKey);
}

export async function listSnapshots(
  actor: KokonutAnalyticsActor,
  organizationId: string,
  projectionKey: string,
): Promise<ReportSnapshot[]> {
  return collectByKey(
    async (after, limit) =>
      unwrapAnalytics(
        await actor.analytics_list_snapshots(
          organizationId,
          projectionKey,
          after,
          limit,
        ),
      ),
    (record) => record.snapshot_key,
  );
}

export async function createSnapshot(
  actor: KokonutAnalyticsActor,
  input: SnapshotInput,
  idempotencyKey: string,
): Promise<ReportSnapshot> {
  return unwrapAnalytics(
    await actor.analytics_create_snapshot(input, idempotencyKey),
  );
}

export async function listExportManifests(
  actor: KokonutAnalyticsActor,
  organizationId: string,
  projectionKey: string,
): Promise<ExportManifest[]> {
  return collectByKey(
    async (after, limit) =>
      unwrapAnalytics(
        await actor.analytics_list_export_manifests(
          organizationId,
          projectionKey,
          after,
          limit,
        ),
      ),
    (record) => record.manifest_key,
  );
}

export async function createExportManifest(
  actor: KokonutAnalyticsActor,
  input: ExportManifestInput,
  idempotencyKey: string,
): Promise<ExportManifest> {
  return unwrapAnalytics(
    await actor.analytics_create_export_manifest(input, idempotencyKey),
  );
}

export async function reconcile(
  actor: KokonutAnalyticsActor,
  input: ReconcileInput,
): Promise<ReconciliationResult> {
  return unwrapAnalytics(await actor.analytics_reconcile(input));
}

export async function listAnalyticsAudit(
  actor: KokonutAnalyticsActor,
  afterSequence: bigint | null = null,
  limit: number | null = 25,
): Promise<AnalyticsAuditPage> {
  return unwrapAnalytics(
    await actor.analytics_list_audit(afterSequence, limit),
  );
}

export type AnalyticsAttempt = IcpIdempotencyAttempt;

export function analyticsIdempotencyKey(
  previous: AnalyticsAttempt | null,
  action: string,
  payload: unknown,
): AnalyticsAttempt {
  return idempotencyKeyForPayload(previous, "analytics", action, payload);
}

export function digestInput(value: string): string {
  return value.trim().toLowerCase();
}

export function isDigest(value: string): boolean {
  return /^[0-9a-f]{64}$/.test(value);
}

export function sourceDigestLines(value: string): ProjectionSourceDigest[] {
  return value
    .split("\n")
    .map((line) => line.trim())
    .filter((line) => line !== "")
    .map((line) => {
      const separator = line.includes("=") ? "=" : ",";
      const [projectionKey, sourceDigest, extra] = line
        .split(separator)
        .map((part) => part.trim());
      if (!projectionKey || !sourceDigest || extra !== undefined) {
        throw new Error(
          "Each source line must be projection_key=source_digest (or comma-separated).",
        );
      }
      if (!isDigest(sourceDigest)) {
        throw new Error(`Source digest for ${projectionKey} must be 64 hex characters.`);
      }
      return {
        projection_key: projectionKey,
        source_digest: sourceDigest.toLowerCase(),
      };
    });
}
