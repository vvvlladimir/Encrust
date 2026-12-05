# 0474. Paint a figure into parts by the spectrum of its patches, at three counts it offers

- **Status:** Proposed; amended by 0481: the cutting order played through, one loop a part
- **Date:** 2026-11-30

## Context

ADR 0472 painted a figure by a merge tree: patches joined two at a time, the cheapest border
first, read at a precision from 0 to 1. On ten figures of the recipe bench and three of the
user's own, a person judged its parts the most natural on three or four; it decides each join
alone and early, so one cheap join can swallow a neck, and its bounds were set by hand on a
few miniatures. A method that weighs every border at once and takes the number of parts from
the model did best on six or seven of the same figures, with seams half as jagged (a mean
turn of 21° at a seam's corner against 40°). It costs more: a straight implementation took 16
s to read a figure of 1.5 million faces and 9 to 30 s more for each count of parts.

## Decision

`core-segment` paints by the spectrum of the model's patches; how it works is
`docs/design/segmentation.md`. In short:

- **Patches.** Seeds a walk of 1% of the diagonal apart, by farthest-point sampling from the
  most central face; every face to the seed cheapest to reach, a step costing 0.1 of its
  length and 0.9 of its fold, each against its mean, a fold in twenty times a fold out; the
  seeds moved to their patches' middles up to three times.
- **Joining.** Two passes of the cheapest border first, on one cost of fold, neck and size:
  down to 5% of the patches, then until no patch of a shell holds 0.2% of the surface or less.
- **Spectrum.** Each shell's patches clustered at once: four views of how alike two touching
  patches are, the sum of their normalised Laplacians, its eigenvectors, k-means.
- **Counts.** Low, middle and high are three counts read off the spectrum, peaks of its
  locally normalised eigengap each at least half as many again as the one before; each only
  splits the parts of the one below, shell by shell.
- **Seams.** In a band of 2% of the diagonal round each border, alpha-expansion over a
  Boykov–Kolmogorov cut shortens the seam where moving it costs little; each part keeps as
  many pieces as it had.

The work is f64 inside the crate. `segment(mesh)` does all a count does not change, once;
`Segmentation::parts(step)` paints one count, the seams smoothed. Precision is
`core_engine::project::PartsPrecision`, `low`, `middle` or `high`, saved in the project and
carried by `PartCuts::Found`; the command line takes `--parts low|middle|high` and no number,
the window three choices, each count painted off the drawing thread and kept once painted.

Speed comes from what the method allows without changing a face: the 32 candidates for the
central face walked side by side, each face's neighbours kept beside it, the farthest face
kept by a tournament tree rather than a growing heap, every band's cut side by side, and the
Boykov–Kolmogorov cut in place of Dinic's. On the same 1.5-million-face figure, reading takes
6.4 s against 16 s and a count 0.8 to 1.8 s against 9 to 28 s, every face painted as the
straight implementation paints it on that figure and three of the bench.

## Consequences

- The window waits a second or two for a new count on a large figure, not a frame; a count
  painted once comes back at once. Merging and brushing are unchanged.
- The counts come from the model: a figure offers its own three, and there is no slider.
- A smooth body with few folds is still divided into the count its spectrum asks for: a ball
  comes in patches, a dumbbell in two halves at its rod's middle, a long limb in slices at
  high. This is the method's main failing; a seam with no fold under it to reject a split is
  the next thing to try, measured on the same figures.
- Loops and the cut along them are unchanged (ADR 0472, 0473).
- Constants are those of the reference the method was written from, kept so a painting can
  be checked face by face against it; tuning them waits for figures a person has divided.

## Alternatives considered

### Keep the merge tree

Instant at any precision and simpler, but less natural parts on most figures and jagged seams;
what it did best, a figure whose parts are all thin limbs, the spectrum mostly matches.

### The spectrum plus thickness, isoline seams and a printability check

Tried on the same figures: thickness as a fifth view moved the counts without better parts,
isoline seams along face edges came out more jagged than the smoothed ones, and merging what
cannot be cut lost the high count's meaning. Not taken; the bench is kept outside the
repository to try them again.

### A neural part segmenter

Better parts on any shape, but hundreds of megabytes of weights, a GPU and their licences.

### The spectrum, and what it costs

Seconds where the tree was instant, roughly twice the memory of the mesh while reading, the
smooth-body failing above, and a precision that is three words rather than a number.
