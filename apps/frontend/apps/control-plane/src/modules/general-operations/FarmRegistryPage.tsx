import { useEffect, useRef, useState, type FormEvent } from "react";

import type { Farm, Location, Organization } from "@kokonut/icp-client";

import { useIcpSessionContext } from "../auth/IcpSessionProvider";
import {
  CoreErrorFailure,
  idempotencyKeyFor,
  type FarmSetupFields,
  type IdempotencyAttempt,
  type LocationSetupFields,
} from "./locationSetupData";
import {
  countFarmsByLocation,
  createFarmAtLocation,
  createLocation,
  listFarms,
  listLocations,
  listOrganizations,
} from "./farmRegistryData";

function errorMessage(error: unknown): string {
  if (error instanceof CoreErrorFailure) {
    return error.message;
  }
  return error instanceof Error ? error.message : "The request could not be completed.";
}

function slugify(value: string): string {
  return value
    .toLowerCase()
    .trim()
    .replace(/[^a-z0-9]+/g, "-")
    .replace(/^-|-$/g, "")
    .slice(0, 64);
}

function locationLabel(location: Location, farmCount: number | undefined): string {
  const context = [location.region, location.country].filter(Boolean).join(", ");
  const count = farmCount === undefined ? "" : ` · ${farmCount} farm${farmCount === 1 ? "" : "s"}`;
  return `${location.name}${context ? ` · ${context}` : ""}${count}`;
}

export function FarmRegistryPage() {
  const { state: sessionState, actor, restoring, configured } = useIcpSessionContext();
  const signedIn = sessionState.status === "signed-in";
  const [organizations, setOrganizations] = useState<Organization[]>([]);
  const [organizationsLoading, setOrganizationsLoading] = useState(false);
  const [organizationsError, setOrganizationsError] = useState("");
  const [selectedOrganizationId, setSelectedOrganizationId] = useState("");
  const [locations, setLocations] = useState<Location[]>([]);
  const [locationsLoading, setLocationsLoading] = useState(false);
  const [locationsError, setLocationsError] = useState("");
  const [selectedLocationId, setSelectedLocationId] = useState("");
  const [farms, setFarms] = useState<Farm[]>([]);
  const [locationName, setLocationName] = useState("");
  const [locationSlug, setLocationSlug] = useState("");
  const [locationSlugEdited, setLocationSlugEdited] = useState(false);
  const [country, setCountry] = useState("");
  const [region, setRegion] = useState("");
  const [subRegion, setSubRegion] = useState("");
  const [timezone, setTimezone] = useState("");
  const [latitude, setLatitude] = useState("");
  const [longitude, setLongitude] = useState("");
  const [creatingLocation, setCreatingLocation] = useState(false);
  const [createLocationError, setCreateLocationError] = useState("");
  const [farmName, setFarmName] = useState("");
  const [farmSlug, setFarmSlug] = useState("");
  const [farmSlugEdited, setFarmSlugEdited] = useState(false);
  const [creatingFarm, setCreatingFarm] = useState(false);
  const [createFarmError, setCreateFarmError] = useState("");
  const locationAttempt = useRef<IdempotencyAttempt | null>(null);
  const farmAttempt = useRef<IdempotencyAttempt | null>(null);

  const selectedOrganization =
    organizations.find((organization) => organization.id === selectedOrganizationId) ?? null;
  const selectedLocation = locations.find((location) => location.id === selectedLocationId) ?? null;
  const locationFarms = farms.filter((farm) => farm.location_id === selectedLocationId);
  const farmCounts = countFarmsByLocation(farms);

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
      setSelectedLocationId("");
      setLocationsError("");
      setLocationsLoading(false);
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
        setFarms(loadedFarms);
        setSelectedLocationId(loadedLocations[0]?.id ?? "");
      })
      .catch((error: unknown) => {
        if (!active) return;
        setLocations([]);
        setFarms([]);
        setLocationsError(errorMessage(error));
      })
      .finally(() => {
        if (active) setLocationsLoading(false);
      });
    return () => {
      active = false;
    };
  }, [actor, signedIn, selectedOrganizationId]);

  async function handleCreateLocation(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    if (!actor || !selectedOrganization) return;
    setCreatingLocation(true);
    setCreateLocationError("");
    try {
      const fields: LocationSetupFields = {
        name: locationName,
        slug: locationSlug,
        country,
        region,
        subRegion,
        timezone,
        latitude: Number(latitude),
        longitude: Number(longitude),
      };
      const payload = { organizationId: selectedOrganization.id, location: fields };
      const current = idempotencyKeyFor(locationAttempt.current, payload);
      locationAttempt.current = current;
      const created = await createLocation(actor, selectedOrganization.id, fields, current.key);
      locationAttempt.current = null;
      setLocationName("");
      setLocationSlug("");
      setLocationSlugEdited(false);
      const [nextLocations, nextFarms] = await Promise.all([
        listLocations(actor, selectedOrganization.id),
        listFarms(actor, selectedOrganization.id),
      ]);
      setLocations(nextLocations);
      setFarms(nextFarms);
      setSelectedLocationId(created.id);
    } catch (error) {
      setCreateLocationError(errorMessage(error));
    } finally {
      setCreatingLocation(false);
    }
  }

  async function handleCreateFarm(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    if (!actor || !selectedOrganization || !selectedLocation) return;
    setCreatingFarm(true);
    setCreateFarmError("");
    try {
      const fields: FarmSetupFields = { name: farmName, slug: farmSlug };
      const payload = {
        organizationId: selectedOrganization.id,
        locationId: selectedLocation.id,
        farm: fields,
      };
      const current = idempotencyKeyFor(farmAttempt.current, payload);
      farmAttempt.current = current;
      const created = await createFarmAtLocation(
        actor,
        selectedOrganization.id,
        selectedLocation.id,
        fields,
        current.key,
      );
      farmAttempt.current = null;
      setFarmName("");
      setFarmSlug("");
      setFarmSlugEdited(false);
      setFarms((existingFarms) => [...existingFarms, created]);
    } catch (error) {
      setCreateFarmError(errorMessage(error));
    } finally {
      setCreatingFarm(false);
    }
  }

  if (!configured) {
    return (
      <section aria-labelledby="farm-registry-heading">
        <p className="eyebrow">Administration</p>
        <h2 id="farm-registry-heading">Farm registry</h2>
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
        <h2>Farm registry</h2>
        <p role="status">Checking your ICP session…</p>
      </section>
    );
  }

  if (sessionState.status === "signed-out" || sessionState.status === "signing-in") {
    return (
      <section aria-labelledby="farm-registry-heading">
        <p className="eyebrow">Administration</p>
        <h2 id="farm-registry-heading">Farm registry</h2>
        <p className="lead">Sign in with Internet Identity to manage the farm registry.</p>
        <a className="button-link" href="/session">Sign in to continue</a>
      </section>
    );
  }

  if (sessionState.status === "error") {
    return (
      <section aria-labelledby="farm-registry-heading">
        <p className="eyebrow">Administration</p>
        <h2 id="farm-registry-heading">Farm registry</h2>
        <p className="location-setup__alert" role="alert">{sessionState.message}</p>
        <a className="button-link" href="/session">Review the ICP session</a>
      </section>
    );
  }

  return (
    <section aria-labelledby="farm-registry-heading">
      <p className="eyebrow">Administration · Farm registry</p>
      <h2 id="farm-registry-heading">Farm registry</h2>
      <p className="lead">
        Review locations and farms, create a location, and add farms to an existing
        location. Every record is scoped to the organization you choose.
      </p>

      {organizationsError ? (
        <p className="location-setup__alert" role="alert">{organizationsError}</p>
      ) : null}
      {organizationsLoading ? <p role="status">Loading your organizations…</p> : null}

      <div className="location-setup__field location-setup__field-wide">
        <label htmlFor="registry-organization">Organization</label>
        <select
          id="registry-organization"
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

      <div className="workflow-grid">
        <article className="workflow-card">
          <div>
            <p className="eyebrow">Locations</p>
            <h3>Registry locations</h3>
          </div>
          {locationsError ? (
            <p className="location-setup__alert" role="alert">{locationsError}</p>
          ) : null}
          {locationsLoading ? <p role="status">Loading locations…</p> : null}
          {!locationsLoading && locations.length === 0 ? (
            <p className="location-setup__help">No locations yet. Create the first one below.</p>
          ) : null}
          <ul>
            {locations.map((location) => (
              <li key={location.id}>
                  <button
                    type="button"
                    className="location-setup__secondary-action"
                    aria-pressed={location.id === selectedLocationId}
                    onClick={() => setSelectedLocationId(location.id)}
                  >
                    {locationLabel(location, farmCounts.get(location.id))}
                  </button>
              </li>
            ))}
          </ul>
        </article>

        <article className="workflow-card">
          <div>
            <p className="eyebrow">Selected location</p>
            <h3>{selectedLocation?.name ?? "Choose a location"}</h3>
          </div>
          {selectedLocation ? (
            <dl className="location-setup__result">
              <div><dt>Location ID</dt><dd>{selectedLocation.id}</dd></div>
              <div><dt>Region</dt><dd>{selectedLocation.region}, {selectedLocation.country}</dd></div>
              <div><dt>Point</dt><dd>{selectedLocation.latitude}, {selectedLocation.longitude}</dd></div>
              <div><dt>Farms</dt><dd>{locationFarms.length}</dd></div>
            </dl>
          ) : (
            <p className="location-setup__help">Select a location to see its farms.</p>
          )}
        </article>
      </div>

      {selectedLocation ? (
        <section aria-labelledby="registry-farms-heading">
          <h3 id="registry-farms-heading">Farms at this location</h3>
          {locationFarms.length === 0 ? (
            <p className="location-setup__help">No farms at this location yet.</p>
          ) : (
            <ul>
              {locationFarms.map((farm) => (
                <li key={farm.id}>
                  {farm.name} · {farm.slug} · {farm.id}
                </li>
              ))}
            </ul>
          )}
          <form className="location-setup__form" onSubmit={(event) => void handleCreateFarm(event)}>
            <div className="location-setup__grid">
              <div className="location-setup__field">
                <label htmlFor="registry-farm-name">Farm name</label>
                <input
                  id="registry-farm-name"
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
                <label htmlFor="registry-farm-slug">Farm slug</label>
                <input
                  id="registry-farm-slug"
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
            {createFarmError ? (
              <p className="location-setup__alert" role="alert">{createFarmError}</p>
            ) : null}
            <div className="location-setup__actions">
              <button className="button-link" type="submit" disabled={creatingFarm}>
                {creatingFarm ? "Adding farm…" : "Add farm to this location"}
              </button>
            </div>
          </form>
        </section>
      ) : null}

      <section aria-labelledby="registry-create-location-heading">
        <h3 id="registry-create-location-heading">Create a location</h3>
        <form className="location-setup__form" onSubmit={(event) => void handleCreateLocation(event)}>
          <div className="location-setup__grid">
            <div className="location-setup__field">
              <label htmlFor="registry-location-name">Location name</label>
              <input
                id="registry-location-name"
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
              <label htmlFor="registry-location-slug">Location slug</label>
              <input
                id="registry-location-slug"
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
              <label htmlFor="registry-country">Country</label>
              <input
                id="registry-country"
                value={country}
                onChange={(event) => setCountry(event.target.value)}
                required
                maxLength={64}
              />
            </div>
            <div className="location-setup__field">
              <label htmlFor="registry-region">Region or province</label>
              <input
                id="registry-region"
                value={region}
                onChange={(event) => setRegion(event.target.value)}
                required
                maxLength={96}
              />
            </div>
            <div className="location-setup__field">
              <label htmlFor="registry-sub-region">Municipality or sub-region</label>
              <input
                id="registry-sub-region"
                value={subRegion}
                onChange={(event) => setSubRegion(event.target.value)}
                maxLength={96}
              />
            </div>
            <div className="location-setup__field">
              <label htmlFor="registry-timezone">IANA time zone</label>
              <input
                id="registry-timezone"
                value={timezone}
                onChange={(event) => setTimezone(event.target.value)}
                placeholder="America/Santo_Domingo"
                required
                maxLength={64}
              />
            </div>
            <div className="location-setup__field">
              <label htmlFor="registry-latitude">Latitude</label>
              <input
                id="registry-latitude"
                type="number"
                min="-90"
                max="90"
                step="any"
                value={latitude}
                onChange={(event) => setLatitude(event.target.value)}
                required
              />
            </div>
            <div className="location-setup__field">
              <label htmlFor="registry-longitude">Longitude</label>
              <input
                id="registry-longitude"
                type="number"
                min="-180"
                max="180"
                step="any"
                value={longitude}
                onChange={(event) => setLongitude(event.target.value)}
                required
              />
            </div>
          </div>
          {createLocationError ? (
            <p className="location-setup__alert" role="alert">{createLocationError}</p>
          ) : null}
          <div className="location-setup__actions">
            <button className="button-link" type="submit" disabled={creatingLocation}>
              {creatingLocation ? "Creating location…" : "Create location"}
            </button>
          </div>
        </form>
      </section>
    </section>
  );
}