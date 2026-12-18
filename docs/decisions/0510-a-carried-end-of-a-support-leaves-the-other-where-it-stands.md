# 0510. A carried end of a support leaves the other where it stands

- **Status:** Accepted
- **Date:** 2026-12-18

## Context

A hand could not put a support where it wanted it. A tip held alone stood its trunk again under
itself (ADR 0244), so a foot placed by hand was lost with the next move of the tip. A small pillar
was grown again from its contact at every step (ADR 0438): bends made by hand went, its foot could
not be moved without its tip, and what was grown was then refused for coming nearer the model than
a column may. On one sample figure 11 of 34 small pillars were refused where Generate had stood them.

## Decision

- **An end carried leaves the other.** A tip takes its neck along; its foot stays while 45 degrees
  reach it, on a knee or on joints lowered for it. Past that a support of one tip stands straight
  under its neck again, as before, and one of several gives way at its joints (ADR 0436). A foot or
  a trunk carried leaves the tip, but for a pillar of one strut, which its trunk carries whole.
- **A small pillar keeps its shape.** What is held moves, the rest stays. The bend that squares a
  moved end off its face is made anew there. Where the bends leave it nowhere to stand it runs
  straight between its ends; with the tip in hand and that refused too, it is grown again.
- **A hand keeps 0.2 mm of air**, `LEAST_AIR_MM`, not the profile's clearance. What stood nearer may
  stand as near again. Growth looks for a small pillar with that air first and takes a nearer one
  only where there is none.
- **A tip is carried from how its support stood at the press**, as every other part is.

This replaces the first three points of ADR 0438 and the trunk following a lone tip of ADR 0244.

## Consequences

Both ends can be placed one after the other, and taking the hand back takes the support back. A
small pillar may lean where a fresh Generate would stand it straight. One stretched past its longest
run is refused as too long unless its tip is in hand. Generate stands some small pillars elsewhere
than it did. Reopen if hand-moved supports at 0.2 mm are found grown onto the model.

## Alternatives considered

### Warn and let it stand wherever it is put

The most freedom, but slicing would print a support the program knows will fail.

### Let the foot follow the tip with a key held

Keeps the old drag for those used to it, at the cost of a second meaning for one gesture.

### Leaving the other end, and what it costs

Carrying a whole support takes two drags, one for each end, where a tip alone did it before.
