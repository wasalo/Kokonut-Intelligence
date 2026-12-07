#!/usr/bin/env python3
"""Generate Python-reference EAS payloads for the ICP attestation kernel.

The expected schema UIDs use EIP-191-style packed Keccak exactly as EAS
SchemaRegistry does, and the expected payloads come from ``eth_abi`` rather
than from the Rust implementation. The claim digest uses the same canonical
JSON contract as the metric kernel: sorted compact JSON with decimal strings
for 64-bit values.
"""

from __future__ import annotations

import argparse
import hashlib
import json
import pathlib
import sys
from typing import Any

from eth_abi import encode as abi_encode
from eth_abi import packed as abi_packed
from eth_utils import keccak

ROOT = pathlib.Path(__file__).resolve().parents[1]
DEFAULT_OUT = ROOT / "tests" / "fixtures" / "icp_attestation" / "cases.json"

SCHEMA_NAME = "Kokonut Metric"
SCHEMA_VERSION = 1
SCHEMA_TEXT = (
    "string metricKey,uint32 formulaVersion,int256 value,uint8 scale,string unit,"
    "uint64 periodStartNs,uint64 periodEndNs,bytes32 inputDigest,bytes32 claimDigest"
)
REVOCABLE = True
CLAIM_DOMAIN = "kokonut:icp:metric-attestation:v1"

LEGACY_IMPACT_SCHEMA = (
    "string locationId, string metric, int256 value, string unit, string period, "
    "string evidenceHash, string payloadCid"
)
LEGACY_IMPACT_RESOLVER = "0x6E1502c7a14b45aba5FC420dC92C1E3b38BD79Ad"
LEGACY_IMPACT_UID = (
    "0xb99bb4b2a55218b8f4df1f0bd4c39400711809f13ef5d150d2903648c6590dfe"
)


def canonical_text(value: dict[str, Any]) -> str:
    return json.dumps(value, sort_keys=True, separators=(",", ":"), ensure_ascii=False)


def hex_bytes(value: bytes) -> str:
    return "0x" + value.hex()


def schema_uid(schema: str, resolver: str, revocable: bool) -> str:
    packed = abi_packed.encode_packed(
        ["string", "address", "bool"],
        [schema, resolver, revocable],
    )
    return hex_bytes(keccak(packed))


def claim_canonical(
    claim: dict[str, Any],
    context: dict[str, Any],
    schema_uid_value: str,
) -> dict[str, Any]:
    return {
        "chain_id": str(context["chain_id"]),
        "eas_address": context["eas_address"].lower(),
        "claim_domain": CLAIM_DOMAIN,
        "formula_version": claim["formula_version"],
        "input_digest": claim["input_digest"],
        "location_id": claim["location_id"],
        "metric_key": claim["metric_key"],
        "organization_id": claim["organization_id"],
        "period_end_ns": str(claim["period_end_ns"]),
        "period_start_ns": str(claim["period_start_ns"]),
        "public_summary": claim["public_summary"],
        "reviewed_at_ns": str(claim["reviewed_at_ns"]),
        "scale": claim["scale"],
        "schema_uid": schema_uid_value,
        "unit": "percent",
        "value": str(claim["value"]),
        "value_id": claim["value_id"],
    }


def claim_digest(canonical: dict[str, Any]) -> str:
    return hashlib.sha256(canonical_text(canonical).encode("utf-8")).hexdigest()


def abi_data(claim: dict[str, Any], digest: str) -> str:
    encoded = abi_encode(
        [
            "string",
            "uint32",
            "int256",
            "uint8",
            "string",
            "uint64",
            "uint64",
            "bytes32",
            "bytes32",
        ],
        [
            claim["metric_key"],
            claim["formula_version"],
            claim["value"],
            claim["scale"],
            "percent",
            claim["period_start_ns"],
            claim["period_end_ns"],
            bytes.fromhex(claim["input_digest"]),
            bytes.fromhex(digest),
        ],
    )
    return hex_bytes(encoded)


def make_case(
    name: str,
    *,
    metric_key: str,
    value: int,
    input_digest: str,
    public_summary: str,
    period_start_ns: int = 1_700_000_000_000_000_000,
    period_end_ns: int = 1_700_086_400_000_000_000,
) -> dict[str, Any]:
    context = {
        "chain_id": 42_220,
        "eas_address": "0x" + "22" * 20,
        "resolver": "0x" + "33" * 20,
    }
    claim = {
        "organization_id": "org-0000000000000001",
        "location_id": "loc-0000000000000001",
        "value_id": f"metric-{name}",
        "metric_key": metric_key,
        "formula_version": 1,
        "value": value,
        "unit": "Percent",
        "scale": 2,
        "period_start_ns": period_start_ns,
        "period_end_ns": period_end_ns,
        "input_digest": input_digest,
        "public_summary": public_summary,
        "reviewed_at_ns": 1_700_086_400_000_000_001,
    }
    uid = schema_uid(SCHEMA_TEXT, context["resolver"], REVOCABLE)
    canonical = claim_canonical(claim, context, uid)
    digest = claim_digest(canonical)
    return {
        "name": name,
        "claim": claim,
        "context": context,
        "schema_uid": uid,
        "canonical_claim": canonical,
        "canonical_json": canonical_text(canonical),
        "claim_digest": digest,
        "abi_data": abi_data(claim, digest),
    }


def build_fixtures() -> dict[str, Any]:
    metric_resolver = "0x" + "33" * 20
    return {
        "_source": (
            "scripts/generate_icp_attestation_fixtures.py — expected schema UIDs "
            "and ABI payloads come from eth_abi/eth_utils, never from the Rust kernel"
        ),
        "schema": {
            "name": SCHEMA_NAME,
            "version": SCHEMA_VERSION,
            "text": SCHEMA_TEXT,
            "revocable": REVOCABLE,
        },
        "known_schema_uid_vectors": [
            {
                "name": "legacy_kokonut_impact",
                "schema": LEGACY_IMPACT_SCHEMA,
                "resolver": LEGACY_IMPACT_RESOLVER,
                "revocable": True,
                "expected_uid": LEGACY_IMPACT_UID,
            },
            {
                "name": "metric_v1_test_resolver",
                "schema": SCHEMA_TEXT,
                "resolver": metric_resolver,
                "revocable": True,
                "expected_uid": schema_uid(SCHEMA_TEXT, metric_resolver, True),
            },
        ],
        "cases": [
            make_case(
                "loss_rate_twelve_point_34",
                metric_key="loss_rate_pct",
                value=1_234,
                input_digest="ab" * 32,
                public_summary="Adelphi loss rate verified.",
            ),
            make_case(
                "first_time_through_unicode_summary",
                metric_key="first_time_through_yield_pct",
                value=8_765,
                input_digest="cd" * 32,
                public_summary="Rendimiento verificado 🌱",
            ),
            make_case(
                "zero_loss_rate",
                metric_key="loss_rate_pct",
                value=0,
                input_digest="00" * 32,
                public_summary="No recorded loss for the period.",
            ),
            make_case(
                "signed_value_encoding",
                metric_key="signed_metric_fixture",
                value=-42,
                input_digest="ef" * 32,
                public_summary="Signed encoding fixture.",
            ),
            make_case(
                "maximum_i64_value",
                metric_key="loss_rate_pct",
                value=(2**63) - 1,
                input_digest="ff" * 32,
                public_summary="Maximum signed 64-bit source value.",
                period_start_ns=1,
                period_end_ns=2,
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
                f"{args.out} is stale; run scripts/generate_icp_attestation_fixtures.py",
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