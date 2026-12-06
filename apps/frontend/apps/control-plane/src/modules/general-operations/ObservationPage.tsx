import { useEffect, useRef, useState, type FormEvent } from "react";

import { Principal } from "@icp-sdk/core/principal";
import type { Farm, Location, Organization } from "@kokonut/icp-client";

import { useIcpSessionContext } from "../auth/IcpSessionProvider";
import {
  createEncryptedObservationWithPayload,
  decryptObservationSource,
  getEncryptedObservationPayload,
  prepareEncryptedObservationPayload,
  prepareEncryptedReworkPayload,
  reworkEncryptedObservationWithPayload,
  type PreparedEncryptedPayload,
} from "./encryptedObservationData";
import { listFarms, listLocations, listOrganizations } from "./farmRegistryData";
import {
  CoreErrorFailure,
  idempotencyKeyFor,
  type IdempotencyAttempt,
} from "./locationSetupData";
import {
  canReviewObservation,
  createObservation,
  findPublicObservation,
  getObservationRework,
  listObservations,
  rejectObservation,
  reworkObservation,
  submitObservation,
  verifyObservation,
  type ObservationRecord,
  type ObservationReworkRecord,
  type PublicObservationRecord,
} from "./observationData";

function errorMessage(error: unknown): string {
  if (error instanceof CoreErrorFailure) {
    return error.message;
  }
  return error instanceof Error ? error.message : "The request could not be completed.";
}

function formatTimestamp(ns: bigint): string {
  return new Date(Number(ns / 1_000_000n)).toISOString();
}

function capturedAtNs(value: string): bigint | null {
  const milliseconds = new Date(value).getTime();
  if (!Number.isFinite(milliseconds) || milliseconds <= 0) {
    return null;
  }
  return BigInt(milliseconds) * 1_000_000n;
}

function shortPrincipal(principal: Principal): string {
  const text = principal.toText();
  return text.length <= 15 ? text : `${text.slice(0, 8)}…${text.slice(-5)}`;
}

function isEncryptedObservation(observation: ObservationRecord): boolean {
  return observation.source.startsWith("enc:v1:");
}

type EncryptedAttempt = IdempotencyAttempt & {
  encrypted?: PreparedEncryptedPayload;
};

export function ObservationPage() {
  const { state: sessionState, actor, restoring, configured } = useIcpSessionContext();
  const signedIn = sessionState.status === "signed-in";
  const [organizations, setOrganizations] = useState<Organization[]>([]);
  const [organizationsLoading, setOrganizationsLoading] = useState(false);
  const [organizationsError, setOrganizationsError] = useState("");
  const [selectedOrganizationId, setSelectedOrganizationId] = useState("");
  const [locations, setLocations] = useState<Location[]>([]);
  const [farms, setFarms] = useState<Farm[]>([]);
  const [observations, setObservations] = useState<ObservationRecord[]>([]);
  const [observationsLoading, setObservationsLoading] = useState(false);
  const [observationsError, setObservationsError] = useState("");
  const [selectedObservationId, setSelectedObservationId] = useState("");
  const [publicProjection, setPublicProjection] = useState<PublicObservationRecord | null>(null);
  const [publicLoading, setPublicLoading] = useState(false);
  const [publicError, setPublicError] = useState("");
  const [locationId, setLocationId] = useState("");
  const [farmId, setFarmId] = useState("");
  const [source, setSource] = useState("");
  const [capturedAt, setCapturedAt] = useState("");
  const [publicConsent, setPublicConsent] = useState(false);
  const [publicSummary, setPublicSummary] = useState("");
  const [encryptSource, setEncryptSource] = useState(false);
  const [creating, setCreating] = useState(false);
  const [createError, setCreateError] = useState("");
  const [submitting, setSubmitting] = useState(false);
  const [submitError, setSubmitError] = useState("");
  const [reviewReason, setReviewReason] = useState("");
  const [reviewing, setReviewing] = useState<"verify" | "reject" | null>(null);
  const [reviewError, setReviewError] = useState("");
  const [reworkSource, setReworkSource] = useState("");
  const [reworkReason, setReworkReason] = useState("");
  const [reworking, setReworking] = useState(false);
  const [reworkError, setReworkError] = useState("");
  const [reworkRecord, setReworkRecord] = useState<ObservationReworkRecord | null>(null);
  const [decryptingId, setDecryptingId] = useState<string | null>(null);
  const [decrypted, setDecrypted] = useState<{
    observationId: string;
    source: string;
  } | null>(null);
  const [decryptFailure, setDecryptFailure] = useState<{
    observationId: string;
    message: string;
  } | null>(null);
  const createAttempt = useRef<EncryptedAttempt | null>(null);
  const submitAttempts = useRef(new Map<string, IdempotencyAttempt>());
  const reviewAttempts = useRef(new Map<string, IdempotencyAttempt>());
  const reworkAttempt = useRef<EncryptedAttempt | null>(null);

  const selectedOrganization =
    organizations.find((organization) => organization.id === selectedOrganizationId) ?? null;
  const caller = signedIn ? Principal.fromText(sessionState.principal) : null;
  const callerCanManage =
    selectedOrganization !== null &&
    caller !== null &&
    selectedOrganization.owner.toText() === caller.toText();
  const selectedObservation =
    observations.find((observation) => observation.id === selectedObservationId) ?? null;
  const farmsAtLocation = farms.filter((farm) => farm.location_id === locationId);
  const selectedFarm =
    farms.find(
      (farm) => farm.id === farmId && farm.location_id === locationId,
    ) ?? null;
  const selectedLocation =
    locations.find((location) => location.id === locationId) ?? null;
  const mayReview =
    selectedObservation !== null &&
    caller !== null &&
    canReviewObservation(selectedObservation, caller);
  const selectedDecryptedSource =
    decrypted !== null && decrypted.observationId === selectedObservation?.id
      ? decrypted.source
      : null;
  const selectedDecryptError =
    decryptFailure !== null && decryptFailure.observationId === selectedObservation?.id
      ? decryptFailure.message
      : "";

  useEffect(() => {
    if (!actor || !signedIn) {
      setOrganizations([]);
      setOrganizationsError("");
      setOrganizationsLoading(false);
      return;
    }
    let active = true;
    setOrganizationsLoading(true);
    setOrganizationsError("");
    void listOrganizations(actor)
      .then((loaded) => {
        if (!active) return;
        setOrganizations(loaded);
        setSelectedOrganizationId((selected) =>
          loaded.some((organization) => organization.id === selected)
            ? selected
            : loaded[0]?.id ?? "",
        );
      })
      .catch((error: unknown) => {
        if (!active) return;
        setOrganizations([]);
        setOrganizationsError(errorMessage(error));
      })
      .finally(() => {
        if (active) setOrganizationsLoading(false);
      });
    return () => {
      active = false;
    };
  }, [actor, signedIn]);

  useEffect(() => {
    if (!actor || !signedIn || !selectedOrganizationId) {
      setLocations([]);
      setFarms([]);
      setObservations([]);
      setSelectedObservationId("");
      setObservationsError("");
      setObservationsLoading(false);
      return;
    }
    let active = true;
    setObservationsLoading(true);
    setObservationsError("");
    setSelectedObservationId("");
    void Promise.all([
      listObservations(actor, selectedOrganizationId),
      listLocations(actor, selectedOrganizationId),
      listFarms(actor, selectedOrganizationId),
    ])
      .then(([loadedObservations, loadedLocations, loadedFarms]) => {
        if (!active) return;
        setObservations(loadedObservations);
        setLocations(loadedLocations);
        setFarms(loadedFarms);
        setSelectedObservationId(loadedObservations[0]?.id ?? "");
        const firstLocation = loadedLocations[0]?.id ?? "";
        setLocationId(firstLocation);
        setFarmId(loadedFarms.find((farm) => farm.location_id === firstLocation)?.id ?? "");
      })
      .catch((error: unknown) => {
        if (!active) return;
        setLocations([]);
        setFarms([]);
        setObservations([]);
        setObservationsError(errorMessage(error));
      })
      .finally(() => {
        if (active) setObservationsLoading(false);
      });
    return () => {
      active = false;
    };
  }, [actor, signedIn, selectedOrganizationId]);

  useEffect(() => {
    if (!actor || !signedIn || !selectedObservation) {
      setPublicProjection(null);
      setPublicError("");
      setPublicLoading(false);
      return;
    }
    let active = true;
    setPublicLoading(true);
    setPublicError("");
    void findPublicObservation(actor, selectedObservation.organizationId, selectedObservation.id)
      .then((projection) => {
        if (active) setPublicProjection(projection);
      })
      .catch((error: unknown) => {
        if (!active) return;
        setPublicProjection(null);
        setPublicError(errorMessage(error));
      })
      .finally(() => {
        if (active) setPublicLoading(false);
      });
    return () => {
      active = false;
    };
  }, [actor, signedIn, selectedObservation]);

  useEffect(() => {
    setReworkReason("");
    setReworkError("");
    setReworkSource(
      selectedObservation && !isEncryptedObservation(selectedObservation)
        ? selectedObservation.source
        : "",
    );
  }, [selectedObservation]);

  useEffect(() => {
    if (
      !actor ||
      !signedIn ||
      !selectedObservation ||
      (selectedObservation.status !== "rejected" &&
        selectedObservation.status !== "rework")
    ) {
      setReworkRecord(null);
      return;
    }
    let active = true;
    setReworkRecord(null);
    void getObservationRework(actor, selectedObservation.organizationId, selectedObservation.id)
      .then((record) => {
        if (active) setReworkRecord(record);
      })
      .catch(() => {
        if (active) setReworkRecord(null);
      });
    return () => {
      active = false;
    };
  }, [actor, signedIn, selectedObservation]);

  function replaceObservation(updated: ObservationRecord) {
    setObservations((current) =>
      current.map((observation) => (observation.id === updated.id ? updated : observation)),
    );
  }

  async function handleCreate(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    if (!actor || !selectedOrganization || !selectedLocation || !selectedFarm) return;
    const timestamp = capturedAtNs(capturedAt);
    if (timestamp === null) {
      setCreateError("Enter a valid capture date and time.");
      return;
    }
    setCreating(true);
    setCreateError("");
    try {
      const fields = {
        source,
        capturedAtNs: timestamp,
        publicConsent,
        publicSummary: publicConsent ? publicSummary : null,
      };
      const fingerprint = {
        organizationId: selectedOrganization.id,
        locationId: selectedLocation.id,
        farmId: selectedFarm.id,
        ...fields,
        capturedAtNs: timestamp.toString(),
        encrypted: encryptSource,
      };
      const previousAttempt = createAttempt.current;
      const current = idempotencyKeyFor(previousAttempt, fingerprint);
      let created: ObservationRecord;
      if (encryptSource) {
        let prepared = previousAttempt?.fingerprint === current.fingerprint
          ? previousAttempt.encrypted
          : undefined;
        if (prepared === undefined) {
          prepared = await prepareEncryptedObservationPayload(
            actor,
            selectedOrganization.id,
            source,
          );
          createAttempt.current = { ...current, encrypted: prepared };
        }
        created = await createEncryptedObservationWithPayload(
          actor,
          selectedOrganization.id,
          selectedLocation.id,
          selectedFarm.id,
          fields,
          current.key,
          prepared,
        );
      } else {
        createAttempt.current = { ...current, encrypted: undefined };
        created = await createObservation(
          actor,
          selectedOrganization.id,
          selectedLocation.id,
          selectedFarm.id,
          fields,
          current.key,
        );
      }
      createAttempt.current = null;
      setObservations((currentObservations) => [...currentObservations, created]);
      setSelectedObservationId(created.id);
      if (encryptSource) {
        setDecrypted({ observationId: created.id, source: source.trim() });
      }
      setSource("");
      setCapturedAt("");
      setPublicConsent(false);
      setPublicSummary("");
      setEncryptSource(false);
    } catch (error) {
      setCreateError(errorMessage(error));
    } finally {
      setCreating(false);
    }
  }

  async function handleSubmit() {
    if (!actor || !selectedObservation || !selectedOrganization) return;
    setSubmitting(true);
    setSubmitError("");
    try {
      const payload = {
        organizationId: selectedOrganization.id,
        observationId: selectedObservation.id,
      };
      const previous = submitAttempts.current.get(selectedObservation.id) ?? null;
      const current = idempotencyKeyFor(previous, payload);
      submitAttempts.current.set(selectedObservation.id, current);
      const submitted = await submitObservation(
        actor,
        selectedOrganization.id,
        selectedObservation.id,
        current.key,
      );
      submitAttempts.current.delete(selectedObservation.id);
      replaceObservation(submitted);
    } catch (error) {
      setSubmitError(errorMessage(error));
    } finally {
      setSubmitting(false);
    }
  }

  async function handleReview(action: "verify" | "reject") {
    if (!actor || !selectedObservation || !selectedOrganization) return;
    setReviewing(action);
    setReviewError("");
    try {
      const attemptKey = `${action}:${selectedObservation.id}`;
      const payload = {
        organizationId: selectedOrganization.id,
        observationId: selectedObservation.id,
        reason: reviewReason.trim(),
      };
      const previous = reviewAttempts.current.get(attemptKey) ?? null;
      const current = idempotencyKeyFor(previous, payload);
      reviewAttempts.current.set(attemptKey, current);
      const reviewed =
        action === "verify"
          ? await verifyObservation(
              actor,
              selectedOrganization.id,
              selectedObservation.id,
              reviewReason,
              current.key,
            )
          : await rejectObservation(
              actor,
              selectedOrganization.id,
              selectedObservation.id,
              reviewReason,
              current.key,
            );
      reviewAttempts.current.delete(attemptKey);
      setReviewReason("");
      replaceObservation(reviewed);
    } catch (error) {
      setReviewError(errorMessage(error));
    } finally {
      setReviewing(null);
    }
  }

  async function handleRework(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    if (!actor || !selectedObservation) return;
    setReworking(true);
    setReworkError("");
    try {
      const payload = {
        observationId: selectedObservation.id,
        source: reworkSource.trim(),
        reason: reworkReason.trim(),
        encrypted: isEncryptedObservation(selectedObservation),
      };
      const previousAttempt = reworkAttempt.current;
      const current = idempotencyKeyFor(previousAttempt, payload);
      let reworked: ObservationRecord;
      if (isEncryptedObservation(selectedObservation)) {
        let prepared = previousAttempt?.fingerprint === current.fingerprint
          ? previousAttempt.encrypted
          : undefined;
        if (prepared === undefined) {
          prepared = await prepareEncryptedReworkPayload(
            actor,
            selectedObservation,
            reworkSource,
          );
          reworkAttempt.current = { ...current, encrypted: prepared };
        }
        reworked = await reworkEncryptedObservationWithPayload(
          actor,
          selectedObservation,
          reworkReason,
          current.key,
          prepared,
        );
      } else {
        reworkAttempt.current = { ...current, encrypted: undefined };
        reworked = await reworkObservation(
          actor,
          selectedObservation.organizationId,
          selectedObservation.id,
          reworkSource,
          reworkReason,
          current.key,
        );
      }
      reworkAttempt.current = null;
      replaceObservation(reworked);
      if (isEncryptedObservation(reworked)) {
        setDecrypted({ observationId: reworked.id, source: reworkSource.trim() });
      }
      setReworkSource("");
      setReworkReason("");
      const record = await getObservationRework(
        actor,
        reworked.organizationId,
        reworked.id,
      );
      setReworkRecord(record);
    } catch (error) {
      setReworkError(errorMessage(error));
    } finally {
      setReworking(false);
    }
  }

  async function handleDecrypt() {
    if (!actor || !selectedObservation) return;
    const observationId = selectedObservation.id;
    const organizationId = selectedObservation.organizationId;
    setDecryptingId(observationId);
    setDecryptFailure(null);
    try {
      const payload = await getEncryptedObservationPayload(
        actor,
        organizationId,
        observationId,
      );
      const decryptedSource = await decryptObservationSource(actor, organizationId, payload);
      setDecrypted({ observationId, source: decryptedSource });
    } catch (error) {
      setDecryptFailure({ observationId, message: errorMessage(error) });
    } finally {
      setDecryptingId(null);
    }
  }

  if (!configured) {
    return (
      <section aria-labelledby="observations-heading">
        <p className="eyebrow">Field evidence</p>
        <h2 id="observations-heading">Observations</h2>
        <p className="location-setup__alert" role="alert">
          No core canister is configured. Set VITE_KOKONUT_CORE_CANISTER_ID to use the
          ICP evidence registry.
        </p>
      </section>
    );
  }

  if (restoring) {
    return (
      <section aria-busy="true">
        <p className="eyebrow">Field evidence</p>
        <h2>Observations</h2>
        <p role="status">Checking your ICP session…</p>
      </section>
    );
  }

  if (sessionState.status === "signed-out" || sessionState.status === "signing-in") {
    return (
      <section aria-labelledby="observations-heading">
        <p className="eyebrow">Field evidence</p>
        <h2 id="observations-heading">Observations</h2>
        <p className="lead">Sign in with Internet Identity to work with field evidence.</p>
        <a className="button-link" href="/session">Sign in to continue</a>
      </section>
    );
  }

  if (sessionState.status === "error") {
    return (
      <section aria-labelledby="observations-heading">
        <p className="eyebrow">Field evidence</p>
        <h2 id="observations-heading">Observations</h2>
        <p className="location-setup__alert" role="alert">{sessionState.message}</p>
        <a className="button-link" href="/session">Review the ICP session</a>
      </section>
    );
  }

  return (
    <section aria-labelledby="observations-heading">
      <p className="eyebrow">Field evidence · Observations</p>
      <h2 id="observations-heading">Observations</h2>
      <p className="lead">
        Create an evidence draft, submit it, and have a different organization member
        verify or reject it. A public projection appears only for verified evidence
        with explicit consent and a public summary.
      </p>

      {organizationsError ? (
        <p className="location-setup__alert" role="alert">{organizationsError}</p>
      ) : null}
      {organizationsLoading ? <p role="status">Loading your organizations…</p> : null}

      <div className="location-setup__field location-setup__field-wide">
        <label htmlFor="observation-organization">Organization</label>
        <select
          id="observation-organization"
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

      {observationsError ? (
        <p className="location-setup__alert" role="alert">{observationsError}</p>
      ) : null}
      {observationsLoading ? <p role="status">Loading observations…</p> : null}

      <div className="workflow-grid">
        <article className="workflow-card">
          <div>
            <p className="eyebrow">Evidence records</p>
            <h3>Observation list</h3>
          </div>
          {!observationsLoading && observations.length === 0 ? (
            <p className="location-setup__help">
              No observations yet. Create the first draft below.
            </p>
          ) : null}
          <ul>
            {observations.map((observation) => (
              <li key={observation.id}>
                <button
                  type="button"
                  className="location-setup__secondary-action"
                  aria-pressed={observation.id === selectedObservationId}
                  onClick={() => setSelectedObservationId(observation.id)}
                >
                  {observation.id} · {observation.status} · {isEncryptedObservation(observation) ? "encrypted source" : observation.source}
                </button>
              </li>
            ))}
          </ul>
        </article>

        <article className="workflow-card">
          <div>
            <p className="eyebrow">Selected observation</p>
            <h3>{selectedObservation?.id ?? "Choose an observation"}</h3>
          </div>
          {selectedObservation ? (
            <dl className="location-setup__result">
              <div><dt>Status</dt><dd>{selectedObservation.status}</dd></div>
              <div>
                <dt>Source</dt>
                <dd>
                  {isEncryptedObservation(selectedObservation)
                    ? selectedDecryptedSource ?? "Encrypted source; decrypt below"
                    : selectedObservation.source}
                </dd>
              </div>
              {isEncryptedObservation(selectedObservation) ? (
                <div><dt>Ciphertext marker</dt><dd><code>{selectedObservation.source}</code></dd></div>
              ) : null}
              <div><dt>Captured</dt><dd>{formatTimestamp(selectedObservation.capturedAtNs)}</dd></div>
              <div><dt>Created by</dt><dd title={selectedObservation.createdBy.toText()}>{shortPrincipal(selectedObservation.createdBy)}</dd></div>
              <div><dt>Submitted by</dt><dd>{selectedObservation.submittedBy ? shortPrincipal(selectedObservation.submittedBy) : "not submitted"}</dd></div>
              <div><dt>Reviewed by</dt><dd>{selectedObservation.reviewedBy ? shortPrincipal(selectedObservation.reviewedBy) : "not reviewed"}</dd></div>
              <div><dt>Review reason</dt><dd>{selectedObservation.reviewReason ?? "none"}</dd></div>
              <div><dt>Evidence digest</dt><dd><code>{selectedObservation.evidenceDigest}</code></dd></div>
            </dl>
          ) : (
            <p className="location-setup__help">Select an observation to see its lifecycle.</p>
          )}
          {selectedObservation && isEncryptedObservation(selectedObservation) ? (
            <div className="location-setup__form">
              <h4>Private evidence</h4>
              <p className="location-setup__help">
                The source is encrypted in the browser. Decryption requires the
                authorized vetKey path and verifies the plaintext digest.
              </p>
              {selectedDecryptedSource ? (
                <p role="status">Decrypted locally for this view.</p>
              ) : (
                <div className="location-setup__actions">
                  <button
                    type="button"
                    className="button-link"
                    disabled={decryptingId === selectedObservation.id}
                    onClick={() => void handleDecrypt()}
                  >
                    {decryptingId === selectedObservation.id ? "Decrypting…" : "Decrypt source"}
                  </button>
                </div>
              )}
              {selectedDecryptError ? (
                <p className="location-setup__alert" role="alert">{selectedDecryptError}</p>
              ) : null}
            </div>
          ) : null}
        </article>
      </div>

      {selectedObservation ? (
        <section aria-labelledby="observation-lifecycle-heading">
          <h3 id="observation-lifecycle-heading">Lifecycle and public projection</h3>
          {callerCanManage &&
          (selectedObservation.status === "draft" ||
            selectedObservation.status === "rework") ? (
            <div className="location-setup__actions">
              <button
                type="button"
                className="button-link"
                disabled={submitting}
                onClick={() => void handleSubmit()}
              >
                {submitting ? "Submitting…" : "Submit for review"}
              </button>
            </div>
          ) : null}
          {submitError ? (
            <p className="location-setup__alert" role="alert">{submitError}</p>
          ) : null}

          {reworkRecord ? (
            <dl className="location-setup__result">
              <div><dt>Rework reason</dt><dd>{reworkRecord.reason}</dd></div>
              <div>
                <dt>Previous review reason</dt>
                <dd>{reworkRecord.previousReviewReason ?? "none"}</dd>
              </div>
            </dl>
          ) : null}

          {selectedObservation.status === "rejected" && callerCanManage ? (
            <form className="location-setup__form" onSubmit={(event) => void handleRework(event)}>
              <h4>Rework this observation</h4>
              <p className="location-setup__help">
                A revision replaces the source, clears the current review, and
                returns to the draft/rework state. The previous reviewer and
                reason remain recorded.
                {isEncryptedObservation(selectedObservation)
                  ? " The encrypted revision uses a fresh payload id and key."
                  : ""}
              </p>
              <div className="location-setup__field">
                <label htmlFor="rework-source">Revised evidence source</label>
                <textarea
                  id="rework-source"
                  value={reworkSource}
                  onChange={(event) => setReworkSource(event.target.value)}
                  required
                  maxLength={512}
                />
              </div>
              <div className="location-setup__field">
                <label htmlFor="rework-reason">Rework reason</label>
                <input
                  id="rework-reason"
                  value={reworkReason}
                  onChange={(event) => setReworkReason(event.target.value)}
                  required
                  maxLength={512}
                />
              </div>
              {reworkError ? (
                <p className="location-setup__alert" role="alert">{reworkError}</p>
              ) : null}
              <div className="location-setup__actions">
                <button
                  className="button-link"
                  type="submit"
                  disabled={reworking || reworkSource.trim() === "" || reworkReason.trim() === ""}
                >
                  {reworking ? "Starting rework…" : "Start rework"}
                </button>
              </div>
            </form>
          ) : null}

          {selectedObservation.status === "rework" ? (
            <p className="location-setup__help" role="note">
              This observation is in rework. The revised evidence must be
              submitted again before a reviewer can verify it.
            </p>
          ) : null}

          {selectedObservation.status === "submitted" && !mayReview ? (
            <p className="location-setup__help" role="note">
              This observation is awaiting a reviewer who did not create it.
            </p>
          ) : null}
          {mayReview ? (
            <div className="location-setup__form">
              <div className="location-setup__field">
                <label htmlFor="review-reason">Review reason</label>
                <input
                  id="review-reason"
                  value={reviewReason}
                  onChange={(event) => setReviewReason(event.target.value)}
                  required
                  maxLength={512}
                />
              </div>
              {reviewError ? (
                <p className="location-setup__alert" role="alert">{reviewError}</p>
              ) : null}
              <div className="location-setup__actions">
                <button
                  type="button"
                  className="button-link"
                  disabled={reviewing !== null || reviewReason.trim() === ""}
                  onClick={() => void handleReview("verify")}
                >
                  {reviewing === "verify" ? "Verifying…" : "Verify observation"}
                </button>
                <button
                  type="button"
                  className="location-setup__secondary-action"
                  disabled={reviewing !== null || reviewReason.trim() === ""}
                  onClick={() => void handleReview("reject")}
                >
                  {reviewing === "reject" ? "Rejecting…" : "Reject observation"}
                </button>
              </div>
            </div>
          ) : null}

          <div className="workflow-grid">
            <article className="workflow-card" aria-labelledby="public-projection-heading">
              <p className="eyebrow">Anonymous projection</p>
              <h4 id="public-projection-heading">Public projection</h4>
              {publicLoading ? <p role="status">Checking the public projection…</p> : null}
              {publicError ? (
                <p className="location-setup__alert" role="alert">{publicError}</p>
              ) : null}
              {!publicLoading && !publicError && publicProjection === null ? (
                <p className="location-setup__help">
                  Not public. The projection requires verified status, explicit public
                  consent, and a non-empty public summary.
                </p>
              ) : null}
              {publicProjection ? (
                <dl className="location-setup__result">
                  <div><dt>Summary</dt><dd>{publicProjection.publicSummary}</dd></div>
                  <div><dt>Reviewed</dt><dd>{formatTimestamp(publicProjection.reviewedAtNs)}</dd></div>
                  <div><dt>Digest</dt><dd><code>{publicProjection.evidenceDigest}</code></dd></div>
                  <div><dt>Organization</dt><dd>{publicProjection.organizationId}</dd></div>
                  <div><dt>Location</dt><dd>{publicProjection.locationId}</dd></div>
                  <div><dt>Farm</dt><dd>{publicProjection.farmId}</dd></div>
                </dl>
              ) : null}
            </article>
          </div>
        </section>
      ) : null}

      {callerCanManage ? (
        <section aria-labelledby="create-observation-heading">
          <h3 id="create-observation-heading">Create an observation draft</h3>
          <form className="location-setup__form" onSubmit={(event) => void handleCreate(event)}>
            <div className="location-setup__grid">
              <div className="location-setup__field">
                <label htmlFor="observation-location">Location</label>
                <select
                  id="observation-location"
                  value={locationId}
                  onChange={(event) => {
                    const nextLocation = event.target.value;
                    setLocationId(nextLocation);
                    setFarmId(farms.find((farm) => farm.location_id === nextLocation)?.id ?? "");
                  }}
                  required
                >
                  {locations.map((location) => (
                    <option key={location.id} value={location.id}>
                      {location.name} · {location.id}
                    </option>
                  ))}
                </select>
              </div>
              <div className="location-setup__field">
                <label htmlFor="observation-farm">Farm</label>
                <select
                  id="observation-farm"
                  value={farmId}
                  onChange={(event) => setFarmId(event.target.value)}
                  required
                >
                  {farmsAtLocation.map((farm) => (
                    <option key={farm.id} value={farm.id}>
                      {farm.name} · {farm.id}
                    </option>
                  ))}
                </select>
              </div>
              <div className="location-setup__field">
                <label htmlFor="observation-captured-at">Captured at</label>
                <input
                  id="observation-captured-at"
                  type="datetime-local"
                  step="1"
                  value={capturedAt}
                  onChange={(event) => setCapturedAt(event.target.value)}
                  required
                />
              </div>
              <div className="location-setup__field">
                <label htmlFor="observation-source">Evidence source</label>
                <input
                  id="observation-source"
                  value={source}
                  onChange={(event) => setSource(event.target.value)}
                  required
                  maxLength={512}
                />
                <span className="location-setup__help">
                  A short source reference. Encrypt it when it must remain private.
                </span>
              </div>
              <div className="location-setup__field">
                <label htmlFor="observation-encrypt-source">
                  <input
                    id="observation-encrypt-source"
                    type="checkbox"
                    checked={encryptSource}
                    onChange={(event) => setEncryptSource(event.target.checked)}
                  />
                  Encrypt the source with the vetKeys prototype
                </label>
                <span className="location-setup__help">
                  Uses the test key path. Do not submit personal or confidential
                  evidence until recovery and independent review are accepted.
                </span>
              </div>
            </div>
            <div className="location-setup__field">
              <label htmlFor="observation-public-consent">
                <input
                  id="observation-public-consent"
                  type="checkbox"
                  checked={publicConsent}
                  onChange={(event) => setPublicConsent(event.target.checked)}
                />
                Allow a public projection after independent verification
              </label>
            </div>
            <div className="location-setup__field">
              <label htmlFor="observation-public-summary">Public summary</label>
              <textarea
                id="observation-public-summary"
                value={publicSummary}
                onChange={(event) => setPublicSummary(event.target.value)}
                required={publicConsent}
                maxLength={512}
              />
              <span className="location-setup__help">
                Only this summary, the evidence digest and reviewed IDs are public.
              </span>
            </div>
            {createError ? (
              <p className="location-setup__alert" role="alert">{createError}</p>
            ) : null}
            <div className="location-setup__actions">
              <button
                className="button-link"
                type="submit"
                disabled={creating || !selectedLocation || !selectedFarm}
              >
                {creating ? "Creating draft…" : "Create observation draft"}
              </button>
            </div>
          </form>
        </section>
      ) : (
        <p className="migration-note" role="note">
          You can read this organization's evidence and independently review records
          created by somebody else. Only the recorded owner can create and submit drafts.
        </p>
      )}
    </section>
  );
}
