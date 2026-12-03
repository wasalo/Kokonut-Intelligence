# ADR-ICP-010 spike — geometry measurement, and the decision it supports

**Date:** 3 December 2026
**Status of ADR-ICP-010:** unchanged — *Deferred pending crate and differential
evaluation*. This spike narrows the deferral with numbers. It does not lift it.
**Phase 1 registry geometry:** still **point-only**. No boundary, polygon or geometry
field is added by this spike.

## What the ADR asked for

> select a deterministic wasm-compatible Rust geometry stack and prove it against
> reviewed PostGIS fixtures for validity, containment, area, and coordinate edge cases.

Four claims to measure: **validity**, **containment**, **area**, **coordinate edge
cases**. "Reviewed" is the load-bearing word: if the expected values were produced by
the candidate stack, the comparison would be circular and would prove nothing.

## What was built

| Piece | Where | Why it is this shape |
|---|---|---|
| Fixture cases | `tests/fixtures/geo/cases.json` | Nine shapes chosen to discriminate, not to be representative. Each carries a `why` naming the claim it tests |
| PostGIS answers | `tests/fixtures/geo/postgis-expected.json` | Produced by PostGIS 3.4.3 / PostgreSQL 16.4 and committed, so the comparison needs no database in CI |
| Reference generator | `scripts/geo-fixtures-reference.py` | Where "reviewed" comes from. Records the exact versions with the values |
| Candidate measurement | `rust/crates/kokonut-geo-eval/` | Spike-only crate; a measurement that ships itself is how a deferred ADR becomes implemented by accident |

The reference generator records a **raised exception as an answer**, because PostGIS
genuinely raises on some geometries rather than returning false. Collapsing that into
`false` would erase the difference between "this point is outside" and "this predicate
has no defined answer for this shape".

## Measured results

Candidate: `geo` 0.29 (pure Rust, no C dependency, compiles for
`wasm32-unknown-unknown`).

**Wasm cost:** 92,364 bytes for a cdylib that links `geo` + `geojson` and exports one
area function, against `kokonut_core`'s 1,306,245 bytes — **+7.1%** if adopted. An
earlier build measured 360 bytes: nothing referenced the geometry code, so LTO
removed all of it. That number would have suggested geometry is free.

**Area (planar degrees):**

| Fixture | PostGIS | `geo` 0.29 | Result |
|---|---|---|---|
| `simple-square` | 16 | 16 | agree |
| `square-with-hole` | 32 | 32 | agree (hole subtracted) |
| `bowtie` | 0 | 0 | agree |
| `dup-vertex` | 16 | 16 | agree |
| `unclosed-ring` | **8** | **16** | **divergence** |
| `antimeridian` | 716 | 716 | agree on the planar reading |

**Containment:** agrees on all 13 valid-shape point claims, including on-edge and
on-vertex points, which are the ones a naive ray-cast gets wrong.

**Validity: not expressible.** `geo` 0.29 has no `ST_IsValid` equivalent. This is not a
gap that tolerance can paper over.

## The two findings that decide it

### 1. An unclosed ring is answered, not refused — and the answer is twice the reference

PostGIS calls the ring invalid and reports area 8. `geo` computes the shoelace of the
four given points and reports **16**. The stack has no way to know the ring was meant
to be closed, so it answers confidently and is wrong by a factor of two.

A point read can be visibly wrong to a human looking at a map. An area that is exactly
double is not visibly wrong: it is a number in a field, and it flows into anything
computed from it.

### 2. Agreement on an invalid shape is indistinguishable from correctness

On the bowtie, both PostGIS and `geo` report the visually-inside point as **not
contained**. That looks like parity. It is not evidence of it: PostGIS returns `false`
*and can tell you the ring is invalid*; `geo` returns `false` and cannot. The same
blindness that makes this agreement possible is what produces the 16-against-8 area
above.

**This is the finding that matters.** A stack that cannot represent "this shape is not
a polygon" will agree with the reference often enough to pass a fixture suite, and be
wrong in the cases where the invalidity is what the caller needed to know about.

### 3. Planar and spherical arithmetics disagree, and the disagreement is not a tolerance

PostGIS answers the antimeridian fixture two ways depending on type:

| Claim | `geometry` (planar, degrees) | `geography` (spherical, metres) |
|---|---|---|
| `straddle` distance | `0.5` degrees | `0` metres |
| `inside containment` | `false` | `false` |
| polygon area | `716` degrees² | `98,315,416,983` m² |

A planar Rust stack can reproduce the first column and cannot reproduce the second.
That is a **choice**, not a defect — but it has to be made explicitly. "Parity with
PostGIS" is not one target; it is two, and they disagree by construction on the
antimeridian.

## Decision

**Boundary geometry is rejected for Phase 1.** Phase 1 stays point-only.

The reason is not that `geo` is bad — it matched planar area on five of six shapes and
containment on all thirteen valid-shape claims. The reason is narrower and harder:

> The ADR requires proving **validity**. The candidate stack cannot express validity at
> all, and the fixture set shows that its inability to do so produces a wrong number
> (area 16 against 8) as well as a plausible one (containment `false`).

Shipping boundaries on a stack that cannot say "invalid" would make the criterion
"current geospatial fixtures pass" true for the fixtures that agree and silently false
for the shapes where invalidity is the point.

## What would change the answer

Each condition is a thing to measure, not a thing to hope:

1. **A validity predicate with measured parity.** Either a wasm-compatible crate with an
   `ST_IsValid` equivalent, or an implemented one whose disagreement rate against
   PostGIS on a larger reviewed corpus is zero *and* which fails closed.
2. **An explicit arithmetic target.** Decide planar `geometry` or spherical `geography`
   per operation, and record it. An antimeridian fixture must then agree with the chosen
   column.
3. **An instruction budget.** Not measured in this spike. A `performance_counter` run
   over validity, containment and area on the fixture set, with a stated ceiling, is the
   remaining number the ADR asks for.
4. **Larger corpus.** Nine shapes can discriminate a stack; they cannot establish parity.
   A real corpus needs the shapes PostGIS users actually produce — collinear runs,
   near-degenerate rings, repeated vertices at scale, and self-touching polygons.

Until 1 and 2 exist, the honest state of "current geospatial fixtures pass" is: **there
are no geometry fixtures to pass, because there is no geometry.** That is the vacuous
condition recorded in the phase 1 plan, and this spike keeps it vacuous deliberately
rather than trading it for a claim with a known wrong answer behind it.
