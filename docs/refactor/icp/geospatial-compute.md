# Geospatial compute (Phase 6 PR12)

**Status:** candidate pure Rust kernel; not canister-wired; not production.
**ADR:** [ADR-ICP-010](architecture-decisions.md) remains the authoritative
measurement gate; this crate is evidence, not an architecture shortcut.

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
  wrapping, no polar/metre claim.** No location registry wiring.
- Invalid ring errors: `InvalidCoordinate`, `InvalidRing`, `TooManyHoles`.
- Tests in `rust/crates/kokonut-geo`, including `tests/fixtures/geo/cases.json`
  + `postgis-expected.json`: valid containment/covers for `simple-square`,
  `square-with-hole`, `dup-vertex`, `antimeridian`, `negative-and-zero`,
  `pole-adjacent`; invalid `bowtie`, `collinear-spike`, `unclosed-ring` rejected.

## Not claimed

- No full PostGIS parity for all geometry types, distance, validity reason
  codes, geography, spherical area, transforms, tessellation, spatial index,
  KML, shapefile, raster, CSW, GeoNode, or production.
- No linear ring vs polygon semantics beyond this candidate; no CRS/SRID
  conversion; no spatial join; no boundary precision beyond `1e-7` degrees.
- Fixture JSON coordinates used by tests are exact integer/simple decimals;
  production string parser rejects >7 fractional digits rather than round.

## Future gate before registry geometry

Canister storage + stable IDs + API + authorization + bounded query + WGS84
coordinate validation + spatial index + measured instruction/storage budgets +
fixture-backed migration + independent review. **No `Farm` geometry status
change by this PR.**
