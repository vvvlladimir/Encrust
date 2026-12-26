# 0529. A repair keeps the supports whose surface it leaves

- **Status:** Proposed
- **Date:** 2026-12-25

## Context

A repair replaced the mesh and took every support with it, as everything indexed by the old
surface has to go. Supports are not: a contact and a frozen tree are positions in the model's own
space. Closing one hole in the top of a cube took off the 40 supports under it (#351), work a
user may have done by hand, though the surface they touch had not moved.

## Decision

**A support stays where the mended surface still passes within 0.05 mm, measured on the plate, of
the point where it met the old one.** `ModelSupports::resurfaced` in `core-supports` decides it
for the window, the command line and the server alike, for Repair and for changes by hand.

- The old surface is the printed one, so a support in a cavity goes with the cavity.
- A contact that lost its surface goes and is counted, not regrown: it would end in the air or
  inside the model.
- Grown trees always grow again, against the new mesh.
- A frozen tree stays as shaped, unless the new surface runs into it where the old did not, or
  its foot stood on surface that is gone; then its tips go back to growth, and are counted.
- The raft's lift, the holes in it and the resin the supports were made on stay with them; a
  model left bare, or bare already but still up, comes down by the raft
  (`core_document::carry_supports`, for the window and the document). Painted patches name faces of the old mesh and go, as before.

A relief, a cut and a label keep taking the supports off.

## Consequences

A repair that changes nothing under the supports leaves the print as it was. 0.05 mm is under
the depth a tip reaches into the model and over what the default seam tolerance bends a face by;
a seam tolerance set far wider can cost supports beside the seam.

## Alternatives considered

### Keep a support where the old contact lies on the new surface

Needs no old surface, but a tip placed or imported a little off the surface would go in a repair
that touched nothing near it.

### Regrow a support whose surface is gone

Growth keeps a contact put under a face on purpose (ADR 0323, 0329), so it would stand a support
to the place where the surface was.

### Compare faces of the two meshes

Exact, but a repair renumbers and splits faces, and a wrap makes all of them anew.
