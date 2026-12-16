import type { Principal } from "@icp-sdk/core/principal";

import type {
  FormulaId,
  KokonutCoreActor,
  MetricComputationRequest,
  MetricDefinition,
  MetricInput,
  MetricUnit,
  MetricValue,
  PublicMetricValue,
  SourceRecordRef,
} from "@kokonut/icp-client";

import {
  collectPages,
  fromCandidOpt,
  REGISTRY_PAGE_SIZE,
  toCandidOpt,
  unwrap,
} from "./locationSetupData";

export type MetricFormulaKey = "loss_rate_pct" | "first_time_through_yield_pct";
export type MetricLifecycleState = "draft" | "verified";

export interface MetricDefinitionRecord {
  metricKey: MetricFormulaKey;
  version: number;
  displayName: string;
  unit: "percent";
  scale: number;
  active: boolean;
}

export type MetricInputRecord =
  | {
      kind: "loss_rate";
      grossHarvest: bigint;
      netHarvest: bigint;
      sourceRecords: SourceRecordRef[];
    }
  | {
      kind: "first_time_through_yield";
      published: bigint;
      publishedWithoutRejection: bigint;
      sourceRecords: SourceRecordRef[];
    };

export interface MetricComputationFields {
  organizationId: string;
  locationId: string;
  metricKey: MetricFormulaKey;
  formulaVersion: number;
  periodStartNs: bigint | null;
  periodEndNs: bigint | null;
  input: MetricInputRecord;
  publicConsent: boolean;
  publicSummary: string | null;
}

export interface MetricValueRecord {
  id: string;
  organizationId: string;
  locationId: string;
  metricKey: MetricFormulaKey;
  formulaVersion: number;
  input: MetricInputRecord;
  inputDigest: string;
  value: bigint | null;
  unit: "percent";
  scale: number;
  periodStartNs: bigint | null;
  periodEndNs: bigint | null;
  publicConsent: boolean;
  publicSummary: string | null;
  computedBy: Principal;
  computedAtNs: bigint;
  status: MetricLifecycleState;
  reviewedBy: Principal | null;
  reviewedAtNs: bigint | null;
  reviewReason: string | null;
}

export interface PublicMetricValueRecord {
  metricKey: MetricFormulaKey;
  formulaVersion: number;
  value: bigint | null;
  unit: "percent";
  scale: number;
  periodStartNs: bigint | null;
  periodEndNs: bigint | null;
  inputDigest: string;
  publicSummary: string;
  reviewedAtNs: bigint;
}

function formulaKey(formula: FormulaId): MetricFormulaKey {
  if ("LossRatePct" in formula) return "loss_rate_pct";
  if ("FirstTimeThroughYieldPct" in formula) return "first_time_through_yield_pct";
  throw new Error("Unsupported metric formula.");
}

function metricKey(value: string): MetricFormulaKey {
  if (value === "loss_rate_pct") return "loss_rate_pct";
  if (value === "first_time_through_yield_pct") {
    return "first_time_through_yield_pct";
  }
  throw new Error(`Unsupported metric key: ${value}`);
}

function unitLabel(unit: MetricUnit): "percent" {
  if ("Percent" in unit) return "percent";
  throw new Error("Unsupported metric unit.");
}

function toInputRecord(input: MetricInput): MetricInputRecord {
  const sourceRecords = input.source_records;
  if ("LossRate" in input.payload) {
    return {
      kind: "loss_rate",
      grossHarvest: input.payload.LossRate.gross_harvest,
      netHarvest: input.payload.LossRate.net_harvest,
      sourceRecords,
    };
  }
  if ("FirstTimeThroughYield" in input.payload) {
    return {
      kind: "first_time_through_yield",
      published: input.payload.FirstTimeThroughYield.published,
      publishedWithoutRejection:
        input.payload.FirstTimeThroughYield.published_without_rejection,
      sourceRecords,
    };
  }
  throw new Error("Unsupported metric input payload.");
}

function toCandidInput(input: MetricInputRecord): MetricInput {
  if (input.kind === "loss_rate") {
    return {
      payload: {
        LossRate: {
          gross_harvest: input.grossHarvest,
          net_harvest: input.netHarvest,
        },
      },
      source_records: input.sourceRecords,
    };
  }
  return {
    payload: {
      FirstTimeThroughYield: {
        published: input.published,
        published_without_rejection: input.publishedWithoutRejection,
      },
    },
    source_records: input.sourceRecords,
  };
}

function toMetricDefinition(definition: MetricDefinition): MetricDefinitionRecord {
  return {
    metricKey: formulaKey(definition.formula),
    version: definition.version,
    displayName: definition.display_name,
    unit: unitLabel(definition.unit),
    scale: definition.scale,
    active: definition.active,
  };
}

function lifecycleState(status: MetricValue["status"]): MetricLifecycleState {
  return "Verified" in status ? "verified" : "draft";
}

function toMetricValueRecord(value: MetricValue): MetricValueRecord {
  return {
    id: value.id,
    organizationId: value.organization_id,
    locationId: value.location_id,
    metricKey: metricKey(value.metric_key),
    formulaVersion: value.formula_version,
    input: toInputRecord(value.input),
    inputDigest: value.input_digest,
    value: fromCandidOpt(value.value),
    unit: unitLabel(value.unit),
    scale: value.scale,
    periodStartNs: fromCandidOpt(value.period_start_ns),
    periodEndNs: fromCandidOpt(value.period_end_ns),
    publicConsent: value.public_consent,
    publicSummary: fromCandidOpt(value.public_summary),
    computedBy: value.computed_by,
    computedAtNs: value.computed_at_ns,
    status: lifecycleState(value.status),
    reviewedBy: fromCandidOpt(value.reviewed_by),
    reviewedAtNs: fromCandidOpt(value.reviewed_at_ns),
    reviewReason: fromCandidOpt(value.review_reason),
  };
}

function toPublicMetricValueRecord(
  value: PublicMetricValue,
): PublicMetricValueRecord {
  return {
    metricKey: metricKey(value.metric_key),
    formulaVersion: value.formula_version,
    value: fromCandidOpt(value.value),
    unit: unitLabel(value.unit),
    scale: value.scale,
    periodStartNs: fromCandidOpt(value.period_start_ns),
    periodEndNs: fromCandidOpt(value.period_end_ns),
    inputDigest: value.input_digest,
    publicSummary: value.public_summary,
    reviewedAtNs: value.reviewed_at_ns,
  };
}

function toCandidRequest(fields: MetricComputationFields): MetricComputationRequest {
  return {
    organization_id: fields.organizationId,
    location_id: fields.locationId,
    metric_key: fields.metricKey,
    formula_version: fields.formulaVersion,
    period_start_ns: toCandidOpt(fields.periodStartNs),
    period_end_ns: toCandidOpt(fields.periodEndNs),
    input: toCandidInput(fields.input),
    public_consent: fields.publicConsent,
    public_summary: toCandidOpt(fields.publicSummary?.trim() || null),
  };
}

export async function listMetricDefinitions(
  actor: KokonutCoreActor,
): Promise<MetricDefinitionRecord[]> {
  return unwrap(await actor.list_metric_definitions()).map(toMetricDefinition);
}

export async function computeMetric(
  actor: KokonutCoreActor,
  fields: MetricComputationFields,
  idempotencyKey: string,
): Promise<MetricValueRecord> {
  return toMetricValueRecord(
    unwrap(await actor.compute_metric(toCandidRequest(fields), idempotencyKey)),
  );
}

export async function getMetricValue(
  actor: KokonutCoreActor,
  organizationId: string,
  valueId: string,
): Promise<MetricValueRecord> {
  return toMetricValueRecord(
    unwrap(await actor.get_my_metric_value(organizationId, valueId)),
  );
}

export async function listMetricValues(
  actor: KokonutCoreActor,
  organizationId: string,
): Promise<MetricValueRecord[]> {
  return collectPages<MetricValueRecord, string>(async (cursor) => {
    const page = unwrap(
      await actor.list_my_metric_values(
        organizationId,
        toCandidOpt(cursor),
        toCandidOpt(REGISTRY_PAGE_SIZE),
      ),
    );
    return {
      entries: page.entries.map(toMetricValueRecord),
      next: fromCandidOpt(page.next_after_value_id),
    };
  });
}

export async function verifyMetricValue(
  actor: KokonutCoreActor,
  organizationId: string,
  valueId: string,
  reason: string,
  idempotencyKey: string,
): Promise<MetricValueRecord> {
  return toMetricValueRecord(
    unwrap(
      await actor.verify_metric_value(
        organizationId,
        valueId,
        reason.trim(),
        idempotencyKey,
      ),
    ),
  );
}

export async function getPublicMetricValue(
  actor: KokonutCoreActor,
  organizationId: string,
  valueId: string,
): Promise<PublicMetricValueRecord> {
  return toPublicMetricValueRecord(
    unwrap(await actor.get_public_metric_value(organizationId, valueId)),
  );
}

export function formatScaledMetricValue(value: bigint | null, scale: number): string {
  if (value === null) return "not available";
  const negative = value < 0n;
  const absolute = negative ? -value : value;
  const base = 10n ** BigInt(scale);
  const whole = absolute / base;
  const fraction = (absolute % base).toString().padStart(scale, "0");
  return `${negative ? "-" : ""}${whole}.${fraction}`;
}

/// JSON.stringify throws on bigint, which appears throughout metric requests.
/// The idempotency fingerprint must still be deterministic and must distinguish
/// different integer values, so bigint is tagged and stringified explicitly.
export function metricRequestFingerprint(value: unknown): string {
  return JSON.stringify(value, (_key, entry) =>
    typeof entry === "bigint" ? `bigint:${entry.toString()}` : entry,
  );
}