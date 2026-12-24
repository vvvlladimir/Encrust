# 0519. A setting has one range, and a point names a place on its model

- **Status:** Accepted
- **Date:** 2026-12-23

## Context

The window's fields held each number to a range of their own; the command line took any finite
one. A drain of 0 mm, a 15 mm wall on a 20 mm cube and an exposure of 1e30 s were sliced and
reported clean, a 1e30 mm size overflowed the grid it was laid on, and an infill cell of a
micron ran until it was stopped. A point far from the model snapped to its nearest corner, so
a slip in one coordinate wrote a label or stood a support somewhere nobody asked for.

## Decision

- A range a window's field and a flag share is a constant with one home: `core_edit::ranges`
  for the tools, `printer_profiles::ranges` for a resin's numbers. The field and the flag's
  parser both read it, and a plate file is held to the same.
- No number in a flag, a plate file or `--edits` is past 100 000 either side of zero, and a
  model file with a vertex that is no number, or past 10 km, is refused by its reader.
- A point naming a place on a model is refused by `core_document::nearest_on` when it lies
  outside the model's box and more than 25 mm from its surface; one with a reach of its own,
  such as a side shown, is refused only where that falls short too.
- What grows with a count has a stated most: 400 copies, 20 columns and rows, 500 characters.

A layer height keeps the wider range the command line had: a thick layer is a quick draft of a
plate, and nothing breaks on it.

## Consequences

A slip is refused where it was typed, with the range. A script that leaned on a number outside
the window's fields stops with code 2. A new field takes its range from the shared module.

## Alternatives considered

### Clamp to the range

The run would go on with a number nobody typed, against ADR 0517.

### Warn and go on

A script reads the exit code, and the file would be written.

### Refuse any point off the surface

A click lands on it, but a person or a chat client reads a point off a report or a picture and
gives it a few millimetres out.

### The option that won, and what it costs

25 mm is a judgement: a slip smaller than that still snaps.
