# Segmentation: a figure painted into parts

`core-segment` paints every face of a mesh with the part it belongs to, so a figure can be
cut into pieces that print and glue well; `core-document` cuts them off along loops
(`Edit::Parts`). Why this method: ADR 0472. The cut itself: `cutting.md`, "Cut along a line".

## Patches

The surface is first cut into 500–2000 patches (`patches.rs`), about one per hundred faces.
Seeds are one face a cell of a grid whose cell is the seed spacing, `sqrt(area / patches)`:
the face whose centroid lies nearest the cell's middle. Every face then goes to the seed
cheapest to reach by a shortest-path walk over shared edges. A step costs the distance
between centroids plus a toll in seed spacings: 4 for a fold inward at a right angle, 0.5
for one outward, in proportion between. The toll is fixed, not a multiple of the step, so a
fold is a wall even where the faces beside it are slivers, as an exact union leaves them.

A fold across an edge (`faces.rs`) is `1 − n_a · n_b`, at most 1; it is inward where the far
corner of the second face stands over the first face's plane.

## Thickness

How thick the model is under a patch (`thickness.rs`): from at most twelve of its faces, 16
rays in a 60° cone about the inward normal, the median of the lengths of those that meet a
wall from inside; the patch takes the median of its faces. A patch none of whose rays meets
a wall takes the model's median. Rays scale with the patches, not the faces.

## The merge tree

`tree/border.rs` joins the two clusters whose border costs least, then offers the joined
cluster to each neighbour, until no two meet. A border between clusters `a` and `b` costs

```
scale · (0.05 + 0.5 · fold + 0.3 · jump + 0.2 · neck)
fold  = max(0, (inward − texture) / (1 − texture))
jump  = |t_a − t_b| / max(t_a, t_b)
neck  = clamp(1 − length / sqrt(π · smaller area), 0, 1)
scale = sqrt(min(1, smaller area / (0.02 · surface)))
```

- `inward` is the border's length-weighted inward fold, `texture` the same over every patch
  border of the model: on fur or a rough scan every border folds, and only a fold beyond the
  surface's own counts.
- `sqrt(π · A)` is the girth of a ball of area `A`: a limb's border is short against it.
- `scale` makes a join to a scrap cheap, so small clusters merge before a fold is crossed.

A merge's height is the most any merge under it cost, so the heights grow up the tree and
taking every merge under a bound always leaves whole clusters.

## Precision

`MergeTree::parts(p)`, `p` from 0 to 1, takes every merge of height under `0.35 → 0.12`, then
the cheapest others while the parts outnumber `8 → 30`, both read from `p` in a straight
line; the parts are numbered biggest first. Nothing is recounted, so the window's slider
answers at once. `low`, `middle` and `high` are 0, 0.5 and 1 (`core_edit::PRECISION_WORDS`).

## Loops

`cut_loops` (`loops.rs`, `order.rs`) takes the parts off a leaf first: of the parts still
bordering another, the smallest with one neighbour left, or the smallest of all on a ring.
A part's loop is its border with the parts not yet taken off, chained into closed loops or
arcs; an arc ends where an earlier part was cut off, and the cut's walk over the surface
closes it across that seam. Points are kept 2 mm apart, closer on a loop under 16 mm.

A part with one loop also gets the same loop moved into it (`loops/inward.rs`): the line
where the distance over its faces from the border reaches a quarter, a half and the whole of
the loop's radius. A loop round a fold sits on a saddle, and its film carried out flat can
slice into the rest; a ring further along the limb is square to it.

## Cutting

`Edit::Parts` cuts the drilled model in plate mm along each loop in turn, each on the piece
its points lie nearest. A wave cuts the first waiting loop of every piece side by side. A
loop's rings are tried in order. A loop no ring cuts waits for one second try at the end, as the first loop of a
ring does; one that fails then is in `Report::Parts::failed`. The pieces stand where they
were cut, mended where unsound (ADR 0211), with loose dowels in a row beside them.

## In the window

The Cut tool's Parts mode (`encrust-app/src/cut/parts/`) reads the merge tree off the
drawing thread from the same welded mesh `Edit::Parts` cuts (`parts_mesh`), then paints a
level of it; precision walks the tree, merging and the brush relabel faces, and a part
keeps its label, so its colour, through both. Each change finds the loops again off the
thread with `loops_between`, never during a stroke. The cut sends `PartCuts::Drawn`, each
loop with its inward rings, so a painting edited by hand cuts as the found one would; a
moved point drops a loop's rings, and a drawn loop has none. `--parts-loops` reads the same.
Nothing of the painting is written to a project; precision and the brush are `CutState`'s.

## Limits

- A face longer than a neck touches both its folds and blurs the seam.
- The thresholds were set on a few of the recipe bench's miniatures; see ADR 0472.
- About a quarter of the loops on the recipe bench still cut nothing off: they go round no
  limb, run along a surface, or cross a hole. They are named in the report.
