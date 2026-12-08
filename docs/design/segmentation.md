# Segmentation: a figure painted into parts

`core-segment` paints every face of a mesh with the part it belongs to, so a figure can be
cut into pieces that print and glue well; `core-document` cuts them off along loops
(`Edit::Parts`). Why this method: ADR 0473. The cut itself: `cutting.md`, "Cut along a line".

## Patches

The surface is first cut into many small patches (`patches.rs`), their edges on its folds. A
fold across an edge (`surface.rs`) is `1 − cos θ` of the signed turn between the two faces'
normals, whole where the surface turns in, a twentieth where it turns out.

Seeds stand a walk of 1% of the diagonal apart, by farthest-point sampling: the first on the
most central face, of the face nearest the centre of area and the 31 farthest from it in turn
the one that reaches the most of them and then lies nearest them (`patches/central.rs`); then
each time the face farthest from every seed, until none is a spacing away. A face no seed
reaches is infinitely far, so every shell gets one. A step between faces walks through the
midpoint of their edge. The farthest face is kept by a tournament over the faces
(`patches/farthest.rs`): a lowered distance replays its own path to the top.

Every face then goes to the seed cheapest to reach, a step costing `0.1 · walk / mean walk +
0.9 · fold / mean fold`, ties to the lower seed; each seed moves to the face nearest its
patch's centre of area and the faces go again, up to three times.

## Joining

`merge.rs` joins two patches at a time, the cheapest border first:

```
cost = E / L + neck · (1 − clamp(L / min(P_a, P_b), 0, 1)) + small · min(1, min(S_a, S_b) / (A · below))
     + 0.05 · P² / (4π S)
```

`L` is the border's length, `E` its length times fold, `P_a`, `P_b` a patch's girth (open
edges counted), `S_a`, `S_b` its area, `P` and `S` those of the joined patch, and `A` the
surface's. The first pass (neck 0.1, small 0.1, below 2%) stops at 5% of the patches; the
second (neck 0.5, small 2, below 0.5%) joins the cheapest border of a shell while its
smallest patch holds 0.2% of the surface or less.

The last term, 1 for a disc, is the reference's shape term, which it leaves off. Without it a
smooth region joins as a race: whichever patch grows first swallows its crumbs, so
0.02 mm of noise changed which regions were whole, then the parts. With it, a dumbbell
roughened that much at 24 seeds lost a ball at its fold each time (1 in 12 before); eight
corpus figures, each roughened four ways, kept 0.82 of their area in the same part at every
precision (0.75–0.80 before).

## Spectrum

The patches left, tens to a hundred or so, are clustered shell by shell (`spectral.rs`). Two
touching patches are alike by four views: their centres near, `exp(−d² / 2σ²)` with `σ` the
median distance; their border flat, `1 − clamp(E / 2L, 0, 1)`; touching at all; and their
border long against the smaller girth, weighted 1, 0.8, 0.2 and 0. The Laplacian is the sum
of each view's normalised one, `Σ w_v (I − D_v^−½ S_v D_v^−½) / Σ w`; its eigenvectors
(`eigen.rs`) give each patch a row, normalised, and k-means from the first row and the
farthest then (`spectral/kmeans.rs`) clusters them into `k` parts.

## Precision

How many parts comes from the spectrum (`count.rs`). The gap after the `k`th eigenvalue is
measured against the median of the four gaps on each side; a peak stands 1.5 times above its
neighbours. Low, middle and high are the three candidate counts, the shells' count and the
peaks above it, each at least half as many again as the one before: most peaks, then the
highest scores, then the most even steps. Each shell takes its share of a count by dynamic
programming, never fewer than at the count below, so a higher precision only splits, before
parts no single loop cuts off are joined. A shell
under 0.5% of the surface is one part. `core_engine::project::PartsPrecision` names the three;
`Segmentation::parts` takes them as a `PartCount`.

## Seams

`smooth.rs` redraws each border in a band of faces with a corner within 2% of the diagonal
of it, each connected band on its own thread. A face pays to leave its part its area share
times its depth into the band against the band's mean, a seam `6 · length / all edges'
length`; no fold counts here, so the seam only gets shorter. Alpha-expansion over every part
in the band, at most 20 rounds, cuts each move by the Boykov–Kolmogorov maximum flow
(`smooth/maxflow.rs`). `smooth/mend.rs` then leaves each part as many pieces as it had, its
largest, the rest taken face by face by the part across the longest edge.

## Loops

`cut_loops` (`loops.rs`, `order.rs`) takes the parts off a leaf first: of the parts still
bordering another, the smallest with one neighbour left, or the smallest of all on a ring.
A part's loop is its border with the parts not yet taken off, chained into closed loops or
arcs; an arc ends where an earlier part was cut off, and the cut's walk over the surface
closes it across that seam. A border runs round faces, so each of its corners first moves to
the middle of the border 1 mm to either side, less on a short loop or near an arc's end, and
back onto the surface (`loops/even.rs`). The cut follows that line, a point kept every 0.25 mm,
so it stays on the paint; every 2 mm of it, closer on a loop under 16 mm, is a point to move it by.
Walked the shortest way between those points alone, a cut would take a bend's corner by up to
2 mm on a figure; along the line it keeps within 0.3 mm of the paint.

## Cuttable parts

A part comes off along one loop, and a joint needs a face at least 4 mm across. Before the
loops are found (`loops/cuttable.rs`), the cutting order is played through: a part that would
come off along more than one loop, as a band round a limb, a foot on a base by two soles or a
hand on a hip does, or along a closed one under 4 mm across, joins the part beside its
longest loop. A loop's width is four times the area it spans over its length, each corner
first the mean of those within 1 mm along it, as the cut line is evened: a circle's diameter,
less for a flattened ring, whose joint has less room. An arc closes over an earlier cut, so
its width is not read.
The order is played again until every part comes off one way, so a figure may be painted into
fewer parts than the precision's count.

## Drawn borders

`outlines` (`outline.rs`) draws a painting with its borders through the faces, not round them.
A vertex where parts meet holds each by its share of the faces there; the shares of the
vertices within three faces are evened out three times with those of the faces round them
(`outline/weights.rs`). Across a face they run linearly, and each part is drawn where its share
is the largest: a convex piece, clipped by every other part in turn (`outline/piece.rs`). The
pieces cover the face, and both parts beside a border draw the same line. A patch no corner of
which is still mostly its own part's would vanish, so it is drawn as its faces. What each face
is painted as, and so what the cut reads, is untouched.

## Cutting

`Edit::Parts` cuts the drilled model in plate mm along each loop in turn, each on the piece
its points lie nearest. A wave cuts the first waiting loop of every piece side by side, along
its line alone (ADR 0470). A loop that cuts nothing waits for one second try at the end, as the
first loop of a ring does; one that fails then is in `Report::Parts::failed`. The pieces stand where they
were cut, mended where unsound (ADR 0211), with loose dowels in a row beside them.

Every loop is cut with nothing joined, as the Joints step reads the seams (`cut_plain`, ADR 0477); then
each seam's joint is planned beside the other cuts, those placed by hand first (`joints.md`,
"Beside other cuts", ADR 0477), and done to the parts its halves were cut into
(`parts/joined.rs`, `work_planned`). A half's work goes to those of its parts whose surface
comes within the work's bounding sphere. Each connected addition goes to a part it joins,
clipped to leave the other parts clear, and every reached part loses what the work takes out.
A joint rebuilds its whole piece, so a later cut made on it would leave a seam the preview
never read: one near the limit of coming
apart one way took a joint shown as none, or lost one shown. On a 1.5 million-face figure of
11 parts joining after every cut takes two thirds of the time joining each as it is made does.

## In the window

The Cut tool's Parts mode (`encrust-app/src/cut/parts/`) reads the model, once asked, off
the drawing thread from the same welded mesh `Edit::Parts` cuts (`parts_mesh`) and paints it at the
precision set; another precision is painted off the thread too, the painting standing until
it comes, and kept to go back to. Merging and the brush relabel faces, and a part keeps its
label, so its colour, through both. Each change finds the loops again off the
thread with `loops_between`, never during a stroke. The cut sends `PartCuts::Drawn`, each
loop as one ring, so a painting edited by hand cuts as the found one would. The ring is the
points its line is walked through, never the walk drawn: the cut walks them again, and a
walk's points, lying on edges, cut astray, leaving islands. A ring after the
first, of a project saved with rings moved into the part, is not cut along. `--parts-loops` reads the same.
The painted model is drawn as its parts' faces, level with the surface, in place of the model
(`highlight::Painted`), as the Line mode's two sides are. A ticked part takes the selection's
colour, and at the Parts step its border as drawn, kept with its patch, is marked as wide lines; past it
every cut is instead, hidden by the model, and only what is seen can be clicked. Each is walked over the
surface off the thread (`walked_along`, the cut's own walk) a run between two of its points at a
time (`cuts/course.rs`): a found run through its line, a moved point's two runs straight between
the points until walked, every other run as it was; an arc, its ends apart, stays open. The mode's drawn line is its own, not the Line mode's. `core-document`'s `read_shape` and
`painted_at` count the reading and the painting for the window's card and stop between steps.
Nothing of the painting is written to a project; precision and the brush are `CutState`'s.

A stroke draws only the faces it paints, as patches of their own over the parts; once it is let
go of, the parts it changed and those beside are read again off the thread and the patches go
(`painting/drawn.rs`). On a ball of a million faces a frame of a stroke takes 0.4–1.8 ms, about
a twentieth of building its parts' patches again.

From the Cuts step on, once the cuts settle, every cut is made off the thread with nothing joined
(`joinable_parts`, the cut's own turn and rings) and kept, so that at the Joints step a joint only
asks the seams, each cut's own alone where one is changed; a seam keeps its last four reads, so
going back costs nothing, and all of it stays while another model or step is shown. A moved
cut is made again on the piece it was made on, and with it only the cuts made after it on that
piece whose joints reach its change: a cylinder round the seam, as wide as the loop and 2.5
radii each way, an automatic peg being 1.2 radii wide and twice as long; and the cuts between
that such a cut would be missing near it (`parts/seams/local/`). Each is made on the side of the
cut above it its line lies nearest; else the cuts are made in turn. Moving each of the 13
loops of a 1.5 million-face figure took 1.3–10 s, 3.7 s on the whole, where cutting it in turn
took 17 s. *Cut into N parts* first waits on that read, at any step: a cut left plain holds it back.
Each cut reads its piece in an order its triangles alone set (`in_canonical_order`), as the
walk breaks ties by index: a cut made again on its old piece does not move for the order a
cut beside left that piece's faces in.

### Undo

The Parts mode keeps the painting, the cuts and the line being drawn as they stood before the
first edit of a gesture (`kept.rs`); the history takes that for an entry among the plate's and
the tools' (`undo/parts.rs`). The faces are kept in runs of 4096, those unchanged since the
last state shared with it. A state put back has the number it had, so the loops found for it
stand. Once the model moves or is cut, the painting is put by with its cuts, and an undo that
brings the model back brings them too; the entries of a painting held nowhere are dropped.

### A moved cut

A found cut let go of after a drag repaints its part off the thread (`core-segment`'s `recut`):
the border it ran along, the chain nearest its old points, is opened, the faces the walked line
crosses become a wall, and the faces of the parts not yet cut off are grouped by what is left
joined. A group goes to the side it holds the larger share of the area of; what its part gives
up goes to the part nearest it. An arc is first walked on from its ends to the parts gone. A
line that leaves one group nearly all of both sides parts nothing, and the painting stays. The loops
are then found again: a cut never moved takes its new one, a moved one stays where it was put,
and all of them stay where the parts would be cut otherwise. A drawn cut has no part to paint.

## Limits

- A face longer than a neck touches both its folds and blurs the seam.
- The constants are the reference's but the shape term's, not tuned on figures a person has
  divided; see ADR 0473.
- A figure still moves about a fifth of its area between parts under 0.02 mm of noise: the
  patches differ from the seeds on, and a count read off relative eigengap peaks jumps with them.
- A loop far out of its plane keeps its folded cap, and its seam may take no joint.
