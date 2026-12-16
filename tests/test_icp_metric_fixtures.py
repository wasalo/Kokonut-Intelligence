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
    } <= names
    for case in cases:
        assert case["expected_scaled"] == case["legacy_scaled"], (
            f"{case['name']} has an undocumented legacy rounding difference"
        )