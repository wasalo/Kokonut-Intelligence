#!/usr/bin/env python3
"""Generate EIP-1559 transaction fixtures with eth-account.

The Rust transaction encoder must reproduce the exact signing hash, signed raw
transaction and transaction hash from a known secp256k1 key. This is a
reference test of RLP/EIP-1559 behavior, not of the ICP management canister's
signature output.
"""

from __future__ import annotations

import argparse
import json
import pathlib
import runpy
import sys
from typing import Any

from eth_account import Account
from eth_account.typed_transactions import TypedTransaction

ROOT = pathlib.Path(__file__).resolve().parents[1]
DEFAULT_OUT = ROOT / "tests" / "fixtures" / "icp_attestation" / "transaction_cases.json"
PRIVATE_KEY = "0x" + "00" * 31 + "01"


def build_fixtures() -> dict[str, Any]:
    payload_fixtures = runpy.run_path(
        str(ROOT / "scripts" / "generate_icp_attestation_fixtures.py")
    )["build_fixtures"]()
    eas_data = bytes.fromhex(payload_fixtures["cases"][0]["abi_data"][2:])
    cases = []
    for case in [
        {
            "name": "eas_payload",
            "chain_id": 42_220,
            "nonce": 7,
            "max_priority_fee_per_gas": 2_000_000_000,
            "max_fee_per_gas": 30_000_000_000,
            "gas_limit": 250_000,
            "destination": "0x" + "22" * 20,
            "value": 0,
            "data": eas_data,
        },
        {
            "name": "empty_payload",
            "chain_id": 42_220,
            "nonce": 0,
            "max_priority_fee_per_gas": 1_000_000_000,
            "max_fee_per_gas": 2_000_000_000,
            "gas_limit": 21_000,
            "destination": "0x" + "33" * 20,
            "value": 0,
            "data": b"",
        },
    ]:
        tx = {
            "chainId": case["chain_id"],
            "nonce": case["nonce"],
            "maxPriorityFeePerGas": case["max_priority_fee_per_gas"],
            "maxFeePerGas": case["max_fee_per_gas"],
            "gas": case["gas_limit"],
            "to": case["destination"],
            "value": case["value"],
            "data": case["data"],
            "accessList": [],
        }
        typed = TypedTransaction.from_dict({"type": 2, **tx})
        signed = Account.sign_transaction(tx, PRIVATE_KEY)
        assert signed.v in (0, 1), "EIP-1559 fixtures must use y-parity 0/1"
        signature = signed.r.to_bytes(32, "big") + signed.s.to_bytes(32, "big")
        cases.append(
            {
                "name": case["name"],
                "transaction": {
                    "chain_id": case["chain_id"],
                    "nonce": case["nonce"],
                    "max_priority_fee_per_gas": case["max_priority_fee_per_gas"],
                    "max_fee_per_gas": case["max_fee_per_gas"],
                    "gas_limit": case["gas_limit"],
                    "destination": case["destination"],
                    "value": case["value"],
                    "data": "0x" + case["data"].hex(),
                },
                "signing_hash": "0x" + typed.hash().hex(),
                "signature": "0x" + signature.hex(),
                "recovery_id": signed.v,
                "raw_transaction": "0x" + signed.raw_transaction.hex(),
                "transaction_hash": "0x" + signed.hash.hex(),
            }
        )
    return {
        "_source": (
            "scripts/generate_icp_attestation_transaction_fixtures.py — exact "
            "EIP-1559 RLP, signing hash and transaction hash from eth-account"
        ),
        "private_key": PRIVATE_KEY,
        "cases": cases,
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

    rendered = json.dumps(build_fixtures(), indent=2) + "\n"
    if args.check:
        existing = args.out.read_text(encoding="utf-8")
        if existing != rendered:
            print(
                f"{args.out} is stale; run "
                "scripts/generate_icp_attestation_transaction_fixtures.py",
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