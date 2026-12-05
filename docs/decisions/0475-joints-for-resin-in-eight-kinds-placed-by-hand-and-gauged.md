# 0475. Join a cut by what cured resin needs: eight kinds, placed by hand, fitted to the resin

- **Status:** Proposed; its gauge superseded by 0476; the window no longer warns of ordinary resin cracking
- **Date:** 2026-12-01

## Context

ADR 0306 gave a cut four kinds of joint and 0471 carried them over a curved seam. Four kinds do
not cover what resin prints are put together with. A resin pin breaks in a thin limb, where a
brass rod holds. A straight peg has to be guided in. A single round peg lets the halves turn. A
flat part wants to slide on, and a head to move. Every fixing stood where the spread put it, on
a detail if that was widest. And the clearance took no account of the resin, though drain plugs
already do (ADR 0313).

## Decision

- **Kinds.** `JointKind` gains `Frustum`, `Rod`, `Dovetail` and `Ball`. A snap, a thread and a
  T-slot stay out: cured resin cracks, or a kind here does the same with no overhang.
- **Profiles.** Pins, dowels and frusta take a `Profile`: round, D, hexagon, square or triangle.
  A socket's sides stand the clearance off the peg's, whatever the profile.
- **Flipped.** `Joints::flipped` hands what stands on the lower half to the upper. The seam is
  read turned over and the two halves' work changes places, so no kind knows of it.
- **By hand.** `Joints::at` is where each fixing stands, in the cut model's space; empty, they
  are spread. `Fit::spots` says what became of each, with a `Refusal` where it cannot stand.
  `Joints` is therefore no longer `Copy`. The window keeps the points with the line it draws,
  out of the project.
- **The resin.** A front end hands `Drift`, what the resin's own offsets open a fit by while its
  tolerance compensation is off. It is taken off the clearance drawn. The clearance itself stays
  what the print is to have, 0.1 mm. `slicing.hole_drift_mm` joins the report beside
  `fit_drift_mm`.
- **Gauge.** `core_samples::joint_gauge` builds a joint as set into five pairs of small blocks,
  by the same `cut_and_join`, at 0 to 0.2 mm. `core-samples` takes `core-joint` for it.
- **Refused by name.** `JointError` gains `NotFlat` (a dovetail on a curved seam), `NoTip`,
  `NoGrip` and `OutOfRange`.

Every field added has a serde default, so an older project reads as it was. How each kind is
sized and built is `docs/design/joints.md`.

## Consequences

- The window, the command line and an agent set all of it through one `Joints::asked`.
- The gauge prints the very joint the cut builds. A change to a shape changes its gauge.
- A ball's lip has to be narrower than the ball, so a small ball at a wide clearance needs a
  tighter grip. Ordinary resin cracks as it goes in, and the window says so.
- `core-samples` now builds with the boolean engine under it.
- Reopen when a key or a dovetail has to be placed by hand, or a joint has to follow an
  assembly that is not straight.

## Alternatives considered

### A trait for each kind

Five of the eight differ in two bodies and a depth, and share the placing, the sounding and the
search for what fits. A trait would spread those over eight files to save two matches.

### The gauge in `core-joint`

It needs no new edge. But `core-samples` owns what is printed to learn something, and a gauge
beside the fixings would be a second home for that.

### The clearance kept in the resin's profile

One number would serve every joint. But the tolerance offsets the fit gauge gives already say
the same of the resin. Two numbers for one thing drift apart.

### What won, and what it costs

`Joints` grows to eight kinds' numbers, and a front end's panel to eight sets of rows. Dropping
`Copy` puts a clone at every place it is handed on.
