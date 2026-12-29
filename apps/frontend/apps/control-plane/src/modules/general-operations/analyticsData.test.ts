import { describe, expect, it } from "vitest";

import {
  ExportFormat,
  ExportStatus,
  ProjectionKind,
  ProjectionStatus,
  ProjectionVisibility,
  type KokonutAnalyticsActor,
  type Projection,
  type PublicProjection,
} from "@kokonut/icp-client";

import {
  analyticsIdempotencyKey,
  createProjection,
  describeAnalyticsError,
  isSummaryProjectionKind,
  listProjections,
  locationReconciliationSourceLines,
  publicProjection,
  sourceDigestLines,
  transitionProjection,
  unwrapAnalytics,
  AnalyticsErrorFailure,
} from "./analyticsData";

const HASH_A = "a".repeat(64);
const HASH_B = "b".repeat(64);

function ok<T>(value: T): { Ok: T } {
  return { Ok: value };
}

function projection(index: number): Projection {
  return {
    projection_key: `projection-${index}`,
    organization_id: "org-1",
    location_id: "location-1",
    kind: ProjectionKind.FarmSummary,
    visibility: ProjectionVisibility.Private,
    source_digest: HASH_A,
    payload_digest: HASH_B,
    public_summary: undefined,
    public_consent: false,
    status: ProjectionStatus.Draft,
    created_by: "creator",
    reviewed_by: undefined,
    review_reason: undefined,
    created_at_ns: 1n,
    updated_at_ns: 1n,
  };
}

const publicResult: PublicProjection = {
  projection_key: "projection-1",
  organization_id: "org-1",
  location_id: "location-1",
  kind: ProjectionKind.ImpactSummary,
  source_digest: HASH_A,
  payload_digest: HASH_B,
  public_summary: "Public summary only.",
  published_at_ns: 2n,
};

describe("analyticsData typed client", () => {
  it("unwraps closed canister errors without losing their meaning", () => {
    expect(unwrapAnalytics(ok(42))).toBe(42);
    const invalid = { __kind__: "InvalidInput", InvalidInput: "bad digest" } as const;
    expect(() => unwrapAnalytics({ Err: invalid })).toThrow(AnalyticsErrorFailure);
    expect(describeAnalyticsError(invalid)).toBe("bad digest");
    expect(
      describeAnalyticsError({ __kind__: "NotFound", NotFound: null }),
    ).toContain("not found");
    expect(
      describeAnalyticsError({
        __kind__: "IdempotencyConflict",
        IdempotencyConflict: null,
      }),
    ).toContain("conflicts");
  });

  it("forwards projection input with its idempotency key", async () => {
    let received: { input: unknown; key: string } | null = null;
    const input = {
      organization_id: "org-1",
      location_id: "location-1",
      projection_key: "projection-1",
      kind: ProjectionKind.FarmSummary,
      visibility: ProjectionVisibility.Private,
      source_digest: HASH_A,
      payload_digest: HASH_B,
      public_summary: undefined,
      public_consent: false,
    };
    const actor = {
      analytics_create_projection: (value: unknown, key: string) => {
        received = { input: value, key };
        return Promise.resolve(ok(projection(1)));
      },
    } as unknown as KokonutAnalyticsActor;
    await expect(
      createProjection(actor, input, "analytics-key-0001"),
    ).resolves.toEqual(projection(1));
    expect(received).toEqual({ input, key: "analytics-key-0001" });
  });

  it("follows stable cursors across bounded pages", async () => {
    const calls: Array<{ after: string | null; limit: number | null }> = [];
    const actor = {
      analytics_list_projections: (
        _organization: string,
        _location: string,
        after: string | null,
        limit: number | null,
      ) => {
        calls.push({ after, limit });
        if (calls.length === 1) {
          return Promise.resolve(
            ok(Array.from({ length: 100 }, (_, index) => projection(index))),
          );
        }
        return Promise.resolve(ok([projection(100)]));
      },
    } as unknown as KokonutAnalyticsActor;
    const records = await listProjections(actor, "org-1", "location-1");
    expect(records).toHaveLength(101);
    expect(calls).toEqual([
      { after: null, limit: 100 },
      { after: "projection-99", limit: 100 },
    ]);
  });

  it("routes verify, reject, publish and retract actions", async () => {
    const calls: string[] = [];
    const actor = {
      analytics_verify_projection: () => {
        calls.push("verify");
        return Promise.resolve(ok(projection(1)));
      },
      analytics_reject_projection: () => {
        calls.push("reject");
        return Promise.resolve(ok(projection(1)));
      },
      analytics_publish_projection: () => {
        calls.push("publish");
        return Promise.resolve(ok(projection(1)));
      },
      analytics_retract_projection: () => {
        calls.push("retract");
        return Promise.resolve(ok(projection(1)));
      },
    } as unknown as KokonutAnalyticsActor;
    const input = {
      organization_id: "org-1",
      projection_key: "projection-1",
      reason: "independent review",
    };
    await transitionProjection(actor, input, "verify", "key-verify-0001");
    await transitionProjection(actor, input, "reject", "key-reject-0001");
    await transitionProjection(actor, input, "publish", "key-publish-0001");
    await transitionProjection(actor, input, "retract", "key-retract-0001");
    expect(calls).toEqual(["verify", "reject", "publish", "retract"]);
  });

  it("identifies only the seven summary projection kinds", () => {
    expect(isSummaryProjectionKind(ProjectionKind.TrueCostStatementSummary)).toBe(true);
    expect(isSummaryProjectionKind(ProjectionKind.VerifiedMetricValuesSummary)).toBe(true);
    expect(isSummaryProjectionKind(ProjectionKind.HarvestLossSummary)).toBe(true);
    expect(isSummaryProjectionKind(ProjectionKind.TraceabilityBatchCertificateSummary)).toBe(true);
    expect(isSummaryProjectionKind(ProjectionKind.FormsCapitalSummary)).toBe(true);
    expect(isSummaryProjectionKind(ProjectionKind.WorkflowOutboxSummary)).toBe(true);
    expect(isSummaryProjectionKind(ProjectionKind.ProviderOperationsSummary)).toBe(true);
    expect(isSummaryProjectionKind(ProjectionKind.ImpactSummary)).toBe(false);
    expect(isSummaryProjectionKind(ProjectionKind.PartnerReport)).toBe(false);
  });

  it("returns only the public allowlist and preserves a null result", async () => {
    const actor = {
      analytics_public_projection: () => Promise.resolve(publicResult),
    } as unknown as KokonutAnalyticsActor;
    await expect(
      publicProjection(actor, "org-1", "projection-1"),
    ).resolves.toEqual(publicResult);
    const empty = {
      analytics_public_projection: () => Promise.resolve(null),
    } as unknown as KokonutAnalyticsActor;
    await expect(publicProjection(empty, "org-1", "missing")).resolves.toBeNull();
  });

  it("fills reconciliation only from projections in the selected location", () => {
    const selected = projection(1);
    const orgScoped = {
      ...projection(2),
      location_id: undefined,
      projection_key: "workflow-summary-org",
    };
    const otherLocation = {
      ...projection(3),
      location_id: "location-2",
      projection_key: "other-location",
    };
    expect(
      locationReconciliationSourceLines(
        [selected, orgScoped, otherLocation],
        "location-1",
      ),
    ).toBe(`projection-1=${HASH_A}`);
  });

  it("parses bounded reconciliation source lines", () => {
    expect(
      sourceDigestLines(`projection-1=${HASH_A}\nprojection-2, ${HASH_B}`),
    ).toEqual([
      { projection_key: "projection-1", source_digest: HASH_A },
      { projection_key: "projection-2", source_digest: HASH_B },
    ]);
    expect(() => sourceDigestLines("projection-1=not-a-digest")).toThrow(
      "64 hex",
    );
    expect(() => sourceDigestLines("missing-separator")).toThrow("must be");
  });

  it("reuses idempotency keys only for the same analytics payload", () => {
    const first = analyticsIdempotencyKey(null, "projection-create", {
      projection_key: "projection-1",
      count: 1n,
    });
    expect(
      analyticsIdempotencyKey(first, "projection-create", {
        projection_key: "projection-1",
        count: 1n,
      }),
    ).toBe(first);
    expect(
      analyticsIdempotencyKey(first, "projection-create", {
        projection_key: "projection-1",
        count: 2n,
      }).key,
    ).not.toBe(first.key);
    expect(first.key).toMatch(/^analytics-projection-create-/);
  });
});

// Compile-time guards for the enum values used by form selects.
const _formats: ExportFormat[] = [ExportFormat.Json, ExportFormat.Csv];
const _statuses: ExportStatus[] = [ExportStatus.Ready];
void _formats;
void _statuses;
