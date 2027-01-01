# Plates: several models, a plate file, a project

Part of [the command line](../cli.md).

Several models go on one plate. Each model opened from a file lands as the window opens it:
over the middle of the usable plate, then on the free room nearest, one after another (ADR
0489). So a plate point a flag takes, `--cut`, `--drain-at` or `--mark`, is where the model
landed, which the report gives; `--move` and a plate file's `position` place it after. A model
longer than the plate of the printer named is turned about Z the least that fits it, with a
warning and `turned_to_fit_deg` in the report; one a flag scales, rotates or orients is not,
and with no printer named nothing is. `--arrange` spreads them over the usable plate last, the
standard printer's where none is named, once each stands on its supports, biggest first with
their supports' footprint, into as small a pile as it finds, a quarter turn about the vertical
where that packs tighter, other orders and turns tried before one is left out, and turns one
longer than the plate by the least that fits it (ADR 0418, 0458, 0488, 0526);
one that finds no room is warned of and stands past the plate's right edge,
clear of the rest. `--rotate` and `--scale` turn and size a model about its centre of mass and
stand it on the plate, as the window's Position panel does; `--mirror x|y|z` mirrors it where
its middle stays, `--move X,Y,Z` moves it by that much once placed. As the window's Duplicate,
mirrored copy and Array make them, `--copies N` prints N more of it, 400 at most, each beside
it and then on the free room nearest; `--mirror-copy x|y|z` lays a mirrored copy so; `--array
3x2` lays a grid of 3 columns and 2 rows, 20 of either at most, the model in the first cell
(ADR 0459, 0489). `--center` and a `--drain-at` point aim at one model, so they are refused for
several; `--drain-at auto` drains each model on its own:

```sh
encrust slice a.stl b.stl c.stl \
  --printer elegoo-mars-4-ultra --resin my-grey --arrange --supports light -o plate.goo
```

Several projects (`.encrust`), each the plate it was left on, said aloud where its other plates
hold models, are laid on one plate, the first's printer, resin and settings kept where no flag
names others, and `--arrange` spreads them over the plate of `--printer` or else the first's
printer; `--project-out` writes the plate they make, on the printer and resin named by id as for
one project below, a file's not kept (ADR 0459):

```sh
encrust slice bust.encrust base.encrust --printer elegoo-mars-4-ultra --resin my-grey \
  --arrange -o both.goo
```

A flag that shapes models (`--scale`, `--repair`, `--hollow`, `--supports`, `--only`, Check's
answers and the like) is refused for several projects: write them to one with `--project-out`
first, then give it on that project. `render` and `export` keep `--only`, which picks the objects
of the plate laid together to draw or write.

A plate file says the same per model. Paths are relative to it, every key is optional but
`path`, and a key it does not know is an error:

```toml
printer = "elegoo-mars-4-ultra"
resin = "my-grey"
layer_height_mm = 0.05
arrange = false                 # true spreads every model; it cannot be mixed with position

[[model]]
path = "a.stl"
rotate = [0, 0, 45]             # degrees around X, Y, Z
scale = 1.2                     # or [x, y, z]
position = [60, 40]             # where the middle of the footprint goes, plate mm
supports = "medium"             # any support profile `profiles list` names

[[model]]
path = "b.stl"
hollow = { wall_mm = 2.0, mode = "internal" }   # or "external" for a mould; open_floor = true opens a shell
# keep_solid_under_mm = 6 in `hollow` keeps the wall solid where the model is thinner, as --keep-solid-under
```

A project saved by the window slices its models as they were saved: the file holds its shells
and its support trees, and nothing is built again (ADR 0191). A flag that shapes a model —
`--hollow`, `--supports`, `--rotate`, `--cut`, `--mirror`, `--arrange` and the rest — is made
as the same edit of every object of the plate, or of those `--only` names, and `--project-out`
writes the plate they leave (ADR 0458), but never over a project a newer Encrust saved (ADR
0496); `--prepare`, `--recipe` and `--combine` are refused; `--remove-islands` takes the
islands out whatever was saved. `--printer` and `--resin` replace the project's own. It keeps
no print settings (ADR 0380): they are the printer's and resin's, under the print settings
typed (`--exposure` and the rest), `--layer-height`, `--adaptive`, `--samples-per-layer`,
`--exposure-at`, the mask flags and `--slice-window` as for a model. The project names its
printer and resin by id only (ADR 0261): one that is not among your profiles has to be named by
a flag, `--profile` and `--material` included.

A project of several plates slices the plate it was saved on and says so; `--plate N`
picks another, counted from one as the plate bar shows them, for `slice` and `estimate`.
Each plate prints on its own printer and resin, which `inspect plate.encrust` lists
(ADR 0498); `--printer` and `--resin` replace them for the run, and with `--project-out`
put that plate on them. A `--printer` alone keeps the plate's resin where it is set up on that
printer, else takes the first of yours that is, as the window does; `--machine-on-every-plate` puts every plate on that plate's printer
and resin, as the window's *Use its printer and resin on every plate*. A model whose supports
were made while its plate printed another resin than it does now is reported with
`supports.made_for_resin`, until its supports are made again (ADR 0500). `slice --all-plates` writes every plate holding a model into a file
of its own named after it, `plate-small-parts.goo` beside `plate.goo`, each on its own
printer; a plate on another printer than the one the project was saved on is written into
that printer's container, `plate-small-parts.ctb`, as the window's Slice all plates does. Its
`--json` is one document with a report per plate under `plates`. `--send` then sends each
plate to the printer on the network its project names for it, else to a machine its printer
profile lists that no other plate of the run takes, and `--start` starts it; `--send-to
ADDRESS` names one listed machine where the run sends a single plate, and is refused for
several; with `--plate N --project-out` it records the address on that plate (ADR 0499).
A plate not bound to a machine goes past one that is silent or printing to the next free one;
a plate on a printer that takes no files over the network is written and not sent, and
`--skip-plate N`, repeated as needed, leaves plate N out of the run, as a plate switched off
in the window's Send plates.
`estimate --all-plates` checks the same plates, each on its own printer and resin, one
report a plate under `plates` with its `printer` and `resin`.
Several projects given to `--all-plates` are laid a plate to each printer and resin their
saved plates name, each the plate it was left on as above, the projects on one machine sharing
its plate, spread over it with
`--arrange`; a `--printer` for the run is refused. As in the window, nothing is cut unless every
plate's printer answers and is not printing. An upload that fails then does not stop the others: each report carries `sent`
(`printer`, `file`, `started`, or `error`), and the run names the plates left and exits 1:

```sh
encrust slice plate.toml -o plate.goo
encrust slice plate.encrust --resin my-grey -o plate.goo
encrust slice plate.encrust --plate 2 -o small.goo
encrust slice plate.encrust --all-plates -o plate.goo
encrust slice plate.encrust --all-plates --send --start -o plate.goo
encrust slice arm.encrust leg.encrust base.encrust --all-plates --arrange -o parts.goo
encrust estimate arm.encrust leg.encrust base.encrust --all-plates --arrange --json
encrust estimate plate.encrust --plate 2 --printer elegoo-mars-3-pro --resin my-grey \
  --project-out plate.encrust
encrust estimate plate.encrust --plate 2 --machine-on-every-plate --project-out plate.encrust
```

A flag wins over the plate file or project, which wins over the profiles' own numbers.

A project's support groups stay as saved; `--update-profiles` brings each up to the support
profile it was built to as your catalogue saves it now, the numbers changed on its plate kept,
as the window's **Update to the saved profile** does (ADR 0468). `--supports` and
`--support-profile` stand the objects they shape anew on the profile named, in place of the
supports saved, as on a model; an object
left out keeps the supports it had. A repair or a mend keeps the supports whose surface is still
there and says in a warning, and as `supports_removed` on the model, how many it removed, and as
`supports_regrown` how many shaped by hand it grew again (ADR 0529); supports stood anew after it
leave nothing to say. An edit that leaves a model bare — a cut, a label — is said in a warning and
as `supports_dropped` on it:

```sh
encrust slice plate.encrust --update-profiles -o plate.goo
```

Every object of a plate has an id, kept across saves (ADR 0456): `inspect plate.encrust` lists
each plate with its printer and resin, then the objects — id, name, plate, where it stands, whether it is hollow, its support trees and the model a
plug is for — and every model a report names carries its `id`, a piece of a cut or a copy
named `input #id`. `--only 2,3` shapes those objects alone, on models as on a project, every
object when left out, and a plate file refuses it; a point flag — `--drain-at X,Y,Z`, `--channel`, `--keep-solid`,
`--support-at`, `--shown-at`, `--merge-supports`, `--drain-support-at` — names one model, so
with several shaped it asks for `--only`. `--points-in-object` reads those points in the
model's own frame, as its mesh holds it, and carries each onto the plate where the model stands
when its edit runs, so a point stays on the model however a step before moves it (ADR 0465).
`render --only` draws those objects alone (ADR 0458):

```sh
encrust estimate bust.stl --cut z:60 --arrange --project-out bust.encrust
encrust inspect bust.encrust                          # ids 2 and 3, the halves
encrust estimate bust.encrust --only 3 --hollow 2 --drain-at auto --project-out bust.encrust
encrust slice bust.encrust --supports auto --arrange -o bust.goo
encrust render bust.encrust --only 2 --view iso -o lower.png
```

A project's plate is edited as the window's tools edit it by `--edits FILE`, a JSON list of
edits carried out in order before the run, each naming its object by the id the project
keeps (`docs/design/document.md`, ADR 0456); `--project-out FILE` writes the plate they leave
as a project. An edit that cannot be carried out stops the run and writes nothing. Models are
staged as one such plate, an object each, and every shaping flag is an edit of it in the
window's order (`docs/design/cli-on-document.md`, ADR 0458): `--edits` follows the flags' own
and `--project-out` writes the plate both leave, so a flag and the same edit by `--edits` write
one project. A recipe prepares a plate of its own, so `--edits` with `--recipe` or `--prepare`
is refused, and `--project-out` writes the plate it prepared; a plate file takes neither yet. Besides `cut`, `move` (`by_mm`), `lift` (`lift_mm`, kept for an orient onto supports),
`rotate` (`degrees`) and `scale` (`factors`), each `[x, y, z]`, place an object; `delete`
takes it and its plugs off, `duplicate` (`offset_mm`, `[x, y, z]`) puts a copy beside it and
`mirror` (`axis`, `x`, `y` or `z`) flips it in place; `split` (`smallest_mm3`, optional)
replaces it by the bodies it is made of, and `part-off` (`at_mm`, `[x, y, z]`) cuts the part at
that plate point off the rest; `combine` (`objects`, `op` of `union`, `difference` or
`intersection`, and `toward`, optional `[x, y, z]`) replaces the objects by the one they make,
the first being what a difference keeps; `label` (`object`, `text`, `at_mm`, `[x, y, z]`, and
optional `height_mm`, `depth_mm`, `raised` (on), `follow_surface`, `angle_deg` and `font`, a
file) writes text on the object's surface nearest that point, in IBM Plex Sans unless a font
is named; `repair` (`method`: `"wrap"`, `"deep"` or `{"mend": "repair"}`, also `close-holes`,
`close-small-holes` and `turn`) repairs the object's mesh as the window's Repair tool does, and `mend`
(`flip_faces`, `drop_faces` from 0, `drop_shells` from 1, `bridge`, pairs of open edges as
`[[a, b], [c, d]]`, all optional) does what `--flip-faces`, `--drop-faces`, `--drop-shells` and
`--bridge` do, what is left of the object numbered anew for the edits after, and the object left
where it stands unless it loses its every support, when it comes down by its raft; both drop the
object's cavity and the supports that lose their surface, and keep its plugs; `relief` (`object`,
`depth_mm`, `image`, a picture file, and optional `tile_mm` (12), `angle_deg`, `invert`, `symmetric`,
`smoothing_px`, `hold_bottom_deg`, `hold_top_deg` and `precision` (0.5)) presses the picture tiled
into the object as `--relief-image` does, only into its painted faces where any are, and drops
its supports and cavity, and keeps its plugs; `hollow` (`object`, and `settings` as the Hollow
panel keeps them: `thickness_mm`, `mode` of `internal` or `external`, `precision`, `infill_on`,
`infill`, and optional `open_floor`, `solid_under_mm`) hollows the object by them, which it keeps as
its own, and keeps its supports; `drain` (`object`, and optional `at_mm`, a list of `[x, y, z]`,
`size`, `kind`, `at-depth` where unset, `auto` and `vent`, on unless set false) drills a hole into the surface nearest each point as `--drain-at`
does, a point nearest an edge or corner being refused, and leaves the shell to be cut when it is
baked; `auto` then adds the holes the engine proves drain every pocket of the cavity, as
`--drain-at auto`, with a vent on each pocket where `vent`, and an object with no cavity is
refused; `channel` (`object`, `points_mm`, a list of `[x, y, z]`, and optional `diameter_mm`, 2 mm)
digs a channel along the points as `--channel` does; `plugs` (`object`, optional `gap_mm`, 0.15 mm; the gap is final, in plate mm: `--drain-plugs` takes the resin's drift off the typed gap, an edit does not) lays a plug for each of the
object's holes in a row beside it, as `--drain-plugs`, in place of those laid before;
`orient` (`object`, and optional `goal`, `max_tilt_deg`, `clean_surface`, `pick` from 0, `plate_mm` and `low_mm`, the usable
area it stays on as `arrange` takes it, and `printer` and `resin`, catalogue ids) runs `--orient`'s search, its best few printed on that
printer, the standard `elegoo-saturn-4-ultra` where none is named, and stands the object the `pick`th way
over the middle it stood over. An id is looked up in the shipped catalogue alone, so a printer or resin
of your own folder is refused (`NoPrinter`, `NoResin`); the window's link takes the window's own;
`supports` (`object`, and optional `profile`, a shipped support preset, `at_mm`, a list of
`[x, y, z]`, `only_at`, `cavity`, `shown_at`, `clean_surface` and `anew`) stands supports under the object by the preset,
the plate's active group's where unset, and a contact at the surface nearest each point; with
`only_at` those contacts alone. `auto` sizes each support by what it holds, as `--supports auto`;
`cavity` holds up a hollow object's cavity too, as `--support-cavity`; `shown_at`, a list of
`{"at_mm": [x, y, z], "radius_mm": r}`, marks the side meant to be seen, as `--shown-at`; the side painted shown in the file is read only
with `clean_surface` or strokes, as the window's Clean surface reads it; `anew` takes every support
of the object away first, so none stands from an earlier pose;
`arrange` (`plate_mm`, `[x, y]`, `clearance_mm` and optional `low_mm`, `[x, y]`, 0, and
`stand_in`, false: a plate no printer stands behind, so nothing is past it) spreads every
visible object of the active plate over the usable area that size from that corner (the plate less
its inset), each with its supports, turning one no slide fits, as the window's
Arrange does; objects with no room are set aside past the plate's right edge and named in the
report. The other placing edits take the area as `arrange` does and run
the call the window runs (ADR 0489): `make-room` (`objects`, optional `unplaced`) stands each of
`objects` on the free room nearest it, the rest staying, `unplaced` not on the plate yet so
neither moving nor in the way; `clear-the-way` moves only what stands past the area or meets
another, else spreads the plate; `onto-the-plate` brings what each plate stands past the area
back onto it; `copy` (`object`, optional `mirror`, `x`, `y` or `z`) lays a copy beside it, then
on free room; `array` (`object`, `columns`, `rows`) lays a grid, the model in the first cell.

```sh
echo '[{"edit": "cut", "object": 1, "axis": "z", "at_mm": 15, "lay_flat": true}]' > cut.json
encrust estimate plate.encrust --edits cut.json --project-out cut.encrust --json
```
