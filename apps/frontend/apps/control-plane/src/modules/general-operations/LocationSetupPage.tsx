import { useEffect, useRef, useState, type FormEvent } from "react";

import type { Farm, Location, Organization } from "@kokonut/icp-client";

import { useIcpSessionContext } from "../auth/IcpSessionProvider";
import {
  CoreErrorFailure,
  countFarmsByLocation,
  createFarmAtLocation,
  createLocationWithFarm,
  idempotencyKeyFor,
  listFarms,
  listLocations,
  listOrganizations,
  type FarmSetupFields,
  type IdempotencyAttempt,
  type LocationSetupFields,
} from "./locationSetupData";

interface SetupResult {
  location: Location;
  farm: Farm;
  organization: Organization;
}

function slugify(value: string): string {
  return value
    .toLowerCase()
    .trim()
    .replace(/[^a-z0-9]+/g, "-")
    .replace(/^-|-$/g, "")
    .slice(0, 64);
}

function parseLatitudeLongitudePair(text: string): [number, number] {
  const match = text.trim().match(/^(-?\d+(?:\.\d+)?)\s*,\s*(-?\d+(?:\.\d+)?)$/);
  if (!match) {
    throw new Error(
      "Paste one coordinate pair as latitude, longitude, for example 18.2473709, -71.3396854.",
    );
  }
  const latitude = Number(match[1]);
  const longitude = Number(match[2]);
  if (
    !Number.isFinite(latitude) || !Number.isFinite(longitude) ||
    latitude < -90 || latitude > 90 || longitude < -180 || longitude > 180
  ) {
    throw new Error("The coordinate pair is outside the valid WGS84 latitude/longitude ranges.");
  }
  return [latitude, longitude];
}

function errorMessage(error: unknown): string {
  if (error instanceof CoreErrorFailure) {
    return error.message;
  }
  return error instanceof Error ? error.message : "The request could not be completed.";
}

function locationLabel(location: Location, farmCount: number | undefined): string {
  const context = [location.region, location.country].filter(Boolean).join(", ");
  const farms = farmCount === undefined
    ? ""
    : ` · ${farmCount} farm${farmCount === 1 ? "" : "s"}`;
  return `${location.name}${context ? ` · ${context}` : ""}${farms}`;
}

export function LocationSetupPage() {
  const { state: sessionState, actor, restoring, configured } = useIcpSessionContext();
  const signedIn = sessionState.status === "signed-in";
  const [organizations, setOrganizations] = useState<Organization[]>([]);
  const [organizationsLoading, setOrganizationsLoading] = useState(false);
  const [organizationError, setOrganizationError] = useState("");
  const [locations, setLocations] = useState<Location[]>([]);
  const [locationsLoading, setLocationsLoading] = useState(false);
  const [locationsError, setLocationsError] = useState("");
  const [farmCounts, setFarmCounts] = useState<Map<string, number>>(new Map());
  const [selectedOrganizationId, setSelectedOrganizationId] = useState("");
  const [selectedLocationId, setSelectedLocationId] = useState("");
  const [setupMode, setSetupMode] = useState<"new_location" | "existing_location">(
    "new_location",
  );
  const [locationName, setLocationName] = useState("");
  const [locationSlug, setLocationSlug] = useState("");
  const [locationSlugEdited, setLocationSlugEdited] = useState(false);
  const [country, setCountry] = useState("");
  const [region, setRegion] = useState("");
  const [subRegion, setSubRegion] = useState("");
  const [timezone, setTimezone] = useState("");
  const [latitude, setLatitude] = useState("");
  const [longitude, setLongitude] = useState("");
  const [pastedPinCoordinates, setPastedPinCoordinates] = useState("");
  const [pinCoordinateError, setPinCoordinateError] = useState("");
  const [farmName, setFarmName] = useState("");
  const [farmSlug, setFarmSlug] = useState("");
  const [farmSlugEdited, setFarmSlugEdited] = useState(false);
  const [submitting, setSubmitting] = useState(false);
  const [submitError, setSubmitError] = useState("");
  const [result, setResult] = useState<SetupResult | null>(null);
  const attempt = useRef<IdempotencyAttempt | null>(null);

  const selectedOrganization =
    organizations.find((organization) => organization.id === selectedOrganizationId) ?? null;
  const latitudeValue = latitude.trim() === "" ? Number.NaN : Number(latitude);
  const longitudeValue = longitude.trim() === "" ? Number.NaN : Number(longitude);
  const hasValidLocationPoint =
    Number.isFinite(latitudeValue) && latitudeValue >= -90 && latitudeValue <= 90 &&
    Number.isFinite(longitudeValue) && longitudeValue >= -180 && longitudeValue <= 180;
  const googleMapsPointUrl = hasValidLocationPoint
    ? `https://www.google.com/maps/search/?api=1&query=${encodeURIComponent(`${latitudeValue},${longitudeValue}`)}`
    : null;

  function applyPastedPinCoordinates() {
    try {
      const [parsedLatitude, parsedLongitude] = parseLatitudeLongitudePair(pastedPinCoordinates);
      setLatitude(String(parsedLatitude));
      setLongitude(String(parsedLongitude));
      setPinCoordinateError("");
    } catch (error) {
      setPinCoordinateError(
        error instanceof Error ? error.message : "The map coordinates could not be read.",
      );
    }
  }

  useEffect(() => {
    if (!actor || !signedIn) {
      setOrganizations([]);
      setOrganizationError("");
      setOrganizationsLoading(false);
      return;
    }
    let active = true;
    setOrganizationsLoading(true);
    setOrganizationError("");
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
        setOrganizationError(errorMessage(error));
      })
      .finally(() => {
        if (active) setOrganizationsLoading(false);
      });
    return () => {
      active = false;
    };
  }, [actor, signedIn]);

  useEffect(() => {
    if (!actor || !signedIn || setupMode !== "existing_location" || !selectedOrganizationId) {
      setLocations([]);
      setFarmCounts(new Map());
      setLocationsError("");
      setLocationsLoading(false);
      setSelectedLocationId("");
      return;
    }
    let active = true;
    setLocationsLoading(true);
    setLocationsError("");
    setSelectedLocationId("");
    void Promise.all([
      listLocations(actor, selectedOrganizationId),
      listFarms(actor, selectedOrganizationId),
    ])
      .then(([loadedLocations, loadedFarms]) => {
        if (!active) return;
        setLocations(loadedLocations);
        setFarmCounts(countFarmsByLocation(loadedFarms));
        setSelectedLocationId(loadedLocations[0]?.id ?? "");
      })
      .catch((error: unknown) => {
        if (!active) return;
        setLocations([]);
        setFarmCounts(new Map());
        setLocationsError(errorMessage(error));
      })
      .finally(() => {
        if (active) setLocationsLoading(false);
      });
    return () => {
      active = false;
    };
  }, [actor, signedIn, selectedOrganizationId, setupMode]);

  async function handleSubmit(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    if (!actor || !selectedOrganization) {
      setSubmitError("Choose an organization.");
      return;
    }
    setSubmitting(true);
    setSubmitError("");
    setResult(null);
    try {
      const farm: FarmSetupFields = { name: farmName, slug: farmSlug };
      if (setupMode === "existing_location") {
        const location = locations.find((candidate) => candidate.id === selectedLocationId);
        if (!location) {
          throw new Error("Choose an existing location.");
        }
        const payload = {
          organizationId: selectedOrganization.id,
          locationId: location.id,
          farm,
        };
        const current = idempotencyKeyFor(attempt.current, payload);
        attempt.current = current;
        const created = await createFarmAtLocation(
          actor,
          selectedOrganization.id,
          location.id,
          farm,
          current.key,
        );
        attempt.current = null;
        setResult({ location, farm: created, organization: selectedOrganization });
        return;
      }

      const locationFields: LocationSetupFields = {
        name: locationName,
        slug: locationSlug,
        country,
        region,
        subRegion,
        timezone,
        latitude: latitudeValue,
        longitude: longitudeValue,
      };
      const payload = {
        organizationId: selectedOrganization.id,
        location: locationFields,
        farm,
      };
      const current = idempotencyKeyFor(attempt.current, payload);
      attempt.current = current;
      const created = await createLocationWithFarm(
        actor,
        selectedOrganization.id,
        locationFields,
        farm,
        current.key,
      );
      attempt.current = null;
      setResult({
        location: created.location,
        farm: created.farm,
        organization: selectedOrganization,
      });
    } catch (error) {
      if (error instanceof CoreErrorFailure && "IdempotencyConflict" in error.core) {
        // The stored receipt belongs to a different request under this key.
        // The next attempt must start a fresh key rather than repeat the
        // conflict forever.
        attempt.current = null;
      }
      setSubmitError(errorMessage(error));
    } finally {
      setSubmitting(false);
    }
  }

  if (!configured) {
    return (
      <section aria-labelledby="location-setup-heading">
        <p className="eyebrow">Administration</p>
        <h2 id="location-setup-heading">Set up a location</h2>
        <p className="location-setup__alert" role="alert">
          No core canister is configured. Set VITE_KOKONUT_CORE_CANISTER_ID to use the
          ICP registry.
        </p>
      </section>
    );
  }

  if (restoring) {
    return (
      <section aria-busy="true">
        <p className="eyebrow">Administration</p>
        <h2>Set up a location</h2>
        <p role="status">Checking your ICP session…</p>
      </section>
    );
  }

  if (sessionState.status === "signed-out") {
    return (
      <section aria-labelledby="location-setup-heading">
        <p className="eyebrow">Administration</p>
        <h2 id="location-setup-heading">Set up a location</h2>
        <p className="lead">Sign in with Internet Identity to register a farm location.</p>
        <a className="button-link" href="/session">Sign in to continue</a>
      </section>
    );
  }

  if (sessionState.status === "signing-in") {
    return (
      <section aria-busy="true">
        <p className="eyebrow">Administration</p>
        <h2>Set up a location</h2>
        <p role="status">Waiting for Internet Identity…</p>
      </section>
    );
  }

  if (sessionState.status === "error") {
    return (
      <section aria-labelledby="location-setup-heading">
        <p className="eyebrow">Administration</p>
        <h2 id="location-setup-heading">Set up a location</h2>
        <p className="location-setup__alert" role="alert">{sessionState.message}</p>
        <a className="button-link" href="/session">Review the ICP session</a>
      </section>
    );
  }

  if (result) {
    return (
      <section aria-labelledby="location-setup-success-heading">
        <p className="eyebrow">Administration · Complete</p>
        <h2 id="location-setup-success-heading">
          {result.farm.name} is ready under {result.location.name}
        </h2>
        <p className="lead">
          The records were written to the ICP registry under {result.organization.name}.
          Verification and publication remain separate.
        </p>
        <dl className="location-setup__result">
          <div><dt>Organization ID</dt><dd>{result.organization.id}</dd></div>
          <div><dt>Location ID</dt><dd>{result.location.id}</dd></div>
          <div><dt>Farm ID</dt><dd>{result.farm.id}</dd></div>
        </dl>
        <div className="workflow-grid">
          <article className="workflow-card">
            <div>
              <p className="eyebrow">Continue setup</p>
              <h3>Open the current operator console</h3>
              <p>Use its supported location-scoped farm-activity and review forms.</p>
            </div>
            <a className="button-link" href="/operator/">Open operator console</a>
          </article>
          <article className="workflow-card workflow-card-muted">
            <div>
              <p className="eyebrow">Field operations</p>
              <h3>Check the field workspace</h3>
              <p>Review the location from the Field Operations workspace.</p>
            </div>
            <a className="button-link" href="/field/records">Open field records</a>
          </article>
        </div>
      </section>
    );
  }

  return (
    <section aria-labelledby="location-setup-heading">
      <p className="eyebrow">Administration · Farm onboarding</p>
      <h2 id="location-setup-heading">Set up a location or farm</h2>
      <p className="lead">
        Create a new operating location with its first farm, or add a farm to an existing
        location in the ICP registry.
      </p>
      <p className="migration-note" role="note">
        This Phase 1 form records a representative point and the registry relationship.
        Boundaries, farm area/type/description, owner-decision references and starter scopes
        are not part of the ICP record yet; the existing Gateway workflow remains available
        in the operator console.
      </p>

      {organizationError ? (
        <p className="location-setup__alert" role="alert">{organizationError}</p>
      ) : null}
      {organizationsLoading ? <p role="status">Loading your organizations…</p> : null}
      {!organizationsLoading && !organizationError && organizations.length === 0 ? (
        <p className="location-setup__alert" role="status">
          No organizations are available for this principal. Create one before setting up a
          location.
        </p>
      ) : null}

      {organizations.length > 0 ? (
        <form className="location-setup__form" onSubmit={(event) => void handleSubmit(event)}>
          <fieldset disabled={submitting}>
            <legend>Tenant assignment</legend>
            <div className="location-setup__grid">
              <div className="location-setup__field location-setup__field-wide">
                <label htmlFor="location-setup-organization">Tenant organization</label>
                <select
                  id="location-setup-organization"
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
                <p className="location-setup__help">
                  This chooses the Kokonut tenant that administers the record. It does not
                  establish land title.
                </p>
              </div>
              <div className="location-setup__field location-setup__field-wide">
                <span className="location-setup__help">What are you setting up?</span>
                <div className="location-setup__mode-options">
                  <label className="location-setup__check">
                    <input
                      type="radio"
                      name="location-setup-mode"
                      value="new_location"
                      checked={setupMode === "new_location"}
                      onChange={() => setSetupMode("new_location")}
                    />
                    <span>Create a new location and its first farm</span>
                  </label>
                  <label className="location-setup__check">
                    <input
                      type="radio"
                      name="location-setup-mode"
                      value="existing_location"
                      checked={setupMode === "existing_location"}
                      onChange={() => setSetupMode("existing_location")}
                    />
                    <span>Add a farm to an existing location</span>
                  </label>
                </div>
              </div>
            </div>
          </fieldset>

          {setupMode === "existing_location" ? (
            <fieldset disabled={submitting}>
              <legend>Existing location</legend>
              {locationsError ? (
                <p className="location-setup__alert" role="alert">{locationsError}</p>
              ) : null}
              {locationsLoading ? <p role="status">Loading locations…</p> : null}
              {!locationsLoading && !locationsError && locations.length === 0 ? (
                <p className="location-setup__alert" role="status">
                  {selectedOrganizationId
                    ? "No locations exist under this organization yet. Create a new location first."
                    : "Choose an organization to load its locations."}
                </p>
              ) : null}
              {locations.length > 0 ? (
                <div className="location-setup__grid">
                  <div className="location-setup__field location-setup__field-wide">
                    <label htmlFor="location-setup-existing-location">Location</label>
                    <select
                      id="location-setup-existing-location"
                      value={selectedLocationId}
                      onChange={(event) => setSelectedLocationId(event.target.value)}
                      required
                    >
                      {locations.map((location) => (
                        <option key={location.id} value={location.id}>
                          {locationLabel(location, farmCounts.get(location.id))}
                        </option>
                      ))}
                    </select>
                    <p className="location-setup__help">
                      The selected location’s name, point and history are kept as they are.
                    </p>
                  </div>
                </div>
              ) : null}
            </fieldset>
          ) : (
            <fieldset disabled={submitting}>
              <legend>Location details</legend>
              <div className="location-setup__grid">
                <div className="location-setup__field">
                  <label htmlFor="location-name">Location name</label>
                  <input
                    id="location-name"
                    value={locationName}
                    onChange={(event) => {
                      const value = event.target.value;
                      setLocationName(value);
                      if (!locationSlugEdited) setLocationSlug(slugify(value));
                    }}
                    required
                    maxLength={120}
                  />
                </div>
                <div className="location-setup__field">
                  <label htmlFor="location-slug">Location slug</label>
                  <input
                    id="location-slug"
                    value={locationSlug}
                    onChange={(event) => {
                      setLocationSlug(event.target.value);
                      setLocationSlugEdited(true);
                    }}
                    pattern="[a-z0-9]+(-[a-z0-9]+)*"
                    required
                    maxLength={64}
                  />
                  <span className="location-setup__help">Lowercase letters, numbers, and hyphens.</span>
                </div>
                <div className="location-setup__field">
                  <label htmlFor="location-country">Country</label>
                  <input
                    id="location-country"
                    value={country}
                    onChange={(event) => setCountry(event.target.value)}
                    required
                    maxLength={64}
                  />
                </div>
                <div className="location-setup__field">
                  <label htmlFor="location-region">Region or province</label>
                  <input
                    id="location-region"
                    value={region}
                    onChange={(event) => setRegion(event.target.value)}
                    required
                    maxLength={96}
                  />
                </div>
                <div className="location-setup__field">
                  <label htmlFor="location-sub-region">Municipality or sub-region</label>
                  <input
                    id="location-sub-region"
                    value={subRegion}
                    onChange={(event) => setSubRegion(event.target.value)}
                    maxLength={96}
                  />
                </div>
                <div className="location-setup__field">
                  <label htmlFor="location-timezone">IANA time zone</label>
                  <input
                    id="location-timezone"
                    value={timezone}
                    onChange={(event) => setTimezone(event.target.value)}
                    placeholder="America/Santo_Domingo"
                    required
                    maxLength={64}
                  />
                </div>
                <div className="location-setup__field">
                  <label htmlFor="location-latitude">Latitude</label>
                  <input
                    id="location-latitude"
                    type="number"
                    min="-90"
                    max="90"
                    step="any"
                    value={latitude}
                    onChange={(event) => setLatitude(event.target.value)}
                    placeholder="18.2473709"
                    required
                  />
                </div>
                <div className="location-setup__field">
                  <label htmlFor="location-longitude">Longitude</label>
                  <input
                    id="location-longitude"
                    type="number"
                    min="-180"
                    max="180"
                    step="any"
                    value={longitude}
                    onChange={(event) => setLongitude(event.target.value)}
                    placeholder="-71.3396854"
                    required
                  />
                </div>
                <div className="location-setup__field location-setup__field-wide">
                  <label htmlFor="location-pin-coordinates">Paste a map pin coordinate pair</label>
                  <div className="location-setup__coordinate-entry">
                    <input
                      id="location-pin-coordinates"
                      type="text"
                      inputMode="decimal"
                      value={pastedPinCoordinates}
                      onChange={(event) => {
                        setPastedPinCoordinates(event.target.value);
                        setPinCoordinateError("");
                      }}
                      placeholder="18.2473709, -71.3396854"
                      aria-describedby={
                        pinCoordinateError
                          ? "location-pin-coordinates-hint location-pin-coordinates-error"
                          : "location-pin-coordinates-hint"
                      }
                    />
                    <button
                      className="location-setup__secondary-action"
                      type="button"
                      onClick={applyPastedPinCoordinates}
                    >
                      Use map pin
                    </button>
                  </div>
                  <p className="location-setup__help" id="location-pin-coordinates-hint">
                    Paste latitude, longitude from Google Maps. This sets the location’s
                    representative point only; it does not create a boundary.
                  </p>
                  {pinCoordinateError ? (
                    <p
                      className="location-setup__alert"
                      id="location-pin-coordinates-error"
                      role="alert"
                    >
                      {pinCoordinateError}
                    </p>
                  ) : null}
                  {googleMapsPointUrl ? (
                    <a href={googleMapsPointUrl} target="_blank" rel="noreferrer">
                      View this point in Google Maps
                    </a>
                  ) : (
                    <a href="https://www.google.com/maps/" target="_blank" rel="noreferrer">
                      Find a point in Google Maps
                    </a>
                  )}
                </div>
              </div>
            </fieldset>
          )}

          <fieldset disabled={submitting}>
            <legend>Farm details</legend>
            <div className="location-setup__grid">
              <div className="location-setup__field">
                <label htmlFor="farm-name">Farm name</label>
                <input
                  id="farm-name"
                  value={farmName}
                  onChange={(event) => {
                    const value = event.target.value;
                    setFarmName(value);
                    if (!farmSlugEdited) setFarmSlug(slugify(value));
                  }}
                  required
                  maxLength={120}
                />
              </div>
              <div className="location-setup__field">
                <label htmlFor="farm-slug">Farm slug</label>
                <input
                  id="farm-slug"
                  value={farmSlug}
                  onChange={(event) => {
                    setFarmSlug(event.target.value);
                    setFarmSlugEdited(true);
                  }}
                  pattern="[a-z0-9]+(-[a-z0-9]+)*"
                  required
                  maxLength={64}
                />
                <span className="location-setup__help">Lowercase letters, numbers, and hyphens.</span>
              </div>
            </div>
          </fieldset>

          {submitError ? (
            <p className="location-setup__alert" role="alert">{submitError}</p>
          ) : null}
          <div className="location-setup__actions">
            <button
              className="button-link"
              type="submit"
              disabled={
                submitting ||
                (setupMode === "existing_location" && !selectedLocationId)
              }
            >
              {submitting
                ? "Saving setup…"
                : setupMode === "existing_location"
                  ? "Add farm to existing location"
                  : "Save location and farm setup"}
            </button>
            {submitting ? <span role="status">Saving to the ICP registry…</span> : null}
          </div>
        </form>
      ) : null}
    </section>
  );
}