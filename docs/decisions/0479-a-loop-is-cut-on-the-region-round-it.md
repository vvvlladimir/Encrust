# 0479. Cut a loop on the region round it, not the whole piece

- **Status:** Proposed
- **Date:** 2026-12-02

## Context

A cut into parts (ADR 0472, 0478) takes the parts off a leaf first, so nearly every cut is
of the one large piece left: on a 1.49 M-face figure, 15 of 16 cuts are of 1.2–1.4 M faces,
one after another. Each cut makes about ten passes over that whole piece, though a loop and
its cap touch a few per cent of it. Measured on that figure, the sum of its 15 cuts:

| Pass | s |
|---|---|
| weld, adjacency, hierarchy and walk before the cut (`cut_round`) | ~4 |
| sheet split along the line (`split_along`) | 3.2 |
| winding tree of the piece, for the cap's field | 3.1, 1.0 since built in parallel |
| contours and sides | 2.3 |
| cap on the field (`Field::of`, refits, clearing) | 4.8 |
| halves put together, cavities found (`nested`) | 3.3 |
| both halves checked sound (`diagnose`) | 0.75 |

Taken before the hierarchy was built once a cut and pieces were found without a hash map;
the whole read now takes 16.5 s, against 26.5 s. What is left still grows with the piece,
not the loop, and the window waits on it at the Cuts step (see "In the window",
`docs/design/segmentation.md`).

## Decision

A loop is cut on its region: the faces within reach of the loop and of the box of its cap's
field, taken out of the piece with a map back to it. `severed` runs on the region as it runs
on a piece now. The rest of the piece is given to a side by one pass of connectivity over
the faces the cut did not touch, a region face's side carried across the region's border.
The two halves are then the region's halves joined to those faces. The winding of the whole
piece stays the field's inside test, built once a piece and carried over to its rest where
the cut left it unchanged.

## Consequences

- A cut costs one pass over the piece (side by connectivity, halves copied out) and the rest
  over the region; on the figure above an estimated 3–4 times less, to be confirmed by a
  `criterion` bench of `cut_along` on a large body before the change lands.
- The region's border is a new place for a cut to go wrong: a loop whose cap or skirt
  reaches past it. The region is widened and the cut tried again, at most twice, then the
  whole piece is cut as now.
- `severed`'s soundness check reads the region alone; a fault elsewhere in the piece is no
  longer found per cut, but once, by the check after the cut.
- Reopen if a profile shows the connectivity pass or the halves' copy dominating, or the
  wider retry being taken on more than a few loops of the recipe bench.

## Alternatives considered

### Keep cutting the whole piece, each pass made faster

Every pass can be tuned (parallel, without hash maps), as some already are; each stays
linear in the piece, so a figure twice as fine waits twice as long whatever is tuned.

### Carry each pass's data from a piece to its rest

Adjacency, hierarchy and winding of the rest differ from the piece's only round the cut.
Patching them is as much code as the region and touches every structure's layout.

### The region, and what it costs

A second way through `severed`, with a fallback to the first; the map from region to piece
and back is new code that every later change to the cut must keep right.
