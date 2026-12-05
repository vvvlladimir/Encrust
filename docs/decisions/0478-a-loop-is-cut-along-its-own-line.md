# 0478. Cut a loop along its own line, and cap it on a field between the sides

- **Status:** Proposed
- **Date:** 2026-12-02

## Context

ADR 0473 splits the model where a smooth sheet through the loop crosses it. The sheet is one
height over each point of the loop's plane, so it holds the loop only as far as a height field
can: round a bent knee the cut left the painted line by up to 11 mm. Its cap is filled on the
loop's plane and laid on the sheet; where the loop, seen along its normal, overlaps itself,
the fill has no inner point, and a cap round a knee passed through the model by 0.4 mm on a
test bar and by 3.5 mm on a figure. Cutting into parts then tried the same loop moved 1.4 to
5 mm into its part, so the seam no longer followed the paint.

## Decision

`severed` splits the surface along the walked line itself (`sever/on_line.rs`): each point is
placed on a corner, an edge or inside a face, back-steps are dropped, each face the line crosses
is parted along it, and the sides are what stays joined across every edge but the line's.

The cap over that one ring is built in space, not on a plane (`sever/disc.rs`, `field.rs`,
`fit.rs`):

- the ring is filled as a disc by cutting ears, the one whose new side is shortest first,
  ears turning against the ring later and ears with no area last;
- a field is solved on a grid of at most 64 cells along the loop's longest side, with room past
  it: cells within ¾ of a cell of the surface hold one on the part's side and nought on the
  rest's, cells inside the model (winding number) are harmonic between, by over-relaxation;
- the disc's inner points are set on the field's half level by Newton steps of at most a cell,
  evened along the level, the rim held; a point the field does not reach walks to the nearest
  cell it does. Long edges are halved and the points set again, four rounds at most.

The half level meets the surface on the line and lies inside the model, and the disc keeps its
topology whatever the level does. The sheet's cap of 0473 stays where no field can be read, and
the sheet's split where the line cannot part the surface (a point off it, a step with no face,
an open mesh, a shell inside the loop, unsound sides).

A loop is cut along its line alone: the rings moved into the part are gone from `core-segment`,
`PartsLoop` holds one line, and a project saved with such rings cuts along its first.

## Consequences

- A squatting figure painted at low precision: 9 of 9 loops on the paint (mean under 0.05 mm),
  the cap through the model by 5 µm at most, where three loops left it by 1.4 to 8.5 mm. At
  high precision 24 of 25 cut loops are on it.
- Each line cut builds a winding hierarchy of the model and solves up to 64³ cells: a loop
  takes 1 to 3 s on a figure of 1.5 million faces, as before.
- Where the line itself cannot part the surface, the sheet still cuts, off the line; on a
  scanned body 6 of 13 loops do so. Reopen when that share matters: the line's placement, not
  the cap, is then what to fix.

## Alternatives considered

### Rings further into the part

They leave the line on purpose, and the figure showed the seam 1.4 to 5 mm off its paint.

### Extracting the field's half level as a surface

A level surface can grow handles round a hole in the part, and its rim has to be sewn to the
line's points. Fitting a disc to the level keeps the cap a disc and its rim the line's own.

### A cap clipped by the model, its outside pieces dropped

It cuts the surface again wherever the cap leaves the model, a second seam off the line. With
the field the cap stays inside to a few µm on every loop measured, so there is nothing to clip.

### A field on a tetrahedral mesh of the model

Exact on the surface and with no cell size, but a new dependency and seconds of meshing.

### The option that won, and what it costs

Two splits and two caps live side by side, the sheet's kept for what the line cannot do. A
feature thinner than a cell is held by the surface's own cells, so a cap beside a crease is
kept inside by clearing it afterwards, not by the field.
