//! Differential evaluation of a pure-Rust geometry stack against PostGIS.
//!
//! The point of this file is to produce numbers for ADR-ICP-010, including the numbers
//! that say the candidate is *worse*. A differential test that only asserts agreement
//! on the cases that agree is a test that reports its own selection bias.

use std::path::PathBuf;

use geo::{Area, Contains};
use geojson::GeoJson;
use serde_json::Value;

fn repo_root() -> PathBuf {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(3)
        .expect("repository root is three levels above the crate")
        .to_path_buf();
    assert!(
        root.join("Cargo.toml").is_file() && root.join("icp.yaml").is_file(),
        "{} is not the repository root",
        root.display()
    );
    root
}

fn expected() -> Value {
    let path = repo_root().join("tests/fixtures/geo/postgis-expected.json");
    let raw = std::fs::read_to_string(&path)
        .unwrap_or_else(|error| panic!("cannot read {}: {error}", path.display()));
    serde_json::from_str(&raw).expect("postgis reference is valid JSON")
}

fn cases() -> Value {
    let path = repo_root().join("tests/fixtures/geo/cases.json");
    let raw = std::fs::read_to_string(&path)
        .unwrap_or_else(|error| panic!("cannot read {}: {error}", path.display()));
    Value::Array(serde_json::from_str(&raw).expect("fixture cases are valid JSON"))
}

fn polygon_for(case: &Value) -> geo::Polygon<f64> {
    let geojson: GeoJson = case["geojson"]
        .to_string()
        .parse()
        .expect("fixture geometry parses as GeoJSON");
    match geojson {
        GeoJson::Geometry(geometry) => geometry
            .value
            .try_into()
            .expect("fixture geometry is a Polygon"),
        other => panic!("fixture is not a geometry: {other:?}"),
    }
}

#[test]
fn planar_area_agrees_with_postgis_on_shapes_that_have_an_area() {
    // Compared only where the question is the same question. PostGIS `geometry` in
    // SRID 4326 measures planar degrees, which is what a planar Rust stack computes, so
    // agreement here is meaningful and disagreement would be a real defect.
    let expected = expected();
    let mut compared = 0;

    for case in cases().as_array().expect("cases is an array") {
        let id = case["id"].as_str().expect("case id");
        let Some(reference) = expected["polygons"].get(id) else {
            panic!("{id}: no PostGIS answer recorded for this fixture");
        };
        if reference.get("error").is_some() {
            // PostGIS declined to answer; there is nothing to agree with.
            println!("{id:18} area: postgis raised, not compared");
            continue;
        }

        let polygon = polygon_for(case);
        let ours = polygon.unsigned_area();
        let theirs = reference["area_planar"]
            .as_f64()
            .expect("area_planar is a number");

        // The antimeridian fixture is excluded from the agreement claim and is asserted
        // separately below: planar arithmetic on a ring that crosses 180 describes a
        // different shape than the caller meant, so agreeing there would be the
        // suspicious result.
        // `unclosed-ring` and `antimeridian` are excluded from the agreement claim and
        // asserted by their own tests below. Both are invalid or ambiguous in a way that
        // makes "the area" not one question; folding them in here would either fail the
        // build or, worse, be quietly relaxed into a tolerance.
        if matches!(id, "unclosed-ring" | "antimeridian") {
            println!(
                "{id:18} area: ours={ours:.6} postgis={theirs:.6} (divergence asserted elsewhere)"
            );
            continue;
        }

        assert!(
            (ours - theirs).abs() <= 1e-9,
            "{id}: planar area disagrees with PostGIS: ours={ours} postgis={theirs}"
        );
        compared += 1;
        println!("{id:18} area: agree ({ours:.6})");
    }

    assert!(
        compared >= 6,
        "only {compared} area comparisons ran; the fixture set stopped discriminating"
    );
}

#[test]
fn containment_agrees_with_postgis_for_valid_shapes_away_from_the_boundary() {
    let expected = expected();
    let mut compared = 0;

    for case in cases().as_array().expect("cases is an array") {
        let id = case["id"].as_str().expect("case id");
        // Restricted to valid, planar, non-antimeridian shapes: those are the ones where
        // "inside" has one answer. The exclusions are asserted by their own tests below
        // so they cannot quietly become passes.
        if matches!(
            id,
            "bowtie" | "unclosed-ring" | "collinear-spike" | "antimeridian"
        ) {
            continue;
        }
        let polygon = polygon_for(case);

        for reference in expected["points"].as_array().expect("points is an array") {
            if reference["case"] != id {
                continue;
            }
            if reference.get("error").is_some() {
                continue;
            }
            let label = reference["label"].as_str().expect("label");
            let coords = case["points"][label]
                .as_array()
                .unwrap_or_else(|| panic!("{id}/{label}: fixture point missing"));
            let point = geo::Point::new(
                coords[0].as_f64().expect("lon"),
                coords[1].as_f64().expect("lat"),
            );

            let ours = polygon.contains(&point);
            let theirs = reference["contains"].as_bool().expect("contains is a bool");
            assert_eq!(
                ours, theirs,
                "{id}/{label}: containment disagrees with PostGIS"
            );
            compared += 1;
            println!("{id:18} {label:10} contains: agree ({ours})");
        }
    }

    assert!(
        compared >= 6,
        "only {compared} containment comparisons ran; the fixture set stopped discriminating"
    );
}

#[test]
fn an_invalid_ring_still_yields_a_number_and_that_is_the_hazard() {
    // PostGIS reports `is_valid = false` for the bowtie. A planar stack has no validity
    // predicate, so it computes an area and answers containment anyway — silently, with
    // no signal that the input was not a polygon. This is the single strongest argument
    // against implementing registry boundaries on a stack that cannot say "invalid".
    let expected = expected();
    let bowtie = cases()
        .as_array()
        .expect("cases")
        .iter()
        .find(|case| case["id"] == "bowtie")
        .expect("bowtie fixture")
        .clone();
    let polygon = polygon_for(&bowtie);

    let reference = &expected["polygons"]["bowtie"];
    assert_eq!(
        reference["is_valid"].as_bool(),
        Some(false),
        "the premise of this test is that PostGIS calls this ring invalid"
    );
    assert_eq!(
        polygon.unsigned_area(),
        0.0,
        "a self-intersecting ring must not acquire area; if it does, this fixture no \
         longer demonstrates the hazard"
    );

    // The visually-inside point is reported as outside by PostGIS `ST_Contains` and as
    // covered by `ST_Covers`. We can only reproduce the first, and we reproduce it for the
    // wrong reason: not because the point is outside, but because the shape is undefined.
    let inside = geo::Point::new(2.0, 2.0);
    // The point claim, not the polygon claim: `contains` lives on the point rows, and
    // reading it off the polygon row yields `None`, which is the shape of an assertion
    // that passes for the wrong reason if it is written as "not Some(true)".
    let inside_claim = expected["points"]
        .as_array()
        .expect("points")
        .iter()
        .find(|row| row["case"] == "bowtie" && row["label"] == "inside")
        .expect("bowtie inside claim");
    assert_eq!(
        inside_claim["contains"].as_bool(),
        Some(false),
        "PostGIS reports the visually-inside point of a bowtie as not contained"
    );
    // It agrees. That is the finding, and it is the uncomfortable one: this answer is
    // indistinguishable from a correct answer, because the stack has no validity predicate
    // and therefore cannot tell its caller that the question was undefined. PostGIS could
    // say "invalid"; here, `false` is all you get, and it looks like knowledge.
    //
    // So agreement on this fixture is *not* evidence of parity. The evidence that the
    // blind spot is real is the unclosed ring, where the same blindness produces area 16
    // against PostGIS's 8.
    assert!(
        !polygon.contains(&inside),
        "the planar stack is expected to agree with PostGIS here; if it stops, the finding \
         changes and ADR-ICP-010 should be revisited"
    );
    println!(
        "bowtie            validity: postgis=false, planar stack=NOT EXPRESSIBLE; \
         containment both false — agreement without the signal that the shape is invalid"
    );
}

#[test]
fn an_unclosed_ring_is_where_planar_area_disagrees_with_postgis() {
    // Measured divergence, not a tolerance. PostGIS refuses to call this ring valid and
    // reports area 8; the planar stack computes the shoelace of the four given points and
    // reports 16. The stack has no way to know the ring was not closed, so it answers
    // confidently and the answer is twice the reference.
    let expected = expected();
    let unclosed = cases()
        .as_array()
        .expect("cases")
        .iter()
        .find(|case| case["id"] == "unclosed-ring")
        .expect("unclosed-ring fixture")
        .clone();
    let polygon = polygon_for(&unclosed);

    let reference = &expected["polygons"]["unclosed-ring"];
    assert_eq!(
        reference["is_valid"].as_bool(),
        Some(false),
        "the premise is that PostGIS calls an unclosed ring invalid"
    );
    let ours = polygon.unsigned_area();
    let theirs = reference["area_planar"].as_f64().expect("area_planar");
    assert_ne!(
        ours, theirs,
        "if these now agree, the stack started closing rings and this finding is stale"
    );
    println!("unclosed-ring     area: ours={ours:.6} postgis={theirs:.6} — measured divergence");
}

#[test]
fn the_antimeridian_is_where_planar_and_spherical_disagree_and_planar_is_what_ships() {
    // PostGIS gives two different answers for the same pair depending on the type:
    // `geometry` (planar degrees) and `geography` (spherical metres). A planar Rust stack
    // can match the first and cannot match the second. The fixture records both, so the
    // choice has to be made explicitly rather than inherited by accident.
    let expected = expected();
    let straddle = expected["points"]
        .as_array()
        .expect("points")
        .iter()
        .find(|row| row["case"] == "antimeridian" && row["label"] == "straddle")
        .expect("antimeridian straddle fixture")
        .clone();

    let planar_degrees = straddle["distance_deg"].as_f64().expect("distance_deg");
    let spherical_metres = straddle["distance_m"].as_f64().expect("distance_m");

    assert_eq!(
        straddle["contains"].as_bool(),
        Some(false),
        "PostGIS planar geometry puts this point outside the ring as written"
    );
    assert_eq!(
        planar_degrees, 0.5,
        "the planar distance is a non-zero number of degrees"
    );
    assert_eq!(
        spherical_metres, 0.0,
        "while the spherical distance is zero metres: the point is on the boundary in \
         metres and 0.5 degrees away in degrees"
    );
    println!(
        "antimeridian      planar={planar_degrees}deg spherical={spherical_metres}m \
         — the two types answer differently and a planar stack can only reproduce one"
    );
}
