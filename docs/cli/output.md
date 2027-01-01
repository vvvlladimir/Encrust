# Output, exit codes and Ctrl-C

Part of [the command line](../cli.md).

The global flags go before or after the subcommand. `--json` prints exactly one JSON
document to stdout, with `"schema": 1` beside the report's own fields; a failure prints
`{"schema": 1, "error": {"message", "chain", "cancelled"}}` there instead, and the text
still goes to stderr. Logs always go to stderr; `-q` keeps only errors, `-v` and `-vv` add
debug and trace, and `RUST_LOG` wins over all three. `slice` of one model, `inspect` and every
model of a batch share one report shape; `slice` of a plate prints one entry per model under
`models` beside the stack they make, and `estimate` adds `print` — layers, height, time,
resin, weight, cost and the risks — when there is a printer to draw the masks for.

Every finding the report counts it also locates, in plate millimetres from the plate's front
left corner as the model prints, after placement and any `--lift` — the frame
`--drain-at` and `--channel` take — so a script can feed a point straight back (ADR 0400).
`cured.risks`, wherever `cured` appears, lists each risk in print order: `kind` (`island`, `floating`, `lever`, `peel`, `suction-cup` or `thin`), `layer` counted from one,
`at_mm` `[x, y, z]` with z the bottom of that layer, and the kind's own readings — `area_mm2`;
`stress_mpa`, `lever_mm` and `neck_mm2`; `force_n`; `area_mm2` and `volume_mm3`; `width_mm`.
`slicing.fit_drift_mm` is how much wider, mm a side, a hole-and-part fit prints with the run's
resin (0 while its tolerance is on), the drift `--drain-plugs` takes off the typed gap; `encrust-mcp`
reads it to write a plug edit's final gap. `slicing.trapped` lists each pocket `trapped_pockets` counts: `at_mm`, a point inside its
lowest layer where a hole would go, `volume_mm3` and `bounds_mm` `{min, max}`. `slicing.cautions`,
present only when there are any, says what in the settings no good print comes out of: a printer's
limit passed, no light, no lift, a retract unlike its lift, or an exposure the file's format
rounds; under `--standard-machine` also a printer or resin the plate names that is not among yours, or a missing resin.
`supports.contacts_at_mm` lists where each contact touches the model: the points
`--merge-supports` names supports by. `supports.no_room_at_mm` lists where each contact
`no_room_for` counts touches the model, and
`supports.no_room_why` why, in the same order: `head-blocked` (its head would run into the
model), `faces-up` (it sits on a face looking up) or `no-ground` (nothing in reach to stand on).
`supports.under_clearance` counts the supports standing nearer the model beside them than their
profile's `clearance_mm`, and `supports.under_clearance_at_mm` lists where each touches the model.
`cured.clipped_layers`, present only when some did, counts the layers that ran past the panel
and were cut off their masks. `estimate`'s `stages_s` gives the seconds each stage took,
summed by stage — `import:read`, `edit:hollow`, `edit:kept` for edits answered from what a
server kept, `project:write`, `check:measure` — and each model of a plate carries `frame`, its
`to_plate` and `from_plate` matrices, sixteen numbers in column order, which carry a point
between its own frame and the plate's (`--points-in-object`).
No list is cut short: each is as long as its count. A model given `--drain-at auto` carries
`auto_drains`: `pockets`, each trapped before its holes with `slicing.trapped`'s fields and
`drained`; `holes`, each with the index of the `pocket` it serves, `role` `drain` or `vent`,
`at_mm` the middle of its mouth, `axis` the unit direction it is drilled in, `diameter_mm`
and `depth_mm`; and `scans`, the times the model was cut to choose them:

```json
"auto_drains": {
  "pockets": [{"at_mm": [8.0, 8.0, 2.25], "volume_mm3": 1724.1,
               "bounds_mm": {"min": [2.0, 2.0, 2.0], "max": [14.0, 14.0, 14.0]}, "drained": true}],
  "holes": [{"pocket": 0, "role": "drain", "at_mm": [16.0, 8.0, 3.75], "axis": [-1.0, 0.0, 0.0],
             "diameter_mm": 3.0, "depth_mm": 5.0},
            {"pocket": 0, "role": "vent", "at_mm": [8.0, 8.0, 16.0], "axis": [0.0, 0.0, -1.0],
             "diameter_mm": 3.0, "depth_mm": 5.0}],
  "scans": 4
}
```

Resin is counted from the masks and nowhere else — `cured volume` in the text, `cured` in
the JSON — so a run without a printer reports layers and no resin at all (ADR 0206). The
`volume` an `inspect` of a model with several shells prints is their sum, and says so where
they can overlap.

| Code | Meaning |
|---|---|
| 0 | Done |
| 1 | The run failed |
| 2 | The arguments were wrong |
| 3 | `--strict`, and a model has defects, does not fit or was cut for a joint that fits nowhere; nothing is written |
| 4 | A batch in which at least one model failed |
| 130 | Stopped by Ctrl-C or SIGTERM |
| 141 | What read the output went away, as `\| head` does; the run ends there |

A file is written beside the one it is for, as `encrust-*.part`, and takes its name only once
whole: a run that fails, is stopped, or ends in code 3 under `--strict` leaves what stood
there as it was. So is
every other file a run writes, a model, a picture, a recipe or a profile put out by `-o`; a hard link of the old
file keeps what it held. What `--project-out`,
`--recipe-out` and `--parts-loops-out` write takes its place last, once the whole run has ended
well, or in a `batch` once its model has; a plate `--send` could not deliver keeps none of them
back, as the plates cut stand. None of them shares a file with another output, however the two
are typed. A PNG directory is replaced the same way, and only its `layer_NNNN.png` files are;
anything else in it stays.

No output takes the place of a file its run reads: a model, a plate file, a sliced file but for a
`convert` into itself, a profile, a relief picture or the `--edits`. Nor does one take the place
of an `.encrust`, which only `--project-out` writes, and it writes nothing else. A link is judged
by the file it leads to as well. The report still names every defect
`--strict` found. A stack that would cure nothing, its model wholly off the plate, is refused
with code 1 rather than written, as is one of more than 100 000 layers.

A number typed after a flag may be negative — `--rotate -90,0,0`, `--relief -0.5`, `--drain-at
-5,0,0` — and `--rotate=-90,0,0` is the same thing. `nan` and `inf` are no numbers, nor is
anything past 100 000 either side of zero, in a flag, a plate file or `--edits`; a flag whose
setting the window has a field for takes what the field does, and one refused says from what to
what (ADR 0519). A point that names a place on the model — `--drain-at`, `--label-at`,
`--support-at`, `--keep-solid`, `--shown-at` — snaps to the surface nearest it, and is refused
outside the model's box and more than 25 mm from its surface, as is a `--channel` that misses
the model.

On a terminal `slice` draws a bar over the layers on stderr, and `batch` one over the
models; `--no-progress`, `--quiet` and `--json` turn it off. The first Ctrl-C stops the run
between layers, inside the cavity a `--hollow` run is building, once a project is read, inside
an edit of `--edits` and the writing of `--project-out` or of an `export`, in the
search for models that meet, between the models of a
batch and between the pictures of a `render`, and removes what it was writing; a second
one exits at once. SIGTERM, as `kill`, `timeout` or a service manager sends it, does what the
first Ctrl-C does however often it comes, and ends `printer send` at once (ADR 0524). `inspect`, `info`
and `profiles` write at most one small file, so one Ctrl-C ends them.
