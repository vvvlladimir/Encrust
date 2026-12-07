# 0483. Give a loop to cut into parts its own joint, and write out the loops found

- **Status:** Proposed
- **Date:** 2026-12-05

## Context

The window's Parts mode gives the selected cut a joint of its own and places its fixings by
hand (`Edit::Parts::own_joints`). The command line reached that only through `--edits`; its
`--parts-loops` file held rings alone, `--parts` could not say which loops it found, and a chat
client could send neither (rule 9 of `.claude/rules/architecture.md`). A client's flags are
kept with its job, so they cannot name a file only the run holds.

## Decision

- A loop of `--parts-loops` is its rings, as before, or `{"rings": [...], "joints": {...}}`,
  `joints` the `Joints` of `--edits`, plate mm; its fit is the resin's, whatever it says.
- `--parts-loops` takes the JSON list itself as well as a file holding it: a value starting
  with `[` is the list.
- `--parts-loops-out FILE` writes the loops `--parts` finds, through
  `core_document::loops_of`, in that form, and cuts along them as written.
- The MCP `parts` takes `loops`, each with `points_mm` and an `own_joint` of the joint fields,
  and sends them as `--parts-loops` with the JSON on the line.
- `Report::Parts::loops` holds the line each loop was cut along; the JSON report gives them
  as `parts_cut.loops`, `loop_number` and `points_mm`, on the cut's first part alone, so a
  chat client sees the loops `--parts` found and gives them back with their joints.

## Consequences

- Everything the Parts mode asks reaches the command line and a chat client by the same
  `Edit::Parts`.
- A run's flags may carry a long JSON list; a figure's loops are a few thousand points.
- A file whose name starts with `[` cannot be given to `--parts-loops`.

## Alternatives considered

### A joint per loop by its place, in a flag of its own

Simpler to type, but the loops `--parts` finds would stay unseen, so a joint would be given
blind; and the fixings put by hand need the loop's points to be placed on.

### Loops and their joints in one JSON form, and what it costs

A second spelling of a joint (the `Joints` of `--edits`) beside the joint flags, and a flag
that reads either a path or its contents.
