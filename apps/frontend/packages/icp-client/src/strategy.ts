import {
  createActor,
  type Kokonut_strategy,
} from "./generated/kokonut_strategy";

export type KokonutStrategyActor = Kokonut_strategy;

export function createKokonutStrategyActor(
  canisterId: string,
  options: Parameters<typeof createActor>[1] = {},
): KokonutStrategyActor {
  return createActor(canisterId, options);
}

export {
  AdvisoryStatus,
  DelphiFacilitatorType,
  DelphiStudyStatus,
  DelphiVariation,
  StrategyObjectiveStatus,
} from "./generated/kokonut_strategy";
export type {
  DelphiMinorityReport,
  DelphiRecommendation,
  DelphiStudy,
  MinorityKeyInput,
  MinorityReportInput,
  MinorityReportRecord,
  MinorityReviewInput,
  ObjectiveInput,
  ObjectiveKeyInput,
  ObjectiveRecord,
  ObjectiveReviewInput,
  RecommendationInput,
  RecommendationKeyInput,
  RecommendationRecord,
  RecommendationReviewInput,
  StrategyAuditEntry,
  StrategyAuditPage,
  StrategyError,
  StrategyObjective,
  StudyInput,
  StudyRecord,
  StudyTransitionInput,
} from "./generated/kokonut_strategy";