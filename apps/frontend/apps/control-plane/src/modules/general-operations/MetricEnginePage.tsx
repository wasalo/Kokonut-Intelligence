import { useEffect, useMemo, useRef, useState, type FormEvent } from "react";

import type { Location, Organization } from "@kokonut/icp-client";

import { useIcpSessionContext } from "../auth/IcpSessionProvider";
import { listLocations, listOrganizations } from "./farmRegistryData";
import {
  CoreErrorFailure,
  idempotencyKeyFor,
  type IdempotencyAttempt,
} from "./locationSetupData";
import {
  computeMetric,
  formatScaledMetricValue,
  getPublicMetricValue,
  listMetricDefinitions,
  listMetricValues,
  metricRequestFingerprint,
  verifyMetricValue,
  type MetricDefinitionRecord,
  type MetricInputRecord,
  type MetricValueRecord,
  type PublicMetricValueRecord,
} from "./metricData";
import { getMyMembership, isOwner } from "./organizationAdminData";

function errorMessage(error: unknown): string {
  if (error instanceof CoreErrorFailure) {
    return error.message;
  }
  return error instanceof Error ? error.message : "The request could not be completed.";
}

function parseTimestampNs(value: string): bigint | null {
  if (value.trim() === "") return null;
  const milliseconds = new Date(value).getTime();
  if (!Number.isFinite(milliseconds) || milliseconds <= 0) return null;
  return BigInt(milliseconds) * 1_000_000n;
}

function parseCount(value: string, label: string): bigint {
  if (!/^\d+$/.test(value.trim())) {
    throw new Error(`${label} must be a non-negative whole number.`);
  }
  const parsed = BigInt(value.trim());
  if (parsed > 18_446_744_073_709_551_615n) {
    throw new Error(`${label} exceeds the nat64 range.`);
  }
  return parsed;
}

function parseSourceRecords(value: string, kind: string) {
  return value
    .split(",")
    .map((entry) => entry.trim())
    .filter(Boolean)
    .map((id) => ({ kind, id }));
}

function formulaLabel(metricKey: string): string {
  if (metricKey === "loss_rate_pct") return "Loss rate";
  if (metricKey === "first_time_through_yield_pct") {
    return "First-time-through yield";
  }
  return metricKey;
}

export function MetricEnginePage() {
  const { state: sessionState, actor, restoring, configured } = useIcpSessionContext();
  const signedIn = sessionState.status === "signed-in";
  const caller = signedIn ? sessionState.principal : "";
  const [organizations, setOrganizations] = useState<Organization[]>([]);
  const [locations, setLocations] = useState<Location[]>([]);
  const [definitions, setDefinitions] = useState<MetricDefinitionRecord[]>([]);
  const [values, setValues] = useState<MetricValueRecord[]>([]);
  const [selectedOrganizationId, setSelectedOrganizationId] = useState("");
  const [selectedLocationId, setSelectedLocationId] = useState("");
  const [selectedMetricKey, setSelectedMetricKey] = useState("");
  const [selectedValueId, setSelectedValueId] = useState("");
  const [membershipRole, setMembershipRole] = useState<"Owner" | "Member" | null>(null);
  const [grossHarvest, setGrossHarvest] = useState("");
  const [netHarvest, setNetHarvest] = useState("");
  const [published, setPublished] = useState("");
  const [firstTimeThrough, setFirstTimeThrough] = useState("");
  const [sourceIds, setSourceIds] = useState("");
  const [periodStart, setPeriodStart] = useState("");
  const [periodEnd, setPeriodEnd] = useState("");
  const [publicConsent, setPublicConsent] = useState(false);
  const [publicSummary, setPublicSummary] = useState("");
  const [reviewReason, setReviewReason] = useState("");
  const [message, setMessage] = useState("");
  const [error, setError] = useState("");
  const [busy, setBusy] = useState(false);
  const [publicValue, setPublicValue] = useState<PublicMetricValueRecord | null>(null);
  const [publicMessage, setPublicMessage] = useState("");
  const computeAttempt = useRef<IdempotencyAttempt | null>(null);
  const reviewAttempt = useRef<IdempotencyAttempt | null>(null);

  const selectedOrganization = useMemo(
    () => organizations.find((organization) => organization.id === selectedOrganizationId) ?? null,
    [organizations, selectedOrganizationId],
  );
  const selectedDefinition = useMemo(
    () => definitions.find((definition) => definition.metricKey === selectedMetricKey) ?? null,
    [definitions, selectedMetricKey],
  );
  const selectedValue = useMemo(
    () => values.find((value) => value.id === selectedValueId) ?? null,
    [values, selectedValueId],
  );
  const canCompute = membershipRole === "Owner";
  const canReview =
    membershipRole !== null &&
    selectedValue !== null &&
    selectedValue.status === "draft" &&
    selectedValue.computedBy.toText() !== caller;

  useEffect(() => {
    if (!actor || !signedIn) {
      setOrganizations([]);
      setDefinitions([]);
      return;
    }
    let active = true;
    void Promise.all([listOrganizations(actor), listMetricDefinitions(actor)])
      .then(([loadedOrganizations, loadedDefinitions]) => {
        if (!active) return;
        setOrganizations(loadedOrganizations);
        setDefinitions(loadedDefinitions.filter((definition) => definition.active));
        setSelectedOrganizationId((current) =>
          loadedOrganizations.some((organization) => organization.id === current)
            ? current
            : loadedOrganizations[0]?.id ?? "",
        );
        setSelectedMetricKey((current) =>
          loadedDefinitions.some((definition) => definition.metricKey === current)
            ? current
            : loadedDefinitions[0]?.metricKey ?? "",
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
    if (!actor || !signedIn || !selectedOrganizationId) {
      setLocations([]);
      setValues([]);
      setMembershipRole(null);
      setSelectedValueId("");
      return;
    }
    let active = true;
    void Promise.all([
      listLocations(actor, selectedOrganizationId),
      listMetricValues(actor, selectedOrganizationId),
      getMyMembership(actor, selectedOrganizationId),
    ])
      .then(([loadedLocations, loadedValues, membership]) => {
        if (!active) return;
        setLocations(loadedLocations);
        setValues(loadedValues);
        setMembershipRole(isOwner(membership.role) ? "Owner" : "Member");
        setSelectedLocationId((current) =>
          loadedLocations.some((location) => location.id === current)
            ? current
            : loadedLocations[0]?.id ?? "",
        );
        setSelectedValueId((current) =>
          loadedValues.some((value) => value.id === current)
            ? current
            : loadedValues[0]?.id ?? "",
        );
      })
      .catch((cause: unknown) => {
        if (active) setError(errorMessage(cause));
      });
    return () => {
      active = false;
    };
  }, [actor, signedIn, selectedOrganizationId]);

  useEffect(() => {
    if (!actor || !selectedValue) {
      setPublicValue(null);
      setPublicMessage("");
      return;
    }
    if (
      selectedValue.status !== "verified" ||
      !selectedValue.publicConsent ||
      !selectedValue.publicSummary
    ) {
      setPublicValue(null);
      setPublicMessage(
        "Not public: the value must be verified and carry explicit public consent and a summary.",
      );
      return;
    }
    let active = true;
    void getPublicMetricValue(actor, selectedValue.organizationId, selectedValue.id)
      .then((loaded) => {
        if (!active) return;
        setPublicValue(loaded);
        setPublicMessage("");
      })
      .catch((cause: unknown) => {
        if (!active) return;
        setPublicValue(null);
        setPublicMessage(errorMessage(cause));
      });
    return () => {
      active = false;
    };
  }, [actor, selectedValue]);

  async function handleCompute(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    if (!actor || !selectedOrganization || !selectedLocationId || !selectedDefinition) return;
    setBusy(true);
    setError("");
    setMessage("");
    try {
      const start = parseTimestampNs(periodStart);
      const end = parseTimestampNs(periodEnd);
      if (periodStart.trim() !== "" && start === null) {
        throw new Error("Enter a valid period start.");
      }
      if (periodEnd.trim() !== "" && end === null) {
        throw new Error("Enter a valid period end.");
      }
      if (start !== null && end !== null && start > end) {
        throw new Error("The period start must not be after its end.");
      }
      let input: MetricInputRecord;
      if (selectedDefinition.metricKey === "loss_rate_pct") {
        input = {
          kind: "loss_rate",
          grossHarvest: parseCount(grossHarvest, "Gross harvest"),
          netHarvest: parseCount(netHarvest, "Net harvest"),
          sourceRecords: parseSourceRecords(sourceIds, "harvest_event"),
        };
      } else {
        input = {
          kind: "first_time_through_yield",
          published: parseCount(published, "Published count"),
          publishedWithoutRejection: parseCount(
            firstTimeThrough,
            "First-time-through count",
          ),
          sourceRecords: parseSourceRecords(sourceIds, "lifecycle_entity"),
        };
      }
      const fields = {
        organizationId: selectedOrganization.id,
        locationId: selectedLocationId,
        metricKey: selectedDefinition.metricKey,
        formulaVersion: selectedDefinition.version,
        periodStartNs: start,
        periodEndNs: end,
        input,
        publicConsent,
        publicSummary: publicConsent ? publicSummary : null,
      };
      const current = idempotencyKeyFor(computeAttempt.current, metricRequestFingerprint(fields));
      computeAttempt.current = current;
      const created = await computeMetric(actor, fields, current.key);
      computeAttempt.current = null;
      setValues((existing) => [created, ...existing.filter((value) => value.id !== created.id)]);
      setSelectedValueId(created.id);
      setMessage(`Draft ${created.id} computed and stored.`);
    } catch (cause) {
      setError(errorMessage(cause));
    } finally {
      setBusy(false);
    }
  }

  async function handleVerify(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    if (!actor || !selectedValue) return;
    setBusy(true);
    setError("");
    setMessage("");
    try {
      const payload = { valueId: selectedValue.id, reason: reviewReason.trim() };
      const current = idempotencyKeyFor(reviewAttempt.current, payload);
      reviewAttempt.current = current;
      const verified = await verifyMetricValue(
        actor,
        selectedValue.organizationId,
        selectedValue.id,
        reviewReason,
        current.key,
      );
      reviewAttempt.current = null;
      setReviewReason("");
      setValues((existing) =>
        existing.map((value) => (value.id === verified.id ? verified : value)),
      );
      setSelectedValueId(verified.id);
      setMessage(`Metric ${verified.id} verified.`);
    } catch (cause) {
      setError(errorMessage(cause));
    } finally {
      setBusy(false);
    }
  }

  if (!configured) {
    return (
      <section aria-labelledby="metric-engine-heading">
        <p className="eyebrow">General Operations · ICP metrics</p>
        <h2 id="metric-engine-heading">Metric engine</h2>
        <p role="alert">
          No core canister is configured. Set VITE_KOKONUT_CORE_CANISTER_ID to use the
          ICP metric engine.
        </p>
      </section>
    );
  }

  if (restoring) {
    return (
      <section aria-busy="true">
        <p className="eyebrow">General Operations · ICP metrics</p>
        <h2>Metric engine</h2>
        <p role="status">Checking your ICP session…</p>
      </section>
    );
  }

  if (sessionState.status === "signed-out" || sessionState.status === "signing-in") {
    return (
      <section aria-labelledby="metric-engine-heading">
        <p className="eyebrow">General Operations · ICP metrics</p>
        <h2 id="metric-engine-heading">Metric engine</h2>
        <p className="lead">Sign in with Internet Identity to compute and review metrics.</p>
        <a className="button-link" href="/session">Sign in to continue</a>
      </section>
    );
  }

  if (sessionState.status === "error") {
    return (
      <section aria-labelledby="metric-engine-heading">
        <p className="eyebrow">General Operations · ICP metrics</p>
        <h2 id="metric-engine-heading">Metric engine</h2>
        <p role="alert">{sessionState.message}</p>
        <a className="button-link" href="/session">Review the ICP session</a>
      </section>
    );
  }

  return (
    <section aria-labelledby="metric-engine-heading">
      <p className="eyebrow">General Operations · ICP metrics</p>
      <h2 id="metric-engine-heading">Metric engine</h2>
      <p className="lead">
        Compute a versioned metric from a typed source snapshot, then let an
        independent reviewer verify it before any public projection appears.
      </p>
      <p className="migration-note" role="note">
        Computation creates a draft only. The computer cannot verify its own
        value, and public reads require verification, explicit consent and a
        public summary. The legacy gateway metric list remains at{" "}
        <a href="/ops/metrics/legacy">/ops/metrics/legacy</a>.
      </p>
      {message ? <p role="status">{message}</p> : null}
      {error ? <p role="alert">{error}</p> : null}

      <form className="farm-activity-draft-form" onSubmit={(event) => void handleCompute(event)}>
        <h3>Compute a metric</h3>
        <div className="farm-activity-form-grid">
          <div className="farm-activity-field">
            <label htmlFor="metric-organization">Organization</label>
            <select
              id="metric-organization"
              value={selectedOrganizationId}
              onChange={(event) => setSelectedOrganizationId(event.target.value)}
              required
            >
              {organizations.map((organization) => (
                <option key={organization.id} value={organization.id}>
                  {organization.name} · {organization.id}
                </option>
              ))}
            </select>
          </div>
          <div className="farm-activity-field">
            <label htmlFor="metric-location">Location</label>
            <select
              id="metric-location"
              value={selectedLocationId}
              onChange={(event) => setSelectedLocationId(event.target.value)}
              required
            >
              {locations.map((location) => (
                <option key={location.id} value={location.id}>
                  {location.name} · {location.id}
                </option>
              ))}
            </select>
          </div>
          <div className="farm-activity-field">
            <label htmlFor="metric-definition">Metric</label>
            <select
              id="metric-definition"
              value={selectedMetricKey}
              onChange={(event) => setSelectedMetricKey(event.target.value)}
              required
            >
              {definitions.map((definition) => (
                <option key={definition.metricKey} value={definition.metricKey}>
                  {definition.displayName} · v{definition.version}
                </option>
              ))}
            </select>
          </div>
          <div className="farm-activity-field">
            <label htmlFor="metric-period-start">Period start</label>
            <input
              id="metric-period-start"
              type="datetime-local"
              step="1"
              value={periodStart}
              onChange={(event) => setPeriodStart(event.target.value)}
            />
          </div>
          <div className="farm-activity-field">
            <label htmlFor="metric-period-end">Period end</label>
            <input
              id="metric-period-end"
              type="datetime-local"
              step="1"
              value={periodEnd}
              onChange={(event) => setPeriodEnd(event.target.value)}
            />
          </div>
          {selectedDefinition?.metricKey === "loss_rate_pct" ? (
            <>
              <div className="farm-activity-field">
                <label htmlFor="metric-gross">Gross harvest</label>
                <input
                  id="metric-gross"
                  inputMode="numeric"
                  value={grossHarvest}
                  onChange={(event) => setGrossHarvest(event.target.value)}
                  required
                />
              </div>
              <div className="farm-activity-field">
                <label htmlFor="metric-net">Net harvest</label>
                <input
                  id="metric-net"
                  inputMode="numeric"
                  value={netHarvest}
                  onChange={(event) => setNetHarvest(event.target.value)}
                  required
                />
              </div>
            </>
          ) : (
            <>
              <div className="farm-activity-field">
                <label htmlFor="metric-published">Published count</label>
                <input
                  id="metric-published"
                  inputMode="numeric"
                  value={published}
                  onChange={(event) => setPublished(event.target.value)}
                  required
                />
              </div>
              <div className="farm-activity-field">
                <label htmlFor="metric-first-time">First-time-through count</label>
                <input
                  id="metric-first-time"
                  inputMode="numeric"
                  value={firstTimeThrough}
                  onChange={(event) => setFirstTimeThrough(event.target.value)}
                  required
                />
              </div>
            </>
          )}
          <div className="farm-activity-field farm-activity-field-wide">
            <label htmlFor="metric-sources">Source record ids (comma-separated)</label>
            <input
              id="metric-sources"
              value={sourceIds}
              onChange={(event) => setSourceIds(event.target.value)}
            />
          </div>
          <div className="farm-activity-field farm-activity-field-wide">
            <label htmlFor="metric-public-consent">
              <input
                id="metric-public-consent"
                type="checkbox"
                checked={publicConsent}
                onChange={(event) => setPublicConsent(event.target.checked)}
              />
              Allow a public projection after independent verification
            </label>
          </div>
          <div className="farm-activity-field farm-activity-field-wide">
            <label htmlFor="metric-public-summary">Public summary</label>
            <textarea
              id="metric-public-summary"
              value={publicSummary}
              onChange={(event) => setPublicSummary(event.target.value)}
              required={publicConsent}
              maxLength={512}
            />
          </div>
        </div>
        <div className="farm-activity-form-actions">
          <button
            className="primary-action"
            type="submit"
            disabled={busy || !canCompute || !selectedLocationId || !selectedDefinition}
          >
            {busy ? "Working…" : "Compute draft"}
          </button>
        </div>
        {!canCompute ? (
          <p className="migration-note" role="note">
            Only the recorded owner may compute metric values in this slice.
          </p>
        ) : null}
      </form>

      <section aria-labelledby="metric-values-heading">
        <h3 id="metric-values-heading">Computed values</h3>
        {values.length === 0 ? <p>No metric values exist for this organization.</p> : null}
        <div className="farm-activity-list">
          {values.map((value) => (
            <article className="farm-activity-card" key={value.id}>
              <header>
                <div>
                  <h4>{formulaLabel(value.metricKey)}</h4>
                  <p>{value.id}</p>
                </div>
                <strong>{value.status}</strong>
              </header>
              <dl>
                <div>
                  <dt>Value</dt>
                  <dd>{formatScaledMetricValue(value.value, value.scale)}%</dd>
                </div>
                <div><dt>Formula version</dt><dd>{value.formulaVersion}</dd></div>
                <div><dt>Input digest</dt><dd><code>{value.inputDigest}</code></dd></div>
                <div><dt>Computed by</dt><dd>{value.computedBy.toText()}</dd></div>
                <div><dt>Reviewed by</dt><dd>{value.reviewedBy?.toText() ?? "not reviewed"}</dd></div>
              </dl>
              <button
                className="secondary-action"
                type="button"
                onClick={() => setSelectedValueId(value.id)}
              >
                {selectedValueId === value.id ? "Selected" : "Select"}
              </button>
            </article>
          ))}
        </div>
      </section>

      {selectedValue ? (
        <section aria-labelledby="metric-review-heading">
          <h3 id="metric-review-heading">Independent review</h3>
          <p>
            Selected <code>{selectedValue.id}</code> · {selectedValue.status}
          </p>
          {canReview ? (
            <form onSubmit={(event) => void handleVerify(event)}>
              <div className="farm-activity-field">
                <label htmlFor="metric-review-reason">Review reason</label>
                <textarea
                  id="metric-review-reason"
                  value={reviewReason}
                  onChange={(event) => setReviewReason(event.target.value)}
                  required
                  maxLength={512}
                />
              </div>
              <button className="primary-action" type="submit" disabled={busy}>
                {busy ? "Working…" : "Verify metric"}
              </button>
            </form>
          ) : (
            <p className="migration-note" role="note">
              {selectedValue.status === "verified"
                ? "This value is already verified."
                : "Only a different authorized reviewer may verify this value."}
            </p>
          )}
        </section>
      ) : null}

      <section aria-labelledby="metric-public-heading">
        <h3 id="metric-public-heading">Public projection</h3>
        {publicValue ? (
          <article className="farm-activity-card">
            <h4>{formulaLabel(publicValue.metricKey)}</h4>
            <p>{formatScaledMetricValue(publicValue.value, publicValue.scale)}%</p>
            <p>{publicValue.publicSummary}</p>
            <dl>
              <div><dt>Formula version</dt><dd>{publicValue.formulaVersion}</dd></div>
              <div><dt>Input digest</dt><dd><code>{publicValue.inputDigest}</code></dd></div>
              <div><dt>Reviewed at</dt><dd>{publicValue.reviewedAtNs.toString()}</dd></div>
            </dl>
          </article>
        ) : (
          <p>{publicMessage || "Select a verified, consented value to see its public projection."}</p>
        )}
      </section>
    </section>
  );
}