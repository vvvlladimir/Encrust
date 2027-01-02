# 0537. Join a broken outline before closing it

- **Status:** Proposed
- **Date:** 2027-01-02

## Context

A mesh with open edges breaks the outlines of its layers into pieces, and ADR 0006 closes
each piece by a straight line back to its own start. With one or two breaks the lines cancel.
From three on they wind backwards round the polygon between the breaks, and it is not printed,
however narrow the gaps are: a 20 x 20 x 30 mm box whose walls stop 0.005 mm short of each
other at the corners sliced to nothing. Stitching on import (ADR 0521) moves no vertex, so
such gaps stay, and it leaves open edges where a file lays patches over each other. Of 733
local STL files, 68 have broken outlines. Ten of those, all pre-supported terrain, had layers
more than 15 % off, and the worst lost 11 % of the resin in its broken layers.

ADR 0006 refused to stitch by coordinates, as a cutoff can join contours that should stay
apart.

## Decision

**Pieces left over by the topological walk are joined end to start, the closest pair first,
where the gap is at most 0.05 mm.** A run of them is kept only if it comes round: its ends
meet, or the line left to close it is at most a tenth of the run. Any other run is left in its
pieces, each closed by a straight line as before. An outline that closed on topology is never
looked at, so a closed mesh slices as it did.

Every piece still counts in `Sliced::open_contours`: the mesh is no less broken. An end looks
at 64 starts at most, so a heap of fragments on one spot stays linear in their count; the most
found on a real file is 66. The mechanics are in `docs/design/slicing.md`.

## Consequences

On those files, at 0.1 mm layers, 321 of the 335 layers more than 15 % off the area found by
casting rays came right, and none went wrong.

A closed mesh never reaches the joining. The worst case does: a sphere of 80k faces that share
no vertex, every segment a piece of its own, slices at 0.1 mm in 6.3 ms against 2.5 ms without
it (`cargo bench -p core-slicer`, `loose_sphere_0.1mm`). Many thousands of fragments on one spot
cost more still, up to 64 looks each.

An outline missing more than a tenth of itself still loses the polygon between its narrow
gaps. So can one with two or more gaps wider than 0.05 mm, however little it misses: they split
it into runs, and each is judged by its own closing line. Where import turned a patch inside out, the pieces joined can cancel a side that the
straight lines happened to keep.

Parts with no back that touch all the way round are taken for one outline: stones lining a
round tower become a hole and vanish, panels round a hollow shaft fill it. So do two parts in
a corner whose outlines are so long that a line across the room is under a tenth of them. The
pieces look the same as those of a cracked outline. No real file seen does this, `--repair`
prints the rings right, and the same parts welded without a texture came out wrong before.

Reopen this if a real file does, or has outlines both cracked and missing whole sides.

## Alternatives considered

### Drop the faces a stitch lays over others

It brings the same files close to the right volume, but `--repair` then lost walls it kept
before, and two touching blocks could lose one.

### Keep every run, whether it comes round or not

It mended 326 of the same layers. But two parts with no back, standing along two walls of a
room and touching in its corner, became one run whose closing line crossed the room, and both
vanished.

### Leave a ring in pieces where they enclose material and it is a hole

It brings back the stones in the tower, not the shaft, and loses real cavities: of 61,800
broken layers of real files, in eleven poses and scales, it changed 36, 30 of them for the
worse.

### Keep only whole rings

The safest, but one gap wider than the reach leaves all the narrow ones of its outline
unjoined: 307 of the same layers.

### The option that won, and what it costs

A distance decides, which ADR 0006 avoided. It decides only between outlines already broken,
where the alternative is a line across the layer. A narrower 0.01 mm mends far fewer made-up
bodies, and a wider 0.2 mm breaks more where two walls stand close.
