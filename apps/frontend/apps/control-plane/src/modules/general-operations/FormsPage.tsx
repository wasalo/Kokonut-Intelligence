import { useCallback, useEffect, useMemo, useState, type FormEvent } from "react";
import { Actor } from "@icp-sdk/core/agent";

import {
  CapitalForm,
  createKokonutFormsActor,
  ValuationMethod,
  type CapitalCapacityAssessmentInput,
  type CapitalCapacityRecord,
  type CapitalCaptureRiskInput,
  type CapitalCaptureRiskRecord,
  type CapitalDiversionObservationInput,
  type CapitalDiversionRecord,
  type CapitalFormDefinition,
  type CapitalValuationInput,
  type CapitalValuationRecord,
  type CapitalValuationReportPage,
  type FormsDomainExportInput,
  type FormsDomainExportManifest,
  type FormsDomainExportPage,
  type FormsExportInput,
  type FormsExportManifest,
  type FormsExportPage,
  type FormsExportWindow,
  type KokonutFormsActor,
} from "@kokonut/icp-client";

import { useIcpSessionContext } from "../auth/IcpSessionProvider";
import { configurationFromEnvironment } from "../auth/SignInPanel";
import {
  listLocations,
  listOrganizations,
} from "./locationSetupData";
import {
  createCapacityAssessment,
  createCaptureRisk,
  createDiversionObservation,
  createDomainExportManifest,
  createExportManifest,
  createValuation,
  FormsErrorFailure,
  listCapacityAssessments,
  listCapitalForms,
  listCaptureRisks,
  listDiversionObservations,
  listDomainExportManifests,
  listExportManifests,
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

function capitalFormFor(
  forms: CapitalFormDefinition[],
  key: string,
): CapitalForm {
  const definition = forms.find((candidate) => candidate.key === key);
  if (!definition) {
    throw new Error("Select a Form of Capital.");
  }
  return CapitalForm[definition.name as keyof typeof CapitalForm];
}

function evidenceRefs(value: string): string[] {
  return value
    .split(",")
    .map((entry) => entry.trim())
    .filter((entry) => entry !== "");
}

function optionalBigInt(value: string): bigint | undefined {
  const trimmed = value.trim();
  return trimmed === "" ? undefined : BigInt(trimmed);
}

function pageLimit(value: string): number {
  const parsed = Number(value);
  if (!Number.isInteger(parsed) || parsed < 1) {
    throw new Error("Page limit must be a positive integer.");
  }
  return parsed;
}

function ExportWindowView({
  label,
  window,
}: {
  label: string;
  window: FormsExportWindow;
}) {
  return (
    <li>
      {label}: {window.count} record{window.count === 1 ? "" : "s"}
      {window.first_key ? ` · first ${window.first_key}` : ""}
      {window.last_key ? ` · last ${window.last_key}` : ""}
      {window.next_after_key ? ` · next ${window.next_after_key}` : ""}
    </li>
  );
}

function FormSelect({
  forms,
  value,
  onChange,
}: {
  forms: CapitalFormDefinition[];
  value: string;
  onChange: (value: string) => void;
}) {
  return (
    <label>
      Form
      <select value={value} onChange={(event) => onChange(event.target.value)}>
        {forms.map((form) => (
          <option key={form.key} value={form.key}>
            {form.name}
          </option>
        ))}
      </select>
    </label>
  );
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
  const [capacityAssessments, setCapacityAssessments] = useState<CapitalCapacityRecord[]>([]);
  const [diversionObservations, setDiversionObservations] = useState<CapitalDiversionRecord[]>([]);
  const [captureRisks, setCaptureRisks] = useState<CapitalCaptureRiskRecord[]>([]);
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
  const [pendingRecord, setPendingRecord] = useState("");

  const [capacityKey, setCapacityKey] = useState("");
  const [capacityForm, setCapacityForm] = useState("natural");
  const [capacityStart, setCapacityStart] = useState("0");
  const [capacityEnd, setCapacityEnd] = useState("0");
  const [capacityStock, setCapacityStock] = useState("0");
  const [capacityOutput, setCapacityOutput] = useState("0");
  const [capacityMobilization, setCapacityMobilization] = useState("");
  const [capacityEvidence, setCapacityEvidence] = useState("");

  const [diversionKey, setDiversionKey] = useState("");
  const [diversionForm, setDiversionForm] = useState("natural");
  const [diversionStart, setDiversionStart] = useState("0");
  const [diversionEnd, setDiversionEnd] = useState("0");
  const [consumption, setConsumption] = useState("0");
  const [reinvestment, setReinvestment] = useState("0");
  const [diversionIndex, setDiversionIndex] = useState("");
  const [diversionEvidence, setDiversionEvidence] = useState("");

  const [riskKey, setRiskKey] = useState("");
  const [riskForm, setRiskForm] = useState("natural");
  const [riskLevel, setRiskLevel] = useState("");
  const [riskDescription, setRiskDescription] = useState("");
  const [riskEvidence, setRiskEvidence] = useState("");

  const [exportManifestKey, setExportManifestKey] = useState("");
  const [exportLimit, setExportLimit] = useState("25");
  const [valuationAfter, setValuationAfter] = useState("");
  const [domainAfterValuation, setDomainAfterValuation] = useState("");
  const [domainAfterAssessment, setDomainAfterAssessment] = useState("");
  const [domainAfterObservation, setDomainAfterObservation] = useState("");
  const [domainAfterRisk, setDomainAfterRisk] = useState("");
  const [valuationExport, setValuationExport] = useState<FormsExportPage | null>(null);
  const [domainExport, setDomainExport] = useState<FormsDomainExportPage | null>(null);
  const [valuationManifests, setValuationManifests] = useState<FormsExportManifest[]>([]);
  const [domainManifests, setDomainManifests] = useState<FormsDomainExportManifest[]>([]);
  const [exportPending, setExportPending] = useState("");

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
      setCapacityAssessments([]);
      setDiversionObservations([]);
      setCaptureRisks([]);
      setValuationManifests([]);
      setDomainManifests([]);
      setReport(null);
      return;
    }
    setLoading(true);
    setError("");
    try {
      const [
        loadedForms,
        loadedValuations,
        loadedCapacity,
        loadedDiversions,
        loadedRisks,
        loadedReport,
        loadedValuationManifests,
        loadedDomainManifests,
      ] = await Promise.all([
        listCapitalForms(formsActor),
        listValuations(formsActor, organizationId, locationId),
        listCapacityAssessments(formsActor, organizationId, locationId),
        listDiversionObservations(formsActor, organizationId, locationId),
        listCaptureRisks(formsActor, organizationId, locationId),
        valuationReport(formsActor, organizationId, locationId),
        listExportManifests(formsActor, organizationId, locationId),
        listDomainExportManifests(formsActor, organizationId, locationId),
      ]);
      setForms(loadedForms);
      setValuations(loadedValuations);
      setCapacityAssessments(loadedCapacity);
      setDiversionObservations(loadedDiversions);
      setCaptureRisks(loadedRisks);
      setReport(loadedReport);
      setValuationManifests(loadedValuationManifests);
      setDomainManifests(loadedDomainManifests);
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

  async function handleCapacity(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    if (!formsActor || !organizationId || !locationId) return;
    setPendingRecord("capacity");
    setError("");
    try {
      const input: CapitalCapacityAssessmentInput = {
        organization_id: organizationId,
        assessment: {
          assessment_key: capacityKey.trim(),
          form: capitalFormFor(forms, capacityForm),
          location_id: locationId,
          period_start_ns: BigInt(capacityStart || "0"),
          period_end_ns: BigInt(capacityEnd || "0"),
          stock_scaled: BigInt(capacityStock || "0"),
          output_capacity_scaled: BigInt(capacityOutput || "0"),
          mobilization_pct_scaled: optionalBigInt(capacityMobilization),
          evidence_refs: evidenceRefs(capacityEvidence),
        },
      };
      await createCapacityAssessment(
        formsActor,
        input,
        `forms-capacity-${crypto.randomUUID()}`,
      );
      setCapacityKey("");
      await refresh();
    } catch (cause) {
      setError(errorMessage(cause));
    } finally {
      setPendingRecord("");
    }
  }

  async function handleDiversion(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    if (!formsActor || !organizationId || !locationId) return;
    setPendingRecord("diversion");
    setError("");
    try {
      const input: CapitalDiversionObservationInput = {
        organization_id: organizationId,
        observation: {
          observation_key: diversionKey.trim(),
          form: capitalFormFor(forms, diversionForm),
          location_id: locationId,
          period_start_ns: BigInt(diversionStart || "0"),
          period_end_ns: BigInt(diversionEnd || "0"),
          consumption: [BigInt(consumption || "0")],
          reinvestment: [BigInt(reinvestment || "0")],
          diversion_index_scaled: optionalBigInt(diversionIndex),
          evidence_refs: evidenceRefs(diversionEvidence),
        },
      };
      await createDiversionObservation(
        formsActor,
        input,
        `forms-diversion-${crypto.randomUUID()}`,
      );
      setDiversionKey("");
      await refresh();
    } catch (cause) {
      setError(errorMessage(cause));
    } finally {
      setPendingRecord("");
    }
  }

  async function handleRisk(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    if (!formsActor || !organizationId || !locationId) return;
    setPendingRecord("risk");
    setError("");
    try {
      const input: CapitalCaptureRiskInput = {
        organization_id: organizationId,
        risk: {
          risk_key: riskKey.trim(),
          form: capitalFormFor(forms, riskForm),
          location_id: locationId,
          level: riskLevel.trim(),
          description: riskDescription.trim(),
          evidence_refs: evidenceRefs(riskEvidence),
        },
      };
      await createCaptureRisk(formsActor, input, `forms-risk-${crypto.randomUUID()}`);
      setRiskKey("");
      await refresh();
    } catch (cause) {
      setError(errorMessage(cause));
    } finally {
      setPendingRecord("");
    }
  }

  async function handleValuationExport(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    if (!formsActor || !organizationId || !locationId) return;
    setExportPending("valuation");
    setError("");
    try {
      const input: FormsExportInput = {
        manifest_key: exportManifestKey.trim(),
        organization_id: organizationId,
        location_id: locationId,
        after_valuation_key: valuationAfter.trim() || undefined,
        limit: pageLimit(exportLimit),
      };
      const result = await createExportManifest(
        formsActor,
        input,
        `forms-export-${crypto.randomUUID()}`,
      );
      setValuationExport(result);
      setExportManifestKey("");
      await refresh();
    } catch (cause) {
      setError(errorMessage(cause));
    } finally {
      setExportPending("");
    }
  }

  async function handleDomainExport(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    if (!formsActor || !organizationId || !locationId) return;
    setExportPending("domain");
    setError("");
    try {
      const input: FormsDomainExportInput = {
        manifest_key: exportManifestKey.trim(),
        organization_id: organizationId,
        location_id: locationId,
        after_valuation_key: domainAfterValuation.trim() || undefined,
        after_assessment_key: domainAfterAssessment.trim() || undefined,
        after_observation_key: domainAfterObservation.trim() || undefined,
        after_risk_key: domainAfterRisk.trim() || undefined,
        limit: pageLimit(exportLimit),
      };
      const result = await createDomainExportManifest(
        formsActor,
        input,
        `forms-domain-export-${crypto.randomUUID()}`,
      );
      setDomainExport(result);
      setExportManifestKey("");
      await refresh();
    } catch (cause) {
      setError(errorMessage(cause));
    } finally {
      setExportPending("");
    }
  }

  function useValuationCursor() {
    const next = valuationExport?.manifest.next_after_valuation_key;
    if (next) {
      setValuationAfter(next);
    }
  }

  function useDomainCursors() {
    if (!domainExport) return;
    setDomainAfterValuation(domainExport.manifest.valuations.next_after_key ?? "");
    setDomainAfterAssessment(
      domainExport.manifest.capacity_assessments.next_after_key ?? "",
    );
    setDomainAfterObservation(
      domainExport.manifest.diversion_observations.next_after_key ?? "",
    );
    setDomainAfterRisk(domainExport.manifest.capture_risks.next_after_key ?? "");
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

      <h3>Capacity assessments</h3>
      <form onSubmit={(event) => void handleCapacity(event)}>
        <label>
          Assessment key
          <input value={capacityKey} onChange={(event) => setCapacityKey(event.target.value)} required />
        </label>
        <FormSelect forms={forms} value={capacityForm} onChange={setCapacityForm} />
        <label>
          Period start (ns)
          <input value={capacityStart} onChange={(event) => setCapacityStart(event.target.value)} />
        </label>
        <label>
          Period end (ns)
          <input value={capacityEnd} onChange={(event) => setCapacityEnd(event.target.value)} />
        </label>
        <label>
          Stock (scaled integer)
          <input value={capacityStock} onChange={(event) => setCapacityStock(event.target.value)} />
        </label>
        <label>
          Output capacity (scaled integer)
          <input value={capacityOutput} onChange={(event) => setCapacityOutput(event.target.value)} />
        </label>
        <label>
          Mobilization pct (scaled integer, optional)
          <input
            value={capacityMobilization}
            onChange={(event) => setCapacityMobilization(event.target.value)}
          />
        </label>
        <label>
          Evidence references (comma-separated)
          <input
            value={capacityEvidence}
            onChange={(event) => setCapacityEvidence(event.target.value)}
          />
        </label>
        <button type="submit" disabled={pendingRecord !== ""}>
          {pendingRecord === "capacity" ? "Creating…" : "Create capacity assessment"}
        </button>
      </form>
      {capacityAssessments.length === 0 ? (
        <p>No capacity assessments for this location.</p>
      ) : (
        <ul>
          {capacityAssessments.map((record) => (
            <li key={record.assessment.assessment_key}>
              <strong>{record.assessment.assessment_key}</strong> · {record.assessment.form} · stock {record.assessment.stock_scaled.toString()} · output {record.assessment.output_capacity_scaled.toString()}
            </li>
          ))}
        </ul>
      )}

      <h3>Diversion observations</h3>
      <form onSubmit={(event) => void handleDiversion(event)}>
        <label>
          Observation key
          <input value={diversionKey} onChange={(event) => setDiversionKey(event.target.value)} required />
        </label>
        <FormSelect forms={forms} value={diversionForm} onChange={setDiversionForm} />
        <label>
          Period start (ns)
          <input value={diversionStart} onChange={(event) => setDiversionStart(event.target.value)} />
        </label>
        <label>
          Period end (ns)
          <input value={diversionEnd} onChange={(event) => setDiversionEnd(event.target.value)} />
        </label>
        <label>
          Consumption (USD cents)
          <input value={consumption} onChange={(event) => setConsumption(event.target.value)} />
        </label>
        <label>
          Reinvestment (USD cents)
          <input value={reinvestment} onChange={(event) => setReinvestment(event.target.value)} />
        </label>
        <label>
          Diversion index (scaled integer, optional)
          <input
            value={diversionIndex}
            onChange={(event) => setDiversionIndex(event.target.value)}
          />
        </label>
        <label>
          Evidence references (comma-separated)
          <input
            value={diversionEvidence}
            onChange={(event) => setDiversionEvidence(event.target.value)}
          />
        </label>
        <button type="submit" disabled={pendingRecord !== ""}>
          {pendingRecord === "diversion" ? "Creating…" : "Create diversion observation"}
        </button>
      </form>
      {diversionObservations.length === 0 ? (
        <p>No diversion observations for this location.</p>
      ) : (
        <ul>
          {diversionObservations.map((record) => (
            <li key={record.observation.observation_key}>
              <strong>{record.observation.observation_key}</strong> · {record.observation.form} · consumption {record.observation.consumption[0].toString()} · reinvestment {record.observation.reinvestment[0].toString()}
            </li>
          ))}
        </ul>
      )}

      <h3>Capture-risk records</h3>
      <form onSubmit={(event) => void handleRisk(event)}>
        <label>
          Risk key
          <input value={riskKey} onChange={(event) => setRiskKey(event.target.value)} required />
        </label>
        <FormSelect forms={forms} value={riskForm} onChange={setRiskForm} />
        <label>
          Level
          <input value={riskLevel} onChange={(event) => setRiskLevel(event.target.value)} required />
        </label>
        <label>
          Description
          <input
            value={riskDescription}
            onChange={(event) => setRiskDescription(event.target.value)}
            required
          />
        </label>
        <label>
          Evidence references (comma-separated)
          <input value={riskEvidence} onChange={(event) => setRiskEvidence(event.target.value)} />
        </label>
        <button type="submit" disabled={pendingRecord !== ""}>
          {pendingRecord === "risk" ? "Creating…" : "Create capture-risk record"}
        </button>
      </form>
      {captureRisks.length === 0 ? (
        <p>No capture-risk records for this location.</p>
      ) : (
        <ul>
          {captureRisks.map((record) => (
            <li key={record.risk.risk_key}>
              <strong>{record.risk.risk_key}</strong> · {record.risk.form} · {record.risk.level} · {record.risk.description}
            </li>
          ))}
        </ul>
      )}

      <h3>Export manifests</h3>
      <label>
        Manifest key
        <input
          value={exportManifestKey}
          onChange={(event) => setExportManifestKey(event.target.value)}
          required
        />
      </label>
      <label>
        Page limit
        <input value={exportLimit} onChange={(event) => setExportLimit(event.target.value)} />
      </label>

      <h4>Valuation-only JSON export</h4>
      <form onSubmit={(event) => void handleValuationExport(event)}>
        <label>
          After valuation key (optional)
          <input value={valuationAfter} onChange={(event) => setValuationAfter(event.target.value)} />
        </label>
        <button type="submit" disabled={exportPending !== ""}>
          {exportPending === "valuation" ? "Exporting…" : "Create valuation export"}
        </button>
      </form>
      {valuationExport && (
        <div>
          <p>
            Digest <code>{valuationExport.manifest.content_digest}</code> · {valuationExport.manifest.record_count} valuation{valuationExport.manifest.record_count === 1 ? "" : "s"}
          </p>
          {valuationExport.manifest.next_after_valuation_key && (
            <button type="button" onClick={useValuationCursor}>
              Use next valuation cursor {valuationExport.manifest.next_after_valuation_key}
            </button>
          )}
          <details>
            <summary>Exact JSON payload</summary>
            <pre>{valuationExport.payload}</pre>
          </details>
        </div>
      )}
      {valuationManifests.length === 0 ? (
        <p>No valuation export manifests for this location.</p>
      ) : (
        <ul>
          {valuationManifests.map((manifest) => (
            <li key={manifest.manifest_key}>
              <strong>{manifest.manifest_key}</strong> · {manifest.record_count} valuations · <code>{manifest.content_digest}</code>
            </li>
          ))}
        </ul>
      )}

      <h4>All-record JSON export</h4>
      <form onSubmit={(event) => void handleDomainExport(event)}>
        <label>
          After valuation key (optional)
          <input
            value={domainAfterValuation}
            onChange={(event) => setDomainAfterValuation(event.target.value)}
          />
        </label>
        <label>
          After assessment key (optional)
          <input
            value={domainAfterAssessment}
            onChange={(event) => setDomainAfterAssessment(event.target.value)}
          />
        </label>
        <label>
          After observation key (optional)
          <input
            value={domainAfterObservation}
            onChange={(event) => setDomainAfterObservation(event.target.value)}
          />
        </label>
        <label>
          After risk key (optional)
          <input
            value={domainAfterRisk}
            onChange={(event) => setDomainAfterRisk(event.target.value)}
          />
        </label>
        <button type="submit" disabled={exportPending !== ""}>
          {exportPending === "domain" ? "Exporting…" : "Create all-record export"}
        </button>
      </form>
      {domainExport && (
        <div>
          <p>
            Digest <code>{domainExport.manifest.content_digest}</code> · {domainExport.manifest.record_count} records
          </p>
          <ul>
            <ExportWindowView label="Valuations" window={domainExport.manifest.valuations} />
            <ExportWindowView
              label="Capacity assessments"
              window={domainExport.manifest.capacity_assessments}
            />
            <ExportWindowView
              label="Diversion observations"
              window={domainExport.manifest.diversion_observations}
            />
            <ExportWindowView
              label="Capture risks"
              window={domainExport.manifest.capture_risks}
            />
          </ul>
          <button type="button" onClick={useDomainCursors}>
            Use all-record next cursors
          </button>
          <details>
            <summary>Exact JSON payload</summary>
            <pre>{domainExport.payload}</pre>
          </details>
        </div>
      )}
      {domainManifests.length === 0 ? (
        <p>No all-record export manifests for this location.</p>
      ) : (
        <ul>
          {domainManifests.map((manifest) => (
            <li key={manifest.manifest_key}>
              <strong>{manifest.manifest_key}</strong> · {manifest.record_count} records · <code>{manifest.content_digest}</code>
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