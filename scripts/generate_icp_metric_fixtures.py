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
from typing import Any

ROOT = pathlib.Path(__file__).resolve().parents[1]
if str(ROOT) not in sys.path:
    sys.path.insert(0, str(ROOT))

from services.metrics.calculators.first_time_through_yield import (  # noqa: E402
    compute_first_time_through_yield,
)
from services.metrics.calculators.loss_rate_pct import (  # noqa: E402
    compute_loss_rate_pct,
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


def legacy_scaled(value: float | None) -> int | None:
    if value is None:
        return None
    return int(
        (Decimal(str(value)) * Decimal(100)).quantize(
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


def build_fixtures() -> dict[str, Any]:
    return {
        "_source": (
            "scripts/generate_icp_metric_fixtures.py — expected values come from "
            "the existing Python calculators, never from the Rust kernel"
        ),
        "scale": 2,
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