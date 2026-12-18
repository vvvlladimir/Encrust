# 0507. Keep the lift asked for a model in the project, and lift by one edit

- **Status:** Proposed
- **Date:** 2026-12-17

## Context

The window's Lift row stands a model a typed height over its raft and keeps that height on
the model: auto-orient lifts a pose on supports by it instead of the support profile's
lift. The height lived in the window's scene alone. A saved project kept where the model
stood but not the height asked, so after opening it the next orient fell back to the
profile's lift. The command line's `--lift` was a plain `move`, so a project it wrote kept
nothing either, and an orient by the document read only the height its own edit named.

## Decision

- `ObjectState::lift_mm` is the height asked, mm, written when there is one. The window
  saves and restores it with the model.
- `Edit::Lift { object, lift_mm }` stands a model that high over its raft by
  `core_document::lifted_to` and keeps the height, nought forgetting it. `--lift` is that
  edit, and the window's link carries it out by the Lift row's own call.
- An orient by the document lifts by the height its edit names, else by the one the model
  keeps, as the window's does.
- Format 9 is unreleased, so the field joins it, as ADR 0505 and 0506 do.

## Consequences

- A model lifted by hand, in the window or on the command line, keeps that lift through a
  save, an open and a later orient.
- A file without the field asks no lift, as before.
- One more edit kind for agents and `--edits` files.

## Alternatives considered

### Keep `--lift` a move and record the height beside it

Smaller, but the command line would set a field no edit names, and an agent replaying the
edits would lose it: the same plate by two routes.

### The option that won, and what it costs

A new edit kind every front end must place, and a manifest field the window and the
document both keep in step.
