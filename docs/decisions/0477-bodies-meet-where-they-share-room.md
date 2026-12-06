# 0477. Keep a cut's cap inside the model, and take bodies to meet only where they share room

- **Status:** Proposed; its rings further in superseded by 0478
- **Date:** 2026-12-01

## Context

`crossings` counts touching (ADR 0392). The parts of a cut model lie against each other, so a
figure cut into 10 parts had 11 pairs meeting with nothing moved. Most of it is rounding of
the surface they share, some 1e-6 mm, as a later cut splits one side of a cap and not the
other. Some was the cut's fault: between its points a cap's flat triangles came out through
the model beside the rim, and both sides held the fold, up to 0.35 mm deep and of no thickness.

## Decision

**A cap keeps inside the model** (`sever/clear.rs`). Its triangles that pass through the
surface are halved and the points made put under it along the loop's normal, so the cap stays
one height a point and cannot fold. Where that leaves more than 2 µm, the sheet is tried with
half the surface's lean and with none, and a cut into parts goes on to the loop's next ring.
The model's own triangles and the rim are not touched.

**Two bodies meet where they share room**: beside a place their faces cross, some point lies
5 µm or more inside both. Touching does not count. No model remembers what it was cut from, so
a saved project, the command line and a file cut elsewhere are answered alike.

## Consequences

On the figure, cut plain at middle and high precision, no vertex of a part lies over 5 µm in
another, against some 700, and no pair meets. With pins at middle one pair of 17 parts does,
at a loop with no other ring, whose cap stays 0.13 mm out. Of 16 bench figures 12 come out
with none, and four keep folds up to 0.02 mm deep. Models stood face to face print as one and
are not warned of.
A cap over rings that cross each other, of a model that crosses itself, is left as it is.

## Alternatives considered

### Remembering what each piece was cut from

It hides folds rather than removing them, is lost with the window or wants a place in the
file, and knows nothing of parts cut elsewhere.

### A body taken in by 5 µm all over, asked again

A wedge thinner than that turns inside out, and crosses what it only touched.

### One depth under which crossing faces only touch

A fold of no thickness reaches 0.35 mm: a depth that clears it hides models truly fused.

### The option that won, and what it costs

A cap is cleared after it is fitted, a pass over its triangles a cut, and a sheet that cannot
be cleared costs a ring. Asking for shared room takes a depth query beside each crossing, and
two bodies fused by less than 5 µm are taken to touch.
