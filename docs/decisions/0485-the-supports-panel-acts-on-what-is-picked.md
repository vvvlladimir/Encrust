# 0485. The Supports panel acts on what is picked, never on the plate unasked

- **Status:** Proposed
- **Date:** 2026-12-11

## Context

ADR 0101 lets a tool work on the whole plate when nothing is picked. In the Supports panel
that read as a fault (#287): with supports on one of two models and nothing picked, Grow read
**Grow them again** and the bin was live, so the bare model looked supported. A click on a
model in the Supports tool picked nothing while the selection was empty, so a user who
"switched" to the second model was still looking at the plate's total.

## Decision

The Supports panel counts, grows, fills and removes for `Scene::picked_targets`: the
selection as `targets` keeps it, and nothing when nothing is picked. With nothing picked,
Grow is greyed out and says on hover that a model must be picked; the bin, Fill, Clear
painted and the cavity's button have nothing to act on. The preset's list counts each
group's supports on the picked models alone, under *On the picked models*; a group's bin
empties it there, and drops the group only when no other model holds it. A click on a model
in the Supports tool picks it while nothing is picked; a click on a support stays the
support's. The whole plate is one Cmd-A away. Every other tool keeps 0101. The command line
and the autopilot are untouched: they name their models.

## Consequences

What the panel shows is always about the model the user is looking at. Growing a full plate
takes one more key press. A tool that later wants the same rule takes `picked_targets`.

## Alternatives considered

### Keep 0101 and print the scope under Grow

The count stays correct by 0101, and `Scene::scope` already words it. It lost because the
fault was the meaning, not the wording: a model without supports must not read as supported.

### The option that won, and what it costs

Supports no longer follows the rule every other tool follows, so the panel behaves unlike
Hollow or Drain with nothing picked.
