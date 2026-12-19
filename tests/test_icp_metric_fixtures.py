"""The committed Rust differential fixtures must come from the Python reference."""

import json
import runpy
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
FIXTURE = ROOT / "tests" / "fixtures" / "icp_metrics" / "cases.json"
GENERATOR = ROOT / "scripts" / "generate_icp_metric_fixtures.py"


def test_committed_metric_fixture_matches_the_python_generator():
    namespace = runpy.run_path(str(GENERATOR))
    expected = namespace["build_fixtures"]()
    actual = json.loads(FIXTURE.read_text(encoding="utf-8"))
    assert actual == expected


def test_metric_fixture_covers_both_formulas_and_edge_cases():
    cases = json.loads(FIXTURE.read_text(encoding="utf-8"))["cases"]
    names = {case["name"] for case in cases}
    assert {
        "loss_zero_denominator",
        "loss_clamped_rows",
        "loss_half_even_down",
        "loss_half_even_up",
        "fty_zero_denominator",
        "fty_half_even_down",
        "fty_half_even_up",
        "lead_time_zero_denominator",
        "lead_time_half_even_down",
        "lead_time_half_even_up",
        "rework_zero_denominator",
        "rework_half_even_down",
        "rework_half_even_up",
        "bio_batch_yield_basic",
        "bio_batch_yield_half_even_down",
        "bio_batch_yield_half_even_up",
        "bio_input_provenance_basic",
        "bio_input_provenance_half_even_up",
        "bio_lac_input_share_basic",
        "bio_lac_input_share_repeating",
        "bio_quality_test_pass_rate_basic",
        "bio_quality_test_pass_rate_half_even_down",
        "bio_recipe_reuse_zero",
        "bio_recipe_reuse_count",
        "bio_distribution_recipient_count",
        "grant_dependency_basic",
        "grant_dependency_half_even_down",
        "grant_dependency_half_even_up",
        "reinvestment_basic",
        "reinvestment_repeating",
        "public_goods_basic",
        "public_goods_half_even_up",
        "risk_mitigation_basic",
        "risk_mitigation_half_even_down",
        "runway_basic",
        "runway_half_even_down",
        "runway_half_even_up",
        "runway_repeating",
        "forecast_mae_basic",
        "forecast_mae_half_even_down",
        "forecast_mae_half_even_up",
        "forecast_accuracy_basic",
        "forecast_accuracy_multi_sample",
        "forecast_accuracy_half_even_down",
        "forecast_accuracy_half_even_up",
        "forecast_accuracy_repeating",
        "farm_launch_cost_basic",
        "farm_launch_cost_zero",
        "cost_per_planned_farm_basic",
        "cost_per_planned_farm_half_even_down",
        "cost_per_planned_farm_half_even_up",
        "cost_per_planned_farm_repeating",
        "projected_roi_basic",
        "projected_roi_negative",
        "projected_roi_half_even_down",
        "projected_roi_half_even_up",
        "projected_roi_negative_half_even",
        "cost_per_beneficiary_basic",
        "cost_per_beneficiary_half_even_down",
        "cost_per_beneficiary_half_even_up",
        "cost_per_hectare_basic",
        "cost_per_hectare_half_even_down",
        "cost_per_hectare_half_even_up",
        "downside_runway_basic",
        "downside_runway_zero",
        "adoption_barrier_resolution_basic",
        "adoption_barrier_resolution_half_even_down",
        "adoption_barrier_resolution_half_even_up",
        "adoption_barrier_resolution_all_mitigating",
        "open_source_artifact_reuse_zero",
        "open_source_artifact_reuse_count",
        "training_improvement_basic",
        "training_improvement_negative",
        "training_improvement_min_bound",
        "training_improvement_max_bound",
        "training_improvement_half_even_down",
        "training_improvement_half_even_up",
        "training_improvement_negative_half_even",
        "training_improvement_repeating",
        "revenue_per_acre_basic",
        "revenue_per_acre_zero",
        "revenue_per_acre_half_even_down",
        "revenue_per_acre_half_even_up",
        "revenue_per_acre_repeating",
    } <= names
    for case in cases:
        assert case["expected_scaled"] == case["legacy_scaled"], (
            f"{case['name']} has an undocumented legacy rounding difference"
        )