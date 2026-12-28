#!/usr/bin/env python3
"""Normalize generated frontend bindings so CI and local generation match.

`icp-bindgen` currently emits trailing spaces in some generated files. The
repository's diff gate rejects them, while CI regenerates and compares the
files byte-for-byte. Normalize line endings/trailing whitespace after every
generation so both paths agree. Also preserve explicitly supplied zero values
for optional numeric fields whose generated JS conversion currently uses a
truthiness check instead of checking for undefined.
"""

from __future__ import annotations

import re
import sys
from pathlib import Path

OPTIONAL_NUMERIC_FIELDS = (
    "unit_cost_ten_thousandths",
    "total_cost_hundredths",
    "loss_estimated_value_hundredths",
    "received_at_ns",
    "temperature_at_transfer_c_scaled",
    "sequence_num",
    "readiness_score_hundredths",
    "overall_score_hundredths",
    "transition_progress_pct_hundredths",
    "soil_health_score_hundredths",
    "input_compliance_pct_hundredths",
    "pest_management_score_hundredths",
    "biodiversity_score_hundredths",
    "buffer_zone_score_hundredths",
    "record_completeness_pct_hundredths",
    "training_completion_pct_hundredths",
    "harvest_segregation_score_hundredths",
    "quantity_hundredths",
    "withdrawal_period_days",
    "length_m_hundredths",
    "area_m2_hundredths",
    "period_start_ns",
    "period_end_ns",
)
OPTIONAL_BOOLEAN_FIELDS = ("organic_certified",)


def main(argv: list[str]) -> int:
    if not argv:
        print("usage: normalize-generated-bindings.py DIRECTORY [DIRECTORY ...]", file=sys.stderr)
        return 2
    for root in argv:
        root_path = Path(root)
        paths = [root_path] if root_path.is_file() else list(root_path.rglob("*"))
        for path in paths:
            if not path.is_file():
                continue
            text = path.read_text(encoding="utf-8")
            had_final_newline = text.endswith(("\n", "\r"))
            normalized = "\n".join(line.rstrip() for line in text.splitlines())
            for field in (*OPTIONAL_NUMERIC_FIELDS, *OPTIONAL_BOOLEAN_FIELDS):
                pattern = re.compile(
                    rf"(value\.{field}) \? candid_some\((value\.{field})\) : candid_none\(\)"
                )
                normalized = pattern.sub(
                    rf"\1 !== undefined ? candid_some(\2) : candid_none()",
                    normalized,
                )
            if had_final_newline:
                normalized += "\n"
            if text != normalized:
                path.write_text(normalized, encoding="utf-8")
    return 0


if __name__ == "__main__":
    raise SystemExit(main(sys.argv[1:]))