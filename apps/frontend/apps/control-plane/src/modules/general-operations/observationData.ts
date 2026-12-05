import type { Principal } from "@icp-sdk/core/principal";

import type {
  KokonutCoreActor,
  Observation,
  ObservationInput,
  ObservationRework,
  ObservationStatus,
  PublicObservation,
} from "@kokonut/icp-client";

import {
  collectPages,
  CoreErrorFailure,
  fromCandidOpt,
  REGISTRY_PAGE_SIZE,
  toCandidOpt,
  unwrap,
} from "./locationSetupData";

export type ObservationLifecycleState =
  | "draft"
  | "submitted"
  | "verified"
  | "rejected"
  | "rework";

// UI-ready records: no Candid option tuples, result variants or snake_case
// fields leak into components. Principals and nanosecond timestamps retain
// their native types rather than being formatted prematurely.
export interface ObservationRecord {
  id: string;
  organizationId: string;
  locationId: string;
  farmId: string;
  source: string;
  capturedAtNs: bigint;
  createdBy: Principal;
  createdAtNs: bigint;
  submittedBy: Principal | null;
  submittedAtNs: bigint | null;
  reviewedBy: Principal | null;
  reviewedAtNs: bigint | null;
  reviewReason: string | null;
  status: ObservationLifecycleState;
  evidenceDigest: string;
  publicConsent: boolean;
  publicSummary: string | null;
}

export interface PublicObservationRecord {
  id: string;
  organizationId: string;
  locationId: string;
  farmId: string;
  publicSummary: string;
  evidenceDigest: string;
  reviewedAtNs: bigint;
}

export interface ObservationReworkRecord {
  organizationId: string;
  observationId: string;
  reason: string;
  actor: Principal;
  occurredAtNs: bigint;
  previousReviewer: Principal | null;
  previousReviewedAtNs: bigint | null;
  previousReviewReason: string | null;
}

export interface ObservationDraftFields {
  source: string;
  capturedAtNs: bigint;
  publicConsent: boolean;
  publicSummary: string | null;
}

function lifecycleState(status: ObservationStatus): ObservationLifecycleState {
  if ("Draft" in status) return "draft";
  if ("Submitted" in status) return "submitted";
  if ("Verified" in status) return "verified";
  if ("Rework" in status) return "rework";
  return "rejected";
}

export function toObservationRecord(observation: Observation): ObservationRecord {
  return {
    id: observation.id,
    organizationId: observation.organization_id,
    locationId: observation.location_id,
    farmId: observation.farm_id,
    source: observation.source,
    capturedAtNs: observation.captured_at_ns,
    createdBy: observation.created_by,
    createdAtNs: observation.created_at_ns,
    submittedBy: fromCandidOpt(observation.submitted_by),
    submittedAtNs: fromCandidOpt(observation.submitted_at_ns),
    reviewedBy: fromCandidOpt(observation.reviewed_by),
    reviewedAtNs: fromCandidOpt(observation.reviewed_at_ns),
    reviewReason: fromCandidOpt(observation.review_reason),
    status: lifecycleState(observation.status),
    evidenceDigest: observation.evidence_digest,
    publicConsent: observation.public_consent,
    publicSummary: fromCandidOpt(observation.public_summary),
  };
}

function toPublicObservationRecord(
  observation: PublicObservation,
): PublicObservationRecord {
  return {
    id: observation.id,
    organizationId: observation.organization_id,
    locationId: observation.location_id,
    farmId: observation.farm_id,
    publicSummary: observation.public_summary,
    evidenceDigest: observation.evidence_digest,
    reviewedAtNs: observation.reviewed_at_ns,
  };
}

export async function createObservation(
  actor: KokonutCoreActor,
  organizationId: string,
  locationId: string,
  farmId: string,
  fields: ObservationDraftFields,
  idempotencyKey: string,
): Promise<ObservationRecord> {
  const publicSummary = fields.publicSummary?.trim() ?? "";
  const input: ObservationInput = {
    organization_id: organizationId,
    location_id: locationId,
    farm_id: farmId,
    source: fields.source.trim(),
    captured_at_ns: fields.capturedAtNs,
    public_consent: fields.publicConsent,
    public_summary: toCandidOpt(publicSummary === "" ? null : publicSummary),
  };
  return toObservationRecord(unwrap(await actor.create_observation(input, idempotencyKey)));
}

export async function submitObservation(
  actor: KokonutCoreActor,
  organizationId: string,
  observationId: string,
  idempotencyKey: string,
): Promise<ObservationRecord> {
  return toObservationRecord(
    unwrap(await actor.submit_observation(organizationId, observationId, idempotencyKey)),
  );
}

export async function verifyObservation(
  actor: KokonutCoreActor,
  organizationId: string,
  observationId: string,
  reason: string,
  idempotencyKey: string,
): Promise<ObservationRecord> {
  return toObservationRecord(
    unwrap(
      await actor.verify_observation(organizationId, observationId, reason.trim(), idempotencyKey),
    ),
  );
}

export async function rejectObservation(
  actor: KokonutCoreActor,
  organizationId: string,
  observationId: string,
  reason: string,
  idempotencyKey: string,
): Promise<ObservationRecord> {
  return toObservationRecord(
    unwrap(
      await actor.reject_observation(organizationId, observationId, reason.trim(), idempotencyKey),
    ),
  );
}

export async function getObservation(
  actor: KokonutCoreActor,
  organizationId: string,
  observationId: string,
): Promise<ObservationRecord> {
  return toObservationRecord(
    unwrap(await actor.get_my_observation(organizationId, observationId)),
  );
}

export async function listObservations(
  actor: KokonutCoreActor,
  organizationId: string,
): Promise<ObservationRecord[]> {
  return collectPages<ObservationRecord, string>(async (cursor) => {
    const page = unwrap(
      await actor.list_my_observations(
        organizationId,
        toCandidOpt(cursor),
        toCandidOpt(REGISTRY_PAGE_SIZE),
      ),
    );
    return {
      entries: page.entries.map(toObservationRecord),
      next: fromCandidOpt(page.next_after_observation_id),
    };
  });
}

export async function getPublicObservation(
  actor: KokonutCoreActor,
  organizationId: string,
  observationId: string,
): Promise<PublicObservationRecord> {
  return toPublicObservationRecord(
    unwrap(await actor.get_public_observation(organizationId, observationId)),
  );
}

// A missing public projection is an expected lifecycle state, not a page
// failure. Other canister errors still surface to the caller.
export async function findPublicObservation(
  actor: KokonutCoreActor,
  organizationId: string,
  observationId: string,
): Promise<PublicObservationRecord | null> {
  try {
    return await getPublicObservation(actor, organizationId, observationId);
  } catch (error) {
    if (error instanceof CoreErrorFailure && "NotFound" in error.core) {
      return null;
    }
    throw error;
  }
}

// Every organization member has ReviewEvidence. The remaining UI-level checks
// are the lifecycle state and separation of duties; the canister enforces both
// again when the update arrives.
export function canReviewObservation(
  observation: ObservationRecord,
  caller: Principal,
): boolean {
  return observation.status === "submitted" && observation.createdBy.toText() !== caller.toText();
}

function toObservationReworkRecord(rework: ObservationRework): ObservationReworkRecord {
  return {
    organizationId: rework.organization_id,
    observationId: rework.observation_id,
    reason: rework.reason,
    actor: rework.actor,
    occurredAtNs: rework.occurred_at_ns,
    previousReviewer: fromCandidOpt(rework.previous_reviewer),
    previousReviewedAtNs: fromCandidOpt(rework.previous_reviewed_at_ns),
    previousReviewReason: fromCandidOpt(rework.previous_review_reason),
  };
}

export async function getObservationRework(
  actor: KokonutCoreActor,
  organizationId: string,
  observationId: string,
): Promise<ObservationReworkRecord | null> {
  try {
    return toObservationReworkRecord(
      unwrap(await actor.get_my_observation_rework(organizationId, observationId)),
    );
  } catch (error) {
    if (error instanceof CoreErrorFailure && "NotFound" in error.core) {
      return null;
    }
    throw error;
  }
}

export async function reworkObservation(
  actor: KokonutCoreActor,
  organizationId: string,
  observationId: string,
  source: string,
  reason: string,
  idempotencyKey: string,
): Promise<ObservationRecord> {
  return toObservationRecord(
    unwrap(
      await actor.rework_observation(
        organizationId,
        observationId,
        source.trim(),
        reason.trim(),
        idempotencyKey,
      ),
    ),
  );
}
