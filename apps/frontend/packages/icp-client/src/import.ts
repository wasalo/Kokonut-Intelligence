import {
  createActor,
  type Kokonut_import,
} from "./generated/kokonut_import";

export type KokonutImportActor = Kokonut_import;

export function createKokonutImportActor(
  canisterId: string,
  options: Parameters<typeof createActor>[1] = {},
): KokonutImportActor {
  return createActor(canisterId, options);
}

export {
  ImportApprovalStatus,
  ImportRecordStatus,
} from "./generated/kokonut_import";
export type {
  ImportApplyInput,
  ImportAuditEntry,
  ImportAuditPage,
  ImportDecisionInput,
  ImportDryRun,
  ImportDryRunInput,
  ImportDryRunRecord,
  ImportErrorCanister,
  ImportExecutionRecord,
  ImportMapping,
  ImportPlan,
  ImportPlanInput,
  ImportPlanRecord,
  ImportReconciliation,
  ImportRecord,
  ImportRecordResult,
  ImportRollbackInput,
  ImportSource,
  ImportTargetReceipt,
  ImportTombstone,
  TargetIdentity,
} from "./generated/kokonut_import";
