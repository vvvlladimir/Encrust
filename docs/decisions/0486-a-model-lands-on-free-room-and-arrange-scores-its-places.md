# 0486. Land a model on free room, keep the plugs laid, and let Arrange score its places

- **Status:** Proposed
- **Date:** 2026-12-11

## Context

Each path that put a model on the plate had its own rule (#295). Import stood it in the middle of
the plate, over whatever stood there. A printer change put every model back in the middle, so a
plate laid out by hand ended up as a heap. Duplicate stood the copy one width to the right, even
past the plate's edge. Plugs and Move to free space looked for room by bounding boxes, which never
let a model nest into another's concave side. Arrange (ADR 0088) took the first free cell from the
corner, and kept supports clear of supports (ADR 0256), though supports of two models may stand
among each other. Adding one hole cut every plug again and laid them all back in a row, undoing
an Arrange.

Both run on the drawing thread when pressed, so the cost must stay well under a frame.

## Decision

- A footprint keeps the model and its supports and raft on two masks. A model keeps the
  clearance from every model and every support; supports keep it only from models, and may
  overlap supports.
- `core_plate::place` stands the models it is asked to move among the rest, which stay. A model
  that is clear where it stands stays there, in the margin or not. Any other goes to the free
  cell nearest it, searched ring by ring outwards and stopping once no nearer ring can win: first
  inside the 2 mm margin, then flush with the edge. A model with no room stays where it was, and
  Check names it. Nothing else on the plate moves.
- Import, Duplicate, a mirrored copy, a printer change (only the models the new plate no longer
  holds, on every plate of the project), plugs and Move to free space all go through `place`.
  The command line's clearing goes through it too. Move to free space still packs the whole
  plate when one of its models finds no room, as ADR 0418 has it. The other paths never do,
  since nobody asked for that.
- In the window, a change to a model's holes cuts only the plugs it changes. A plug laid before
  is kept, where it stands and renumbered after its hole, when its hole, the wall and the gap
  are the same and so are the earlier holes reaching it, since those are what it is cut from
  (`core_volume::plugs_kept`). The command line lays plugs once and cuts them all.
- Arrange packs the models largest first, as before. For each model it tries the model as it
  stands and turned a quarter about the vertical. In every row it takes the leftmost free cell,
  and it keeps the cell that leaves the smallest pile, then the lowest row, then the leftmost
  column. Rows above the pile are tried only while nothing lower fits. A quarter turn about the
  vertical keeps every overhang, so the supports regrow where they stood on the model.

## Consequences

- A plate laid out by hand survives a printer change, and a new model lands beside the others
  rather than on them.
- On 30 random boxes, the pile chooser fits more of them than first-fit in 5 of 10 runs and
  fewer in 1. With `Mask::hits` no longer allocating, it runs in 5 to 11 ms where first-fit took
  10 to 25 ms. The kept benchmark for eight stars went from 0.89 to 0.66 ms, and one plug among
  400 models is placed in 3.3 ms.
- Arrange may now turn a model a quarter. The status line counts only the turns made to fit
  the plate.
- The loose dowels of a cut are still laid in a row beside the lower half. The cut edit does not
  carry the plate's area, so they are not placed yet.
- Reopen if a plate of hundreds of parts makes a placement cost more than a frame.

## Alternatives considered

### No-fit polygons

They are exact and the usual choice, but they need polygon booleans, which the workspace has
none of (ADR 0088).

### A search over orders and every turn

A metaheuristic finds better piles, but it costs many full packings per press. A tighter pile
is not worth a stall.

### The option that won, and what it costs

A footprint is accurate to a cell, 1 mm, and a model kept where it stands is tested at the
nearest cell, up to half a cell off, which the clearance covers. Only two of the four quarter
turns are tried, and the pile is scored by its box alone, so a pile with a wide gap inside it
scores no worse than a tight one.
