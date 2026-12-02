# 0472. Paint a figure into parts by a merge tree over patches, in `core-segment`, and cut them off along loops

- **Status:** Proposed; its painting superseded by 0474, its rings further in by 0478
- **Date:** 2026-11-30

## Context

A figure too big for the vat, or printed in pieces to hide supports, is cut into parts a
person would make: head, arms, legs, cape, with seams in the folds and necks where glue
does not show. A cut along a loop exists (ADR 0470) and joins its sides (ADR 0471), but the
loops had to be drawn one by one. The window will show the parts before they are cut and
change their number with one slider at once (stage 5), so whatever divides the figure must
be computed once and read at any number of parts without recounting. The command line and
an agent ask for the same division with no window (ADR 0456). The work has to stay bounded
on a model of a million faces (rule 7 of `architecture.md`).

## Decision

A new crate, `core-segment`, on `core-geometry` and `rayon` alone, paints a mesh's faces
into parts; the cut stays in `core-volume` and `core-document`. How it works is
`docs/design/segmentation.md`; in short:

- **Patches.** Seeds one to a grid cell sized for 500–2000 patches; every face goes to the
  seed cheapest to reach over the faces, a step across a fold inward costing a fixed toll in
  seed spacings, so patch edges keep to the folds whatever the size of the faces.
- **Thickness.** Rays in a 60° cone into the model from at most twelve faces a patch, their
  median (the shape diameter function); the cost is bound by the patches, not the mesh.
- **Merge tree.** The two clusters whose border costs least are joined, again and again,
  down to one cluster a shell. A border costs more the more it folds inward beyond the
  surface's own texture, the more the thickness jumps across it and the shorter it is for
  the smaller side (a neck); a join to a side under 2% of the surface costs less.
- **Precision.** `MergeTree::parts(precision)` takes every merge under a cost bound and then
  the cheapest others while the parts outnumber a bound, both set by precision from 0 to 1.
- **Loops.** Parts come off leaves first, the smallest first. Each part's loop is its
  border with the parts still there, a closed loop or an arc an earlier seam closes, with
  the same loop moved into the part at a quarter, a half and the whole of its radius.

`Edit::Parts { object, cuts, joints, own_joints }` (`core-edit`) cuts along `PartCuts::Found
{ precision }` or `PartCuts::Drawn { loops }`, each drawn loop a list of rings to try in turn,
so a painting the window's Parts mode edited by hand keeps the rings a found one has. `core-document` cuts each loop on the piece it
lies nearest, the first waiting loop of every piece at once, trying a loop's rings in turn;
a loop none of whose rings cuts gets a second try at the end and is then reported in
`Report::Parts::failed`. It is one edit, so one undo. The command line is `--parts
low|middle|high|0..1`, or `--parts-loops` with a file of loops, with the joint flags; `encrust render --parts` draws each part its own
colour; an agent asks `set_shape` for `parts`.

## Consequences

- The slider is instant: the tree is built once and `parts` walks a sorted list.
- Building the tree takes about 0.1 s on 100 000 faces; most of the time of `--parts` is the
  exact cuts.
- Thresholds were set on a handful of the recipe bench's miniatures, not on the corpus the
  plan names; a tuning run on 20–40 figures, counting the seams a person would move, may move
  `MOST_COST`, `MOST_PARTS` and the weights.
- On real figures many loops still cut nothing: the exact cut cannot always read the piece
  its own curved cut left, refusing two edges where the surface branches. That belongs to
  the cut (ADR 0470) and `core-csg`; it is the signal to reopen how a piece is handed on.
- Faces much longer than a neck blur the seam: a face touching both folds of a rod belongs
  to one part. Sculpts and scans have fine faces; a remesh is not part of this.

## Alternatives considered

### Thickness clusters and a graph cut

The classic: thickness per face, clusters, a graph cut to smooth their borders. The number
of clusters says little about the number of parts, the borders come out ragged and the cut
needs alpha-expansion; ADR 0307 turned it down for one neck already. Its thickness is kept,
as one sign of a border.

### Isolines of concavity-aware fields

Borders come out as loops at the folds directly. It needs a pair of seeds for each part and a
sparse solver; kept in reserve should the tree's borders prove poor.

### Approximate convex decomposition

Cuts by planes into nearly convex pieces, which suits physics, not a figure: it cuts a
breastplate and a cape into many flat pieces.

### A neural part segmenter

The best parts on arbitrary shapes, but weights of hundreds of MB, a GPU, licences on the
weights and a connected mesh. Possible later as a separate download.

### The merge tree, and what it costs

Its quality rests on weights and bounds set by hand, and a textured surface folds
everywhere: a fold counts only beyond the surface's own mean, which can hide a real seam on
a rough scan. A new crate is one more edge to keep (`core-document` → `core-segment`), taken
because painting faces needs neither fields nor booleans and the window's stage 5 will run it
alone.
