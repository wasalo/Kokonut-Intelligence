import { readFileSync } from "node:fs";
import { join } from "node:path";

import { describe, expect, it } from "vitest";

import type {
  Budget,
  CapitalFlow,
  CostAllocation,
  KokonutCoreActor,
  Reconciliation,
  Reserve,
  TrueCostEntry,
  TrueCostEntryInput,
  TrueCostEntryPage,
  TrueCostStatement,
} from "@kokonut/icp-client";

import {
  decideTrueCostReserve,
  listTrueCostEntries,
  proposeTrueCostReserve,
  recordCapitalFlow,
  recordCostAllocation,
  recordTrueCostBudget,
  recordTrueCostEntry,
  reconcileTrueCost,
  transitionTrueCostEntry,
  trueCostStatement,
} from "./trueCostData";

function actorWith(overrides: Record<string, unknown>): KokonutCoreActor {
  return overrides as unknown as KokonutCoreActor;
}

describe("true-cost data", () => {
  it("pages ledger entries and records a new entry", async () => {
    const entry = { entry_key: "entry-1" } as TrueCostEntry;
    const page: TrueCostEntryPage = {
      entries: [entry],
      next_after_entry_key: [],
      scanned: 1,
    };
    let captured: { input: TrueCostEntryInput; key: string } | null = null;
    const actor = actorWith({
      list_true_cost_entries: async () => ({ Ok: page }),
      record_true_cost_entry: async (input: TrueCostEntryInput, key: string) => {
        captured = { input, key };
        return { Ok: entry };
      },
    });
    const input = { entry_key: "entry-1" } as TrueCostEntryInput;

    await expect(listTrueCostEntries(actor, "org-1", null, 25)).resolves.toBe(page);
    await expect(recordTrueCostEntry(actor, input, "true-cost-1")).resolves.toBe(entry);
    expect(captured).toEqual({ input, key: "true-cost-1" });
  });

  it("routes lifecycle transitions to the matching method", async () => {
    const entry = { entry_key: "entry-1" } as TrueCostEntry;
    const calls: string[] = [];
    const actor = actorWith({
      verify_true_cost_entry: async () => {
        calls.push("verify");
        return { Ok: entry };
      },
      reject_true_cost_entry: async () => {
        calls.push("reject");
        return { Ok: entry };
      },
      rework_true_cost_entry: async () => {
        calls.push("rework");
        return { Ok: entry };
      },
      publish_true_cost_entry: async () => {
        calls.push("publish");
        return { Ok: entry };
      },
    });

    for (const transition of ["verify", "reject", "rework", "publish"] as const) {
      await transitionTrueCostEntry(
        actor,
        transition,
        "org-1",
        "entry-1",
        "independent review",
        `true-cost-${transition}-1`,
      );
    }
    expect(calls).toEqual(["verify", "reject", "rework", "publish"]);
  });

  it("reads statements with optional location and period filters", async () => {
    const statement = { true_profit: [1n] } as unknown as TrueCostStatement;
    let captured: unknown[] = [];
    const actor = actorWith({
      get_true_cost_statement: async (...args: unknown[]) => {
        captured = args;
        return { Ok: statement };
      },
    });

    await expect(
      trueCostStatement(actor, "org-1", "loc-1", 10n, 20n),
    ).resolves.toBe(statement);
    expect(captured).toEqual(["org-1", ["loc-1"], [10n], [20n]]);
  });

  it("registers /ops/true-cost in General Operations", () => {
    const moduleSource = readFileSync(
      join(
        process.cwd(),
        "apps/control-plane/src/modules/general-operations/GeneralOperationsModule.tsx",
      ),
      "utf8",
    );
    expect(moduleSource).toContain('to: "/ops/true-cost"');
    expect(moduleSource).toContain('path="true-cost"');
  });

  it("delegates allocations, capital flows, budgets, reserves, and reconciliation", async () => {
    const allocation = { allocation_key: "allocation-1" } as CostAllocation;
    const flow = { flow_key: "flow-1" } as CapitalFlow;
    const budget = { budget_key: "budget-1" } as Budget;
    const reserve = { reserve_key: "reserve-1" } as Reserve;
    const reconciliation = {
      reconciliation_key: "reconciliation-1",
    } as Reconciliation;
    const calls: string[] = [];
    const actor = actorWith({
      record_cost_allocation: async () => {
        calls.push("allocation");
        return { Ok: allocation };
      },
      record_capital_flow: async () => {
        calls.push("flow");
        return { Ok: flow };
      },
      record_true_cost_budget: async () => {
        calls.push("budget");
        return { Ok: budget };
      },
      propose_true_cost_reserve: async () => {
        calls.push("propose");
        return { Ok: reserve };
      },
      approve_true_cost_reserve: async () => {
        calls.push("approve");
        return { Ok: reserve };
      },
      reject_true_cost_reserve: async () => {
        calls.push("reject");
        return { Ok: reserve };
      },
      reconcile_true_cost: async () => {
        calls.push("reconcile");
        return { Ok: reconciliation };
      },
    });

    await recordCostAllocation(actor, {} as never, "allocation-key-1");
    await recordCapitalFlow(actor, {} as never, "flow-key-1");
    await recordTrueCostBudget(actor, {} as never, "budget-key-1");
    await proposeTrueCostReserve(actor, {} as never, "reserve-key-1");
    await decideTrueCostReserve(
      actor,
      "approve",
      "org-1",
      "reserve-1",
      "approved",
      "reserve-approve-1",
    );
    await decideTrueCostReserve(
      actor,
      "reject",
      "org-1",
      "reserve-1",
      "rejected",
      "reserve-reject-1",
    );
    await reconcileTrueCost(actor, {} as never, "reconciliation-key-1");

    expect(calls).toEqual([
      "allocation",
      "flow",
      "budget",
      "propose",
      "approve",
      "reject",
      "reconcile",
    ]);
  });
});