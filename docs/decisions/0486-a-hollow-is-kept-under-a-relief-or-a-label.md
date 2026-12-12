# 0486. Keep a hollow as it was cut under a relief or a label

- **Status:** Proposed
- **Date:** 2026-12-12

## Context

A relief and a label remake a model's outside. A hollowed model then lost its hollow (#288).
A label replaced the model with a solid one in the window and on the command line. The
window's relief pressed a solid model, then ran the Hollow tool again as a second job. The
command line cut the cavity again in the same edit. Cutting a cavity again builds a distance
field over the whole model, which is most of what hollowing costs. It also moves the cavity
away from what the user sinks into the wall.

A hollow is the model with its cavity appended wound inward (ADR 0059). The cavity stands a
wall under the old outside. Where a detail cuts through the wall, the winding rule prints the
opening. The appended cavity, though, still stretches across the cut as a skin. The view then
shows the letters only as deep as the wall, and a drainage check reads the cavity as closed.

## Decision

The cavity is the user's once cut. `core_volume::kept_under` carries the built cavity and its
infill under the new outside, moved by the placement the edit pressed into the mesh. No wall
is measured and no field is built, however deep the relief or the text goes. Where the outside
crosses the cavity (`placed_crossings`), the shell is taken exactly as the outside less the
cavity, through `ModelRead::shell`, as a drilled hole is (ADR 0322). A cut through the wall
therefore opens the cavity with no skin across it. The cavity is cut again only where it
cannot be carried:

- a mould or an open floor, whose shell is one with the outside;
- a move that changes the lengths on the plate.

`core_document::rehollowed` is the one call that relief and label both use, in the edit, on
the command line and on the window's worker threads. The blockers, holes, channels and the
model's own hollow numbers come along with the cavity. The edit's report says whether the
cavity was kept or cut again.

## Consequences

Text and a relief on a hollow model never build a field. The wall under a sunk detail is
whatever the detail leaves of it, and that is the user's choice. A detail that cuts through
opens the cavity exactly. That costs one exact difference, paid only when the outside reaches
the cavity. Its shell no longer begins with its model byte for byte, so later drilling reads
it whole rather than reusing the model's read (ADR 0412), as an open floor already does. The
window no longer runs a second hollowing job after a press, so undo sees a single change. A
press or a stamp that lands on a model hollowed meanwhile is dropped, as a resized one
already is. A mould or an open floor still pays for a field.

## Alternatives considered

### Always cut the cavity again

Every edit would leave the wall exactly as asked. It lost because it moves the cavity under
what the user cut, and every press would pay for a full field.

### Keep the cavity while the wall keeps half of itself

This was tried first. The outside was sampled against the cavity, and the cavity was cut again
past half the wall. It lost because it takes the decision away from the user and still
re-hollows a deep cut.

### The option that won, and what it costs

Encrust no longer guards the wall under text or a relief: a cut through the wall prints as
one. Opening the cavity exactly needs the engine to read the shell; where it refuses, the
cavity stays appended. That still prints the opening by the winding rule, but the view keeps
the skin. A mould or an open floor is still cut again, because its cavity is not separate
from the outside.
