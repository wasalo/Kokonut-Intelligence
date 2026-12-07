import { Principal } from "@icp-sdk/core/principal";
import { describe, expect, it } from "vitest";

import type {
  KokonutCoreActor,
  MetricDefinition,
  MetricValue,
  PublicMetricValue,
} from "@kokonut/icp-client";

import {
  computeMetric,
  formatScaledMetricValue,
  getPublicMetricValue,
  listMetricDefinitions,
  listMetricValues,
  metricRequestFingerprint,
  verifyMetricValue,
  type MetricComputationFields,
} from "./metricData";

const ALICE = Principal.selfAuthenticating(new Uint8Array([1]));
const BOB = Principal.selfAuthenticating(new Uint8Array([2]));

function actorWith(overrides: Record<string, unknown>): KokonutCoreActor {
  return overrides as unknown as KokonutCoreActor;
}

const definition: MetricDefinition = {
  metric_key: "loss_rate_pct",
  version: 1,
  formula: { LossRatePct: null },
  display_name: "Loss rate",
  unit: { Percent: null },
  scale: 2,
  active: true,
};

function metricValue(id: string): MetricValue {
  return {
    id,
    organization_id: "org-1",
    location_id: "loc-1",
    metric_key: "loss_rate_pct",
    formula_version: 1,
    input: {
      payload: { LossRate: { gross_harvest: 1_500n, net_harvest: 1_400n } },
      source_records: [{ kind: "harvest_event", id: "harvest-1" }],
    },
    input_digest: "ab".repeat(32),
    value: [667n],
    unit: { Percent: null },
    scale: 2,
    period_start_ns: [1n],
    period_end_ns: [2n],
    public_consent: true,
    public_summary: ["Public loss rate"],
    computed_by: ALICE,
    computed_at_ns: 41n,
    status: { Draft: null },
    reviewed_by: [],
    reviewed_at_ns: [],
    review_reason: [],
  };
}

const lossFields: MetricComputationFields = {
  organizationId: "org-1",
  locationId: "loc-1",
  metricKey: "loss_rate_pct",
  formulaVersion: 1,
  periodStartNs: 1n,
  periodEndNs: 2n,
  input: {
    kind: "loss_rate",
    grossHarvest: 1_500n,
    netHarvest: 1_400n,
    sourceRecords: [{ kind: "harvest_event", id: "harvest-1" }],
  },
  publicConsent: true,
  publicSummary: " Public loss rate ",
};

describe("metric definitions", () => {
  it("maps the closed formula registry into UI records", async () => {
    const actor = actorWith({
      list_metric_definitions: async () => ({ Ok: [definition] }),
    });

    await expect(listMetricDefinitions(actor)).resolves.toEqual([
      {
        metricKey: "loss_rate_pct",
        version: 1,
        displayName: "Loss rate",
        unit: "percent",
        scale: 2,
        active: true,
      },
    ]);
  });
});

describe("metric computation", () => {
  it("maps a typed source snapshot and public summary into the Candid request", async () => {
    let captured: unknown[] | null = null;
    const actor = actorWith({
      compute_metric: async (...args: unknown[]) => {
        captured = args;
        return { Ok: metricValue("metric-1") };
      },
    });

    const result = await computeMetric(actor, lossFields, "metric-key-1");

    expect(captured).toEqual([
      {
        organization_id: "org-1",
        location_id: "loc-1",
        metric_key: "loss_rate_pct",
        formula_version: 1,
        period_start_ns: [1n],
        period_end_ns: [2n],
        input: {
          payload: {
            LossRate: { gross_harvest: 1_500n, net_harvest: 1_400n },
          },
          source_records: [{ kind: "harvest_event", id: "harvest-1" }],
        },
        public_consent: true,
        public_summary: ["Public loss rate"],
      },
      "metric-key-1",
    ]);
    expect(result).toMatchObject({
      id: "metric-1",
      metricKey: "loss_rate_pct",
      value: 667n,
      status: "draft",
      inputDigest: "ab".repeat(32),
    });
  });

  it("maps first-time-through inputs", async () => {
    let captured: unknown[] | null = null;
    const actor = actorWith({
      compute_metric: async (...args: unknown[]) => {
        captured = args;
        return { Ok: metricValue("metric-2") };
      },
    });

    await computeMetric(
      actor,
      {
        ...lossFields,
        metricKey: "first_time_through_yield_pct",
        input: {
          kind: "first_time_through_yield",
          published: 10n,
          publishedWithoutRejection: 7n,
          sourceRecords: [],
        },
      },
      "metric-key-2",
    );

    expect(captured?.[0]).toMatchObject({
      metric_key: "first_time_through_yield_pct",
      input: {
        payload: {
          FirstTimeThroughYield: {
            published: 10n,
            published_without_rejection: 7n,
          },
        },
      },
    });
  });
});

describe("metric value reads", () => {
  it("follows value cursors and maps lifecycle fields", async () => {
    const first = metricValue("metric-1");
    const second: MetricValue = {
      ...metricValue("metric-2"),
      status: { Verified: null },
      reviewed_by: [BOB],
      reviewed_at_ns: [42n],
      review_reason: ["Reviewed"],
    };
    const actor = actorWith({
      list_my_metric_values: async (
        _organization: string,
        cursor: [] | [string],
        limit: [] | [number],
      ) => {
        expect(limit).toEqual([100]);
        if (cursor.length === 0) {
          return {
            Ok: {
              entries: [first],
              next_after_value_id: ["metric-1"],
              scanned: 2,
            },
          };
        }
        expect(cursor).toEqual(["metric-1"]);
        return {
          Ok: { entries: [second], next_after_value_id: [], scanned: 1 },
        };
      },
    });

    const values = await listMetricValues(actor, "org-1");
    expect(values.map((value) => value.id)).toEqual(["metric-1", "metric-2"]);
    expect(values[1]).toMatchObject({
      status: "verified",
      reviewedBy: BOB,
      reviewedAtNs: 42n,
      reviewReason: "Reviewed",
    });
  });

  it("trims the review reason and maps the verified record", async () => {
    let captured: unknown[] | null = null;
    const verified: MetricValue = {
      ...metricValue("metric-1"),
      status: { Verified: null },
      reviewed_by: [BOB],
      reviewed_at_ns: [42n],
      review_reason: ["Reviewed"],
    };
    const actor = actorWith({
      verify_metric_value: async (...args: unknown[]) => {
        captured = args;
        return { Ok: verified };
      },
    });

    await expect(
      verifyMetricValue(actor, "org-1", "metric-1", "  Reviewed  ", "review-key-1"),
    ).resolves.toMatchObject({ status: "verified", reviewedBy: BOB });
    expect(captured).toEqual(["org-1", "metric-1", "Reviewed", "review-key-1"]);
  });

  it("maps the allowlisted public projection", async () => {
    const publicValue: PublicMetricValue = {
      metric_key: "loss_rate_pct",
      formula_version: 1,
      value: [667n],
      unit: { Percent: null },
      scale: 2,
      period_start_ns: [1n],
      period_end_ns: [2n],
      input_digest: "ab".repeat(32),
      public_summary: "Public loss rate",
      reviewed_at_ns: 42n,
    };
    const actor = actorWith({
      get_public_metric_value: async () => ({ Ok: publicValue }),
    });

    await expect(getPublicMetricValue(actor, "org-1", "metric-1")).resolves.toEqual({
      metricKey: "loss_rate_pct",
      formulaVersion: 1,
      value: 667n,
      unit: "percent",
      scale: 2,
      periodStartNs: 1n,
      periodEndNs: 2n,
      inputDigest: "ab".repeat(32),
      publicSummary: "Public loss rate",
      reviewedAtNs: 42n,
    });
  });
});

describe("metric value formatting", () => {
  it("formats scaled values without losing integer precision", () => {
    expect(formatScaledMetricValue(667n, 2)).toBe("6.67");
    expect(formatScaledMetricValue(10_000n, 2)).toBe("100.00");
    expect(formatScaledMetricValue(312n, 2)).toBe("3.12");
    expect(formatScaledMetricValue(null, 2)).toBe("not available");
  });

  it("fingerprints bigint requests deterministically for idempotent retries", () => {
    const first = metricRequestFingerprint({ value: 667n, nested: { at: 1n } });
    const second = metricRequestFingerprint({ value: 667n, nested: { at: 1n } });
    expect(first).toBe(second);
    expect(first).toContain("bigint:667");
    expect(metricRequestFingerprint({ value: 668n })).not.toBe(first);
  });
});