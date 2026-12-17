# 0503. Draw the supports whole, as their tips or as their contacts, and tips from under the plate

- **Status:** Proposed
- **Date:** 2026-12-17

## Context

Seen from under the plate, the supports stand between the eye and the model's underside, which
is what a person turns the view over to look at (discussion #317). Where each support touches
and which way it leaves is what is read there; the trunks, branches and feet below are not.
On a dense model the whole supports also hide each other from above.

The column meshes weld every part of a support into one mesh per group, so the heads cannot be
picked out of them on the drawing thread.

## Decision

The view tools carry one square stepping the supports through Whole, Tips and Contacts; the
View menu offers the same three. It is a view only: `ViewOptions`, never the project, the file
or the command line.

- **Whole:** as they print, raft included; from under the plate, drawn as Tips.
- **Tips:** each head alone, from its contact one `[top]` length toward the node it hangs
  from, in its group's tint; no raft. A small pillar is drawn whole: both its ends touch the
  model, and a head cut to its short strut reads as a stub.
- **Contacts:** a ball the contact's own width on each contact and a thin line from it
  out to the neck, from above and under the plate alike; a small pillar has a ball of its own
  width at each end and the line between them.

`core-supports` meshes the heads, the balls and the lines (`mesh_tips`) beside the column
meshes in `ShadedSupports::of`, one per group, so they are built off the drawing thread and
follow a move the way the columns do. The pointer aims at what is drawn and no more
(`in_tips`, `in_contacts`): a head down to its neck, nothing of a hidden model, nor of a
hidden group, a head going with its own (`group_of`); a hidden model hides nothing behind it.

## Consequences

- Turning the view under the plate shows where the model is held without the scaffolding.
- Every support rebuild meshes the tips too: work and memory grow with the tip count, a
  small share of the columns' own.
- A head is drawn along its first strut, not refitted to the face it bites: the bite and a
  pin past a leaning face are left out.
- Reopen if a person needs the supports gone, or faded, rather than reduced.

## Alternatives considered

### Hidden and see-through supports, faded over a model's box from under the plate

The first draft: a box test in the shader faded the supports standing in front of a model.
It needed 32 boxes in the uniform, a third meaning in the overhang slot and a blended pass,
and read wrong near the silhouette; the tips say the same with none of it.

### Cutting the heads out of the column meshes in the window

No mesh marks where a head ends; the window would redo what the mesher knows.

### Tips meshed apart, and what it costs

One more mesh pass per rebuild and three more meshes per group held while drawn.
