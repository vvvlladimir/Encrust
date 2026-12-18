# Exact booleans

`core-csg` unions, subtracts and intersects closed meshes exactly, over `boolmesh`, a pure
Rust port of an established C++ exact-boolean library (ADR 0303), taken from our fork
(ADR 0315). The field in `core-volume` does the same
by sampling; this is the answer when the edges must stay sharp and the faces few.

## A solid

`Solid::new` reads a mesh once: it welds vertices standing on the same exact point, checks
that every edge is walked as often one way as the other, and builds the index the booleans
query. A mesh may hold several shells, but none may cross another or itself. What fails is
`CsgError::NotSolid`; an open scan is exactly that, and a caller that must answer anyway
falls back on the field, which reads anything with a winding number.

The engine wants every edge used by exactly two faces and indexes past its own tables,
panicking, on more. Shells that touch along an edge or at a vertex — surface nets leaves
such seams wherever two sheets of a cavity meet — are split first. The faces round an edge
are sorted by angle about it and paired across each wedge of solid; on a surface folded
through itself the wedges nest rather than alternate, and are matched as brackets are. The
corners each pair joins are the fan one copy of a vertex carries, and every copy of a split
vertex is moved `1e-4` mm into its own fan, since the engine welds on exact positions. Where
a fold pairs the faces so that a vertex still carries both fans, that edge is paired the
next way round and the fans counted again, up to four times. A panic the engine raises
anyway becomes an error.

Every operation answers a new `Solid` and leaves both sides as they were, so one cavity is
cut by several groups in turn without being read again. Nothing at all is the empty
solid, not an error: union and difference pass the other side through, intersection
answers empty. The engine reports an empty result as an error, `"empty pos matrix"`, and
`Solid` turns that one into the empty solid.

The engine works in `f64`; a mesh goes in and comes out as the pipeline's `f32`.

## What it costs

On an M1, a sphere minus a hundred square prisms:

| Sphere faces | Read | Boolean |
|---|---|---|
| 200 k | 73 ms | 120 ms |
| 1 M | 350 ms | 0.52 s |
| 4 M | 2.2 s | 2.9 s |

The weld and the seams run on every core (ADR 0314), and so does the engine but for its
grouping of coplanar faces and its simplification of the result (ADR 0315). At 4 M faces an
8 GB machine swaps, which the last row includes.

Cost follows the faces of both sides and the crossings between them. A union of thousands
of shapes crossing each other — the struts of a scaffold at every node — is many times
dearer than one cut of the same faces; see the lattice in `hollowing.md` for how that is
avoided.

## What it promises

The same two solids answer the same triangle list, bit for bit, on any number of threads
and in the browser (ADR 0315).

## Combining models

`core_volume::combine` is what the window's Combine models runs (ADR 0304). Each model is
split into its shells and they are unioned first: the engine reads shells that cross — a
part pushed into a base — without a complaint, and then counts what they share twice. A
model with a shell wound inward is a part with a cavity, and is read whole. The models are
read as solids in parallel and folded down a tree, so `n` of them cost `log n` rounds rather
than `n` cuts into one growing whole. The model of the most faces stays out of the tree and
is cut once at the end, as a difference cuts its first once with everything after it unioned:
every pass through the engine costs the faces of both sides, so letters folded into a
million-face model a level at a time cost three passes over it, where one is enough —
`benches/boolean.rs` measures it. A model the engine refuses as it stands is patched for it
first, as a plug's model is (ADR 0321): on a million faces folded at four edges the field
had rounded letters and pins away at 0.2 mm, where the patch moves the surface only at the
faces it cuts out. If any of them is still not a solid the engine reads, or patching leaves
nothing of it, all of them are sampled instead,
each a field on one lattice — precision 0.5 at their combined area, coarsened to the budget
as hollowing is — combined by `min`, `max` and `max(a, -b)` and extracted once.
`combine_exact` is the same without the field, refusing with `NotSolid`.

`combine_exact_toward` is what labels take (ADR 0311). The first model is cut by a plane
square to the side the others stand on, 0.5 mm under the lowest of them, and only the side
above goes through the engine with them. The cut makes every point on it once, keyed by the
edge it came from, so both halves carry it bit for bit. On the side below the cap is its last
faces, as many as `Cut::cap_faces` says, and their corners are the seam. In the answer the
cap is the faces with every corner within 0.1 µm of the plane: the engine leaves the cap as
it was, 0.5 mm clear of anything it adds, and the side above holds no face of the model's own
in the plane but one looking down out of it, which a plane at a height the letters set all
but never meets. Both caps go, the seam's points are matched by position — negative zero
taken as zero, which the engine answers for some — and every edge along it must be walked by
one side and back by the other, or the whole model is combined after all. A model that is
torn or of several shells is combined whole from the start: cut, the side below would keep
what the whole cut refuses, or count twice what crossing shells share.

## Drilling

A hole costs the faces near it, not the model's (`core-volume/src/drilled/local.rs`). Bodies
whose boxes meet, each 0.5 mm wider, or that one face reaches together, are one site. The faces
whose boxes meet a site's are its patch; no face outside it can be cut, and those keep their
corners bit for bit and their place in the shell, cavity or infill. Only the patch is searched
for the cavity's faces.

The engine wants a closed solid, so the patch is closed over each loop of its rim: straight
out from the box's centre to a sphere past the patch, then round that sphere to the pole
nearest the loop. The box is convex and the rim outside it, so a cap run straight out misses it;
the rest is checked to stay clear of the ball round it. Patch and cap together then differ from
the model by a closed surface that does not enter the box, hence by one whole winding number all
through it. The solid angles of both, summed at the box's centre, give that number, and as many
boxes about everything make it up. So a patch of an outer wall, of a cavity's or of both, or no
patch at all for a body buried in solid, is cut as the whole model would be.

In the answer the cap is every face with a corner on those spheres. What is left must have the
rim the patch had, compared as a 64-bit sum over directed edges in which an edge cancels its
reverse; the same sum over the whole model, zero, says beforehand that it is closed. A model
that is not, a patch over half of it, a rim still tangled after four growths, a cap that will
not clear the box or an answer that does not join back sends the whole model through the
engine. Shells that cross stay crossed, as in a model with no hole, and print the same.

On an M1 with 8 GB, one 7.85 mm hole in a hollowed model of 3.8 M faces takes 0.07 s where the
whole model took 7.6 to 8.8 s; a pass over the model's faces, one more a site, is most of it. So
the cost grows with the sites, and past 64 of them, where 2 M faces take 1.1 s against 1.6 s, the
whole model goes through instead. `benches/boolean.rs` measures both a solid ball and a hollow one.

A plug is cut from the same closed patches, met with the box kept round its hole rather than
put back. There each shell of a model of several is closed on its own and they are unioned, as
a read of the whole unions them, or a plug where two cross would hold what they share twice.

## Primitives

`core-geometry` builds the closed meshes a boolean is usually handed: `cuboid`,
`oriented_box`, a convex `prism` stood upright, and a `cylinder` whose flats
`segments_for` counts from a tolerance in millimetres.
