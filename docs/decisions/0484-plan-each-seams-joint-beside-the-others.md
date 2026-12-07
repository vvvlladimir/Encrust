# 0484. Plan each seam's joint beside the other cuts, by hand first

- **Status:** Proposed
- **Date:** 2026-12-06

## Context

A model cut into parts read each seam's joint alone, sounding the whole piece the loop was cut
from (ADR 0482). Two loops 4 mm apart each found room for a pin, both pins reached into the
part between them, and the parts overlapped once built; a check after building could only
stop the cut. The user asked for joints that never stand in each other's way, the parts going
together, and a pin placed by hand told at once when another cut's joint is in its way.

## Decision

- Seams are planned in one order, those whose fixings are placed by hand first, then in the
  order cut (`core_document::Beside::plan_in_turn`); the Joints step and the cut both use it.
- A seam is sounded against its piece and the seams cut later on its sides (`Nearby` walls).
- Each fixing claims a cylinder (`core_joint::Claim`); a later spot meeting one is passed over
  by a spread, or refused by hand as `Refusal::Taken { cut }`. Claims meet by a separating-axis
  test in closed form; claims and walls past `MOST_REACH_MM` of a seam are dropped.
- What stands out of a curved seam is no longer than the halves go together before a corner
  sinks 0.2 mm into the other, the seam's rim aside; where its own way gives under 10 mm, the
  way round it that gives most is taken. A key taller than that is `JointError::Blocked`.
- A seam may face against its way over 5 % of its area, not 2 %: the stroke catches folds.
- The build-time overlap check and its `ApplyError::JointConflict` go.

## Consequences

- What the Joints step shows is what is built, by construction; no cut stops on a conflict.
- Seams are read one after another, not side by side: a joint changed reads every seam after it
  in the order whose claims change. Reads of a seam are kept by its joint and the claims beside
  it, and whole sets by every joint, so going back reads nothing.
- A seam planned later gets less room; a fixing by hand outranks a spread one everywhere.
- Keys and dovetails stop at the walls but claim no room; two of them on one thin part can
  still cross. Reopen if that is seen.

## Alternatives considered

### Search all seams' spots together (simulated annealing, Luo et al. 2012)

Finds more fixings on crowded parts, at many reads per seam and an answer that moves when any
cut moves. Greedy in a fixed order is stable and as fast as one read a seam.

### An exact boolean check of the built fixings, as before

Exact, but only after building, and it can only refuse: it never moves a fixing.

### Greedy in a fixed order, and what it costs

An earlier seam may take the one spot a later seam needed; the later is then left plain and
named, where a joint search could have shared the room.
