# Estimate, info, convert and diagnose

Part of [the command line](../cli.md).

## Estimate, info and convert

`estimate` takes what `slice` takes and writes nothing. It prints what the stack is and,
with a printer, what the print takes: time, resin by volume and weight, price where the
resin has one, and the layers likely to fail. `--strict` fails it on the same defects.
`--standard-machine` checks on the standard printer with the stock resin numbers where the
user has named neither, as a chat client's job does: a model is centred and arranged on that
plate, so a plate point keeps its place once the user names a machine of its size. A
project's plate keeps the printer and resin it names where they are among yours, and
`slicing.cautions` (`cautions` under `--stage-only`) says which are not. `slice`,
`batch` and `convert` refuse it, since nobody measured its exposure (ADR 0457).

```sh
encrust estimate bust.stl --standard-machine --center --cut x:109.44 --arrange
```
`--stage-only` lays the plate and writes `--project-out` but cuts and measures nothing: the
report is the models with `status`, `seconds` and `stages_s`, for a run whose plate the next
run takes on (ADR 0465).
`--quick-check` reads the panel in squares of two by two pixels, as the window's background
check does: quicker, but blind to an island near the smallest one named (ADR 0419). The
`fits` line answers for the model where it stands, not only for its size: one small enough
to print but hanging off the plate is named as off it, because the panel clips whatever
hangs over and the resin figure then counts material no machine would cure. A model in the
band a maker keeps clear along the plate's edges still fits, and the line names how far it
reaches in along X and Y (`inset_mm` in `inspect` and `batch` JSON; `models[].fit.usable_mm`, the usable plate's low
corner and size in mm, and `models[].fit.bounds_mm`, the model's low and high corners on the
plate, in the check report, which encrust-mcp reads); it slices whole (ADR 0371). Once
`--supports` has stood them, an *On the plate* block answers again for the model with its
supports and raft where it was put down, and each project model that does not fit so is
named with its `fits` line; `--strict` fails on
it, and a `batch` model's `fit` is that answer. Two models standing into each other, or the
supports of one reaching into another, are named once under *Plate* as `meeting a.stl and
b.stl`: they would slice as one piece. Touching counts, a gap does not, and supports meeting
supports never do; `--strict` fails on it, and each `batch` model lists the others in
`meets` (ADR 0392).

`--against NAME=FILE`, repeated, sets the run beside a report `estimate --json` kept before:
the report's `compared` gives, under each name, its `standing` — `beats`, `matches` or
`behind` — and the readings `worse` and `better`, by the rule `agent-lab` judges a client by;
a file that does not read or has no score is answered with its `error` (ADR 0460).

```sh
encrust --json estimate model.stl --printer elegoo-mars-4-ultra --resin my-grey --prepare > autopilot.json
encrust --json estimate model.stl --printer elegoo-mars-4-ultra --resin my-grey --hollow 2 --drain-at auto \
  --supports auto --against autopilot=autopilot.json
```

`--recipe-out FILE` writes the recipe the run takes each model through, as `recipes show`
prints one: each flag typed written into the steps it shapes, so a forced step has no `when`
and a typed setting replaces the step's own; with no `--recipe` or `--prepare`, the steps the
flags ask for alone. A flag no recipe step holds — a point, a turn, the modelling — is left
out. `save_recipe` keeps it as a recipe the window and `--recipe` run (ADR 0461):

```sh
encrust estimate model.stl --printer elegoo-mars-4-ultra --resin my-grey --prepare --hollow 2.5 \
  --recipe-out steps.toml
```

`slice` and `convert` warn of each resin setting past what the printer takes or its maker
advises, and write the file as asked (ADR 0368).

`info --layer N` reports one layer of a sliced file, counted from one as a printer's screen
counts: where it tops out, how thick it is, how long it burns and how much of the panel it
lights. `--png out.png` writes that layer's mask beside the report.

`info --thumbnail out.png` writes the picture the file carries for the printer's screen, the
largest of its previews, as a colour PNG; a file with none, a `.cws` for one, is an error.

`thumbnail` writes that picture without reading the layers, and a project's plate as well, its
longest side at most `--size` pixels (512). A Linux file manager runs it for its icons
(ADR 0532).

```sh
encrust thumbnail plate.encrust plate.png --size 256
```

Over the whole file, `info` names every run of layers exposed differently from the header —
a resin's transition ramp is one such run, an `--exposure-at` band another — and for a stack
that does not keep one height, its thinnest and thickest layer in place of the header's one
number.

`convert` writes a sliced file again in the container its output names, for the printer
given, which may be the file itself. The masks are copied, never resampled, so the printer's panel must be the size the
file was drawn for, in pixels and, where the file records it, in millimetres. Each
layer is mirrored along X, Y or both where the printer the file names, or the printers of its
panel, lay the plate out otherwise than the new one does; a file that does not tell is taken as
cut for the new printer, with a warning (ADR 0366, 0518). The layer heights and every exposure are the file's own, so
`--exposure` and the flags beside it are refused, and the resin gives the lifts, waits and price. A ramp above the bottom block is read back as the resin
transition it is and stated again as one, so a machine that reads the header alone still
takes the file; any other run of exposures becomes a band of height, which such a machine
refuses. The file's preview goes into the new one's records (ADR 0401). A stack of varying
layer heights is refused for now (ADR 0180).

`measure MODEL --from X,Y,Z --to X,Y,Z` reads a model as its file holds it and takes each
end to the nearest point of its surface. It prints both ends, the straight distance and its
run along X, Y and Z; `--along-surface` adds the shortest way between them over the
surface, the window's *Measure along the surface* (ADR 0400), and `--json` the walk itself
as `along_surface_points`, a point on every edge it crosses. Two ends on parts of the model
no edge joins fail with nothing printed.

```sh
encrust measure figure.stl --from 12,4,30 --to -6,10,2 --along-surface
```

## After a failed print

`diagnose REPORT --symptom S` reads what a print showed against the `--json` report of the
`estimate` or `slice` that made its file, and answers each symptom's likely causes, those
the report shows first with what it shows, each with the step it belongs to and the change
to try (`docs/design/print-failures.md`). A file that reports no print is refused.
`--symptom` is given once for each of
`off-plate`, `layer-split`, `hole`, `support-pulled`, `face-mark`, `resin-crack`:

```sh
encrust estimate bust.stl --printer elegoo-mars-4-ultra --resin my-grey --hollow 2 \
  --check-drainage --json > bust.json
encrust diagnose bust.json --symptom resin-crack --symptom off-plate
```
