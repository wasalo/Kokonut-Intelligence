import {
  createActor,
  type Kokonut_analytics,
} from "./generated/kokonut_analytics";

export type KokonutAnalyticsActor = Kokonut_analytics;

export function createKokonutAnalyticsActor(
  canisterId: string,
  options: Parameters<typeof createActor>[1] = {},
): KokonutAnalyticsActor {
  return createActor(canisterId, options);
}

export {
  ExportFormat,
  ExportStatus,
  ProjectionKind,
  ProjectionStatus,
  ProjectionVisibility,
} from "./generated/kokonut_analytics";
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
  ReconciliationReport,
  ReconciliationResult,
  ReportSnapshot,
  SnapshotInput,
} from "./generated/kokonut_analytics";