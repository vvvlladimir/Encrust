# 0502. Ask the meeting search only what changed, a place at a time, on half the cores

- **Status:** Accepted
- **Date:** 2026-12-16

## Context

After ADR 0501 a frame no longer pays for the seam, but each search still did. 29 balls of
62 000 faces standing on each other (406 pairs) took 1.19 s on all cores but one, and every
model let go of searched all 406 pairs again. 58 % of that was the depth test of ADR 0472,
asked of each of 639 360 crossings; the inside of one mesh was read once for every body
standing it. On 8 cores the search took 7 threads, the 70 to 90 % of issue #314.

## Decision

**The depth test is asked a cell at a time.** The crossings of a pair are grouped by the
cell 1 mm wide (`ONE_PLACE_MM`) holding their seam's midpoint; a cell is kept whole once one of
its crossings shares room, and dropped once none does. Crossings in one plane are still
asked one by one. A pair meets in the places it did, to the cell; a cell is the unit a
place is already built of.

**One mesh is read for its inside once**, shared by every body standing it.

**`core_plate::Known` holds what each pair of bodies was found to do**, by a key the caller
gives each body for its mesh and placement. `crossings_until` asks only the pairs it does
not hold and answers with the `Known` for the next search; `crossings` holds nothing. The
window keys a body by its mesh's address and its placement, and keeps the meshes of the last
search so no new mesh takes an address a key names.

**The window's search runs on a pool of half the cores**, built once and kept, so drawing
and the jobs the user asked for keep the rest.

## Consequences

On that plate a whole search takes 0.54 s and one moved ball 52 ms (criterion,
`crossings/29-overlapping` and `-one-moved`), with seams and places as before. A first search
on half the cores takes 0.77 s, against 1.43 s on seven. A crossing that only touches,
within 1 mm of one sharing room, is drawn with it. A key reused for another mesh or
placement answers stale: the caller owns that promise.

## Alternatives considered

### The first crossings of each pair, the rest not asked

Places would come from part of the seam: a press would fly to fewer places, and a short
overlap among long contact could be missed.

### Every n-th crossing asked

The kept pieces stand further apart than a place joins, so one place breaks into many.

### Lowering the threads' priority

It wants a new dependency for each system, while half the cores already leave the window
room.

### The option that won, and what it costs

A cache the window must key truthfully and keep alive, and a first search slower on half the
cores than it could be on all.
