# Profiles, a config file, completions

Part of [the command line](../cli.md).

`profiles list` prints the catalogue in three blocks — printers, resins and support
profiles — marking what came from your own folder, then the Hollow and Drain presets saved
in the window, if any; the resin block holds only what you made, since none is shipped; a
support profile saved in the window is in that third block and `--supports` takes its id.
`profiles show <id>` prints any of them as the TOML it is kept in, or writes it with `-o`;
edited, it is what `--profile`, `--material` and `--support-profile` take. `--kind` picks
one when two kinds share an id. `profiles import FILE --kind KIND` takes a file exported
from the window or by `show` into your own folder, under an id of its own and never over
one you have; `--printer ID` sets an imported resin up on that machine (ADR 0233):

```sh
encrust profiles import grey.toml --kind resin --printer elegoo-mars-4-ultra
```

A profile file is held to the ranges of the flags and the window's fields, and one with a
number past them or a key Encrust does not know is refused, naming it (ADR 0520). A resin's
`[printers.<id>]` table is used where the run is on that printer, by `--printer` or by a
`--profile` file with its maker and name; one for an id the catalogue has none of is warned of.

A file in your folder that does not read is left out with a warning, and the shipped
profile of its id is used. `profiles reset-unreadable` throws away those copies of shipped
profiles; a file under an id of your own is kept unless `--with-own` deletes it too, as the
window's Delete does (ADR 0344):

```sh
encrust profiles reset-unreadable
encrust profiles reset-unreadable --with-own
```

Without `--kind`, or with `--kind resin`, `FILE` is a sliced file and its resin is taken in:
whatever the file states of exposure, transition, waits, lifts and light power, our defaults
for the rest, set up on the machine the file was cut for. That machine is found by the panel
and the name the file gives; where several share the panel and the file names none, `--printer
ID` says which (ADR 0293):

```sh
encrust profiles import printed.goo
```

A `.cfgx` or `.ini` another program exported its resin as is read the same way, with its
colour, price and compensation besides, and set up on the machine it names; an `.ini` saved
without one needs `--printer ID`. Where each value comes from is in
`docs/formats/resin-profiles.md` (ADR 0295):

```sh
encrust profiles import "My resin.cfgx"
```

Any other file is refused with what the profile is imported from; a `.toml` given the wrong
`--kind` is refused naming the kind it holds.

`profiles new-resin` makes a resin of yours from the numbers on its bottle or its maker's
page, set up on one printer, as the window's **New resin** does: `--printer ID`, `--name`,
`--exposure S`, `--bottom-exposure S` and `--bottom-layers N`, and where stated
`--layer-height`, `--light-off-delay`, `--lift-distance`, `--lift-speed`, `--retract-speed`,
`--transition-layers` and `--density`; the rest are the stock numbers. A number past what the
printer takes is refused, as the window would not let it be typed; one it advises against is
kept and named, under `advised_against` with `--json` (ADR 0461):

```sh
encrust profiles new-resin --printer elegoo-mars-4-ultra --name "ABS-like grey" \
  --exposure 2.5 --bottom-exposure 30 --bottom-layers 5
```

`test-print NAME` writes one of the window's test prints as an STL — `detail`, `exposure`,
`surface` or `fit` — under its own name in the current directory, or to `-o PATH`, a file or
a directory; `--json` gives `print` and `path`. The exposure check, printed at a resin's stated
exposure, tells by which pins stand and which holes stay open whether it is right (ADR 0461):

```sh
encrust test-print exposure -o ~/prints
```

`--config FILE` holds flags written down: a key is a flag's long name, `true` the bare flag,
`false` nothing, an array the flag once per element. Keys at the top are the global flags,
a table names a subcommand, and a nested one a subcommand under it. A key fills in only a
flag that was not typed and has no variable set, so the command line always wins; written
flags behave as typed ones, so they win over a plate file or a project too, and a written
flag that conflicts with a typed one is an argument error. A key the command does not take
is an error, exit code 2.

```toml
no-progress = true

[slice]
printer = "elegoo-mars-4-ultra"
resin = "my-grey"
center = true

[printer.send]
start = true
```

`completions <shell>` prints the script for bash, zsh, fish, elvish or PowerShell:
`encrust completions zsh > ~/.zfunc/_encrust`. `cargo xtask man` writes a man page per
subcommand into `target/man`.
