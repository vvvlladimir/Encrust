# 0471. Stand every fixing on a curved seam the one way its halves come apart

- **Status:** Proposed; its way apart amended by 0480
- **Date:** 2026-11-29

## Context

ADR 0306 joins a plane cut. It reads the cut face as the triangles a plane cut capped, and
it stands every pin, dowel, magnet and key square to that plane. A cut along a line (ADR
0470) has a curved seam: a domed film over a loop, or the sheet a knife sweeps. Its faces
do not lie in one plane, so 0306 finds no face on it. A fixing stood square to the seam
where it is would point a different way at each spot. Two such pins jam each other, and the
halves would not go back together.

## Decision

A seam is `core_joint::Seam`, a plane plus the surface where the cut is curved. A plane cut
is `Seam::flat`, with no surface and zero height everywhere. It is one type, not a trait: a
plane is a seam of zero height.

- **One way apart.** A curved seam's halves come apart along the way the part comes off.
  For a loop that is the loop's normal; for a knife it is square to the line's chord.
  `Seam::curved` accepts the surface only where it is one height over the plane square to
  that way. Each face of the seam must face along it, or lie square to it. Faces facing
  against it are `JointError::NotRelief`. So are faces all square to it (a cut pressed
  through), or no way at all. The halves are then left plain, with that reason.
- **The face.** The lower half's faces lying within 1 µm of the seam surface
  (`core_geometry::faces_on`) are its cap. They are drawn flat on the plane, and from there
  on the face is read as 0306 reads it.
- **Height.** Each fixing stands at the seam's height over its spot on the plane, read by
  two rays through the seam's `Bvh`, and points along the plane's normal.
- **Rise.** Round the socket's rim, the seam can rise or fall against the middle. A socket's
  cutter starts that much further out, and a pin sinks that much further in, so both meet
  the seam all round. The depth either side is sounded from the seam at each ray.
- **Key.** Its band stands at the seam's height over each point, only where the upper half is
  deep enough for the groove, and is shorter, down to half, where that leaves no room.
- **Not built yet.** A hollow model's curved seam is joined on its shell alone, with no pillars over the cavity.

`core_joint::join_along` joins the two sides of a line cut, as `cut_and_join` does for a
plane. `Edit::CutAlong` carries `joints`, and `--joint` and its flags take a line.

## Consequences

- Every fixing on one seam points the same way, so the halves slide straight together. A
  plane cut is built exactly as before.
- A knife that doubles back along its chord, such as an S drawn across a part, is cut but
  not joined. The command line stops and says why.
- A spot round which the seam rises past the socket's depth is refused.
- Reopen when a hollow model's curved seam needs pillars. It needs the model's outside cut along the same seam.

## Alternatives considered

### A fixing square to the seam where it stands

This is what a seam's own normal suggests, and it would stand the fixings deepest. On a dome
the pins splay apart, and the halves cannot be pushed together over them.

### A trait for flat and curved seams

Two implementations would each repeat the section, the placing and the building. The plane
is a seam of zero height, so one type with an optional surface serves both.

### The option that won, and what it costs

A seam has to be a relief over one plane. A cut that folds over itself can be made, but not
joined. Each fixing spot costs two more ray casts for its height, and eight more for its
rise.
