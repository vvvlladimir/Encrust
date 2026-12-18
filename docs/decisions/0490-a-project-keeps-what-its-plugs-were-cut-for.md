# 0490. Keep what a model's plugs were cut for in the project, and keep them in the core

- **Status:** Accepted
- **Date:** 2026-12-12

## Context

ADR 0488 kept the plugs that still hold when a model's holes change, but only in the window:
`encrust-app/src/drain/plugs/kept.rs` compared the holes, wall and gap the plugs were last cut
for with those asked now, and that record lived in the window's scene alone. A `Plugs` edit on
the document, which the command line, the recipe runner and the agents' server apply, threw
every plug away and cut them all again. The same edit gave two outcomes, which `CLAUDE.md`
forbids. The document could not do better, because the project did not say what its plugs
were cut for.

## Decision

- `ObjectState` gains `plugs_laid`: the holes, wall and gap, in the model's own space, its
  plugs were last cut for (`core_engine::project::PlugsLaid`). It is written only when known;
  a file without it reads as unknown, and the next `Plugs` edit cuts every plug again. The
  manifest version stays 7, as an absent field reads as before.
- `core_document::plugs_asked` says what a model asks for now, and `plugs_holding` which
  standing plug answers each hole, by `core_volume::plugs_kept`. `lay_plugs` keeps a plug that
  still holds where it stands, renumbered after its hole, takes off the rest, lays those cut
  again on free room of the model's own plate, and records what they were cut for.
- Both doors call these on a `PlugsPlate`, the trait of what holds the plugs, as ADR 0489 does
  for placing: the document for the `Plugs` edit, the window's scene for its background cut.
- The window writes its record into the project it saves and opens a project as before: the
  plugs standing are the ones it has (ADR 0313).
- A copy of a model has no record, as it has no plugs.

## Consequences

- Adding a hole on the command line or through an agent keeps the plugs placed by hand, as
  in the window. `Report::Plugged.plugs` counts every plug the model has afterwards, kept or cut.
- A project saved before this cuts every plug again on its next `Plugs` edit, once.
- The window still keeps its record for its background cut. Reopen if a third door needs it.

## Alternatives considered

### Read the holes back off the plug meshes

No record is needed, but which hole a mesh came from, and through which earlier holes, cannot
be told reliably from its shape.

### Leave plug keeping to the window

No format change, but the command line and the agents keep a different rule from the window.

### The option that won, and what it costs

The project file carries a copy of each model's holes, a few hundred bytes a model. That copy
can disagree with `hollow.drains` once a file is edited by hand. Then the plugs are cut again,
never kept wrong.
