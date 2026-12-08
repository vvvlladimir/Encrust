# 0475. Stand every fixing on a curved seam the one way its halves come apart

- **Status:** Proposed
- **Date:** 2026-12-06

## Context

ADR 0306 joins a plane cut: it reads the cut face as the triangles a plane capped, and stands
every pin, dowel, magnet and key square to that plane. A cut along a line (ADR 0470) has a
curved seam, a loop's cap or the sheet a knife sweeps, whose faces lie in no one plane. A
fixing square to the seam where it stands would point a different way at each spot; two such
pins jam, and the halves do not go back together. A loop's cap is a smooth sheet, and 2–18 %
of it faces against the loop's normal: on three figures 6 of 16 seams were refused for it,
though most come apart along a way a few degrees off.

## Decision

A seam is `core_joint::Seam`, a plane plus the surface where the cut is curved; a plane cut is
`Seam::flat`, a seam of zero height. One type, not a trait.

- **One way apart.** `Seam::curved` keeps the way it is given (a loop's normal, square to a
  knife's chord) where the seam comes apart along it: all but 5 % of its area faces along it.
  Otherwise it takes the middle of the narrowest cone round the seam's normals, all but 1 % of
  its area, by Bădoiu and Clarkson's walk (96 steps), and turns it toward the faces still
  against it, 1.5° a step, at most 16 steps; nearer square than a cosine of 0.1 is refused.
  A seam with no such way is `JointError::NotRelief`, its halves left plain with the reason.
- **The face.** The lower half's faces within 1 µm of the seam (`faces_on`) are its cap, drawn
  flat on the plane and read from there as 0306 reads a face.
- **Height and rise.** Each fixing stands at the seam's height over its spot, read by rays
  through the seam's `Bvh`, and points along the way apart. A socket starts, and a pin sinks,
  as far as the seam rises or falls round its rim.
- **The stroke.** What stands out of the seam is no longer than the halves go together before
  a corner sinks 0.2 mm into the other, the rim aside; under 10 mm along its own way, the way
  round it that gives most is taken. A key taller than that is `JointError::Blocked`.
- **Key.** Its band stands at the seam's height over each point, where the upper half is deep
  enough for the groove, down to half as tall.

`core_joint::join_along` joins the sides of a line cut, and `Edit::CutAlong` carries `joints`.

## Consequences

- Every fixing on a seam points one way, so the halves slide straight together; a plane cut is
  built exactly as before. On the three figures 13 of 16 seams take a joint instead of 9.
- A seam taken at a new way puts its fixings at a slant to the loop.
- A knife that doubles back along its chord, or a seam folded over itself, is cut, not joined.
- A hollow model's curved seam is joined on its shell, with no pillars over the cavity. Reopen
  when it needs them, or when a seam whose way the cone misses is seen.

## Alternatives considered

### A fixing square to the seam where it stands

It would stand the fixings deepest; on a dome the pins splay, and the halves cannot be pushed
together over them.

### The mean of the seam's normals

Set by the loop alone whatever the cap's shape; it is the loop's normal again.

### Accepting any share facing the wrong way

Folded seams would pass, and their fixings jam where the seam doubles over.

### The option that won, and what it costs

A seam has to be a relief over one plane. Each spot costs rays for its height and rise, and
the cone walk some milliseconds a seam.
