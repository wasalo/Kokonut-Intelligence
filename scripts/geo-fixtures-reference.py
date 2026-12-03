#!/usr/bin/env python3
"""Produce the reviewed PostGIS answers for the ADR-ICP-010 geometry fixtures.

ADR-ICP-010 requires that a candidate wasm geometry stack be proved against
reviewed PostGIS fixtures. This script is where the "reviewed" part comes from: the
expected values are not written by hand and not produced by the candidate stack
itself, which would make the comparison circular. They are produced by PostGIS and
committed, with the exact PostGIS version that produced them.

The fixtures are chosen for the coordinate edge cases the ADR names — validity,
containment, area, and the places where planar and spherical arithmetic disagree
(antimeridian, poles). Each case carries a `why` so a reader can tell which claim it
discriminates.

Claims are evaluated one at a time and an exception is recorded as the answer rather
than aborting the run. That is not defensive scripting: PostGIS genuinely *raises* on
some geometries — `ST_Contains` on an unclosed ring errors with
`ptarray_contains_point called on unclosed ring` instead of returning false. A
reference that collapsed that into `false` would hide the distinction between "this
point is outside" and "this predicate has no defined answer for this shape", and a
candidate stack returning false there would look correct.

Usage:
  scripts/geo-fixtures-reference.py [--image postgis/postgis:16-3.4] [--out PATH]

Requires Docker. Nothing here runs in CI: the output is committed, so the test that
compares against it needs no database.
"""

from __future__ import annotations

import argparse
import json
import pathlib
import subprocess
import sys

ROOT = pathlib.Path(__file__).resolve().parents[1]
CASES = ROOT / "tests/fixtures/geo/cases.json"
DEFAULT_OUT = ROOT / "tests/fixtures/geo/postgis-expected.json"

# One helper functions the claims call, so a predicate that raises becomes a recorded
# answer instead of a failed run. `EXECUTE ... INTO` keeps the claim SQL as data, so a
# fixture cannot become a statement.
PRELUDE = """
CREATE OR REPLACE FUNCTION eval_json(q text) RETURNS jsonb AS $fn$
DECLARE
    result jsonb;
BEGIN
    EXECUTE q INTO result;
    RETURN result;
EXCEPTION WHEN OTHERS THEN
    RETURN jsonb_build_object('error', SQLERRM);
END;
$fn$ LANGUAGE plpgsql;
"""


def sql_literal(value: str) -> str:
    return "'" + value.replace("'", "''") + "'"


def claims_for(case: dict) -> list[tuple[str, str]]:
    """Return (claim id, SQL producing one json object) for a case."""
    # The fixture already carries a complete GeoJSON geometry; wrapping it again would
    # make `coordinates` an object and every claim raise, which is a reference that
    # agrees with nothing while looking like it ran.
    geom = sql_literal(json.dumps(case["geojson"]))
    base = f"ST_SetSRID(ST_GeomFromGeoJSON({geom}::text), 4326)"
    cid = case["id"]
    claims = [
        (
            f"{cid}|polygon",
            "SELECT jsonb_build_object("
            f"'case', {sql_literal(cid)}, 'kind', 'polygon',"
            f"'is_valid', ST_IsValid({base}),"
            f"'is_empty', ST_IsEmpty({base}),"
            f"'area_planar', ST_Area({base}),"
            f"'area_geodesic', ST_Area({base}::geography),"
            f"'point_on_surface', ST_AsText(ST_PointOnSurface({base}))"
            ")::text",
        )
    ]
    for label, (lon, lat) in case["points"].items():
        point = f"ST_SetSRID(ST_MakePoint({lon}, {lat}), 4326)"
        # `contains` is the predicate a boundary would be built on. `covers` is the
        # superset that includes the boundary, so the pair separates "strictly inside"
        # from "on the edge" — the distinction a candidate stack most often gets wrong.
        claims.append(
            (
                f"{cid}|{label}",
                "SELECT jsonb_build_object("
                f"'case', {sql_literal(cid)}, 'kind', 'point', 'label', {sql_literal(label)},"
                f"'contains', ST_Contains({base}, {point}),"
                f"'covers', ST_Covers({base}, {point}),"
                f"'distance_deg', ST_Distance({base}, {point}),"
                f"'distance_m', ST_Distance({base}::geography, {point}::geography)"
                ")::text",
            )
        )
    return claims


def build_query(cases: list[dict]) -> str:
    parts = [
        "SELECT jsonb_build_object("
        "'kind', 'meta',"
        "'postgis', postgis_lib_version(),"
        "'postgres', current_setting('server_version')"
        ")::text"
    ]
    for case in cases:
        parts.extend(f"SELECT eval_json({sql_literal(sql)})::text" for _, sql in claims_for(case))
    # `client_min_messages` is lowered because PostGIS emits a NOTICE for the
    # self-intersecting fixture. It is a real signal and it is recorded in the case's
    # own answer (`is_valid` false), so it must not also be interleaved into stdout
    # where it would read as a malformed JSON row.
    return "SET client_min_messages TO error;\n" + PRELUDE + " UNION ALL ".join(parts)


def run(image: str, query: str) -> list[dict]:
    """Start the image, run the union once, one JSON object per line."""
    escaped = query.replace("'", "'\\''")
    script = (
        "set -e; docker-entrypoint.sh postgres >/tmp/pg.log 2>&1 & "
        "until pg_isready -q; do sleep 0.5; done; "
        # A fresh container answers readiness against a *temporary* init server, so the
        # first psql attempts fail with "database does not exist". Retrying the query is
        # what waits for the final cluster; waiting on readiness is not.
        "for attempt in $(seq 1 40); do "
        "  if out=$(psql -v ON_ERROR_STOP=1 -U postgres -d postgres -tAc "
        f"'{escaped}' 2>/tmp/psql.err); then "
        "    printf '%s\\n' \"$out\"; exit 0; "
        "  fi; "
        # Retry on any failure rather than matching error text: the temporary init
        # server is stopped part-way through startup, which surfaces as "terminating
        # connection due to administrator command" — one of several shapes the same
        # transient takes. SQL-level errors are already caught inside the database by
        # `eval_json`, so a failed psql here is always infrastructure, never a fixture.
        "  sleep 1; "
        "done; cat /tmp/psql.err >&2; exit 1"
    )
    result = subprocess.run(
        [
            "docker",
            "run",
            "--rm",
            "-e",
            "POSTGRES_PASSWORD=reference-only",
            image,
            "bash",
            "-c",
            script,
        ],
        capture_output=True,
        text=True,
        timeout=420,
    )
    if result.returncode != 0:
        sys.stderr.write(result.stderr[-4000:])
        raise SystemExit("postgis reference run failed")
    rows = []
    for line in result.stdout.splitlines():
        line = line.strip()
        if line.startswith("{"):
            rows.append(json.loads(line))
        elif line:
            # Anything else is server chatter, not an answer; keep it visible rather
            # than swallowing it, because silently dropping output is how a truncated
            # reference becomes a passing test.
            print(f"  (reference noise) {line}", file=sys.stderr)
    if not rows:
        raise SystemExit("postgis returned no JSON rows")
    return rows


def main() -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument("--image", default="postgis/postgis:16-3.4")
    parser.add_argument("--out", type=pathlib.Path, default=DEFAULT_OUT)
    args = parser.parse_args()

    cases = json.loads(CASES.read_text(encoding="utf-8"))
    rows = run(args.image, build_query(cases))

    meta = next(row for row in rows if row.get("kind") == "meta")
    polygons = {row["case"]: row for row in rows if row.get("kind") == "polygon"}
    points = [row for row in rows if row.get("kind") == "point"]

    payload = {
        "_source": (
            "scripts/geo-fixtures-reference.py — answers produced by PostGIS, never by the "
            "candidate stack the comparison is against"
        ),
        "image": args.image,
        "postgis_version": meta["postgis"],
        "postgres_version": meta["postgres"],
        "_error_semantics": (
            "a claim carrying 'error' means PostGIS raised rather than answering. A candidate "
            "that returns a boolean where PostGIS raised is not more correct: it is answering a "
            "question PostGIS declines to answer, and the difference must be stated, not averaged away"
        ),
        "polygons": polygons,
        "points": points,
    }
    args.out.write_text(json.dumps(payload, indent=2, sort_keys=True) + "\n", encoding="utf-8")

    print(f"wrote {args.out.relative_to(ROOT)}")
    print(f"  postgis {meta['postgis']} on postgres {meta['postgres']}")
    for cid, row in polygons.items():
        if "error" in row:
            print(f"  {cid:18} polygon claim raised: {row['error']}")
        else:
            print(f"  {cid:18} valid={str(row['is_valid']):5} area={row['area_planar']:.6f}")
    raised = [row for row in points if "error" in row]
    print(f"  point claims that raised in postgis: {len(raised)}/{len(points)}")
    for row in raised:
        print(f"    {row['case']}/{row['label']}: {row['error']}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
