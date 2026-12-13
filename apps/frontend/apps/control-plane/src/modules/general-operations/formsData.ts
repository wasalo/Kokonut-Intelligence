import type {
  CapitalCapacityAssessmentInput,
  CapitalCapacityRecord,
  CapitalCaptureRiskInput,
  CapitalCaptureRiskRecord,
  CapitalDiversionObservationInput,
  CapitalDiversionRecord,
  CapitalFormDefinition,
  CapitalValuationInput,
  CapitalValuationRecord,
  CapitalValuationReportPage,
  CapitalValuationTransitionInput,
  FormsDomainExportInput,
  FormsDomainExportManifest,
  FormsDomainExportPage,
  FormsError,
  FormsExportInput,
  FormsExportManifest,
  FormsExportPage,
  KokonutFormsActor,
} from "@kokonut/icp-client";

export class FormsErrorFailure extends Error {
  readonly forms: FormsError;

  constructor(error: FormsError) {
    super(describeFormsError(error));
    this.name = "FormsErrorFailure";
    this.forms = error;
  }
}

export function describeFormsError(error: FormsError): string {
  if ("InvalidInput" in error) {
    return error.InvalidInput;
  }
  if ("AnonymousCaller" in error) {
    return "Your ICP session is not authenticated. Sign in again.";
  }
  if ("NotFound" in error) {
    return "The organization, location, or valuation was not found, or you do not have access.";
  }
  if ("AlreadyExists" in error) {
    return "A record with that key already exists.";
  }
  if ("IdempotencyConflict" in error) {
    return "This request conflicts with an earlier one. Start a new attempt.";
  }
  return "The Forms canister could not complete the request. Try again.";
}

export function unwrapForms<T>(result: { Ok: T } | { Err: FormsError }): T {
  if ("Err" in result) {
    throw new FormsErrorFailure(result.Err);
  }
  return result.Ok;
}

export async function listCapitalForms(
  actor: KokonutFormsActor,
): Promise<CapitalFormDefinition[]> {
  return actor.forms_list_capital_forms();
}

export async function listValuations(
  actor: KokonutFormsActor,
  organizationId: string,
  locationId: string,
  after: string | null = null,
  limit: number | null = 25,
): Promise<CapitalValuationRecord[]> {
  return unwrapForms(
    await actor.forms_list_valuations(organizationId, locationId, after, limit),
  );
}

export async function createValuation(
  actor: KokonutFormsActor,
  input: CapitalValuationInput,
  idempotencyKey: string,
): Promise<CapitalValuationRecord> {
  return unwrapForms(await actor.forms_create_valuation(input, idempotencyKey));
}

export async function listCapacityAssessments(
  actor: KokonutFormsActor,
  organizationId: string,
  locationId: string,
  after: string | null = null,
  limit: number | null = 25,
): Promise<CapitalCapacityRecord[]> {
  return unwrapForms(
    await actor.forms_list_capacity_assessments(
      organizationId,
      locationId,
      after,
      limit,
    ),
  );
}

export async function createCapacityAssessment(
  actor: KokonutFormsActor,
  input: CapitalCapacityAssessmentInput,
  idempotencyKey: string,
): Promise<CapitalCapacityRecord> {
  return unwrapForms(
    await actor.forms_create_capacity_assessment(input, idempotencyKey),
  );
}

export async function listDiversionObservations(
  actor: KokonutFormsActor,
  organizationId: string,
  locationId: string,
  after: string | null = null,
  limit: number | null = 25,
): Promise<CapitalDiversionRecord[]> {
  return unwrapForms(
    await actor.forms_list_diversion_observations(
      organizationId,
      locationId,
      after,
      limit,
    ),
  );
}

export async function createDiversionObservation(
  actor: KokonutFormsActor,
  input: CapitalDiversionObservationInput,
  idempotencyKey: string,
): Promise<CapitalDiversionRecord> {
  return unwrapForms(
    await actor.forms_create_diversion_observation(input, idempotencyKey),
  );
}

export async function listCaptureRisks(
  actor: KokonutFormsActor,
  organizationId: string,
  locationId: string,
  after: string | null = null,
  limit: number | null = 25,
): Promise<CapitalCaptureRiskRecord[]> {
  return unwrapForms(
    await actor.forms_list_capture_risks(organizationId, locationId, after, limit),
  );
}

export async function createCaptureRisk(
  actor: KokonutFormsActor,
  input: CapitalCaptureRiskInput,
  idempotencyKey: string,
): Promise<CapitalCaptureRiskRecord> {
  return unwrapForms(await actor.forms_create_capture_risk(input, idempotencyKey));
}

export type ValuationTransition = "verify" | "reject" | "rework" | "publish";

export async function transitionValuation(
  actor: KokonutFormsActor,
  transition: ValuationTransition,
  input: CapitalValuationTransitionInput,
  idempotencyKey: string,
): Promise<CapitalValuationRecord> {
  switch (transition) {
    case "verify":
      return unwrapForms(await actor.forms_verify_valuation(input, idempotencyKey));
    case "reject":
      return unwrapForms(await actor.forms_reject_valuation(input, idempotencyKey));
    case "rework":
      return unwrapForms(await actor.forms_rework_valuation(input, idempotencyKey));
    case "publish":
      return unwrapForms(await actor.forms_publish_valuation(input, idempotencyKey));
  }
}

export async function valuationReport(
  actor: KokonutFormsActor,
  organizationId: string,
  locationId: string,
  after: string | null = null,
  limit: number | null = 25,
): Promise<CapitalValuationReportPage> {
  return unwrapForms(
    await actor.forms_valuation_report(organizationId, locationId, after, limit),
  );
}

export async function createExportManifest(
  actor: KokonutFormsActor,
  input: FormsExportInput,
  idempotencyKey: string,
): Promise<FormsExportPage> {
  return unwrapForms(await actor.forms_create_export_manifest(input, idempotencyKey));
}

export type { FormsExportPage };
export async function listExportManifests(
  actor: KokonutFormsActor,
  organizationId: string,
  locationId: string,
  after: string | null = null,
  limit: number | null = 25,
): Promise<FormsExportManifest[]> {
  return unwrapForms(
    await actor.forms_list_export_manifests(
      organizationId,
      locationId,
      after,
      limit,
    ),
  );
}

export async function createDomainExportManifest(
  actor: KokonutFormsActor,
  input: FormsDomainExportInput,
  idempotencyKey: string,
): Promise<FormsDomainExportPage> {
  return unwrapForms(
    await actor.forms_create_domain_export_manifest(input, idempotencyKey),
  );
}

export async function listDomainExportManifests(
  actor: KokonutFormsActor,
  organizationId: string,
  locationId: string,
  after: string | null = null,
  limit: number | null = 25,
): Promise<FormsDomainExportManifest[]> {
  return unwrapForms(
    await actor.forms_list_domain_export_manifests(
      organizationId,
      locationId,
      after,
      limit,
    ),
  );
}
