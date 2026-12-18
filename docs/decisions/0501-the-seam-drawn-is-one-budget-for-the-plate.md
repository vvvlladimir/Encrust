# 0501. Draw the seam of every meeting within one budget, and give up a search the plate left behind

- **Status:** Accepted
- **Date:** 2026-12-16

## Context

ADR 0392 draws an even spread of at most 10 000 pieces of seam a pair, uploaded every frame,
and runs one search at a time, so a plate moved meanwhile waited for the old one to end.
29 models standing on each other make 406 pairs: balls of 14 000 to 250 000 faces cut
308 000 to 1 285 000 pieces, all within the cap, so each frame built and uploaded up to 62 MB
of lines while the camera turned (issue #314). The search took 0.5 to 3 s on all cores but
one, and every model let go of queued a whole search behind the last.

## Decision

**The seam drawn is at most 10 000 pieces for the whole plate.** The pairs share it shortest
first: each takes an even spread of its share, and what a short seam leaves goes to the
longer ones. One or two meetings draw as before.

**A search for a plate that has moved since is given up.** `core_plate::crossings_until`
asks its caller between pairs whether to go on and answers `PlateError::Cancelled` when not;
`crossings` is it never given up. The window drops the running search once the settled plate
differs from the one it was asked for, and starts the new one in the same frame.

## Consequences

A frame never uploads more seam than one duplicate in place did before. With hundreds of
pairs each seam is traced by a few dozen pieces, enough to see where models meet, not the
shape of the cut. A pair is given up whole or not at all, so one pair of large meshes still
runs to its end before the search stops.

## Alternatives considered

### Keep the lines on the card, uploaded only when the seam changes

The lines are widened on the CPU by the viewport's size, so the buffer would have to move
that into the shader and be keyed by the seam and the section. Within one budget the upload
is at most 480 KB a frame; the work is not worth it on that evidence.

### Draw the places instead of the seam

A box round each place is cheap but hides where the faces cross, which is what the red line
is for.

### The option that won, and what it costs

A seam drawn sparser the more models meet, and a stop asked between pairs rather than within
one.
