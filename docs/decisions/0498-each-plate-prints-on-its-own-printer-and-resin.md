# 0498. Print each plate on its own printer and resin

- **Status:** Accepted; amended by 0499 (each plate sent to its own printer), 0500 (supports
  marked with their resin)
- **Date:** 2026-12-15
- **Supersedes:** 0098 in part (only the one printer and resin of every plate)

## Context

A large print is split into parts and run on several printers at once (#286). A project
already held several plates, but ADR 0098 made a plate a number on the object and gave the
whole project one printer and one resin, so mixing machines took a project per printer.
That ADR named this as its reopening signal. The window also showed one plate at a time,
and some users want every plate in view to move parts between them.

## Decision

- **The plate is a record.** `.encrust` format 9 holds `plates` as
  `PlateEntry { name, printer, resin, send_to }`, the machine by catalogue id (ADR 0261) and
  the printer it is sent to by address (ADR 0499); the project-wide `printer` and `resin` are
  gone. A field changed its meaning, so `min_reader` rises to 9 (ADR 0496). A format 4 to 8
  file, release 0.10's included, opens with every plate on the machine it named.
  The objects still carry a plate number and the window still holds one `Scene`, so an
  undo snapshot costs what it did (ADR 0098's argument stands); `ScenePlate` adds the ids and
  a `PlateKey` that stays with the plate while others are added and removed.
- **The machine in hand is the active plate's.** `Slicing::follow` takes the plate's printer
  and resin into hand when it comes to the front, and writes a printer or resin picked into
  the plate. A new plate takes the active plate's machine. Print settings stay unsaved (ADR
  0380): each plate keeps its own panel for the session, parked by its key while another plate
  is in front.
- **A plate's printer and resin are an edit.** A pick for the plate in front is one step on the
  plate's undo stack (`Step::Machines`), which puts the plate's ids back and with them the
  machine in hand; putting every plate on one plate's machine is one step too. This narrows
  ADR 0192 for plates. An edit inside a printer or resin profile stays in that form's own
  history (ADR 0268): the profile is shared by every plate, and the plate only names it.
- **One rule for every caller.** `Machine::named(manifest, plate, catalogue)` and the CLI's
  `machine` read the plate's ids. A plate on another printer than the one the output was named
  for is written into its own printer's container (`core_engine::plate_extension`). This
  applies to the window's Slice all and to `slice --all-plates`. `--plate N --printer --resin
  --project-out` records the machine on that plate; a printer put on a plate without a resin
  takes `Catalogue::resin_on`'s, in the window and the CLI alike. `--machine-on-every-plate`
  puts every plate on it (`PlateEntry::take_machine_of`, as the window's menu). Several
  projects given to `slice` or `estimate --all-plates` are laid a plate to each printer and
  resin they name; MCP's `plate_jobs` runs exactly that where its jobs name several machines,
  and with `send` passes `--send`.
- **The overview is optional and off by default.** All plates side by side (P, View menu, a
  square at the plates' right from two plates on) lays every plate at its printer's size in
  plate-bar order, each in the middle of its cell, in the rows whose whole is nearest twice as
  wide as deep, as a wide window sees it at a slant; the active plate stands where it always
  does. Each plate carries its number, printer and resin lying on it in the grid's grey.
  Plates beside it are drawn muted, what stands past a plate's own build volume marked against
  it, the volumes riding in the shader's globals by the index each model carries. A click on
  one brings it to the front without moving the view; a press on its number in the plate bar
  flies the camera over it from where it stood. A model dragged over one is set down on it.

## Consequences

- One project runs a farm of mixed printers; Slice all writes `.goo` for one plate and `.ctb`
  for the next.
- Tools keep working on the plate in front only, in plate coordinates. The overview is drawn
  around it and changes no tool.
- The panel a plate was left with is lost on quit, like any print setting.
- A plate whose printer is not among the user's takes the one in hand when it comes to the
  front. Slice all refuses such a plate before cutting any (ADR 0499).
- Reopen this if a plate needs settings saved with it (ADR 0380), or tools that act across
  plates in the overview.

## Alternatives considered

### A `Vec<Scene>`, one per plate

It was rejected again for ADR 0098's reason: every undo snapshot would multiply by the number
of plates.

### A plate's machine as an override of the project's

`None` would mean "the project's". It reads old files with no work, but the picker would
change two things at once: the project's machine, or the plate's.

### Overview tools working on every plate

Picking, cutting and painting would all have to learn plate offsets. Setting a dragged model
down covers the asked-for move between plates.

### The option that won, and what it costs

Release 0.10 does not open a project written now; it names the release that wrote it. A plate's print settings last only for
the session. Two copies of the active plate's ids exist, one in the scene and one in hand; they
are reconciled once a frame by `follow`, and a change made between the two is seen one frame
late.
