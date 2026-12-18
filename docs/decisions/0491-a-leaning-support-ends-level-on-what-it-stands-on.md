# 0491. End a leaning support level on what it stands on

- **Status:** Accepted
- **Date:** 2026-12-13

## Context

A trunk on the plate runs along its own axis, and its last ring is square to that axis. A
plumb trunk's ring lies flat in its pad or the raft. A leaning one's tilts: it ended where its
low rim was as deep as a plumb one's, so its high rim stood a radius times twice the lean's
sine higher. Under a tall trunk the fillet hides it. A lone tip under a part near the plate
(ADR 0427) has no fillet, leans as far as its head does, and its end hung in the air on the
high side, up to a millimetre over a raft: a lip the first layers print loose, reported as #301.
A head run into the plate was cut by its vertices' height, and left half its end over the plate.

## Decision

**A tube standing on a level is cut on it.** `Tube::floor_z` names the level: the top of the
foot or raft less the bite, or the plate for a head run into it. The tube runs on until its
whole last ring is under that level, a radius times the lean's tangent past its axis, and
`sweep` slides every vertex under it back up its own axis onto it. On a straight run that keeps
a vertex on the wall, so the end is the wall's own section, an ellipse lying in the level.
The soundness check sweeps the tube only to where its axis meets the level: the run past it
is not drawn, and on a steep lean reaches out beside the pad, where a part may stand.

A plumb trunk is cut where it ended before, so nothing changes for it.

## Consequences

A leaning support meets its pad, the raft or the plate all round, by Grow, a click and Auto
alike, and the low lone tips of #301 stand on a whole section rather than a rim. A steep
lean lays a long ellipse: its far end is a radius over the lean's cosine from the axis, which
on a narrow tapering pad can reach its side. Reopen if a pad or the raft shows a support
through its side.

## Alternatives considered

### A ball at the neck

What #301 asked for at first: it brings back the bulge round a short head that ADR 0427 took
away, and leaves the end in the air.

### Clamp the end's vertices straight up

What the plate clamp does for a head run into a model. Moving a vertex up rather than along
its axis pulls it off the wall, so the end is skewed and the last band leans in.

### The option that won, and what it costs

The tube is drawn past the level and folded back onto it, so its last bands lie in the level
as faces of little or no area; the winding fill takes them, inside the pad, the raft or on
the plate.
