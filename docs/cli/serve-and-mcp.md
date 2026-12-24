# `encrust serve` and `encrust-mcp`

Part of [the command line](../cli.md).

## `encrust serve`

One process that runs many invocations: each line of stdin is a run, `{"id": 7, "args":
["estimate", "bust.stl", ...]}`, the words after `encrust` with `--json` implied, answered on
stdout by one line `{"id": 7, "exit_code": 0, "report": {...}}`; `{"cancel": 7}` stops run 7
between its steps. Runs go side by side, each on its own thread; one asked under an id still
going is answered as failed at once. What one run made, the next
reuses: a file read, each plate after each edit, each model as cut and each plate's check, kept
by the hash of what made it, so a run that changes its tenth step pays from the tenth step on;
a project it wrote is taken back as the plate it wrote. Nothing is kept on disk (ADR 0465).
When the input ends, the runs asked are finished and answered before `serve` ends; they stop
only where nobody reads the output any longer, which a space written between lines finds out.

```sh
printf '%s\n' '{"id":1,"args":["estimate","bust.stl","--standard-machine","--hollow","2"]}' | encrust serve
```

## `encrust-mcp`

The command line as tools for a chat client that speaks the Model Context Protocol over
stdio. The client starts it; each tool runs a run of one `encrust serve` it keeps going —
`--encrust PATH`, else the one beside the server, else the one on the `PATH` — started anew
if it ends, and answers with its report (ADR 0455, 0465).
Jobs are kept under the user's cache directory, or `--jobs DIR`, each revision as `N.toml`
with the report of its check as `N.json`, the flags it stages with as `N.args.json` and the
recipe its check ran as `N.recipe.toml`, and the autopilot's own check of the model as
`autopilot.json`, run aside once the job starts; a job untouched for 30 days goes when the
server starts, then the oldest while the jobs hold more than 4 GiB, none touched that day. A
run is stopped after `--timeout-s` seconds (1800), and reports progress every five seconds while it runs; a client
that takes the MCP tasks extension gets each call that runs the engine as a task to poll and
cancel. `--trace FILE` appends a JSON
line per tool call: `tool`, `ms`, `failed`, and the `job` and `revision` it answered with,
`null` when it named none. Each check of a model keeps the plate it wrote as `N.encrust`; with
the window open, each revision kept stands on its plate as that file, the answer carrying the
window's `window`;
`--window FILE` reads another window's file, `--no-window` shows none
(`docs/design/window-link.md`). The server lists itself for the window as an agent, a file in
`agents/` beside the jobs saying which client drives it, what it runs and the jobs it touched;
`--agents DIR` moves it, and `--no-window` keeps none (ADR 0462). On starting, the server
writes its version and these folders to stderr, which a client keeps in its log of it. The
client's name comes from each request's `_meta`, else from its handshake. A revision kept is run on
the plate only while the window follows its agents; `show_in_window` hands one over marked
to be shown, starting the window first where none answers — `--app PATH`, else `encrust-gui`
beside the server, on the `PATH`, in `/Applications/Encrust.app` or in the Windows installer's
`%LOCALAPPDATA%\Encrust` — and waiting up to 30 s. A flag's value that is empty or a `${…}`
placeholder the client left unfilled counts as not given, as the extension's unset settings
arrive. The server offers four prompts, read from the bundle's manifest: `prepare_for_print`,
`prepare_miniature`, `exposure_test` and `failed_print`.

```sh
cargo xtask mcpb                                        # target/mcpb/encrust-<os>-<arch>.mcpb
cargo xtask mcpb --target universal-apple-darwin        # encrust-macos-universal.mcpb, both Macs
```

The bundle carries both binaries for the platform it is built on, or for `--target`'s, with the
icon and the settings for `--app` and `--timeout-s`; a chat app that takes `.mcpb` extensions
installs it by a double click or from its settings. Each release attaches one for every Mac,
`encrust-macos-universal.mcpb`, and one for each Windows and Linux processor,
`releases/latest/download/encrust-<os>-<arch>.mcpb`, each with
a `.minisig` of the release key; the window's File → Use with an AI chat client downloads the
one for its version, checks it and opens it (ADR 0455). A published release is listed in the
MCP Registry as `app.encrust/encrust`, by `publish-mcp.yml` from `server.json`. Any other MCP client takes the server by hand
in its configuration, as its command; a client that times its tools out needs more than 60 s
for a hollowed model, as in a TOML configuration:

```json
{ "mcpServers": { "encrust": { "command": "/path/to/encrust-mcp" } } }
```

```toml
[mcp_servers.encrust]
command = "/path/to/encrust-mcp"
tool_timeout_sec = 1800
```

`list_profiles` reads the catalogue, its printers cut to id, name and volume and filtered by
`printer_query`; `inspect_model` reads a model, or lists a project's objects by id. `start_job` takes a model, a printer and a
resin — ids or TOML paths — and answers with the job and its first revision checked; it
runs under `--prepare` when `prepare: true`, so every step no tool sets is the autopilot's,
and stages the model as its file stands when `prepare: false`; the client must choose.
A project (`.encrust`) starts as it was saved, with neither `--prepare` nor `--center`, and is
set against no autopilot; the tools shape its objects as the command line's flags do one.
`set_machine` moves a job to another printer and resin, and the next revision is checked
there. `set_shape`, `set_hollow`, `set_drains` and `set_supports` take `objects`, ids of the
job's plate as a check's `models[].id` names them: the revision then runs as the model with
the steps for every object, then a run per group of steps naming the same objects, each on the
plate the one before wrote with `--only`, and is kept as the plate the last left (ADR 0458);
each run but the last is `--stage-only`. A new job keeps the points a client gives in each
object's own frame, carried there by the latest check's `frame`, and checks with
`--points-in-object`, so a point stays on its object whatever moves it (ADR 0465).
`set_shape` — scale, combine with other models, label in a font, cut with a sized joint or
upright, split, part off, arrange, mirror, move, copies, a mirrored copy, a grid, relief —
`set_repair` — the repair, its seam, shell and weld limits, faces flipped or dropped and shells dropped by number, bridges —
and `set_slicing` — layer height, adaptive layers, exposure bands, anti-aliasing, greys, blur, layer steps,
islands removed, and `print`, exposure, motion and waits over the resin's — reach the rest of
the command line's flags; `fix_issues` runs Check's answers as `--support-islands`,
`--drill-cups` and `--hold-necks`, last, on the `objects` it names by `--only`; `plate_jobs` lays two jobs or more, each as its latest
revision stands, on one plate with `--arrange`, checks it and, with `output`, writes it under
`--strict` unless `accept_defects`. Jobs on several printers or resins get a plate each:
checked by `estimate --all-plates` without `output`, written by `slice --all-plates` with it,
each plate's file in its printer's container, and with `send` (and `start`) sent as `--send`;
a plate records its machine by id, so laying them needs every job's printer and resin by id.
`set_hollow` takes the mode, precision, `keep_solid_at_mm`, `keep_solid_reach_mm` and
`keep_solid_under_mm`,
`set_drains` the hole's depth, taper, sides, turn, walled holes, holes into the supports and
channels, and `set_supports` a profile TOML, `lift_mm`, `at_mm` with `only_at` and `shown_at_mm`, the
side meant to be seen, as `--shown-at`, and `merge_at_mm`, as `--merge-supports`. `list_recipes` answers `recipes list` with each
recipe's TOML; `use_recipe` prepares the job by one with `--recipe` in place of `--prepare`;
`save_recipe` runs `recipes save` on a revision's steps, or on a recipe the client wrote.
`write_file` notes the revision it wrote; `report_print` runs `diagnose` on the check of that
revision, or of the one named, and appends the symptoms, `at_mm` and the user's note to the
job's `prints.jsonl`.
`import_resin` runs `profiles import` on the file given, `create_resin` `profiles new-resin`
on the numbers given; `write_test_print` runs `test-print`
into the folder given.
A revision keeps the steps in the order they were asked: a turn stays before the cut that
followed it, one asked after a cut turns the pieces, spread again where the cut was arranged,
and `arrange` spreads the plate at its own step, so a piece moved later stays where it was
moved. A joint that fits nowhere keeps every later check `unclean`, `left_unjoined`, and
`write_file` and `plate_jobs` refuse it unless `accept_defects`.
`set_pose`, `set_hollow`, `set_drains` and `set_supports` check the changed recipe with
`estimate --check-drainage` and keep it as the next revision only if the command line took
it; every check is set `--against` the revision before and the autopilot, and the answer
carries `compared`. `compare_poses` runs a search with `--orient-choices` — 4 ways unless
`count`, 2 to 8 — and answers with each way's numbers and an `iso` picture each, drawn with
`--orient-pick`, each object's ways under `objects`, one picture a number with every object
stood its way of that number; `set_pose` with that search and `pick` takes one for every
object, `picks` `[{"object", "pick"}]` one of each object's own. A search's
`keep_clear_at_mm` are plate points as the latest revision stands, `clean_surface` is
`--clean-surface`: the server keeps with them
the turn that revision stood in as `keep_clear_seen_deg` and takes its supports' lift off them; edits to one job wait for each other. `set_drains` with `auto` is `--drain-at auto`, a
proven drain and vent per pocket; a new pose clears drain and support points given by hand and stands
the supports anew for it (ADR 0460). `check` reads any
revision again and `revert` copies one forward. `write_file` slices a revision under
`--strict` unless `accept_defects`, or runs `export` for a `.3mf` or `.stl` output, which
is not taken as the revision printed; it answers `written: false` as a tool error when nothing
was written; `send_to_printer` is `printer send`. `render` draws a revision with `encrust render` —
`iso` and `bottom` unless `views` says otherwise — marks the first 48 findings of its check
with `--mark`, and answers with the PNGs and a list saying which finding each mark is. Paths
must be absolute, and no name the
client gives may start with `-`. The two that write are marked destructive, which a client
may show; the server's instructions tell the model to ask the user first.
