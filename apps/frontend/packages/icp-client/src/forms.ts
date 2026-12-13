import {
  createActor,
  type Kokonut_forms,
} from "./generated/kokonut_forms";

export type KokonutFormsActor = Kokonut_forms;

export function createKokonutFormsActor(
  canisterId: string,
  options: Parameters<typeof createActor>[1] = {},
): KokonutFormsActor {
  return createActor(canisterId, options);
}

export { CapitalForm, CapitalRecordStatus, ValuationMethod } from "./generated/kokonut_forms";
export type {
  CapitalCapacityAssessment,
  CapitalCapacityAssessmentInput,
  CapitalCapacityRecord,
  CapitalCaptureRisk,
  CapitalCaptureRiskInput,
  CapitalCaptureRiskRecord,
  CapitalDiversionObservation,
  CapitalDiversionObservationInput,
  CapitalDiversionRecord,
  CapitalFormDefinition,
  CapitalValuation,
  CapitalValuationInput,
  CapitalValuationRecord,
  CapitalValuationReportPage,
  CapitalValuationTransitionInput,
  FormValuationSummary,
  FormsAuditEntry,
  FormsAuditPage,
  FormsDomainExportInput,
  FormsDomainExportManifest,
  FormsDomainExportPage,
  FormsError,
  FormsExportInput,
  FormsExportManifest,
  FormsExportPage,
  FormsExportWindow,
  StorageState,
  UsdCents,
  ValuationStatusCounts,
} from "./generated/kokonut_forms";