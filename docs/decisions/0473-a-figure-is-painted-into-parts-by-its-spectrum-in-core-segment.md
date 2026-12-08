# 0473. Paint a figure into parts by the spectrum of its patches, in `core-segment`, each off along one loop

- **Status:** Proposed
- **Date:** 2026-12-03

## Context

A figure too big for the vat, or printed in pieces to hide supports, is cut into parts a
person would make: head, arms, legs, cape, seams in the folds and necks where glue does not
show. A loop can be cut (ADR 0470) and joined (ADR 0475), but drawing each is slow. The
window shows the parts before they are cut, the command line and an agent ask for the same
with no window (ADR 0456), and a figure has up to 1.5 million faces (rule 7 of
`architecture.md`). A loop cuts a part off only where it is the part's whole border: a band
round a limb, or a foot on a base by two soles, parts nothing off along one of its loops.

## Decision

A new crate, `core-segment`, on `core-geometry` and `rayon` alone, paints a mesh's faces into
parts; the cut stays in `core-volume` and `core-document`. How: `docs/design/segmentation.md`.

- **Patches.** Seeds 1% of the diagonal apart by farthest-point sampling from the most central
  face; every face to the seed cheapest to reach, a step costing 0.1 of its length and 0.9 of
  its fold, a fold in twenty times a fold out; seeds moved to their middles up to three times.
  Two passes of the cheapest border first then join them, a ragged joined patch costing more
  so that smooth regions grow evenly, not one swallowing the rest.
- **Spectrum.** Each shell's patches clustered at once: four views of how alike two touching
  patches are, the sum of their normalised Laplacians, its eigenvectors, k-means.
- **Counts.** Low, middle and high (`PartsPrecision`) are three peaks of the spectrum's locally
  normalised eigengap, each splitting only the parts of the one below. Seams are shortened in
  a band of 2% of the diagonal by alpha-expansion over a Boykov–Kolmogorov cut.
- **One loop each.** The cutting order is played through: a part that would come off along
  more than one loop, or along a closed loop under 4 mm across, joins the part beside its
  longest loop, until none does, at most once per part.
- **Cut.** `Edit::Parts { object, cuts, joints, own_joints }` (`core-edit`) cuts along
  `PartCuts::Found { precision }` or `PartCuts::Drawn { loops }`, leaves first, each loop on
  the piece it lies nearest, along its painted line; a loop that cuts nothing is tried once
  more at the end, then reported in `Report::Parts::failed`. One edit, one undo.

The work is f64 inside the crate. `segment(mesh)` does once all a count does not change, and
`Segmentation::parts` paints a count. The command line takes `--parts low|middle|high` or
`--parts-loops`, `encrust render --parts` draws each part its own colour, an agent asks
`set_shape` for `parts`.

## Consequences

- On 1.5 million faces a read takes 6.4 s and a count 0.8 to 1.8 s, off the drawing thread;
  a count painted once comes back at once. Merging and brushing are instant.
- The counts come from the model, three words rather than a number, and no slider.
- Every loop cuts, and the painter gives fewer parts than its count: 39 became 4 on a 32 mm
  figure. A part too small for a joint is not offered; reopen if a user loses one they wanted.
- A smooth body with few folds is still divided as its spectrum asks: a long limb in slices
  at high. A dumbbell loses a ball at its fold, as the shape term lets its rod stay whole.
- Constants are the reference's, the shape term the reference leaves off switched on at 0.05:
  without it 0.02 mm of noise changed a dumbbell's parts 11 times in 12.

## Alternatives considered

### A merge tree over patches

Patches joined two at a time, the cheapest border first, read at any precision instantly. A
person judged its parts the most natural on three or four of thirteen figures against six or
seven, with seams twice as jagged: one cheap early join can swallow a neck.

### Thickness clusters and a graph cut; isolines of concavity fields

The first gives ragged borders and a count that says little of parts (ADR 0307 turned it down).
The second needs seeds for every part and a sparse solver. Thickness as a fifth view moved
the counts without better parts.

### Cut a part off along all its loops at once

A sheet through two loops is two caps the cut does not make, and a hand on a hip would still
interlock.

### A neural part segmenter

Better parts on any shape, but hundreds of megabytes of weights, a GPU and their licences.

### The option that won, and what it costs

Seconds where a tree was instant, twice the mesh's memory while reading, the smooth-body
failing, fewer parts than asked, and one more crate edge (`core-document` → `core-segment`).
