# 0489. Place models by one core call from the window, the command line and the agents

- **Status:** Accepted
- **Date:** 2026-12-12

## Context

ADR 0488 settled where a model lands, but each front end still carried the rules itself. The
window kept them in `encrust-app/src/arrange.rs`: Move to free space, a copy beside its model,
an import landing in the middle, the models a new printer's plate no longer holds, the Array.
The command line had its own clearing in `stage/room.rs`, which put a model's supports on the
model's own mask and dropped the turn it found. It laid `--copies` in a row 5 mm apart, left a
file's model where the file put it, refused plugs that found no room, and had no array or
mirrored copy. The agents' server drives the command line and the open window, so it got
whichever rule the path it took had.

## Decision

- The rules live in `core-document/src/room.rs`, as functions over `Standing`:
  - `astray_of` and `meeting_of` find what is in the way;
  - `clear_the_way` moves it, or packs the plate where one finds no room;
  - `beside_mm` says where a copy goes, and `array_cells` where a grid goes.
- The placing itself is one function each in `room/placing.rs` — `arrange_on`, `make_room_on`,
  `clear_the_way_on`, `onto_the_plate`, `copy_on`, `array_on` — over a `PlacingPlate` trait.
  The document implements it for the command line, the recipe runner and the agents' server;
  the window's scene implements it for its buttons and the window link. An implementation
  holds only storage: which models stand on a plate, their supports, a copy, a mirror, a move.
  `place_by` turns an edit into its function, so an edit the window link receives runs the
  call the command line runs. The window's one input of its own is a plate with no printer
  named, a stand-in nothing is counted astray of: its `Room` says `stand_in`. The stand-in is
  the standard printer's plate, which the command line takes without a printer, so a model
  lands at the same spot in both.
- `Edit` gains `MakeRoom`, `ClearTheWay`, `OntoThePlate`, `Copy` (mirrored or not) and `Array`,
  each taking a `Room`: the usable area and the clearance. `MakeRoom` may name what is not on
  the plate yet, `unplaced`, so that models opened together land one after another, as the
  window opens them; everything else stands in the way, so a list left short never lands a
  model on another.
- The command line does what the window does:
  - every model it opens from a file lands over the middle of the usable area, by the
    `landing_mm` the window's import calls too, and then on the free room nearest; models it combines are joined where their files put them, and the one
    they make is centred where `--center` asks;
  - `--copies` makes `Copy` edits;
  - a recipe's `only_in_the_way` is `ClearTheWay`;
  - a project sliced on another printer brings back what that printer's plate no longer holds;
  - plugs with no room are set past the plate with a warning;
  - `--array` and `--mirror-copy` reach the grid and the mirrored copy.
  Without a printer the standard one's plate stands in.

## Consequences

- A coordinate given on the command line, such as `--cut`, `--drain-at` or `--mark`, is a plate
  point where the model landed, not where its file drew it. The report states where each model
  stands. `--move` and a plate file's `position` still place a model after it lands.
- `stage/room.rs` and the window's own clearing, copying and grid are gone; a rule changed in
  `room.rs` or `room/placing.rs` changes every front end.
- A placing edit on the document is all or none; in the window an error after a copy was made
  leaves it, for undo to take back.
- The tests' panel names a usable area the size of its display, so a model lands on it.
- The window with no printer draws the standard printer's plate, no longer a 150 × 80 mm one.
- Reopen if a front end needs a placement the window does not offer.

## Alternatives considered

### Rules in core-document, applied as Move and Rotate edits

This keeps the edit format, but a turn about a model's middle is not a `Rotate`, which turns it
about its centre of mass. The command line would still lose the turns clearing finds.

### The window applies the edits to a document of its scene

One path in name, but the scene would be turned into a project and back on every button, its
supports, plugs and selection carried across. The window does every other core edit by calling
the core function over its own data, and a trait keeps that pattern with one logic.

### Keep the file's coordinates on the command line

A script that names plate points from its own model file keeps working. But it gives the window
and the command line two outcomes for the same model, which `CLAUDE.md` forbids.

### The option that won, and what it costs

Scripts that pass plate points read from their own files must read them from the report
instead. A model too big for the plate is set aside past it, as in the window, rather than
sliced where it hangs off.
