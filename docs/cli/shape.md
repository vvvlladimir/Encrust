# Hollowing, modelling, drains and relief

Part of [the command line](../cli.md).

Hollowing, with an infill lattice in the cavity. `--hollow-mode internal` grows the wall
inward, which is the default; `external` grows it outward and makes a mould of the model.
`--hollow-open-floor` opens a shell through the floor it stands on, so it drains with no
hole; a mould has no floor to open and refuses it. Otherwise nothing opens the cavity by
itself — `--drain-at` below is what lets the resin out:

```sh
encrust slice model.stl \
  --printer elegoo-mars-4-ultra --resin my-grey --hollow 2 \
  --infill hive --infill-cell 6 --infill-density 0.3 --precision 0.5 -o model.goo
```

Every pattern takes `--infill-cell` (a hexagon's diameter, a square's side, a cube's edge)
and `--infill-density`, 0 to 1; the walls or struts and the crossing holes follow from them
(ADR 0320). Every number left out is the window's default, and one given without
`--infill` is refused. A wall that leaves the model no cavity is warned of and reported as a
defect, the model left solid.

`--keep-solid X,Y,Z` keeps the wall solid at the surface nearest the point, as a click in
the window's Hollow tool does: the ball fills the model there, or reaches
`--keep-solid-size` millimetres past the wall into the cavity. More points, `x,y,z:x,y,z`,
run a rod on from each to the next, as shift-clicks do; repeat the flag for more (ADR 0396):

```sh
encrust slice figure.stl --printer elegoo-mars-4-ultra --resin my-grey --hollow 2 \
  --keep-solid 40,20,15:40,20,45 --keep-solid 60,30,70 --keep-solid-size 3 -o figure.goo
```

`--keep-solid-under MM` keeps the wall solid wherever the model is thinner than `MM`, in
any `--hollow-mode`, as the Hollow tool's Keep thin parts solid does (ADR 0404): a figure's
fingers and a sword's blade stay solid while its body is hollowed.

```sh
encrust slice figure.stl --printer elegoo-mars-4-ultra --resin my-grey --hollow 2 --keep-solid-under 6 \
  -o figure.goo
```

Modelling, as the window's Relief and Cut tools do it, before the models are hollowed and
supported (ADR 0312). `--combine union|difference|intersection` makes every model given one,
a difference keeping the first, joined where their files put them and, with `--center`, the
one they make centred; `--label TEXT --label-at X,Y,Z` writes on the surface nearest
that plate point, 500 characters at most, with `--label-height`, `--label-depth`, `--label-sunk`, `--label-follow`,
`--label-angle` and `--label-font`; `--cut x|y|z:MM` cuts at a plate coordinate, `--cut
DX,DY,DZ:MM` square to that direction MM from the plate's origin along it, and `--cut-plane
"X,Y,Z X,Y,Z X,Y,Z"` through three plate points, refused on one line (ADR 0493); `--keep
both|lower|upper` picks the halves and `--joint dowels|pins|frustum|magnets|rod|key|dovetail|ball` joins them at the
window's default sizes; `--split` breaks a model into its bodies, scraps under
`--split-smallest` joined or dropped, and `--part-off X,Y,Z` cuts off the part that point is
on. `--joint-count N`, `--joint-clearance MM`, `--peg-size D:L` (sized from the face unless
given), `--magnet-size D:T` (or `--magnet 5x2`), `--key-size W:H` and `--unkeyed` set the joint as
the Cut tool's fields do (ADR 0459), as do those below. Each half is laid on its cut face as the window's Lay flat does, but a
half something stands on, and dowels stand beside it (ADR 0456); what of a joint does
not fit or is built smaller is printed with the sizes that would fit, and is `joint` in the
report of each piece, a defect where none of it went in; a cut needs
`--arrange`, unless `--cut-upright` leaves the halves standing as they were cut. Each piece is
hollowed, drilled and supported on its own, as the window's tools would each half (ADR 0458);
a recipe still takes a model as one, so `--prepare` and `--recipe` refuse a cut model.

```sh
encrust slice base.stl lid.stl --printer elegoo-mars-4-ultra --resin my-grey \
  --combine union --label "No 7" --label-at 20,10,30 --label-sunk -o part.goo
encrust slice bust.stl --printer elegoo-mars-4-ultra --resin my-grey \
  --cut z:60 --joint dowels --arrange -o bust.goo
encrust slice arm.stl --printer elegoo-mars-4-ultra --resin my-grey \
  --cut-plane "10,0,40 30,0,52 10,20,40" --joint dovetail --arrange -o arm.goo
```

More of the joint (ADR 0476): `--joint-profile round|d|hex|square|triangle` gives pins, dowels and
cones their outline, `--joint-rotation DEG` turns it, or a dovetail from the long way of the face,
and `--joint-angle DEG` is a cone's taper, a dovetail's flank or a ball's tilt. `--joint-flip`
stands on the upper half what stands on the lower,
`--joint-rod MM` and `--rod-depth MM` set a metal rod, whose length to cut is printed,
`--dovetail-size W:D` a dovetail, `--ball-size MM` and `--ball-grip PCT` a ball joint.
`--joint-at "X,Y,Z X,Y,Z …"` puts each fixing at a plate point, set down on the cut; one that does
not fit is named with why and left out. It is for one cut, so not with `--parts`. A resin whose
tolerance compensation is off has its offsets taken off the clearance. A cut whose joint fits
nowhere, by a flag or by `--edits`, is `left_unjoined` on each half and unclean. The report's `joint` has
`spots`, where each fixing stands and its `size_mm`, diameter and length as built, and `rods_mm`.

```sh
encrust slice arm.stl --printer elegoo-mars-4-ultra --resin my-grey \
  --cut z:30 --joint rod --joint-rod 1.5 --arrange -o arm.goo
encrust slice bust.stl --printer elegoo-mars-4-ultra --resin my-grey \
  --cut z:60 --joint frustum --joint-profile hex --joint-flip \
  --joint-at "40,30,60 52,30,60" --arrange -o bust.goo
```

In place of `--cut`, a model is cut along a line of plate points, each `X,Y,Z`, apart by
spaces (ADR 0470). `--cut-loop` walks a closed loop over the surface and cuts off the side
less of the model's surface is on, along the loop itself, capped over a field (ADR 0470).
`--cut-knife` cuts along an open line through the whole model, seen along `--cut-toward
DX,DY,DZ`; the part is on the line's right as seen. `--cut-through` presses a closed loop
along `--cut-toward` through the model. `--cut-toward` alone, or with `--cut-loop`, is refused. `--keep upper` keeps the part, `lower` the rest; each
side is laid on its seam unless `--cut-upright`, and needs `--arrange` as a cut does. `--joint`
and its flags join the two sides, every fixing standing the way the part comes off; a dovetail,
or a seam that does not come apart one way, stops the run with the reason (ADR 0475).

`--parts low|middle|high` paints the model into the parts it is
made of and cuts each off along a loop round its join, the parts with one neighbour first
(ADR 0473, `docs/design/segmentation.md`). `--joint` and its flags join every seam; the parts
stand where they were cut, so `--arrange` spreads them. A model that comes to one part stops
the run; a loop that cuts nothing is named by its number from 1 and its parts left joined.
With `--json` each part's `parts_cut` holds the pieces, the fixings placed, the seams left plain
or short and the `failed_loops`. Its `joints` list gives each joint's `loop_number` from 1, the
fixings that fit, their sizes and rod lengths, and the reasons for any refusals. A refusal
that names another cut gives its number from 1. The first part's `loops` gives each loop cut
along, its `loop_number` and `points_mm`, the first ring of a loop given. `encrust render` with `--parts` or `--parts-loops` draws each
part in a colour of its own. `--parts-loops loops.json` cuts along
loops given instead, as the window's Parts mode does after painting by hand: a JSON list, in
a file or on the line, in the order to cut, of loops, each a list of rings cut along its first,
a ring a list of `[x, y, z]` points in plate millimetres. A loop may instead be `{"rings": [...],
"joints": {...}}`, joined by a joint of its own as the window's selected cut is: `joints` as in
`--edits` (`kind`, its sizes, `at` for fixings put by hand, plate mm), its fit the resin's; `--joint-at` is refused, as each seam is its own.
Given several models, every one is cut along the same loops. `--parts-loops-out FILE` writes the
loops `--parts` cuts along in that form, to edit and give back, of one model only (ADR 0474).

```sh
encrust slice figure.stl --printer elegoo-mars-4-ultra --resin my-grey \
  --parts middle --joint pins --arrange -o figure.goo
encrust slice figure.stl --printer elegoo-mars-4-ultra --resin my-grey \
  --cut-loop "31,40,62 36,44,62 31,48,63 26,44,62" --arrange -o figure.goo
encrust slice plate.stl --printer elegoo-mars-4-ultra --resin my-grey \
  --cut-knife "0,20,10 60,35,10" --cut-toward 0,0,-1 --arrange -o plate.goo
```

A hole into the surface nearest a point, cut with or without a cavity behind it, and the
check that says whether any resin is still stuck. `--check-drainage` asks for it alone. The
point is in plate millimetres from the plate's front left corner, where the model stands once
placed (`--center`, `--rotate`, `--orient`, `--lift`), as the window's Drain tool takes a click:
supports grow under the model where it stands and lift nothing first, so a model on the plate
gets none under its floor (ADR 0458). It is the frame the report gives `slicing.trapped` in, so a
pocket's `at_mm` can be fed straight back. `encrust inspect model.stl --center --printer …`
prints the bounds to pick it out of:

```sh
encrust slice model.stl \
  --printer elegoo-mars-4-ultra --resin my-grey --hollow 2 --drain 4 --drain-at 30,30,60 -o model.goo
```

`--drain-at auto` drills, after hollowing and before supports, the holes the engine proves
empty every pocket still trapped: for each, a drain as low as it goes, on a face looking down
where it can, and a vent as high, both `--drain` across, each kept only once a scan of the
model with it drilled finds its pocket gone (ADR 0396). A hole stops half a millimetre short of
the cavity's far side, and a cavity too thin to stop in is not drilled across. A model resting on
the plate or its raft — on no supports, set on the plate by `--orient`, or by a profile with no
`z_lift_mm` — gets no mouth within a millimetre of it. `--no-drain-vent` leaves the vents out; `auto` goes beside
points, which are drilled first. A pocket no hole drains stays in `slicing.trapped`, and the
run is unclean:

```sh
encrust slice model.stl --printer elegoo-mars-4-ultra --resin my-grey \
  --hollow 2 --drain-at auto --supports auto --strict -o model.goo
```

A point off an edge or a corner of the model, rather than over a face, is refused: the hole
would be centred on the edge, half off the model, and reach no cavity. `--drain-depth` is how
far past the surface a hole reaches and `--drain-taper` its far end's share of its mouth, 1 a
cylinder. A hole is round unless `--drain-sides 3..12` cuts it as a polygon, its corners on the
diameter, turned `--drain-turn` degrees from the level; a `--channel` takes the same
outline, `--channel-size` millimetres across. A hole at a point stops at that depth, opening
a cavity only if it reaches past the wall (ADR 0414), while `--drain-at auto` always goes
through; `--drain-walled` drills it before hollowing instead, a recess at its depth with the wall
kept around it, which drains nothing (ADR 0346). `--drain-support-at X,Y,Z` drills into the
raft nearest the point once it stands, sized as `--drain`, with no plug (ADR 0347); no hole
cuts a support tree, only the model and the raft (ADR 0441).
`--drain-plugs` prints a plug for each hole, standing at the nearest free spot of the usable
plate as the window's plugs stand: what the hole took out of the wall, `--plug-gap` millimetres narrower a
side (0.15 by default, never less than 0), its outer face flush with the surface (ADR 0313).
A resin whose tolerance compensation is off takes its hole and outer offsets off that gap,
so the fit prints as asked. A plug that finds no free spot stands past the plate's right edge, and the run says so.

```sh
encrust slice figure.stl --printer elegoo-mars-4-ultra --resin my-grey --hollow 2 \
  --drain 5 --drain-sides 6 --drain-at 30,30,0 --drain-plugs -o figure.goo
```

The model's own texture pressed in as relief, as deep as the plate millimetres given.
Negative sinks it in. Needs a model carrying UVs and an image beside it — or
`--relief-image`, a picture tiled over any model from three sides, `--relief-tile`
millimetres wide (12 by default) and turned `--relief-angle` degrees (ADR 0225). It presses
the whole model; a press into painted faces only is painted in the window (ADR 0318):

```sh
encrust slice textured.obj \
  --printer elegoo-mars-4-ultra --resin my-grey --relief 0.4 --precision 0.6 -o model.goo

encrust slice part.stl \
  --printer elegoo-mars-4-ultra --resin my-grey --relief 0.4 --relief-image knurl.png --relief-tile 6 \
  --relief-angle 45 -o part.goo
```

`--relief-invert` reads black as high, `--relief-symmetric` reads mid grey as the surface
and moves it half of `--relief` either way, and `--relief-smooth` blurs the texture by that
many of its pixels first. `--relief-hold-bottom` and `--relief-hold-top` leave the faces
within that many degrees of facing the plate, or straight up, as they are (ADR 0308):

```sh
encrust slice part.stl \
  --printer elegoo-mars-4-ultra --resin my-grey --relief 0.4 --relief-image stone.png --relief-symmetric \
  --relief-smooth 1.5 --relief-hold-bottom 5 -o part.goo
```

A relief or a label on a model that is already hollow, in a project or a job edited through
`serve`, keeps its cavity exactly as it was cut, together with its blockers and holes, however
deep the detail goes. A cut through the wall opens into the cavity. A mould, an open floor or a
model resized since it was hollowed is hollowed again. The run says which (ADR 0486).
`--combine` keeps the cavities of hollow models in the same way: every model's in a union or an
intersection, and the first's in a difference (ADR 0487).
