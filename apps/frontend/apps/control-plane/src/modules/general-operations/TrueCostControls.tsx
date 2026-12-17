import { useState, type FormEvent } from "react";

import type {
  Budget,
  CapitalFlow,
  CostAllocation,
  KokonutCoreActor,
  Reconciliation,
  Reserve,
} from "@kokonut/icp-client";

import {
  decideTrueCostReserve,
  proposeTrueCostReserve,
  recordCapitalFlow,
  recordCostAllocation,
  recordTrueCostBudget,
  reconcileTrueCost,
} from "./trueCostData";

function errorMessage(error: unknown): string {
  return error instanceof Error ? error.message : "The request could not be completed.";
}

function evidenceRefs(value: string): string[] {
  return value
    .split(",")
    .map((entry) => entry.trim())
    .filter(Boolean);
}

function variantKey(value: object): string {
  return Object.keys(value)[0] ?? "Unknown";
}

function cents(value: string): bigint {
  return BigInt(value.trim() || "0");
}

function positiveCents(value: string): bigint {
  const parsed = cents(value);
  if (parsed <= 0n) {
    throw new Error("Amount must be a positive USD-cent integer.");
  }
  return parsed;
}

function Field({
  label,
  value,
  onChange,
  required = false,
}: {
  label: string;
  value: string;
  onChange: (value: string) => void;
  required?: boolean;
}) {
  return (
    <label>
      {label}
      <input
        value={value}
        onChange={(event) => onChange(event.target.value)}
        required={required}
      />
    </label>
  );
}

export function TrueCostControls({
  actor,
  organizationId,
}: {
  actor: KokonutCoreActor;
  organizationId: string;
}) {
  const [pending, setPending] = useState("");
  const [error, setError] = useState("");

  const [allocationKey, setAllocationKey] = useState("");
  const [sourceEntry, setSourceEntry] = useState("");
  const [targetEntry, setTargetEntry] = useState("");
  const [allocationAmount, setAllocationAmount] = useState("1");
  const [allocationReason, setAllocationReason] = useState("");
  const [allocationEvidence, setAllocationEvidence] = useState("");
  const [allocation, setAllocation] = useState<CostAllocation | null>(null);

  const [flowKey, setFlowKey] = useState("");
  const [flowFrom, setFlowFrom] = useState("");
  const [flowTo, setFlowTo] = useState("");
  const [flowAmount, setFlowAmount] = useState("1");
  const [flowReason, setFlowReason] = useState("");
  const [flowEvidence, setFlowEvidence] = useState("");
  const [flow, setFlow] = useState<CapitalFlow | null>(null);

  const [budgetKey, setBudgetKey] = useState("");
  const [budgetStart, setBudgetStart] = useState("0");
  const [budgetEnd, setBudgetEnd] = useState("0");
  const [planned, setPlanned] = useState("0");
  const [actual, setActual] = useState("0");
  const [budgetReason, setBudgetReason] = useState("");
  const [budget, setBudget] = useState<Budget | null>(null);

  const [reserveKey, setReserveKey] = useState("");
  const [reserveAmount, setReserveAmount] = useState("1");
  const [reserveReason, setReserveReason] = useState("");
  const [reserveDecisionReason, setReserveDecisionReason] = useState("");
  const [reserves, setReserves] = useState<Reserve[]>([]);

  const [reconciliationKey, setReconciliationKey] = useState("");
  const [expected, setExpected] = useState("0");
  const [reconciliationActual, setReconciliationActual] = useState("0");
  const [reconciliationReason, setReconciliationReason] = useState("");
  const [reconciliation, setReconciliation] = useState<Reconciliation | null>(null);

  async function run(
    action: string,
    operation: () => Promise<void>,
  ): Promise<void> {
    setPending(action);
    setError("");
    try {
      await operation();
    } catch (cause) {
      setError(errorMessage(cause));
    } finally {
      setPending("");
    }
  }

  function handleAllocation(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    void run("allocation", async () => {
      const result = await recordCostAllocation(
        actor,
        {
          organization_id: organizationId,
          allocation_key: allocationKey.trim(),
          source_entry_key: sourceEntry.trim(),
          target_entry_key: targetEntry.trim(),
          amount: positiveCents(allocationAmount),
          reason: allocationReason.trim(),
          evidence_refs: evidenceRefs(allocationEvidence),
        },
        `true-cost-allocation-${crypto.randomUUID()}`,
      );
      setAllocation(result);
      setAllocationKey("");
    });
  }

  function handleFlow(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    void run("flow", async () => {
      const result = await recordCapitalFlow(
        actor,
        {
          organization_id: organizationId,
          flow_key: flowKey.trim(),
          from: flowFrom.trim(),
          to: flowTo.trim(),
          amount: positiveCents(flowAmount),
          reason: flowReason.trim(),
          evidence_refs: evidenceRefs(flowEvidence),
          location_id: [],
          flow_type: [],
          source_record: [],
        },
        `true-cost-flow-${crypto.randomUUID()}`,
      );
      setFlow(result);
      setFlowKey("");
    });
  }

  function handleBudget(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    void run("budget", async () => {
      const result = await recordTrueCostBudget(
        actor,
        {
          organization_id: organizationId,
          budget_key: budgetKey.trim(),
          period_start_ns: BigInt(budgetStart || "0"),
          period_end_ns: BigInt(budgetEnd || "0"),
          planned: cents(planned),
          actual: cents(actual),
          reason: budgetReason.trim(),
        },
        `true-cost-budget-${crypto.randomUUID()}`,
      );
      setBudget(result);
      setBudgetKey("");
    });
  }

  function handleReserve(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    void run("reserve", async () => {
      const result = await proposeTrueCostReserve(
        actor,
        {
          organization_id: organizationId,
          reserve_key: reserveKey.trim(),
          amount: positiveCents(reserveAmount),
          reason: reserveReason.trim(),
        },
        `true-cost-reserve-${crypto.randomUUID()}`,
      );
      setReserves((current) => [
        ...current.filter((candidate) => candidate.reserve_key !== result.reserve_key),
        result,
      ]);
      setReserveKey("");
    });
  }

  async function decideReserve(reserve: Reserve, decision: "approve" | "reject") {
    await run(`${decision}-${reserve.reserve_key}`, async () => {
      const result = await decideTrueCostReserve(
        actor,
        decision,
        organizationId,
        reserve.reserve_key,
        reserveDecisionReason.trim(),
        `true-cost-reserve-${decision}-${crypto.randomUUID()}`,
      );
      setReserves((current) =>
        current.map((candidate) =>
          candidate.reserve_key === result.reserve_key ? result : candidate,
        ),
      );
    });
  }

  function handleReconciliation(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    void run("reconciliation", async () => {
      const result = await reconcileTrueCost(
        actor,
        {
          organization_id: organizationId,
          reconciliation_key: reconciliationKey.trim(),
          expected: cents(expected),
          actual: cents(reconciliationActual),
          reason: reconciliationReason.trim(),
        },
        `true-cost-reconciliation-${crypto.randomUUID()}`,
      );
      setReconciliation(result);
      setReconciliationKey("");
    });
  }

  return (
    <div>
      {error && <p role="alert">{error}</p>}

      <h4>Cost allocation</h4>
      <form onSubmit={handleAllocation}>
        <Field label="Allocation key" value={allocationKey} onChange={setAllocationKey} required />
        <Field label="Source entry key" value={sourceEntry} onChange={setSourceEntry} required />
        <Field label="Target entry key" value={targetEntry} onChange={setTargetEntry} required />
        <Field label="Amount (USD cents)" value={allocationAmount} onChange={setAllocationAmount} />
        <Field label="Reason" value={allocationReason} onChange={setAllocationReason} required />
        <Field label="Evidence references (comma-separated)" value={allocationEvidence} onChange={setAllocationEvidence} />
        <button type="submit" disabled={pending !== ""}>
          {pending === "allocation" ? "Recording…" : "Record allocation"}
        </button>
      </form>
      {allocation && (
        <p>
          Allocation <strong>{allocation.allocation_key}</strong>: {allocation.amount[0].toString()} cents
        </p>
      )}

      <h4>Capital flow</h4>
      <form onSubmit={handleFlow}>
        <Field label="Flow key" value={flowKey} onChange={setFlowKey} required />
        <Field label="From" value={flowFrom} onChange={setFlowFrom} required />
        <Field label="To" value={flowTo} onChange={setFlowTo} required />
        <Field label="Amount (USD cents)" value={flowAmount} onChange={setFlowAmount} />
        <Field label="Reason" value={flowReason} onChange={setFlowReason} required />
        <Field label="Evidence references (comma-separated)" value={flowEvidence} onChange={setFlowEvidence} />
        <button type="submit" disabled={pending !== ""}>
          {pending === "flow" ? "Recording…" : "Record capital flow"}
        </button>
      </form>
      {flow && (
        <p>
          Flow <strong>{flow.flow_key}</strong>: {flow.amount[0].toString()} cents
        </p>
      )}

      <h4>Budget</h4>
      <form onSubmit={handleBudget}>
        <Field label="Budget key" value={budgetKey} onChange={setBudgetKey} required />
        <Field label="Period start (ns)" value={budgetStart} onChange={setBudgetStart} />
        <Field label="Period end (ns)" value={budgetEnd} onChange={setBudgetEnd} />
        <Field label="Planned (USD cents)" value={planned} onChange={setPlanned} />
        <Field label="Actual (USD cents)" value={actual} onChange={setActual} />
        <Field label="Reason" value={budgetReason} onChange={setBudgetReason} required />
        <button type="submit" disabled={pending !== ""}>
          {pending === "budget" ? "Recording…" : "Record budget"}
        </button>
      </form>
      {budget && (
        <p>
          Budget <strong>{budget.budget_key}</strong>: planned {budget.planned[0].toString()} cents · actual {budget.actual[0].toString()} cents
        </p>
      )}

      <h4>Reserves</h4>
      <form onSubmit={handleReserve}>
        <Field label="Reserve key" value={reserveKey} onChange={setReserveKey} required />
        <Field label="Amount (USD cents)" value={reserveAmount} onChange={setReserveAmount} />
        <Field label="Reason" value={reserveReason} onChange={setReserveReason} required />
        <button type="submit" disabled={pending !== ""}>
          {pending === "reserve" ? "Proposing…" : "Propose reserve"}
        </button>
      </form>
      <Field
        label="Reserve decision reason"
        value={reserveDecisionReason}
        onChange={setReserveDecisionReason}
      />
      {reserves.length === 0 ? (
        <p>No reserves proposed in this session.</p>
      ) : (
        <ul>
          {reserves.map((reserve) => (
            <li key={reserve.reserve_key}>
              <strong>{reserve.reserve_key}</strong> · {reserve.amount[0].toString()} cents · {variantKey(reserve.status)}
              <button
                type="button"
                disabled={pending !== "" || variantKey(reserve.status) !== "Proposed"}
                onClick={() => void decideReserve(reserve, "approve")}
              >
                Approve
              </button>
              <button
                type="button"
                disabled={pending !== "" || variantKey(reserve.status) !== "Proposed"}
                onClick={() => void decideReserve(reserve, "reject")}
              >
                Reject
              </button>
            </li>
          ))}
        </ul>
      )}

      <h4>Reconciliation</h4>
      <form onSubmit={handleReconciliation}>
        <Field label="Reconciliation key" value={reconciliationKey} onChange={setReconciliationKey} required />
        <Field label="Expected (USD cents)" value={expected} onChange={setExpected} />
        <Field label="Actual (USD cents)" value={reconciliationActual} onChange={setReconciliationActual} />
        <Field label="Reason" value={reconciliationReason} onChange={setReconciliationReason} required />
        <button type="submit" disabled={pending !== ""}>
          {pending === "reconciliation" ? "Recording…" : "Record reconciliation"}
        </button>
      </form>
      {reconciliation && (
        <p>
          Reconciliation <strong>{reconciliation.reconciliation_key}</strong>: expected {reconciliation.expected[0].toString()} cents · actual {reconciliation.actual[0].toString()} cents
        </p>
      )}
    </div>
  );
}