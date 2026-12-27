import { useCallback, useEffect, useState, type FormEvent } from "react";

import type {
  TrueCostEntry,
  TrueCostEntryInput,
  TrueCostStatement,
} from "@kokonut/icp-client";

import { useIcpSessionContext } from "../auth/IcpSessionProvider";
import { listLocations, listOrganizations } from "./locationSetupData";
import { TrueCostControls } from "./TrueCostControls";
import {
  listTrueCostEntries,
  recordTrueCostEntry,
  transitionTrueCostEntry,
  trueCostStatement,
  type TrueCostTransition,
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

function optionalText(value: string): string | undefined {
  const trimmed = value.trim();
  return trimmed === "" ? undefined : trimmed;
}

function optionalVersion(value: string): number | undefined {
  const trimmed = value.trim();
  if (trimmed === "") return undefined;
  const parsed = Number(trimmed);
  if (!Number.isInteger(parsed) || parsed < 1) {
    throw new Error("Source version must be a positive integer.");
  }
  return parsed;
}

const LEDGER_KINDS = [
  "MarketCost",
  "MarketRevenue",
  "HiddenCost",
  "NaturalCapital",
  "SocialCapital",
] as const;

const COST_CATEGORIES = [
  "Pollution",
  "Health",
  "Social",
  "Environmental",
  "Knowledge",
  "Intergenerational",
  "Other",
] as const;

const VALUATION_METHODS = [
  "MarketPrice",
  "ReplacementCost",
  "DamageCost",
  "WillingnessToPay",
  "SocialCostOfCarbon",
  "BenefitTransfer",
  "IntegratedValuation",
  "Other",
] as const;

function variantKey(value: object): string {
  return Object.keys(value)[0] ?? "Unknown";
}

function variant<T>(label: string): T {
  return { [label]: null } as T;
}

const TRANSITIONS: { key: TrueCostTransition; label: string }[] = [
  { key: "verify", label: "Verify" },
  { key: "reject", label: "Reject" },
  { key: "rework", label: "Rework" },
  { key: "publish", label: "Publish" },
];

const STATEMENT_FIELDS: { key: keyof TrueCostStatement; label: string }[] = [
  { key: "market_cost", label: "Market cost" },
  { key: "market_revenue", label: "Market revenue" },
  { key: "market_profit", label: "Market profit" },
  { key: "hidden_costs", label: "Hidden costs" },
  { key: "natural_capital", label: "Natural capital" },
  { key: "social_capital", label: "Social capital" },
  { key: "true_profit", label: "True profit" },
];

export function TrueCostPage() {
  const { actor, state } = useIcpSessionContext();
  const signedIn = state.status === "signed-in";
  const [organizations, setOrganizations] = useState<{ id: string; name: string }[]>([]);
  const [locations, setLocations] = useState<{ id: string; name: string }[]>([]);
  const [organizationId, setOrganizationId] = useState("");
  const [locationId, setLocationId] = useState("");
  const [entries, setEntries] = useState<TrueCostEntry[]>([]);
  const [after, setAfter] = useState<string | null>(null);
  const [nextAfter, setNextAfter] = useState<string | null>(null);
  const [scanned, setScanned] = useState(0);
  const [statement, setStatement] = useState<TrueCostStatement | null>(null);
  const [statementLocation, setStatementLocation] = useState("");
  const [statementStart, setStatementStart] = useState("");
  const [statementEnd, setStatementEnd] = useState("");
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState("");
  const [reason, setReason] = useState("");

  const [entryKey, setEntryKey] = useState("");
  const [kind, setKind] = useState("MarketCost");
  const [amount, setAmount] = useState("1");
  const [periodStart, setPeriodStart] = useState("0");
  const [periodEnd, setPeriodEnd] = useState("0");
  const [sourceRecord, setSourceRecord] = useState("");
  const [sourceSystem, setSourceSystem] = useState("");
  const [sourceId, setSourceId] = useState("");
  const [sourceVersion, setSourceVersion] = useState("");
  const [entryEvidence, setEntryEvidence] = useState("");
  const [costCategory, setCostCategory] = useState("Pollution");
  const [valuationMethod, setValuationMethod] = useState("MarketPrice");
  const [description, setDescription] = useState("");
  const [pending, setPending] = useState("");

  useEffect(() => {
    if (!actor || !signedIn) {
      setOrganizations([]);
      setOrganizationId("");
      return;
    }
    let active = true;
    void listOrganizations(actor)
      .then((loaded) => {
        if (!active) return;
        setOrganizations(loaded.map((organization) => ({
          id: organization.id,
          name: organization.name,
        })));
        setOrganizationId((selected) =>
          loaded.some((organization) => organization.id === selected)
            ? selected
            : loaded[0]?.id ?? "",
        );
      })
      .catch((cause: unknown) => {
        if (active) setError(errorMessage(cause));
      });
    return () => {
      active = false;
    };
  }, [actor, signedIn]);

  useEffect(() => {
    if (!actor || !signedIn || !organizationId) {
      setLocations([]);
      setLocationId("");
      return;
    }
    let active = true;
    void listLocations(actor, organizationId)
      .then((loaded) => {
        if (!active) return;
        setLocations(loaded.map((location) => ({
          id: location.id,
          name: location.name,
        })));
        setLocationId((selected) =>
          loaded.some((location) => location.id === selected)
            ? selected
            : loaded[0]?.id ?? "",
        );
        setAfter(null);
      })
      .catch((cause: unknown) => {
        if (active) setError(errorMessage(cause));
      });
    return () => {
      active = false;
    };
  }, [actor, signedIn, organizationId]);

  const refresh = useCallback(async () => {
    if (!actor || !organizationId) {
      setEntries([]);
      setStatement(null);
      return;
    }
    setLoading(true);
    setError("");
    try {
      const [page, statementResult] = await Promise.all([
        listTrueCostEntries(actor, organizationId, after, 25),
        trueCostStatement(
          actor,
          organizationId,
          statementLocation || null,
          statementStart.trim() ? BigInt(statementStart) : null,
          statementEnd.trim() ? BigInt(statementEnd) : null,
        ),
      ]);
      setEntries(page.entries);
      setNextAfter(page.next_after_entry_key?.[0] ?? null);
      setScanned(page.scanned);
      setStatement(statementResult);
    } catch (cause) {
      setError(errorMessage(cause));
    } finally {
      setLoading(false);
    }
  }, [actor, organizationId, after, statementLocation, statementStart, statementEnd]);

  useEffect(() => {
    void refresh();
  }, [refresh]);

  async function handleCreate(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    if (!actor || !organizationId || !locationId) return;
    setPending("entry");
    setError("");
    try {
      const parsedAmount = BigInt(amount || "0");
      if (parsedAmount <= 0n) {
        throw new Error("Amount must be a positive USD-cent integer.");
      }
      const market = kind === "MarketCost" || kind === "MarketRevenue";
      if (!market && costCategory === "") {
        throw new Error("Non-market entries require a cost category.");
      }
      const sourceRecordValue = optionalText(sourceRecord);
      const sourceSystemValue = optionalText(sourceSystem);
      const sourceIdValue = optionalText(sourceId);
      const versionValue = optionalVersion(sourceVersion);
      const descriptionValue = optionalText(description);
      const input: TrueCostEntryInput = {
        organization_id: organizationId,
        entry_key: entryKey.trim(),
        kind: variant(kind),
        amount: parsedAmount,
        location_id: locationId,
        period_start_ns: BigInt(periodStart || "0"),
        period_end_ns: BigInt(periodEnd || "0"),
        source_record: sourceRecordValue ? [sourceRecordValue] : [],
        source_version: versionValue ? [versionValue] : [],
        evidence_refs: evidenceRefs(entryEvidence),
        cost_category: market ? [] : [variant(costCategory)],
        valuation_method: variant(valuationMethod),
        description: descriptionValue ? [descriptionValue] : [],
        cost_subcategory: [],
        affected_population: [],
        uncertainty_level: [],
        source_system: sourceSystemValue ? [sourceSystemValue] : [],
        source_id: sourceIdValue ? [sourceIdValue] : [],
      };
      await recordTrueCostEntry(
        actor,
        input,
        `true-cost-entry-${crypto.randomUUID()}`,
      );
      setEntryKey("");
      setAfter(null);
      await refresh();
    } catch (cause) {
      setError(errorMessage(cause));
    } finally {
      setPending("");
    }
  }

  async function handleTransition(
    entry: TrueCostEntry,
    transition: TrueCostTransition,
  ) {
    if (!actor) return;
    setError("");
    try {
      await transitionTrueCostEntry(
        actor,
        transition,
        entry.organization_id,
        entry.entry_key,
        reason.trim(),
        `true-cost-${transition}-${crypto.randomUUID()}`,
      );
      setReason("");
      await refresh();
    } catch (cause) {
      setError(errorMessage(cause));
    }
  }

  if (!signedIn) {
    return (
      <section>
        <p className="eyebrow">True cost</p>
        <h2>Sign in to view true-cost accounting</h2>
        <p className="lead">This workspace uses the same Internet Identity session as the control plane.</p>
      </section>
    );
  }

  return (
    <section aria-labelledby="true-cost-heading">
      <p className="eyebrow">True cost</p>
      <h2 id="true-cost-heading">Ledger, statement, and controls</h2>
      <p className="lead">
        Record market and non-market entries, apply independent review, and read
        the verified/published statement. Amounts are USD cents; no currency
        conversion, credit, payment, or automatic valuation is performed.
      </p>

      <div className="workflow-grid">
        <label>
          Organization
          <select
            value={organizationId}
            onChange={(event) => setOrganizationId(event.target.value)}
          >
            {organizations.map((organization) => (
              <option key={organization.id} value={organization.id}>
                {organization.name}
              </option>
            ))}
          </select>
        </label>
        <label>
          Location
          <select value={locationId} onChange={(event) => setLocationId(event.target.value)}>
            {locations.map((location) => (
              <option key={location.id} value={location.id}>
                {location.name}
              </option>
            ))}
          </select>
        </label>
      </div>

      {error && <p role="alert">{error}</p>}
      {loading && <p role="status">Loading true-cost records…</p>}

      <h3>Verified/published statement</h3>
      <div className="workflow-grid">
        <label>
          Statement location
          <select
            value={statementLocation}
            onChange={(event) => setStatementLocation(event.target.value)}
          >
            <option value="">All locations</option>
            {locations.map((location) => (
              <option key={location.id} value={location.id}>
                {location.name}
              </option>
            ))}
          </select>
        </label>
        <label>
          Period start (ns, optional)
          <input value={statementStart} onChange={(event) => setStatementStart(event.target.value)} />
        </label>
        <label>
          Period end (ns, optional)
          <input value={statementEnd} onChange={(event) => setStatementEnd(event.target.value)} />
        </label>
      </div>
      {statement && (
        <ul>
          {STATEMENT_FIELDS.map((field) => (
            <li key={field.key}>
              {field.label}: {statement[field.key][0].toString()} cents
            </li>
          ))}
        </ul>
      )}

      <h3>Record a ledger entry</h3>
      <form onSubmit={(event) => void handleCreate(event)}>
        <label>
          Entry key
          <input value={entryKey} onChange={(event) => setEntryKey(event.target.value)} required />
        </label>
        <label>
          Kind
          <select value={kind} onChange={(event) => setKind(event.target.value)}>
            {LEDGER_KINDS.map((value) => (
              <option key={value} value={value}>
                {value}
              </option>
            ))}
          </select>
        </label>
        <label>
          Amount (USD cents)
          <input value={amount} onChange={(event) => setAmount(event.target.value)} />
        </label>
        <label>
          Period start (ns)
          <input value={periodStart} onChange={(event) => setPeriodStart(event.target.value)} />
        </label>
        <label>
          Period end (ns)
          <input value={periodEnd} onChange={(event) => setPeriodEnd(event.target.value)} />
        </label>
        <label>
          Cost category (non-market only)
          <select value={costCategory} onChange={(event) => setCostCategory(event.target.value)}>
            {COST_CATEGORIES.map((value) => (
              <option key={value} value={value}>
                {value}
              </option>
            ))}
          </select>
        </label>
        <label>
          Valuation method
          <select value={valuationMethod} onChange={(event) => setValuationMethod(event.target.value)}>
            {VALUATION_METHODS.map((value) => (
              <option key={value} value={value}>
                {value}
              </option>
            ))}
          </select>
        </label>
        <label>
          Source record (optional)
          <input value={sourceRecord} onChange={(event) => setSourceRecord(event.target.value)} />
        </label>
        <label>
          Source version (optional)
          <input value={sourceVersion} onChange={(event) => setSourceVersion(event.target.value)} />
        </label>
        <label>
          Source system (optional)
          <input value={sourceSystem} onChange={(event) => setSourceSystem(event.target.value)} />
        </label>
        <label>
          Source id (optional)
          <input value={sourceId} onChange={(event) => setSourceId(event.target.value)} />
        </label>
        <label>
          Evidence references (comma-separated)
          <input value={entryEvidence} onChange={(event) => setEntryEvidence(event.target.value)} />
        </label>
        <label>
          Description (optional)
          <input value={description} onChange={(event) => setDescription(event.target.value)} />
        </label>
        <button type="submit" disabled={pending !== ""}>
          {pending === "entry" ? "Recording…" : "Record ledger entry"}
        </button>
      </form>

      <h3>Ledger entries</h3>
      <label>
        Review reason
        <input value={reason} onChange={(event) => setReason(event.target.value)} />
      </label>
      <p>
        Scanned {scanned} entr{scanned === 1 ? "y" : "ies"} on this page.
      </p>
      {entries.length === 0 ? (
        <p>No true-cost entries for this organization.</p>
      ) : (
        <ul>
          {entries.map((entry) => (
            <li key={entry.entry_key}>
              <strong>{entry.entry_key}</strong> · {variantKey(entry.kind)} · {entry.amount.toString()} cents · {variantKey(entry.status)}
              <div>
                {TRANSITIONS.map((transition) => (
                  <button
                    key={transition.key}
                    type="button"
                    onClick={() => void handleTransition(entry, transition.key)}
                  >
                    {transition.label}
                  </button>
                ))}
              </div>
            </li>
          ))}
        </ul>
      )}
      <div>
        <button type="button" onClick={() => setAfter(null)} disabled={after === null}>
          First page
        </button>
        <button type="button" onClick={() => setAfter(nextAfter)} disabled={!nextAfter}>
          Next page
        </button>
      </div>

      <h3>Controls</h3>
      {actor && organizationId && (
        <TrueCostControls actor={actor} organizationId={organizationId} />
      )}
    </section>
  );
}