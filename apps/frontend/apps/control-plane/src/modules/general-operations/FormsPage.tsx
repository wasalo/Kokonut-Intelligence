import { useCallback, useEffect, useMemo, useState, type FormEvent } from "react";
import { Actor } from "@icp-sdk/core/agent";

import {
  CapitalForm,
  createKokonutFormsActor,
  ValuationMethod,
  type CapitalFormDefinition,
  type CapitalValuationInput,
  type CapitalValuationRecord,
  type CapitalValuationReportPage,
  type KokonutFormsActor,
} from "@kokonut/icp-client";

import { useIcpSessionContext } from "../auth/IcpSessionProvider";
import { configurationFromEnvironment } from "../auth/SignInPanel";
import {
  listLocations,
  listOrganizations,
} from "./locationSetupData";
import {
  createValuation,
  FormsErrorFailure,
  listCapitalForms,
  listValuations,
  transitionValuation,
  valuationReport,
  type ValuationTransition,
} from "./formsData";

function errorMessage(error: unknown): string {
  if (error instanceof FormsErrorFailure) {
    return error.message;
  }
  return error instanceof Error ? error.message : "The request could not be completed.";
}

const TRANSITIONS: { key: ValuationTransition; label: string }[] = [
  { key: "verify", label: "Verify" },
  { key: "reject", label: "Reject" },
  { key: "rework", label: "Rework" },
  { key: "publish", label: "Publish" },
];

export function FormsPage() {
  const { actor, state } = useIcpSessionContext();
  const signedIn = state.status === "signed-in";
  const formsCanisterId = (configurationFromEnvironment().formsCanisterId ?? "").trim();
  const formsActor: KokonutFormsActor | null = useMemo(() => {
    if (!actor || formsCanisterId === "") {
      return null;
    }
    const agent = Actor.agentOf(actor);
    if (!agent) {
      return null;
    }
    return createKokonutFormsActor(formsCanisterId, { agent });
  }, [actor, formsCanisterId]);

  const [organizations, setOrganizations] = useState<{ id: string; name: string }[]>([]);
  const [locations, setLocations] = useState<{ id: string; name: string }[]>([]);
  const [organizationId, setOrganizationId] = useState("");
  const [locationId, setLocationId] = useState("");
  const [forms, setForms] = useState<CapitalFormDefinition[]>([]);
  const [valuations, setValuations] = useState<CapitalValuationRecord[]>([]);
  const [report, setReport] = useState<CapitalValuationReportPage | null>(null);
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState("");
  const [valuationKey, setValuationKey] = useState("");
  const [formKey, setFormKey] = useState("natural");
  const [periodStart, setPeriodStart] = useState("0");
  const [periodEnd, setPeriodEnd] = useState("0");
  const [quantity, setQuantity] = useState("1");
  const [unit, setUnit] = useState("kg");
  const [totalValue, setTotalValue] = useState("0");
  const [valuationMethod, setValuationMethod] = useState("MarketPrice");
  const [reason, setReason] = useState("");
  const [submitting, setSubmitting] = useState(false);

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
      })
      .catch((cause: unknown) => {
        if (active) setError(errorMessage(cause));
      });
    return () => {
      active = false;
    };
  }, [actor, signedIn, organizationId]);

  const refresh = useCallback(async () => {
    if (!formsActor || !organizationId || !locationId) {
      setValuations([]);
      setReport(null);
      return;
    }
    setLoading(true);
    setError("");
    try {
      const [loadedForms, loadedValuations, loadedReport] = await Promise.all([
        listCapitalForms(formsActor),
        listValuations(formsActor, organizationId, locationId),
        valuationReport(formsActor, organizationId, locationId),
      ]);
      setForms(loadedForms);
      setValuations(loadedValuations);
      setReport(loadedReport);
    } catch (cause) {
      setError(errorMessage(cause));
    } finally {
      setLoading(false);
    }
  }, [formsActor, organizationId, locationId]);

  useEffect(() => {
    void refresh();
  }, [refresh]);

  async function handleCreate(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    if (!formsActor || !organizationId || !locationId) return;
    setSubmitting(true);
    setError("");
    try {
      const definition = forms.find((candidate) => candidate.key === formKey);
      if (!definition) {
        throw new Error("Select a Form of Capital.");
      }
      const input: CapitalValuationInput = {
        organization_id: organizationId,
        valuation_key: valuationKey.trim(),
        form: CapitalForm[definition.name as keyof typeof CapitalForm],
        location_id: locationId,
        period_start_ns: BigInt(periodStart || "0"),
        period_end_ns: BigInt(periodEnd || "0"),
        quantity_scaled: BigInt(quantity || "0"),
        unit: unit.trim(),
        total_value: [BigInt(totalValue || "0")],
        valuation_method: ValuationMethod[valuationMethod as keyof typeof ValuationMethod],
        source_record: undefined,
        source_version: undefined,
        evidence_refs: [],
      };
      await createValuation(formsActor, input, `forms-${crypto.randomUUID()}`);
      setValuationKey("");
      await refresh();
    } catch (cause) {
      setError(errorMessage(cause));
    } finally {
      setSubmitting(false);
    }
  }

  async function handleTransition(
    valuation: CapitalValuationRecord,
    transition: ValuationTransition,
  ) {
    if (!formsActor) return;
    setError("");
    try {
      await transitionValuation(
        formsActor,
        transition,
        {
          organization_id: valuation.organization_id,
          location_id: valuation.valuation.location_id,
          valuation_key: valuation.valuation.valuation_key,
          reason: reason.trim(),
        },
        `forms-${transition}-${crypto.randomUUID()}`,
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
        <p className="eyebrow">Forms of Capital</p>
        <h2>Sign in to view Forms of Capital</h2>
        <p className="lead">This workspace uses the same Internet Identity session as the control plane.</p>
      </section>
    );
  }

  if (!formsCanisterId) {
    return (
      <section>
        <p className="eyebrow">Forms of Capital</p>
        <h2>No Forms canister configured</h2>
        <p className="lead">
          Set <code>VITE_KOKONUT_FORMS_CANISTER_ID</code> to the deployed Forms canister id.
        </p>
      </section>
    );
  }

  return (
    <section aria-labelledby="forms-heading">
      <p className="eyebrow">Forms of Capital</p>
      <h2 id="forms-heading">Canonical forms and valuation records</h2>
      <p className="lead">
        Read the canonical eight forms, create draft valuations, and record independent
        review decisions. The Forms canister authorizes every operation through core.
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
      {loading && <p role="status">Loading Forms records…</p>}

      <h3>Canonical forms</h3>
      <ul>
        {forms.map((form) => (
          <li key={form.key}>
            {form.sort_order}. {form.name} ({form.key})
          </li>
        ))}
      </ul>

      <h3>Create a draft valuation</h3>
      <form onSubmit={(event) => void handleCreate(event)}>
        <label>
          Valuation key
          <input value={valuationKey} onChange={(event) => setValuationKey(event.target.value)} required />
        </label>
        <label>
          Form
          <select value={formKey} onChange={(event) => setFormKey(event.target.value)}>
            {forms.map((form) => (
              <option key={form.key} value={form.key}>
                {form.name}
              </option>
            ))}
          </select>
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
          Quantity
          <input value={quantity} onChange={(event) => setQuantity(event.target.value)} />
        </label>
        <label>
          Unit
          <input value={unit} onChange={(event) => setUnit(event.target.value)} />
        </label>
        <label>
          Total value (USD cents)
          <input value={totalValue} onChange={(event) => setTotalValue(event.target.value)} />
        </label>
        <label>
          Valuation method
          <select value={valuationMethod} onChange={(event) => setValuationMethod(event.target.value)}>
            {[
              "MarketPrice",
              "ReplacementCost",
              "DamageCost",
              "WillingnessToPay",
              "SocialCostOfCarbon",
              "BenefitTransfer",
              "IntegratedValuation",
              "Other",
            ].map((method) => (
              <option key={method} value={method}>
                {method}
              </option>
            ))}
          </select>
        </label>
        <button type="submit" disabled={submitting}>
          {submitting ? "Creating…" : "Create draft valuation"}
        </button>
      </form>

      <h3>Valuations</h3>
      <label>
        Review reason
        <input value={reason} onChange={(event) => setReason(event.target.value)} />
      </label>
      {valuations.length === 0 ? (
        <p>No valuations for this location.</p>
      ) : (
        <ul>
          {valuations.map((record) => (
            <li key={record.valuation.valuation_key}>
              <strong>{record.valuation.valuation_key}</strong> · {record.valuation.form} · {record.valuation.status}
              <div>
                {TRANSITIONS.map((transition) => (
                  <button
                    key={transition.key}
                    type="button"
                    onClick={() => void handleTransition(record, transition.key)}
                  >
                    {transition.label}
                  </button>
                ))}
              </div>
            </li>
          ))}
        </ul>
      )}

      <h3>Report page</h3>
      {report && (
        <div>
          <p>
            Scanned {report.scanned} valuation{report.scanned === 1 ? "" : "s"} on this page.
          </p>
          <ul>
            {report.forms.map((summary) => (
              <li key={summary.key}>
                {summary.name}: {summary.total} (draft {summary.status.draft}, verified {summary.status.verified}, published {summary.status.published}, rejected {summary.status.rejected})
              </li>
            ))}
          </ul>
        </div>
      )}
    </section>
  );
}