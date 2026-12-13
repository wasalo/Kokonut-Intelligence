import { readFileSync } from "node:fs";
import { join } from "node:path";

import { describe, expect, it } from "vitest";

import type {
  GeoContainment,
  GeoPolygonInput,
  GeoPolygonPage,
  GeoPolygonRecord,
  KokonutCoreActor,
} from "@kokonut/icp-client";

import {
  createGeoPolygon,
  geoPolygonArea,
  geoPolygonContains,
  geoPolygonCovers,
  listGeoPolygons,
} from "./geoData";

function actorWith(overrides: Record<string, unknown>): KokonutCoreActor {
  return overrides as unknown as KokonutCoreActor;
}

describe("geospatial data", () => {
  it("lists and creates polygon records", async () => {
    const record = { polygon_key: "polygon-1" } as GeoPolygonRecord;
    const page: GeoPolygonPage = {
      entries: [record],
      next_after_polygon_key: [],
      scanned: 1,
    };
    let captured: { input: GeoPolygonInput; key: string } | null = null;
    const actor = actorWith({
      list_geo_polygons: async () => ({ Ok: page }),
      create_geo_polygon: async (input: GeoPolygonInput, key: string) => {
        captured = { input, key };
        return { Ok: record };
      },
    });
    const input: GeoPolygonInput = {
      organization_id: "org-1",
      polygon_key: "polygon-1",
      polygon: { outer: [], holes: [] },
    };

    await expect(listGeoPolygons(actor, "org-1", null, 25)).resolves.toBe(page);
    await expect(createGeoPolygon(actor, input, "geo-polygon-1")).resolves.toBe(record);
    expect(captured).toEqual({ input, key: "geo-polygon-1" });
  });

  it("delegates area and point-in-polygon checks", async () => {
    const containment: GeoContainment = {
      polygon_key: "polygon-1",
      x: 1n,
      y: 2n,
      contains: true,
      covers: true,
    };
    const calls: string[] = [];
    const actor = actorWith({
      get_geo_polygon_area: async () => {
        calls.push("area");
        return { Ok: "100" };
      },
      geo_polygon_contains: async () => {
        calls.push("contains");
        return { Ok: containment };
      },
      geo_polygon_covers: async () => {
        calls.push("covers");
        return { Ok: containment };
      },
    });

    await expect(geoPolygonArea(actor, "org-1", "polygon-1")).resolves.toBe("100");
    await expect(geoPolygonContains(actor, "org-1", "polygon-1", 1n, 2n)).resolves.toBe(containment);
    await expect(geoPolygonCovers(actor, "org-1", "polygon-1", 1n, 2n)).resolves.toBe(containment);
    expect(calls).toEqual(["area", "contains", "covers"]);
  });

  it("registers /ops/geospatial in General Operations", () => {
    const moduleSource = readFileSync(
      join(
        process.cwd(),
        "apps/control-plane/src/modules/general-operations/GeneralOperationsModule.tsx",
      ),
      "utf8",
    );
    expect(moduleSource).toContain('to: "/ops/geospatial"');
    expect(moduleSource).toContain('path="geospatial"');
  });
});