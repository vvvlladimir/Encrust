# 0480. Size and place a joint by what holds, and pull a curved seam the way it comes apart

- **Status:** Proposed; amended by 0481: a short peg tried last; by 0484: 5 % may face against the way, not 2 %
- **Date:** 2026-12-03

## Context

A figure cut into parts (ADR 0472) left many seams with no joint, and small pegs on the ones it
joined. `joint-lab` on three figures of 1–1.5 million faces, frustum pegs sized from the face:

- 6 of 16 seams of one figure were `NotRelief`. A loop's cap is a smooth sheet. ADR 0471 pulls
  it apart along the loop's normal, and 2–18 % of such a sheet faces against that way. Most of
  these seams still come apart along a way a few degrees off it.
- A peg sized from the face was as wide as the radius of the widest circle its face holds, and
  never wider than 6 mm. A frustum was as tall as it was wide, a pin 1.5 times as long. The
  socket was sounded as a cylinder as wide as its mouth. A tapered socket narrows as it goes
  in, so in a bending limb its walls' rays left the side early and the peg came out shorter.
- The single spot went where the face is widest, with no regard to how deep either half is
  there.
- Each read rebuilt the `Bvh` of the piece it was cut from, 60–70 % of a read's time.

## Decision

- **The way apart.** `Seam::curved` keeps the way it is given where the seam comes apart along
  it. Otherwise it takes the middle of the narrowest cone round the seam's normals, all but 1 %
  of its area, by Bădoiu and Clarkson's walk (96 steps). Then it turns that way toward the
  faces still against it, 1.5° a step, for at most 16 steps. The way is turned onto the side
  of the one given and refused nearer square than a cosine of 0.1. The test of a way is 0471's:
  all but 2 % of the area faces along it, either way.
- **Sized from the face.** A peg is 0.6 of the widest circle its face holds, kept within
  1.5–12 mm. A pin or a dowel asks twice its width in length, a frustum 1.5 times, as far as its
  tip allows. Sounding still shortens it, to no less than half.
- **Tapered sockets.** The rays round a socket lean in by its taper, so they run along its wall.
- **Where it holds.** A single fixing goes where it is built longest, in 0.25 mm steps, then
  where the face is widest.
- **Read once.** `Joinable` keeps the probes of what prints and of its outside, so a cut asked
  one joint after another sounds the same `Bvh`. The window reads each cut on its own thread.
- **Told.** `Spot::size_mm` gives each fixing's diameter and length as built. The window shows
  it under *Size from the face*.

## Consequences

On the same three figures: 13 of 16 seams take a joint instead of 9. The arm of the first
figure takes a 5.5 × 5.8 mm frustum instead of about 5 × 5. A read asked again takes
0.001–0.07 s instead of 0.05–0.3 s. The faces left bare are under 3.3 mm across, or folded seams.

A peg sized from the face is larger, so a shallow half refuses it more often and the size steps
down 0.5 mm at a time until it fits. A seam taken at a new way puts its fixings at a slant to
the loop. The report's `joint.spots` gains `size_mm`. Reopen this if `joint-lab` shows a figure
whose seams fail at the 2 % test with a way the cone does not find.

## Alternatives considered

### Accept more of a seam facing the wrong way

Raising 0471's 2 % would accept the folded seams too. Their fixings would jam where the seam
doubles over.

### The mean of the seam's normals

The mean of a cap's normals is set by its loop alone, whatever the cap's shape, and it is the
way 0471 already tried.

### The option that won, and what it costs

The cone walk selects among the seam's normals at each step: 96 linear selections of a few
thousand normals, some milliseconds a seam. A larger peg needs more depth, so a thin part may keep a narrower peg than
before.
