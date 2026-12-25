# Hollowing and infill

How a solid becomes a shell and what fills it. `core-volume`: `hollow.rs` holds the modes,
blockers and assembly, `infill.rs` and `infill/` the lattices. Both stand on `volume.md`.

Why: ADR 0058 (band on the isosurface), 0059 (cavity appended, not welded), 0063 (the
budget), 0083 (the precision ceiling), 0189 (a hole is what drains a cavity), 0260 (kept
fields), 0302 (the lattice is cut exactly from the cavity's mesh), 0346 (a hole drilled
first is part of the shape).

## What comes out

`hollow` returns the whole solid ready to slice, plus the volume the cavity saves: three
meshes appended in one buffer and nothing else.

| | Internal | External |
|---|---|---|
| outside | the model, byte for byte | the surface grown by `t + v/2` |
| void, wound inward | the surface `d = -(t + v/2)` | the model, wound inward |
| solid, wound outward | a hive's or grid's walls, or a scaffold's struts, clipped to the cavity | — |

Nothing is welded, so the model's triangles never pass through the cavity and the outside
keeps every imported detail. The positive winding rule does the arithmetic: `+1` in the
wall, `0` in the void, `+1` in a strut or a lattice wall, and `+2` where struts overlap at a
node (ADR 0071).

## The cavity

The isosurface `d = -(t + v/2)`, `v` the lattice, extracted from a field built around
*that* surface rather than the mesh (ADR 0058), so the cost is the mesh's own field whatever
the wall thickness. What comes out is clustered onto the lattice, so a smooth cavity is a
few large facets rather than a triangle per voxel face (ADR 0084); its triangle count
follows its own shape. Clustering pulls a vertex up to half a voxel and interpolation adds
to it, so the cut stands half a voxel past the wall: `t` is the wall at its thinnest, not on
average (ADR 0449).

A wall thicker than the model leaves the field empty, `extract` returns nothing and the
model comes back unchanged with `cavity_mm3` at zero — the honest answer to "hollow this
3 mm spar with a 2 mm wall", and the CLI reports it as a defect.

`External` is the same build at `iso_mm = +(t + v/2)`: a mould. Infill and blockers do not apply;
thin parts kept solid do.

The fields are built from the shells that bound the solid, not from every shell of the
mesh. A shell most of whose faces have the rest of the mesh standing just outside them — a
stray part left inside a sculpt — is left out of them. A field over it reads its outside
as air and cuts a wall around it. It stays in the model, so under the non-zero rule it
prints solid wherever it is, in the wall or standing in the cavity. A mould turns the
bounding shells inside out, not the stray ones, which would print as resin in its void
(ADR 0186). A shell with no volume, a stray film, is left out too: it bounds nothing and
gives the field a seam no side can be read off (ADR 0448).

Where bodies overlap, a face of one inside another bounds nothing, and the field would cut
a wall along it. A face a closed bounding shell holds just outside its middle and corners
is left out (`shells/buried.rs`, ADR 0450), so overlapping parts share one cavity. The field
is then built over an open surface, which only the whole mesh's winding number can sign,
so a forced pseudonormal keeps every face. One sign serves every field of a run: the
winding hierarchy `outer_shells` builds over the whole mesh (`Signer::of_shells`).

A shell's cavity is split into pieces once meshed, and only what can hold resin a drain
reaches is kept (`hollow/kept.rs`, ADR 0448): a piece wound against the rest is solid left
loose in the cavity and goes unless it touches a blocker; one smaller than a ball of the
default 3 mm drain stays solid; and where two or more are left, one the model's winding
number puts outside is a wrong side in the field and goes, unless none reads inside, when
the largest stays. `cavity_mm3` counts what was kept.

An open floor carries the cavity out through the floor the model stands on (ADR 0313).
`HollowSettings::open_toward` is the way to the plate in the space the wall is measured in,
`plate_down` of the placement, so it follows the model's turn and a shell turned after it was
built is stale. `carve` reads the cavity's outline a band in from the floor's inner face —
`floor − wall − band`, where it is the cavity's own — and sweeps it along that direction to a
band past the floor's outer face: `max(h − s, s − e, cavity(q))`, `q` the point carried back
onto the outline's plane, taken with `min` into the cavity before the blockers, so a blocker
still keeps the floor solid where it stands. The floor is then cut out of the mesh itself:
the cavity's mesh is cut across clear above the opening, its side toward the plate taken out
of the model through `combine_exact_toward`, which sends only the model's bottom through the
engine, and the rest appended wound inward and welded along the cut; above the opening the
cavity stands inside the model and appending it is already exact. Surface nets pinch a cavity
into edges four faces share, and a plane through one leaves the side cut off open, so up to
eight planes are tried, each 0.618 of a voxel further up, until one leaves a side the engine
reads. Only the model's shell standing on the floor goes through; the others are appended as
they were. Where no plane serves or the seam does not close, the whole model and cavity go
through `combine_exact`, and the faces still carrying a corner of the cavity's are its range:
a model of several shells crossing at its floor always goes that way, since the engine unions
them whole. On a half-million-face ball the cut costs 0.29 s against 1.06 s whole (the
`open_floor` bench). The void
reaches a band past the floor, so a lattice standing in it is cut flat at the floor rather
than left under the plate. Where the engine refuses a torn model, the cavity is appended
whole, the model's floor stays in the mesh and only the fill rule opens it. A floor that is
not level opens only where the outline reaches it: a ball opens in a disc at its bottom. Only
a shell has a floor; a mould ignores the direction.

## Blockers

A flat-ended rod of radius `core` from `from` to `to`, grown by `r` and a wall `w` all round
— with no core, a ball of radius `r + w` swept between them — inside which the wall stays
solid, kept in model space so it travels with the model, subtracted from the cavity before
anything is meshed: `max(cavity, r + w - d(p, rod))` over the cavity's tiles and the rod's
own. `core` and `r` scale with the model; `w` is plate millimetres, so a sleeve's wall is the
shell's thickness at any scale. They keep a cavity out of a thin spar or a spike that would
print hollow and snap, and out of the sleeve around a channel or a walled hole.

A click drops a ball on the surface, and `ModelHollow::asking` walls every one a user placed
by the shell's thickness, so its radius is how far it reaches past the wall into the cavity
(ADR 0396). `blocker_under` picks the ball for a click and for `--keep-solid`. Fitted, it is
`fitted_blocker`'s: a ray from the click straight in to the
far side, the ball centred halfway with half that width; with no far side the inspector's
radius stands. A shift-click puts down `rod_to`: a rod from the last blocker's end to the new
ball, as wide as it. An alt-click removes the nearest one the view ray enters before halfway across the part, so one
deep inside goes and one behind the far wall stays.

## Thin parts kept solid

`HollowSettings::solid_under_mm` keeps the wall solid wherever the model is thinner than
`s`: the cavity is taken only inside the model opened by a ball of `r = s / 2` (ADR 0404).
A band reaches two voxels, so neither half moves a field: the model's band is built at
`iso = -r`, its surface extracted as the eroded solid, and that solid's band built at
`iso = +r` on the cavity's lattice. A part thinner than `2r` has no eroded solid and so no
opened one; a shell's cavity field is intersected with the opened one before the floor and
the blockers, a mould's void is the opened model instead of the model. `cavity_field` does
it, so a kept field moves its blockers without opening again. The 40 mm ball of the
`opening` bench hollows in 0.93 s plain and 2.1 s with 6 mm kept solid.

## The lattice

| Pattern | What it is | Its numbers |
|---|---|---|
| Hive | hexagonal cells standing on the plate | hexagon diameter, density |
| Grid | square cells standing on the plate | cell width, density |
| Scaffold | struts on the edges of a cubic lattice stood on a corner | cell, density |

Walls, struts and crossing holes follow from the two numbers (ADR 0320).

Each pattern is written down twice: as closed meshes on the global lattice — prisms for
the cells, cylinders for the holes, square bars for the struts — and as a closed-form signed
distance `solid(p)` (ADR 0302). The meshes are what a run cuts with, exactly, through
`core-csg` (`csg.md`): walls come out flat, holes round to `ROUND_TOLERANCE_MM`, and the
faces follow the cells rather than the lattice the cavity was cut on.

The shapes come in groups whose shells never cross, so each group is one solid the engine
reads. In every pattern the cavity is the void, whole, and what the lattice leaves standing
in it is appended as solid.

- **Walls.** A hive's or grid's walls are the cavity less its cells, then less each group of
  holes in turn, so they are one solid and a hole is an opening through it. A void built
  from cells and holes appended instead is right for the fill rule, but every cell's face
  is still drawn across the hole it meets, a membrane in the viewport that never prints. A
  hole reaches into the cells either side of its wall, half an inradius in a hive and a
  quarter of a cell in a grid, so no end of it lies on a wall's face.
- **Struts.** A scaffold's groups are each cut from the cavity and appended, not unioned:
  they overlap at the nodes, and the fill rule unions them as it does a support's struts
  (ADR 0041). The struts along the first axis run whole and the other two stop at each node,
  so the overlaps are small. Unioning them is what a lattice cannot afford: a scaffold
  crosses itself at every node, and on a 140 mm block that union took 17 s against 0.5 s
  for the three cuts.

The cavity's mesh comes from surface nets, which branches where two sheets of it touch along
an edge; `Solid::new` splits those seams (`csg.md`), so it is almost always a solid the engine
reads. Where it is not, the lattice is cut from the field instead: `max(cavity, -solid)` over the
cavity's tiles, as the blockers are, extracted once. That answer is the cavity's own
lattice, rough where walls meet, and it fills the cavity's volume rather than its surface,
so it is priced against the budget first and refused with `TooFine` rather than run over it.

**Hive.** Hexagons of diameter `D` across their corners, on a triangular lattice whose pitch
is the hexagon across its flats plus the wall, `sqrt(3) D / 2 + t`. A point is measured
from the nearest centre, which is one of the four corners of the lattice rhombus it stands
in, and the cell is the largest of its three distances along the side normals less the
inradius.

**Grid.** Walls `t` thick on `x, y = k (c + t)`, so the cells are `c` across.

**The wall a density makes.** Cells of opening `a` on a pitch `a + t` leave `1 - (a / (a +
t))²` of a plane solid, squares and hexagons alike, so `t = a (1/sqrt(1 - d) - 1)`, with `a`
the cell for a grid and `sqrt(3) D / 2` for a hive.

**Crossing holes.** No cell of a hive or grid is closed: a round hole runs along the line
between every two neighbouring centres, through the middle of the wall they share. A hole
is `0.4 c` across, under a hexagon's side `D / 2`, so it never cuts the junctions away. Rows
stand `0.6 c` over the cavity's floor and then every `1.25 c`, and none below the first, so
the walls stand whole on the floor and every hole is an arch rather than a slot. All the
cells of a cavity are then one pocket, which one drain hole empties (ADR 0189). A sliver of
a cell at the rim lower than the first row has no hole of its own; the drainage check
reports it.

**Scaffold.** The struts are square, `x c` across, on the edges of cubes of side `c` turned
so the body diagonal stands upright: every strut climbs at `asin(1/sqrt(3))`, 35° off level,
so none starts in mid-air and every node is held from below. Three square bars through a
cube fill `3x² - 2x³` of it exactly, so the density a user states is inverted by halving
for `x`.

**What it costs.** The walls cost what their holes cost: each group is cut through the
whole of the walls cut so far, one after another, and the engine's cost follows the faces of
both sides. Two things keep that down. A shape whose box meets no tile of the cavity's field,
band or inside, is never meshed; on a curved model much of the lattice's box is air. And the
cavity is halved across its longest side four times over — sixteen pieces, two for each of
eight threads, fixed so that every machine carves the same mesh — no piece under four reaches
across, each half the engine's own intersection and difference with one box.
The pieces are carved in parallel and appended; two halves meet face to face on the cut,
which the fill rule reads as one solid. A plane cut through `core-geometry` would be cheaper,
but it leaves loops open at the cavity's seams. A halving the engine refuses carves that
piece whole.

Measured on a 140×70×80 mm block with a 2 mm wall at precision 0.5, 6 mm cells and 2 mm
walls, before the culling and the pieces, the lattice's share of the run:

| | Field | Exact | Faces, field against exact |
|---|---|---|---|
| Hive | 3.2 s | 5.0 s | 2.45 M against 0.70 M |
| Grid | 2.4 s | 1.5 s | 1.73 M against 0.40 M |
| Scaffold | 3.2 s | 1.4 s | 4.21 M against 0.31 M |

Appending the holes to a void of cells instead took 0.9 s for the hive and 0.5 s for the
grid there, and drew the membranes above. And by `cargo bench -p core-volume --bench field -- infill/` on a 100 mm ball, the same
settings, the exact cut whole against culled and in pieces:

| | Whole | Culled, in pieces |
|---|---|---|
| Hive | 5.9 s | 2.4 s |
| Grid | 2.3 s | 1.3 s |
| Scaffold | 1.0 s | 1.2 s |

A scaffold's three groups were already cut in parallel, so on the ball the halving is what it
pays for. On a 406k-face bust, whole against in pieces: hive 5.5 s and 2.4 s, grid 2.1 s and
1.5 s, scaffold 1.6 s and 1.2 s.

## Precision

One number, 0 to 1, for how smooth the cavity comes out, as every resin slicer states it.
It moves the cavity's lattice geometrically from 0.8 mm to 0.05 mm, because cost is its
square, and it is capped three ways: a wall always gets three voxels, nothing is finer than
`sqrt(area / 7e6)`, and what survives is priced against the budget before a voxel is
filled. It is not the layer height — the outside never passes through the lattice.

The area cap is what makes precision mean one thing on every model. A spacing in
millimetres alone costs four times as much on a model twice as long; a cap on the longest
side instead gives a spire and a block of that height the same spacing and nothing alike in
cost (ADR 0083). `MIN_WALL_MM` is what the finest lattice can carry three voxels across,
and it is the only floor a wall has.

## The budget

`HollowSettings::budget_bytes`, 1.5 GB by default, is what a run may take. `build` prices
the tiles the band will reach before filling any, and over budget the run is not attempted:
the lattice is coarsened to the spacing that would have fit, a twentieth coarser again, and
retried, up to three times. So a run ends in a cavity, never in an exhausted machine, but
it cannot promise the lattice asked for — `Hollowed` carries the spacing it settled on and
whether it coarsened, the CLI prints both and the window says so (ADR 0063).

The budget covers the field and the cavity's mesh. What is downstream — the contours a
dense lattice puts on every layer, the stack, the file — is not priced, so a honeycomb of
1 mm cells still costs what that honeycomb is.

## Drain holes and channels

A hole is a cone, meshed by `core-volume/drain.rs` and never voxelised, so it is exact at
any layer height. Its mouth starts a radius clear of the surface — more than the sag of any
surface curving away under a hole that wide — so the mouth is never left capped. The bodies
are taken out of their own model through `core-csg` (`drilled`, ADR 0322): the shell, its
cavity's ceiling and the lattice bonded into the wall in one boolean, and the support trees
the bodies reach one tree at a time (`drilled_pieces`), so nothing beside the model loses
anything, and only the faces near a hole go through ([`csg.md`](csg.md#drilling)). A model
refused even mended keeps the old cut: the bodies appended wound inward and `CUT_WEIGHT` deep,
which outweighs whatever stands there, any other model too (ADR 0188).

| | What it is | Where it comes from |
|---|---|---|
| `DrainHole` | mouth on the surface, axis into the model, diameter, depth, taper, outline (round or a polygon of 3 to 12 sides, turned from the level) | a click in the window, `--drain-at` in the CLI |
| `Channel` | a prism of its outline swept along a polyline, mitred at each bend | clicks in Channel mode, `--channel` |

Holes and channels live in the model's own space beside the blockers, and are cut on their
own rather than by the hollow run: `drill` meshes the bodies and whoever is about to slice
or draw the model appends them (ADR 0075). A cut needs no cavity, so a click opens a hole
the same frame, and the shell does not go stale behind it. A hole placed on the plate is
measured there: its width comes back through the least scale, its depth along its axis, and
the wall under its face. `hole_at` puts one on the surface nearest a point, which is how the
CLI places a hole without a cursor.

A hole's own volume is not taken off the resin saving: it is a cone through a wall, and the
number it would move is smaller than the cavity's own rounding.

Two things make a hole actually open. Its mouth starts `MOUTH_LIFT_MM` past the surface
plus whatever that surface rises around the rim — `lift_for` casts a ray out of the
material along the hole's axis at twelve points around it — so no film is left over the
mouth. A ray that meets air first counts nothing, so another part of the model standing over
the hole is never cut; nor does one rising further than the hole is deep, so a mouth in a fold
is not lifted through the lobe folded against it.
And `pierce` deepens a `HoleKind::Drain` on a hollowed model until it is through the wall,
`thickness + 2 voxels`: what a search chose, or was drilled into a trapped pocket, has to
open it. A hole a user sets at a point is `HoleKind::AtDepth` (ADR 0414) and stops at the
depth typed; short of the wall it is a dimple, which the drainage check reports, and its
plug is no longer than the hole. On a solid model the depth is what was typed.

A hole drilled into a model that is still solid is `HoleKind::Walled` (ADR 0346): part of
the shape, not a drain. `sleeves` keeps the cavity a wall off it, from its mouth to its tip,
as it does a channel; `pierce` leaves its depth, and its plug is as deep as the hole.
Clearing one from a hollow model rebuilds the shell, as clearing a channel does.

A hole in the raft (ADR 0347, 0441) is kept with the model in its space, takes no plug and is
never deepened or walled. No hole cuts a support tree. The Drain tool meets what prints: the
model's surface drilled and hollowed, and its raft as it prints, with a hierarchy built on a
worker (`PrintedSupports`); a ray passes through the trees. A click adds nothing only where
its hole would lie wholly inside one drilled at least as wide, so a click on a hole's floor
drills on through it.

A polygon's corners lie on the hole's diameter and its turn is measured from the level line
`frame` lays the first corner on wherever the axis is not upright, so a user turns a corner
to the top of a hole in a side wall and the roof prints as a point rather than a flat span.
The level is the plate's: a hole placed on a turned model stores the turn, in its own
space, that lays the first corner that far off the plate's level (`turn_in_model`), and
then turns with the model. A channel is one prism of its outline swept along its points, round or a polygon alike. The
outline is turned from the level about the first leg and carried onto each next one by the
least rotation that takes the one leg onto the other — the polyline's rotation-minimising
frame (Wang et al., "Computation of rotation minimizing frames", 2008), where the double
reflection reduces at a corner to a reflection in the plane bisecting it — so the outline
never twists, and both legs meet that bisecting mitre plane in the same ring. A mitre reaches
out by the secant of half the turn, so a turn sharper than a right angle is made as two, set
apart along a short leg long enough that neither folds; two such splits that meet in one
point are one, and a channel that doubles straight back has no mitre and is refused. The viewport cuts holes and legs to
that outline, not to its circle: the shader reads a cut's first corner and count of sides and
measures a point off the nearest side, and stops a leg at the mitre planes it shares.

A plug is what a hole took out of the wall as it is cut, after `pierce` (ADR 0321): the
model cut down to the hole's body, a convex frustum whose outline is moved in by the gap —
by `gap / cos(π/n)` at a corner, so every side clears by the gap — and as long as the wall
where the model is hollow but no longer than the hole, as deep as the hole otherwise or where
it is walled, and none for a hole in the supports. A taper the gap closes first ends
the body where its radius is `THINNEST_MM`, and a mouth it closes leaves that hole an empty
plug, counted in `Plugs::closed`, without failing the others. The model round the holes, its
shells unioned, is intersected with each body through `core-csg`, so its inner end
is flat and its outer face is the model's surface itself, over a cone's tip as over a flat
face. Each body first loses the holes drilled before its own that meet it, so a hole drilled
over an earlier one takes a plug with that hole through it, and one wholly inside an earlier
hole an empty plug, which that hole's own fills. A model the engine refuses is
patched for it first — holes filled, the faces round an edge still not walked once each way cut
out and filled over. One refused even then has the outer face sampled on four rings instead,
each point dropped onto the surface by a ray cast out of the wall the way `lift_for` reads a
rim. `laid_beside` stands a plug on that flat end in a row past the model, for the window
and the CLI alike; the window then moves each to the spot nearest that clears every model,
support, raft and plug already down by the plugs' spacing, inside the plate's margin while
there is room (`core_plate::place`), set aside past the plate's right edge and reported
where there is none. The window cuts on a worker the plugs `plugs_kept` does not keep (ADR 0488) whenever
a model's holes, wall or gap differ from what they were last laid for — one cut a
model at a time, none during a drag, from the boxes round each hole last read while the
Drain tool is open — and lays them into the edit that changed them, a tool's value
included, even where the cut waited on another or on a drag, and into every plate the
history holds after it, so no later undo takes them away (`History::land`); a model opened
from a project takes the plugs it was saved with, and a copy lays its own. The gap a user sets is
the fit that prints, so a resin whose tolerance compensation is off has its hole and outer
offsets taken off it (`Compensation::fit_drift_mm`).

A channel runs exactly between the points it was given, which is what `--channel` hands
over. A run of clicks is not those points: `channel_under` sinks the spine a radius and a
mouth's clearance under every point it was clicked at, and only the two ends climb back out
to open on the surface. A spine left on the surface would be tangent to it and cut an open
groove along the model rather than a tunnel under it.

A channel is a pipe through the part, so the cavity has to keep off it: `sleeves` turns
each leg of the spine into a `Blocker` of the tube's radius and the wall, and the window
and the CLI pass those in with the blockers a user placed (ADR 0076). The wall of the pipe
is therefore the wall of the model. A channel dug or cleared on a model that is already
hollow rebuilds its shell at once, at the numbers it was built at, and a sleeved channel
drains its own two mouths, not the cavity it crosses.

That rebuild does not build the field again. A run is `cavity_field` then `carve`, and the
field holds neither blockers nor infill, so the window keeps the fields of the models it
hollowed lately and carves a kept one again: 0.4 s rather than 5.4 s on a 406k-face bust.
They may hold 512 MB together on the desktop and 128 MB in a browser, a field over that is
never kept, and in a browser they make way for a field being built or a plate being sliced
(ADR 0260).

The window drills each model on a worker a moment after its cuts or mesh change, and its
raft on another — only the pieces a body's box reaches are cut and shaded again — and
draws what it gets with the cavity's faces found again near the holes — within a micrometre of
the shell's cavity — and hands it to `bake`, which otherwise drills the model itself. Until it
lands, and on a model the engine refuses, the cut is drawn as follows. Nothing meshes the
surface of a hole: the bodies are already there, wound inward, so the face that survives culling is the
far wall of the tube — the one a hole is looked into. Four passes resolve it per object:
the bodies into the depth plane, the object itself counted into the stencil against that
depth, the bodies again wherever the count says material stood in front of them, and once
more to take their depth back out where it did not. The opening is therefore closed by a
silhouette resolved per pixel, and nothing approximates where the tube meets the surface.
See ADR 0201 for what the alternatives cost.

## Trapped resin

A cavity with no way out prints full of uncured resin. `core-supports` finds those pockets
on the stack rather than in a field: `TrapScan` takes layers in print order on a 0.05 mm grid,
grows each one's material by a cell, reads the air between its runs, and joins the runs that
touch across a row or across a layer. A cell is material where the layer covers its middle, so
a wall thinner than two cells reads in steps that meet only at their corners; grown, they
close, and the air reads a cell short of each wall, a pocket about 1.3 % small on a 2 mm
shell (ADR 0411). A pocket that reaches the edge of the grid, the first layer or the top of the
stack has somewhere to drain; one that closes without ever doing so is trapped, and its
lowest layer is where a hole goes. Each one carries what it holds, where its hole goes and
the box it fills. See ADR 0072 for why it lives there and what the grid
costs it.

The CLI folds the scan into the pass that writes the file, and reports each pocket with
what it holds; `--strict` fails on one. The window checks a model at a time on a worker
thread, when the Drain panel is asked to and at no other time, and offers to drill a hole
into every pocket it found, from the nearest surface and deep enough to reach it. A hollow
run, a hole or a channel leaves the last check out of date rather than starting another,
and a run drops what the last one found, since the cavity it stood in is a new mesh
(ADR 0198). A model a pocket was found in has its cavity painted red in the viewport
wherever a pocket stands in it — `Hollowed::cavity` is the face range of the shell that
bounds the lot, and each pocket's own box is what the shader keeps the red inside
(ADR 0190, 0200). The x-ray of `viewport.md` is what shows it, turned on by hand.

## Suggested drains

`--drain-at auto` puts the holes in itself (ADR 0401). `core_volume::holes_out` proposes them
for one pocket from its point `p`, the middle of its floor, in the pose the model prints in.
A drain's rays start a radius `r` over `p`, so a level hole's lowest point is the floor; a
vent's start `r` under the ceiling straight over `p`. Seventeen rays go out: the vertical,
eight round it at 45° and eight level. Each is followed through the `Bvh` face by face, at most
32, and ends where it last leaves material, having entered by the face before. There the hole is
drilled along the face's normal, not the ray, as a click drills it; it must meet the cavity
within the wall the ray crossed, else it would run through the solid to a far side, and it
reaches a diameter past that wall, or as far as `pierce` carries it through the wall the cavity
was cut to. A second cast, on from the wall across the cavity, finds its far side: the hole stops
0.5 mm short of it, half a lattice cell of the far surface's error and a layer to spare, so a
cavity a millimetre thin under a lid is not drilled through the lid. Four things drop a mouth:

- off a face: eight points of the rim, cast back along the normal from `0.2 r` out, must each
  meet an outward face within `0.4 r` — a sphere of `2.5 r` curves away by `0.2 r`, and an edge
  or a fin narrower than the hole leaves a point over air;
- on the plate: on a model resting on it or on its raft, the mouth's lowest point
  `z − r·sqrt(1 − n_z²)` must stand a millimetre over it, where the first layers spread and
  close it;
- no room: a cavity whose far side stands nearer than the wall's crossing plus the clearance;
- crossing: a ray that crossed more than one wall goes to the end of the list, since its hole
  may serve a second cavity on the way.

A drain ranks by `z + r·n_z` in steps of 0.1 mm — lower first, a face looking down a radius
lower — then by its distance from where the rays start; a vent by height alone.

`core_engine::suggest_drains` proves them. One scan finds the pockets. A round drills one
untried proposal a pocket still waiting, each two diameters clear of every mouth chosen,
beside the holes already kept, and scans once; a pocket is still there while a box of the scan
overlaps its own, which a hole that left part of it or moved its floor cannot hide. Each scan
checks every hole kept so far again: a try that fails for its own pocket but opens a neighbour
gives the neighbour's hole a pass it did not earn, and once that try is gone the next scan finds
the neighbour again, drops its hole and sends it to its next proposal. Four rounds at most for
drains, then four for vents, a vent proven with only the vents drilled so it reaches its pocket
alone, then one scan with everything for what is left: ten at most. A pass earned in the last
round is checked only by that last scan, which reports the pocket trapped rather than trying
again. The scans cut the model at the analysis step (ADR 0457), so a hole is proven the same
whichever printer prints it.

## What it does not do

- A hollowed mesh is not watertight and `diagnose` says so. Nothing downstream of the
  rasteriser asks, but it cannot go back into `build`: the winding number would read the
  cavity as a second shell. Step 8e cuts the cavity's *field* instead.
- The shell is kept in model space but measured on the plate, at the scale the model
  stood at (ADR 0185). A model scaled after hollowing has a wall scaled with it; the window
  notices and asks to be run again.
- A channel narrower than three cells, 0.15 mm, drains in life and reads as closed to the
  scan, so the pocket behind it is reported. The error is a hole nobody needed.
- A torn model's open floor is drawn closed: the engine refuses it, so its floor stays in
  the mesh and only the layers show it gone. A floor on the plate seals the cavity until
  the print comes off, which the drainage check reports as a suction cup it is.
