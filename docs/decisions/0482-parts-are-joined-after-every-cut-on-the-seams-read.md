# 0482. Join parts after every cut, on the seams the Joints step read

- **Status:** Proposed; amended by 0484: each seam's joint planned beside the others, by hand first
- **Date:** 2026-12-05

## Context

A model cut into parts (ADR 0472, 0478) was joined cut by cut: each loop's joint was built on
its piece before the next loop cut that piece. The Joints step reads every seam with nothing
joined (`joinable_parts`), so the seams it shows are not those the cut joins: a joint rebuilds
its whole piece, and a later cut on it walks other triangles. A seam near the limit of coming
apart one way (ADR 0480) took a joint shown as none, or lost one shown, and a fixing could come
out shorter than shown where a socket was cut before. A cut made again on its old piece also
moved with the order a boolean left that piece's faces in, as the walk breaks ties by index.

## Decision

- Every loop is cut plain first (`cut_plain`); then each seam's joint is planned on that seam
  and its work done to the parts its halves were cut into: `Joinable::planned` hands the work
  back unbuilt, `core_joint::work_planned` does it to the `Workpiece`s a `Reach` names.
- A half's work goes to those of its parts whose surface comes within the work's bounding
  sphere; what it puts on goes to the nearest, and every one loses what it takes out.
- Each cut reads its piece in an order its triangles alone set,
  `core_geometry::in_canonical_order`, so a piece reads alike however a boolean shuffled it.

## Consequences

- The seams joined are the seams the Joints step read and the window shows.
- On the 1.5 million-face figure of 11 parts the cut takes 12 s, where joining each cut as it
  was made took 18 s.
- Work that reaches past the part nearest it is split between parts by the sphere test: a
  fixing on a part's edge can be cut into two parts' surfaces. Reopen if a joint is seen
  shared between parts it should not touch.
- Every cut sorts its piece once, `n log n` in its faces.

## Alternatives considered

### Keep joining each cut as it is made, and read the seams the same way

The Joints step would have to cut and join every loop in turn to show a seam, as slow as the
cut itself on each change of a joint's size.

### Join after every cut, and what it costs

A second path through `core-joint` (`planned`, then `work_planned`) beside `join`, and a joint
built on parts it was not read on; the sphere test decides which of them it touches.
