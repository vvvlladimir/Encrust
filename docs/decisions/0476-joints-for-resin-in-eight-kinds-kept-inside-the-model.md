# 0476. Join a cut as cured resin needs: eight kinds, placed by hand, sized by what holds, kept inside

- **Status:** Proposed
- **Date:** 2026-12-03

## Context

ADR 0306 gave a cut four kinds of joint. A resin pin breaks in a thin limb where a brass rod
holds; a straight peg has to be guided in; one round peg lets the halves turn; a flat part
wants to slide on and a head to move. Every fixing stood where the spread put it, on a detail
if that was widest, and the clearance ignored the resin, though drain plugs do not (ADR 0313).
A socket was sounded at its rim alone, so its wall could vanish at its floor; a key on a flat
cut was not sounded, and a dovetail's groove ran out of the model. On three figures a peg
sized from the face was small (at most 6 mm, as tall as wide), and 32 of 92 seams of figures
cut into parts were bare, their faces 2–4 mm across.

## Decision

- **Kinds.** `JointKind` gains `Frustum`, `Rod`, `Dovetail` and `Ball`; pins, dowels and frusta
  take a `Profile`, round, D, hexagon, square or triangle, the socket standing the clearance off
  the peg's sides. A snap, a thread and a T-slot stay out: cured resin cracks, or a kind here
  does the same with no overhang.
- **Flipped.** `Joints::flipped` hands what stands on the lower half to the upper; the seam is
  read turned over, so no kind knows of it.
- **By hand.** `Joints::at` places each fixing in the cut model's space; empty, they are spread.
  `Fit::spots` says what became of each, a `Refusal` where it cannot stand, and `Spot::size_mm`
  its diameter and length as built.
- **The resin.** A front end hands `Drift`, what the resin's offsets open a fit by while its
  compensation is off; it is taken off the 0.1 mm clearance drawn.
- **Sized from the face.** A peg is 0.6 of the widest circle its face holds, within 1.5–12 mm;
  a pin or dowel asks twice its width in length, a frustum 1.5 times. Too deep, it steps down
  0.5 mm, and at 1.5 mm is tried once more as long as it is wide before the face is left bare.
- **Where it holds.** A single fixing goes where it is built longest, then where the face is
  widest. `Joinable` keeps the probes of what prints, so a seam asked again reads no new `Bvh`.
- **Inside.** Every fixing keeps its wall as far down as its socket goes, the rays leaning in by
  a socket's taper; a key keeps to where both halves are deep enough. A dovetail's groove is
  closed 0.8 mm inside one end and open at the other, tried shallower, then refused.
- **Refused by name.** `JointError` gains `NotFlat`, `NoTip`, `NoGrip` and `OutOfRange`.

No gauge, no depth for glue and no lists of parts sold: a socket is as deep as what goes in
and the clearance. Every field added has a serde default, and an older project's `glue_mm` is
read and ignored. How each kind is sized and built: `docs/design/joints.md`.

## Consequences

- The window, the command line and an agent set all of it through one `Joints::asked`.
- On three figures the arm takes a 5.5 × 5.8 mm frustum instead of about 5 × 5; a read asked
  again takes 0.001–0.07 s instead of 0.05–0.3 s. A thin part may keep a narrower peg.
- A fixing may stand further in, be shorter or be refused where it went in before, and `Fit`
  says so before the cut. A dovetail slides on from one end; a ball's tilt cuts the face away.
- Sounding is by rays at most 0.8 mm apart, 0.4 mm for a dovetail; a narrower hole can be
  missed. Reopen if one is, or when a key or a dovetail has to be placed by hand.

## Alternatives considered

### A trait for each kind

Five of the eight differ in two bodies and a depth, and share the placing, the sounding and the
search for what fits; a trait would spread those over eight files to save two matches.

### A gauge of five pairs of blocks, printed to fit the clearance

It printed the very joint the cut builds, but took `core-samples` onto `core-joint` and a panel
past what a person sets; the resin's own offsets already say the same.

### The clearance kept in the resin's profile

One number for every joint, but the fit gauge's offsets say the same; two numbers drift apart.

### Measuring the distance from the socket to the surface

Exact against a hole from any side, but the length that fits has to be searched for at every
spot and size; rays give it at once.

### The option that won, and what it costs

`Joints` grows to eight kinds' numbers and is no longer `Copy`, so a clone at each hand-on. A
socket's walls are read square to the cut, so one in a steep cone may go a little less deep.
