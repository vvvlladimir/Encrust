# 0486. Keep a hollow under a relief or a label, and cut it again only past half the wall

- **Status:** Proposed
- **Date:** 2026-12-12

## Context

A relief and a label remake a model's outside. A hollowed model then lost its hollow (#288).
A label replaced the model with a solid one in the window and on the command line. The
window's relief pressed a solid model, then ran the Hollow tool again as a second job. The
command line cut the cavity again in the same edit. Cutting a cavity again builds a distance
field over the whole model, which is most of what hollowing costs.

A hollow is the model with its cavity appended wound inward (ADR 0059). The cavity stands a
wall under the old outside. A detail added to the outside leaves the cavity where it is. A
detail sunk into the outside makes the wall under it thinner by its depth.

## Decision

`core_volume::kept_under` carries the cavity and infill of a built shell under the new
outside, moved by the placement the edit pressed into the mesh. It samples the new outside,
corners and splits of wide faces at an eighth of the wall, against the cavity's `Bvh`, and
reports the thinnest wall in plate millimetres. It keeps the cavity unless one of these holds:

- the remaining wall is under `KEPT_WALL_SHARE`, half the wall asked for, counting what the
  sampling can miss;
- the hollow is a mould or has an open floor, whose shell is not the outside with the cavity
  appended;
- the move changes the lengths on the plate.

In those cases the cavity is cut again as before. `core_document::rehollowed` is the one call
that relief and label both use, in the edit, on the command line and on the window's worker
threads. Its blockers, holes, channels and the model's own hollow numbers come along with it.
The edit's report says whether the cavity was kept, and how thin the wall became, or that it
was cut again. The window shows this as a note under the stage notice.

## Consequences

Text, and a raised or shallow relief, on a hollow model keeps the cavity and never builds a
field. A sunk detail leaves a thinner wall under itself, and that wall is reported rather than
restored. The window no longer runs a second hollowing job after a press, so undo sees a
single change. A press or a stamp that lands on a model hollowed meanwhile is dropped, as a
resized one already is. Reopen this if thin walls under text are printed and break: then the
share rises, or the cavity is dented locally.

## Alternatives considered

### Always cut the cavity again

Every edit leaves the wall exactly as asked. It lost because almost every relief sinks at
least part of the surface, so every press would pay for a full field.

### Keep the cavity only where the wall stays whole

This is exact and simple, but any sunk detail sends the model back to a full cut, so the
saving goes in the common case.

### Dent the cavity locally

The field would be rebuilt only around the detail, and the dent subtracted from the cavity by
a boolean. The wall would stay exact at the cost of the region the detail covers. It lost for
now on risk: stitching a local mesh into a cavity extracted from the whole lattice is fragile,
and a texture over the whole model gains nothing from it.

### The option that won, and what it costs

A wall under sunk text can be as thin as half the one asked for, and the user learns this from
a note, not from the wall. Sampling costs one bounded `Bvh` query per vertex of the new outside
and per split of a wide face. That is far below building a field, but not free on a relief
of millions of faces.
