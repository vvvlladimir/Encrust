# 0521. Import stitches seams

- **Status:** Accepted
- **Date:** 2026-12-24

## Context

A file whose patches are meshed at different densities has seams: one side's whole edge
against the other side's corners. The surface has no gap, but its edges do not pair, so each
layer's outline breaks at every seam and each piece is closed by a chord. A 20 x 20 x 30 mm
box with four seams sliced to nothing (#344). Repair stitches them (ADR 0350), but only when
asked, and a user who kept the model as it was lost material without a word.

The window and the command line each held their own copy of what import does after the weld.

## Decision

**Import stitches seams unasked, at `DEFAULT_SEAM_TOLERANCE`.** Stitching splits a face at
corners the file already has: no vertex is made or moved and no surface is added, so holes
are still closed only when asked (ADR 0194).

**`core_geometry::settle(mesh, mapped)` is the whole of what import does after the weld**, for
every door: drop doubled faces, make neighbours wind alike, stitch, then turn shells outward.
A seam is known by its sides walking it opposite ways, so a stray inverted face has to be
turned first; an open shell has no outside and holds no cavity, so shells are turned only once
the seams are closed, or a cavity in a seamed body would come out solid.

**A stitch that leaves more wrong than it found is undone**, by the measure `mend` uses.

**A model with a texture keeps its seams.** Its map is indexed by face, and a split face has
no place in it. Repair still stitches such a model.

The count is shown on the model's row, in the reports and in the project, where
`Summary::seams_stitched` reads as none from a file without it. `--no-validate` skips it all.

## Consequences

- Hollowing, supports and the checks get a closed mesh where only the slice was at stake.
- Face numbers for `--flip-faces` and `--drop-faces` count the split faces, which stand at
  the end, on a model that had seams.
- `settle` takes 80 ms on a closed sphere of 2M faces, where orientation alone takes 62 ms.
  With every edge of 200k faces open, the most the search can be asked, stitching takes
  0.17 s; it took 2.2 s before the walk looked only in the cells an edge passes.
- A project saved with seams keeps them until Repair.
- The signal to revisit is a slot under 0.01 mm that was meant, or a textured model whose
  seams lose material: the map would then have to be split with the faces.

## Alternatives considered

### Join the chains in the slicer

It would cover saved projects too. Rejected because the mesh stays open for hollowing,
supports and the checks, and every slice pays for a defect of the file.

### Move the borders together within the tolerance, then merge them

The usual way for borders that do not coincide. Rejected because it moves the user's
vertices, and two positions left a rounding step apart still do not merge.

### The option that won, and what it costs

Import changes the face list of a seamed file without asking, and the search for seams is
paid by every model with an open edge, seamed or not.
