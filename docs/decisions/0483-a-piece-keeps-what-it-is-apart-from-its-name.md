# 0483. Keep what a piece is apart from its model's name

- **Status:** Proposed
- **Date:** 2026-12-10

## Context

A cut, a split, a part-off, the dowels of a joint and the plugs of drain holes each stand
on the plate as new objects. Each was named by writing its role into the model's name:
`crustling.stl (upper)` in the window's language, `crustling.stl dowel 1` from the command
line. The models card cuts a long name at its end, so the role was the first thing lost.
Five rows of one model then read the same.

## Decision

An object's name is the name of the model it was read from. What edits made of that model
is a list of steps beside it: `PieceRole` in `core_engine::project` is `lower`, `upper`,
`dowel n`, `part n` or `plug n`, and `ObjectState.roles` keeps them in order. A piece cut
from a piece adds its step to the list, so the upper half of a lower half is `[lower, upper]`.
`core_document::Role::Made` carries the step an edit adds. Copies, labels, the kept half of a
cut and a combination add none.

The `.encrust` manifest writes `objects[].roles`, absent when empty. A file without it reads
with no steps, its older names as written.

The window keeps the name and the steps together as `scene::ModelName`. A notice, a tooltip
or the Find palette says its `title()`: each step's existing message applied in turn,
`crustling.stl (upper) (dowel 1)`. A row of the models card draws the name without its
model file's extension, cut short first, then each step after a dot in a grey tinted by its
kind, which keep their room, with the whole title on hover. The command line names an object by
`english_title`, `crustling.stl (upper, dowel 1)`.

## Consequences

- A piece's row says what it is however long the model's name, in the language the window
  is in now rather than the one it was cut in.
- Every place that shows an object's name to a person has to ask for its title. The
  compiler holds this, since a `ModelName` is not a string.
- A sliced file is named after the model, not after the piece that happens to be first.
- Another kind of piece is a new `PieceRole` variant, its message, and its row word.

## Alternatives considered

### A field beside the full name

Keep `name` as written today and add the steps beside it, for the row alone. This changes
no other caller, but the model's name is stored twice. It is also written in the language
of the moment of the cut, so the row and the notices would disagree after a change of
language.

### Cut the name in the middle

Middle truncation keeps both ends of a name and needs no change to the file. The role
still shares its room with the name, a long name still pushes it into the ellipsis, and a
row could not set it apart in another ink.

### The option that won, and what it costs

The name is no longer one string. Each place that shows it chooses between the title, the
stem and the source, and older files keep their roles inside their names until their pieces
are cut again.
