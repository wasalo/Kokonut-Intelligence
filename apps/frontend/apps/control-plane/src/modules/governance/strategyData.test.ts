import { describe, expect, it } from "vitest";

import {
  AdvisoryStatus,
  DelphiFacilitatorType,
  DelphiStudyStatus,
  DelphiVariation,
  type DelphiRecommendation,
  type KokonutStrategyActor,
  type StrategyError,
  type StudyRecord,
} from "@kokonut/icp-client";

import {
  createStudy,
  describeStrategyError,
  listStudies,
  StrategyErrorFailure,
  strategyIdempotencyKey,
  transitionRecommendation,
  unwrapStrategy,
} from "./strategyData";

function ok<T>(value: T): { Ok: T } {
  return { Ok: value };
}

function studyRecord(index: number): StudyRecord {
  return {
    organization_id: "org-1",
    study: {
      study_key: `study-${index}`,
      location_id: "location-1",
      title: `Study ${index}`,
      description: undefined,
      variation: DelphiVariation.Classic,
      facilitator_type: DelphiFacilitatorType.Human,
      status: DelphiStudyStatus.Draft,
      created_by: "principal-1",
      opened_at_ns: undefined,
      closed_at_ns: undefined,
      created_at_ns: 1n,
      updated_at_ns: 1n,
    },
  };
}

function recommendationRecord(index: number): {
  organization_id: string;
  recommendation: DelphiRecommendation;
} {
  return {
    organization_id: "org-1",
    recommendation: {
      study_key: "study-1",
      recommendation_key: `recommendation-${index}`,
      title: `Recommendation ${index}`,
      summary: "Advisory only.",
      evidence_refs: ["evidence-1"],
      status: AdvisoryStatus.Draft,
      created_by: "principal-1",
      submitted_by: undefined,
      reviewed_by: undefined,
      review_reason: undefined,
      created_at_ns: 1n,
      updated_at_ns: 1n,
    },
  };
}

describe("strategyData typed client", () => {
  it("unwraps closed canister errors without losing their meaning", () => {
    expect(unwrapStrategy(ok(42))).toBe(42);
    const error: StrategyError = { __kind__: "InvalidInput", InvalidInput: "bad scope" };
    expect(() => unwrapStrategy({ Err: error })).toThrow(StrategyErrorFailure);
    expect(describeStrategyError(error)).toBe("bad scope");
    expect(
      describeStrategyError({ __kind__: "NotFound", NotFound: null }),
    ).toContain("not found");
    expect(
      describeStrategyError({
        __kind__: "IdempotencyConflict",
        IdempotencyConflict: null,
      }),
    ).toContain("conflicts");
    expect(
      describeStrategyError({ __kind__: "StorageError", StorageError: null }),
    ).toContain("could not");
  });

  it("forwards create input with its idempotency key", async () => {
    let received: { input: unknown; key: string } | null = null;
    const input = {
      organization_id: "org-1",
      location_id: "location-1",
      study_key: "study-1",
      title: "Soil health priorities",
      description: undefined,
      variation: DelphiVariation.RealTime,
      facilitator_type: DelphiFacilitatorType.Hybrid,
    };
    const actor = {
      strategy_create_study: (value: unknown, key: string) => {
        received = { input: value, key };
        return Promise.resolve(ok(studyRecord(1)));
      },
    } as unknown as KokonutStrategyActor;

    await expect(createStudy(actor, input, "strategy-key-0001")).resolves.toEqual(
      studyRecord(1),
    );
    expect(received).toEqual({ input, key: "strategy-key-0001" });
  });

  it("follows stable cursors across bounded pages", async () => {
    const calls: Array<{ after: string | null; limit: number | null }> = [];
    const actor = {
      strategy_list_studies: (
        _organization: string,
        _location: string,
        after: string | null,
        limit: number | null,
      ) => {
        calls.push({ after, limit });
        if (calls.length === 1) {
          return Promise.resolve(
            ok(Array.from({ length: 100 }, (_, index) => studyRecord(index))),
          );
        }
        return Promise.resolve(ok([studyRecord(100)]));
      },
    } as unknown as KokonutStrategyActor;

    const records = await listStudies(actor, "org-1", "location-1");
    expect(records).toHaveLength(101);
    expect(calls).toEqual([
      { after: null, limit: 100 },
      { after: "study-99", limit: 100 },
    ]);
  });

  it("rejects a repeated pagination cursor", async () => {
    const actor = {
      strategy_list_studies: () =>
        Promise.resolve(
          ok(Array.from({ length: 100 }, () => studyRecord(99))),
        ),
    } as unknown as KokonutStrategyActor;
    await expect(listStudies(actor, "org-1", "location-1")).rejects.toThrow(
      "repeated pagination cursor",
    );
  });

  it("routes recommendation lifecycle actions to their closed canister methods", async () => {
    const calls: string[] = [];
    const record = recommendationRecord(1);
    const actor = {
      strategy_submit_recommendation: () => {
        calls.push("submit");
        return Promise.resolve(ok(record));
      },
      strategy_verify_recommendation: () => {
        calls.push("verify");
        return Promise.resolve(ok(record));
      },
      strategy_reject_recommendation: () => {
        calls.push("reject");
        return Promise.resolve(ok(record));
      },
      strategy_rework_recommendation: () => {
        calls.push("rework");
        return Promise.resolve(ok(record));
      },
      strategy_publish_recommendation: () => {
        calls.push("publish");
        return Promise.resolve(ok(record));
      },
    } as unknown as KokonutStrategyActor;
    const keyInput = {
      organization_id: "org-1",
      study_key: "study-1",
      recommendation_key: "recommendation-1",
    };
    await transitionRecommendation(actor, keyInput, "submit", "key-submit-0001");
    await transitionRecommendation(
      actor,
      { ...keyInput, reason: "independent" },
      "verify",
      "key-verify-0001",
    );
    await transitionRecommendation(
      actor,
      { ...keyInput, reason: "not supported" },
      "reject",
      "key-reject-0001",
    );
    await transitionRecommendation(
      actor,
      { ...keyInput, reason: "rework" },
      "rework",
      "key-rework-0001",
    );
    await transitionRecommendation(actor, keyInput, "publish", "key-publish-0001");
    expect(calls).toEqual(["submit", "verify", "reject", "rework", "publish"]);
  });

  it("reuses an idempotency key only for the same action and payload", () => {
    const first = strategyIdempotencyKey(null, "study-create", {
      study_key: "study-1",
      version: 1n,
    });
    const retry = strategyIdempotencyKey(first, "study-create", {
      study_key: "study-1",
      version: 1n,
    });
    const changed = strategyIdempotencyKey(first, "study-create", {
      study_key: "study-1",
      version: 2n,
    });
    const otherAction = strategyIdempotencyKey(first, "objective-create", {
      study_key: "study-1",
      version: 1n,
    });
    expect(retry).toBe(first);
    expect(changed.key).not.toBe(first.key);
    expect(otherAction.key).not.toBe(first.key);
    expect(first.key).toMatch(/^strategy-study-create-/);
  });
});
describe("strategy route dependencies", () => {
  it("does not import the legacy Gateway operator client", async () => {
    const { readFileSync } = await import("node:fs");
    const { join } = await import("node:path");
    const directory = join(
      process.cwd(),
      "apps/control-plane/src/modules/governance",
    );
    for (const file of [
      "StrategyWorkspace.tsx",
      "StrategyDelphiPage.tsx",
      "DelphiRecommendationReviewPage.tsx",
      "StrategyObjectivesPage.tsx",
      "strategyData.ts",
    ]) {
      expect(readFileSync(join(directory, file), "utf8")).not.toContain(
        "@kokonut/operator-client",
      );
    }
  });
});
