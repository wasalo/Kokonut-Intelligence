import { useCallback, useEffect, useRef, useState, type FormEvent } from "react";

import { Principal } from "@icp-sdk/core/principal";

import { useIcpSessionContext } from "../auth/IcpSessionProvider";
import {
  listFarms,
  listLocations,
  listOrganizations,
} from "../general-operations/farmRegistryData";
import { CoreErrorFailure } from "../general-operations/locationSetupData";
import {
  enqueueFieldCapture,
  IndexedDbFieldCaptureStore,
  syncPendingFieldCaptures,
  type FieldCaptureRecord,
} from "./fieldCaptureQueue";
import {
  cacheOrganizations,
  cachedRegistryScope,
  cacheRegistryScope,
  loadFieldRegistryCache,
  isRecordedOwner,
  type FieldRegistryFarm,
  type FieldRegistryLocation,
  type FieldRegistryOrganization,
} from "./fieldCaptureRegistryCache";

const captureStore = new IndexedDbFieldCaptureStore();

function errorMessage(error: unknown): string {
  if (error instanceof CoreErrorFailure) {
    return error.message;
  }
  return error instanceof Error ? error.message : "The request could not be completed.";
}

function capturedAtNs(value: string): bigint | null {
  const milliseconds = new Date(value).getTime();
  if (!Number.isFinite(milliseconds) || milliseconds <= 0) {
    return null;
  }
  return BigInt(milliseconds) * 1_000_000n;
}

function formatTimestamp(ns: bigint): string {
  return new Date(Number(ns / 1_000_000n)).toISOString();
}

function phaseLabel(phase: FieldCaptureRecord["phase"]): string {
  if (phase === "pending-create") return "Waiting to create";
  if (phase === "pending-submit") return "Created; waiting to submit";
  return "Submitted";
}

export function FieldCapturePage() {
  const { state: sessionState, actor, restoring, configured } = useIcpSessionContext();
  const signedIn = sessionState.status === "signed-in";
  const principal = signedIn ? Principal.fromText(sessionState.principal).toText() : "";
  const [organizations, setOrganizations] = useState<FieldRegistryOrganization[]>([]);
  const [locations, setLocations] = useState<FieldRegistryLocation[]>([]);
  const [farms, setFarms] = useState<FieldRegistryFarm[]>([]);
  const [registryLoading, setRegistryLoading] = useState(false);
  const [registryError, setRegistryError] = useState("");
  const [selectedOrganizationId, setSelectedOrganizationId] = useState("");
  const [locationId, setLocationId] = useState("");
  const [farmId, setFarmId] = useState("");
  const [captures, setCaptures] = useState<FieldCaptureRecord[]>([]);
  const [queueLoaded, setQueueLoaded] = useState(false);
  const [queueError, setQueueError] = useState("");
  const [syncing, setSyncing] = useState(false);
  const [syncMessage, setSyncMessage] = useState("");
  const [online, setOnline] = useState(() => navigator.onLine);
  const [source, setSource] = useState("");
  const [capturedAt, setCapturedAt] = useState("");
  const [publicConsent, setPublicConsent] = useState(false);
  const [publicSummary, setPublicSummary] = useState("");
  const [saving, setSaving] = useState(false);
  const [saveError, setSaveError] = useState("");
  const syncingRef = useRef(false);

  const selectedOrganization =
    organizations.find((organization) => organization.id === selectedOrganizationId) ?? null;
  const callerCanManage =
    selectedOrganization !== null && isRecordedOwner(selectedOrganization, principal);
  const selectedLocation = locations.find((location) => location.id === locationId) ?? null;
  const farmsAtLocation = farms.filter((farm) => farm.location_id === locationId);
  const selectedFarm = farmsAtLocation.find((farm) => farm.id === farmId) ?? null;

  const refreshQueue = useCallback(async () => {
    if (!signedIn) return;
    const records = await captureStore.list(principal);
    setCaptures(records);
  }, [principal, signedIn]);

  const syncPending = useCallback(async () => {
    if (!actor || !signedIn || syncingRef.current) return;
    syncingRef.current = true;
    setSyncing(true);
    setSyncMessage("");
    setQueueError("");
    try {
      const results = await syncPendingFieldCaptures(captureStore, actor, principal);
      await refreshQueue();
      const failed = results.filter((result) => result.error !== null);
      if (failed.length > 0) {
        setSyncMessage(
          `${results.length - failed.length} synced; ${failed.length} still pending. ` +
            "The pending records keep their original idempotency keys.",
        );
      } else if (results.length > 0) {
        setSyncMessage(`${results.length} capture${results.length === 1 ? "" : "s"} synced.`);
      } else {
        setSyncMessage("The queue is up to date.");
      }
    } catch (error) {
      setQueueError(errorMessage(error));
    } finally {
      syncingRef.current = false;
      setSyncing(false);
    }
  }, [actor, principal, refreshQueue, signedIn]);

  useEffect(() => {
    const updateOnline = () => setOnline(navigator.onLine);
    window.addEventListener("online", updateOnline);
    window.addEventListener("offline", updateOnline);
    return () => {
      window.removeEventListener("online", updateOnline);
      window.removeEventListener("offline", updateOnline);
    };
  }, []);

  useEffect(() => {
    if (!signedIn) {
      setCaptures([]);
      setQueueLoaded(false);
      setOrganizations([]);
      setLocations([]);
      setFarms([]);
      return;
    }
    setCaptures([]);
    setQueueLoaded(false);
    const cached = loadFieldRegistryCache(window.localStorage, principal);
    setOrganizations(cached.organizations);
    setSelectedOrganizationId((selected) =>
      cached.organizations.some((organization) => organization.id === selected)
        ? selected
        : cached.organizations[0]?.id ?? "",
    );
    setQueueError("");
    void captureStore
      .list(principal)
      .then((records) => {
        setCaptures(records);
        setQueueLoaded(true);
      })
      .catch((error: unknown) => {
        setQueueError(errorMessage(error));
        setQueueLoaded(true);
      });
  }, [principal, signedIn]);

  useEffect(() => {
    if (!actor || !signedIn) return;
    let active = true;
    setRegistryLoading(true);
    setRegistryError("");
    void listOrganizations(actor)
      .then((loaded) => {
        if (!active) return;
        cacheOrganizations(window.localStorage, principal, loaded);
        const visibleOrganizations = loaded.map((organization) => ({
          id: organization.id,
          name: organization.name,
          owner: organization.owner.toText(),
        }));
        setOrganizations(visibleOrganizations);
        setSelectedOrganizationId((selected) =>
          visibleOrganizations.some((organization) => organization.id === selected)
            ? selected
            : visibleOrganizations[0]?.id ?? "",
        );
      })
      .catch((error: unknown) => {
        if (!active) return;
        setRegistryError(
          `${errorMessage(error)} Showing cached registry choices when available.`,
        );
      })
      .finally(() => {
        if (active) setRegistryLoading(false);
      });
    return () => {
      active = false;
    };
  }, [actor, principal, signedIn]);

  useEffect(() => {
    if (!actor || !signedIn || !selectedOrganizationId) {
      setLocations([]);
      setFarms([]);
      setLocationId("");
      setFarmId("");
      return;
    }
    const cached = loadFieldRegistryCache(window.localStorage, principal);
    const scope = cachedRegistryScope(cached, selectedOrganizationId);
    setLocations(scope.locations);
    setFarms(scope.farms);
    setLocationId(scope.locations[0]?.id ?? "");
    setFarmId(
      scope.farms.find((farm) => farm.location_id === scope.locations[0]?.id)?.id ?? "",
    );
    let active = true;
    void Promise.all([
      listLocations(actor, selectedOrganizationId),
      listFarms(actor, selectedOrganizationId),
    ])
      .then(([loadedLocations, loadedFarms]) => {
        if (!active) return;
        cacheRegistryScope(window.localStorage, principal, selectedOrganizationId, {
          locations: loadedLocations,
          farms: loadedFarms,
        });
        setLocations(loadedLocations);
        setFarms(loadedFarms);
        setLocationId(loadedLocations[0]?.id ?? "");
        setFarmId(
          loadedFarms.find((farm) => farm.location_id === loadedLocations[0]?.id)?.id ?? "",
        );
        setRegistryError("");
      })
      .catch((error: unknown) => {
        if (!active) return;
        setRegistryError(
          `${errorMessage(error)} Showing cached registry choices when available.`,
        );
      });
    return () => {
      active = false;
    };
  }, [actor, principal, selectedOrganizationId, signedIn]);

  useEffect(() => {
    if (queueLoaded && signedIn && navigator.onLine) {
      void syncPending();
    }
  }, [queueLoaded, signedIn, syncPending]);

  useEffect(() => {
    const syncWhenOnline = () => {
      if (navigator.onLine) {
        void syncPending();
      }
    };
    window.addEventListener("online", syncWhenOnline);
    return () => window.removeEventListener("online", syncWhenOnline);
  }, [syncPending]);

  async function handleQueueCapture(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    if (!signedIn || !callerCanManage || !selectedOrganization || !selectedLocation || !selectedFarm) return;
    const timestamp = capturedAtNs(capturedAt);
    if (timestamp === null) {
      setSaveError("Enter a valid capture date and time.");
      return;
    }
    setSaving(true);
    setSaveError("");
    try {
      await enqueueFieldCapture(
        captureStore,
        {
          principal,
          organizationId: selectedOrganization.id,
          locationId: selectedLocation.id,
          farmId: selectedFarm.id,
          fields: {
            source,
            capturedAtNs: timestamp,
            publicConsent,
            publicSummary: publicConsent ? publicSummary : null,
          },
        },
      );
      setSource("");
      setCapturedAt("");
      setPublicConsent(false);
      setPublicSummary("");
      await refreshQueue();
      if (navigator.onLine) {
        await syncPending();
      } else {
        setSyncMessage("Saved locally. It will sync when this browser is online.");
      }
    } catch (error) {
      setSaveError(errorMessage(error));
    } finally {
      setSaving(false);
    }
  }

  if (!configured) {
    return (
      <section aria-labelledby="field-capture-heading">
        <p className="eyebrow">Field Operations · ICP capture</p>
        <h2 id="field-capture-heading">Field capture</h2>
        <p role="alert">
          No core canister is configured. Set VITE_KOKONUT_CORE_CANISTER_ID to use the
          ICP evidence registry.
        </p>
      </section>
    );
  }

  if (restoring) {
    return (
      <section aria-busy="true">
        <p className="eyebrow">Field Operations · ICP capture</p>
        <h2>Field capture</h2>
        <p role="status">Checking your ICP session…</p>
      </section>
    );
  }

  if (sessionState.status === "signed-out" || sessionState.status === "signing-in") {
    return (
      <section aria-labelledby="field-capture-heading">
        <p className="eyebrow">Field Operations · ICP capture</p>
        <h2 id="field-capture-heading">Field capture</h2>
        <p className="lead">Sign in with Internet Identity to capture field evidence.</p>
        <a className="primary-action" href="/session">Sign in to continue</a>
      </section>
    );
  }

  if (sessionState.status === "error") {
    return (
      <section aria-labelledby="field-capture-heading">
        <p className="eyebrow">Field Operations · ICP capture</p>
        <h2 id="field-capture-heading">Field capture</h2>
        <p role="alert">{sessionState.message}</p>
        <a className="primary-action" href="/session">Review the ICP session</a>
      </section>
    );
  }

  return (
    <section aria-labelledby="field-capture-heading">
      <p className="eyebrow">Field Operations · ICP capture</p>
      <h2 id="field-capture-heading">Field capture</h2>
      <p className="lead">
        Save an observation against a known farm, then create and submit it when the
        browser is online. The queue keeps the same idempotency keys across reloads,
        so a retry cannot create a duplicate observation.
      </p>
      <p className="migration-note" role="note">
        This is the metadata-only ICP preview. Captures stay in this browser for this
        Internet Identity principal. Do not enter personal or sensitive source data,
        and do not clear site data before a pending capture syncs.
      </p>
      <p role="status">{online ? "Browser online" : "Browser offline"}</p>
      {syncMessage ? <p role="status">{syncMessage}</p> : null}
      {queueError ? <p role="alert">{queueError}</p> : null}
      {registryError ? <p role="alert">{registryError}</p> : null}
      {registryLoading ? <p role="status">Refreshing registry choices…</p> : null}

      {callerCanManage ? (
        <form className="farm-activity-draft-form" onSubmit={(event) => void handleQueueCapture(event)}>
        <h3>Capture an observation</h3>
        <p className="lead">
          The capture is saved to the local queue first. When online, this screen
          creates the draft and submits it for independent review.
        </p>
        <div className="farm-activity-form-grid">
          <div className="farm-activity-field farm-activity-field-wide">
            <label htmlFor="capture-organization">Organization</label>
            <select
              id="capture-organization"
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
            <label htmlFor="capture-location">Location</label>
            <select
              id="capture-location"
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
          <div className="farm-activity-field">
            <label htmlFor="capture-farm">Farm</label>
            <select
              id="capture-farm"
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
          <div className="farm-activity-field">
            <label htmlFor="capture-captured-at">Captured at</label>
            <input
              id="capture-captured-at"
              type="datetime-local"
              step="1"
              value={capturedAt}
              onChange={(event) => setCapturedAt(event.target.value)}
              required
            />
          </div>
          <div className="farm-activity-field">
            <label htmlFor="capture-source">Evidence source</label>
            <input
              id="capture-source"
              value={source}
              onChange={(event) => setSource(event.target.value)}
              required
              maxLength={512}
            />
          </div>
          <div className="farm-activity-field farm-activity-field-wide">
            <label htmlFor="capture-public-consent">
              <input
                id="capture-public-consent"
                type="checkbox"
                checked={publicConsent}
                onChange={(event) => setPublicConsent(event.target.checked)}
              />
              Allow a public projection after independent verification
            </label>
          </div>
          <div className="farm-activity-field farm-activity-field-wide">
            <label htmlFor="capture-public-summary">Public summary</label>
            <textarea
              id="capture-public-summary"
              value={publicSummary}
              onChange={(event) => setPublicSummary(event.target.value)}
              required={publicConsent}
              maxLength={512}
            />
          </div>
        </div>
        {saveError ? <p role="alert">{saveError}</p> : null}
        <div className="farm-activity-form-actions">
          <button
            className="primary-action"
            type="submit"
            disabled={saving || !selectedOrganization || !selectedLocation || !selectedFarm}
          >
            {saving ? "Saving…" : "Save to offline queue"}
          </button>
        </div>
        </form>
      ) : (
        <p className="migration-note" role="note">
          This principal can read this organization's evidence but cannot create a
          capture. Only the recorded owner may create and submit drafts in this
          slice. Sync receipts remain available below.
        </p>
      )}

      <section aria-labelledby="capture-queue-heading">
        <div className="field-actions">
          <h3 id="capture-queue-heading">Local queue and sync receipts</h3>
          <button
            className="secondary-action"
            type="button"
            disabled={syncing || !signedIn}
            onClick={() => void syncPending()}
          >
            {syncing ? "Syncing…" : "Sync now"}
          </button>
        </div>
        {!queueLoaded ? <p role="status">Loading the local queue…</p> : null}
        {queueLoaded && captures.length === 0 ? (
          <p>No captures are queued in this browser for this principal.</p>
        ) : null}
        <div className="farm-activity-list">
          {captures.map((capture) => (
            <article className="farm-activity-card" key={capture.localId}>
              <header>
                <div>
                  <h4>{capture.source}</h4>
                  <p>{capture.localId}</p>
                </div>
                <strong>{phaseLabel(capture.phase)}</strong>
              </header>
              <dl>
                <div><dt>Captured</dt><dd>{formatTimestamp(capture.capturedAtNs)}</dd></div>
                <div><dt>Observation</dt><dd>{capture.observationId ?? "not created yet"}</dd></div>
                <div><dt>Attempts</dt><dd>{capture.attempts}</dd></div>
                <div><dt>Last error</dt><dd>{capture.lastError ?? "none"}</dd></div>
                <div><dt>Create key</dt><dd><code>{capture.createKey}</code></dd></div>
                <div><dt>Submit key</dt><dd><code>{capture.submitKey}</code></dd></div>
              </dl>
            </article>
          ))}
        </div>
      </section>
    </section>
  );
}
