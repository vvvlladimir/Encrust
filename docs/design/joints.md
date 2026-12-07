# Joints

How `core_joint::join` finds room on a cut face, sizes what goes there and builds it into
the two halves. Why it is done this way is in ADR 0306; the kinds made for resin are in ADR 0475,
how they stay inside the model in ADR 0476, and how they are sized and placed in ADR 0480.

## The face on a grid

The lower half's cut face is read back from its triangles: those lying on the plane and
facing along its normal. Their edges used only once are the face's outline. The outline is
filled into a square grid in the plane by the even-odd rule, one row at a time. Each cell
is 0.05 mm, or as much coarser as keeps it to 1024 cells across the face.

Two exact Euclidean distance transforms, one to the outside and one to the inside, give
every cell centre its signed distance to the edge. Each is one pass down the columns and one
along the rows, over the lower envelope of the parabolas rooted at each cell
(Felzenszwalb–Huttenlocher). Half a cell is taken off, since the edge lies between a cell
and its neighbour across it. Four-connected flood fill splits the face into its separate
pieces, so a cut through two legs gives two.

In a hollow model, pegs are placed on the face of the model's outside rather than the
shell's: a shell wall is too thin for a peg, and a socket over the cavity stands on a
pillar (below).

## Where fixings go

A fixing needs `reach` from its centre to the edge, and `gap` to the next fixing:

- `reach` = socket radius + 0.8 mm of wall, where socket radius = peg radius + clearance, round
  the corners of a profile that has them;
- `gap` = 2 × `reach` + 0.5 mm, so two sockets, or two pillars, never meet.

The candidates on each piece are about a thousand cells at least `reach` from the edge, every
so many of the grid's rows and columns, and the widest. All are tried, side by side, and only
those that take the fixing stay. A single fixing takes the one where it is built longest, in
0.25 mm steps, and the widest of those. Several take,
first, the one furthest from their middle (one end of the piece), then each time the one
furthest from those already taken (the other end, then the widest gaps).

The try sounds the model from the spot into each half: a ray through the `Bvh` at the centre
and rings of them at half the socket's rim, at the rim and two cells short of `reach`, eight or
more to a ring and at most 0.8 mm apart. A ring's rays lean in by a frustum's taper, along its
socket's wall. The rays run against the uncut model, so the first hit
is the far surface. Within the rim the least distance has to hold the socket and its floor; on
the outer ring the socket alone, so a side that leans in keeps a wall all the way down, nothing
of the socket coming out of it. A peg is shortened to what that allows after 0.8 mm of floor and
the clearance, and the spot is refused if it leaves less than half the peg:

| Kind | Socket depth in the lower half | Socket depth in the upper half |
|---|---|---|
| Pins, frusta | — (the pin sinks 0.1 mm into it) | length + clearance |
| Dowels | length / 2 + clearance | length / 2 + clearance |
| Magnets | thickness + clearance | thickness + clearance |
| Rods | length / 2 + clearance | length / 2 + clearance |
| Balls | — (the neck sinks 0.1 mm into it) | the ball's top + clearance |

A magnet or a ball is never shortened: a spot not deep enough for it is refused. Where a piece
takes no magnet or rod with 0.8 mm of wall and floor, it is tried once more with 0.4 mm. A rod's
length, which the holes' clearance leaves free at both ends, is `Fit::rods_mm`.

An automatic peg is 0.6 as wide as the widest circle its piece holds, rounded down to
0.5 mm and kept within 1.5–12 mm, and twice as long as it is wide. Where fewer fit than
asked, it is tried half a millimetre narrower, down to the least, then once at the least as
long as it is wide, and the widest that fits in as many places as any did is taken. A piece under 1 % of the largest and under 1 mm across is
a scrap of the seam, not a piece left bare. A keyed set makes its
first peg 0.7 times as wide, at least 0.75 mm, so no turn of one half maps the sockets
onto the pins.

## Placed by hand

Where `Joints::at` is not empty, each point is set down on the seam along its normal and taken in
turn where it stands on the face, `reach` from its edge, clear of those taken before it, and deep
enough; else its `Refusal` is the first of these it fails, and the others stay. A peg sized from
the face is tried narrower there as on a spread, a magnet or a rod at the thinner wall. Nothing
is asked of pieces no point is on. In the Parts mode the points are the chosen cut's own joint's,
in plate mm, as the painting is (`cut/parts/by_hand.rs`).

## Flipped

What stands on the lower half stands on the upper where `flipped`, for the kinds one half carries.
The seam is turned over, its plane's normal into the lower half, everything is placed and built as
ever, and the two halves' work changes places at the end.

## The resin

A front end gives `Drift`: how much wider than drawn a hole, and a fit of hole and part, prints on
the resin while its tolerance compensation is off (ADR 0313). The gap drawn is the clearance less
it: less the hole's for a magnet or a rod, which were not printed. It may come out under nought, a
peg drawn wider than its socket, down to −0.2 mm.

## Pillars

In a hollow model a socket may fall over the cavity, or on a wall too thin to hold it. That
happens where the shell's own face is less than `reach` from its edge at the spot, or the
shell is shallower there than the socket and its floor. A bar of radius `reach` then runs
from the cut into that half, to 0.5 mm past the furthest of the rays at `reach` against the
outside. It is intersected with the model's outside, so it never shows through the
surface, and joined to the shell before the socket is taken out of it.

## The shapes

Pins, dowels, sockets and pillars are an outline carried along an axis and scaled on the way:
a circle, its flats within 0.01 mm of it and never fewer than 24, a circle cut flat at 0.6 of
its radius (D), or a hexagon, square or triangle. A peg's diameter is that of the circle round
its outline. A socket's outline stands the clearance off every side, so its circle is wider by
the clearance over the cosine of half the angle between two corners. Pins and dowels have one
side or corner cut flat at 0.85 of their radius, which vents a blind socket of air and spare glue.
Both outlines are laid on the seam's own axes, so a profile meets itself from either half. Their ends are chamfered
by a quarter of the radius, at most 0.4 mm. A socket's mouth is chamfered at 45°, by a
fifth of its radius and at most 0.3 mm, against the flare of the first layers. A socket's
cutter starts 0.5 mm outside its half, so no face of it lies on the cut.

A frustum's sides lean in by its taper, read square to a flat. Its socket leans alike, wider by
the clearance square to the side. Its tip keeps 0.2 mm across its flats, or the sizes are refused
as `NoTip`. Sized from the face it is 1.5 times as tall as it is wide, or only as tall as leaves
its tip 0.4 of its width. The narrower one of a keyed set is scaled whole.

## The ball

The ball stands on a neck on the half that carries it, and the other half holds the share of its
height asked, `grip`, over its lip. With R the ball's radius, the lip runs `u = (2 grip − 1) R`
under its middle, at radius `l = √(R² − u²)`. The half leans over by `swing`. A point of a cone
that leans up from the cut by `swing` about the ball's axis, turned by `swing` about the ball's
middle, comes no lower than the cut. So the other half is cut away under that cone, out past the
face's furthest point, and the ball's middle stands `u + l tan(swing)` over the cut, where the
cone runs through the lip. At nought nothing is cut away and the ball sits `u` over the cut. The
neck is as wide as stays 5° clear of the lip with the half leant right over, and no wider than 45°
of the ball. On a curved seam the ball stands higher by the seam's rise all over the face.

The cup is R + clearance about the same middle, its lip still `u` under it. It holds only where
its lip is narrower than the ball: `grip > ½ + √((R + clearance)² − R²) / 2R`, else `NoGrip`. Cups
are taken out one after another, as two faces' cones may cross. A connected piece of the face
gets one pivot, also when placed by hand. The spot reports the ball's height above the seam.

## The dovetail

A rail across a flat face, `width` at the cut and wider by its flanks' lean at its top. It runs
the face's long way, the longer axis of its second moments, turned by `direction`, through the
widest place of the largest piece. Every piece the groove and its 0.8 mm walls run over is joined
by the same rail; pieces left take one of their own beside it. It is
sounded every 0.4 mm along and across: there, the face has to be as wide as the groove and its
walls, the upper half as deep as the groove under the walls and 0.8 mm deeper over it, and the
lower as deep as the rail's root. The longest run along each piece where all of that holds has
to be at least half the piece and as long as the rail is wide; else the rail is tried at 0.75
and 0.5 of its depth, then refused.

The groove is closed 0.8 mm short of where the run ends at one end, and runs out of the model at
the other, so the halves slide together from there. It opens where less of the rail lies past the
run. The rail is a bar cut to the model's outside, flush with it at the open end and the
clearance short of the groove at the closed. In a hollow
model the rail and the groove each stand in a block cut to the outside as well. A curved seam is
`NotFlat`: the halves would have to slide along it.

## The key

The tongue is the band of the shell's own cut face from `inset` to `inset + width` in
from its edge. That is a rim inset round a solid face. On a wall narrower than the band
needs, `inset` shrinks so the tongue keeps to the wall's middle, but never below 0.4 mm of
wall outside the groove. The groove is the same band widened by the clearance on each side,
and deeper by the clearance.

The face is first narrowed to the cells where the upper half is as deep as the groove and 0.8 mm
of floor, and the lower as deep as the tongue's root and as much. The distance is read to that
edge, so the groove comes out of no side that leans in, hole or hollow. Where a piece takes no
tongue half its width, the height is tried at 0.75 and 0.5 of the one asked, and the first that
leaves the fewest pieces bare is built. The depth of every cell is sounded once for a face, two
rays a cell over at most a million cells, and each size tried reads it.

A band is traced by marching squares over `min(d − from, to − d)` at the cell centres.
Each cell's inside is a polygon of its inside corners and the edge crossings between them.
A crossing never comes within 2% of a corner. Points are keyed by their place on the grid,
so neighbouring cells share them. A saddle is joined through the cell's middle when the
middle is inside, and split into its two corners when not. The traced triangles are laid
at the band's foot and its top, and walled round every directed edge that has no twin.

## A curved seam

A cut along a line (`cutting.md`) joins across its seam as a plane cut does, with every
fixing standing the one way the halves come apart: the plane's normal in `Seam` (ADR 0471).
The seam is accepted only where its faces face along that way or lie square to it, but for
5 % of its area: slivers at its rim, a fold being caught by the parts going together (below).
Where they do not, the way is the middle of the narrowest
cone round the seam's normals, all but 2.5 % of its area (Bădoiu–Clarkson, 96 steps), turned
1.5° a step toward the faces still against it, at most 16 steps; it is turned onto the given
way's side, and refused nearer square to it than a cosine of 0.1. A loop's seam is its cap, a knife's the sheet it sweeps.
The lower half's faces lying within 1 µm of it are its cap, drawn flat on the plane. A spot's
fixing stands at the seam's height over it, read by a ray each way through the seam's `Bvh`.
Eight more rays round the socket's rim read how far the seam rises or falls against the
middle. A socket's cutter starts that much further out and a pin sinks that much further in. The
rim's rays are sounded from the seam where each meets it, and read against the middle, so a
wave costs no depth of itself. A spot the seam rises past the socket's depth round is refused.
There is no pillar under a curved seam's socket.

A key's band stands at the seam's height over each of its points: the tongue's foot and the
groove's cutter carried past what the seam rises within a cell, the groove's top past what it
rises within the clearance, so a slope does not eat the gap.

## Beside other cuts

A model cut into parts plans each seam's joint beside the others (`nearby.rs`, ADR 0484). The
cuts form a tree, each made on a side of an earlier one, so the parts go together seam by seam
from the last cut back, each step pushing two finished assemblies together along one seam's
normal (the assembly order of Luo et al., SIGGRAPH Asia 2012). Three things keep that possible:

- **Walls.** A seam's fixings are sounded against its piece and the seams cut later on either
  of its sides, so none reaches through a part into the next. Seams further than
  `MOST_REACH_MM`, 32 mm, from its face are left out.
- **Claims.** Each fixing put in claims a cylinder round its axis: its sockets' depth each way,
  its socket's radius, half a wall all round. Seams are planned in turn, those placed by hand
  first, then in the order cut; a spot whose claim meets one already made is passed over by a
  spread and refused by hand as `Refusal::Taken`, naming the cut. Two cylinders meet when their
  axes come within their radii and neither lies clear along the other's axis, a separating-axis
  test that may call a near miss at a slant a meeting, never the reverse.
- **Going together.** What stands out of a curved seam is no longer than the halves go
  together along its way before they meet (`apart.rs`): each corner of either half, but those
  within 1 mm of the seam, whose lean the way allows for, is sounded along it until it sinks
  0.2 mm into the other, found by halving; a graze or a corner inside a proud cap passes. Where
  the seam's own way goes under 10 mm, ways 8°, 16° and 24° round it that the seam still comes
  apart along are tried, and the one going furthest taken. A key taller than that is
  `JointError::Blocked`. Both Line and Parts use this same calculation before building. A
  plane through the whole piece parts it into half-spaces and has no assembly travel limit.

The Joints step and the cut plan through the same `Beside::plan_in_turn`, so what is shown is
what is built. The window keeps each seam's read by its joint and the claims beside it, and the
whole set by every joint, so a joint changed back is read again by neither.

## What fits

`Fit` is what a face takes of the joint asked: how many were asked and placed, what is built
otherwise than asked (`Change`: a size built smaller, a wall let down to 0.4 mm), and the
largest sizes that fit. `join` fills it as it builds, and `Joinable::fit` answers it on a cut
not yet built, with the bodies to draw: both go through one `Site`, so what is told before is
what is built.

Where something goes in smaller, the sizes offered are those built. Where fewer go in than
asked, the target is as many as the least sizes put in: each size of the kind is brought down
alone, the other as asked, by bisection over tenths of a millimetre to the largest that still
reaches it; where neither alone puts in all, both together in the proportion asked, by
bisection over twentieths, taken where they put in more. A size sized from the face has nothing
to offer. Each try finds room and builds nothing, at most ten for a size.

The window keeps the cut a read made and asks it again as a size changes, one read at a time;
a moved line or plane makes it anew. What goes in is drawn in the accent, what does not in red
in the widest place of its piece, faint and seen through the model; under the x-ray, as they
stand. No field is held to what fits:
the limit moves with the line, the two sizes trade against each other, and a magnet is as wide
as it is.

A `Joinable` keeps the `Bvh` of what prints and of its outside, so a cut asked one joint after
another sounds the same ones.

## Building

Each half is read into a `Solid` once. It is joined with its pillars (intersected with the
model's outside), then with its pins or tongue, and its sockets or groove are taken out.
Each set goes in as one mesh of many shells. Fixings stand `gap` apart, so no two shells
of a set cross. A half with nothing to do is handed back untouched.

`Joinable::planned` hands back that work unbuilt, its pillars already cut to the outside, and
`work_planned` does it later to the pieces a half was cut into (`worked.rs`): a model cut into
parts is joined on the seams the Joints step read (`segmentation.md`, "Cutting").
