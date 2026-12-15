import { describe, expect, it } from "vitest";

import {
  ImportApprovalStatus,
  type ImportExecutionRecord,
  type ImportPlanRecord,
  type KokonutImportActor,
} from "@kokonut/icp-client";

import {
  applyImport,
  createPlan,
  decidePlan,
  describeImportError,
  importIdempotencyKey,
  isDigest,
  listPlans,
  parseMappings,
  parseRecords,
  parseTargetIdentities,
  parseTargetReceipts,
  unwrapImport,
  ImportErrorFailure,
} from "./importData";

const HASH_A = "a".repeat(64);
const HASH_B = "b".repeat(64);

function ok<T>(value: T): { Ok: T } {
  return { Ok: value };
}

function plan(index: number): ImportPlanRecord {
  return {
    organization_id: "org-1",
    location_id: "location-1",
    plan: {
      plan_key: `plan-${index}`,
      source: {
        source_id: "legacy-pg",
        source_version: 1,
        checksum: HASH_A,
        tenant_scope: "org-1",
        row_count: 10n,
        private: true,
      },
      mappings: [],
      records: [],
      created_by: "creator",
      created_at_ns: 1n,
      approval: {
        plan_key: `plan-${index}`,
        requested_by: "creator",
        approved_by: undefined,
        status: ImportApprovalStatus.Requested,
        reason: undefined,
        approved_at_ns: undefined,
      },
    },
  };
}

function execution(): ImportExecutionRecord {
  return {
    organization_id: "org-1",
    location_id: "location-1",
    plan_key: "plan-1",
    reconciliation: {
      dry_run: {
        plan_key: "plan-1",
        source: plan(1).plan.source,
        results: [],
        accepted: 1n,
        rejected: 0n,
        conflicts: 0n,
        replay_keys: ["replay-1"],
      },
      approval: {
        plan_key: "plan-1",
        requested_by: "creator",
        approved_by: "reviewer",
        status: ImportApprovalStatus.Approved,
        reason: "checked",
        approved_at_ns: 2n,
      },
      applied: 1n,
      rolled_back: 0n,
      replay_keys: ["replay-1"],
    },
    target_receipts: [],
    executed_by: "creator",
    executed_at_ns: 3n,
    rollback_receipts: [],
    rollback_reason: undefined,
    rolled_back_by: undefined,
    rolled_back_at_ns: undefined,
  };
}

describe("importData typed client", () => {
  it("unwraps closed import errors", () => {
    expect(unwrapImport(ok(42))).toBe(42);
    const invalid = { __kind__: "InvalidInput", InvalidInput: "bad plan" } as const;
    expect(() => unwrapImport({ Err: invalid })).toThrow(ImportErrorFailure);
    expect(describeImportError(invalid)).toBe("bad plan");
    expect(
      describeImportError({ __kind__: "NotFound", NotFound: null }),
    ).toContain("not found");
  });

  it("forwards plan creation with its idempotency key", async () => {
    let received: { input: unknown; key: string } | null = null;
    const actor = {
      import_create_plan: (input: unknown, key: string) => {
        received = { input, key };
        return Promise.resolve(ok(plan(1)));
      },
    } as unknown as KokonutImportActor;
    const input = {
      organization_id: "org-1",
      location_id: "location-1",
      plan_key: "plan-1",
      source: plan(1).plan.source,
      mappings: [],
      records: [],
    };
    await createPlan(actor, input, "import-plan-0001");
    expect(received).toEqual({ input, key: "import-plan-0001" });
  });

  it("follows stable plan cursors", async () => {
    const calls: Array<{ after: string | null; limit: number | null }> = [];
    const actor = {
      import_list_plans: (
        _organization: string,
        _location: string,
        after: string | null,
        limit: number | null,
      ) => {
        calls.push({ after, limit });
        if (calls.length === 1) {
          return Promise.resolve(
            ok(Array.from({ length: 100 }, (_, index) => plan(index))),
          );
        }
        return Promise.resolve(ok([plan(100)]));
      },
    } as unknown as KokonutImportActor;
    await expect(listPlans(actor, "org-1", "location-1")).resolves.toHaveLength(101);
    expect(calls).toEqual([
      { after: null, limit: 100 },
      { after: "plan-99", limit: 100 },
    ]);
  });

  it("routes independent decisions and apply", async () => {
    const calls: string[] = [];
    const actor = {
      import_approve_plan: () => {
        calls.push("approve");
        return Promise.resolve(ok(plan(1)));
      },
      import_reject_plan: () => {
        calls.push("reject");
        return Promise.resolve(ok(plan(1)));
      },
      import_apply: () => {
        calls.push("apply");
        return Promise.resolve(ok(execution()));
      },
    } as unknown as KokonutImportActor;
    const decision = {
      organization_id: "org-1",
      location_id: "location-1",
      plan_key: "plan-1",
      reason: "independent",
    };
    await decidePlan(actor, decision, "approve", "import-approve-0001");
    await decidePlan(actor, decision, "reject", "import-reject-0001");
    await applyImport(
      actor,
      {
        organization_id: "org-1",
        location_id: "location-1",
        plan_key: "plan-1",
        target_receipts: [],
      },
      "import-apply-0001",
    );
    expect(calls).toEqual(["approve", "reject", "apply"]);
  });

  it("parses mappings, records, target identities, and receipts", () => {
    expect(
      parseMappings("mapping-1|farm|source-1|farm_activity|target-1"),
    ).toEqual([
      {
        mapping_key: "mapping-1",
        source_kind: "farm",
        source_id: "source-1",
        target_kind: "farm_activity",
        target_id: "target-1",
      },
    ]);
    expect(
      parseRecords(`record-1|farm|source-1|farm_activity|${HASH_B}|1`),
    ).toEqual([
      {
        record_key: "record-1",
        source_kind: "farm",
        source_id: "source-1",
        target_kind: "farm_activity",
        payload_digest: HASH_B,
        source_version: 1,
      },
    ]);
    expect(parseTargetIdentities("farm_activity|target-1")).toEqual([
      { target_kind: "farm_activity", target_id: "target-1" },
    ]);
    expect(
      parseTargetReceipts(
        `record-1|farm_activity|target-1|${HASH_B}|target-apply-1`,
      ),
    ).toEqual([
      {
        record_key: "record-1",
        target_kind: "farm_activity",
        target_id: "target-1",
        payload_digest: HASH_B,
        idempotency_key: "target-apply-1",
      },
    ]);
    expect(() => parseMappings("too|few")).toThrow("5 non-empty fields");
    expect(() =>
      parseRecords("record-1|farm|source-1|farm_activity|bad|1"),
    ).toThrow("64 hex");
  });

  it("validates digests and idempotency payload binding", () => {
    expect(isDigest(HASH_A)).toBe(true);
    expect(isDigest("bad")).toBe(false);
    const first = importIdempotencyKey(null, "apply", { count: 1n });
    expect(importIdempotencyKey(first, "apply", { count: 1n })).toBe(first);
    expect(importIdempotencyKey(first, "apply", { count: 2n }).key).not.toBe(
      first.key,
    );
    expect(first.key).toMatch(/^import-apply-/);
  });
});
