import {
  AdvisoryStatus,
  DelphiFacilitatorType,
  DelphiStudyStatus,
  DelphiVariation,
  StrategyObjectiveStatus,
  type DelphiMinorityReport,
  type DelphiRecommendation,
  type DelphiStudy,
  type KokonutStrategyActor,
  type MinorityKeyInput,
  type MinorityReportInput,
  type MinorityReportRecord,
  type MinorityReviewInput,
  type ObjectiveInput,
  type ObjectiveKeyInput,
  type ObjectiveRecord,
  type ObjectiveReviewInput,
  type RecommendationInput,
  type RecommendationKeyInput,
  type RecommendationRecord,
  type RecommendationReviewInput,
  type StrategyAuditEntry,
  type StrategyAuditPage,
  type StrategyError,
  type StrategyObjective,
  type StudyInput,
  type StudyRecord,
  type StudyTransitionInput,
} from "@kokonut/icp-client";

export {
  AdvisoryStatus,
  DelphiFacilitatorType,
  DelphiStudyStatus,
  DelphiVariation,
  StrategyObjectiveStatus,
};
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
};

export const STRATEGY_PAGE_SIZE = 100;
const MAX_PAGES = 100;

export class StrategyErrorFailure extends Error {
  readonly strategy: StrategyError;

  constructor(strategy: StrategyError) {
    super(describeStrategyError(strategy));
    this.name = "StrategyErrorFailure";
    this.strategy = strategy;
  }
}

export function describeStrategyError(error: StrategyError): string {
  if ("InvalidInput" in error) return error.InvalidInput;
  if ("AnonymousCaller" in error) {
    return "Your ICP session is not authenticated. Sign in again.";
  }
  if ("NotFound" in error) {
    return "The strategy record was not found, or you do not have access to it.";
  }
  if ("AlreadyExists" in error) {
    return "A strategy record with that key already exists in this scope.";
  }
  if ("IdempotencyConflict" in error) {
    return "This request conflicts with an earlier one. Start a new attempt.";
  }
  return "The strategy canister could not complete the request. Try again.";
}

export function unwrapStrategy<T>(result: { Ok: T } | { Err: StrategyError }): T {
  if ("Err" in result) throw new StrategyErrorFailure(result.Err);
  return result.Ok;
}

async function collectByKey<T>(
  fetchPage: (after: string | null, limit: number) => Promise<T[]>,
  keyOf: (record: T) => string,
): Promise<T[]> {
  const records: T[] = [];
  const seenCursors = new Set<string>();
  let after: string | null = null;
  for (let pageIndex = 0; pageIndex < MAX_PAGES; pageIndex += 1) {
    const page = await fetchPage(after, STRATEGY_PAGE_SIZE);
    records.push(...page);
    if (page.length < STRATEGY_PAGE_SIZE) return records;
    const next = keyOf(page[page.length - 1]!);
    if (next === "" || seenCursors.has(next)) {
      throw new Error("The strategy canister returned a repeated pagination cursor.");
    }
    seenCursors.add(next);
    after = next;
  }
  throw new Error("The strategy list exceeded the bounded page traversal limit.");
}

export async function listStudies(
  actor: KokonutStrategyActor,
  organizationId: string,
  locationId: string,
): Promise<StudyRecord[]> {
  return collectByKey(
    async (after, limit) =>
      unwrapStrategy(
        await actor.strategy_list_studies(organizationId, locationId, after, limit),
      ),
    (record) => record.study.study_key,
  );
}

export async function createStudy(
  actor: KokonutStrategyActor,
  input: StudyInput,
  idempotencyKey: string,
): Promise<StudyRecord> {
  return unwrapStrategy(await actor.strategy_create_study(input, idempotencyKey));
}

export async function transitionStudy(
  actor: KokonutStrategyActor,
  input: StudyTransitionInput,
  action: "open" | "close",
  idempotencyKey: string,
): Promise<StudyRecord> {
  const result =
    action === "open"
      ? await actor.strategy_open_study(input, idempotencyKey)
      : await actor.strategy_close_study(input, idempotencyKey);
  return unwrapStrategy(result);
}

export async function listRecommendations(
  actor: KokonutStrategyActor,
  organizationId: string,
  studyKey: string,
): Promise<RecommendationRecord[]> {
  return collectByKey(
    async (after, limit) =>
      unwrapStrategy(
        await actor.strategy_list_recommendations(
          organizationId,
          studyKey,
          after,
          limit,
        ),
      ),
    (record) => record.recommendation.recommendation_key,
  );
}

export async function createRecommendation(
  actor: KokonutStrategyActor,
  input: RecommendationInput,
  idempotencyKey: string,
): Promise<RecommendationRecord> {
  return unwrapStrategy(
    await actor.strategy_create_recommendation(input, idempotencyKey),
  );
}

export type RecommendationAction =
  | "submit"
  | "publish"
  | "verify"
  | "reject"
  | "rework";

export async function transitionRecommendation(
  actor: KokonutStrategyActor,
  input: RecommendationKeyInput | RecommendationReviewInput,
  action: RecommendationAction,
  idempotencyKey: string,
): Promise<RecommendationRecord> {
  if (action === "submit") {
    return unwrapStrategy(
      await actor.strategy_submit_recommendation(
        input as RecommendationKeyInput,
        idempotencyKey,
      ),
    );
  }
  if (action === "publish") {
    return unwrapStrategy(
      await actor.strategy_publish_recommendation(
        input as RecommendationKeyInput,
        idempotencyKey,
      ),
    );
  }
  const review = input as RecommendationReviewInput;
  const result =
    action === "verify"
      ? await actor.strategy_verify_recommendation(review, idempotencyKey)
      : action === "reject"
        ? await actor.strategy_reject_recommendation(review, idempotencyKey)
        : await actor.strategy_rework_recommendation(review, idempotencyKey);
  return unwrapStrategy(result);
}

export async function listMinorityReports(
  actor: KokonutStrategyActor,
  organizationId: string,
  studyKey: string,
): Promise<MinorityReportRecord[]> {
  return collectByKey(
    async (after, limit) =>
      unwrapStrategy(
        await actor.strategy_list_minority_reports(
          organizationId,
          studyKey,
          after,
          limit,
        ),
      ),
    (record) => record.report.report_key,
  );
}

export async function createMinorityReport(
  actor: KokonutStrategyActor,
  input: MinorityReportInput,
  idempotencyKey: string,
): Promise<MinorityReportRecord> {
  return unwrapStrategy(
    await actor.strategy_create_minority_report(input, idempotencyKey),
  );
}

export type MinorityAction = "submit" | "verify" | "publish";

export async function transitionMinorityReport(
  actor: KokonutStrategyActor,
  input: MinorityKeyInput | MinorityReviewInput,
  action: MinorityAction,
  idempotencyKey: string,
): Promise<MinorityReportRecord> {
  if (action === "submit") {
    return unwrapStrategy(
      await actor.strategy_submit_minority_report(
        input as MinorityKeyInput,
        idempotencyKey,
      ),
    );
  }
  if (action === "publish") {
    return unwrapStrategy(
      await actor.strategy_publish_minority_report(
        input as MinorityKeyInput,
        idempotencyKey,
      ),
    );
  }
  return unwrapStrategy(
    await actor.strategy_verify_minority_report(
      input as MinorityReviewInput,
      idempotencyKey,
    ),
  );
}

export async function listObjectives(
  actor: KokonutStrategyActor,
  organizationId: string,
  locationId: string,
): Promise<ObjectiveRecord[]> {
  return collectByKey(
    async (after, limit) =>
      unwrapStrategy(
        await actor.strategy_list_objectives(organizationId, locationId, after, limit),
      ),
    (record) => record.objective.objective_key,
  );
}

export async function createObjective(
  actor: KokonutStrategyActor,
  input: ObjectiveInput,
  idempotencyKey: string,
): Promise<ObjectiveRecord> {
  return unwrapStrategy(await actor.strategy_create_objective(input, idempotencyKey));
}

export type ObjectiveAction =
  | "submit"
  | "activate"
  | "complete"
  | "approve"
  | "reject";

export async function transitionObjective(
  actor: KokonutStrategyActor,
  input: ObjectiveKeyInput | ObjectiveReviewInput,
  action: ObjectiveAction,
  idempotencyKey: string,
): Promise<ObjectiveRecord> {
  if (action === "submit") {
    return unwrapStrategy(
      await actor.strategy_submit_objective(
        input as ObjectiveKeyInput,
        idempotencyKey,
      ),
    );
  }
  if (action === "activate") {
    return unwrapStrategy(
      await actor.strategy_activate_objective(
        input as ObjectiveKeyInput,
        idempotencyKey,
      ),
    );
  }
  if (action === "complete") {
    return unwrapStrategy(
      await actor.strategy_complete_objective(
        input as ObjectiveKeyInput,
        idempotencyKey,
      ),
    );
  }
  const review = input as ObjectiveReviewInput;
  const result =
    action === "approve"
      ? await actor.strategy_approve_objective(review, idempotencyKey)
      : await actor.strategy_reject_objective(review, idempotencyKey);
  return unwrapStrategy(result);
}

export async function listStrategyAudit(
  actor: KokonutStrategyActor,
  afterSequence: bigint | null = null,
  limit: number | null = 25,
): Promise<StrategyAuditPage> {
  return unwrapStrategy(await actor.strategy_list_audit(afterSequence, limit));
}

export interface StrategyAttempt {
  fingerprint: string;
  key: string;
}

// Retries reuse a key only for the same action and payload. A changed payload
// is a different request and must not silently replay an earlier receipt.
export function strategyIdempotencyKey(
  previous: StrategyAttempt | null,
  action: string,
  payload: unknown,
): StrategyAttempt {
  const fingerprint = JSON.stringify({
    action,
    payload,
  }, (_key, value: unknown) => (typeof value === "bigint" ? `${value}n` : value));
  if (previous !== null && previous.fingerprint === fingerprint) return previous;
  return {
    fingerprint,
    key: `strategy-${action}-${globalThis.crypto.randomUUID()}`,
  };
}

export function evidenceReferences(value: string): string[] {
  return value
    .split(",")
    .map((entry) => entry.trim())
    .filter((entry) => entry !== "");
}

export function optionalText(value: string): string | undefined {
  const trimmed = value.trim();
  return trimmed === "" ? undefined : trimmed;
}

export function statusLabel(value: { toString(): string }): string {
  return value.toString();
}

export function timestampLabel(value: bigint | undefined): string {
  if (value === undefined) return "not recorded";
  const milliseconds = Number(value / 1_000_000n);
  if (!Number.isFinite(milliseconds) || milliseconds <= 0) return "not recorded";
  return new Date(milliseconds).toISOString();
}