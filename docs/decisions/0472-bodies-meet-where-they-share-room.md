# 0472. Take two bodies to meet only where they share room

- **Status:** Proposed
- **Date:** 2026-12-01

## Context

`crossings` counts touching (ADR 0392). The parts of a cut model lie against each other, so a
figure cut into 10 parts had 11 pairs meeting with nothing moved. Most of it is rounding of
the surface they share, some 1e-6 mm, as a later cut splits one side of a cap and not the
other. The rest was folds of no thickness a cap left through the model, up to 0.35 mm deep,
which the cut now clears (ADR 0470).

## Decision

Two bodies meet where they share room: beside a place their faces cross, some point lies
5 µm or more inside both. Touching does not count. No model remembers what it was cut from,
so a saved project, the command line and a file cut elsewhere are answered alike.

## Consequences

On the figure, cut plain at middle and high precision, no vertex of a part lies over 5 µm in
another, against some 700, and no pair meets. Of 16 bench figures 12 come out with none, and
four keep folds up to 0.02 mm deep. Models stood face to face print as one and are not warned
of.

## Alternatives considered

### Remembering what each piece was cut from

It hides folds rather than removing them, is lost with the window or wants a place in the
file, and knows nothing of parts cut elsewhere.

### A body taken in by 5 µm all over, asked again

A wedge thinner than that turns inside out, and crosses what it only touched.

### One depth under which crossing faces only touch

A fold of no thickness reaches 0.35 mm: a depth that clears it hides models truly fused.

### The option that won, and what it costs

A depth query beside each crossing, and two bodies fused by less than 5 µm are taken to touch.
