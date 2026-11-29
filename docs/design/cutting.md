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

A line is cut by a closed body, the cutter: what of the model is inside it is the part, the
rest is outside, both taken by exact booleans so the seam is one surface on both sides.

A **knife** is seen along `toward`: its points are projected onto the plane square to it,
points nearer than a micrometre there merged. Its first and last sides are carried on to a
square round the model's shadow and the line, which is closed round the line's right as
seen (anticlockwise about `toward`) by the square's corners. A ring that crosses itself is
refused. The ring is filled by `triangulate` and swept through the model's depth plus a
margin of 1 mm and 5 % of its diagonal. The part comes off square to the line's chord. The seam joints stand on is the sheet the
line alone sweeps, a cut through's the loop's walls (`joints.md`, "A curved seam").
A **cut through** is the same sweep of the closed loop, turned anticlockwise.

A **loop** is first walked over the welded model from point to point by `surface_path`; a
step between surfaces no edge joins goes straight. It is thinned to points at least 1/128 of
its perimeter apart. Its normal is Newell's, its sum of corner cross products about the
mean, which is defined for any loop that is not flat; under 10⁻⁴ of the perimeter squared of
area it is `FlatLoop`. The normal is turned to the side the model's box reaches less far
past the loop's plane, and that side is the part's. In the plane's frame the loop is a ring
with a height at each corner, refused where it crosses itself.

The film is the ring filled by `triangulate`. The skirt is the ring filled as a hole in a
square round the model's shadow, its corners at height zero. Every triangle of both is cut
into a grid of `n × n`, `n` the film's longest side over the thinned step, at most 8. A
point a side of two triangles shares is made once, from the lower corner, so the grid has no
cracks. A point inside the ring takes the corners' heights by mean value coordinates, each
corner weighted by `(tan(α₋/2) + tan(α₊/2)) / r`, `α` the angles its two sides span from the
point and `r` its distance. That needs no solve, passes through the ring and holds for any
simple ring. A point on a side of the ring, or outside it, takes its triangle's corners'
heights straight. The dome adds `bulge × reach × s(2 − s)` inside, `s` a point's distance to
the ring over the greatest such distance, `reach`. That is zero on the ring and `bulge × reach`
at the middle, with no kink there. The cutter is that sheet
extruded up past the model's far side and the dome's top.

The skirt cuts what it crosses beside the loop, such as a second limb or a shoulder above a
neck's loop. A piece the cutter holds is the part's only where the area of its faces lying
within 1 µm of the film is greater than of those on the skirt, read through a `Bvh` of the
sheet. Any other is the rest's, and the rest is the model less the part, never a union
(the reason is in `parts.md`, "A marked part"). This box-and-sort step is
`parts/cutter.rs`, which `part_off` uses too.

## Preview

While a line is drawn, `preview_along` reads what its cut would leave each side without
cutting: the same cutter, built from the welded model, and each face by whether its centre
lies inside it, by the cutter's winding number. For a loop, the faces inside are joined into
pieces across shared edges, and a piece is the part's only where more of its rim, the faces
beside one outside, lies within a face's length of the film than of the skirt: the sort the
cut makes, read on faces. A rim the cutter's walls cross is near neither and counts for none.
The faces are handed back as the model's own, by the faces welding dropped.

## The split

Union-find over the faces' vertex indices: two faces are in the same piece when they share
one. Pieces come back biggest first, two of one face count by volume and then in the order
of their first face. A mesh has to be welded before this means "separate parts" — two
copies sharing a face's position but not its indices are two pieces until `weld` makes
them one.
