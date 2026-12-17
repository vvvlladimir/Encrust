# 0506. Keep each model with its holes taken out in the project, as a cache

- **Status:** Proposed
- **Date:** 2026-12-17

## Context

A `.encrust` holds a model, its shell and its holes as numbers (ADR 0191). Opening it takes
every hole out of the model again with the engine (ADR 0322): seconds on a dense model,
before the user can work, for a result the file could have held. Asked in discussion #321.
Dropping the source model and keeping only the result was weighed and rejected: a hole could
no longer be taken back, nor a model hollowed again. ADR 0505 makes a second mesh cheap.

## Decision

- `ModelMeshes::drilled` is what prints with its cuts taken out, written as
  `models/<n>/drilled.mesh`, and `ObjectHollowState::drilled` says what it was cut from:
  `made_of`, the SHA-256 of the mesh it was cut out of and of the cuts, and its cavity faces.
- `hollow_of`, the one restore the window, the command line and the agents share, hands it to
  the model as drilled where `made_of` matches; otherwise the cuts are taken out as before.
- It is a cache: missing or damaged, it is cut again, never refused. `digest` leaves it out,
  so a cut landing after a save is no unsaved edit.
- The window writes it whenever it has the model drilled; the command line keeps one read
  through its edits, as `made_of` guards it, and drills only to print.
- Format 9 is unreleased, so the new field joins it, as ADR 0505's blob does.

## Consequences

- A project the window saved opens with nothing to cut, in the window and on the command line.
- A file grows by one packed mesh for each model with holes.
- `hollow_of` hashes the printed mesh and the cuts where a drilled model was kept: some tens
  of milliseconds a million faces, on every restore of such a model.
- Reopen if a hash on each restore shows in a profile: key it once per read instead.

## Alternatives considered

### Only the finished model

Smallest, but a hole could not be taken back or moved, a model not hollowed again, and the
plugs and the drainage check would not know where the holes are.

### The finished model and patches of the source it lost

Small too, but every seam where a patch goes back must close exactly; fragile for what a
cache does.

### The option that won, and what it costs

The source and the result both stand in the file: a model with holes takes some 1.2 to 1.6
times the room it did before ADR 0505.
