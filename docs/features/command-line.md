# Command line

Part of [what Encrust can do](../features.md).

The whole pipeline from a terminal. See [`cli.md`](../cli.md) for every flag.

| Command | What it does |
|---|---|
| `slice` | One model, several models on one plate, a plate file (TOML) or a project, to a printer file or PNGs. A project slices one plate of your choosing or all of them, a file each, and `estimate --all-plates` checks them all. Orient, support, hollow, drain, relief, exposure bands, adaptive layers and island removal are all flags. |
| `batch` | A whole folder of models, several at once, with a JSON report for each. A model that fails does not stop the rest. |
| `estimate` | Time, resin, weight, cost and risky layers, without writing a file; the recipe the run took, your flags written into its steps, with `--recipe-out`. A project's plate edited first by a list of edits — a cut, a split, a part-off, a combine, a label, a repair, a mend by hand, a picture pressed in as relief (a hollow model hollowed again under it, as in the window), a hollowing, drain holes at points and by the engine's search with vents, a drainage channel, plugs for the holes, supports by a preset or sized automatically, at points, under a hollow's cavity and off what shows, a move, a turn, a scale, a delete, a duplicate, a mirror, an orientation by the search and the plate arranged — and the plate they leave written as a project; models are staged as such a plate and every flag that shapes them is one of those edits, so a flag and the same edit give one project. |
| `inspect` | What is wrong with a model and whether it fits, repaired, turned and placed as `slice` would. |
| `render` | The plate as `slice` would build it — hollowed, drilled, supported — drawn as PNG pictures from the sides you name, the bottom included, with points of your choosing marked even where the model hides them. For a person at a terminal, or a model that reads images. |
| `export` | The models as they print — repaired, cut, hollowed, drilled, supported — as a 3MF or an STL another program opens, with their supports or without. |
| `info` | What a sliced file says, checked layer by layer. Export one layer, or the file's preview picture, as PNG. |
| `convert` | A sliced file to another format. |
| `profiles` | List, show, export and import profiles, and make a resin from the numbers on its bottle. |
| `recipes` | List the built-in and your own recipes, show one as TOML to copy and edit, and keep a recipe file as one of yours once it is checked. |
| `diagnose` | What a failed print most likely came from: its symptoms read against the report of the file printed, each cause with the change to try. |
| `test-print` | The window's test prints — detail, exposure check, surface finish, fit gauge — written as STL files to prepare and print like any model. |
| `printer` | Discover, status and send with optional start; pause, resume and stop a print, list the last prints, turn the camera on or off, save the plate's picture. |
| `completions` | Shell completion for bash, zsh, fish, elvish, PowerShell. |

**For a chat client:** each release carries an extension for a desktop AI chat app, on the
download page and the release page. The window's File → Use with an AI chat client downloads the
one of its own version, refuses it unless the release key signed it, and opens it, which installs
it; the agents' list offers it again when a chat client runs another version than the window.
The extension's settings name the Encrust program to start and how long a step may run, and its
ready requests prepare a model or a miniature, test a resin's exposure or read a failed print.
`encrust-mcp` gives a desktop chat app, a coding agent or any other MCP client the
command line as tools, so a language model prepares a model step by step on your
computer, checks it and writes the file. It asks you for the printer and resin; until you
say, it works on the standard printer's plate with stock resin numbers, a saved project on the
printer and resin it names, so a cut it made there stays where it was once you name yours, and
it writes no file before you have named both. Each check says where every model stands on the
plate. After a cut, each piece is
turned and lifted on its own, and supports asked for one piece keep the others'; a point
given on a plate of pieces goes to the piece it lies at and stays on it, however a later step
moves or spreads the pieces. Encrust runs as one process for the whole conversation and keeps
what each step made, so a step pays only for what it changed: a model already cut, posed and
hollowed is not cut, posed or hollowed again, and a check of a plate it checked before is
instant. Each answer lists the dozen risks that matter first and how long the step took;
`check` lists every risk. Jobs untouched for a month are cleared away. It finds
the printers on your network itself before sending a file. The command line's flags are its
tools': `set_shape` cuts with a
joint of the size you ask or leaves the halves upright, labels in a font, splits, mirrors,
moves, copies and presses reliefs, `set_repair` mends, `set_slicing` sets the layers and,
with numbers you or the resin's maker give, the exposure, motion and waits, and `fix_issues`
answers what Check finds — islands supported, suction cups vented, weak necks held — on every
model of the job or the ones it names, a cut model's halves among them. Each
model is prepared in a job of its own; `plate_jobs` lays several on one plate, spread apart,
checks it and writes them as one file; jobs on different printers get a plate each, written
in each printer's format and, when you ask, sent each to its own printer.
`compare_poses` shows each model or piece the best few ways the engine found to stand it,
searching once for the numbers and every picture, and `set_pose` takes the way chosen for each
piece without searching again — nor does the window when it stands the model that way;
each drawn with what it prints, and the model picks one for what the print is — keeping supports off a
face you named, say, which the search then ranks first. A model on supports that the agent
stands a new way gets its supports again for that pose, none left over from the old one. Every step it takes is set against
the step before and the autopilot's own preparation, so it can undo one that made the print
worse. The window lists every agent — each chat client by the name it gives — in a robot's ring beside the
print chip, there while an agent has a model in hand and turning while it works, each with
the model it works on and what the check found — no history; a job can be hidden from the
list or, once its agent is not working on it, deleted with its revisions; a click
stands it on a plate of its own, named for the model, exactly as the check left it, supports
and all, one undo, on the job's printer and resin, whenever the window was opened; your own
plates are left alone and the agent never sees them. With Follow
agents on, each step an agent keeps stands there as it comes; asked to show you the model, the agent
puts it on its plate itself, opening Encrust if it is closed. Followed, the window owns that
plate: a repair, faces mended, a picture pressed in, a scale, a turn typed, a label, a split,
a cut, a hollow, a hole drilled at a point or supports an agent makes lands there as an edit
of the model on it, each step one undo, and the agent's next step is checked on the plate as
you left it, so what you changed or undid there is part of it. The agent never waits for the
window: its steps land there in order as the window gets to them, and one asked while the
window is still busy is checked without your changes, which reach the step after. A step
that cannot land whole is taken back from the plate, which then shows the agent's own plate
for that step, and the agent is told with its next answer. A pose the search picked lands as the turn it chose and stays that turn through the
agent's later steps, a new lift included, and the drain search and plugs land as edits too. It asks what the print is for and can prepare it by
another recipe, such as Miniatures; it can be told which side of the model is looked at, so
the supports there are sparser and lighter. A way of preparing that worked, or one you
describe in words, it keeps as a recipe of your own, which the window's Prepare for print then
runs with no chat. When a print fails, you tell it what you saw, or show it a photo; it reads
that against what the check found in the file you printed — trapped resin, a suction cup,
a part starting in mid-air — names the likely cause and makes the change to try. A resin you have not set up it takes in from a
file that printed well with it or from another slicer's export, and it writes the exposure
check for you to print; a resin known only by its label's numbers it makes from those
numbers, refusing one past what your printer takes. A project you saved in the window it
checks, draws, writes and sends, and shapes as it does a model. Each tool shapes every object
of the job — after a cut, both halves — or only those it names by id, the others keeping what
they were given, and `set_machine` moves
the job to another printer and resin.

**For scripts:** `--json` output with a fixed schema, every finding located on the plate, clear exit codes, `--strict` (fail
and write nothing if a model has defects), a config file for flags you always use,
progress bars — the repair's and the orientation search's among them — that turn off when not on a terminal, and Ctrl-C or SIGTERM that stops cleanly and
removes the half-written file. A run that fails, is stopped or is refused by `--strict` leaves
the file of the run before as it was, and no output takes the place of a saved project or of the
model the run reads. A model wholly off the plate, a name whose extension no
format has and a number that is none are refused, with why.

**Choosing a pose:** `--orient-choices` lists the search's best ways to stand a model with
what each prints, `--orient-pick` takes one of them, and `--orient-keep-clear` keeps supports
off the surface round a point. `estimate --against` sets a run beside a report kept before.

**Autopilot:** `--prepare` readies each model the way the engine's own defaults would: repair
it if it has defects, orient it, hollow, drain and hold up its cavity where a wall saves
resin, and stand it on Auto supports, stopping with why where the model does not fit or
resin stays trapped. Every flag you type wins over its step, and `--json` says
what was decided for each model. The window does the same as **Prepare for print**.
Built-in recipes beside it: `fix-issues`, what Check's **Fix all** runs, and `miniatures`, a starting point for small detailed models;
`encrust recipes list` names them and `recipes show` prints one.
`--recipe` runs one of those, one of your own by file name, or a recipe file the same way, step by step and in any order: its
conditions, gates, pauses, checks that support islands again, arranging, and saves (and sends)
of the plate where the recipe says; a flag you type wins over its setting in every step, and
`--orient`, `--repair`, `--hollow` or `--supports` runs every step of its kind. A hollow
step keeps the wall solid where the model is thin (`keep_solid_under_mm`), and a drain step
with `plugs = true` lays a plug beside the model for each hole it drills; without it, none,
in the window's Prepare for print too.

**Modelling:** combine the models given, write a label on one, cut it with a joint — its
kind, sizes, profile, side and places as the Cut tool sets them, or the halves left
standing as cut — split it into its parts or cut a part off, before it is sliced.

**Placing:** a model opened from a file lands as the window opens it, in the middle of the
plate or on the free room nearest. Mirror a model, move it by a distance, lift it off the plate,
print copies of it, a mirrored copy or a grid of copies as the window lays them, and lay several
saved projects on one plate, spread apart by `--arrange`; flags that shape their models wait until
`--project-out` has written them to one project.

**Objects by id:** `encrust inspect plate.encrust` lists every object of a saved plate by its
id, and every report names each model's id. Flags shape every object of the plate — both
halves of a cut, hollowed and supported each — or only those `--only 2,3` names, on models and
on a saved project alike, whose plate `--project-out` writes again; `render --only` draws those
alone.

**Print settings:** type the exposure, bottom layers, transition, lift, retract, light-off
delay, waits and light power for one run over the resin's own numbers, as the window's Print
settings do: on a model, a plate file and a saved project alike, written as typed. One the
printer holds itself is refused.

**Check's answers:** `--support-islands`, `--drill-cups` and `--hold-necks` support the
islands, vent the suction cups and hold the weak necks Check finds, as its Fix all does — on a
saved project too, and with `--only` on the models named alone.

**Supports:** build to any support profile, size each support by what it holds as **Auto**
does (`--supports auto`), and hold up a hollowed model's cavity as well as its outside
(`--support-cavity`).

**Holes:** open a shell's floor, cut drain holes round or as polygons, and
print a plug for each beside the model, with the gap you choose. A hole's point is where the
model stands, as the window's Drain tool takes a click, so a point `--json` reports can be drilled as it stands; supports grow under the model where it stands, lifting nothing first. `--drain-at auto` finds the
holes itself: a drain low on each pocket of trapped resin and a vent high on it, each kept only
once a fresh scan shows the pocket empty, and listed in `--json`; a pocket no hole can drain is
still reported; the window's Drain tool does the same with Auto. Plugs stand at the nearest free
spot of the plate, as the window's do; a run whose plugs find none stops rather than printing them on a neighbour.

**By hand:** stand a support under the surface nearest a point with `--support-at`, alone with
`--support-only-at`; paint the side meant to be seen round a point with `--shown-at`, so the
supports there stand sparser and lighter. Each needs a support profile named beside it, on a
saved project as on a model; without one the run is refused.

**You cannot** (from the command line or a chat client): paint supports or where a relief
goes, block an area from supports, move or delete one support, take the pieces of a cut or a
split out as meshes, or prepare a cut model or a saved project by a recipe. Do that in the
window, save a project, then slice it. Nor can you open a sliced file as a
model, use a saved Hollow or Drain preset, press one of the built-in textures, pick an
edge-smoothing look by name, or set a printer's second, slower lift stage.
