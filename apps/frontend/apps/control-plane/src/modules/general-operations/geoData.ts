import type {
  GeoContainment,
  GeoPolygonInput,
  GeoPolygonPage,
  GeoPolygonRecord,
  KokonutCoreActor,
} from "@kokonut/icp-client";

import { toCandidOpt, unwrap } from "./locationSetupData";

export async function listGeoPolygons(
  actor: KokonutCoreActor,
  organizationId: string,
  after: string | null = null,
  limit: number | null = 25,
): Promise<GeoPolygonPage> {
  return unwrap(
    await actor.list_geo_polygons(
      organizationId,
      toCandidOpt(after),
      toCandidOpt(limit),
    ),
  );
}

export async function createGeoPolygon(
  actor: KokonutCoreActor,
  input: GeoPolygonInput,
  idempotencyKey: string,
): Promise<GeoPolygonRecord> {
  return unwrap(await actor.create_geo_polygon(input, idempotencyKey));
}

export async function geoPolygonArea(
  actor: KokonutCoreActor,
  organizationId: string,
  polygonKey: string,
): Promise<string> {
  return unwrap(await actor.get_geo_polygon_area(organizationId, polygonKey));
}

export async function geoPolygonContains(
  actor: KokonutCoreActor,
  organizationId: string,
  polygonKey: string,
  x: bigint,
  y: bigint,
): Promise<GeoContainment> {
  return unwrap(
    await actor.geo_polygon_contains(organizationId, polygonKey, x, y),
  );
}

export async function geoPolygonCovers(
  actor: KokonutCoreActor,
  organizationId: string,
  polygonKey: string,
  x: bigint,
  y: bigint,
): Promise<GeoContainment> {
  return unwrap(
    await actor.geo_polygon_covers(organizationId, polygonKey, x, y),
  );
}