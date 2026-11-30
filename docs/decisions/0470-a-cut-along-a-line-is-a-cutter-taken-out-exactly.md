# 0470. Cut along a drawn line by a cutter taken out exactly, a loop's seam spanned by mean value coordinates

- **Status:** Proposed; a loop's cut superseded by 0473
- **Date:** 2026-11-29

## Context

A cut was a plane square to an axis (ADR 0089), and a part-off a box at the narrowest join
(ADR 0307). Neither follows a figure: a seam round a wrist, a neck or a belt needs a curved
cut, and a seam that is domed holds glue better and centres the parts. The window, the
command line and an agent have to make the same cut from the same points (ADR 0456). The
cut has to work on a hollowed model, its cavity and lattice included. Both sides of the cut
have to meet with no gap.

## Decision

A line is `CutLine`: plate points and a `LineShape`. `Knife` is an open line seen along
`toward`, `Loop` is a closed loop domed by `bulge`, and `Through` is a closed loop pressed
along `toward`. It is `Edit::CutAlong` (`core-edit`), and on the command line it is
`--cut-knife`, `--cut-loop` or `--cut-through`.

`core_geometry::cutter` turns the line into a closed body, the cutter.
`core_volume::cut_along` takes the cutter out of the model with exact booleans
(`core-csg`, ADR 0303): the part is inside the cutter and the rest is outside it.

- **Knife.** The line is seen along `toward`, carried past the model at both ends, closed
  round its right side and swept through the model's depth. The part is everything on that
  side.
- **Through.** The loop is pressed along `toward` through the whole model.
- **Loop.** The loop is walked over the surface from each point to the next
  (`surface_path`, ADR 0400). Its plane is the Newell normal through the loop's mean. The
  film over the loop gets the loop's heights over that plane by mean value coordinates
  (Floater 2003). `bulge` raises a dome of `bulge × reach`, where reach is how far the
  film's middle is from the loop. Past the loop, a flat skirt carries the seam out beyond
  the model. The part is the side the model reaches less far past. A piece the cutter holds
  is the part's only where more of its cut face lies on the film than on the skirt.
  Anything else the skirt cut off stays with the rest, which is the model less the part.

The cut and the sorting of pieces are one function, `parts/cutter.rs`, which `part_off`
also uses with its box.

## Consequences

- Each cut runs two exact booleans: 171 ms on a ball of 200 000 faces and 734 ms on one of
  a million (`core-volume` bench `cut_along`). The plane cut keeps its fast path.
- Both sides come out of one cutter, so their seam is the same surface to the bit.
- A hollowed model is cut through its cavity and lattice like any other solid. A model the
  booleans cannot read is refused, as Combine refuses it.
- A part that bends back past the loop's plane is cut short where the skirt crosses it, as
  the flat neck of ADR 0307 is.
- The film is cut into at most 8 × 8 triangles per triangle of the loop, and the loop is
  thinned to about 128 points. Its cost does not grow with the model.
- Joints on a curved seam are not built yet. `Edit::CutAlong` gains `joints` when they are.
- Reopen if a domed seam needs more than a graph of heights over one plane, for example a
  seam that folds back over itself.

## Alternatives considered

### Cut the triangles along the line and stitch a film into the hole

This is faster and needs no booleans. It fails where the film crosses a cavity, which then
has to be cut by booleans anyway, and where the film meets another limb. That makes two
code paths and two sets of failures for one cut.

### A minimal surface, or a harmonic film by a sparse solve

The result over a loop round a limb is almost the same as mean value coordinates. It needs
a solver, and the formula does not.

### The option that won, and what it costs

A curved cut costs two exact booleans and a pass over the cut pieces' faces, about a second
on a million faces where the plane cut takes milliseconds. It is a background job in the
window. Which side of a loop is the part is decided by how far the model reaches past it.
That decision is right for a limb or a head, but on a model cut near its middle it may
pick the other side.
