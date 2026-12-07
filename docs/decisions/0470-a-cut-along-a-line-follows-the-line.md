# 0470. Cut along a drawn line: a knife or a press by a cutter, a loop along its own line

- **Status:** Proposed
- **Date:** 2026-12-02

## Context

A cut was a plane square to an axis (ADR 0089), and a part-off a box at the narrowest join
(ADR 0307). Neither follows a figure: a seam round a wrist, a neck or a belt needs a curved
cut. The window, the command line and an agent make the same cut from the same points (ADR
0456), on a hollowed model too, and both sides meet with no gap.

A loop was first cut as a knife is, by a domed cutter and exact booleans. On figures it
failed: giving the pieces the skirt had cut back to their side took a second boolean of the
model against its own piece, the two surfaces nearly coincided, and the next cut could not
read the dust left: 32 of 311 loops on 33 bench figures cut. A dome also crossed a round
surface again and again (a ball's cap came out as 130 bodies) and took the depth a fixing
needs. A smooth sheet through the loop, one height over its plane, cut 258 of 360, but left a
bent knee's painted line by up to 11 mm, and its cap, filled on the plane, passed through the
model by up to 3.5 mm where the loop overlapped itself seen along its normal.

## Decision

A line is `CutLine`: plate points and a `LineShape`, `Knife`, `Loop` or `Through`. It is
`Edit::CutAlong` (`core-edit`), and `--cut-knife`, `--cut-loop` or `--cut-through`.

- **Knife and through.** `core_geometry::cutter` closes the line into a body, carried past the
  model, and `core_volume::cut_along` takes it out with exact booleans (`core-csg`, ADR 0303):
  the part is inside it. A knife is swept along `toward` round its right side, a loop pressed
  along it through the whole model. `part_off` shares the cut with its box.
- **Loop.** `core_geometry::severed`, with no boolean. The walked line (`surface_path`, ADR
  0400) is placed on the surface and each face it crosses parted along it; the sides are what
  stays joined across every edge but the line's (`sever/on_line.rs`).
- **Its cap**, built in space: the ring filled as a disc by cutting ears; a field solved on a
  grid of at most 64 cells along the loop, one on the part's side, nought on the rest's,
  harmonic inside the model (winding number); the disc's inner points set on its half level by
  Newton steps, the rim held, long edges halved, four rounds at most (`disc.rs`, `field.rs`,
  `fit.rs`).
- **Kept inside.** A cap's triangles that pass through the surface are halved and put under it
  along the loop's normal (`sever/clear.rs`); where over 2 µm is left, the sheet is tried with
  half the surface's lean and with none, and the cleanest kept.
- **Fallback.** Where the line cannot part the surface (a point off it, a step with no face, an
  open mesh, a shell inside the loop, unsound sides), the smooth sheet still splits the model's
  own triangles, and its cap stands on it.

`bulge` is gone from `LineShape::Loop`, the window and the flags; a file that holds it reads,
the value ignored. How it works: `docs/design/cutting.md`.

## Consequences

- A squatting figure at low precision: 9 of 9 loops on the paint (mean under 0.05 mm), the cap
  through the model by 5 µm at most. No piece has to be mended to be cut again.
- A knife costs two exact booleans: 171 ms on a ball of 200 000 faces, 734 ms on a million.
  A loop builds a winding hierarchy and solves up to 64³ cells: 1 to 3 s on 1.5 M faces.
- Where the line cannot part the surface the sheet cuts off the line; on a scanned body 6 of
  13 loops do. Reopen when that share matters: the line's placement is then what to fix.
- A model that crosses itself keeps crossing itself, and its caps may overlap.

## Alternatives considered

### A loop cut by a domed cutter and exact booleans

One path for every line, both sides from one cutter. It failed on figures, as above, in
`f32` and in `f64` with short edges collapsed (32 of 40 loops on six figures).

### Extracting the field's half level as a surface

A level surface can grow handles round a hole, and its rim has to be sewn to the line's points.
A disc fitted to the level keeps the cap a disc and its rim the line's own.

### A field on a tetrahedral mesh of the model

Exact on the surface with no cell size, but a new dependency and seconds of meshing.

### The option that won, and what it costs

Three ways of cutting: booleans for a knife and a press, the line's split and the sheet's for
a loop, about two thousand lines. A feature thinner than a cell is kept clear by clearing the
cap afterwards, not by the field.
