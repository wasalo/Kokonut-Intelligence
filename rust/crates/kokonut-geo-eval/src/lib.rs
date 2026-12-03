//! ADR-ICP-010 measurement, not implementation.
//!
//! The ADR is *Deferred pending crate and differential evaluation* and asks for a
//! deterministic wasm-compatible Rust geometry stack proved against reviewed PostGIS
//! fixtures for validity, containment, area and coordinate edge cases. This crate holds
//! the differential half: it reads the committed PostGIS answers in
//! `tests/fixtures/geo/postgis-expected.json` and reports, case by case, where a
//! candidate stack agrees.
//!
//! Nothing here is wired into `kokonut-core`. A measurement that ships itself is how a
//! deferred ADR becomes implemented by accident.

/// How the candidate stack is expected to differ from PostGIS in a way that is a
/// property of the *question*, not of the crate.
#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub enum ParityTarget {
    /// SRID 4326 `geometry`: planar arithmetic in degrees. This is what a planar Rust
    /// stack can in principle match.
    PlanarGeometry,
    /// `geography`: spherical arithmetic in metres. Matching this needs a spherical
    /// stack; a planar one will disagree on antimeridian and polar fixtures by design.
    Geography,
}

/// Area of a GeoJSON polygon, as the candidate stack computes it.
///
/// Exists so the wasm build has to instantiate the geometry code rather than eliding it.
/// If this compiles for `wasm32-unknown-unknown`, wasm compatibility of the stack is a
/// measured fact; if it does not, the spike stops here.
pub fn planar_area_of_geojson(payload: &str) -> Option<f64> {
    use geo::Area;

    let parsed: geojson::GeoJson = payload.parse().ok()?;
    let geojson::GeoJson::Geometry(geometry) = parsed else {
        return None;
    };
    let polygon: geo::Polygon<f64> = geometry.value.try_into().ok()?;
    Some(polygon.unsigned_area())
}

/// Exported only so the linker keeps the geometry code.
///
/// Without this the cdylib is 360 bytes: nothing references `geo`, so LTO removes all of
/// it and the artefact size measures the linker, not the stack. A size number produced
/// that way would be the most misleading measurement in this spike — it would suggest
/// geometry is free.
#[no_mangle]
pub extern "C" fn kokonut_geo_eval_area(len: u32) -> f64 {
    let payload = "x".repeat(len as usize);
    planar_area_of_geojson(&payload).unwrap_or(-1.0)
}
