import { useCallback, useEffect, useState, type FormEvent } from "react";

import type {
  GeoContainment,
  GeoPoint,
  GeoPolygonRecord,
} from "@kokonut/icp-client";

import { useIcpSessionContext } from "../auth/IcpSessionProvider";
import { listOrganizations } from "./locationSetupData";
import {
  createGeoPolygon,
  geoPolygonArea,
  geoPolygonContains,
  geoPolygonCovers,
  listGeoPolygons,
} from "./geoData";

function errorMessage(error: unknown): string {
  return error instanceof Error ? error.message : "The request could not be completed.";
}

function parseRing(value: string): GeoPoint[] {
  const points = value
    .split(";")
    .map((entry) => entry.trim())
    .filter(Boolean)
    .map((entry) => {
      const parts = entry.split(",").map((part) => part.trim());
      if (parts.length !== 2 || parts[0] === "" || parts[1] === "") {
        throw new Error("Each point must be an x,y pair of signed integers.");
      }
      return { x: BigInt(parts[0]), y: BigInt(parts[1]) };
    });
  if (points.length === 0) {
    throw new Error("A polygon ring needs at least one x,y point.");
  }
  return points;
}

function parseHoles(value: string): GeoPoint[][] {
  return value
    .split("|")
    .map((ring) => ring.trim())
    .filter(Boolean)
    .map(parseRing);
}

export function GeoPage() {
  const { actor, state } = useIcpSessionContext();
  const signedIn = state.status === "signed-in";
  const [organizations, setOrganizations] = useState<{ id: string; name: string }[]>([]);
  const [organizationId, setOrganizationId] = useState("");
  const [polygons, setPolygons] = useState<GeoPolygonRecord[]>([]);
  const [after, setAfter] = useState<string | null>(null);
  const [nextAfter, setNextAfter] = useState<string | null>(null);
  const [scanned, setScanned] = useState(0);
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState("");

  const [polygonKey, setPolygonKey] = useState("");
  const [outer, setOuter] = useState("");
  const [holes, setHoles] = useState("");
  const [pending, setPending] = useState("");

  const [queryPolygon, setQueryPolygon] = useState("");
  const [queryX, setQueryX] = useState("0");
  const [queryY, setQueryY] = useState("0");
  const [containment, setContainment] = useState<GeoContainment | null>(null);
  const [area, setArea] = useState("");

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

  const refresh = useCallback(async () => {
    if (!actor || !organizationId) {
      setPolygons([]);
      return;
    }
    setLoading(true);
    setError("");
    try {
      const page = await listGeoPolygons(actor, organizationId, after, 25);
      setPolygons(page.entries);
      setNextAfter(page.next_after_polygon_key?.[0] ?? null);
      setScanned(page.scanned);
      setQueryPolygon((selected) =>
        page.entries.some((record) => record.polygon_key === selected)
          ? selected
          : page.entries[0]?.polygon_key ?? "",
      );
    } catch (cause) {
      setError(errorMessage(cause));
    } finally {
      setLoading(false);
    }
  }, [actor, organizationId, after]);

  useEffect(() => {
    setAfter(null);
  }, [organizationId]);

  useEffect(() => {
    void refresh();
  }, [refresh]);

  async function handleCreate(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    if (!actor || !organizationId) return;
    setPending("polygon");
    setError("");
    try {
      await createGeoPolygon(
        actor,
        {
          organization_id: organizationId,
          polygon_key: polygonKey.trim(),
          polygon: {
            outer: parseRing(outer),
            holes: parseHoles(holes),
          },
        },
        `geo-polygon-${crypto.randomUUID()}`,
      );
      setPolygonKey("");
      setOuter("");
      setHoles("");
      setAfter(null);
      await refresh();
    } catch (cause) {
      setError(errorMessage(cause));
    } finally {
      setPending("");
    }
  }

  async function handleQuery(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    if (!actor || !organizationId || !queryPolygon) return;
    setPending("query");
    setError("");
    try {
      const x = BigInt(queryX || "0");
      const y = BigInt(queryY || "0");
      const [areaResult, contains, covers] = await Promise.all([
        geoPolygonArea(actor, organizationId, queryPolygon),
        geoPolygonContains(actor, organizationId, queryPolygon, x, y),
        geoPolygonCovers(actor, organizationId, queryPolygon, x, y),
      ]);
      setArea(areaResult);
      setContainment({ ...contains, covers: covers.covers });
    } catch (cause) {
      setError(errorMessage(cause));
    } finally {
      setPending("");
    }
  }

  if (!signedIn) {
    return (
      <section>
        <p className="eyebrow">Geospatial</p>
        <h2>Sign in to view geospatial records</h2>
        <p className="lead">This workspace uses the same Internet Identity session as the control plane.</p>
      </section>
    );
  }

  return (
    <section aria-labelledby="geo-heading">
      <p className="eyebrow">Geospatial</p>
      <h2 id="geo-heading">Planar polygon records</h2>
      <p className="lead">
        Create organization-scoped polygons and run deterministic
        point-in-polygon checks. Coordinates are signed integer microdegrees
        (1e-7 degrees), not decimal degrees. Semantics are planar only; no
        distance, spherical, CRS, or spatial-index claim is made.
      </p>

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

      {error && <p role="alert">{error}</p>}
      {loading && <p role="status">Loading polygons…</p>}

      <h3>Create a polygon</h3>
      <form onSubmit={(event) => void handleCreate(event)}>
        <label>
          Polygon key
          <input value={polygonKey} onChange={(event) => setPolygonKey(event.target.value)} required />
        </label>
        <label>
          Outer ring (x,y pairs separated by semicolons)
          <textarea value={outer} onChange={(event) => setOuter(event.target.value)} required />
        </label>
        <label>
          Holes (rings separated by |, optional)
          <textarea value={holes} onChange={(event) => setHoles(event.target.value)} />
        </label>
        <button type="submit" disabled={pending !== ""}>
          {pending === "polygon" ? "Creating…" : "Create polygon"}
        </button>
      </form>

      <h3>Polygons</h3>
      <p>
        Scanned {scanned} polygon{scanned === 1 ? "" : "s"} on this page.
      </p>
      {polygons.length === 0 ? (
        <p>No polygons for this organization.</p>
      ) : (
        <ul>
          {polygons.map((record) => (
            <li key={record.polygon_key}>
              <strong>{record.polygon_key}</strong> · area {record.area_scaled} · {record.polygon.outer.length} outer points · {record.polygon.holes.length} holes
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

      <h3>Point check</h3>
      <form onSubmit={(event) => void handleQuery(event)}>
        <label>
          Polygon
          <select value={queryPolygon} onChange={(event) => setQueryPolygon(event.target.value)}>
            {polygons.map((record) => (
              <option key={record.polygon_key} value={record.polygon_key}>
                {record.polygon_key}
              </option>
            ))}
          </select>
        </label>
        <label>
          X (microdegrees)
          <input value={queryX} onChange={(event) => setQueryX(event.target.value)} />
        </label>
        <label>
          Y (microdegrees)
          <input value={queryY} onChange={(event) => setQueryY(event.target.value)} />
        </label>
        <button type="submit" disabled={pending !== "" || !queryPolygon}>
          {pending === "query" ? "Checking…" : "Check point and area"}
        </button>
      </form>
      {containment && (
        <p>
          Polygon <strong>{containment.polygon_key}</strong> · contains {String(containment.contains)} · covers {String(containment.covers)} · area {area}
        </p>
      )}
    </section>
  );
}