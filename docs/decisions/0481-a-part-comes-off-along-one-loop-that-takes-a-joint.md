# 0481. Paint a part only where it comes off along one loop that takes a joint

- **Status:** Proposed
- **Date:** 2026-12-03

## Context

A figure painted into parts (ADR 0472) is cut along each part's border, then joined (0480).
`joint-lab` on three figures of 1–1.5 million faces, at the painter's middle precision but for
one at low: 31 of 92 seams took a joint. What failed, and why:

- 21 loops cut nothing. A part bordered the rest along two or more loops: a band round a limb,
  a foot on a base by two soles, a hand on a hip. One loop parts nothing off, and every loop
  cut after it on that piece missed too.
- 32 seams were bare. A 32 mm figure was painted into 39 parts, faces 2–4 mm across; no peg
  of the least automatic size, 1.5 mm with 0.8 mm of wall, fits there.
- Where the face held a 1.5 mm peg 1 mm deep, an automatic peg was refused: one sized from the
  face is 3 mm long and is held only down to half that.

## Decision

- **One loop each.** After smoothing, `Segmentation::parts` plays the cutting order through.
  A part that would come off along more than one loop, or along a closed loop under 4 mm
  across, joins the part beside its longest loop; the order is played again until none does,
  at most once per part. A loop's width is four times the area it spans over its length, each
  corner first averaged over 1 mm along it. An arc closes over an earlier cut, so its width is
  not read.
- **Cut as painted.** Every loop is cut along its painted border; none is redrawn as a
  plane's ring.
- **A short peg at the last.** An automatic peg narrowed to its least, 1.5 mm, is tried once
  more as long as it is wide before the face is left bare.

## Consequences

Every loop cuts, and the painter gives fewer parts than its count: 39 became 4 on the 32 mm
figure, 28 became 9 on another. Painting a figure takes up to a second more, the cutting order
played on its faces. A cut stays on the paint; a loop far out of its plane keeps its folded
cap, and its seam may take no joint (0471).

A part too small for a joint is no longer offered. Reopen this if a figure loses a part a user
wanted apart.

## Alternatives considered

### Cut a part off along all its loops at once

A part between two loops would come off, but a sheet through two loops is two caps the
sever does not make, and the halves of a hand on a hip would still interlock.

### Measure a neck by the distance of its corners from their middle

Twice the RMS distance reads a flattened wrist 5.3 mm across; its face held no 1.5 mm peg.

### Cut a folded loop as the ring of a plane near it

A plane that parts the paint nearly as well lets a folded seam take a joint, but its ring
crossed the paint on limbs whose borders run aslant, where a user sees the cut leave the part.

### The option that won, and what it costs

A figure is painted into fewer parts than its precision asks, and a user who wanted a thin
part apart cuts it by hand. A folded loop still leaves its seam plain.
