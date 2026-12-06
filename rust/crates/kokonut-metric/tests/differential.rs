use kokonut_metric::{compute, formula_spec, MetricInput};
use serde::Deserialize;
use serde_json::Value;

#[derive(Debug, Deserialize)]
struct Fixture {
    cases: Vec<Case>,
}

#[derive(Debug, Deserialize)]
struct Case {
    name: String,
    metric_key: String,
    formula_version: u32,
    input: MetricInput,
    canonical: Value,
    input_digest: String,
    expected_scaled: Option<i64>,
    legacy_scaled: Option<i64>,
}

#[test]
fn python_reference_fixtures_match_the_rust_kernel_exactly() {
    let fixture: Fixture = serde_json::from_str(include_str!(
        "../../../../tests/fixtures/icp_metrics/cases.json"
    ))
    .expect("the Python-generated fixture is valid JSON");
    assert!(
        fixture.cases.len() >= 10,
        "the differential suite must cover both formulas and their edge cases"
    );

    for case in fixture.cases {
        let spec = formula_spec(&case.metric_key, case.formula_version)
            .unwrap_or_else(|| panic!("{} has no registered formula", case.name));
        let canonical = case
            .input
            .canonical_json(spec)
            .unwrap_or_else(|error| panic!("{} canonical input failed: {error}", case.name));
        assert_eq!(
            canonical,
            serde_json::to_string(&case.canonical).unwrap(),
            "{} canonical bytes differ from the Python generator",
            case.name
        );

        let run = compute(&case.metric_key, case.formula_version, case.input, 0)
            .unwrap_or_else(|error| panic!("{} computation failed: {error}", case.name));
        assert_eq!(
            run.value.input_digest, case.input_digest,
            "{} input digest differs from Python",
            case.name
        );
        assert_eq!(
            run.value.value, case.expected_scaled,
            "{} value differs from the canonical Python reference",
            case.name
        );
        assert_eq!(
            case.legacy_scaled, case.expected_scaled,
            "{} exposed a legacy float-rounding difference that needs a decision",
            case.name
        );
    }
}
