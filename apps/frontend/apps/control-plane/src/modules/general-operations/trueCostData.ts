import type {
  Budget,
  BudgetInput,
  CapitalFlow,
  CapitalFlowInput,
  CoreError,
  CostAllocation,
  CostAllocationInput,
  KokonutCoreActor,
  Reconciliation,
  ReconciliationInput,
  Reserve,
  ReserveInput,
  TrueCostEntry,
  TrueCostEntryInput,
  TrueCostEntryPage,
  TrueCostStatement,
} from "@kokonut/icp-client";

import { toCandidOpt, unwrap } from "./locationSetupData";

export type TrueCostTransition = "verify" | "reject" | "rework" | "publish";
export type ReserveDecision = "approve" | "reject";

export async function listTrueCostEntries(
  actor: KokonutCoreActor,
  organizationId: string,
  after: string | null = null,
  limit: number | null = 25,
): Promise<TrueCostEntryPage> {
  return unwrap(
    await actor.list_true_cost_entries(
      organizationId,
      toCandidOpt(after),
      toCandidOpt(limit),
    ),
  );
}

export async function recordTrueCostEntry(
  actor: KokonutCoreActor,
  input: TrueCostEntryInput,
  idempotencyKey: string,
): Promise<TrueCostEntry> {
  return unwrap(await actor.record_true_cost_entry(input, idempotencyKey));
}

export async function transitionTrueCostEntry(
  actor: KokonutCoreActor,
  transition: TrueCostTransition,
  organizationId: string,
  entryKey: string,
  reason: string,
  idempotencyKey: string,
): Promise<TrueCostEntry> {
  switch (transition) {
    case "verify":
      return unwrap(
        await actor.verify_true_cost_entry(
          organizationId,
          entryKey,
          reason,
          idempotencyKey,
        ),
      );
    case "reject":
      return unwrap(
        await actor.reject_true_cost_entry(
          organizationId,
          entryKey,
          reason,
          idempotencyKey,
        ),
      );
    case "rework":
      return unwrap(
        await actor.rework_true_cost_entry(
          organizationId,
          entryKey,
          reason,
          idempotencyKey,
        ),
      );
    case "publish":
      return unwrap(
        await actor.publish_true_cost_entry(
          organizationId,
          entryKey,
          reason,
          idempotencyKey,
        ),
      );
  }
}

export async function trueCostStatement(
  actor: KokonutCoreActor,
  organizationId: string,
  locationId: string | null = null,
  periodStartNs: bigint | null = null,
  periodEndNs: bigint | null = null,
): Promise<TrueCostStatement> {
  return unwrap(
    await actor.get_true_cost_statement(
      organizationId,
      toCandidOpt(locationId),
      toCandidOpt(periodStartNs),
      toCandidOpt(periodEndNs),
    ),
  );
}

export async function recordCostAllocation(
  actor: KokonutCoreActor,
  input: CostAllocationInput,
  idempotencyKey: string,
): Promise<CostAllocation> {
  return unwrap(await actor.record_cost_allocation(input, idempotencyKey));
}

export async function recordCapitalFlow(
  actor: KokonutCoreActor,
  input: CapitalFlowInput,
  idempotencyKey: string,
): Promise<CapitalFlow> {
  return unwrap(await actor.record_capital_flow(input, idempotencyKey));
}

export async function recordTrueCostBudget(
  actor: KokonutCoreActor,
  input: BudgetInput,
  idempotencyKey: string,
): Promise<Budget> {
  return unwrap(await actor.record_true_cost_budget(input, idempotencyKey));
}

export async function proposeTrueCostReserve(
  actor: KokonutCoreActor,
  input: ReserveInput,
  idempotencyKey: string,
): Promise<Reserve> {
  return unwrap(await actor.propose_true_cost_reserve(input, idempotencyKey));
}

export async function decideTrueCostReserve(
  actor: KokonutCoreActor,
  decision: ReserveDecision,
  organizationId: string,
  reserveKey: string,
  reason: string,
  idempotencyKey: string,
): Promise<Reserve> {
  if (decision === "approve") {
    return unwrap(
      await actor.approve_true_cost_reserve(
        organizationId,
        reserveKey,
        reason,
        idempotencyKey,
      ),
    );
  }
  return unwrap(
    await actor.reject_true_cost_reserve(
      organizationId,
      reserveKey,
      reason,
      idempotencyKey,
    ),
  );
}

export async function reconcileTrueCost(
  actor: KokonutCoreActor,
  input: ReconciliationInput,
  idempotencyKey: string,
): Promise<Reconciliation> {
  return unwrap(await actor.reconcile_true_cost(input, idempotencyKey));
}

export type TrueCostDataError = CoreError;