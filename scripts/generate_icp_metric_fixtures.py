#!/usr/bin/env python3
"""Generate the Python-reference fixtures for the ICP metric kernel.

The expected values come from the existing Python calculators, not from the
Rust implementation. Each case also carries the canonical input and digest so
the Rust differential test can prove it is reading the same bytes.

The canonical form uses sorted compact JSON and decimal strings for integer
quantities. That keeps the digest independent of JSON number precision and
lets the Rust kernel reproduce the exact bytes without a CBOR dependency in
the fixture generator.
"""

from __future__ import annotations

import argparse
import hashlib
import json
import pathlib
import sys
from decimal import Decimal, ROUND_HALF_EVEN
from fractions import Fraction
from typing import Any

ROOT = pathlib.Path(__file__).resolve().parents[1]
if str(ROOT) not in sys.path:
    sys.path.insert(0, str(ROOT))

from services.metrics.calculators.first_time_through_yield import (  # noqa: E402
    compute_first_time_through_yield,
)
from services.metrics.calculators.governed_lead_time import (  # noqa: E402
    compute_governed_lead_time,
)
from services.metrics.calculators.loss_rate_pct import (  # noqa: E402
    compute_loss_rate_pct,
)
from services.metrics.calculators.rework_rate import (  # noqa: E402
    compute_rework_rate,
)

DEFAULT_OUT = ROOT / "tests" / "fixtures" / "icp_metrics" / "cases.json"
SCALE_FACTOR = Decimal(10_000)


class FakeCursor:
    def __init__(self, row: dict[str, Any]):
        self.row = row

    def execute(self, *_args, **_kwargs) -> None:
        return None

    def fetchone(self) -> dict[str, Any]:
        return self.row

    def close(self) -> None:
        return None


class FakeConnection:
    def __init__(self, row: dict[str, Any]):
        self.row = row

    def cursor(self, *_args, **_kwargs) -> FakeCursor:
        return FakeCursor(self.row)


def canonical_text(value: dict[str, Any]) -> str:
    return json.dumps(value, sort_keys=True, separators=(",", ":"), ensure_ascii=False)


def input_digest(canonical: dict[str, Any]) -> str:
    return hashlib.sha256(canonical_text(canonical).encode("utf-8")).hexdigest()


def scaled_ratio(numerator: int, denominator: int) -> int:
    value = (Decimal(numerator) * SCALE_FACTOR / Decimal(denominator)).quantize(
        Decimal("1"), rounding=ROUND_HALF_EVEN
    )
    return int(value)


def scaled_mae(total_scaled: int, sample_count: int) -> int:
    value = (Decimal(total_scaled) / Decimal(sample_count)).quantize(
        Decimal("1"), rounding=ROUND_HALF_EVEN
    )
    return int(value)


def scaled_accuracy_pct(total_scaled: int, sample_count: int) -> int:
    value = (
        Decimal(100)
        - Decimal(total_scaled) / (Decimal(sample_count) * SCALE_FACTOR)
    ) * Decimal(100)
    return int(value.quantize(Decimal("1"), rounding=ROUND_HALF_EVEN))


def scaled_cost_per_unit(total_launch_cost_cents: int, count: int) -> int:
    value = Decimal(total_launch_cost_cents) / Decimal(count)
    return int(value.quantize(Decimal("1"), rounding=ROUND_HALF_EVEN))


def scaled_usd_per_hectare(total_launch_cost_cents: int, planned_hectares_scaled: int) -> int:
    value = Decimal(total_launch_cost_cents) * SCALE_FACTOR / Decimal(planned_hectares_scaled)
    return int(value.quantize(Decimal("1"), rounding=ROUND_HALF_EVEN))


def scaled_projected_roi_pct(noi_cents: int, total_launch_cost_cents: int) -> int:
    value = (
        Decimal(noi_cents) * Decimal(1_000_000) / Decimal(total_launch_cost_cents)
    )
    return int(value.quantize(Decimal("1"), rounding=ROUND_HALF_EVEN))


def scaled_training_improvement_pct(
    pre_score_total_hundredths: int, post_score_total_hundredths: int
) -> int:
    difference = post_score_total_hundredths - pre_score_total_hundredths
    value = (
        Decimal(difference) * SCALE_FACTOR / Decimal(pre_score_total_hundredths)
    )
    return int(value.quantize(Decimal("1"), rounding=ROUND_HALF_EVEN))


def scaled_revenue_per_acre(
    total_revenue_cents: int, total_area_hectares_scaled: int
) -> int:
    value = (
        Decimal(total_revenue_cents)
        * Decimal(1_000_000_000)
        / (Decimal(total_area_hectares_scaled) * Decimal(247_105))
    )
    return int(value.quantize(Decimal("1"), rounding=ROUND_HALF_EVEN))


def scaled_savings_pct(baseline_cost_cents: int, observed_cost_cents: int) -> int:
    value = (
        Decimal(baseline_cost_cents - observed_cost_cents)
        * SCALE_FACTOR
        / Decimal(baseline_cost_cents)
    )
    return int(value.quantize(Decimal("1"), rounding=ROUND_HALF_EVEN))


def scaled_governance_days(decision_count: int, total_elapsed_seconds: int) -> int:
    value = (
        Decimal(total_elapsed_seconds)
        * SCALE_FACTOR
        / (Decimal(decision_count) * Decimal(86_400))
    )
    return int(value.quantize(Decimal("1"), rounding=ROUND_HALF_EVEN))


def scaled_objective_completion(total_hundredths: int, objective_count: int) -> int:
    value = Decimal(total_hundredths) / Decimal(objective_count)
    return int(value.quantize(Decimal("1"), rounding=ROUND_HALF_EVEN))


def scaled_emergency_days(total_response_days: int, resolved_incident_count: int) -> int:
    value = (
        Decimal(total_response_days)
        * SCALE_FACTOR
        / Decimal(resolved_incident_count)
    )
    return int(value.quantize(Decimal("1"), rounding=ROUND_HALF_EVEN))


def scaled_lead_time(total_elapsed_seconds: int, published_count: int) -> int:
    value = (
        Decimal(total_elapsed_seconds)
        * SCALE_FACTOR
        / (Decimal(86_400) * Decimal(published_count))
    ).quantize(Decimal("1"), rounding=ROUND_HALF_EVEN)
    return int(value)


def legacy_scaled(value: float | None, scale: int = 2) -> int | None:
    if value is None:
        return None
    factor = Decimal(10) ** scale
    return int(
        (Decimal(str(value)) * factor).quantize(
            Decimal("1"), rounding=ROUND_HALF_EVEN
        )
    )


def source_records(kind: str, ids: list[str]) -> list[dict[str, str]]:
    return [{"kind": kind, "id": record_id} for record_id in ids]


def loss_case(
    name: str,
    rows: list[tuple[int, int]],
    harvest_ids: list[str],
) -> dict[str, Any]:
    gross = sum(quantity for quantity, _loss in rows)
    net = sum(max(quantity - loss, 0) for quantity, loss in rows)
    records = source_records("harvest_event", harvest_ids)
    legacy = compute_loss_rate_pct(
        FakeConnection(
            {
                "gross_harvest": gross,
                "net_harvest": net,
                "harvest_count": len(rows),
                "harvest_ids": harvest_ids,
            }
        ),
        "location-1",
    )["value"]
    canonical = {
        "formula": "loss_rate_pct",
        "formula_version": 1,
        "metric_key": "loss_rate_pct",
        "scale": 2,
        "unit": "percent",
        "input": {
            "gross_harvest": str(gross),
            "net_harvest": str(net),
        },
        "source_records": records,
    }
    return {
        "name": name,
        "metric_key": "loss_rate_pct",
        "formula_version": 1,
        "input": {
            "payload": {
                "LossRate": {
                    "gross_harvest": gross,
                    "net_harvest": net,
                }
            },
            "source_records": records,
        },
        "canonical": canonical,
        "input_digest": input_digest(canonical),
        "expected_scaled": 0 if gross == 0 else scaled_ratio(gross - net, gross),
        "legacy_scaled": legacy_scaled(legacy),
    }


def first_time_through_case(
    name: str,
    published: int,
    published_without_rejection: int,
    entity_ids: list[str],
) -> dict[str, Any]:
    records = source_records("lifecycle_entity", entity_ids)
    legacy = compute_first_time_through_yield(
        FakeConnection(
            {
                "total": published,
                "fty": published_without_rejection,
            }
        ),
        "location-1",
    )["value"]
    canonical = {
        "formula": "first_time_through_yield_pct",
        "formula_version": 1,
        "metric_key": "first_time_through_yield_pct",
        "scale": 2,
        "unit": "percent",
        "input": {
            "published": str(published),
            "published_without_rejection": str(published_without_rejection),
        },
        "source_records": records,
    }
    return {
        "name": name,
        "metric_key": "first_time_through_yield_pct",
        "formula_version": 1,
        "input": {
            "payload": {
                "FirstTimeThroughYield": {
                    "published": published,
                    "published_without_rejection": published_without_rejection,
                }
            },
            "source_records": records,
        },
        "canonical": canonical,
        "input_digest": input_digest(canonical),
        "expected_scaled": (
            None
            if published == 0
            else scaled_ratio(published_without_rejection, published)
        ),
        "legacy_scaled": legacy_scaled(legacy),
    }



def governed_lead_time_case(
    name: str,
    published_count: int,
    total_elapsed_seconds: int,
    entity_ids: list[str],
) -> dict[str, Any]:
    records = source_records("lifecycle_entity", entity_ids)
    avg_days = (
        None
        if published_count == 0
        else total_elapsed_seconds / 86_400.0 / published_count
    )
    legacy = compute_governed_lead_time(
        FakeConnection(
            {
                "avg_lead_days": avg_days,
                "n": published_count,
            }
        ),
        "location-1",
    )["value"]
    canonical = {
        "formula": "governed_lead_time_days",
        "formula_version": 1,
        "metric_key": "governed_lead_time_days",
        "scale": 4,
        "unit": "days",
        "input": {
            "published_count": str(published_count),
            "total_elapsed_seconds": str(total_elapsed_seconds),
        },
        "source_records": records,
    }
    return {
        "name": name,
        "metric_key": "governed_lead_time_days",
        "formula_version": 1,
        "scale": 4,
        "input": {
            "payload": {
                "GovernedLeadTime": {
                    "published_count": published_count,
                    "total_elapsed_seconds": total_elapsed_seconds,
                }
            },
            "source_records": records,
        },
        "canonical": canonical,
        "input_digest": input_digest(canonical),
        "expected_scaled": (
            None
            if published_count == 0
            else scaled_lead_time(total_elapsed_seconds, published_count)
        ),
        "legacy_scaled": legacy_scaled(legacy, scale=4),
    }


def rework_rate_case(
    name: str,
    published: int,
    published_with_rejection: int,
    entity_ids: list[str],
) -> dict[str, Any]:
    records = source_records("lifecycle_entity", entity_ids)
    legacy = compute_rework_rate(
        FakeConnection(
            {
                "total": published,
                "reworked": published_with_rejection,
                "source_ids": [],
                "reworked_source_ids": [],
            }
        ),
        "location-1",
    )["value"]
    canonical = {
        "formula": "rework_rate_pct",
        "formula_version": 1,
        "metric_key": "rework_rate_pct",
        "scale": 2,
        "unit": "percent",
        "input": {
            "published": str(published),
            "published_with_rejection": str(published_with_rejection),
        },
        "source_records": records,
    }
    return {
        "name": name,
        "metric_key": "rework_rate_pct",
        "formula_version": 1,
        "scale": 2,
        "input": {
            "payload": {
                "ReworkRate": {
                    "published": published,
                    "published_with_rejection": published_with_rejection,
                }
            },
            "source_records": records,
        },
        "canonical": canonical,
        "input_digest": input_digest(canonical),
        "expected_scaled": (
            None
            if published == 0
            else scaled_ratio(published_with_rejection, published)
        ),
        "legacy_scaled": legacy_scaled(legacy),
    }


FINANCIAL_RATE_SCALE = 1_000_000


def round_half_even_fraction(value: Fraction) -> int:
    negative = value < 0
    magnitude = -value if negative else value
    quotient, remainder = divmod(magnitude.numerator, magnitude.denominator)
    twice_remainder = 2 * remainder
    if twice_remainder > magnitude.denominator or (
        twice_remainder == magnitude.denominator and quotient % 2 == 1
    ):
        quotient += 1
    return -quotient if negative else quotient


def financial_npv_scaled(cash_flows: list[int], discount_rate_scaled: int) -> int:
    rate = Fraction(discount_rate_scaled, FINANCIAL_RATE_SCALE)
    total = sum(
        Fraction(cash_flow) / ((1 + rate) ** period)
        for period, cash_flow in enumerate(cash_flows)
    )
    return round_half_even_fraction(total)


def financial_npv_sign(cash_flows: list[int], rate_numerator: int, rate_denominator: int) -> int:
    period_count = len(cash_flows)
    denominator_base = rate_denominator + rate_numerator
    numerator = sum(
        cash_flows[period]
        * (rate_denominator**period)
        * (denominator_base ** (period_count - 1 - period))
        for period in range(period_count)
    )
    return (numerator > 0) - (numerator < 0)


def financial_irr_scaled(cash_flows: list[int]) -> int:
    def sign_at(rate_scaled: int) -> int:
        return financial_npv_sign(cash_flows, rate_scaled, FINANCIAL_RATE_SCALE)

    low = -999_999
    high = 10_000_000
    low_sign = sign_at(low)
    if low_sign < 0:
        raise ValueError("IRR below supported range")
    if low_sign == 0:
        return low
    high_sign = sign_at(high)
    if high_sign > 0:
        raise ValueError("IRR above supported range")
    if high_sign == 0:
        return high
    while high - low > 1:
        midpoint = low + (high - low) // 2
        sign = sign_at(midpoint)
        if sign > 0:
            low = midpoint
        elif sign < 0:
            high = midpoint
        else:
            return midpoint
    midpoint_sign = financial_npv_sign(
        cash_flows, 2 * low + 1, 2 * FINANCIAL_RATE_SCALE
    )
    if midpoint_sign == 0:
        return low if low % 2 == 0 else high
    return high if midpoint_sign > 0 else low


def financial_mirr_scaled(
    cash_flows: list[int], finance_rate_scaled: int, reinvestment_rate_scaled: int
) -> int:
    period_count = len(cash_flows) - 1
    finance_rate = Fraction(finance_rate_scaled, FINANCIAL_RATE_SCALE)
    reinvestment_rate = Fraction(reinvestment_rate_scaled, FINANCIAL_RATE_SCALE)
    present_value_negatives = sum(
        Fraction(cash_flow) / ((1 + finance_rate) ** period)
        for period, cash_flow in enumerate(cash_flows)
        if cash_flow < 0
    )
    future_value_positives = sum(
        Fraction(cash_flow) * ((1 + reinvestment_rate) ** (period_count - period))
        for period, cash_flow in enumerate(cash_flows)
        if cash_flow > 0
    )
    ratio = future_value_positives / abs(present_value_negatives)

    def sign_at(rate_numerator: int, rate_denominator: int) -> int:
        value = (
            ((rate_denominator + rate_numerator) ** period_count) * ratio.denominator
            - (rate_denominator**period_count) * ratio.numerator
        )
        return (value > 0) - (value < 0)

    low = -999_999
    high = 10_000_000
    low_sign = sign_at(low, FINANCIAL_RATE_SCALE)
    if low_sign > 0:
        raise ValueError("MIRR below supported range")
    if low_sign == 0:
        return low
    high_sign = sign_at(high, FINANCIAL_RATE_SCALE)
    if high_sign < 0:
        raise ValueError("MIRR above supported range")
    if high_sign == 0:
        return high
    while high - low > 1:
        midpoint = low + (high - low) // 2
        sign = sign_at(midpoint, FINANCIAL_RATE_SCALE)
        if sign < 0:
            low = midpoint
        elif sign > 0:
            high = midpoint
        else:
            return midpoint
    midpoint_sign = sign_at(2 * low + 1, 2 * FINANCIAL_RATE_SCALE)
    if midpoint_sign == 0:
        return low if low % 2 == 0 else high
    return low if midpoint_sign > 0 else high


def metric_case(
    name: str,
    metric_key: str,
    payload_variant: str,
    payload: dict[str, Any],
    canonical_input: dict[str, Any],
    scale: int,
    unit: str,
    expected_scaled: int,
    source_kind: str,
    source_ids: list[str],
) -> dict[str, Any]:
    records = source_records(source_kind, source_ids)
    canonical = {
        "formula": metric_key,
        "formula_version": 1,
        "metric_key": metric_key,
        "scale": scale,
        "unit": unit,
        "input": {
            key: ([str(item) for item in value] if isinstance(value, list) else str(value))
            for key, value in canonical_input.items()
        },
        "source_records": records,
    }
    return {
        "name": name,
        "metric_key": metric_key,
        "formula_version": 1,
        "scale": scale,
        "input": {
            "payload": {payload_variant: payload},
            "source_records": records,
        },
        "canonical": canonical,
        "input_digest": input_digest(canonical),
        "expected_scaled": expected_scaled,
        "legacy_scaled": expected_scaled,
    }


def build_fixtures() -> dict[str, Any]:
    return {
        "_source": (
            "scripts/generate_icp_metric_fixtures.py — expected values come from "
            "the existing Python calculators, never from the Rust kernel"
        ),
        "scale": 2,
        "scales": {
            "percent": 2,
            "days": 4,
            "count": 0,
            "months": 4,
            "unit_of_metric": 4,
            "USD": 2,
            "USD/farm": 2,
            "USD/beneficiary": 2,
            "USD/hectare": 2,
            "usd_per_acre": 2,
            "ratio": 4,
            "tonnes": 4,
            "hours": 2,
            "score_0_10": 1,
        },
        "rounding": "half-even",
        "cases": [
            loss_case("loss_basic", [(1_000, 100), (500, 0)], ["harvest-1", "harvest-2"]),
            loss_case("loss_zero_denominator", [], []),
            loss_case(
                "loss_clamped_rows",
                [(100, 150), (100, 0)],
                ["harvest-clamped-1", "harvest-clamped-2"],
            ),
            loss_case("loss_half_even_down", [(32, 1)], []),
            loss_case("loss_half_even_up", [(32, 3)], []),
            loss_case("loss_repeating", [(3, 1)], []),
            first_time_through_case(
                "fty_basic",
                10,
                7,
                ["entity-1", "entity-2"],
            ),
            first_time_through_case("fty_zero_denominator", 0, 0, []),
            first_time_through_case("fty_half_even_down", 32, 1, []),
            first_time_through_case("fty_half_even_up", 32, 3, []),
            first_time_through_case("fty_all_first_time", 5, 5, []),
            first_time_through_case("fty_repeating", 3, 1, []),
            governed_lead_time_case(
                "lead_time_basic",
                2,
                172_800,
                ["entity-1", "entity-2"],
            ),
            governed_lead_time_case("lead_time_zero_denominator", 0, 0, []),
            governed_lead_time_case("lead_time_zero_elapsed", 2, 0, []),
            governed_lead_time_case("lead_time_half_even_down", 1, 2_700, []),
            governed_lead_time_case("lead_time_half_even_up", 1, 8_100, []),
            governed_lead_time_case("lead_time_repeating", 3, 100_000, []),
            rework_rate_case(
                "rework_basic",
                10,
                3,
                ["entity-1", "entity-2"],
            ),
            rework_rate_case("rework_zero_denominator", 0, 0, []),
            rework_rate_case("rework_half_even_down", 32, 1, []),
            rework_rate_case("rework_half_even_up", 32, 3, []),
            rework_rate_case("rework_all_reworked", 5, 5, []),
            rework_rate_case("rework_repeating", 3, 1, []),
            metric_case(
                "bio_batch_yield_basic",
                "bio_batch_yield_pct",
                "BioBatchYield",
                {"input_kg_hundredths": 1_000, "output_kg_hundredths": 1_250},
                {"input_kg_hundredths": 1_000, "output_kg_hundredths": 1_250},
                2,
                "percent",
                scaled_ratio(1_250, 1_000),
                "bio_factory_batch",
                ["batch-1"],
            ),
            metric_case(
                "bio_batch_yield_half_even_down",
                "bio_batch_yield_pct",
                "BioBatchYield",
                {"input_kg_hundredths": 32, "output_kg_hundredths": 1},
                {"input_kg_hundredths": 32, "output_kg_hundredths": 1},
                2,
                "percent",
                scaled_ratio(1, 32),
                "bio_factory_batch",
                [],
            ),
            metric_case(
                "bio_batch_yield_half_even_up",
                "bio_batch_yield_pct",
                "BioBatchYield",
                {"input_kg_hundredths": 32, "output_kg_hundredths": 3},
                {"input_kg_hundredths": 32, "output_kg_hundredths": 3},
                2,
                "percent",
                scaled_ratio(3, 32),
                "bio_factory_batch",
                [],
            ),
            metric_case(
                "bio_input_provenance_basic",
                "bio_input_provenance_rate_pct",
                "BioInputProvenanceRate",
                {"verified_count": 7, "total_count": 10},
                {"verified_count": 7, "total_count": 10},
                2,
                "percent",
                scaled_ratio(7, 10),
                "bio_input_provenance",
                ["input-1", "input-2"],
            ),
            metric_case(
                "bio_input_provenance_half_even_up",
                "bio_input_provenance_rate_pct",
                "BioInputProvenanceRate",
                {"verified_count": 3, "total_count": 32},
                {"verified_count": 3, "total_count": 32},
                2,
                "percent",
                scaled_ratio(3, 32),
                "bio_input_provenance",
                [],
            ),
            metric_case(
                "bio_lac_input_share_basic",
                "bio_lac_input_share_pct",
                "BioLacInputShare",
                {"lac_count": 5, "total_count": 8},
                {"lac_count": 5, "total_count": 8},
                2,
                "percent",
                scaled_ratio(5, 8),
                "bio_input_provenance",
                ["input-1", "input-2"],
            ),
            metric_case(
                "bio_lac_input_share_repeating",
                "bio_lac_input_share_pct",
                "BioLacInputShare",
                {"lac_count": 1, "total_count": 3},
                {"lac_count": 1, "total_count": 3},
                2,
                "percent",
                scaled_ratio(1, 3),
                "bio_input_provenance",
                [],
            ),
            metric_case(
                "bio_quality_test_pass_rate_basic",
                "bio_quality_test_pass_rate_pct",
                "BioQualityTestPassRate",
                {"pass_count": 8, "total_count": 10},
                {"pass_count": 8, "total_count": 10},
                2,
                "percent",
                scaled_ratio(8, 10),
                "bio_factory_quality_test",
                ["test-1", "test-2"],
            ),
            metric_case(
                "bio_quality_test_pass_rate_half_even_down",
                "bio_quality_test_pass_rate_pct",
                "BioQualityTestPassRate",
                {"pass_count": 1, "total_count": 32},
                {"pass_count": 1, "total_count": 32},
                2,
                "percent",
                scaled_ratio(1, 32),
                "bio_factory_quality_test",
                [],
            ),
            metric_case(
                "bio_recipe_reuse_zero",
                "bio_recipe_reuse_count",
                "BioRecipeReuseCount",
                {"recipe_batch_count": 0},
                {"recipe_batch_count": 0},
                0,
                "count",
                0,
                "bio_factory_batch",
                [],
            ),
            metric_case(
                "bio_recipe_reuse_count",
                "bio_recipe_reuse_count",
                "BioRecipeReuseCount",
                {"recipe_batch_count": 4},
                {"recipe_batch_count": 4},
                0,
                "count",
                4,
                "bio_factory_batch",
                ["batch-1", "batch-2"],
            ),
            metric_case(
                "bio_distribution_recipient_count",
                "bio_distribution_recipient_count",
                "BioDistributionRecipientCount",
                {"distinct_recipient_count": 7},
                {"distinct_recipient_count": 7},
                0,
                "count",
                7,
                "bio_factory_distribution",
                ["distribution-1"],
            ),
            metric_case(
                "grant_dependency_basic",
                "grant_dependency_pct",
                "GrantDependency",
                {"grants_received": 35, "total_inflows": 100},
                {"grants_received": 35, "total_inflows": 100},
                2,
                "percent",
                scaled_ratio(35, 100),
                "cash_flow_snapshot",
                ["snapshot-1"],
            ),
            metric_case(
                "grant_dependency_half_even_down",
                "grant_dependency_pct",
                "GrantDependency",
                {"grants_received": 1, "total_inflows": 32},
                {"grants_received": 1, "total_inflows": 32},
                2,
                "percent",
                scaled_ratio(1, 32),
                "cash_flow_snapshot",
                [],
            ),
            metric_case(
                "grant_dependency_half_even_up",
                "grant_dependency_pct",
                "GrantDependency",
                {"grants_received": 3, "total_inflows": 32},
                {"grants_received": 3, "total_inflows": 32},
                2,
                "percent",
                scaled_ratio(3, 32),
                "cash_flow_snapshot",
                [],
            ),
            metric_case(
                "reinvestment_basic",
                "reinvestment_rate_pct",
                "ReinvestmentRate",
                {"reinvestment_value": 20, "eligible_value_flowed": 100},
                {"reinvestment_value": 20, "eligible_value_flowed": 100},
                2,
                "percent",
                scaled_ratio(20, 100),
                "value_flow_event",
                ["flow-1"],
            ),
            metric_case(
                "reinvestment_repeating",
                "reinvestment_rate_pct",
                "ReinvestmentRate",
                {"reinvestment_value": 1, "eligible_value_flowed": 3},
                {"reinvestment_value": 1, "eligible_value_flowed": 3},
                2,
                "percent",
                scaled_ratio(1, 3),
                "value_flow_event",
                [],
            ),
            metric_case(
                "public_goods_basic",
                "public_goods_allocation_pct",
                "PublicGoodsAllocation",
                {"public_goods_allocation": 10, "eligible_revenue": 40},
                {"public_goods_allocation": 10, "eligible_revenue": 40},
                2,
                "percent",
                scaled_ratio(10, 40),
                "value_flow_event",
                ["flow-1"],
            ),
            metric_case(
                "public_goods_half_even_up",
                "public_goods_allocation_pct",
                "PublicGoodsAllocation",
                {"public_goods_allocation": 3, "eligible_revenue": 32},
                {"public_goods_allocation": 3, "eligible_revenue": 32},
                2,
                "percent",
                scaled_ratio(3, 32),
                "value_flow_event",
                [],
            ),
            metric_case(
                "risk_mitigation_basic",
                "risk_mitigation_coverage_pct",
                "RiskMitigationCoverage",
                {"mitigated_material_risks": 6, "material_risks": 8},
                {"mitigated_material_risks": 6, "material_risks": 8},
                2,
                "percent",
                scaled_ratio(6, 8),
                "risk_mitigation_register",
                ["risk-1"],
            ),
            metric_case(
                "risk_mitigation_half_even_down",
                "risk_mitigation_coverage_pct",
                "RiskMitigationCoverage",
                {"mitigated_material_risks": 1, "material_risks": 32},
                {"mitigated_material_risks": 1, "material_risks": 32},
                2,
                "percent",
                scaled_ratio(1, 32),
                "risk_mitigation_register",
                [],
            ),
            metric_case(
                "runway_basic",
                "sustainability_runway_months",
                "SustainabilityRunway",
                {"running_balance_cents": 1_250_000, "monthly_net_burn_cents": 100_000},
                {"running_balance_cents": 1_250_000, "monthly_net_burn_cents": 100_000},
                4,
                "months",
                scaled_ratio(1_250_000, 100_000),
                "financial_sustainability_plan",
                ["plan-1"],
            ),
            metric_case(
                "runway_half_even_down",
                "sustainability_runway_months",
                "SustainabilityRunway",
                {"running_balance_cents": 1, "monthly_net_burn_cents": 32},
                {"running_balance_cents": 1, "monthly_net_burn_cents": 32},
                4,
                "months",
                scaled_ratio(1, 32),
                "financial_sustainability_plan",
                [],
            ),
            metric_case(
                "runway_half_even_up",
                "sustainability_runway_months",
                "SustainabilityRunway",
                {"running_balance_cents": 3, "monthly_net_burn_cents": 32},
                {"running_balance_cents": 3, "monthly_net_burn_cents": 32},
                4,
                "months",
                scaled_ratio(3, 32),
                "financial_sustainability_plan",
                [],
            ),
            metric_case(
                "runway_repeating",
                "sustainability_runway_months",
                "SustainabilityRunway",
                {"running_balance_cents": 1, "monthly_net_burn_cents": 3},
                {"running_balance_cents": 1, "monthly_net_burn_cents": 3},
                4,
                "months",
                scaled_ratio(1, 3),
                "financial_sustainability_plan",
                [],
            ),
            metric_case(
                "forecast_mae_basic",
                "forecast_mae",
                "ForecastMae",
                {"absolute_error_total_scaled": 1_200_000, "sample_count": 10},
                {"absolute_error_total_scaled": 1_200_000, "sample_count": 10},
                4,
                "unit_of_metric",
                scaled_mae(1_200_000, 10),
                "prediction_accuracy_record",
                ["prediction-1"],
            ),
            metric_case(
                "forecast_mae_half_even_down",
                "forecast_mae",
                "ForecastMae",
                {"absolute_error_total_scaled": 10_000, "sample_count": 32},
                {"absolute_error_total_scaled": 10_000, "sample_count": 32},
                4,
                "unit_of_metric",
                scaled_mae(10_000, 32),
                "prediction_accuracy_record",
                [],
            ),
            metric_case(
                "forecast_mae_half_even_up",
                "forecast_mae",
                "ForecastMae",
                {"absolute_error_total_scaled": 30_000, "sample_count": 32},
                {"absolute_error_total_scaled": 30_000, "sample_count": 32},
                4,
                "unit_of_metric",
                scaled_mae(30_000, 32),
                "prediction_accuracy_record",
                [],
            ),
            metric_case(
                "forecast_accuracy_basic",
                "forecast_accuracy_pct",
                "ForecastAccuracy",
                {"percentage_error_total_scaled": 111_100, "sample_count": 1},
                {"percentage_error_total_scaled": 111_100, "sample_count": 1},
                2,
                "percent",
                scaled_accuracy_pct(111_100, 1),
                "prediction_accuracy_record",
                ["prediction-1"],
            ),
            metric_case(
                "forecast_accuracy_multi_sample",
                "forecast_accuracy_pct",
                "ForecastAccuracy",
                {"percentage_error_total_scaled": 222_200, "sample_count": 2},
                {"percentage_error_total_scaled": 222_200, "sample_count": 2},
                2,
                "percent",
                scaled_accuracy_pct(222_200, 2),
                "prediction_accuracy_record",
                [],
            ),
            metric_case(
                "forecast_accuracy_half_even_down",
                "forecast_accuracy_pct",
                "ForecastAccuracy",
                {"percentage_error_total_scaled": 93_750, "sample_count": 1},
                {"percentage_error_total_scaled": 93_750, "sample_count": 1},
                2,
                "percent",
                scaled_accuracy_pct(93_750, 1),
                "prediction_accuracy_record",
                [],
            ),
            metric_case(
                "forecast_accuracy_half_even_up",
                "forecast_accuracy_pct",
                "ForecastAccuracy",
                {"percentage_error_total_scaled": 31_250, "sample_count": 1},
                {"percentage_error_total_scaled": 31_250, "sample_count": 1},
                2,
                "percent",
                scaled_accuracy_pct(31_250, 1),
                "prediction_accuracy_record",
                [],
            ),
            metric_case(
                "forecast_accuracy_repeating",
                "forecast_accuracy_pct",
                "ForecastAccuracy",
                {"percentage_error_total_scaled": 33_333, "sample_count": 1},
                {"percentage_error_total_scaled": 33_333, "sample_count": 1},
                2,
                "percent",
                scaled_accuracy_pct(33_333, 1),
                "prediction_accuracy_record",
                [],
            ),
            metric_case(
                "farm_launch_cost_basic",
                "farm_launch_cost_usd",
                "FarmLaunchCost",
                {"total_launch_cost_cents": 6_000_000},
                {"total_launch_cost_cents": 6_000_000},
                2,
                "USD",
                6_000_000,
                "farm_launch_unit_economics",
                ["launch-1"],
            ),
            metric_case(
                "farm_launch_cost_zero",
                "farm_launch_cost_usd",
                "FarmLaunchCost",
                {"total_launch_cost_cents": 0},
                {"total_launch_cost_cents": 0},
                2,
                "USD",
                0,
                "farm_launch_unit_economics",
                [],
            ),
            metric_case(
                "cost_per_planned_farm_basic",
                "cost_per_planned_farm_usd",
                "CostPerPlannedFarm",
                {"total_launch_cost_cents": 6_000_000, "planned_farm_count": 2},
                {"total_launch_cost_cents": 6_000_000, "planned_farm_count": 2},
                2,
                "USD/farm",
                scaled_cost_per_unit(6_000_000, 2),
                "farm_launch_unit_economics",
                ["launch-1"],
            ),
            metric_case(
                "cost_per_planned_farm_half_even_down",
                "cost_per_planned_farm_usd",
                "CostPerPlannedFarm",
                {"total_launch_cost_cents": 1, "planned_farm_count": 2},
                {"total_launch_cost_cents": 1, "planned_farm_count": 2},
                2,
                "USD/farm",
                scaled_cost_per_unit(1, 2),
                "farm_launch_unit_economics",
                [],
            ),
            metric_case(
                "cost_per_planned_farm_half_even_up",
                "cost_per_planned_farm_usd",
                "CostPerPlannedFarm",
                {"total_launch_cost_cents": 3, "planned_farm_count": 2},
                {"total_launch_cost_cents": 3, "planned_farm_count": 2},
                2,
                "USD/farm",
                scaled_cost_per_unit(3, 2),
                "farm_launch_unit_economics",
                [],
            ),
            metric_case(
                "cost_per_planned_farm_repeating",
                "cost_per_planned_farm_usd",
                "CostPerPlannedFarm",
                {"total_launch_cost_cents": 10, "planned_farm_count": 3},
                {"total_launch_cost_cents": 10, "planned_farm_count": 3},
                2,
                "USD/farm",
                scaled_cost_per_unit(10, 3),
                "farm_launch_unit_economics",
                [],
            ),
            metric_case(
                "projected_roi_basic",
                "projected_roi_pct",
                "ProjectedRoi",
                {"projected_annual_noi_cents": 1_840_000, "total_launch_cost_cents": 6_000_000},
                {"projected_annual_noi_cents": 1_840_000, "total_launch_cost_cents": 6_000_000},
                4,
                "percent",
                scaled_projected_roi_pct(1_840_000, 6_000_000),
                "farm_launch_unit_economics",
                ["launch-1"],
            ),
            metric_case(
                "projected_roi_negative",
                "projected_roi_pct",
                "ProjectedRoi",
                {"projected_annual_noi_cents": -500_000, "total_launch_cost_cents": 1_000_000},
                {"projected_annual_noi_cents": -500_000, "total_launch_cost_cents": 1_000_000},
                4,
                "percent",
                scaled_projected_roi_pct(-500_000, 1_000_000),
                "farm_launch_unit_economics",
                [],
            ),
            metric_case(
                "projected_roi_half_even_down",
                "projected_roi_pct",
                "ProjectedRoi",
                {"projected_annual_noi_cents": 1, "total_launch_cost_cents": 2_000_000},
                {"projected_annual_noi_cents": 1, "total_launch_cost_cents": 2_000_000},
                4,
                "percent",
                scaled_projected_roi_pct(1, 2_000_000),
                "farm_launch_unit_economics",
                [],
            ),
            metric_case(
                "projected_roi_half_even_up",
                "projected_roi_pct",
                "ProjectedRoi",
                {"projected_annual_noi_cents": 3, "total_launch_cost_cents": 2_000_000},
                {"projected_annual_noi_cents": 3, "total_launch_cost_cents": 2_000_000},
                4,
                "percent",
                scaled_projected_roi_pct(3, 2_000_000),
                "farm_launch_unit_economics",
                [],
            ),
            metric_case(
                "projected_roi_negative_half_even",
                "projected_roi_pct",
                "ProjectedRoi",
                {"projected_annual_noi_cents": -3, "total_launch_cost_cents": 2_000_000},
                {"projected_annual_noi_cents": -3, "total_launch_cost_cents": 2_000_000},
                4,
                "percent",
                scaled_projected_roi_pct(-3, 2_000_000),
                "farm_launch_unit_economics",
                [],
            ),
            metric_case(
                "cost_per_beneficiary_basic",
                "cost_per_beneficiary_usd",
                "CostPerBeneficiary",
                {"total_launch_cost_cents": 6_000_000, "expected_beneficiary_count": 24},
                {"total_launch_cost_cents": 6_000_000, "expected_beneficiary_count": 24},
                2,
                "USD/beneficiary",
                scaled_cost_per_unit(6_000_000, 24),
                "farm_launch_unit_economics",
                ["launch-1"],
            ),
            metric_case(
                "cost_per_beneficiary_half_even_down",
                "cost_per_beneficiary_usd",
                "CostPerBeneficiary",
                {"total_launch_cost_cents": 1, "expected_beneficiary_count": 2},
                {"total_launch_cost_cents": 1, "expected_beneficiary_count": 2},
                2,
                "USD/beneficiary",
                scaled_cost_per_unit(1, 2),
                "farm_launch_unit_economics",
                [],
            ),
            metric_case(
                "cost_per_beneficiary_half_even_up",
                "cost_per_beneficiary_usd",
                "CostPerBeneficiary",
                {"total_launch_cost_cents": 3, "expected_beneficiary_count": 2},
                {"total_launch_cost_cents": 3, "expected_beneficiary_count": 2},
                2,
                "USD/beneficiary",
                scaled_cost_per_unit(3, 2),
                "farm_launch_unit_economics",
                [],
            ),
            metric_case(
                "cost_per_hectare_basic",
                "cost_per_hectare_restored_usd",
                "CostPerHectareRestored",
                {"total_launch_cost_cents": 6_000_000, "planned_hectares_scaled": 27_676},
                {"total_launch_cost_cents": 6_000_000, "planned_hectares_scaled": 27_676},
                2,
                "USD/hectare",
                scaled_usd_per_hectare(6_000_000, 27_676),
                "farm_launch_unit_economics",
                ["launch-1"],
            ),
            metric_case(
                "cost_per_hectare_half_even_down",
                "cost_per_hectare_restored_usd",
                "CostPerHectareRestored",
                {"total_launch_cost_cents": 1, "planned_hectares_scaled": 20_000},
                {"total_launch_cost_cents": 1, "planned_hectares_scaled": 20_000},
                2,
                "USD/hectare",
                scaled_usd_per_hectare(1, 20_000),
                "farm_launch_unit_economics",
                [],
            ),
            metric_case(
                "cost_per_hectare_half_even_up",
                "cost_per_hectare_restored_usd",
                "CostPerHectareRestored",
                {"total_launch_cost_cents": 3, "planned_hectares_scaled": 20_000},
                {"total_launch_cost_cents": 3, "planned_hectares_scaled": 20_000},
                2,
                "USD/hectare",
                scaled_usd_per_hectare(3, 20_000),
                "farm_launch_unit_economics",
                [],
            ),
            metric_case(
                "downside_runway_basic",
                "downside_runway_months",
                "DownsideRunway",
                {"downside_runway_months_scaled": 52_000},
                {"downside_runway_months_scaled": 52_000},
                4,
                "months",
                52_000,
                "perpetual_value_stress_test",
                ["stress-1"],
            ),
            metric_case(
                "downside_runway_zero",
                "downside_runway_months",
                "DownsideRunway",
                {"downside_runway_months_scaled": 0},
                {"downside_runway_months_scaled": 0},
                4,
                "months",
                0,
                "perpetual_value_stress_test",
                [],
            ),
            metric_case(
                "adoption_barrier_resolution_basic",
                "adoption_barrier_resolution_pct",
                "AdoptionBarrierResolution",
                {
                    "resolved_barrier_count": 0,
                    "mitigating_barrier_count": 2,
                    "total_barrier_count": 3,
                },
                {
                    "resolved_barrier_count": 0,
                    "mitigating_barrier_count": 2,
                    "total_barrier_count": 3,
                },
                2,
                "percent",
                scaled_ratio(2, 3),
                "adoption_barrier_assessment",
                ["barrier-1"],
            ),
            metric_case(
                "adoption_barrier_resolution_half_even_down",
                "adoption_barrier_resolution_pct",
                "AdoptionBarrierResolution",
                {
                    "resolved_barrier_count": 1,
                    "mitigating_barrier_count": 0,
                    "total_barrier_count": 32,
                },
                {
                    "resolved_barrier_count": 1,
                    "mitigating_barrier_count": 0,
                    "total_barrier_count": 32,
                },
                2,
                "percent",
                scaled_ratio(1, 32),
                "adoption_barrier_assessment",
                [],
            ),
            metric_case(
                "adoption_barrier_resolution_half_even_up",
                "adoption_barrier_resolution_pct",
                "AdoptionBarrierResolution",
                {
                    "resolved_barrier_count": 3,
                    "mitigating_barrier_count": 0,
                    "total_barrier_count": 32,
                },
                {
                    "resolved_barrier_count": 3,
                    "mitigating_barrier_count": 0,
                    "total_barrier_count": 32,
                },
                2,
                "percent",
                scaled_ratio(3, 32),
                "adoption_barrier_assessment",
                [],
            ),
            metric_case(
                "adoption_barrier_resolution_all_mitigating",
                "adoption_barrier_resolution_pct",
                "AdoptionBarrierResolution",
                {
                    "resolved_barrier_count": 0,
                    "mitigating_barrier_count": 32,
                    "total_barrier_count": 32,
                },
                {
                    "resolved_barrier_count": 0,
                    "mitigating_barrier_count": 32,
                    "total_barrier_count": 32,
                },
                2,
                "percent",
                scaled_ratio(32, 32),
                "adoption_barrier_assessment",
                [],
            ),
            metric_case(
                "open_source_artifact_reuse_zero",
                "open_source_artifact_reuse_count",
                "OpenSourceArtifactReuse",
                {"reuse_count": 0},
                {"reuse_count": 0},
                0,
                "count",
                0,
                "open_source_impact_artifact",
                [],
            ),
            metric_case(
                "open_source_artifact_reuse_count",
                "open_source_artifact_reuse_count",
                "OpenSourceArtifactReuse",
                {"reuse_count": 3},
                {"reuse_count": 3},
                0,
                "count",
                3,
                "open_source_impact_artifact",
                ["artifact-1"],
            ),
            metric_case(
                "training_improvement_basic",
                "training_improvement_pct",
                "TrainingImprovement",
                {
                    "pre_score_total_hundredths": 10_000,
                    "post_score_total_hundredths": 12_500,
                },
                {
                    "pre_score_total_hundredths": 10_000,
                    "post_score_total_hundredths": 12_500,
                },
                2,
                "percent",
                scaled_training_improvement_pct(10_000, 12_500),
                "training_session",
                ["training-1"],
            ),
            metric_case(
                "training_improvement_negative",
                "training_improvement_pct",
                "TrainingImprovement",
                {
                    "pre_score_total_hundredths": 10_000,
                    "post_score_total_hundredths": 5_000,
                },
                {
                    "pre_score_total_hundredths": 10_000,
                    "post_score_total_hundredths": 5_000,
                },
                2,
                "percent",
                scaled_training_improvement_pct(10_000, 5_000),
                "training_session",
                [],
            ),
            metric_case(
                "training_improvement_min_bound",
                "training_improvement_pct",
                "TrainingImprovement",
                {
                    "pre_score_total_hundredths": 10_000,
                    "post_score_total_hundredths": 0,
                },
                {
                    "pre_score_total_hundredths": 10_000,
                    "post_score_total_hundredths": 0,
                },
                2,
                "percent",
                scaled_training_improvement_pct(10_000, 0),
                "training_session",
                [],
            ),
            metric_case(
                "training_improvement_max_bound",
                "training_improvement_pct",
                "TrainingImprovement",
                {
                    "pre_score_total_hundredths": 10_000,
                    "post_score_total_hundredths": 60_000,
                },
                {
                    "pre_score_total_hundredths": 10_000,
                    "post_score_total_hundredths": 60_000,
                },
                2,
                "percent",
                scaled_training_improvement_pct(10_000, 60_000),
                "training_session",
                [],
            ),
            metric_case(
                "training_improvement_half_even_down",
                "training_improvement_pct",
                "TrainingImprovement",
                {
                    "pre_score_total_hundredths": 20_000,
                    "post_score_total_hundredths": 20_001,
                },
                {
                    "pre_score_total_hundredths": 20_000,
                    "post_score_total_hundredths": 20_001,
                },
                2,
                "percent",
                scaled_training_improvement_pct(20_000, 20_001),
                "training_session",
                [],
            ),
            metric_case(
                "training_improvement_half_even_up",
                "training_improvement_pct",
                "TrainingImprovement",
                {
                    "pre_score_total_hundredths": 20_000,
                    "post_score_total_hundredths": 20_003,
                },
                {
                    "pre_score_total_hundredths": 20_000,
                    "post_score_total_hundredths": 20_003,
                },
                2,
                "percent",
                scaled_training_improvement_pct(20_000, 20_003),
                "training_session",
                [],
            ),
            metric_case(
                "training_improvement_negative_half_even",
                "training_improvement_pct",
                "TrainingImprovement",
                {
                    "pre_score_total_hundredths": 20_000,
                    "post_score_total_hundredths": 19_997,
                },
                {
                    "pre_score_total_hundredths": 20_000,
                    "post_score_total_hundredths": 19_997,
                },
                2,
                "percent",
                scaled_training_improvement_pct(20_000, 19_997),
                "training_session",
                [],
            ),
            metric_case(
                "training_improvement_repeating",
                "training_improvement_pct",
                "TrainingImprovement",
                {
                    "pre_score_total_hundredths": 30_000,
                    "post_score_total_hundredths": 40_000,
                },
                {
                    "pre_score_total_hundredths": 30_000,
                    "post_score_total_hundredths": 40_000,
                },
                2,
                "percent",
                scaled_training_improvement_pct(30_000, 40_000),
                "training_session",
                [],
            ),
            metric_case(
                "revenue_per_acre_basic",
                "revenue_per_acre_usd",
                "RevenuePerAcre",
                {
                    "total_revenue_cents": 1_000_000,
                    "total_area_hectares_scaled": 10_000,
                },
                {
                    "total_revenue_cents": 1_000_000,
                    "total_area_hectares_scaled": 10_000,
                },
                2,
                "usd_per_acre",
                scaled_revenue_per_acre(1_000_000, 10_000),
                "revenue_event",
                ["revenue-1"],
            ),
            metric_case(
                "revenue_per_acre_zero",
                "revenue_per_acre_usd",
                "RevenuePerAcre",
                {
                    "total_revenue_cents": 0,
                    "total_area_hectares_scaled": 10_000,
                },
                {
                    "total_revenue_cents": 0,
                    "total_area_hectares_scaled": 10_000,
                },
                2,
                "usd_per_acre",
                scaled_revenue_per_acre(0, 10_000),
                "revenue_event",
                [],
            ),
            metric_case(
                "revenue_per_acre_half_even_down",
                "revenue_per_acre_usd",
                "RevenuePerAcre",
                {
                    "total_revenue_cents": 49_421,
                    "total_area_hectares_scaled": 80_000_000,
                },
                {
                    "total_revenue_cents": 49_421,
                    "total_area_hectares_scaled": 80_000_000,
                },
                2,
                "usd_per_acre",
                scaled_revenue_per_acre(49_421, 80_000_000),
                "revenue_event",
                [],
            ),
            metric_case(
                "revenue_per_acre_half_even_up",
                "revenue_per_acre_usd",
                "RevenuePerAcre",
                {
                    "total_revenue_cents": 148_263,
                    "total_area_hectares_scaled": 80_000_000,
                },
                {
                    "total_revenue_cents": 148_263,
                    "total_area_hectares_scaled": 80_000_000,
                },
                2,
                "usd_per_acre",
                scaled_revenue_per_acre(148_263, 80_000_000),
                "revenue_event",
                [],
            ),
            metric_case(
                "revenue_per_acre_repeating",
                "revenue_per_acre_usd",
                "RevenuePerAcre",
                {
                    "total_revenue_cents": 100,
                    "total_area_hectares_scaled": 30_000,
                },
                {
                    "total_revenue_cents": 100,
                    "total_area_hectares_scaled": 30_000,
                },
                2,
                "usd_per_acre",
                scaled_revenue_per_acre(100, 30_000),
                "revenue_event",
                [],
            ),
            metric_case(
                "capital_efficiency_basic",
                "capital_efficiency_usd_per_output",
                "CapitalEfficiency",
                {
                    "gross_output_value_cents": 2000000,
                    "capital_deployed_cents": 1000000,
                },
                {
                    "gross_output_value_cents": 2000000,
                    "capital_deployed_cents": 1000000,
                },
                4,
                "ratio",
                scaled_ratio(2_000_000, 1_000_000),
                "capital_efficiency_scenario",
                ["scenario-1"],
            ),
            metric_case(
                "capital_efficiency_half_even_down",
                "capital_efficiency_usd_per_output",
                "CapitalEfficiency",
                {
                    "gross_output_value_cents": 1,
                    "capital_deployed_cents": 20000,
                },
                {
                    "gross_output_value_cents": 1,
                    "capital_deployed_cents": 20000,
                },
                4,
                "ratio",
                scaled_ratio(1, 20_000),
                "capital_efficiency_scenario",
                [],
            ),
            metric_case(
                "capital_efficiency_half_even_up",
                "capital_efficiency_usd_per_output",
                "CapitalEfficiency",
                {
                    "gross_output_value_cents": 3,
                    "capital_deployed_cents": 20000,
                },
                {
                    "gross_output_value_cents": 3,
                    "capital_deployed_cents": 20000,
                },
                4,
                "ratio",
                scaled_ratio(3, 20_000),
                "capital_efficiency_scenario",
                [],
            ),
            metric_case(
                "capital_efficiency_repeating",
                "capital_efficiency_usd_per_output",
                "CapitalEfficiency",
                {
                    "gross_output_value_cents": 1,
                    "capital_deployed_cents": 3,
                },
                {
                    "gross_output_value_cents": 1,
                    "capital_deployed_cents": 3,
                },
                4,
                "ratio",
                scaled_ratio(1, 3),
                "capital_efficiency_scenario",
                [],
            ),
            metric_case(
                "capital_leverage_basic",
                "capital_leverage_ratio",
                "CapitalLeverage",
                {
                    "gross_output_value_cents": 1500000,
                    "public_goods_value_cents": 500000,
                    "capital_deployed_cents": 1000000,
                },
                {
                    "gross_output_value_cents": 1500000,
                    "public_goods_value_cents": 500000,
                    "capital_deployed_cents": 1000000,
                },
                4,
                "ratio",
                scaled_ratio(2_000_000, 1_000_000),
                "capital_efficiency_scenario",
                ["scenario-1"],
            ),
            metric_case(
                "capital_leverage_half_even_up",
                "capital_leverage_ratio",
                "CapitalLeverage",
                {
                    "gross_output_value_cents": 2,
                    "public_goods_value_cents": 1,
                    "capital_deployed_cents": 20000,
                },
                {
                    "gross_output_value_cents": 2,
                    "public_goods_value_cents": 1,
                    "capital_deployed_cents": 20000,
                },
                4,
                "ratio",
                scaled_ratio(3, 20_000),
                "capital_efficiency_scenario",
                [],
            ),
            metric_case(
                "regenerative_cost_savings_basic",
                "regenerative_cost_savings_pct",
                "RegenerativeCostSavings",
                {
                    "baseline_cost_cents": 1000000,
                    "observed_cost_cents": 750000,
                },
                {
                    "baseline_cost_cents": 1000000,
                    "observed_cost_cents": 750000,
                },
                2,
                "percent",
                scaled_savings_pct(1_000_000, 750_000),
                "regenerative_efficiency_observation",
                ["observation-1"],
            ),
            metric_case(
                "regenerative_cost_savings_negative",
                "regenerative_cost_savings_pct",
                "RegenerativeCostSavings",
                {
                    "baseline_cost_cents": 1000000,
                    "observed_cost_cents": 1250000,
                },
                {
                    "baseline_cost_cents": 1000000,
                    "observed_cost_cents": 1250000,
                },
                2,
                "percent",
                scaled_savings_pct(1_000_000, 1_250_000),
                "regenerative_efficiency_observation",
                [],
            ),
            metric_case(
                "regenerative_cost_savings_half_even_down",
                "regenerative_cost_savings_pct",
                "RegenerativeCostSavings",
                {
                    "baseline_cost_cents": 20000,
                    "observed_cost_cents": 19999,
                },
                {
                    "baseline_cost_cents": 20000,
                    "observed_cost_cents": 19999,
                },
                2,
                "percent",
                scaled_savings_pct(20_000, 19_999),
                "regenerative_efficiency_observation",
                [],
            ),
            metric_case(
                "regenerative_cost_savings_half_even_up",
                "regenerative_cost_savings_pct",
                "RegenerativeCostSavings",
                {
                    "baseline_cost_cents": 20000,
                    "observed_cost_cents": 19997,
                },
                {
                    "baseline_cost_cents": 20000,
                    "observed_cost_cents": 19997,
                },
                2,
                "percent",
                scaled_savings_pct(20_000, 19_997),
                "regenerative_efficiency_observation",
                [],
            ),
            metric_case(
                "practice_payback_basic",
                "practice_payback_months",
                "PracticePayback",
                {
                    "implementation_cost_cents": 1000000,
                    "monthly_savings_or_incremental_value_cents": 250000,
                },
                {
                    "implementation_cost_cents": 1000000,
                    "monthly_savings_or_incremental_value_cents": 250000,
                },
                4,
                "months",
                scaled_ratio(1_000_000, 250_000),
                "regenerative_efficiency_observation",
                ["observation-1"],
            ),
            metric_case(
                "practice_payback_half_even_down",
                "practice_payback_months",
                "PracticePayback",
                {
                    "implementation_cost_cents": 1,
                    "monthly_savings_or_incremental_value_cents": 20000,
                },
                {
                    "implementation_cost_cents": 1,
                    "monthly_savings_or_incremental_value_cents": 20000,
                },
                4,
                "months",
                scaled_ratio(1, 20_000),
                "regenerative_efficiency_observation",
                [],
            ),
            metric_case(
                "practice_payback_half_even_up",
                "practice_payback_months",
                "PracticePayback",
                {
                    "implementation_cost_cents": 3,
                    "monthly_savings_or_incremental_value_cents": 20000,
                },
                {
                    "implementation_cost_cents": 3,
                    "monthly_savings_or_incremental_value_cents": 20000,
                },
                4,
                "months",
                scaled_ratio(3, 20_000),
                "regenerative_efficiency_observation",
                [],
            ),
            metric_case(
                "practice_payback_repeating",
                "practice_payback_months",
                "PracticePayback",
                {
                    "implementation_cost_cents": 1,
                    "monthly_savings_or_incremental_value_cents": 3000,
                },
                {
                    "implementation_cost_cents": 1,
                    "monthly_savings_or_incremental_value_cents": 3000,
                },
                4,
                "months",
                scaled_ratio(1, 3_000),
                "regenerative_efficiency_observation",
                [],
            ),
            metric_case(
                "governance_latency_basic",
                "governance_decision_latency_days",
                "GovernanceDecisionLatency",
                {
                    "decision_count": 2,
                    "total_elapsed_seconds": 172800,
                },
                {
                    "decision_count": 2,
                    "total_elapsed_seconds": 172800,
                },
                4,
                "days",
                scaled_governance_days(2, 172_800),
                "governance_throughput_observation",
                ["proposal-1"],
            ),
            metric_case(
                "governance_latency_repeating",
                "governance_decision_latency_days",
                "GovernanceDecisionLatency",
                {
                    "decision_count": 3,
                    "total_elapsed_seconds": 86400,
                },
                {
                    "decision_count": 3,
                    "total_elapsed_seconds": 86400,
                },
                4,
                "days",
                scaled_governance_days(3, 86_400),
                "governance_throughput_observation",
                [],
            ),
            metric_case(
                "objective_completion_basic",
                "objective_completion_pct",
                "ObjectiveCompletion",
                {
                    "progress_pct_total_hundredths": 15000,
                    "objective_count": 2,
                },
                {
                    "progress_pct_total_hundredths": 15000,
                    "objective_count": 2,
                },
                2,
                "percent",
                scaled_objective_completion(15_000, 2),
                "objective",
                ["objective-1"],
            ),
            metric_case(
                "objective_completion_half_even_down",
                "objective_completion_pct",
                "ObjectiveCompletion",
                {
                    "progress_pct_total_hundredths": 1,
                    "objective_count": 2,
                },
                {
                    "progress_pct_total_hundredths": 1,
                    "objective_count": 2,
                },
                2,
                "percent",
                scaled_objective_completion(1, 2),
                "objective",
                [],
            ),
            metric_case(
                "objective_completion_half_even_up",
                "objective_completion_pct",
                "ObjectiveCompletion",
                {
                    "progress_pct_total_hundredths": 3,
                    "objective_count": 2,
                },
                {
                    "progress_pct_total_hundredths": 3,
                    "objective_count": 2,
                },
                2,
                "percent",
                scaled_objective_completion(3, 2),
                "objective",
                [],
            ),
            metric_case(
                "needs_resolution_basic",
                "needs_resolution_rate",
                "NeedsResolution",
                {
                    "resolved_need_count": 2,
                    "total_need_count": 3,
                },
                {
                    "resolved_need_count": 2,
                    "total_need_count": 3,
                },
                2,
                "percent",
                scaled_ratio(2, 3),
                "needs_assessment",
                ["need-1"],
            ),
            metric_case(
                "needs_resolution_half_even_down",
                "needs_resolution_rate",
                "NeedsResolution",
                {
                    "resolved_need_count": 1,
                    "total_need_count": 32,
                },
                {
                    "resolved_need_count": 1,
                    "total_need_count": 32,
                },
                2,
                "percent",
                scaled_ratio(1, 32),
                "needs_assessment",
                [],
            ),
            metric_case(
                "needs_resolution_half_even_up",
                "needs_resolution_rate",
                "NeedsResolution",
                {
                    "resolved_need_count": 3,
                    "total_need_count": 32,
                },
                {
                    "resolved_need_count": 3,
                    "total_need_count": 32,
                },
                2,
                "percent",
                scaled_ratio(3, 32),
                "needs_assessment",
                [],
            ),
            metric_case(
                "grant_funding_basic",
                "grant_funding_rate",
                "GrantFunding",
                {
                    "funded_application_count": 1,
                    "total_application_count": 4,
                },
                {
                    "funded_application_count": 1,
                    "total_application_count": 4,
                },
                2,
                "percent",
                scaled_ratio(1, 4),
                "grant_application_history",
                ["grant-1"],
            ),
            metric_case(
                "grant_funding_repeating",
                "grant_funding_rate",
                "GrantFunding",
                {
                    "funded_application_count": 1,
                    "total_application_count": 3,
                },
                {
                    "funded_application_count": 1,
                    "total_application_count": 3,
                },
                2,
                "percent",
                scaled_ratio(1, 3),
                "grant_application_history",
                [],
            ),
            metric_case(
                "network_species_basic",
                "network_species_diversity",
                "NetworkSpeciesDiversity",
                {
                    "distinct_species_count": 29,
                },
                {
                    "distinct_species_count": 29,
                },
                0,
                "count",
                29,
                "species_observation",
                ["species-1"],
            ),
            metric_case(
                "network_species_zero",
                "network_species_diversity",
                "NetworkSpeciesDiversity",
                {
                    "distinct_species_count": 0,
                },
                {
                    "distinct_species_count": 0,
                },
                0,
                "count",
                0,
                "species_observation",
                [],
            ),
            metric_case(
                "emergency_response_basic",
                "emergency_response_time_days",
                "EmergencyResponseTime",
                {
                    "total_response_days": 42,
                    "resolved_incident_count": 2,
                },
                {
                    "total_response_days": 42,
                    "resolved_incident_count": 2,
                },
                4,
                "days",
                scaled_emergency_days(42, 2),
                "emergency_incident",
                ["incident-1"],
            ),
            metric_case(
                "emergency_response_half_even_down",
                "emergency_response_time_days",
                "EmergencyResponseTime",
                {
                    "total_response_days": 1,
                    "resolved_incident_count": 2,
                },
                {
                    "total_response_days": 1,
                    "resolved_incident_count": 2,
                },
                4,
                "days",
                scaled_emergency_days(1, 2),
                "emergency_incident",
                [],
            ),
            metric_case(
                "emergency_response_half_even_up",
                "emergency_response_time_days",
                "EmergencyResponseTime",
                {
                    "total_response_days": 3,
                    "resolved_incident_count": 2,
                },
                {
                    "total_response_days": 3,
                    "resolved_incident_count": 2,
                },
                4,
                "days",
                scaled_emergency_days(3, 2),
                "emergency_incident",
                [],
            ),
            metric_case(
                "emergency_response_repeating",
                "emergency_response_time_days",
                "EmergencyResponseTime",
                {
                    "total_response_days": 10,
                    "resolved_incident_count": 3,
                },
                {
                    "total_response_days": 10,
                    "resolved_incident_count": 3,
                },
                4,
                "days",
                scaled_emergency_days(10, 3),
                "emergency_incident",
                [],
            ),
            metric_case(
                "demand_coverage_basic",
                "demand_coverage_pct",
                "DemandCoverage",
                {
                    "confirmed_demand_tonnes_scaled": 3_000,
                    "projected_production_tonnes_scaled": 4_000,
                },
                {
                    "confirmed_demand_tonnes_scaled": 3_000,
                    "projected_production_tonnes_scaled": 4_000,
                },
                2,
                "percent",
                scaled_ratio(3_000, 4_000),
                "production_market_match",
                ["match-1"],
            ),
            metric_case(
                "demand_coverage_half_even_down",
                "demand_coverage_pct",
                "DemandCoverage",
                {
                    "confirmed_demand_tonnes_scaled": 1,
                    "projected_production_tonnes_scaled": 32,
                },
                {
                    "confirmed_demand_tonnes_scaled": 1,
                    "projected_production_tonnes_scaled": 32,
                },
                2,
                "percent",
                scaled_ratio(1, 32),
                "production_market_match",
                [],
            ),
            metric_case(
                "demand_coverage_half_even_up",
                "demand_coverage_pct",
                "DemandCoverage",
                {
                    "confirmed_demand_tonnes_scaled": 3,
                    "projected_production_tonnes_scaled": 32,
                },
                {
                    "confirmed_demand_tonnes_scaled": 3,
                    "projected_production_tonnes_scaled": 32,
                },
                2,
                "percent",
                scaled_ratio(3, 32),
                "production_market_match",
                [],
            ),
            metric_case(
                "demand_coverage_repeating",
                "demand_coverage_pct",
                "DemandCoverage",
                {
                    "confirmed_demand_tonnes_scaled": 1,
                    "projected_production_tonnes_scaled": 3,
                },
                {
                    "confirmed_demand_tonnes_scaled": 1,
                    "projected_production_tonnes_scaled": 3,
                },
                2,
                "percent",
                scaled_ratio(1, 3),
                "production_market_match",
                [],
            ),
            metric_case(
                "market_penetration_basic",
                "market_penetration_pct",
                "MarketPenetration",
                {
                    "achieved_revenue_cents": 1_250,
                    "som_value_cents": 5_000,
                },
                {
                    "achieved_revenue_cents": 1_250,
                    "som_value_cents": 5_000,
                },
                2,
                "percent",
                scaled_ratio(1_250, 5_000),
                "market_size_estimate",
                ["market-1"],
            ),
            metric_case(
                "market_penetration_half_even_down",
                "market_penetration_pct",
                "MarketPenetration",
                {
                    "achieved_revenue_cents": 1,
                    "som_value_cents": 32,
                },
                {
                    "achieved_revenue_cents": 1,
                    "som_value_cents": 32,
                },
                2,
                "percent",
                scaled_ratio(1, 32),
                "market_size_estimate",
                [],
            ),
            metric_case(
                "market_penetration_half_even_up",
                "market_penetration_pct",
                "MarketPenetration",
                {
                    "achieved_revenue_cents": 3,
                    "som_value_cents": 32,
                },
                {
                    "achieved_revenue_cents": 3,
                    "som_value_cents": 32,
                },
                2,
                "percent",
                scaled_ratio(3, 32),
                "market_size_estimate",
                [],
            ),
            metric_case(
                "market_penetration_full",
                "market_penetration_pct",
                "MarketPenetration",
                {
                    "achieved_revenue_cents": 5_000,
                    "som_value_cents": 5_000,
                },
                {
                    "achieved_revenue_cents": 5_000,
                    "som_value_cents": 5_000,
                },
                2,
                "percent",
                scaled_ratio(5_000, 5_000),
                "market_size_estimate",
                [],
            ),
            metric_case(
                "demand_supply_gap_positive",
                "demand_supply_gap_tonnes",
                "DemandSupplyGap",
                {
                    "total_demand_tonnes_scaled": 12_500,
                    "projected_production_tonnes_scaled": 10_000,
                },
                {
                    "total_demand_tonnes_scaled": 12_500,
                    "projected_production_tonnes_scaled": 10_000,
                },
                4,
                "tonnes",
                2_500,
                "production_market_match",
                ["match-1"],
            ),
            metric_case(
                "demand_supply_gap_negative",
                "demand_supply_gap_tonnes",
                "DemandSupplyGap",
                {
                    "total_demand_tonnes_scaled": 7_500,
                    "projected_production_tonnes_scaled": 10_000,
                },
                {
                    "total_demand_tonnes_scaled": 7_500,
                    "projected_production_tonnes_scaled": 10_000,
                },
                4,
                "tonnes",
                -2_500,
                "production_market_match",
                [],
            ),
            metric_case(
                "demand_supply_gap_zero",
                "demand_supply_gap_tonnes",
                "DemandSupplyGap",
                {
                    "total_demand_tonnes_scaled": 10_000,
                    "projected_production_tonnes_scaled": 10_000,
                },
                {
                    "total_demand_tonnes_scaled": 10_000,
                    "projected_production_tonnes_scaled": 10_000,
                },
                4,
                "tonnes",
                0,
                "production_market_match",
                [],
            ),
            metric_case(
                "buyer_retention_basic",
                "buyer_retention_rate",
                "BuyerRetention",
                {
                    "buyers_active_both_periods": 3,
                    "buyers_active_prior_period": 4,
                },
                {
                    "buyers_active_both_periods": 3,
                    "buyers_active_prior_period": 4,
                },
                2,
                "percent",
                scaled_ratio(3, 4),
                "sales_event",
                ["buyer-1"],
            ),
            metric_case(
                "buyer_retention_half_even_down",
                "buyer_retention_rate",
                "BuyerRetention",
                {
                    "buyers_active_both_periods": 1,
                    "buyers_active_prior_period": 32,
                },
                {
                    "buyers_active_both_periods": 1,
                    "buyers_active_prior_period": 32,
                },
                2,
                "percent",
                scaled_ratio(1, 32),
                "sales_event",
                [],
            ),
            metric_case(
                "buyer_retention_half_even_up",
                "buyer_retention_rate",
                "BuyerRetention",
                {
                    "buyers_active_both_periods": 3,
                    "buyers_active_prior_period": 32,
                },
                {
                    "buyers_active_both_periods": 3,
                    "buyers_active_prior_period": 32,
                },
                2,
                "percent",
                scaled_ratio(3, 32),
                "sales_event",
                [],
            ),
            metric_case(
                "local_language_basic",
                "local_language_reporting_coverage",
                "LocalLanguageReporting",
                {
                    "local_language_summaries_delivered": 2,
                    "expected_operator_summaries": 5,
                },
                {
                    "local_language_summaries_delivered": 2,
                    "expected_operator_summaries": 5,
                },
                2,
                "percent",
                scaled_ratio(2, 5),
                "report_snapshot",
                ["report-1"],
            ),
            metric_case(
                "local_language_half_even_down",
                "local_language_reporting_coverage",
                "LocalLanguageReporting",
                {
                    "local_language_summaries_delivered": 1,
                    "expected_operator_summaries": 32,
                },
                {
                    "local_language_summaries_delivered": 1,
                    "expected_operator_summaries": 32,
                },
                2,
                "percent",
                scaled_ratio(1, 32),
                "report_snapshot",
                [],
            ),
            metric_case(
                "local_language_half_even_up",
                "local_language_reporting_coverage",
                "LocalLanguageReporting",
                {
                    "local_language_summaries_delivered": 3,
                    "expected_operator_summaries": 32,
                },
                {
                    "local_language_summaries_delivered": 3,
                    "expected_operator_summaries": 32,
                },
                2,
                "percent",
                scaled_ratio(3, 32),
                "report_snapshot",
                [],
            ),
            metric_case(
                "training_access_hours_basic",
                "training_access_hours",
                "TrainingAccessHours",
                {
                    "total_training_hours_hundredths": 12_345,
                },
                {
                    "total_training_hours_hundredths": 12_345,
                },
                2,
                "hours",
                12_345,
                "guild_contribution",
                ["training-1"],
            ),
            metric_case(
                "training_access_hours_zero",
                "training_access_hours",
                "TrainingAccessHours",
                {
                    "total_training_hours_hundredths": 0,
                },
                {
                    "total_training_hours_hundredths": 0,
                },
                2,
                "hours",
                0,
                "guild_contribution",
                [],
            ),
            metric_case(
                "cultural_capital_activity_basic",
                "cultural_capital_activity_count",
                "CulturalCapitalActivity",
                {
                    "published_cultural_context_record_count": 17,
                },
                {
                    "published_cultural_context_record_count": 17,
                },
                0,
                "count",
                17,
                "cultural_context_record",
                ["cultural-1"],
            ),
            metric_case(
                "cultural_capital_activity_zero",
                "cultural_capital_activity_count",
                "CulturalCapitalActivity",
                {
                    "published_cultural_context_record_count": 0,
                },
                {
                    "published_cultural_context_record_count": 0,
                },
                0,
                "count",
                0,
                "cultural_context_record",
                [],
            ),
            metric_case(
                "anti_capture_policy_basic",
                "anti_capture_policy_count",
                "AntiCapturePolicyCount",
                {
                    "published_anti_capture_policy_count": 5,
                },
                {
                    "published_anti_capture_policy_count": 5,
                },
                0,
                "count",
                5,
                "anti_capture_governance_policy",
                ["policy-1"],
            ),
            metric_case(
                "anti_capture_policy_zero",
                "anti_capture_policy_count",
                "AntiCapturePolicyCount",
                {
                    "published_anti_capture_policy_count": 0,
                },
                {
                    "published_anti_capture_policy_count": 0,
                },
                0,
                "count",
                0,
                "anti_capture_governance_policy",
                [],
            ),
            metric_case(
                "federation_protocol_basic",
                "federation_protocol_count",
                "FederationProtocolCount",
                {
                    "published_federation_protocol_count": 3,
                },
                {
                    "published_federation_protocol_count": 3,
                },
                0,
                "count",
                3,
                "federation_protocol",
                ["protocol-1"],
            ),
            metric_case(
                "federation_protocol_zero",
                "federation_protocol_count",
                "FederationProtocolCount",
                {
                    "published_federation_protocol_count": 0,
                },
                {
                    "published_federation_protocol_count": 0,
                },
                0,
                "count",
                0,
                "federation_protocol",
                [],
            ),
            metric_case(
                "mutual_aid_support_basic",
                "mutual_aid_support_count",
                "MutualAidSupportCount",
                {
                    "public_mutual_aid_commitment_count": 7,
                },
                {
                    "public_mutual_aid_commitment_count": 7,
                },
                0,
                "count",
                7,
                "federation_protocol",
                ["protocol-1"],
            ),
            metric_case(
                "mutual_aid_support_zero",
                "mutual_aid_support_count",
                "MutualAidSupportCount",
                {
                    "public_mutual_aid_commitment_count": 0,
                },
                {
                    "public_mutual_aid_commitment_count": 0,
                },
                0,
                "count",
                0,
                "federation_protocol",
                [],
            ),
            metric_case(
                "redistribution_mechanism_basic",
                "redistribution_mechanism_count",
                "RedistributionMechanismCount",
                {
                    "published_redistribution_mechanism_count": 2,
                },
                {
                    "published_redistribution_mechanism_count": 2,
                },
                0,
                "count",
                2,
                "algorithmic_redistribution_mechanism",
                ["mechanism-1"],
            ),
            metric_case(
                "redistribution_mechanism_zero",
                "redistribution_mechanism_count",
                "RedistributionMechanismCount",
                {
                    "published_redistribution_mechanism_count": 0,
                },
                {
                    "published_redistribution_mechanism_count": 0,
                },
                0,
                "count",
                0,
                "algorithmic_redistribution_mechanism",
                [],
            ),
            metric_case(
                "participatory_signal_basic",
                "participatory_signal_experiment_count",
                "ParticipatorySignalExperimentCount",
                {
                    "published_participatory_signal_experiment_count": 4,
                },
                {
                    "published_participatory_signal_experiment_count": 4,
                },
                0,
                "count",
                4,
                "participatory_signal_experiment",
                ["experiment-1"],
            ),
            metric_case(
                "participatory_signal_zero",
                "participatory_signal_experiment_count",
                "ParticipatorySignalExperimentCount",
                {
                    "published_participatory_signal_experiment_count": 0,
                },
                {
                    "published_participatory_signal_experiment_count": 0,
                },
                0,
                "count",
                0,
                "participatory_signal_experiment",
                [],
            ),
            metric_case(
                "commons_redistribution_basic",
                "commons_redistribution_pct",
                "CommonsRedistribution",
                {
                    "commons_allocation_pct_hundredths": 2_500,
                },
                {
                    "commons_allocation_pct_hundredths": 2_500,
                },
                2,
                "percent",
                2_500,
                "commons_redistribution_policy",
                ["redistribution-1"],
            ),
            metric_case(
                "commons_redistribution_zero",
                "commons_redistribution_pct",
                "CommonsRedistribution",
                {
                    "commons_allocation_pct_hundredths": 0,
                },
                {
                    "commons_allocation_pct_hundredths": 0,
                },
                2,
                "percent",
                0,
                "commons_redistribution_policy",
                [],
            ),
            metric_case(
                "commons_redistribution_full",
                "commons_redistribution_pct",
                "CommonsRedistribution",
                {
                    "commons_allocation_pct_hundredths": 10_000,
                },
                {
                    "commons_allocation_pct_hundredths": 10_000,
                },
                2,
                "percent",
                10_000,
                "commons_redistribution_policy",
                [],
            ),
            metric_case(
                "operator_or_community_basic",
                "operator_or_community_allocation_pct",
                "OperatorOrCommunityAllocation",
                {
                    "operator_allocation_pct_hundredths": 2_500,
                    "local_cooperative_allocation_pct_hundredths": 1_500,
                },
                {
                    "operator_allocation_pct_hundredths": 2_500,
                    "local_cooperative_allocation_pct_hundredths": 1_500,
                },
                2,
                "percent",
                4_000,
                "commons_redistribution_policy",
                ["redistribution-1"],
            ),
            metric_case(
                "operator_or_community_zero",
                "operator_or_community_allocation_pct",
                "OperatorOrCommunityAllocation",
                {
                    "operator_allocation_pct_hundredths": 0,
                    "local_cooperative_allocation_pct_hundredths": 0,
                },
                {
                    "operator_allocation_pct_hundredths": 0,
                    "local_cooperative_allocation_pct_hundredths": 0,
                },
                2,
                "percent",
                0,
                "commons_redistribution_policy",
                [],
            ),
            metric_case(
                "operator_or_community_full",
                "operator_or_community_allocation_pct",
                "OperatorOrCommunityAllocation",
                {
                    "operator_allocation_pct_hundredths": 4_000,
                    "local_cooperative_allocation_pct_hundredths": 6_000,
                },
                {
                    "operator_allocation_pct_hundredths": 4_000,
                    "local_cooperative_allocation_pct_hundredths": 6_000,
                },
                2,
                "percent",
                10_000,
                "commons_redistribution_policy",
                [],
            ),
            metric_case(
                "operator_time_reclaimed_basic",
                "operator_time_reclaimed_hours",
                "OperatorTimeReclaimed",
                {
                    "baseline_hours_scaled": 100_000,
                    "observed_hours_scaled": 25_000,
                },
                {
                    "baseline_hours_scaled": 100_000,
                    "observed_hours_scaled": 25_000,
                },
                4,
                "hours",
                75_000,
                "time_liberation_observation",
                ["time-1"],
            ),
            metric_case(
                "operator_time_reclaimed_zero",
                "operator_time_reclaimed_hours",
                "OperatorTimeReclaimed",
                {
                    "baseline_hours_scaled": 10_000,
                    "observed_hours_scaled": 10_000,
                },
                {
                    "baseline_hours_scaled": 10_000,
                    "observed_hours_scaled": 10_000,
                },
                4,
                "hours",
                0,
                "time_liberation_observation",
                [],
            ),
            metric_case(
                "field_reporting_burden_basic",
                "field_reporting_burden_reduction_pct",
                "FieldReportingBurdenReduction",
                {
                    "baseline_hours_scaled": 100_000,
                    "observed_hours_scaled": 25_000,
                },
                {
                    "baseline_hours_scaled": 100_000,
                    "observed_hours_scaled": 25_000,
                },
                4,
                "percent",
                750_000,
                "time_liberation_observation",
                ["time-1"],
            ),
            metric_case(
                "field_reporting_burden_negative",
                "field_reporting_burden_reduction_pct",
                "FieldReportingBurdenReduction",
                {
                    "baseline_hours_scaled": 100_000,
                    "observed_hours_scaled": 200_000,
                },
                {
                    "baseline_hours_scaled": 100_000,
                    "observed_hours_scaled": 200_000,
                },
                4,
                "percent",
                -1_000_000,
                "time_liberation_observation",
                [],
            ),
            metric_case(
                "field_reporting_burden_zero",
                "field_reporting_burden_reduction_pct",
                "FieldReportingBurdenReduction",
                {
                    "baseline_hours_scaled": 100_000,
                    "observed_hours_scaled": 100_000,
                },
                {
                    "baseline_hours_scaled": 100_000,
                    "observed_hours_scaled": 100_000,
                },
                4,
                "percent",
                0,
                "time_liberation_observation",
                [],
            ),
            metric_case(
                "field_reporting_burden_repeating",
                "field_reporting_burden_reduction_pct",
                "FieldReportingBurdenReduction",
                {
                    "baseline_hours_scaled": 30_000,
                    "observed_hours_scaled": 10_000,
                },
                {
                    "baseline_hours_scaled": 30_000,
                    "observed_hours_scaled": 10_000,
                },
                4,
                "percent",
                666_667,
                "time_liberation_observation",
                [],
            ),
            metric_case(
                "aligned_capital_basic",
                "aligned_capital_share_pct",
                "AlignedCapitalShare",
                {
                    "aligned_or_conditional_assessment_count": 3,
                    "total_assessment_count": 4,
                },
                {
                    "aligned_or_conditional_assessment_count": 3,
                    "total_assessment_count": 4,
                },
                2,
                "percent",
                7_500,
                "capital_alignment_assessment",
                ["assessment-1"],
            ),
            metric_case(
                "aligned_capital_half_even_down",
                "aligned_capital_share_pct",
                "AlignedCapitalShare",
                {
                    "aligned_or_conditional_assessment_count": 1,
                    "total_assessment_count": 32,
                },
                {
                    "aligned_or_conditional_assessment_count": 1,
                    "total_assessment_count": 32,
                },
                2,
                "percent",
                312,
                "capital_alignment_assessment",
                [],
            ),
            metric_case(
                "aligned_capital_half_even_up",
                "aligned_capital_share_pct",
                "AlignedCapitalShare",
                {
                    "aligned_or_conditional_assessment_count": 3,
                    "total_assessment_count": 32,
                },
                {
                    "aligned_or_conditional_assessment_count": 3,
                    "total_assessment_count": 32,
                },
                2,
                "percent",
                938,
                "capital_alignment_assessment",
                [],
            ),
            metric_case(
                "aligned_capital_full",
                "aligned_capital_share_pct",
                "AlignedCapitalShare",
                {
                    "aligned_or_conditional_assessment_count": 4,
                    "total_assessment_count": 4,
                },
                {
                    "aligned_or_conditional_assessment_count": 4,
                    "total_assessment_count": 4,
                },
                2,
                "percent",
                10_000,
                "capital_alignment_assessment",
                [],
            ),
            metric_case(
                "extractive_capital_risk_basic",
                "extractive_capital_risk_count",
                "ExtractiveCapitalRiskCount",
                {
                    "published_extractive_capital_risk_count": 2,
                },
                {
                    "published_extractive_capital_risk_count": 2,
                },
                0,
                "count",
                2,
                "capital_alignment_assessment",
                ["assessment-1"],
            ),
            metric_case(
                "extractive_capital_risk_zero",
                "extractive_capital_risk_count",
                "ExtractiveCapitalRiskCount",
                {
                    "published_extractive_capital_risk_count": 0,
                },
                {
                    "published_extractive_capital_risk_count": 0,
                },
                0,
                "count",
                0,
                "capital_alignment_assessment",
                [],
            ),
            metric_case(
                "governance_representation_basic",
                "governance_representation_coverage_pct",
                "GovernanceRepresentationCoverage",
                {
                    "represented_group_count": 3,
                    "target_group_count": 4,
                },
                {
                    "represented_group_count": 3,
                    "target_group_count": 4,
                },
                2,
                "percent",
                7_500,
                "governance_inclusion_observation",
                ["inclusion-1"],
            ),
            metric_case(
                "governance_representation_half_even_down",
                "governance_representation_coverage_pct",
                "GovernanceRepresentationCoverage",
                {
                    "represented_group_count": 1,
                    "target_group_count": 32,
                },
                {
                    "represented_group_count": 1,
                    "target_group_count": 32,
                },
                2,
                "percent",
                312,
                "governance_inclusion_observation",
                [],
            ),
            metric_case(
                "governance_representation_half_even_up",
                "governance_representation_coverage_pct",
                "GovernanceRepresentationCoverage",
                {
                    "represented_group_count": 3,
                    "target_group_count": 32,
                },
                {
                    "represented_group_count": 3,
                    "target_group_count": 32,
                },
                2,
                "percent",
                938,
                "governance_inclusion_observation",
                [],
            ),
            metric_case(
                "governance_representation_full",
                "governance_representation_coverage_pct",
                "GovernanceRepresentationCoverage",
                {
                    "represented_group_count": 5,
                    "target_group_count": 5,
                },
                {
                    "represented_group_count": 5,
                    "target_group_count": 5,
                },
                2,
                "percent",
                10_000,
                "governance_inclusion_observation",
                [],
            ),
            metric_case(
                "land_stewardship_basic",
                "land_stewardship_commitment_count",
                "LandStewardshipCommitmentCount",
                {
                    "published_land_stewardship_commitment_count": 5,
                },
                {
                    "published_land_stewardship_commitment_count": 5,
                },
                0,
                "count",
                5,
                "land_stewardship_commitment",
                ["commitment-1"],
            ),
            metric_case(
                "land_stewardship_zero",
                "land_stewardship_commitment_count",
                "LandStewardshipCommitmentCount",
                {
                    "published_land_stewardship_commitment_count": 0,
                },
                {
                    "published_land_stewardship_commitment_count": 0,
                },
                0,
                "count",
                0,
                "land_stewardship_commitment",
                [],
            ),
            metric_case(
                "ebf_air_quality_basic",
                "ebf_air_quality_score",
                "EbfAirQuality",
                {
                 "normalized_score_tenths": 85
                },
                {
                 "normalized_score_tenths": 85
                },
                1,
                "score_0_10",
                85,
                "ebf_score",
                ["ebf-1"],
            ),
            metric_case(
                "ebf_air_quality_zero",
                "ebf_air_quality_score",
                "EbfAirQuality",
                {
                 "normalized_score_tenths": 0
                },
                {
                 "normalized_score_tenths": 0
                },
                1,
                "score_0_10",
                0,
                "ebf_score",
                [],
            ),
            metric_case(
                "ebf_water_management_basic",
                "ebf_water_management_score",
                "EbfWaterManagement",
                {
                 "normalized_score_tenths": 72
                },
                {
                 "normalized_score_tenths": 72
                },
                1,
                "score_0_10",
                72,
                "ebf_score",
                ["ebf-1"],
            ),
            metric_case(
                "ebf_water_management_zero",
                "ebf_water_management_score",
                "EbfWaterManagement",
                {
                 "normalized_score_tenths": 0
                },
                {
                 "normalized_score_tenths": 0
                },
                1,
                "score_0_10",
                0,
                "ebf_score",
                [],
            ),
            metric_case(
                "ebf_soil_health_basic",
                "ebf_soil_health_score",
                "EbfSoilHealth",
                {
                 "normalized_score_tenths": 68
                },
                {
                 "normalized_score_tenths": 68
                },
                1,
                "score_0_10",
                68,
                "ebf_score",
                ["ebf-1"],
            ),
            metric_case(
                "ebf_soil_health_zero",
                "ebf_soil_health_score",
                "EbfSoilHealth",
                {
                 "normalized_score_tenths": 0
                },
                {
                 "normalized_score_tenths": 0
                },
                1,
                "score_0_10",
                0,
                "ebf_score",
                [],
            ),
            metric_case(
                "ebf_biodiversity_basic",
                "ebf_biodiversity_score",
                "EbfBiodiversity",
                {
                 "normalized_score_tenths": 91
                },
                {
                 "normalized_score_tenths": 91
                },
                1,
                "score_0_10",
                91,
                "ebf_score",
                ["ebf-1"],
            ),
            metric_case(
                "ebf_biodiversity_zero",
                "ebf_biodiversity_score",
                "EbfBiodiversity",
                {
                 "normalized_score_tenths": 0
                },
                {
                 "normalized_score_tenths": 0
                },
                1,
                "score_0_10",
                0,
                "ebf_score",
                [],
            ),
            metric_case(
                "ebf_carbon_sequestration_basic",
                "ebf_carbon_sequestration_score",
                "EbfCarbonSequestration",
                {
                 "normalized_score_tenths": 44
                },
                {
                 "normalized_score_tenths": 44
                },
                1,
                "score_0_10",
                44,
                "ebf_score",
                ["ebf-1"],
            ),
            metric_case(
                "ebf_carbon_sequestration_zero",
                "ebf_carbon_sequestration_score",
                "EbfCarbonSequestration",
                {
                 "normalized_score_tenths": 0
                },
                {
                 "normalized_score_tenths": 0
                },
                1,
                "score_0_10",
                0,
                "ebf_score",
                [],
            ),
            metric_case(
                "ebf_equity_community_basic",
                "ebf_equity_community_score",
                "EbfEquityCommunity",
                {
                 "normalized_score_tenths": 80
                },
                {
                 "normalized_score_tenths": 80
                },
                1,
                "score_0_10",
                80,
                "ebf_score",
                ["ebf-1"],
            ),
            metric_case(
                "ebf_equity_community_zero",
                "ebf_equity_community_score",
                "EbfEquityCommunity",
                {
                 "normalized_score_tenths": 0
                },
                {
                 "normalized_score_tenths": 0
                },
                1,
                "score_0_10",
                0,
                "ebf_score",
                [],
            ),
            metric_case(
                "ebf_implementation_quality_basic",
                "ebf_implementation_quality_score",
                "EbfImplementationQuality",
                {
                 "normalized_score_tenths": 77
                },
                {
                 "normalized_score_tenths": 77
                },
                1,
                "score_0_10",
                77,
                "ebf_score",
                ["ebf-1"],
            ),
            metric_case(
                "ebf_implementation_quality_zero",
                "ebf_implementation_quality_score",
                "EbfImplementationQuality",
                {
                 "normalized_score_tenths": 0
                },
                {
                 "normalized_score_tenths": 0
                },
                1,
                "score_0_10",
                0,
                "ebf_score",
                [],
            ),
            metric_case(
                "ebf_overall_basic",
                "ebf_overall_score",
                "EbfOverall",
                {
                 "overall_score_tenths": 74
                },
                {
                 "overall_score_tenths": 74
                },
                1,
                "score_0_10",
                74,
                "ebf_scorecard",
                ["scorecard-1"],
            ),
            metric_case(
                "ebf_overall_zero",
                "ebf_overall_score",
                "EbfOverall",
                {
                 "overall_score_tenths": 0
                },
                {
                 "overall_score_tenths": 0
                },
                1,
                "score_0_10",
                0,
                "ebf_scorecard",
                [],
            ),
            metric_case(
                "benefit_distribution_basic",
                "benefit_distribution_transparency",
                "BenefitDistributionTransparency",
                {
                 "normalized_score_tenths": 55
                },
                {
                 "normalized_score_tenths": 55
                },
                1,
                "score_0_10",
                55,
                "score_observation",
                ["score-1"],
            ),
            metric_case(
                "benefit_distribution_zero",
                "benefit_distribution_transparency",
                "BenefitDistributionTransparency",
                {
                 "normalized_score_tenths": 0
                },
                {
                 "normalized_score_tenths": 0
                },
                1,
                "score_0_10",
                0,
                "score_observation",
                [],
            ),
            metric_case(
                "community_trust_basic",
                "community_trust_signal",
                "CommunityTrustSignal",
                {
                 "normalized_score_tenths": 63
                },
                {
                 "normalized_score_tenths": 63
                },
                1,
                "score_0_10",
                63,
                "score_observation",
                ["score-1"],
            ),
            metric_case(
                "community_trust_zero",
                "community_trust_signal",
                "CommunityTrustSignal",
                {
                 "normalized_score_tenths": 0
                },
                {
                 "normalized_score_tenths": 0
                },
                1,
                "score_0_10",
                0,
                "score_observation",
                [],
            ),
            metric_case(
                "operator_capability_basic",
                "operator_capability_score",
                "OperatorCapabilityScore",
                {
                 "normalized_score_tenths": 72
                },
                {
                 "normalized_score_tenths": 72
                },
                1,
                "score_0_10",
                72,
                "score_observation",
                ["score-1"],
            ),
            metric_case(
                "operator_capability_zero",
                "operator_capability_score",
                "OperatorCapabilityScore",
                {
                 "normalized_score_tenths": 0
                },
                {
                 "normalized_score_tenths": 0
                },
                1,
                "score_0_10",
                0,
                "score_observation",
                [],
            ),
            metric_case(
                "worker_safety_signal_basic",
                "worker_safety_signal",
                "WorkerSafetySignal",
                {
                 "normalized_score_tenths": 81
                },
                {
                 "normalized_score_tenths": 81
                },
                1,
                "score_0_10",
                81,
                "score_observation",
                ["score-1"],
            ),
            metric_case(
                "worker_safety_signal_zero",
                "worker_safety_signal",
                "WorkerSafetySignal",
                {
                 "normalized_score_tenths": 0
                },
                {
                 "normalized_score_tenths": 0
                },
                1,
                "score_0_10",
                0,
                "score_observation",
                [],
            ),
            metric_case(
                "scaling_readiness_basic",
                "scaling_readiness_score",
                "ScalingReadinessScore",
                {
                 "normalized_score_tenths": 47
                },
                {
                 "normalized_score_tenths": 47
                },
                1,
                "score_0_10",
                47,
                "score_observation",
                ["score-1"],
            ),
            metric_case(
                "scaling_readiness_zero",
                "scaling_readiness_score",
                "ScalingReadinessScore",
                {
                 "normalized_score_tenths": 0
                },
                {
                 "normalized_score_tenths": 0
                },
                1,
                "score_0_10",
                0,
                "score_observation",
                [],
            ),
            metric_case(
                "capital_provider_utility_basic",
                "capital_provider_utility_score",
                "CapitalProviderUtilityScore",
                {
                 "normalized_score_tenths": 90
                },
                {
                 "normalized_score_tenths": 90
                },
                1,
                "score_0_10",
                90,
                "score_observation",
                ["score-1"],
            ),
            metric_case(
                "capital_provider_utility_zero",
                "capital_provider_utility_score",
                "CapitalProviderUtilityScore",
                {
                 "normalized_score_tenths": 0
                },
                {
                 "normalized_score_tenths": 0
                },
                1,
                "score_0_10",
                0,
                "score_observation",
                [],
            ),
            metric_case(
                "gnh_alignment_basic",
                "gnh_alignment_score",
                "GnhAlignmentScore",
                {
                 "normalized_score_tenths": 82
                },
                {
                 "normalized_score_tenths": 82
                },
                1,
                "score_0_10",
                82,
                "gnh_source",
                ["gnh-1"],
            ),
            metric_case(
                "gnh_alignment_zero",
                "gnh_alignment_score",
                "GnhAlignmentScore",
                {
                 "normalized_score_tenths": 0
                },
                {
                 "normalized_score_tenths": 0
                },
                1,
                "score_0_10",
                0,
                "gnh_source",
                [],
            ),
            metric_case(
                "foundational_wellbeing_basic",
                "foundational_wellbeing_score",
                "FoundationalWellbeingScore",
                {
                 "normalized_score_tenths": 74
                },
                {
                 "normalized_score_tenths": 74
                },
                1,
                "score_0_10",
                74,
                "gnh_source",
                ["gnh-1"],
            ),
            metric_case(
                "foundational_wellbeing_zero",
                "foundational_wellbeing_score",
                "FoundationalWellbeingScore",
                {
                 "normalized_score_tenths": 0
                },
                {
                 "normalized_score_tenths": 0
                },
                1,
                "score_0_10",
                0,
                "gnh_source",
                [],
            ),
            metric_case(
                "peace_and_safety_signal_basic",
                "peace_and_safety_signal",
                "PeaceAndSafetySignal",
                {
                 "normalized_score_tenths": 68
                },
                {
                 "normalized_score_tenths": 68
                },
                1,
                "score_0_10",
                68,
                "gnh_source",
                ["gnh-1"],
            ),
            metric_case(
                "peace_and_safety_signal_zero",
                "peace_and_safety_signal",
                "PeaceAndSafetySignal",
                {
                 "normalized_score_tenths": 0
                },
                {
                 "normalized_score_tenths": 0
                },
                1,
                "score_0_10",
                0,
                "gnh_source",
                [],
            ),
            metric_case(
                "cultural_preservation_basic",
                "cultural_preservation_activity_count",
                "CulturalPreservationActivityCount",
                {
                 "published_cultural_preservation_plan_count": 5
                },
                {
                 "published_cultural_preservation_plan_count": 5
                },
                0,
                "count",
                5,
                "gnh_source",
                ["gnh-1"],
            ),
            metric_case(
                "cultural_preservation_zero",
                "cultural_preservation_activity_count",
                "CulturalPreservationActivityCount",
                {
                 "published_cultural_preservation_plan_count": 0
                },
                {
                 "published_cultural_preservation_plan_count": 0
                },
                0,
                "count",
                0,
                "gnh_source",
                [],
            ),
            metric_case(
                "local_language_access_basic",
                "local_language_access_coverage_pct",
                "LocalLanguageAccessCoverage",
                {
                 "local_language_accessible_workflows": 3,
                 "target_workflows": 8
                },
                {
                 "local_language_accessible_workflows": 3,
                 "target_workflows": 8
                },
                2,
                "percent",
                3750,
                "gnh_source",
                ["gnh-1"],
            ),
            metric_case(
                "local_language_access_zero",
                "local_language_access_coverage_pct",
                "LocalLanguageAccessCoverage",
                {
                 "local_language_accessible_workflows": 0,
                 "target_workflows": 10
                },
                {
                 "local_language_accessible_workflows": 0,
                 "target_workflows": 10
                },
                2,
                "percent",
                0,
                "gnh_source",
                [],
            ),
            metric_case(
                "renewable_energy_share_basic",
                "renewable_energy_share_pct",
                "RenewableEnergyShare",
                {
                 "renewable_kwh": 1,
                 "total_energy_kwh": 3
                },
                {
                 "renewable_kwh": 1,
                 "total_energy_kwh": 3
                },
                2,
                "percent",
                3333,
                "gnh_source",
                ["gnh-1"],
            ),
            metric_case(
                "renewable_energy_share_zero",
                "renewable_energy_share_pct",
                "RenewableEnergyShare",
                {
                 "renewable_kwh": 0,
                 "total_energy_kwh": 10
                },
                {
                 "renewable_kwh": 0,
                 "total_energy_kwh": 10
                },
                2,
                "percent",
                0,
                "gnh_source",
                [],
            ),
            metric_case(
                "vulnerable_group_access_basic",
                "vulnerable_group_access_coverage_pct",
                "VulnerableGroupAccessCoverage",
                {
                 "addressed_access_barriers": 7,
                 "identified_access_barriers": 9
                },
                {
                 "addressed_access_barriers": 7,
                 "identified_access_barriers": 9
                },
                2,
                "percent",
                7778,
                "gnh_source",
                ["gnh-1"],
            ),
            metric_case(
                "vulnerable_group_access_zero",
                "vulnerable_group_access_coverage_pct",
                "VulnerableGroupAccessCoverage",
                {
                 "addressed_access_barriers": 0,
                 "identified_access_barriers": 10
                },
                {
                 "addressed_access_barriers": 0,
                 "identified_access_barriers": 10
                },
                2,
                "percent",
                0,
                "gnh_source",
                [],
            ),
            metric_case(
                "tree_survival_basic",
                "tree_survival_rate_pct",
                "TreeSurvivalRate",
                {
                 "trees_surviving_count": 7,
                 "trees_planted_count": 9
                },
                {
                 "trees_surviving_count": 7,
                 "trees_planted_count": 9
                },
                2,
                "percent",
                7778,
                "regenerative_outcome",
                ["regen-1"],
            ),
            metric_case(
                "tree_survival_zero",
                "tree_survival_rate_pct",
                "TreeSurvivalRate",
                {
                 "trees_surviving_count": 0,
                 "trees_planted_count": 10
                },
                {
                 "trees_surviving_count": 0,
                 "trees_planted_count": 10
                },
                2,
                "percent",
                0,
                "regenerative_outcome",
                [],
            ),
            metric_case(
                "community_governance_participation_basic",
                "community_governance_participation_pct",
                "CommunityGovernanceParticipation",
                {
                 "represented_groups": 3,
                 "target_groups": 8
                },
                {
                 "represented_groups": 3,
                 "target_groups": 8
                },
                2,
                "percent",
                3750,
                "regenerative_outcome",
                ["regen-1"],
            ),
            metric_case(
                "community_governance_participation_zero",
                "community_governance_participation_pct",
                "CommunityGovernanceParticipation",
                {
                 "represented_groups": 0,
                 "target_groups": 10
                },
                {
                 "represented_groups": 0,
                 "target_groups": 10
                },
                2,
                "percent",
                0,
                "regenerative_outcome",
                [],
            ),
            metric_case(
                "adaptive_stewardship_completion_basic",
                "adaptive_stewardship_action_completion_pct",
                "AdaptiveStewardshipActionCompletion",
                {
                 "completed_corrective_actions": 5,
                 "corrective_actions": 8
                },
                {
                 "completed_corrective_actions": 5,
                 "corrective_actions": 8
                },
                2,
                "percent",
                6250,
                "regenerative_outcome",
                ["regen-1"],
            ),
            metric_case(
                "adaptive_stewardship_completion_zero",
                "adaptive_stewardship_action_completion_pct",
                "AdaptiveStewardshipActionCompletion",
                {
                 "completed_corrective_actions": 0,
                 "corrective_actions": 10
                },
                {
                 "completed_corrective_actions": 0,
                 "corrective_actions": 10
                },
                2,
                "percent",
                0,
                "regenerative_outcome",
                [],
            ),
            metric_case(
                "replication_readiness_basic",
                "replication_readiness_score",
                "ReplicationReadinessScore",
                {
                 "normalized_score_tenths": 77
                },
                {
                 "normalized_score_tenths": 77
                },
                1,
                "score_0_10",
                77,
                "regenerative_outcome",
                ["regen-1"],
            ),
            metric_case(
                "replication_readiness_zero",
                "replication_readiness_score",
                "ReplicationReadinessScore",
                {
                 "normalized_score_tenths": 0
                },
                {
                 "normalized_score_tenths": 0
                },
                1,
                "score_0_10",
                0,
                "regenerative_outcome",
                [],
            ),
            metric_case(
                "hectares_restored_basic",
                "hectares_restored",
                "HectaresRestored",
                {
                 "hectares_restored_scaled": 13838
                },
                {
                 "hectares_restored_scaled": 13838
                },
                4,
                "hectares",
                13838,
                "regenerative_outcome",
                ["regen-1"],
            ),
            metric_case(
                "hectares_restored_zero",
                "hectares_restored",
                "HectaresRestored",
                {
                 "hectares_restored_scaled": 0
                },
                {
                 "hectares_restored_scaled": 0
                },
                4,
                "hectares",
                0,
                "regenerative_outcome",
                [],
            ),
            metric_case(
                "ecological_interaction_basic",
                "ecological_interaction_count",
                "EcologicalInteractionCount",
                {
                 "published_ecological_interaction_count": 5
                },
                {
                 "published_ecological_interaction_count": 5
                },
                0,
                "count",
                5,
                "ecological_modeling",
                ["eco-1"],
            ),
            metric_case(
                "ecological_interaction_zero",
                "ecological_interaction_count",
                "EcologicalInteractionCount",
                {
                 "published_ecological_interaction_count": 0
                },
                {
                 "published_ecological_interaction_count": 0
                },
                0,
                "count",
                0,
                "ecological_modeling",
                [],
            ),
            metric_case(
                "trophic_balance_basic",
                "trophic_balance_index",
                "TrophicBalance",
                {
                 "mutualism_count": 3,
                 "competition_count": 5
                },
                {
                 "mutualism_count": 3,
                 "competition_count": 5
                },
                4,
                "ratio",
                3750,
                "ecological_modeling",
                ["eco-1"],
            ),
            metric_case(
                "trophic_balance_zero",
                "trophic_balance_index",
                "TrophicBalance",
                {
                 "mutualism_count": 0,
                 "competition_count": 5
                },
                {
                 "mutualism_count": 0,
                 "competition_count": 5
                },
                4,
                "ratio",
                0,
                "ecological_modeling",
                [],
            ),
            metric_case(
                "energy_flow_efficiency_basic",
                "energy_flow_efficiency_pct",
                "EnergyFlowEfficiency",
                {
                 "total_conversion_efficiency_pct_hundredths": 1687,
                 "measurement_count": 3
                },
                {
                 "total_conversion_efficiency_pct_hundredths": 1687,
                 "measurement_count": 3
                },
                2,
                "percent",
                562,
                "ecological_modeling",
                ["eco-1"],
            ),
            metric_case(
                "energy_flow_efficiency_zero",
                "energy_flow_efficiency_pct",
                "EnergyFlowEfficiency",
                {
                 "total_conversion_efficiency_pct_hundredths": 0,
                 "measurement_count": 1
                },
                {
                 "total_conversion_efficiency_pct_hundredths": 0,
                 "measurement_count": 1
                },
                2,
                "percent",
                0,
                "ecological_modeling",
                [],
            ),
            metric_case(
                "population_stability_basic",
                "population_stability_index",
                "PopulationStability",
                {
                 "population_stddev_scaled": 1500000,
                 "population_mean_scaled": 12000000
                },
                {
                 "population_stddev_scaled": 1500000,
                 "population_mean_scaled": 12000000
                },
                4,
                "index",
                1250,
                "ecological_modeling",
                ["eco-1"],
            ),
            metric_case(
                "population_stability_zero",
                "population_stability_index",
                "PopulationStability",
                {
                 "population_stddev_scaled": 0,
                 "population_mean_scaled": 10000
                },
                {
                 "population_stddev_scaled": 0,
                 "population_mean_scaled": 10000
                },
                4,
                "index",
                0,
                "ecological_modeling",
                [],
            ),
            metric_case(
                "pest_outbreak_basic",
                "pest_outbreak_probability",
                "PestOutbreakProbability",
                {
                 "total_outbreak_probability_pct_hundredths": 11500,
                 "observation_count": 3
                },
                {
                 "total_outbreak_probability_pct_hundredths": 11500,
                 "observation_count": 3
                },
                2,
                "percent",
                3833,
                "ecological_modeling_v2",
                ["eco-v2-1"],
            ),
            metric_case(
                "pest_outbreak_zero",
                "pest_outbreak_probability",
                "PestOutbreakProbability",
                {
                 "total_outbreak_probability_pct_hundredths": 0,
                 "observation_count": 1
                },
                {
                 "total_outbreak_probability_pct_hundredths": 0,
                 "observation_count": 1
                },
                2,
                "percent",
                0,
                "ecological_modeling_v2",
                [],
            ),
            metric_case(
                "biocontrol_effectiveness_basic",
                "biocontrol_effectiveness_pct",
                "BiocontrolEffectiveness",
                {
                 "total_pest_reduction_pct_hundredths": 11000,
                 "release_count": 2
                },
                {
                 "total_pest_reduction_pct_hundredths": 11000,
                 "release_count": 2
                },
                2,
                "percent",
                5500,
                "ecological_modeling_v2",
                ["eco-v2-1"],
            ),
            metric_case(
                "biocontrol_effectiveness_zero",
                "biocontrol_effectiveness_pct",
                "BiocontrolEffectiveness",
                {
                 "total_pest_reduction_pct_hundredths": 0,
                 "release_count": 1
                },
                {
                 "total_pest_reduction_pct_hundredths": 0,
                 "release_count": 1
                },
                2,
                "percent",
                0,
                "ecological_modeling_v2",
                [],
            ),
            metric_case(
                "labor_efficiency_basic",
                "labor_efficiency_kg_per_hour",
                "LaborEfficiency",
                {
                 "total_harvest_kg_hundredths": 123400,
                 "total_labor_hours_hundredths": 10000
                },
                {
                 "total_harvest_kg_hundredths": 123400,
                 "total_labor_hours_hundredths": 10000
                },
                4,
                "kg_per_hour",
                123400,
                "ecological_modeling_v2",
                ["eco-v2-1"],
            ),
            metric_case(
                "labor_efficiency_zero",
                "labor_efficiency_kg_per_hour",
                "LaborEfficiency",
                {
                 "total_harvest_kg_hundredths": 0,
                 "total_labor_hours_hundredths": 10000
                },
                {
                 "total_harvest_kg_hundredths": 0,
                 "total_labor_hours_hundredths": 10000
                },
                4,
                "kg_per_hour",
                0,
                "ecological_modeling_v2",
                [],
            ),
            metric_case(
                "resource_intensity_basic",
                "resource_intensity_index",
                "ResourceIntensity",
                {
                 "total_energy_kwh_scaled": 450000,
                 "total_water_liters_scaled": 150000000,
                 "total_harvest_kg_scaled": 10000000
                },
                {
                 "total_energy_kwh_scaled": 450000,
                 "total_water_liters_scaled": 150000000,
                 "total_harvest_kg_scaled": 10000000
                },
                4,
                "index",
                600,
                "ecological_modeling_v2",
                ["eco-v2-1"],
            ),
            metric_case(
                "resource_intensity_zero",
                "resource_intensity_index",
                "ResourceIntensity",
                {
                 "total_energy_kwh_scaled": 0,
                 "total_water_liters_scaled": 0,
                 "total_harvest_kg_scaled": 10000
                },
                {
                 "total_energy_kwh_scaled": 0,
                 "total_water_liters_scaled": 0,
                 "total_harvest_kg_scaled": 10000
                },
                4,
                "index",
                0,
                "ecological_modeling_v2",
                [],
            ),
            metric_case(
                "yield_delta_basic",
                "yield_delta_kg",
                "YieldDelta",
                {
                 "actual_yield_kg_scaled": 1250000,
                 "expected_yield_kg_scaled": 1000000
                },
                {
                 "actual_yield_kg_scaled": 1250000,
                 "expected_yield_kg_scaled": 1000000
                },
                4,
                "kg",
                250000,
                "gap_closures",
                ["gap-closure-1"],
            ),
            metric_case(
                "yield_delta_zero",
                "yield_delta_kg",
                "YieldDelta",
                {
                 "actual_yield_kg_scaled": 1000000,
                 "expected_yield_kg_scaled": 1000000
                },
                {
                 "actual_yield_kg_scaled": 1000000,
                 "expected_yield_kg_scaled": 1000000
                },
                4,
                "kg",
                0,
                "gap_closures",
                [],
            ),
            metric_case(
                "yield_delta_negative",
                "yield_delta_kg",
                "YieldDelta",
                {
                 "actual_yield_kg_scaled": 500000,
                 "expected_yield_kg_scaled": 750000
                },
                {
                 "actual_yield_kg_scaled": 500000,
                 "expected_yield_kg_scaled": 750000
                },
                4,
                "kg",
                -250000,
                "gap_closures",
                [],
            ),
            metric_case(
                "species_richness_basic",
                "species_richness_per_ha",
                "SpeciesRichness",
                {
                 "distinct_species_count": 10,
                 "total_plot_area_hectares_scaled": 25000
                },
                {
                 "distinct_species_count": 10,
                 "total_plot_area_hectares_scaled": 25000
                },
                2,
                "species_per_ha",
                400,
                "gap_closures",
                ["gap-closure-1"],
            ),
            metric_case(
                "species_richness_zero",
                "species_richness_per_ha",
                "SpeciesRichness",
                {
                 "distinct_species_count": 0,
                 "total_plot_area_hectares_scaled": 25000
                },
                {
                 "distinct_species_count": 0,
                 "total_plot_area_hectares_scaled": 25000
                },
                2,
                "species_per_ha",
                0,
                "gap_closures",
                [],
            ),
            metric_case(
                "species_richness_half_even_down",
                "species_richness_per_ha",
                "SpeciesRichness",
                {
                 "distinct_species_count": 1,
                 "total_plot_area_hectares_scaled": 16000
                },
                {
                 "distinct_species_count": 1,
                 "total_plot_area_hectares_scaled": 16000
                },
                2,
                "species_per_ha",
                62,
                "gap_closures",
                [],
            ),
            metric_case(
                "species_richness_half_even_up",
                "species_richness_per_ha",
                "SpeciesRichness",
                {
                 "distinct_species_count": 3,
                 "total_plot_area_hectares_scaled": 16000
                },
                {
                 "distinct_species_count": 3,
                 "total_plot_area_hectares_scaled": 16000
                },
                2,
                "species_per_ha",
                188,
                "gap_closures",
                [],
            ),
            metric_case(
                "rainfall_irrigation_delta_basic",
                "rainfall_irrigation_delta_mm",
                "RainfallIrrigationDelta",
                {
                 "rainfall_mm_hundredths": 12000,
                 "irrigation_mm_hundredths": 5000
                },
                {
                 "rainfall_mm_hundredths": 12000,
                 "irrigation_mm_hundredths": 5000
                },
                2,
                "mm",
                7000,
                "gap_closures",
                ["gap-closure-1"],
            ),
            metric_case(
                "rainfall_irrigation_delta_zero",
                "rainfall_irrigation_delta_mm",
                "RainfallIrrigationDelta",
                {
                 "rainfall_mm_hundredths": 0,
                 "irrigation_mm_hundredths": 0
                },
                {
                 "rainfall_mm_hundredths": 0,
                 "irrigation_mm_hundredths": 0
                },
                2,
                "mm",
                0,
                "gap_closures",
                [],
            ),
            metric_case(
                "rainfall_irrigation_delta_negative",
                "rainfall_irrigation_delta_mm",
                "RainfallIrrigationDelta",
                {
                 "rainfall_mm_hundredths": 4000,
                 "irrigation_mm_hundredths": 8500
                },
                {
                 "rainfall_mm_hundredths": 4000,
                 "irrigation_mm_hundredths": 8500
                },
                2,
                "mm",
                -4500,
                "gap_closures",
                [],
            ),
            metric_case(
                "leaf_litter_basic",
                "leaf_litter_rate_kg_per_day",
                "LeafLitterRate",
                {
                 "total_litter_rate_kg_per_day_scaled": 25000,
                 "measurement_count": 2
                },
                {
                 "total_litter_rate_kg_per_day_scaled": 25000,
                 "measurement_count": 2
                },
                4,
                "kg_per_day",
                12500,
                "remaining_gaps",
                ["remaining-gaps-1"],
            ),
            metric_case(
                "leaf_litter_zero",
                "leaf_litter_rate_kg_per_day",
                "LeafLitterRate",
                {
                 "total_litter_rate_kg_per_day_scaled": 0,
                 "measurement_count": 2
                },
                {
                 "total_litter_rate_kg_per_day_scaled": 0,
                 "measurement_count": 2
                },
                4,
                "kg_per_day",
                0,
                "remaining_gaps",
                [],
            ),
            metric_case(
                "leaf_litter_half_even_down",
                "leaf_litter_rate_kg_per_day",
                "LeafLitterRate",
                {
                 "total_litter_rate_kg_per_day_scaled": 1,
                 "measurement_count": 2
                },
                {
                 "total_litter_rate_kg_per_day_scaled": 1,
                 "measurement_count": 2
                },
                4,
                "kg_per_day",
                0,
                "remaining_gaps",
                [],
            ),
            metric_case(
                "leaf_litter_half_even_up",
                "leaf_litter_rate_kg_per_day",
                "LeafLitterRate",
                {
                 "total_litter_rate_kg_per_day_scaled": 3,
                 "measurement_count": 2
                },
                {
                 "total_litter_rate_kg_per_day_scaled": 3,
                 "measurement_count": 2
                },
                4,
                "kg_per_day",
                2,
                "remaining_gaps",
                [],
            ),
            metric_case(
                "feed_conversion_basic",
                "feed_conversion_ratio",
                "FeedConversionRatio",
                {
                 "total_feed_kg_scaled": 8000000,
                 "total_weight_gain_kg_scaled": 2500000
                },
                {
                 "total_feed_kg_scaled": 8000000,
                 "total_weight_gain_kg_scaled": 2500000
                },
                4,
                "ratio",
                32000,
                "remaining_gaps",
                ["remaining-gaps-1"],
            ),
            metric_case(
                "feed_conversion_zero",
                "feed_conversion_ratio",
                "FeedConversionRatio",
                {
                 "total_feed_kg_scaled": 0,
                 "total_weight_gain_kg_scaled": 1000000
                },
                {
                 "total_feed_kg_scaled": 0,
                 "total_weight_gain_kg_scaled": 1000000
                },
                4,
                "ratio",
                0,
                "remaining_gaps",
                [],
            ),
            metric_case(
                "feed_conversion_half_even_down",
                "feed_conversion_ratio",
                "FeedConversionRatio",
                {
                 "total_feed_kg_scaled": 1,
                 "total_weight_gain_kg_scaled": 32
                },
                {
                 "total_feed_kg_scaled": 1,
                 "total_weight_gain_kg_scaled": 32
                },
                4,
                "ratio",
                312,
                "remaining_gaps",
                [],
            ),
            metric_case(
                "feed_conversion_half_even_up",
                "feed_conversion_ratio",
                "FeedConversionRatio",
                {
                 "total_feed_kg_scaled": 3,
                 "total_weight_gain_kg_scaled": 32
                },
                {
                 "total_feed_kg_scaled": 3,
                 "total_weight_gain_kg_scaled": 32
                },
                4,
                "ratio",
                938,
                "remaining_gaps",
                [],
            ),
            metric_case(
                "decomposition_basic",
                "decomposition_rate_pct_per_day",
                "DecompositionRate",
                {
                 "total_daily_rate_pct_hundredths": 500,
                 "measurement_count": 2
                },
                {
                 "total_daily_rate_pct_hundredths": 500,
                 "measurement_count": 2
                },
                2,
                "percentage_per_day",
                250,
                "remaining_gaps",
                ["remaining-gaps-1"],
            ),
            metric_case(
                "decomposition_zero",
                "decomposition_rate_pct_per_day",
                "DecompositionRate",
                {
                 "total_daily_rate_pct_hundredths": 0,
                 "measurement_count": 2
                },
                {
                 "total_daily_rate_pct_hundredths": 0,
                 "measurement_count": 2
                },
                2,
                "percentage_per_day",
                0,
                "remaining_gaps",
                [],
            ),
            metric_case(
                "decomposition_half_even_down",
                "decomposition_rate_pct_per_day",
                "DecompositionRate",
                {
                 "total_daily_rate_pct_hundredths": 1,
                 "measurement_count": 2
                },
                {
                 "total_daily_rate_pct_hundredths": 1,
                 "measurement_count": 2
                },
                2,
                "percentage_per_day",
                0,
                "remaining_gaps",
                [],
            ),
            metric_case(
                "decomposition_half_even_up",
                "decomposition_rate_pct_per_day",
                "DecompositionRate",
                {
                 "total_daily_rate_pct_hundredths": 3,
                 "measurement_count": 2
                },
                {
                 "total_daily_rate_pct_hundredths": 3,
                 "measurement_count": 2
                },
                2,
                "percentage_per_day",
                2,
                "remaining_gaps",
                [],
            ),
            metric_case(
                "predation_basic",
                "predation_rate_per_day",
                "PredationRate",
                {
                 "total_predation_count": 9,
                 "distinct_observation_date_count": 2
                },
                {
                 "total_predation_count": 9,
                 "distinct_observation_date_count": 2
                },
                4,
                "events_per_day",
                45000,
                "remaining_gaps",
                ["remaining-gaps-1"],
            ),
            metric_case(
                "predation_zero",
                "predation_rate_per_day",
                "PredationRate",
                {
                 "total_predation_count": 0,
                 "distinct_observation_date_count": 2
                },
                {
                 "total_predation_count": 0,
                 "distinct_observation_date_count": 2
                },
                4,
                "events_per_day",
                0,
                "remaining_gaps",
                [],
            ),
            metric_case(
                "token_rewards_basic",
                "token_rewards_per_epoch",
                "TokenRewardsPerEpoch",
                {
                 "total_token_amount_scaled": 1250000000
                },
                {
                 "total_token_amount_scaled": 1250000000
                },
                8,
                "token_amount",
                1250000000,
                "remaining_gaps",
                ["remaining-gaps-1"],
            ),
            metric_case(
                "token_rewards_zero",
                "token_rewards_per_epoch",
                "TokenRewardsPerEpoch",
                {
                 "total_token_amount_scaled": 0
                },
                {
                 "total_token_amount_scaled": 0
                },
                8,
                "token_amount",
                0,
                "remaining_gaps",
                [],
            ),
            metric_case(
                "reward_calibration_basic",
                "reward_calibration_score",
                "RewardCalibrationScore",
                {
                 "published_calibration_score_scaled": 8500
                },
                {
                 "published_calibration_score_scaled": 8500
                },
                4,
                "score_0_1",
                8500,
                "remaining_gaps",
                ["remaining-gaps-1"],
            ),
            metric_case(
                "reward_calibration_zero",
                "reward_calibration_score",
                "RewardCalibrationScore",
                {
                 "published_calibration_score_scaled": 0
                },
                {
                 "published_calibration_score_scaled": 0
                },
                4,
                "score_0_1",
                0,
                "remaining_gaps",
                [],
            ),
            metric_case(
                "organic_input_compliance_basic",
                "organic_input_compliance_pct",
                "OrganicInputCompliance",
                {
                 "organic_certified_input_count": 3,
                 "total_input_count": 4
                },
                {
                 "organic_certified_input_count": 3,
                 "total_input_count": 4
                },
                2,
                "percent",
                7500,
                "organic_tree_financial",
                ["organic-tree-financial-1"],
            ),
            metric_case(
                "organic_input_compliance_zero",
                "organic_input_compliance_pct",
                "OrganicInputCompliance",
                {
                 "organic_certified_input_count": 0,
                 "total_input_count": 4
                },
                {
                 "organic_certified_input_count": 0,
                 "total_input_count": 4
                },
                2,
                "percent",
                0,
                "organic_tree_financial",
                [],
            ),
            metric_case(
                "organic_input_compliance_half_even_down",
                "organic_input_compliance_pct",
                "OrganicInputCompliance",
                {
                 "organic_certified_input_count": 1,
                 "total_input_count": 32
                },
                {
                 "organic_certified_input_count": 1,
                 "total_input_count": 32
                },
                2,
                "percent",
                312,
                "organic_tree_financial",
                [],
            ),
            metric_case(
                "organic_input_compliance_half_even_up",
                "organic_input_compliance_pct",
                "OrganicInputCompliance",
                {
                 "organic_certified_input_count": 3,
                 "total_input_count": 32
                },
                {
                 "organic_certified_input_count": 3,
                 "total_input_count": 32
                },
                2,
                "percent",
                938,
                "organic_tree_financial",
                [],
            ),
            metric_case(
                "tree_density_basic",
                "tree_density_per_ha",
                "TreeDensity",
                {
                 "alive_tree_count": 25,
                 "total_plot_area_hectares_scaled": 50000
                },
                {
                 "alive_tree_count": 25,
                 "total_plot_area_hectares_scaled": 50000
                },
                2,
                "trees_per_hectare",
                500,
                "organic_tree_financial",
                ["organic-tree-financial-1"],
            ),
            metric_case(
                "tree_density_zero",
                "tree_density_per_ha",
                "TreeDensity",
                {
                 "alive_tree_count": 0,
                 "total_plot_area_hectares_scaled": 50000
                },
                {
                 "alive_tree_count": 0,
                 "total_plot_area_hectares_scaled": 50000
                },
                2,
                "trees_per_hectare",
                0,
                "organic_tree_financial",
                [],
            ),
            metric_case(
                "tree_density_half_even_down",
                "tree_density_per_ha",
                "TreeDensity",
                {
                 "alive_tree_count": 1,
                 "total_plot_area_hectares_scaled": 16000
                },
                {
                 "alive_tree_count": 1,
                 "total_plot_area_hectares_scaled": 16000
                },
                2,
                "trees_per_hectare",
                62,
                "organic_tree_financial",
                [],
            ),
            metric_case(
                "tree_density_half_even_up",
                "tree_density_per_ha",
                "TreeDensity",
                {
                 "alive_tree_count": 3,
                 "total_plot_area_hectares_scaled": 16000
                },
                {
                 "alive_tree_count": 3,
                 "total_plot_area_hectares_scaled": 16000
                },
                2,
                "trees_per_hectare",
                188,
                "organic_tree_financial",
                [],
            ),
            metric_case(
                "discount_rate_basic",
                "discount_rate_pct",
                "DiscountRate",
                {
                 "configured_discount_rate_pct_scaled": 80000
                },
                {
                 "configured_discount_rate_pct_scaled": 80000
                },
                4,
                "percent",
                80000,
                "organic_tree_financial",
                ["organic-tree-financial-1"],
            ),
            metric_case(
                "discount_rate_min",
                "discount_rate_pct",
                "DiscountRate",
                {
                 "configured_discount_rate_pct_scaled": 1
                },
                {
                 "configured_discount_rate_pct_scaled": 1
                },
                4,
                "percent",
                1,
                "organic_tree_financial",
                [],
            ),
            metric_case(
                "discount_rate_max",
                "discount_rate_pct",
                "DiscountRate",
                {
                 "configured_discount_rate_pct_scaled": 500000
                },
                {
                 "configured_discount_rate_pct_scaled": 500000
                },
                4,
                "percent",
                500000,
                "organic_tree_financial",
                [],
            ),
            metric_case(
                "water_use_efficiency_basic",
                "water_use_efficiency_kg_m3",
                "WaterUseEfficiency",
                {
                 "total_harvest_kg_scaled": 4000000,
                 "total_water_m3_scaled": 2000000
                },
                {
                 "total_harvest_kg_scaled": 4000000,
                 "total_water_m3_scaled": 2000000
                },
                4,
                "kg/m³",
                20000,
                "if_efficiency",
                ["if-efficiency-1"],
            ),
            metric_case(
                "water_use_efficiency_zero",
                "water_use_efficiency_kg_m3",
                "WaterUseEfficiency",
                {
                 "total_harvest_kg_scaled": 0,
                 "total_water_m3_scaled": 2000000
                },
                {
                 "total_harvest_kg_scaled": 0,
                 "total_water_m3_scaled": 2000000
                },
                4,
                "kg/m³",
                0,
                "if_efficiency",
                [],
            ),
            metric_case(
                "energy_use_efficiency_basic",
                "energy_use_efficiency_kg_kwh",
                "EnergyUseEfficiency",
                {
                 "total_harvest_kg_scaled": 4000000,
                 "total_energy_kwh_scaled": 2000000
                },
                {
                 "total_harvest_kg_scaled": 4000000,
                 "total_energy_kwh_scaled": 2000000
                },
                4,
                "kg/kWh",
                20000,
                "if_efficiency",
                ["if-efficiency-1"],
            ),
            metric_case(
                "energy_use_efficiency_zero",
                "energy_use_efficiency_kg_kwh",
                "EnergyUseEfficiency",
                {
                 "total_harvest_kg_scaled": 0,
                 "total_energy_kwh_scaled": 2000000
                },
                {
                 "total_harvest_kg_scaled": 0,
                 "total_energy_kwh_scaled": 2000000
                },
                4,
                "kg/kWh",
                0,
                "if_efficiency",
                [],
            ),
            metric_case(
                "fertilizer_use_efficiency_basic",
                "fertilizer_use_efficiency_kg_kg",
                "FertilizerUseEfficiency",
                {
                 "total_harvest_kg_scaled": 4000000,
                 "total_fertilizer_kg_scaled": 2000000
                },
                {
                 "total_harvest_kg_scaled": 4000000,
                 "total_fertilizer_kg_scaled": 2000000
                },
                4,
                "kg/kg",
                20000,
                "if_efficiency",
                ["if-efficiency-1"],
            ),
            metric_case(
                "fertilizer_use_efficiency_zero",
                "fertilizer_use_efficiency_kg_kg",
                "FertilizerUseEfficiency",
                {
                 "total_harvest_kg_scaled": 0,
                 "total_fertilizer_kg_scaled": 2000000
                },
                {
                 "total_harvest_kg_scaled": 0,
                 "total_fertilizer_kg_scaled": 2000000
                },
                4,
                "kg/kg",
                0,
                "if_efficiency",
                [],
            ),
            metric_case(
                "pesticide_intensity_basic",
                "pesticide_intensity_kg_ha",
                "PesticideIntensity",
                {
                 "total_pesticide_kg_scaled": 2000000,
                 "total_area_hectares_scaled": 4000000
                },
                {
                 "total_pesticide_kg_scaled": 2000000,
                 "total_area_hectares_scaled": 4000000
                },
                4,
                "kg/ha",
                5000,
                "if_efficiency",
                ["if-efficiency-1"],
            ),
            metric_case(
                "pesticide_intensity_zero",
                "pesticide_intensity_kg_ha",
                "PesticideIntensity",
                {
                 "total_pesticide_kg_scaled": 0,
                 "total_area_hectares_scaled": 4000000
                },
                {
                 "total_pesticide_kg_scaled": 0,
                 "total_area_hectares_scaled": 4000000
                },
                4,
                "kg/ha",
                0,
                "if_efficiency",
                [],
            ),
            metric_case(
                "nutrient_use_efficiency_basic",
                "nutrient_use_efficiency_pct",
                "NutrientUseEfficiency",
                {
                 "nutrient_removal_kg_scaled": 3000,
                 "nutrient_input_kg_scaled": 4000
                },
                {
                 "nutrient_removal_kg_scaled": 3000,
                 "nutrient_input_kg_scaled": 4000
                },
                2,
                "percent",
                7500,
                "if_efficiency",
                ["if-efficiency-1"],
            ),
            metric_case(
                "nutrient_use_efficiency_zero",
                "nutrient_use_efficiency_pct",
                "NutrientUseEfficiency",
                {
                 "nutrient_removal_kg_scaled": 0,
                 "nutrient_input_kg_scaled": 4000
                },
                {
                 "nutrient_removal_kg_scaled": 0,
                 "nutrient_input_kg_scaled": 4000
                },
                2,
                "percent",
                0,
                "if_efficiency",
                [],
            ),
            metric_case(
                "biological_control_basic",
                "biological_control_pct",
                "BiologicalControl",
                {
                 "biological_intervention_count": 3,
                 "total_intervention_count": 4
                },
                {
                 "biological_intervention_count": 3,
                 "total_intervention_count": 4
                },
                2,
                "percent",
                7500,
                "if_efficiency",
                ["if-efficiency-1"],
            ),
            metric_case(
                "biological_control_zero",
                "biological_control_pct",
                "BiologicalControl",
                {
                 "biological_intervention_count": 0,
                 "total_intervention_count": 4
                },
                {
                 "biological_intervention_count": 0,
                 "total_intervention_count": 4
                },
                2,
                "percent",
                0,
                "if_efficiency",
                [],
            ),
            metric_case(
                "chemical_use_reduction_basic",
                "chemical_use_reduction_pct",
                "ChemicalUseReduction",
                {
                 "previous_period_pesticide_kg_scaled": 1000000,
                 "current_period_pesticide_kg_scaled": 750000
                },
                {
                 "previous_period_pesticide_kg_scaled": 1000000,
                 "current_period_pesticide_kg_scaled": 750000
                },
                2,
                "percent",
                2500,
                "if_efficiency",
                ["if-efficiency-1"],
            ),
            metric_case(
                "chemical_use_reduction_zero",
                "chemical_use_reduction_pct",
                "ChemicalUseReduction",
                {
                 "previous_period_pesticide_kg_scaled": 1000000,
                 "current_period_pesticide_kg_scaled": 1000000
                },
                {
                 "previous_period_pesticide_kg_scaled": 1000000,
                 "current_period_pesticide_kg_scaled": 1000000
                },
                2,
                "percent",
                0,
                "if_efficiency",
                [],
            ),
            metric_case(
                "chemical_use_reduction_max",
                "chemical_use_reduction_pct",
                "ChemicalUseReduction",
                {
                 "previous_period_pesticide_kg_scaled": 1000000,
                 "current_period_pesticide_kg_scaled": 2000000
                },
                {
                 "previous_period_pesticide_kg_scaled": 1000000,
                 "current_period_pesticide_kg_scaled": 2000000
                },
                2,
                "percent",
                -10000,
                "if_efficiency",
                [],
            ),
            metric_case(
                "chemical_use_reduction_half_even_down",
                "chemical_use_reduction_pct",
                "ChemicalUseReduction",
                {
                 "previous_period_pesticide_kg_scaled": 32,
                 "current_period_pesticide_kg_scaled": 33
                },
                {
                 "previous_period_pesticide_kg_scaled": 32,
                 "current_period_pesticide_kg_scaled": 33
                },
                2,
                "percent",
                -312,
                "if_efficiency",
                [],
            ),
            metric_case(
                "chemical_use_reduction_half_even_up",
                "chemical_use_reduction_pct",
                "ChemicalUseReduction",
                {
                 "previous_period_pesticide_kg_scaled": 32,
                 "current_period_pesticide_kg_scaled": 35
                },
                {
                 "previous_period_pesticide_kg_scaled": 32,
                 "current_period_pesticide_kg_scaled": 35
                },
                2,
                "percent",
                -938,
                "if_efficiency",
                [],
            ),
            metric_case(
                "demand_seasonality_basic",
                "demand_seasonality_index",
                "DemandSeasonality",
                {
                 "max_monthly_average_scaled": 1200000,
                 "min_monthly_average_scaled": 800000
                },
                {
                 "max_monthly_average_scaled": 1200000,
                 "min_monthly_average_scaled": 800000
                },
                4,
                "ratio",
                15000,
                "demand_analysis",
                ["demand-leftovers-1"],
            ),
            metric_case(
                "demand_seasonality_equal",
                "demand_seasonality_index",
                "DemandSeasonality",
                {
                 "max_monthly_average_scaled": 1000000,
                 "min_monthly_average_scaled": 1000000
                },
                {
                 "max_monthly_average_scaled": 1000000,
                 "min_monthly_average_scaled": 1000000
                },
                4,
                "ratio",
                10000,
                "demand_analysis",
                [],
            ),
            metric_case(
                "demand_seasonality_half_even_down",
                "demand_seasonality_index",
                "DemandSeasonality",
                {
                 "max_monthly_average_scaled": 49,
                 "min_monthly_average_scaled": 32
                },
                {
                 "max_monthly_average_scaled": 49,
                 "min_monthly_average_scaled": 32
                },
                4,
                "ratio",
                15312,
                "demand_analysis",
                [],
            ),
            metric_case(
                "demand_seasonality_half_even_up",
                "demand_seasonality_index",
                "DemandSeasonality",
                {
                 "max_monthly_average_scaled": 51,
                 "min_monthly_average_scaled": 32
                },
                {
                 "max_monthly_average_scaled": 51,
                 "min_monthly_average_scaled": 32
                },
                4,
                "ratio",
                15938,
                "demand_analysis",
                [],
            ),
            metric_case(
                "buyer_pipeline_value_basic",
                "buyer_pipeline_value",
                "BuyerPipeline",
                {
                 "total_pipeline_value_cents": 12345
                },
                {
                 "total_pipeline_value_cents": 12345
                },
                2,
                "USD",
                12345,
                "demand_analysis",
                ["demand-leftovers-1"],
            ),
            metric_case(
                "buyer_pipeline_value_zero",
                "buyer_pipeline_value",
                "BuyerPipeline",
                {
                 "total_pipeline_value_cents": 0
                },
                {
                 "total_pipeline_value_cents": 0
                },
                2,
                "USD",
                0,
                "demand_analysis",
                [],
            ),
            metric_case(
                "buyer_diversification_basic",
                "buyer_diversification_score",
                "BuyerDiversification",
                {
                 "sum_squared_revenue_shares_scaled": 2500
                },
                {
                 "sum_squared_revenue_shares_scaled": 2500
                },
                2,
                "score",
                7500,
                "demand_analysis",
                ["demand-leftovers-1"],
            ),
            metric_case(
                "buyer_diversification_zero",
                "buyer_diversification_score",
                "BuyerDiversification",
                {
                 "sum_squared_revenue_shares_scaled": 0
                },
                {
                 "sum_squared_revenue_shares_scaled": 0
                },
                2,
                "score",
                10000,
                "demand_analysis",
                [],
            ),
            metric_case(
                "buyer_diversification_monopoly",
                "buyer_diversification_score",
                "BuyerDiversification",
                {
                 "sum_squared_revenue_shares_scaled": 10000
                },
                {
                 "sum_squared_revenue_shares_scaled": 10000
                },
                2,
                "score",
                0,
                "demand_analysis",
                [],
            ),
            metric_case(
                "allocated_shared_cost_basic",
                "allocated_shared_cost",
                "AllocatedSharedCost",
                {
                    "total_allocated_shared_cost_cents": 250000,
                },
                {
                    "total_allocated_shared_cost_cents": 250000,
                },
                2,
                "USD",
                250000,
                "crop_cost_allocation",
                ["crop-cost-allocation-1"],
            ),
            metric_case(
                "allocated_shared_cost_zero",
                "allocated_shared_cost",
                "AllocatedSharedCost",
                {
                    "total_allocated_shared_cost_cents": 0,
                },
                {
                    "total_allocated_shared_cost_cents": 0,
                },
                2,
                "USD",
                0,
                "crop_cost_allocation",
                [],
            ),
            metric_case(
                "allocated_shared_cost_max",
                "allocated_shared_cost",
                "AllocatedSharedCost",
                {
                    "total_allocated_shared_cost_cents": 9223372036854775807,
                },
                {
                    "total_allocated_shared_cost_cents": 9223372036854775807,
                },
                2,
                "USD",
                9223372036854775807,
                "crop_cost_allocation",
                [],
            ),
            metric_case(
                "crop_revenue_basic",
                "crop_revenue",
                "CropRevenue",
                {
                    "total_crop_revenue_cents": 123456,
                },
                {
                    "total_crop_revenue_cents": 123456,
                },
                2,
                "USD",
                123456,
                "sales_event",
                ["sales-event-1"],
            ),
            metric_case(
                "crop_revenue_zero",
                "crop_revenue",
                "CropRevenue",
                {
                    "total_crop_revenue_cents": 0,
                },
                {
                    "total_crop_revenue_cents": 0,
                },
                2,
                "USD",
                0,
                "sales_event",
                [],
            ),
            metric_case(
                "direct_crop_cost_basic",
                "direct_crop_cost",
                "DirectCropCost",
                {
                    "total_direct_crop_cost_cents": 98765,
                },
                {
                    "total_direct_crop_cost_cents": 98765,
                },
                2,
                "USD",
                98765,
                "expense_event",
                ["expense-event-1"],
            ),
            metric_case(
                "direct_crop_cost_zero",
                "direct_crop_cost",
                "DirectCropCost",
                {
                    "total_direct_crop_cost_cents": 0,
                },
                {
                    "total_direct_crop_cost_cents": 0,
                },
                2,
                "USD",
                0,
                "expense_event",
                [],
            ),
            metric_case(
                "value_flowed_basic",
                "value_flowed",
                "ValueFlowed",
                {
                    "total_value_flowed_cents": 500000,
                },
                {
                    "total_value_flowed_cents": 500000,
                },
                2,
                "USD",
                500000,
                "value_flow_event",
                ["value-flow-event-1"],
            ),
            metric_case(
                "value_flowed_zero",
                "value_flowed",
                "ValueFlowed",
                {
                    "total_value_flowed_cents": 0,
                },
                {
                    "total_value_flowed_cents": 0,
                },
                2,
                "USD",
                0,
                "value_flow_event",
                [],
            ),
            metric_case(
                "baseline_asset_value_basic",
                "baseline_asset_value",
                "BaselineAssetValue",
                {
                    "baseline_asset_value_cents": 1000000,
                },
                {
                    "baseline_asset_value_cents": 1000000,
                },
                2,
                "USD",
                1000000,
                "location",
                [],
            ),
            metric_case(
                "baseline_asset_value_negative",
                "baseline_asset_value",
                "BaselineAssetValue",
                {
                    "baseline_asset_value_cents": -250000,
                },
                {
                    "baseline_asset_value_cents": -250000,
                },
                2,
                "USD",
                -250000,
                "location",
                [],
            ),
            metric_case(
                "baseline_cash_flow_basic",
                "baseline_cash_flow",
                "BaselineCashFlow",
                {
                    "baseline_cash_flow_cents": 750000,
                },
                {
                    "baseline_cash_flow_cents": 750000,
                },
                2,
                "USD",
                750000,
                "location",
                [],
            ),
            metric_case(
                "baseline_cash_flow_negative",
                "baseline_cash_flow",
                "BaselineCashFlow",
                {
                    "baseline_cash_flow_cents": -125000,
                },
                {
                    "baseline_cash_flow_cents": -125000,
                },
                2,
                "USD",
                -125000,
                "location",
                [],
            ),
            metric_case(
                "baseline_cost_basic",
                "baseline_cost",
                "BaselineCost",
                {
                    "baseline_cost_cents": 400000,
                },
                {
                    "baseline_cost_cents": 400000,
                },
                2,
                "USD",
                400000,
                "location",
                [],
            ),
            metric_case(
                "baseline_cost_zero",
                "baseline_cost",
                "BaselineCost",
                {
                    "baseline_cost_cents": 0,
                },
                {
                    "baseline_cost_cents": 0,
                },
                2,
                "USD",
                0,
                "location",
                [],
            ),
            metric_case(
                "baseline_revenue_basic",
                "baseline_revenue",
                "BaselineRevenue",
                {
                    "baseline_revenue_cents": 900000,
                },
                {
                    "baseline_revenue_cents": 900000,
                },
                2,
                "USD",
                900000,
                "location",
                [],
            ),
            metric_case(
                "baseline_revenue_negative",
                "baseline_revenue",
                "BaselineRevenue",
                {
                    "baseline_revenue_cents": -50000,
                },
                {
                    "baseline_revenue_cents": -50000,
                },
                2,
                "USD",
                -50000,
                "location",
                [],
            ),
            metric_case(
                "net_crop_revenue_basic",
                "net_crop_revenue",
                "NetCropRevenue",
                {
                    "gross_revenue_cents": 100000,
                    "returns_discount_cents": 25000,
                },
                {
                    "gross_revenue_cents": 100000,
                    "returns_discount_cents": 25000,
                },
                2,
                "USD",
                75000,
                "sales_event",
                ["sales-event-1"],
            ),
            metric_case(
                "net_crop_revenue_equal",
                "net_crop_revenue",
                "NetCropRevenue",
                {
                    "gross_revenue_cents": 25000,
                    "returns_discount_cents": 25000,
                },
                {
                    "gross_revenue_cents": 25000,
                    "returns_discount_cents": 25000,
                },
                2,
                "USD",
                0,
                "sales_event",
                [],
            ),
            metric_case(
                "net_crop_revenue_negative",
                "net_crop_revenue",
                "NetCropRevenue",
                {
                    "gross_revenue_cents": 10000,
                    "returns_discount_cents": 40000,
                },
                {
                    "gross_revenue_cents": 10000,
                    "returns_discount_cents": 40000,
                },
                2,
                "USD",
                -30000,
                "sales_event",
                [],
            ),
            metric_case(
                "net_crop_revenue_max",
                "net_crop_revenue",
                "NetCropRevenue",
                {
                    "gross_revenue_cents": 9223372036854775807,
                    "returns_discount_cents": 0,
                },
                {
                    "gross_revenue_cents": 9223372036854775807,
                    "returns_discount_cents": 0,
                },
                2,
                "USD",
                9223372036854775807,
                "sales_event",
                [],
            ),
            metric_case(
                "crop_noi_basic",
                "crop_noi",
                "CropNoi",
                {
                    "net_crop_revenue_cents": 75000,
                    "direct_crop_cost_cents": 30000,
                    "allocated_shared_cost_cents": 15000,
                },
                {
                    "net_crop_revenue_cents": 75000,
                    "direct_crop_cost_cents": 30000,
                    "allocated_shared_cost_cents": 15000,
                },
                2,
                "USD",
                30000,
                "noi_snapshot",
                ["noi-snapshot-1"],
            ),
            metric_case(
                "crop_noi_negative",
                "crop_noi",
                "CropNoi",
                {
                    "net_crop_revenue_cents": 10000,
                    "direct_crop_cost_cents": 20000,
                    "allocated_shared_cost_cents": 5000,
                },
                {
                    "net_crop_revenue_cents": 10000,
                    "direct_crop_cost_cents": 20000,
                    "allocated_shared_cost_cents": 5000,
                },
                2,
                "USD",
                -15000,
                "noi_snapshot",
                [],
            ),
            metric_case(
                "crop_noi_zero",
                "crop_noi",
                "CropNoi",
                {
                    "net_crop_revenue_cents": 50000,
                    "direct_crop_cost_cents": 30000,
                    "allocated_shared_cost_cents": 20000,
                },
                {
                    "net_crop_revenue_cents": 50000,
                    "direct_crop_cost_cents": 30000,
                    "allocated_shared_cost_cents": 20000,
                },
                2,
                "USD",
                0,
                "noi_snapshot",
                [],
            ),
            metric_case(
                "digital_lego_usage_basic",
                "digital_lego_usage",
                "DigitalLego",
                {
                    "distinct_verified_protocol_count": 5,
                },
                {
                    "distinct_verified_protocol_count": 5,
                },
                0,
                "count",
                5,
                "digital_lego_usage",
                ["digital-lego-usage-1"],
            ),
            metric_case(
                "digital_lego_usage_zero",
                "digital_lego_usage",
                "DigitalLego",
                {
                    "distinct_verified_protocol_count": 0,
                },
                {
                    "distinct_verified_protocol_count": 0,
                },
                0,
                "count",
                0,
                "digital_lego_usage",
                [],
            ),
            metric_case(
                "digital_lego_usage_max",
                "digital_lego_usage",
                "DigitalLego",
                {
                    "distinct_verified_protocol_count": 9223372036854775807,
                },
                {
                    "distinct_verified_protocol_count": 9223372036854775807,
                },
                0,
                "count",
                9223372036854775807,
                "digital_lego_usage",
                [],
            ),
            metric_case(
                "biodiversity_delta_positive",
                "biodiversity_delta",
                "BiodiversityDelta",
                {
                    "after_species_count": 12,
                    "baseline_species_count": 8,
                },
                {
                    "after_species_count": 12,
                    "baseline_species_count": 8,
                },
                0,
                "count",
                4,
                "species_observation",
                ["species-observation-1"],
            ),
            metric_case(
                "biodiversity_delta_zero",
                "biodiversity_delta",
                "BiodiversityDelta",
                {
                    "after_species_count": 8,
                    "baseline_species_count": 8,
                },
                {
                    "after_species_count": 8,
                    "baseline_species_count": 8,
                },
                0,
                "count",
                0,
                "species_observation",
                [],
            ),
            metric_case(
                "biodiversity_delta_negative",
                "biodiversity_delta",
                "BiodiversityDelta",
                {
                    "after_species_count": 6,
                    "baseline_species_count": 10,
                },
                {
                    "after_species_count": 6,
                    "baseline_species_count": 10,
                },
                0,
                "count",
                -4,
                "species_observation",
                [],
            ),
            metric_case(
                "biodiversity_delta_max",
                "biodiversity_delta",
                "BiodiversityDelta",
                {
                    "after_species_count": 9223372036854775807,
                    "baseline_species_count": 0,
                },
                {
                    "after_species_count": 9223372036854775807,
                    "baseline_species_count": 0,
                },
                0,
                "count",
                9223372036854775807,
                "species_observation",
                [],
            ),
            metric_case(
                "attestation_coverage_basic",
                "attestation_coverage",
                "AttestationCoverage",
                {
                    "published_claim_count": 3,
                    "eligible_claim_count": 4,
                },
                {
                    "published_claim_count": 3,
                    "eligible_claim_count": 4,
                },
                2,
                "percent",
                7500,
                "attestation_record",
                ["attestation-record-1"],
            ),
            metric_case(
                "attestation_coverage_zero",
                "attestation_coverage",
                "AttestationCoverage",
                {
                    "published_claim_count": 0,
                    "eligible_claim_count": 4,
                },
                {
                    "published_claim_count": 0,
                    "eligible_claim_count": 4,
                },
                2,
                "percent",
                0,
                "attestation_record",
                [],
            ),
            metric_case(
                "attestation_coverage_full",
                "attestation_coverage",
                "AttestationCoverage",
                {
                    "published_claim_count": 3,
                    "eligible_claim_count": 3,
                },
                {
                    "published_claim_count": 3,
                    "eligible_claim_count": 3,
                },
                2,
                "percent",
                10000,
                "attestation_record",
                [],
            ),
            metric_case(
                "attestation_coverage_half_even_down",
                "attestation_coverage",
                "AttestationCoverage",
                {
                    "published_claim_count": 1,
                    "eligible_claim_count": 32,
                },
                {
                    "published_claim_count": 1,
                    "eligible_claim_count": 32,
                },
                2,
                "percent",
                312,
                "attestation_record",
                [],
            ),
            metric_case(
                "attestation_coverage_half_even_up",
                "attestation_coverage",
                "AttestationCoverage",
                {
                    "published_claim_count": 3,
                    "eligible_claim_count": 32,
                },
                {
                    "published_claim_count": 3,
                    "eligible_claim_count": 32,
                },
                2,
                "percent",
                938,
                "attestation_record",
                [],
            ),
            metric_case(
                "operating_margin_basic",
                "operating_margin_pct",
                "OperatingMargin",
                {
                    "crop_noi_cents": 25000,
                    "net_crop_revenue_cents": 100000,
                },
                {
                    "crop_noi_cents": 25000,
                    "net_crop_revenue_cents": 100000,
                },
                2,
                "percent",
                2500,
                "noi_snapshot",
                ["noi-snapshot-1"],
            ),
            metric_case(
                "operating_margin_zero",
                "operating_margin_pct",
                "OperatingMargin",
                {
                    "crop_noi_cents": 0,
                    "net_crop_revenue_cents": 100000,
                },
                {
                    "crop_noi_cents": 0,
                    "net_crop_revenue_cents": 100000,
                },
                2,
                "percent",
                0,
                "noi_snapshot",
                [],
            ),
            metric_case(
                "operating_margin_negative",
                "operating_margin_pct",
                "OperatingMargin",
                {
                    "crop_noi_cents": -30000,
                    "net_crop_revenue_cents": 100000,
                },
                {
                    "crop_noi_cents": -30000,
                    "net_crop_revenue_cents": 100000,
                },
                2,
                "percent",
                -3000,
                "noi_snapshot",
                [],
            ),
            metric_case(
                "operating_margin_lower_bound",
                "operating_margin_pct",
                "OperatingMargin",
                {
                    "crop_noi_cents": -100000,
                    "net_crop_revenue_cents": 100000,
                },
                {
                    "crop_noi_cents": -100000,
                    "net_crop_revenue_cents": 100000,
                },
                2,
                "percent",
                -10000,
                "noi_snapshot",
                [],
            ),
            metric_case(
                "operating_margin_upper_bound",
                "operating_margin_pct",
                "OperatingMargin",
                {
                    "crop_noi_cents": 100000,
                    "net_crop_revenue_cents": 100000,
                },
                {
                    "crop_noi_cents": 100000,
                    "net_crop_revenue_cents": 100000,
                },
                2,
                "percent",
                10000,
                "noi_snapshot",
                [],
            ),
            metric_case(
                "operating_margin_half_even_down",
                "operating_margin_pct",
                "OperatingMargin",
                {
                    "crop_noi_cents": 1,
                    "net_crop_revenue_cents": 32,
                },
                {
                    "crop_noi_cents": 1,
                    "net_crop_revenue_cents": 32,
                },
                2,
                "percent",
                312,
                "noi_snapshot",
                [],
            ),
            metric_case(
                "operating_margin_half_even_up",
                "operating_margin_pct",
                "OperatingMargin",
                {
                    "crop_noi_cents": 3,
                    "net_crop_revenue_cents": 32,
                },
                {
                    "crop_noi_cents": 3,
                    "net_crop_revenue_cents": 32,
                },
                2,
                "percent",
                938,
                "noi_snapshot",
                [],
            ),
            metric_case(
                "npv_usd_basic",
                "npv_usd",
                "Npv",
                {
                    "cash_flow_series_cents": [-100000, 110000],
                    "discount_rate_pct_scaled": 100000,
                },
                {
                    "cash_flow_series_cents": [-100000, 110000],
                    "discount_rate_pct_scaled": 100000,
                },
                2,
                "USD",
                financial_npv_scaled([-100000, 110000], 100000),
                "farm_launch_unit_economics",
                ["farm-launch-unit-economics-1"],
            ),
            metric_case(
                "npv_usd_multi_period",
                "npv_usd",
                "Npv",
                {
                    "cash_flow_series_cents": [-500000, 120000, 150000, 180000],
                    "discount_rate_pct_scaled": 80000,
                },
                {
                    "cash_flow_series_cents": [-500000, 120000, 150000, 180000],
                    "discount_rate_pct_scaled": 80000,
                },
                2,
                "USD",
                financial_npv_scaled([-500000, 120000, 150000, 180000], 80000),
                "farm_launch_unit_economics",
                [],
            ),
            metric_case(
                "npv_usd_negative",
                "npv_usd",
                "Npv",
                {
                    "cash_flow_series_cents": [-100000, 105000],
                    "discount_rate_pct_scaled": 100000,
                },
                {
                    "cash_flow_series_cents": [-100000, 105000],
                    "discount_rate_pct_scaled": 100000,
                },
                2,
                "USD",
                financial_npv_scaled([-100000, 105000], 100000),
                "farm_launch_unit_economics",
                [],
            ),
            metric_case(
                "npv_usd_half_even_down",
                "npv_usd",
                "Npv",
                {
                    "cash_flow_series_cents": [-100000, 120003],
                    "discount_rate_pct_scaled": 200000,
                },
                {
                    "cash_flow_series_cents": [-100000, 120003],
                    "discount_rate_pct_scaled": 200000,
                },
                2,
                "USD",
                financial_npv_scaled([-100000, 120003], 200000),
                "farm_launch_unit_economics",
                [],
            ),
            metric_case(
                "npv_usd_half_even_up",
                "npv_usd",
                "Npv",
                {
                    "cash_flow_series_cents": [-99999, 120003],
                    "discount_rate_pct_scaled": 200000,
                },
                {
                    "cash_flow_series_cents": [-99999, 120003],
                    "discount_rate_pct_scaled": 200000,
                },
                2,
                "USD",
                financial_npv_scaled([-99999, 120003], 200000),
                "farm_launch_unit_economics",
                [],
            ),
            metric_case(
                "irr_pct_basic",
                "irr_pct",
                "Irr",
                {
                    "cash_flow_series_cents": [-100000, 110000],
                },
                {
                    "cash_flow_series_cents": [-100000, 110000],
                },
                4,
                "percent",
                financial_irr_scaled([-100000, 110000]),
                "farm_launch_unit_economics",
                ["farm-launch-unit-economics-1"],
            ),
            metric_case(
                "irr_pct_multi_period",
                "irr_pct",
                "Irr",
                {
                    "cash_flow_series_cents": [-100000, 0, 121000],
                },
                {
                    "cash_flow_series_cents": [-100000, 0, 121000],
                },
                4,
                "percent",
                financial_irr_scaled([-100000, 0, 121000]),
                "farm_launch_unit_economics",
                [],
            ),
            metric_case(
                "irr_pct_negative",
                "irr_pct",
                "Irr",
                {
                    "cash_flow_series_cents": [-100000, 50000],
                },
                {
                    "cash_flow_series_cents": [-100000, 50000],
                },
                4,
                "percent",
                financial_irr_scaled([-100000, 50000]),
                "farm_launch_unit_economics",
                [],
            ),
            metric_case(
                "irr_pct_half_even_down",
                "irr_pct",
                "Irr",
                {
                    "cash_flow_series_cents": [-2000000, 2000001],
                },
                {
                    "cash_flow_series_cents": [-2000000, 2000001],
                },
                4,
                "percent",
                financial_irr_scaled([-2000000, 2000001]),
                "farm_launch_unit_economics",
                [],
            ),
            metric_case(
                "irr_pct_half_even_up",
                "irr_pct",
                "Irr",
                {
                    "cash_flow_series_cents": [-2000000, 2000003],
                },
                {
                    "cash_flow_series_cents": [-2000000, 2000003],
                },
                4,
                "percent",
                financial_irr_scaled([-2000000, 2000003]),
                "farm_launch_unit_economics",
                [],
            ),
            metric_case(
                "irr_pct_high",
                "irr_pct",
                "Irr",
                {
                    "cash_flow_series_cents": [-100000, 150000],
                },
                {
                    "cash_flow_series_cents": [-100000, 150000],
                },
                4,
                "percent",
                financial_irr_scaled([-100000, 150000]),
                "farm_launch_unit_economics",
                [],
            ),
            metric_case(
                "modified_irr_basic",
                "modified_irr_pct",
                "ModifiedIrr",
                {
                    "cash_flow_series_cents": [-100000, 120000],
                    "finance_rate_pct_scaled": 100000,
                    "reinvestment_rate_pct_scaled": 100000,
                },
                {
                    "cash_flow_series_cents": [-100000, 120000],
                    "finance_rate_pct_scaled": 100000,
                    "reinvestment_rate_pct_scaled": 100000,
                },
                4,
                "percent",
                financial_mirr_scaled([-100000, 120000], 100000, 100000),
                "farm_launch_unit_economics",
                ["farm-launch-unit-economics-1"],
            ),
            metric_case(
                "modified_irr_multi_period",
                "modified_irr_pct",
                "ModifiedIrr",
                {
                    "cash_flow_series_cents": [-100000, 0, 121000],
                    "finance_rate_pct_scaled": 100000,
                    "reinvestment_rate_pct_scaled": 100000,
                },
                {
                    "cash_flow_series_cents": [-100000, 0, 121000],
                    "finance_rate_pct_scaled": 100000,
                    "reinvestment_rate_pct_scaled": 100000,
                },
                4,
                "percent",
                financial_mirr_scaled([-100000, 0, 121000], 100000, 100000),
                "farm_launch_unit_economics",
                [],
            ),
            metric_case(
                "modified_irr_distinct_rates",
                "modified_irr_pct",
                "ModifiedIrr",
                {
                    "cash_flow_series_cents": [-100000, 50000, 50000],
                    "finance_rate_pct_scaled": 100000,
                    "reinvestment_rate_pct_scaled": 200000,
                },
                {
                    "cash_flow_series_cents": [-100000, 50000, 50000],
                    "finance_rate_pct_scaled": 100000,
                    "reinvestment_rate_pct_scaled": 200000,
                },
                4,
                "percent",
                financial_mirr_scaled([-100000, 50000, 50000], 100000, 200000),
                "farm_launch_unit_economics",
                [],
            ),
            metric_case(
                "modified_irr_negative",
                "modified_irr_pct",
                "ModifiedIrr",
                {
                    "cash_flow_series_cents": [-100000, 90000],
                    "finance_rate_pct_scaled": 100000,
                    "reinvestment_rate_pct_scaled": 100000,
                },
                {
                    "cash_flow_series_cents": [-100000, 90000],
                    "finance_rate_pct_scaled": 100000,
                    "reinvestment_rate_pct_scaled": 100000,
                },
                4,
                "percent",
                financial_mirr_scaled([-100000, 90000], 100000, 100000),
                "farm_launch_unit_economics",
                [],
            ),
            metric_case(
                "modified_irr_half_even_down",
                "modified_irr_pct",
                "ModifiedIrr",
                {
                    "cash_flow_series_cents": [-2000000, 2000001],
                    "finance_rate_pct_scaled": 100000,
                    "reinvestment_rate_pct_scaled": 100000,
                },
                {
                    "cash_flow_series_cents": [-2000000, 2000001],
                    "finance_rate_pct_scaled": 100000,
                    "reinvestment_rate_pct_scaled": 100000,
                },
                4,
                "percent",
                financial_mirr_scaled([-2000000, 2000001], 100000, 100000),
                "farm_launch_unit_economics",
                [],
            ),
            metric_case(
                "modified_irr_half_even_up",
                "modified_irr_pct",
                "ModifiedIrr",
                {
                    "cash_flow_series_cents": [-2000000, 2000003],
                    "finance_rate_pct_scaled": 100000,
                    "reinvestment_rate_pct_scaled": 100000,
                },
                {
                    "cash_flow_series_cents": [-2000000, 2000003],
                    "finance_rate_pct_scaled": 100000,
                    "reinvestment_rate_pct_scaled": 100000,
                },
                4,
                "percent",
                financial_mirr_scaled([-2000000, 2000003], 100000, 100000),
                "farm_launch_unit_economics",
                [],
            ),
            metric_case(
                "soil_carbon_delta_t_ha_basic",
                "soil_carbon_delta_t_ha",
                "SoilCarbonDeltaTHa",
                {
                    "latest_soil_carbon_t_ha_scaled": 125000,
                    "baseline_soil_carbon_t_ha_scaled": 100000,
                },
                {
                    "latest_soil_carbon_t_ha_scaled": 125000,
                    "baseline_soil_carbon_t_ha_scaled": 100000,
                },
                4,
                "tonnes_per_ha",
                25000,
                "regenerative_outcome_summary",
                ["regenerative-outcome-summary-1"],
            ),
            metric_case(
                "soil_carbon_delta_t_ha_zero",
                "soil_carbon_delta_t_ha",
                "SoilCarbonDeltaTHa",
                {
                    "latest_soil_carbon_t_ha_scaled": 100000,
                    "baseline_soil_carbon_t_ha_scaled": 100000,
                },
                {
                    "latest_soil_carbon_t_ha_scaled": 100000,
                    "baseline_soil_carbon_t_ha_scaled": 100000,
                },
                4,
                "tonnes_per_ha",
                0,
                "regenerative_outcome_summary",
                [],
            ),
            metric_case(
                "soil_carbon_delta_t_ha_negative",
                "soil_carbon_delta_t_ha",
                "SoilCarbonDeltaTHa",
                {
                    "latest_soil_carbon_t_ha_scaled": 80000,
                    "baseline_soil_carbon_t_ha_scaled": 100000,
                },
                {
                    "latest_soil_carbon_t_ha_scaled": 80000,
                    "baseline_soil_carbon_t_ha_scaled": 100000,
                },
                4,
                "tonnes_per_ha",
                -20000,
                "regenerative_outcome_summary",
                [],
            ),
            metric_case(
                "species_diversity_delta_positive",
                "species_diversity_delta",
                "SpeciesDiversityDelta",
                {
                    "latest_species_count": 12,
                    "baseline_species_count": 8,
                },
                {
                    "latest_species_count": 12,
                    "baseline_species_count": 8,
                },
                4,
                "delta",
                40000,
                "regenerative_outcome_summary",
                ["regenerative-outcome-summary-1"],
            ),
            metric_case(
                "species_diversity_delta_zero",
                "species_diversity_delta",
                "SpeciesDiversityDelta",
                {
                    "latest_species_count": 8,
                    "baseline_species_count": 8,
                },
                {
                    "latest_species_count": 8,
                    "baseline_species_count": 8,
                },
                4,
                "delta",
                0,
                "regenerative_outcome_summary",
                [],
            ),
            metric_case(
                "species_diversity_delta_negative",
                "species_diversity_delta",
                "SpeciesDiversityDelta",
                {
                    "latest_species_count": 6,
                    "baseline_species_count": 10,
                },
                {
                    "latest_species_count": 6,
                    "baseline_species_count": 10,
                },
                4,
                "delta",
                -40000,
                "regenerative_outcome_summary",
                [],
            ),
            metric_case(
                "land_productivity_usd_ha_basic",
                "land_productivity_usd_ha",
                "LandProductivity",
                {
                    "total_revenue_cents": 250000,
                    "total_area_hectares_scaled": 20000,
                },
                {
                    "total_revenue_cents": 250000,
                    "total_area_hectares_scaled": 20000,
                },
                2,
                "USD/hectare",
                125000,
                "revenue_event",
                ["revenue-event-1"],
            ),
            metric_case(
                "land_productivity_usd_ha_zero",
                "land_productivity_usd_ha",
                "LandProductivity",
                {
                    "total_revenue_cents": 0,
                    "total_area_hectares_scaled": 20000,
                },
                {
                    "total_revenue_cents": 0,
                    "total_area_hectares_scaled": 20000,
                },
                2,
                "USD/hectare",
                0,
                "revenue_event",
                [],
            ),
            metric_case(
                "land_productivity_usd_ha_half_even_down",
                "land_productivity_usd_ha",
                "LandProductivity",
                {
                    "total_revenue_cents": 1,
                    "total_area_hectares_scaled": 20000,
                },
                {
                    "total_revenue_cents": 1,
                    "total_area_hectares_scaled": 20000,
                },
                2,
                "USD/hectare",
                0,
                "revenue_event",
                [],
            ),
            metric_case(
                "land_productivity_usd_ha_half_even_up",
                "land_productivity_usd_ha",
                "LandProductivity",
                {
                    "total_revenue_cents": 3,
                    "total_area_hectares_scaled": 20000,
                },
                {
                    "total_revenue_cents": 3,
                    "total_area_hectares_scaled": 20000,
                },
                2,
                "USD/hectare",
                2,
                "revenue_event",
                [],
            ),
            metric_case(
                "ipm_compliance_basic",
                "ipm_compliance_score",
                "IpmCompliance",
                {
                    "scouting_frequency_score_scaled": 8000,
                    "threshold_adherence_score_scaled": 6000,
                    "intervention_ladder_score_scaled": 10000,
                    "record_keeping_score_scaled": 4000,
                },
                {
                    "scouting_frequency_score_scaled": 8000,
                    "threshold_adherence_score_scaled": 6000,
                    "intervention_ladder_score_scaled": 10000,
                    "record_keeping_score_scaled": 4000,
                },
                2,
                "score",
                7000,
                "pest_scouting_record",
                ["pest-scouting-record-1"],
            ),
            metric_case(
                "ipm_compliance_zero",
                "ipm_compliance_score",
                "IpmCompliance",
                {
                    "scouting_frequency_score_scaled": 0,
                    "threshold_adherence_score_scaled": 0,
                    "intervention_ladder_score_scaled": 0,
                    "record_keeping_score_scaled": 0,
                },
                {
                    "scouting_frequency_score_scaled": 0,
                    "threshold_adherence_score_scaled": 0,
                    "intervention_ladder_score_scaled": 0,
                    "record_keeping_score_scaled": 0,
                },
                2,
                "score",
                0,
                "pest_scouting_record",
                [],
            ),
            metric_case(
                "ipm_compliance_max",
                "ipm_compliance_score",
                "IpmCompliance",
                {
                    "scouting_frequency_score_scaled": 10000,
                    "threshold_adherence_score_scaled": 10000,
                    "intervention_ladder_score_scaled": 10000,
                    "record_keeping_score_scaled": 10000,
                },
                {
                    "scouting_frequency_score_scaled": 10000,
                    "threshold_adherence_score_scaled": 10000,
                    "intervention_ladder_score_scaled": 10000,
                    "record_keeping_score_scaled": 10000,
                },
                2,
                "score",
                10000,
                "pest_scouting_record",
                [],
            ),
            metric_case(
                "ipm_compliance_half_even_down",
                "ipm_compliance_score",
                "IpmCompliance",
                {
                    "scouting_frequency_score_scaled": 1,
                    "threshold_adherence_score_scaled": 1,
                    "intervention_ladder_score_scaled": 0,
                    "record_keeping_score_scaled": 0,
                },
                {
                    "scouting_frequency_score_scaled": 1,
                    "threshold_adherence_score_scaled": 1,
                    "intervention_ladder_score_scaled": 0,
                    "record_keeping_score_scaled": 0,
                },
                2,
                "score",
                0,
                "pest_scouting_record",
                [],
            ),
            metric_case(
                "ipm_compliance_half_even_up",
                "ipm_compliance_score",
                "IpmCompliance",
                {
                    "scouting_frequency_score_scaled": 3,
                    "threshold_adherence_score_scaled": 3,
                    "intervention_ladder_score_scaled": 0,
                    "record_keeping_score_scaled": 0,
                },
                {
                    "scouting_frequency_score_scaled": 3,
                    "threshold_adherence_score_scaled": 3,
                    "intervention_ladder_score_scaled": 0,
                    "record_keeping_score_scaled": 0,
                },
                2,
                "score",
                2,
                "pest_scouting_record",
                [],
            ),
            metric_case(
                "community_veto_enabled_false",
                "community_veto_enabled",
                "CommunityVeto",
                {"community_veto_enabled": 0},
                {"community_veto_enabled": 0},
                0,
                "boolean",
                0,
                "anti_capture_governance_policy",
                [],
            ),
            metric_case(
                "community_veto_enabled_true",
                "community_veto_enabled",
                "CommunityVeto",
                {"community_veto_enabled": 1},
                {"community_veto_enabled": 1},
                0,
                "boolean",
                1,
                "anti_capture_governance_policy",
                ["anti-capture-governance-policy-1"],
            ),
            metric_case(
                "pseudonymous_participation_enabled_false",
                "pseudonymous_participation_enabled",
                "PseudonymousParticipation",
                {"pseudonymous_participation_enabled": 0},
                {"pseudonymous_participation_enabled": 0},
                0,
                "boolean",
                0,
                "governance_inclusion_observation",
                [],
            ),
            metric_case(
                "pseudonymous_participation_enabled_true",
                "pseudonymous_participation_enabled",
                "PseudonymousParticipation",
                {"pseudonymous_participation_enabled": 1},
                {"pseudonymous_participation_enabled": 1},
                0,
                "boolean",
                1,
                "governance_inclusion_observation",
                ["governance-inclusion-observation-1"],
            ),
            metric_case(
                "landlord_dependency_risk_unknown",
                "landlord_dependency_risk_level",
                "LandlordDependencyRisk",
                {"risk_level_code": 0},
                {"risk_level_code": 0},
                0,
                "risk_level",
                0,
                "land_stewardship_commitment",
                [],
            ),
            metric_case(
                "landlord_dependency_risk_low",
                "landlord_dependency_risk_level",
                "LandlordDependencyRisk",
                {"risk_level_code": 1},
                {"risk_level_code": 1},
                0,
                "risk_level",
                1,
                "land_stewardship_commitment",
                ["land-stewardship-commitment-1"],
            ),
            metric_case(
                "landlord_dependency_risk_medium",
                "landlord_dependency_risk_level",
                "LandlordDependencyRisk",
                {"risk_level_code": 2},
                {"risk_level_code": 2},
                0,
                "risk_level",
                2,
                "land_stewardship_commitment",
                [],
            ),
            metric_case(
                "landlord_dependency_risk_high",
                "landlord_dependency_risk_level",
                "LandlordDependencyRisk",
                {"risk_level_code": 3},
                {"risk_level_code": 3},
                0,
                "risk_level",
                3,
                "land_stewardship_commitment",
                [],
            ),
            metric_case(
                "landlord_dependency_risk_critical",
                "landlord_dependency_risk_level",
                "LandlordDependencyRisk",
                {"risk_level_code": 4},
                {"risk_level_code": 4},
                0,
                "risk_level",
                4,
                "land_stewardship_commitment",
                [],
            ),
            metric_case(
                "fossil_energy_displacement_basic",
                "fossil_energy_displacement_estimate",
                "FossilEnergyDisplacement",
                {
                    "renewable_kwh_scaled": 1000000,
                    "fossil_emission_factor_kg_per_kwh_scaled": 1500000,
                },
                {
                    "renewable_kwh_scaled": 1000000,
                    "fossil_emission_factor_kg_per_kwh_scaled": 1500000,
                },
                6,
                "tCO2e",
                150000,
                "renewable_energy_plan",
                ["renewable-energy-plan-1"],
            ),
            metric_case(
                "fossil_energy_displacement_zero_kwh",
                "fossil_energy_displacement_estimate",
                "FossilEnergyDisplacement",
                {
                    "renewable_kwh_scaled": 0,
                    "fossil_emission_factor_kg_per_kwh_scaled": 1500000,
                },
                {
                    "renewable_kwh_scaled": 0,
                    "fossil_emission_factor_kg_per_kwh_scaled": 1500000,
                },
                6,
                "tCO2e",
                0,
                "renewable_energy_plan",
                [],
            ),
            metric_case(
                "fossil_energy_displacement_zero_factor",
                "fossil_energy_displacement_estimate",
                "FossilEnergyDisplacement",
                {
                    "renewable_kwh_scaled": 1000000,
                    "fossil_emission_factor_kg_per_kwh_scaled": 0,
                },
                {
                    "renewable_kwh_scaled": 1000000,
                    "fossil_emission_factor_kg_per_kwh_scaled": 0,
                },
                6,
                "tCO2e",
                0,
                "renewable_energy_plan",
                [],
            ),
            metric_case(
                "fossil_energy_displacement_half_even_down",
                "fossil_energy_displacement_estimate",
                "FossilEnergyDisplacement",
                {
                    "renewable_kwh_scaled": 1,
                    "fossil_emission_factor_kg_per_kwh_scaled": 5000000,
                },
                {
                    "renewable_kwh_scaled": 1,
                    "fossil_emission_factor_kg_per_kwh_scaled": 5000000,
                },
                6,
                "tCO2e",
                0,
                "renewable_energy_plan",
                [],
            ),
            metric_case(
                "fossil_energy_displacement_half_even_up",
                "fossil_energy_displacement_estimate",
                "FossilEnergyDisplacement",
                {
                    "renewable_kwh_scaled": 3,
                    "fossil_emission_factor_kg_per_kwh_scaled": 5000000,
                },
                {
                    "renewable_kwh_scaled": 3,
                    "fossil_emission_factor_kg_per_kwh_scaled": 5000000,
                },
                6,
                "tCO2e",
                2,
                "renewable_energy_plan",
                [],
            ),
            metric_case(
                "organic_readiness_stored_zero",
                "organic_readiness_score",
                "OrganicReadiness",
                {"overall_score_scaled": 0},
                {"overall_score_scaled": 0},
                2,
                "score",
                0,
                "organic_readiness_assessment",
                [],
            ),
            metric_case(
                "organic_readiness_stored_seeded",
                "organic_readiness_score",
                "OrganicReadiness",
                {"overall_score_scaled": 7250},
                {"overall_score_scaled": 7250},
                2,
                "score",
                7250,
                "organic_readiness_assessment",
                ["organic-readiness-assessment-1"],
            ),
            metric_case(
                "organic_readiness_stored_max",
                "organic_readiness_score",
                "OrganicReadiness",
                {"overall_score_scaled": 10000},
                {"overall_score_scaled": 10000},
                2,
                "score",
                10000,
                "organic_readiness_assessment",
                [],
            ),
            metric_case(
                "wallet_retention_basic",
                "wallet_retention",
                "WalletRetention",
                {"retained_wallets": 40, "prior_wallets": 100},
                {"retained_wallets": 40, "prior_wallets": 100},
                2,
                "percent",
                4000,
                "wallet_activity_event",
                ["wallet-activity-1"],
            ),
            metric_case(
                "wallet_retention_zero_retained",
                "wallet_retention",
                "WalletRetention",
                {"retained_wallets": 0, "prior_wallets": 100},
                {"retained_wallets": 0, "prior_wallets": 100},
                2,
                "percent",
                0,
                "wallet_activity_event",
                [],
            ),
            metric_case(
                "wallet_retention_full",
                "wallet_retention",
                "WalletRetention",
                {"retained_wallets": 100, "prior_wallets": 100},
                {"retained_wallets": 100, "prior_wallets": 100},
                2,
                "percent",
                10000,
                "wallet_activity_event",
                [],
            ),
            metric_case(
                "wallet_retention_half_even_down",
                "wallet_retention",
                "WalletRetention",
                {"retained_wallets": 1, "prior_wallets": 160},
                {"retained_wallets": 1, "prior_wallets": 160},
                2,
                "percent",
                62,
                "wallet_activity_event",
                [],
            ),
            metric_case(
                "wallet_retention_half_even_up",
                "wallet_retention",
                "WalletRetention",
                {"retained_wallets": 3, "prior_wallets": 160},
                {"retained_wallets": 3, "prior_wallets": 160},
                2,
                "percent",
                188,
                "wallet_activity_event",
                [],
            ),
        ],
    }


def main() -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument("--out", type=pathlib.Path, default=DEFAULT_OUT)
    parser.add_argument(
        "--check",
        action="store_true",
        help="fail if the committed fixture differs from a fresh generation",
    )
    args = parser.parse_args()

    rendered = json.dumps(build_fixtures(), indent=2, ensure_ascii=False) + "\n"
    if args.check:
        existing = args.out.read_text(encoding="utf-8")
        if existing != rendered:
            print(
                f"{args.out} is stale; run scripts/generate_icp_metric_fixtures.py",
                file=sys.stderr,
            )
            return 1
        return 0

    args.out.parent.mkdir(parents=True, exist_ok=True)
    args.out.write_text(rendered, encoding="utf-8")
    print(f"wrote {args.out.relative_to(ROOT)}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())