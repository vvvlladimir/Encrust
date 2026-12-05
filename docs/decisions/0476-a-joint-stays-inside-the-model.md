# 0476. Keep a joint inside the model, with no gauge and no room for glue

- **Status:** Proposed
- **Date:** 2026-12-01

## Context

A socket was sounded at its rim alone, so on a side that leans in its wall could come to nothing
at its floor. A key on a flat cut was not sounded at all, and its groove came out of the model. A
dovetail's groove ran out of both ends and could come out of a side along half its length.

The panel of ADR 0475 had also grown past what a person sets: a gauge, a depth for glue, and lists
of the magnets and rods sold beside the fields that take any size.

## Decision

- **Walls.** Every fixing keeps its wall as far down as its socket goes. A key, on a flat cut as
  on a curved one, keeps to the part of the face where both halves are deep enough.
- **The dovetail.** Its groove is closed at one end, 0.8 mm inside the model, and open at the
  other. A rail whose groove is not inside, walls and floor, along one run of at least half of
  it is tried shallower, then refused.
- **Gone.** The joint gauge, in the window, `encrust test-print joint` and an agent's
  `write_test_print`; with it the edge from `core-samples` to `core-joint`. `Joints::glue_mm`,
  `--joint-glue` and `joint_glue_mm`: a socket is as deep as what goes in and the clearance. The
  lists of magnets and rods sold.

A project that holds `glue_mm` still reads, the number ignored. How the room is sounded is
`docs/design/joints.md`.

## Consequences

- A fixing may stand further in, be shorter or be refused where it went in before, and `Fit` says
  so before the cut.
- Two exits stay, as the joints cannot work without them: a dovetail's open end, and the edge of
  the face cut away for a ball that tilts.
- A dovetail slides on from one end only. The direction turned half round does not always change
  which: the end less of the rail is out of the model along is the open one.
- Sounding is by rays at most 0.8 mm apart for a fixing and 0.4 mm for a dovetail. A hole in the
  model narrower than that can be missed. Reopen if one is.

## Alternatives considered

### Measuring the distance from the socket to the surface

It is exact against a hole from any side, but the length that fits then has to be searched for,
at every spot and size tried. Rays give it at once.

### A dovetail closed at both ends

Nothing would come out, and the halves would not go together.

### What won, and what it costs

Walls are read square to the cut, so a socket in a steep cone is told it may go a little less deep
than its walls allow.
