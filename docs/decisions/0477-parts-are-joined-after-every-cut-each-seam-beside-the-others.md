# 0477. Join parts after every cut, each seam's joint planned beside the others, by hand first

- **Status:** Proposed
- **Date:** 2026-12-06

## Context

A model cut into parts (ADR 0473) was joined cut by cut: each loop's joint built on its piece
before the next loop cut it. The Joints step reads every seam with nothing joined, so the
seams it showed were not those the cut joined: a joint rebuilds its whole piece and a later cut
walks other triangles. A seam near the limit of coming apart (ADR 0475) took a joint shown as
none, or lost one shown. And each seam was read alone against its whole piece: two loops 4 mm
apart each found room for a pin, both reached into the part between them, and the parts
overlapped once built; a check after building could only stop the cut.

## Decision

- **Cut, then join.** Every loop is cut plain first (`cut_plain`); then each seam's joint is
  planned on that seam (`Joinable::planned`) and its work done to the parts its halves were cut
  into (`core_joint::work_planned`, a `Reach` naming the `Workpiece`s). A half's work goes to
  the parts whose surface comes within its bounding sphere; what it puts on goes to the nearest.
- **In turn.** Seams are planned in one order, those with fixings placed by hand first, then as
  cut (`core_document::Beside::plan_in_turn`); the Joints step and the cut both use it. A seam
  is sounded against its piece and the seams cut later on its sides (`Nearby` walls).
- **Claims.** Each fixing claims a cylinder (`core_joint::Claim`); a later spot meeting one is
  passed over by a spread, or refused by hand as `Refusal::Taken { cut }`. Claims meet by a
  separating-axis test in closed form; claims and walls past `MOST_REACH_MM` are dropped.
- **Alike.** Each cut reads its piece in an order its triangles alone set
  (`in_canonical_order`), however a boolean shuffled it.

The build-time overlap check and its `ApplyError::JointConflict` are gone.

## Consequences

- What the Joints step shows is what is built, by construction; no cut stops on a conflict.
- On a 1.5 million-face figure of 11 parts the cut takes 12 s, where joining each cut as made
  took 18 s. Every cut sorts its piece once, `n log n` in its faces.
- Seams are read one after another: a joint changed reads every seam after it whose claims
  change. Reads are kept by joint and claims, so going back reads nothing.
- A seam planned later gets less room; a fixing by hand outranks a spread one everywhere.
- Work reaching past its nearest part is split by the sphere test, and keys and dovetails stop
  at the walls but claim no room. Reopen if a joint is seen on a part it should not touch, or
  two keys cross on one thin part.

## Alternatives considered

### Join each cut as it is made, the Joints step doing the same

The Joints step would cut and join every loop in turn to show a seam, as slow as the cut on
each change of a joint's size.

### Search all seams' spots together (simulated annealing, Luo et al. 2012)

More fixings on crowded parts, at many reads per seam and an answer that moves when any cut
moves. Greedy in a fixed order is stable and one read a seam.

### An exact boolean check of the built fixings

Exact, but only after building, and it can only refuse: it never moves a fixing.

### The option that won, and what it costs

A second path through `core-joint` (`planned`, then `work_planned`) beside `join`, a joint
built on parts it was not read on, and an earlier seam that may take the one spot a later
one needed, which is then left plain and named.
