import { StrategyWorkspace } from "./StrategyWorkspace";

// The review route is ICP-native. The previous Gateway review queue is not
// retained as a fallback: the strategy canister is the only source for these
// records, and its core-delegated authorization is checked on every read.
export function DelphiRecommendationReviewPage() {
  return <StrategyWorkspace view="recommendations" />;
}
