# The labs

Part of [the command line](../cli.md).

## `hollow-lab`

What each hollowing stage costs in time and in live bytes, over a matrix of settings, or
for one case named outright:

```sh
cargo run --release -p encrust-cli --bin hollow-lab -- model.stl [case index]
cargo run --release -p encrust-cli --bin hollow-lab -- model.stl --wall 0.3 --precision 0.5
```

## `joint-lab`

Each seam of a model painted into parts at middle precision: the seconds a joint's read takes,
and again with the cut's probes kept; how many fixings go in of those asked; each one's
diameter by its length; and why a seam takes none. Seams are read in turn beside one
another, as the Joints step reads them. Frustum pegs, hexagonal and sized from the
face, unless told otherwise:

```sh
cargo run --release -p encrust-cli --bin joint-lab -- figure.stl other.3mf
cargo run --release -p encrust-cli --bin joint-lab -- figure.stl --pins --per-piece 2 --fixed 4:8
```

Use `--low` or `--high` to change the segmentation precision, and `--pins` or `--dowels`
to change the joint. `--per-piece N` sets the number of fixings and `--fixed D:L` sets
their diameter and length in millimetres. `--moved` times a recut for each loop after
shifting its starting point by one vertex.

## `orient-lab`

Each orientation goal's choice, four poses by hand — as the file stands on supports and
set on the plate, on its largest face, tilted 35° onto a corner — and, with
`--oracle N`, N directions spread over the sphere, all judged on what the pose actually
prints: the supports standing under it, then the stack cut and cured, read for contacts,
contacts left hanging, contacts on faces the file has looking up, layers, the hardest
pull on the film, islands and suction cups, and whether it fits the build volume. A goal
is chosen the way the window chooses it, by printing the search's finalists
(`docs/design/orientation.md`).

Every goal is held to the same rules against the best pose measured for the model,
whoever found it: no more cups and tearing pulls than the soundest pose; islands and
hanging contacts within a quarter and two of the fewest; nothing hanging under a pose
set on the plate; inside the build volume when anything is; its own reading within a
tenth of the best sound pose; not turned when standing as drawn was good enough; and
within three seconds a million faces. Each broken rule is named under the goal, and under
a goal that fails, its trace: the seconds its search and its proof took, and every
finalist it printed, on the coarse stack the proof ranks on, with what decided its place.
The run ends with the seconds all goals spent on each stage.

With no model it runs eight built-in bodies. `--corpus FILE` reads a TOML list of
models, each with what a person expects of it — `max-tilt-deg`, `on-plate`, for every
goal or one — which is held as one more rule. `--json FILE` keeps the run; `--baseline
FILE` sets it beside one kept before, measures again the poses that run's goals chose so
the best known pose is never forgotten, and exits non-zero when a goal that passed there
fails here. A goal no measured pose could pass is `unreachable` and left out of the
count; a corpus may `isolate` a model or `isolate-goals` one goal, which is measured and
shown but neither counted nor a regression. `--rejudge FILE` judges a kept run again by
the rules as they are now, measuring nothing.

```sh
cargo run --release -p encrust-cli --bin orient-lab
cargo run --release -p encrust-cli --bin orient-lab -- a.stl b.obj --printer elegoo-saturn-4-ultra --support medium
cargo run --release -p encrust-cli --bin orient-lab -- --corpus corpus.toml --json now.json --baseline before.json
```

## `support-lab`

Each model supported the way Generate supports it, cut and cured as it prints, and read
along three lines: what falls — contacts left with no support, islands, pieces standing on
nothing, tips thinner than hold at all; what marks the part — the scar the tips leave,
measured where the surface cuts each tip, tips on faces looking up in the pose the model
was drawn in, tips whose mark sits on an edge or a corner, where the surface turns
past 30°, tips on material thinner than a millimetre, feet standing on the model; and
what is more or less than needed — how much of what it holds each tip carries, flat
underside and leaning underside each against its own limit, the rim of flat underside left
far from every tip, underside no tip reaches and no layer below carries, crowded tips and
tall trunks with nothing to brace them to. A model holds when nothing falls, and has
enough when it holds and no tip carries more than 1.2 times what it holds, where the
calibration coupon's plates still held. Each row of the run also lists
every standing tip: why it stands, its group, the pull on it at its worst height and its
margin, read on the spring its tree makes (`docs/design/analysis.md`, "On springs"), how far
the layers it held moved across and its trunk's margin from buckling, the material behind it,
its trunk's height and slenderness; the block and table give the weakest margin, how many tips
keep under ×1.5, how many hold a layer that sways and the weakest trunk.

`--profile` names the support profiles to bench, repeated for several, Light when none is
given. `--auto` names automatic profiles to bench the same way, each support sized by what
it holds as Generate does with Automatic on, and each tip read against the shape it was
built to; its row is named `auto:<id>`. `--hollow-wall-mm` hollows each model to a wall that
thick and stands its supports against the shell from outside. `--sweep` also supports each
model at shares of the profile's density and reports the least that is enough. Every
row is strengthened, and checked on its grown trees, as Generate does it; `--no-strengthen`
reads placement as it put the tips. `--lightest-first` builds every tip of an automatic profile to its lightest
shape and leaves its size to strengthening, by what it carries. `--shown-from 0.5` paints
as the side meant to be seen every face that shows at least that much, as Clean surface
reads it off the shape, and counts the contacts on it. `--tip-floor-mm`
builds every tip at least that wide, as a print that keeps to what holds would. `--flat-ratio`, `--slope-ratio`, `--min-tip-mm` and `--rim-gap-mm` set what a tip
holds, as prints of plates on tips measured it; `--coupon FILE --coupon-spec SPEC` writes
such a print instead of benching, laid out by a TOML file of tip shapes and the blocks
printed in them — balls, flat plates and leant plates on so many tips, each block tied
into one piece on the plate when it sets `tied = true` — with what the bench expects of each specimen. `--corpus FILE` reads a
TOML list of models with how each stands — the axis that points up, the height it prints
at, its lean — and what a person expects of it. `--export DIR` writes each supported model
and markers at every place the run names; `--json FILE` keeps the run, and `--baseline
FILE` exits non-zero when anything got worse: a model that held fails or loses enough,
contacts or resin — the cured stack less the model cured alone — grow by more than 15 %, or
more tips land on faces looking up or on thin material.

```sh
cargo run --release -p encrust-cli --bin support-lab -- a.stl b.obj --profile light --profile medium
cargo run --release -p encrust-cli --bin support-lab -- a.stl --auto default --hollow-wall-mm 2
cargo run --release -p encrust-cli --bin support-lab -- --corpus corpus.toml --sweep --export out --json now.json --baseline before.json
cargo run --release -p encrust-cli --bin support-lab -- --coupon coupon.stl --coupon-spec coupon.toml
```

## `agent-lab`

Each model prepared twice and more: by the autopilot, `estimate --prepare` with nothing
else, and by each chat client under test driving `encrust-mcp`, asked one fixed prompt to
prepare it for `--printer` and `--resin` (an id, or a TOML path) and to ask, write and send
nothing. `--agent NAME=COMMAND`, repeated, is the client's own command line, split at
whitespace, with `{prompt}`, `{mcp_config}` — a JSON file in the `mcpServers` shape that
starts the server with a job directory and `--trace` of its own — `{encrust_mcp}`,
`{mcp_args}` (the server's arguments as a JSON array) and `{work}` filled in. The client's
answer is its job's latest revision, scored by the check the server kept with it; its tool
calls come from the trace and its tokens from the last `usage` object it prints on stdout.

Both are read for status, islands, suction cups, trapped pockets, contacts with no room,
resin and print time (ADR 0455). A client matches the autopilot when no status or count is
worse and resin and print time are within a tenth above; better on one as well, it beats
it; a client that started no job, or ran past `--timeout-s` (3600), has no score. Each
client runs in a directory of its own under `--work`, where its jobs, trace, stdout and
stderr stay to be read. `--corpus FILE` reads a TOML list of `[[model]]` entries — `path`,
`name`, `skip` — and `--only` keeps the models whose name holds it. `--json FILE` keeps the
run; `--baseline FILE` exits non-zero when a client that matched there does not here, or the
autopilot is worse than it was. `encrust` and `encrust-mcp` are taken from beside the bench
unless `--encrust` and `--encrust-mcp` name them, so build all three with one profile.

`--pictures` draws each preparation from `iso` and `bottom` into its directory, the autopilot's
from its flags and a client's from the `N.args.json` the server kept with its latest revision,
and the run lists them as `pictures`. `--judge COMMAND`, with `{prompt}` filled in, draws them
too and asks another model which of the two prints better, showing it both pictures' paths
and scores; the last `{"winner": "a" | "b" | "tie", "why": …}` it prints, on a line or inside a
client's JSON `result`, is kept as the client's `verdict` beside its standing, which it does
not change (ADR 0460).

```sh
cargo build --release -p encrust-cli -p encrust-mcp
target/release/agent-lab model.stl --printer elegoo-mars-4-ultra --resin my-grey \
  --agent 'fast=CLIENT {prompt} --model FAST --mcp-config {mcp_config}' \
  --agent 'small=CLIENT {prompt} --model SMALL --mcp-config {mcp_config}' \
  --json now.json --baseline before.json \
  --judge 'CLIENT {prompt} --model LARGE'
```

`CLIENT` is a chat client's own command line that runs one prompt and exits; put `{prompt}`
before any flag that takes a list, which would read it as one more item.
