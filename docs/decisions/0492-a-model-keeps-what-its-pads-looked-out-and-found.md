# 0492. Keep what a model's pads looked out and found, beside its clearance answers

- **Status:** Proposed
- **Date:** 2026-12-13

## Context

ADR 0342 keeps each beam's clearance answer between growths, so adding one support grows
the forest again for little. A model standing on or near the plate gained nothing from it:
there a growth spends nearly all its time asking whether a pad stands clear of the part
beside it, up to 25 places tried a column, each looked round by a ray in 48 directions at
three heights, and none of that was kept. On the bench's 40 mm ball standing on the plate,
growing again with one tip added took 148 ms, the same as growing from nothing.

## Decision

**`Clearances` keeps pads too.** Whether a pad stands clear, and how far it reaches in each
sector, are kept under its base's bits, its radius, its height and its clearance, beside the
beam answers, in the same shards, forgotten with them when the surface or placement changes.
A shard keeps at most 7 168 pads' answers and 1 792 reaches, about 7 MB in all. Every bound,
0342's beams' too, is 7/8 of a power of two: one more doubles its table, which put the
beams at 39 MB, not the 20 MB 0342 states.

A pad is looked round in 32 directions, not 48: the edge two sectors share is looked along
once and read by both.

## Consequences

On the ball standing on the plate, growing again with one tip added fell from 148 ms to
5.8 ms and growing from nothing from 148 ms to 118 ms; the crowded balls grow again 15 per
cent faster. The forests are the ones before, tip for tip and to the cubic micron. A shared
edge was looked along twice at angles a bit apart, now once, so a ray that grazes the part
exactly there may answer otherwise. Reopen if the bound is outgrown on a real plate.

## Alternatives considered

### Ask first whether any face is near the pad

One query for the faces within the pad's reach, skipping the rays when there are none. A
pad on the plate is nearly always beside the part, so the query only added work: 4.4 times
slower on the ball standing on the plate.

### The option that won, and what it costs

The answers cost memory for as long as the model lives, and a pad is kept by its exact base,
so a pad moved by a rounding's worth is looked round again.
