# Recipes and the autopilot

Part of [the command line](../cli.md).

`--recipe ID|PATH` on `slice`, `estimate` and `batch` takes each model through a recipe step
by step (`docs/design/recipes.md`, ADR 0403): a built-in one by id, one of yours by file
stem, or a recipe file by its path. Each step
is decided on the model as the steps before left it and run by the call its flag makes:
`orient` as `--orient`, `repair` as `--repair`, `hollow` as `--hollow`, `drain` as
`--drain-at auto`, or a hole at each of `points`, fractions of the box the model stands in,
snapped onto the surface as `--drain-at` snaps one, and `supports` as `--supports`. `check`
cuts and measures the plate as the report does, `arrange` is `--arrange`, and `save` writes the
plate there and then into its `folder` under its `name` template, the home and the default
name without them, and with `send = true` sends it to the first printer the profile lists, as
`encrust printer send` does; a send with no printer to go to is refused before anything is
cut. A gate that holds ends the run with its message and exit code 1, writing nothing; a pause
says its message and goes on; `estimate` saves nothing. A file that does not read or check is
refused with what is wrong in it.

A flag typed for a model, or a plate file's key, wins over the setting it shapes in every step
of its kind: `--hollow`, `--hollow-mode`, `--hollow-open-floor`, `--infill` and
`--keep-solid-under`;
`--no-drain-vent`, `--drain-at auto` and `--drain-plugs`; `--supports`, `--support-profile`
and `--support-cavity`; `--orient-goal`, `--max-tilt`, `--clean-surface`, `--orient-pick` and
`--orient-keep-clear`; `--repair=METHOD`. `--orient`,
`--repair`, `--hollow` and `--supports` also run every step of their kind whatever its `when`;
under a recipe they run at its steps, not at import. A recipe with no supports step gets one from
`--supports`, before its first step that checks, spreads or writes the plate; the other flags, and
a plate file's `hollow` or `supports`, are refused where the recipe has no such step, by name.
`--support-at`, `--support-only-at`, `--shown-at` and `--merge-supports` name points on the model
as it stands when its first supports step runs. `--rotate` makes `turned` true. A `--drain-at` point,
`--channel` and `--drain-support-at` point at the model as imported, which a step may turn,
and are refused. A drain step's `plugs = true` lays a plug for each hole it drills, as
`--drain-plugs` does; left out, it lays none.

`-o` writes the plate as the recipe leaves it. Without it a recipe must save the plate itself,
and the report is of the last file it saved; with neither nothing would be written, and the run
is refused. `--json` gives each model `recipe`, what each step decided, on what, and with which
settings:

```json
"recipe": {"name": "Busts", "steps": [
  {"index": 0, "kind": "hollow", "decision": "run",
   "read": {"saves_ml": 42.0, "big_ml": 30.0}, "settings": {"wall_mm": 2.0}},
  {"index": 1, "kind": "drain", "decision": "run", "read": {"hollow": true},
   "settings": {"vent": true}, "holes": 2},
  {"index": 2, "kind": "check", "decision": "run", "read": {}, "settings": {}, "retries": 1},
  {"index": 3, "kind": "save", "decision": "run", "read": {}, "settings": {"folder": "~/prints"},
   "saved": "/home/me/prints/bust.goo"}]}
```

`decision` is `run`, `skip`, `stop`, `pause` or `disabled`; `note` says why a step that ran did
nothing, why it failed where `on_fail = "skip"` let the run go on, or what a gate or pause said.

```sh
encrust slice bust.stl --printer elegoo-mars-4-ultra --resin my-grey --center \
  --recipe busts.toml --json
encrust batch busts/ --printer elegoo-mars-4-ultra --resin my-grey --recipe busts.toml \
  --hollow 3 -o sliced/
```

Check's answers are flags too, run last on the plate as a `check` step whatever else runs
(ADR 0459): `--support-islands` stands a support under every island and checks again, up to
three times; `--drill-cups` vents every suction cup; `--hold-necks` holds every weak neck. On a
project they answer the plate as saved, and with `--only` the objects named alone, the others
still weighed for what hangs from them (ADR 0459):

```sh
encrust estimate statue.encrust --only 2 --support-islands --hold-necks --project-out statue-held.encrust
```

A recipe's `check` step takes `drill_cups` and `hold_levers`, which vent every suction cup by the
shortest way into its lowest point and hold every weak neck with as many supports as bring it
under its limit, once before its `retry`, and `arrange` takes
`only_in_the_way`, which moves only the models past the plate's usable area or meeting another:

```toml
[[step]]
do = "arrange"
set = { only_in_the_way = true }

[[step]]
do = "check"
set = { drill_cups = true, hold_levers = true }
```

The built-in recipes, by id: `prepare` below; `fix-issues`, what Check's Fix all runs: the models in the way moved clear, drain holes where resin stays trapped, then cups drilled, weak necks and islands supported; `miniatures` (repair if open, orient for the
least peel with a clean surface, tilted at most `max_tilt` degrees, 45 in its `[vars]`, never hollowed, Auto
supports, a check that supports islands again up to twice, and a gate on any left). Why
these two: ADR 0408. Your own are the files `<id>.toml` in the
`recipes/` folder beside your profiles (where `profiles` keeps them, `ENCRUST_PROFILE_DIR`
moves it); `--recipe <id>` takes the built-in of that id first, so a file of yours named
like one is reached by its path. `recipes list` prints each built-in recipe and then yours,
one that would not read with its error, and `recipes show <ID|PATH>` prints a recipe as the
TOML it reads back, comments aside, to copy and edit; `recipes save <PATH> [--name NAME]`
checks a recipe file as Prepare for print would run it and keeps it as one of yours under a
new id from its name, refusing one that would not run with why; `--json` for all three:

```sh
encrust recipes list
encrust recipes show miniatures > my-minis.toml
encrust recipes save my-minis.toml --name "My minis"
encrust slice figure.stl --printer elegoo-mars-4-ultra --resin my-grey --recipe miniatures
```

`--prepare` is `--recipe prepare`, the autopilot of ADR 0402 with nothing tuned, and writes
to `out` without `-o`. In order:

1. **Orient** as `--orient --orient-goal auto`, judged on the automatic supports, unless
   `--rotate` was given or a plate file turns the model; `--orient` runs it to its goal.
2. **Repair** as `--repair` does, only when import finds a defect: a hole, a face without area
   or one drawn twice. `--repair=METHOD` picks the method and always runs; `--no-validate`
   skips it.
3. **Hollow** at Hollow's default 2 mm wall, with no infill, only where `inspect`'s `solid`
   line names a saving: at least 10 ml and 40 % of the model (ADR 0393). `--hollow MM`, or a
   plate file's `hollow`, hollows it whatever the saving, at that wall.
4. **Drain** a hollowed model as `--drain-at auto`, a vent included.
5. **Stop** where resin stays trapped in the cavity after it, saying so.
6. **Support** with `--supports auto`, or the profile `--supports`, `--support-profile` or a
   plate file names, holding up the cavity of a hollowed model.
7. **Stop** where the model on its supports does not fit the build volume, saying so.

A flag that shapes a step the model did not get — `--no-drain-vent`, `--infill`,
`--hollow-open-floor` — changes nothing. `--prepare` does not imply `--strict`: the run is
judged as ever, and `--strict` decides what is kept. A project carries its own steps and
refuses it, and `--recipe`. The text report says what was decided under `Prepared`, and
`--json` as `prepared` beside each model's other fields, for `--recipe prepare` too:

```json
"prepared": {"repaired": false, "oriented": true,
             "hollowed": {"wall_mm": 2.0, "saves_mm3": 44800.0},
             "drained": true, "supports": "Auto"}
```

`repaired` says the model was repaired, `oriented` that a search turned it, `hollowed` the
wall, or `null` for a model printed solid, with `saves_mm3` the saving reckoned before
hollowing, `null` for a wall `--hollow` gave; `drained` that the proven search ran, and
`supports` the name of the profile the supports are built to.

```sh
encrust slice model.stl --printer elegoo-mars-4-ultra --resin my-grey --center \
  --prepare --json -o model.goo
encrust slice model.stl --printer elegoo-mars-4-ultra --resin my-grey --center \
  --prepare --hollow 3 --supports light -o model.goo
```
