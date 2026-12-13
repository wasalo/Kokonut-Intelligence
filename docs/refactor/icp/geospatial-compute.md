# Geospatial compute (Phase 6 PR12)

**Status:** pure Rust kernel (`#190`) + core canister polygon records (`#203`).
**Not production.** The canister integration stores standalone
organization/location-scoped polygons; it does not attach geometry to `Farm`
or change registry semantics. **ADR:** [ADR-ICP-010](architecture-decisions.md)
remains the authoritative measurement gate for broader geometry claims.

## Implemented

- `rust/crates/kokonut-geo`; deterministic integer **microdegrees**
  (`1e-7` degrees), `COORDINATE_SCALE=10_000_000`.
- `GeoPoint`, `GeoPolygon`, `GeoBounds`; outer + holes; `contains`, `covers`,
  `location`, `area_scaled`, `bounds`; `PointLocation::{Inside,Boundary,Outside}`.
- `i128` orientation/ray casting/shoelace; no float, no spherical claim,
  no distance/metre, no arbitrary GIS, no provider, no SQL, no network.
- `GeoPolygon::validate`: bounded rings + holes, closed, non-zero area,
  self-intersection + collinear-spike rejection, duplicate-vertex normalization.
- Planar `geometry` semantics only. **No `geography`, no antimeridian
  wrapping, no polar/metre claim.** The core integration stores polygons by
  organization/location; it does not wire them into the `Farm` registry
  record.
- Invalid ring errors: `InvalidCoordinate`, `InvalidRing`, `TooManyHoles`.
- Tests in `rust/crates/kokonut-geo`, including `tests/fixtures/geo/cases.json`
  + `postgis-expected.json`: valid containment/covers for `simple-square`,
  `square-with-hole`, `dup-vertex`, `antimeridian`, `negative-and-zero`,
  `pole-adjacent`; invalid `bowtie`, `collinear-spike`, `unclosed-ring` rejected.

## Core canister integration (PR #203)

- Stable ID **56** stores organization/location-scoped polygon records.
- `create_geo_polygon(input, idempotency_key)` is owner-only and
  idempotent; `get_geo_polygon` and `list_geo_polygons` are bounded reads.
- `geo_polygon_contains`, `geo_polygon_covers`, and `get_geo_polygon_area`
  expose the kernel's planar microdegree semantics through Candid.
- Authorization, cross-tenant denial, replay/conflict, paging, audit, upgrade
  persistence, and the **4096 KiB** artifact budget are covered by the core
  tests and Phase 7 budget evidence. `/ops/geospatial` adds the typed
  create/list/area/contains/covers workflow; Orca Internal Browser acceptance
  remains an aggregate Phase 7 gate.

## Not claimed

- No full PostGIS parity for all geometry types, distance, validity reason
  codes, geography, spherical area, transforms, tessellation, spatial index,
  KML, shapefile, raster, CSW, GeoNode, or production.
- No linear ring vs polygon semantics beyond this candidate; no CRS/SRID
  conversion; no spatial join; no boundary precision beyond `1e-7` degrees.
- Fixture JSON coordinates used by tests are exact integer/simple decimals;
  production string parser rejects >7 fractional digits rather than round.

## Remaining gate before registry geometry

Attaching a polygon to `Farm` or another registry aggregate still requires a
spatial index, fixture-backed migration, independent review, and an explicit
domain decision. The standalone polygon canister records do not change the
`Farm` geometry status.
