# The `encrust` command line

Every subcommand, with the shape of an invocation that uses it. `encrust <command> --help` is
authoritative; this file and its [pages](#pages) are the worked examples and the contract a
script can rely on. The
window reaches the same code through `core-engine`. In a checkout, `encrust` below is
`cargo run --release -p encrust-cli --bin encrust --`.

`--profile` and `--material` take a TOML path and win over the catalogue ids. The
catalogue ships machines and support profiles but **no resin**: an exposure is measured on
your own machine, so the first resin is yours to make, in the window or as a TOML file
(ADR 0196). `my-grey` below is one of yours; `profiles list` says what you have. A machine
named without a resin is refused rather than given stock numbers.
`--slice-window` and `--raster-window` trade memory for time on a dense stack (ADR 0066).
The dev profile is optimised (ADR 0037); every quoted timing is a release timing.

A model is welded as it is read, vertices nearer than `--weld-tolerance` mm merged;
seams between patches meshed at different densities are stitched, except on a model with a
texture (ADR 0521), and faces drawn twice and wound wrong are fixed. `--no-validate` skips all
of that and the topology check; `--repair` stitches seams,
drops specks, patches holes and drops doubled faces as the window's Repair does, keeping the
model as it came if that would leave more wrong (ADR 0349). `--repair=close-holes`,
`=close-small-holes` or `=turn` runs part of it (ADR 0351), `=wrap` wraps every shell in one
outer surface by the exact union of its shells and `=deep` repairs, wraps and repairs
again, leaving the repair alone where the shells do not union exactly (ADR 0352, 0357); a
cavity wound inward is kept, a part wholly inside another is lost in it (ADR 0358). A repair
draws a bar on a terminal, spanned by its steps as the window's is, and Ctrl-C stops it
(exit 130); the drainage check rides the layers' bar of the slice it is made in (ADR 0384).
`inspect --intersections` counts the pairs of faces that cross (ADR 0353).
`inspect` of a solid model that hollowing to a 2 mm wall would save at least 10 ml and
40 % of says how much on its `solid` line (ADR 0393).
`--seam-tolerance MM` (0.01) is
how far a vertex may stand off an open edge to be stitched in (ADR 0350), `--smallest-shell
MM2` (1) the least area an open shell keeps. By hand, as the window's Faces mode and Shells
list do (ADR 0356): `--flip-faces 3,4` turns faces and `--drop-faces` drops them, numbered
from 0; `--drop-shells 2` drops shells numbered from 1 as `inspect --shells` lists them;
`--bridge A-B:C-D` lays faces between two open edges given by their vertices. Every number
is of the model as import leaves it; turns and bridges go first, drops last, before
`--repair`. `--samples-per-layer N` cuts N planes inside each layer,
so a feature thinner than a layer is kept. A mask is
shaded as the resin's `[edges]` say (ADR 0380), anti-aliased when it says nothing, unless
`--anti-alias` or `--no-anti-alias` shades edges by coverage or lights each pixel fully or
not at all, `--grey-levels N` rounds its edges to N greys or `--blur PX` fades every edge;
`--grey-range MIN..MAX` spreads edge greys over that range in place of the printer
profile's (ADR 0378). `--smooth-layer-steps` or `--no-smooth-layer-steps` dims an overhang's
edge by how little of the layer it fills, or leaves the steps, over the resin's say
([layers](cli/layers.md), ADR 0494). A printer whose profile states `binary_only` takes no grey: these
are ignored for it, with a warning (ADR 0377).

```sh
encrust profiles list
encrust profiles show elegoo-mars-4-ultra -o my-printer.toml   # a profile to start from
encrust info plate.ctb                       # open a sliced file
encrust info plate.ctb --thumbnail plate.png # its preview picture
encrust thumbnail plate.encrust plate.png    # a project's, or a sliced file's, for an icon
encrust inspect model.stl --printer elegoo-mars-4-ultra
encrust inspect broken.stl --repair            # what closing its holes would do
encrust slice broken.stl --repair=close-small-holes -o out   # only the missing faces
encrust inspect parts.stl --repair=wrap --intersections   # one surface, crossing nothing
encrust inspect parts.stl --shells             # every shell, numbered from 1
encrust slice parts.stl --drop-shells 2,3 -o out   # without the two loose pieces
encrust slice model.stl -o out               # PNG stack

encrust slice model.stl \
  --printer elegoo-mars-4-ultra --resin my-grey --center -o model.goo

encrust slice model.stl \
  --printer elegoo-mars-3-pro --material my-grey.toml --center --ctb-version 5 -o model.ctb

encrust slice model.stl \
  --printer elegoo-mars-3-pro --resin my-grey --center -o model.cbddlp     # or .photon

encrust estimate model.stl \
  --printer elegoo-mars-4-ultra --resin my-grey   # time, resin, price; writes nothing
encrust convert plate.ctb --printer elegoo-mars-4-ultra -o plate.goo
encrust printer send model.goo 192.168.1.42 --start      # to an Elegoo board
```

## Pages

One page a topic; read the one the task names.

| Page | What it covers |
|---|---|
| [Output, exit codes and Ctrl-C](cli/output.md) | `--json`, where findings are located, exit codes, `--strict`, progress bars |
| [Formats and print settings](cli/formats.md) | the output extension, grey per container, a resin's settings for one run, `info` |
| [Hollowing, modelling, drains and relief](cli/shape.md) | `--hollow`, infill, `--keep-solid`, cut and relief, `--drain-at`, texture relief |
| [Exposure bands, adaptive layers, layer steps and islands](cli/layers.md) | `--exposure-at`, adaptive layer height, `--smooth-layer-steps`, `--remove-islands` |
| [Orientation and supports](cli/orient-and-supports.md) | `--orient`, supports by hand and by the engine, `--merge-supports` |
| [Recipes and the autopilot](cli/recipes.md) | `--recipe`, the built-in recipes, Check's answers, `--prepare` |
| [Plates](cli/plates.md) | several models, a plate file, a project, `--edits`, `--update-profiles` |
| [Estimate, info, convert and diagnose](cli/estimate-info-convert.md) | `estimate`, `info`, `thumbnail`, `convert`, `diagnose` after a failed print |
| [Render](cli/render.md) | `render` |
| [Export](cli/export.md) | `export`: the models as a `.3mf` or `.stl` for another program |
| [Profiles, a config file, completions](cli/profiles.md) | `profiles`, the config file, shell completions, man pages |
| [Printers on the network](cli/network.md) | `printer` |
| [Batch](cli/batch.md) | `batch` |
| [`encrust serve` and `encrust-mcp`](cli/serve-and-mcp.md) | the long-running server and the chat client's tools |
| [The labs](cli/labs.md) | `hollow-lab`, `joint-lab`, `orient-lab`, `support-lab`, `agent-lab` |

## The window

The window, optionally opening a model on startup:

```sh
cargo run -p encrust-app --bin encrust-gui -- model.stl
```

