//! Deterministic fixed-point geospatial primitives (ADR-ICP-010 candidate).
//!
//! Coordinates are integer **microdegrees** (`1e-7` degrees), not f64. Ring
//! math uses i128; no floats, no rounding, no spherical/GIS/provider calls,
//! no network, no arbitrary GIS. Planar `geometry` semantics only; antimeridian
//! + polar boundaries use the same planar rules as PostGIS `geometry` and do
//!   not become `geography`/metre claims. No canister wiring, no SQL, no
//!   production. Candidate/pure evidence only.

use candid::CandidType;
use serde::{Deserialize, Serialize};

pub const COORDINATE_SCALE: i64 = 10_000_000;
pub const MAX_RING_POINTS: usize = 4_096;
pub const MAX_HOLES: usize = 64;

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize, CandidType)]
pub struct GeoPoint {
    pub x: i64,
    pub y: i64,
}
impl GeoPoint {
    pub fn from_scaled(x: i64, y: i64) -> Self {
        Self { x, y }
    }
    pub fn from_degrees_str(x: &str, y: &str) -> Result<Self, GeoError> {
        Ok(Self {
            x: parse_fixed(x)?,
            y: parse_fixed(y)?,
        })
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize, CandidType)]
pub struct GeoBounds {
    pub min_x: i64,
    pub min_y: i64,
    pub max_x: i64,
    pub max_y: i64,
}
impl GeoBounds {
    pub fn contains(&self, point: GeoPoint) -> bool {
        point.x >= self.min_x
            && point.x <= self.max_x
            && point.y >= self.min_y
            && point.y <= self.max_y
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PointLocation {
    Inside,
    Boundary,
    Outside,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize, CandidType)]
pub struct GeoPolygon {
    pub outer: Vec<GeoPoint>,
    pub holes: Vec<Vec<GeoPoint>>,
}
impl GeoPolygon {
    pub fn new(outer: Vec<GeoPoint>, holes: Vec<Vec<GeoPoint>>) -> Result<Self, GeoError> {
        let polygon = Self { outer, holes };
        polygon.validate()?;
        Ok(polygon)
    }
    pub fn validate(&self) -> Result<(), GeoError> {
        if self.holes.len() > MAX_HOLES {
            return Err(GeoError::TooManyHoles);
        }
        validate_ring(&self.outer)?;
        for hole in &self.holes {
            validate_ring(hole)?;
        }
        if !ring_simple(&self.outer) {
            return Err(GeoError::InvalidRing(
                "outer ring self-intersects".to_owned(),
            ));
        }
        for hole in &self.holes {
            if !ring_simple(hole) {
                return Err(GeoError::InvalidRing("hole self-intersects".to_owned()));
            }
        }
        if self.area_scaled() == 0 {
            return Err(GeoError::InvalidRing("polygon area is zero".to_owned()));
        }
        Ok(())
    }
    pub fn bounds(&self) -> Option<GeoBounds> {
        let mut points = self.outer.iter().chain(self.holes.iter().flatten());
        let first = *points.next()?;
        let mut bounds = GeoBounds {
            min_x: first.x,
            min_y: first.y,
            max_x: first.x,
            max_y: first.y,
        };
        for point in points {
            bounds.min_x = bounds.min_x.min(point.x);
            bounds.min_y = bounds.min_y.min(point.y);
            bounds.max_x = bounds.max_x.max(point.x);
            bounds.max_y = bounds.max_y.max(point.y);
        }
        Some(bounds)
    }
    pub fn contains(&self, point: GeoPoint) -> bool {
        self.location(point) == PointLocation::Inside
    }
    pub fn covers(&self, point: GeoPoint) -> bool {
        self.location(point) != PointLocation::Outside
    }
    pub fn location(&self, point: GeoPoint) -> PointLocation {
        if let Some(bounds) = self.bounds() {
            if !bounds.contains(point) {
                return PointLocation::Outside;
            }
        }
        match ring_location(&self.outer, point) {
            PointLocation::Outside => return PointLocation::Outside,
            PointLocation::Boundary => return PointLocation::Boundary,
            PointLocation::Inside => {}
        }
        for hole in &self.holes {
            match ring_location(hole, point) {
                PointLocation::Inside => return PointLocation::Outside,
                PointLocation::Boundary => return PointLocation::Boundary,
                PointLocation::Outside => {}
            }
        }
        PointLocation::Inside
    }
    pub fn area_scaled(&self) -> u128 {
        let outer = ring_area_twice(&self.outer);
        let holes = self
            .holes
            .iter()
            .map(|ring| ring_area_twice(ring))
            .sum::<u128>();
        outer.saturating_sub(holes) / 2
    }
}

fn validate_ring(ring: &[GeoPoint]) -> Result<(), GeoError> {
    if ring.len() < 4 || ring.len() > MAX_RING_POINTS {
        return Err(GeoError::InvalidRing(
            "ring must have 4..MAX_RING_POINTS points".to_owned(),
        ));
    }
    if ring.first() != ring.last() {
        return Err(GeoError::InvalidRing("ring must be closed".to_owned()));
    }
    Ok(())
}
fn orientation(a: GeoPoint, b: GeoPoint, c: GeoPoint) -> i128 {
    (b.x as i128 - a.x as i128) * (c.y as i128 - a.y as i128)
        - (b.y as i128 - a.y as i128) * (c.x as i128 - a.x as i128)
}
fn on_segment(a: GeoPoint, b: GeoPoint, p: GeoPoint) -> bool {
    orientation(a, b, p) == 0
        && p.x >= a.x.min(b.x)
        && p.x <= a.x.max(b.x)
        && p.y >= a.y.min(b.y)
        && p.y <= a.y.max(b.y)
}
fn segments_intersect(a: GeoPoint, b: GeoPoint, c: GeoPoint, d: GeoPoint) -> bool {
    let o1 = orientation(a, b, c);
    let o2 = orientation(a, b, d);
    let o3 = orientation(c, d, a);
    let o4 = orientation(c, d, b);
    if o1 == 0 && on_segment(a, b, c) {
        return true;
    }
    if o2 == 0 && on_segment(a, b, d) {
        return true;
    }
    if o3 == 0 && on_segment(c, d, a) {
        return true;
    }
    if o4 == 0 && on_segment(c, d, b) {
        return true;
    }
    (o1 > 0) != (o2 > 0) && (o3 > 0) != (o4 > 0)
}
fn normalized_ring(ring: &[GeoPoint]) -> Vec<GeoPoint> {
    let mut normalized: Vec<GeoPoint> = Vec::with_capacity(ring.len());
    for point in ring {
        if normalized.last() != Some(point) {
            normalized.push(*point);
        }
    }
    if normalized.len() > 1 && normalized.first() != normalized.last() {
        if let Some(first) = normalized.first() {
            normalized.push(*first);
        }
    }
    normalized
}

fn ring_simple(ring: &[GeoPoint]) -> bool {
    let ring = normalized_ring(ring);
    let n = ring.len() - 1;
    for i in 0..n {
        let a = ring[i];
        let b = ring[i + 1];
        if a == b {
            continue;
        }
        for j in (i + 1)..n {
            if i == j {
                continue;
            }
            let c = ring[j];
            let d = ring[j + 1];
            if j == i + 1 {
                // Adjacent edges share `b`; overlapping backtracking is invalid
                // while an ordinary corner is not.
                if orientation(a, b, d) == 0 && on_segment(a, b, d) {
                    return false;
                }
                continue;
            }
            if i == 0 && j == n - 1 {
                // Cyclically adjacent closure edges.
                if (orientation(a, b, c) == 0 && on_segment(a, b, c))
                    || (orientation(c, d, b) == 0 && on_segment(c, d, b))
                {
                    return false;
                }
                continue;
            }
            if segments_intersect(a, b, c, d) {
                return false;
            }
        }
    }
    true
}
fn ring_location(ring: &[GeoPoint], point: GeoPoint) -> PointLocation {
    let mut inside = false;
    for edge in ring.windows(2) {
        let a = edge[0];
        let b = edge[1];
        if on_segment(a, b, point) {
            return PointLocation::Boundary;
        }
        let dy = b.y as i128 - a.y as i128;
        if (a.y > point.y) != (b.y > point.y) {
            let lhs = (point.x as i128 - a.x as i128) * dy;
            let rhs = (b.x as i128 - a.x as i128) * (point.y as i128 - a.y as i128);
            let crosses = if dy > 0 { lhs < rhs } else { lhs > rhs };
            if crosses {
                inside = !inside;
            }
        }
    }
    if inside {
        PointLocation::Inside
    } else {
        PointLocation::Outside
    }
}
fn ring_area_twice(ring: &[GeoPoint]) -> u128 {
    let mut sum = 0i128;
    for edge in ring.windows(2) {
        sum +=
            (edge[0].x as i128) * (edge[1].y as i128) - (edge[1].x as i128) * (edge[0].y as i128);
    }
    sum.unsigned_abs()
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum GeoError {
    InvalidCoordinate(String),
    InvalidRing(String),
    TooManyHoles,
}
impl GeoError {
    pub fn message(&self) -> String {
        match self {
            Self::InvalidCoordinate(m) => m.clone(),
            Self::InvalidRing(m) => m.clone(),
            Self::TooManyHoles => "too many holes".to_owned(),
        }
    }
}
fn parse_fixed(value: &str) -> Result<i64, GeoError> {
    let value = value.trim();
    if value.is_empty() {
        return Err(GeoError::InvalidCoordinate(
            "coordinate must not be empty".to_owned(),
        ));
    }
    let (negative, unsigned) = match value.as_bytes()[0] {
        b'-' => (true, &value[1..]),
        b'+' => (false, &value[1..]),
        _ => (false, value),
    };
    if unsigned.is_empty() {
        return Err(GeoError::InvalidCoordinate(
            "coordinate missing digits".to_owned(),
        ));
    }
    let mut parts = unsigned.split('.');
    let whole = parts.next().unwrap_or("");
    let fraction = parts.next();
    if parts.next().is_some() {
        return Err(GeoError::InvalidCoordinate(
            "coordinate has multiple decimal points".to_owned(),
        ));
    }
    if whole.is_empty() || !whole.bytes().all(|b| b.is_ascii_digit()) {
        return Err(GeoError::InvalidCoordinate(
            "coordinate whole part must be digits".to_owned(),
        ));
    }
    let whole: i64 = whole
        .parse()
        .map_err(|_| GeoError::InvalidCoordinate("coordinate out of range".to_owned()))?;
    if whole > i64::MAX / COORDINATE_SCALE {
        return Err(GeoError::InvalidCoordinate(
            "coordinate out of range".to_owned(),
        ));
    }
    let fraction = fraction.unwrap_or("");
    if fraction.len() > 7 || !fraction.bytes().all(|b| b.is_ascii_digit()) {
        return Err(GeoError::InvalidCoordinate(
            "coordinate fractional part must be at most 7 digits".to_owned(),
        ));
    }
    let mut fraction_value = 0i64;
    for digit in fraction.bytes() {
        fraction_value = fraction_value * 10 + (digit - b'0') as i64;
    }
    for _ in fraction.len()..7 {
        fraction_value *= 10;
    }
    let scaled = whole
        .checked_mul(COORDINATE_SCALE)
        .and_then(|v| v.checked_add(fraction_value))
        .ok_or_else(|| GeoError::InvalidCoordinate("coordinate out of range".to_owned()))?;
    Ok(if negative { -scaled } else { scaled })
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::Value;
    fn point(value: &Value) -> GeoPoint {
        GeoPoint::from_degrees_str(&value[0].to_string(), &value[1].to_string()).unwrap()
    }
    fn polygon(value: &Value) -> Result<GeoPolygon, GeoError> {
        let rings = value.as_array().unwrap();
        let mut parsed = Vec::new();
        for ring in rings {
            parsed.push(
                ring.as_array()
                    .unwrap()
                    .iter()
                    .map(point)
                    .collect::<Vec<_>>(),
            );
        }
        GeoPolygon::new(parsed[0].clone(), parsed[1..].to_vec())
    }
    #[test]
    fn fixed_coordinates_exact_and_bounds() {
        assert_eq!(
            GeoPoint::from_degrees_str("179.1234567", "-0.0000001").unwrap(),
            GeoPoint {
                x: 1_791_234_567,
                y: -1
            }
        );
        assert!(GeoPoint::from_degrees_str("1.12345678", "0").is_err());
        assert!(GeoPoint::from_degrees_str("abc", "0").is_err());
        assert_eq!(
            GeoPoint::from_degrees_str("-1.5", "0").unwrap().x,
            -15_000_000
        );
    }
    #[test]
    fn simple_square_contains_covers_edge_vertex_and_area() {
        let p = polygon(&serde_json::json!([[
            [0, 0],
            [0, 4],
            [4, 4],
            [4, 0],
            [0, 0]
        ]]))
        .unwrap();
        assert!(p.contains(GeoPoint::from_scaled(
            2 * COORDINATE_SCALE,
            2 * COORDINATE_SCALE
        )));
        assert!(p.covers(GeoPoint::from_scaled(0, 2 * COORDINATE_SCALE)));
        assert!(!p.contains(GeoPoint::from_scaled(0, 2 * COORDINATE_SCALE)));
        assert!(p.covers(GeoPoint::from_scaled(0, 0)));
        assert!(!p.contains(GeoPoint::from_scaled(
            5 * COORDINATE_SCALE,
            5 * COORDINATE_SCALE
        )));
        assert_eq!(p.area_scaled(), 16 * (COORDINATE_SCALE as u128).pow(2));
        assert_eq!(
            p.bounds(),
            Some(GeoBounds {
                min_x: 0,
                min_y: 0,
                max_x: 4 * COORDINATE_SCALE,
                max_y: 4 * COORDINATE_SCALE
            })
        );
    }
    #[test]
    fn holes_are_subtracted_and_not_contained() {
        let p = polygon(&serde_json::json!([
            [[0, 0], [0, 6], [6, 6], [6, 0], [0, 0]],
            [[2, 2], [2, 4], [4, 4], [4, 2], [2, 2]]
        ]))
        .unwrap();
        assert!(p.contains(GeoPoint::from_scaled(COORDINATE_SCALE, COORDINATE_SCALE)));
        assert!(!p.contains(GeoPoint::from_scaled(
            3 * COORDINATE_SCALE,
            3 * COORDINATE_SCALE
        )));
        assert_eq!(p.area_scaled(), 32 * (COORDINATE_SCALE as u128).pow(2));
    }
    #[test]
    fn invalid_rings_rejected_and_duplicates_allowed_and_antimeridian_planar() {
        assert!(polygon(&serde_json::json!([[
            [0, 0],
            [4, 4],
            [4, 0],
            [0, 4],
            [0, 0]
        ]]))
        .is_err());
        assert!(polygon(&serde_json::json!([[[0, 0], [0, 4], [4, 4], [4, 0]]])).is_err());
        assert!(polygon(&serde_json::json!([[
            [0, 0],
            [0, 4],
            [2, 4],
            [0, 4],
            [0, 0]
        ]]))
        .is_err());
        let dup = polygon(&serde_json::json!([[
            [0, 0],
            [0, 4],
            [0, 4],
            [4, 4],
            [4, 0],
            [0, 0]
        ]]))
        .unwrap();
        assert!(dup.contains(GeoPoint::from_scaled(
            2 * COORDINATE_SCALE,
            2 * COORDINATE_SCALE
        )));
        let anti = polygon(&serde_json::json!([[
            [179, 0],
            [179, 2],
            [-179, 2],
            [-179, 0],
            [179, 0]
        ]]))
        .unwrap();
        assert!(!anti.contains(GeoPoint::from_scaled(
            180 * COORDINATE_SCALE,
            COORDINATE_SCALE
        )));
        let neg = polygon(&serde_json::json!([[
            [-1, -1],
            [-1, 1],
            [1, 1],
            [1, -1],
            [-1, -1]
        ]]))
        .unwrap();
        assert!(neg.contains(GeoPoint::from_scaled(0, 0)));
    }
    #[test]
    fn fixture_rows_cover_valid_postgis_containment_cases() {
        let cases: Value =
            serde_json::from_str(include_str!("../../../../tests/fixtures/geo/cases.json"))
                .unwrap();
        let expected: Value = serde_json::from_str(include_str!(
            "../../../../tests/fixtures/geo/postgis-expected.json"
        ))
        .unwrap();
        for case in cases.as_array().unwrap() {
            let id = case["id"].as_str().unwrap();
            let parsed = polygon(&case["geojson"]["coordinates"]);
            if id == "bowtie" || id == "unclosed-ring" || id == "collinear-spike" {
                assert!(parsed.is_err(), "{id} must reject");
                continue;
            }
            let parsed = parsed.unwrap();
            for row in expected["points"]
                .as_array()
                .unwrap()
                .iter()
                .filter(|row| row["case"] == id)
            {
                let label = row["label"].as_str().unwrap();
                let point = point(&case["points"][label]);
                assert_eq!(
                    parsed.contains(point),
                    row["contains"].as_bool().unwrap(),
                    "{id}/{label} contains"
                );
                assert_eq!(
                    parsed.covers(point),
                    row["covers"].as_bool().unwrap(),
                    "{id}/{label} covers"
                );
            }
        }
    }
}
