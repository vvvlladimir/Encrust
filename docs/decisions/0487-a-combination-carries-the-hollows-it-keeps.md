# 0487. Carry the cavities of hollow models into what a combination makes

- **Status:** Proposed
- **Date:** 2026-12-12

## Context

Combine (union, difference, intersection) joined the models' outsides alone. A hollow model
lost its cavity and with it its blockers, holes and channels, in the window and on the command
line alike. ADR 0486 keeps a cavity under a relief or a label. A combination remakes the
outside in the same way, but it takes several models, and each may carry its own cavity.

## Decision

The result prints what the models printed, combined: `core_volume::combined_shell` runs the
same boolean exactly over each kept model's shell (outside less cavity, with infill). The
others are read as solids. The outside is still the combination of the outsides. Faces of the
result that lie on that outside are its own. The others bound the inside, so a wall standing
in another model's cavity stays as it was.

- A union and an intersection keep every model's cavity. A difference keeps only the first
  model's; the others cut by their outsides (`Boolean::keeps`).
- The blockers, holes and channels of the kept models are carried onto the result. It keeps
  the own hollow numbers of the first kept hollow model.
- A mould, an open floor or a model resized since it was hollowed is hollowed again, as in
  ADR 0486, by the shared `core_document::hollow::walled`.
- Where the outside was sampled, or the engine refuses a shell, the cavities are appended to
  the outside and print by the winding rule.

`core_document::combined_hollow` is the one call for the edit, the command line and the
window's worker thread. The report says whether the cavity was kept or cut again.

## Consequences

No field is built for a hollow combination. A cut through a cavity opens it as a drilled
hole does. Overlapping hollow models print with each one's wall inside the other's cavity.
Each chamber this leaves needs its own way out, and the drainage check names the ones that
are trapped. A combination is read twice by the engine: once for the outside and once for
the shells. A combination that lands on a model hollowed meanwhile is dropped.

## Alternatives considered

### Hollow the result again with the first model's numbers

This gives one cavity and an even wall, with no chambers left inside. It lost because it
moves every cavity the user cut and builds a field over the whole result.

### The option that won, and what it costs

Walls inside a joined cavity stay, so a union of overlapping hollow models can trap resin
until the user drills each chamber. The exact cut runs twice. A sampled combination keeps
its cavities only by the winding rule, so the view still draws a skin where they cross.
