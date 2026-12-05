# 0473. Cut along a loop by splitting the model's own triangles along a smooth sheet

- **Status:** Proposed; amended by 0477; its split and cap superseded by 0478 where the line parts the model
- **Date:** 2026-11-30

## Context

ADR 0470 cut a loop by a closed cutter and exact booleans, its film domed by a share set in
the window. On figures it failed. Giving pieces the skirt had cut back to their side took a
second boolean of the model against its own piece, rounded to `f32`. The two surfaces nearly
coincide, so the answer holds thousands of edges under 10⁻⁵ mm, and the next cut cannot read
it: of 311 loops found on 33 figures of the recipe bench, 32 cut. Kept in `f64` the chain
read itself, but the dust came back with each cut, and grew.

The dome made it worse. It leaves the rim nearly along the surface of a round model, so film
and surface cross again and again: at 66 % a ball's cap came out as 130 bodies. A domed seam
also takes the depth a fixing needs, and at the default 20 % a ball's cap took none.

## Decision

A loop is cut by `core_geometry::severed`, with no boolean. A smooth sheet, one height over
each point of the loop's plane, passes through the loop and leaves the model across its
surface. The model's triangles are split where the sheet crosses them, only along the loop's
own line and what lies inside it. Both sides are closed with one cap that stands on the sheet.
`docs/design/cutting.md`, "A loop", has how.

A knife and a cut through stay as ADR 0470 has them: one boolean each, with nothing to give
back. `bulge` is gone from `LineShape::Loop`, the window, `--cut-bulge` and the chat client. A
file that holds it still reads, and the value is ignored.

A joint's spot is tried everywhere on the face at once, rather than the first 64 from its rim,
and an automatic peg that does not fit is tried narrower, down to 1.5 mm. This amends 0306.

## Consequences

- On the same bench 258 of 360 loops cut, the pieces hold the model's volume to 0.002 %
  before joints, and no piece has to be mended to be cut again. At 150 mm, 149 of 258 seams
  take dowels.
- A million faces are cut in linear time: no boolean, no read of the model as a solid.
- A loop is followed to within about a cell, 1/64 of its size, not to the bit.
- A model with a hole elsewhere is cut; one with a hole on the line is refused.
- A model that crosses itself keeps crossing itself, and its caps may overlap.
- Reopen if a seam has to fold back over itself, or be held closer than a cell to its line.

## Alternatives considered

### The same booleans in `f64`, with short edges collapsed

It cut 32 of 40 loops on six figures, and left thousands of branching edges in what it made,
because a piece is still subtracted from the surface it was cut from.

### Edges of the mesh moved onto the walked path

The seam would lie on the line exactly. A film over a jagged line pierces the model, and a
cavity under it needs a second way of cutting.

### The option that won, and what it costs

A second way of cutting beside the booleans, about a thousand lines. A seam close to its line
rather than on it.
