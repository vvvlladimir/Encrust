# Orientation and supports

Part of [the command line](../cli.md).

Turn the model the way it prints best, at its `--scale` and before anything else, reported as the
`--rotate` that repeats the turn — `--orient-goal` searches for `fewest-supports` (the
default), `least-peel`, `shortest-print` or `auto`, which balances the three;
`--clean-surface` holds any of them to the fewest contacts where the model shows, read off
its shape, as painting what shows is done in the window (ADR 0410); and
`--max-tilt DEG` keeps the turn within that many degrees of the way the file stands (ADR 0222) — and build supports to a profile of the catalogue —
`light`, `medium`, `heavy` or one saved in the window, as `profiles list` names them — or to
your own TOML with `--support-profile`, where a sphere tip's `[tip] neck_diameter_mm` sets how
wide its cone leaves the ball (half the contact when left out, ADR 0525) and `edge_offset_mm`,
at the top of the file, keeps automatic tips that much further from the edges of a face, up to
half the contact spacing (0 when left out, ADR 0527); `--supports auto`
sizes each support by what it holds into the automatic profile's shapes, as the window's
**Auto** does (ADR 0325); either way a tip carrying too much is strengthened, and a layer that sways on the grown trees given a
support under it, as the window's Grow does (ADR 0422, 0469); and
`--support-cavity` holds up the cavity `--hollow`, or a plate file's `hollow`, leaves as well
as the outside, as the window's **Support the cavity** does (ADR 0332). `--support-at X,Y,Z`,
repeated, stands one more support under the surface nearest each point, in the same frame as
`--drain-at`, built as sturdy as a steadying one, as a click in the window's **Edit** mode
places it; `--support-only-at` stands those alone, in place of any a project had (ADR 0459). `--shown-at X,Y,Z[:R]`, repeated, paints the faces
within `R` mm (4) of each point as the side meant to be seen, as the window's Clean surface
brush does: Auto stands contacts there 1.3 times as far apart, on its lightest tips (ADR 0425,
0459). `--support-at`, `--shown-at` and `--merge-supports` need `--supports` or
`--support-profile`, on a saved project too: a run given one without them is refused. A plate file's `supports` takes `auto` too. With both, the search counts as overhang what that
profile's `max_overhang_deg` does, and the stock `medium` profile's without supports. The
search's best few are printed to choose between, as the window's **Auto-orient** does
(ADR 0290), on the printer named or, with none, on the standard `elegoo-saturn-4-ultra` (ADR 0457). The search draws a bar on a terminal and Ctrl-C stops it (exit 130). A turned model is stood on the plate over the middle it stood over in x and y.
`--orient-choices N` reports the search's first N ways to stand the model under the report's
`oriented.choices`, each numbered as `pick`, with its `rotate_deg`, whether it is set on the
plate and offered beside the first, and with a printer what its trial printed: `contacts`,
`top_contacts` on faces looking up in the file, `kept_clear_touched`, `hanging`,
`supports_ml`, `resin_ml`, `layers`, `stack_mm`, `pull_n`, `islands`, `suction_cups`, `peels`
and `overflows`, on the coarse stack a trial cuts, to compare them by. `--orient-pick N`
stands the model the Nth way instead of the first, and a pick past the ways found fails the
run; `--orient-pick N,ID:K,...` stands object ID of a cut its own way K, the others the Nth.
`--orient-keep-clear X,Y,Z`, repeated, keeps supports off the surface near each point,
given in plate mm as the model stood turned by `--orient-keep-clear-turn X,Y,Z` (none when
left out) and centred on the usable plate, on z = 0: with a printer, the sound poses whose supports touch fewest
points within `--orient-keep-clear-radius` (4 mm) are ranked first, and a pose with a cup, a
tearing pull or an overflow never above a sound one (ADR 0460).
A release build keeps each search under the user's cache (`poses/v1`, a folder per build, which
the window built beside it shares), so a run asking the same search of the same model again —
another pick, a render of it — reads it in place of searching (ADR 0464). `ENCRUST_POSE_CACHE`
names another folder, or `off` for none.

```sh
encrust estimate bust.stl --printer elegoo-mars-4-ultra --resin my-grey --supports auto --orient \
  --orient-choices 4 --orient-keep-clear 60,40,52 --json
encrust slice bust.stl --printer elegoo-mars-4-ultra --resin my-grey --supports auto --orient --orient-pick 2 \
  -o bust.goo
```

A model the search sets on the plate gets supports only under what would hang there, and none
if nothing does; with supports and a raft it stands on the raft's top. A `--rotate` that tips
it off that face stands it on supports. For example:

```sh
encrust slice model.stl \
  --printer elegoo-mars-4-ultra --resin my-grey --orient --orient-goal least-peel --max-tilt 30 \
  --center -o model.goo

encrust slice model.stl \
  --printer elegoo-mars-4-ultra --resin my-grey --supports medium --center --lift 3 -o model.goo

encrust slice model.stl \
  --printer elegoo-mars-4-ultra --resin my-grey --hollow 2 --supports auto --support-cavity -o model.goo
```

To keep automatic tips off a face's edges, edit a copy of a profile and build to it:

```sh
encrust profiles show medium > off-edges.toml   # then set edge_offset_mm = 0.5 at its top
encrust slice model.stl --printer elegoo-mars-4-ultra --resin my-grey \
  --support-profile off-edges.toml --center -o model.goo
```

Supports grow under the model where it stands, as the window's do: a model on the plate gets
none under its floor. `--lift MM` stands it that high first, last of the placing flags, as the
window's **Lift off the plate** does; an `--orient` on supports stands its poses at it too, and
so does the search of `--prepare` or a recipe. The
report's `supports.lifted_mm` says how high it stands.

`--merge-supports X,Y,Z;X,Y,Z` joins the supports whose contacts lie within half a millimetre
of those points into one tree on one trunk, as the window's **Merge into one** does, and grows
the rest again beside it (ADR 0440). Each use is one merge; repeat it for more. The points are
plate millimetres as `supports.contacts_at_mm` in `--json` lists them, so a first run finds
them and a second, with the same flags, merges. A point near no contact, points naming one
support, or a merge the model is in the way of, a strut would lean too far for or the trunk
has nowhere to stand for, stops the run and says which:

```sh
encrust estimate model.stl --supports medium --json > found.json
encrust slice model.stl --printer elegoo-mars-4-ultra --resin my-grey --supports medium \
  --merge-supports "-2.65,-1.75,9.97;-1.75,0.05,9.97" -o model.goo
```
