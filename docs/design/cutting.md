# Cutting and splitting

How `core-geometry::cut` takes a mesh apart on a plane, `cutter` and `core_volume::cut_along`
along a drawn line, and `split` by what it is joined to. Why a plane is cut on the mesh and
not through a field: `docs/decisions/0089`; why a line is cut by a cutter: ADR 0470.

## The cut

Each vertex gets its signed distance to the plane, and each face a sign a corner: above,
below, or on it within 0.1 µm. A face whose signs are all one way goes to that half
whole; a face lying in the plane goes to the half it looks out of — the lower half for a
face looking along the normal — and is that half's surface there.

A straddling face is clipped into the polygon on each side — four corners at most, always
convex, so it is fanned rather than triangulated. The points the clip makes are keyed by
the edge they came from with the lower vertex index first, so the two faces sharing that
edge make one point: the section's loops then close on exact indices, with no tolerance
anywhere. A point the plane passed through a vertex at is that vertex in the half that
keeps it, rather than a second one on top of it.

Nothing straddles where the plane holds a whole edge, as it does at the ring of vertices
around a lathed model's equator. Such an edge is still where the section ends, so it is
collected from the faces on either side and handed to the section whenever the material
swaps sides across it. A face lying in the plane counts as a face of the half it went to,
so the section runs round a step whose top is in the plane as round any other edge; an edge
both of whose faces lie on one side bounds no section.

## The cap

The clipped polygons hand back their cut segments in the order the material below the
plane runs, which is what gives the loops a consistent winding. Segments are walked into
rings; a chain that never returns to its start is counted in `Cut::open_loops` and
dropped, because a model with a hole in it has no section to close.

Rings are projected into the plane's own basis. The largest one says which way the outside
winds; anything winding the other way is a hole in the smallest outer ring round it — not
every one, since a hole in an island in a cavity lies inside the outside wall too, and would
be filled twice. `earcutr` fills each outer ring with its holes, and the fill comes back
wound as its rings are, so the cap is turned over whole by its area: the lower half's cap
faces up and the upper half's down. Turning each triangle by its own normal instead leaves a
sliver too thin for its sign facing against its neighbours, the edges between them walked
twice one way, which on a dense scan was one cut in two.

Two corrections stand between ear clipping and a cap that closes. A corner standing on the
one before it — which a section has wherever the model touches itself on the plane — is
taken out of the ring before the fill, because ear clipping drops it instead of covering
the two edges that reach it, and it comes back as one triangle over those edges, wound
against the edge the fill left behind. Three corners in a straight line give an ear with no
area, which covers the ring but cuts into two coincident points when a plane crosses it
later; each one is flipped into the triangle across its longest edge, the usual diagonal
flip, which is safe because a flat triangle and its neighbour always cover a convex
quadrilateral. And ear clipping passes over corners lying exactly on a line between two
others — along a straight side, or where it bridges a hole along a side the ring runs on
— leaving an edge of the fill with nothing beyond it that is no side of a ring: the corners
on it whose own sides went uncovered are put back by fanning the triangle over it out to
each.

## Cut along a line

A knife and a cut through take a closed body, the cutter, out of the model: what is inside it
is the part, the rest is outside, both taken by exact booleans so the seam is one surface on
both sides. A loop is cut on its own, below.

A **knife** is seen along `toward`: its points are projected onto the plane square to it,
points nearer than a micrometre there merged. Its first and last sides are carried on to a
square round the model's shadow and the line, which is closed round the line's right as
seen (anticlockwise about `toward`) by the square's corners. A ring that crosses itself is
refused. The ring is filled by `triangulate` and swept through the model's depth plus a
margin of 1 mm and 5 % of its diagonal. The part comes off square to the line's chord. The seam joints stand on is the sheet the
line alone sweeps, a cut through's the loop's walls (`joints.md`, "A curved seam").
A **cut through** is the same sweep of the closed loop, turned anticlockwise.

## A loop

A **loop** is first walked over the welded model from point to point by `surface_path`; a
step between surfaces no edge joins goes straight. `severed` (`core_geometry::sever`) then
splits the model's own triangles along that line, or else along a smooth sheet through it,
with no boolean (ADR 0473, 0478).

**On the region** (`sever/region.rs`, ADR 0479). A loop is cut first on the faces its box
reaches, widened by 0.6 of its longest side and 1 mm, found through the hierarchy; the rest of
the model goes to the side it joins. Where that is over half the faces, or the rest cannot be
given a side, the whole model is cut.

**Along the line** (`sever/on_line.rs`). Each point of the walk lies on a corner, an edge or in
a face: within 1 µm of a corner or of a point made before it is that one, within 0.1 µm of an
edge on it. A point where the walk crossed an edge is put on that edge, or on a corner of it,
never found by distance: the two sides of a needle a walk crosses lie under 0.1 µm apart, and
read by distance they are one edge, the step between them skips a face and the line is lost.
A step along an edge goes through every point on it between, and a step back over the one
before is dropped. Each face the line crosses or touches is parted along its runs and filled
again; a triangle of three points on one side, flat in space yet not in the plane it was
filled on, is flipped across that side. The sides are what stays joined across every edge but the line's, the line
walked clockwise seen from over the sheet. It is not taken where a point lies 1 µm off the
surface, a step has no face, a run crosses another in a face, an edge has one face, a shell
the line is not on lies inside the ring, or the sides come out unsound; the sheet's split is.

**The ring.** The loop is thinned to points at least 1/128 of its perimeter apart. Its normal
is Newell's, the sum of its corners' cross products about their mean; under 10⁻⁴ of the
perimeter squared of area it is `FlatLoop`. Seen along it the loop is a ring with a height at
each corner. A knot up to a tenth of the perimeter long is cut out; a ring that still crosses
itself is evened out by at most 28 rounds of averaging, fewer on one of few points, and then
refused.

**The sheet** is heights on a grid of 64 cells across the ring and 13 past it. Cells the line
runs through are drawn to its height with weight 20, against 1 for each neighbour. Cells
outside are drawn, with weight 0.5, to the line's height plus the lean of the surface's normal
there, at most 0.8 rad, so the sheet leaves the model across its surface rather than along
it. 400 sweeps of over-relaxation settle it. Inside, it is as level as its rim lets it be.

**The split.** Triangles the sheet may cross are first halved, at most seven times, until no
side is over three cells, both faces at an edge reading the halving. A vertex within 1 µm of
the sheet counts as over it. Each crossed edge gives one point, found by bisection and kept
1 µm off both ends, so no triangle has no area and the two faces at the edge share the point.

**Which lines cut.** The points chain into lines. The loop's is the longest within 8 % of the
ring round material, running for at least 35 % of the loop. Lines inside it, a cavity's or a
lattice's, go with it. Faces are joined across every edge but those lines' segments: what is
over them is the part. Where the two sides are still joined, every line of the sheet cuts, as
long as more of their length is inside the ring than out, and only lines between part and rest
are kept. So a second limb in the sheet's way is never touched. A shell no line crosses goes
with the part if a vertex of it lies inside. The side of less surface is the part.

**The cap.** The lines close into rings, filled across the plane. Inner edges over three cells
are halved and turned to the Delaunay side, each point made stands on the sheet, and the
rings' own edges are never touched. Both sides take the same cap, one turned over. A triangle that passes
through the model's surface by over 1 µm is halved, at most 24 rounds, and its inner points
put 2 µm under it along the loop's normal; the round that passes least stands. Over 2 µm, the
cut is made again on a sheet with half the surface's lean, then none, and the cleanest kept. A
rim off the sheet with no field to read, the line's, lifts the inner points off it by the rim's
heights carried in harmonically, 400 rounds at most; they are then faired in space with the rim
held, each next to the rim put 2 µm under the surface at its rim points, and cleared square to
the face they pass, each point made standing off the sheet as its neighbours do. A cap face on
a face of the surface gives that face to the other side. Rings that cross each other, of a
model that crosses itself, are filled one by one: the caps overlap, but leave no hole. A line
that does not close is `SeverError::Open`.

**The cap's field** (`sever/disc.rs`, `field.rs`, `fit.rs`; ADR 0478). A cut along the line
makes one ring, capped in space, not on the plane, unless it stands within 0.2 % of its
longest side of one: then on that plane, as the field's half level sags off it by mm on a ball. The ring is filled as a disc by cutting ears,
shortest new side first, ears turning against the ring's Newell normal later and those with no
area (under 10⁻⁶ of their longest side squared) last. A field fills a grid of at most 64 cells
along the ring's longest side, 35 % of it, and three cells at least, past it. A cell within ¾
of a cell of the surface holds the side of its nearest face, one for the part, nought for the
rest; a cell inside the model, by winding number, starts at the nearest held value and is
relaxed (ω 1.85, 400 sweeps, settled under 10⁻⁴); a cell outside is carried the mean of its
neighbours three cells out. The disc's long edges, over two cells, are halved and turned to the
Delaunay side where the edge turned to is not already one; its inner points then move to the
half level by Newton steps of at most a cell and half way to their neighbours' mean along it, 100
rounds at most, settled under 0.1 µm; a point the field does not reach walks to the nearest cell
it does. Four rounds of halving and setting at most. The grid's creases are then smoothed out by
30 passes of Taubin's pair (½ in, 0.53 out), the rim held, and the cap tucked and cleared as above.

## Preview

While a line is drawn, `preview_along` reads what its cut would leave each side. A loop is cut
as the cut does it, and a face goes to the side most of its area went to; the seam is the film
shown. A knife's or a cut through's cutter is built, and each face read by whether its centre
lies inside it, by the cutter's winding number. The faces are handed back as the model's own,
by the faces welding dropped.

## The split

Union-find over the faces' vertex indices: two faces are in the same piece when they share
one. Pieces come back biggest first, two of one face count by volume and then in the order
of their first face. A mesh has to be welded before this means "separate parts" — two
copies sharing a face's position but not its indices are two pieces until `weld` makes
them one.
