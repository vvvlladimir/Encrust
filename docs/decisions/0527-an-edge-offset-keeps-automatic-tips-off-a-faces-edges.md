# 0527. Keep automatic tips off a face's edges by an offset that narrow places give up

- **Status:** Accepted
- **Date:** 2026-12-26

## Context

Placement keeps a contact in from its layer's outline by the head's radius and one 0.1 mm cell,
which puts the whole tip on the face and leaves about that cell beside it. An edge or corner that
close chips when the support comes off (issue 347), and no setting moved it.

The outline is also where a ledge lifts and the peel starts, so contacts go there first. An
offset works against that, and a piece narrower than it has nowhere to stand a tip at all.

## Decision

- **`edge_offset_mm`** on a support profile and on an automatic one adds to the inset. It is 0
  unless stated, which places as before, and moves no support placed by hand.
- It is refused past **half the spacing the density makes**, so a rim is never further from its
  first row of supports than those stand from each other.
- **Narrow places give it up in quarters**, ending at the inset there was. What the least inset
  cannot hold is sampled on its own cells, as before.
- Three supports that steady a part give up no more than an eighth of its width, or they would
  stand too close together to steady it.
- An automatic profile's offset counts from its widest tip, since a contact is placed before its
  size is known.
- A support that strengthening or firming adds prefers a seat clear of the edge and takes one
  beside it where there is no other. A low point, an island found on the fine grid and a contact
  moved to room for its head pass the offset over.
- The project format stays 10, which no release has written yet, and so does its `min_reader`.

## Consequences

Edges come away cleaner at the cost of a rim held from further in. At large offsets small islands
stand on fewer supports, which strengthening makes up for where a tip carries too much. A release
before this one refuses a profile file that states the offset.

Reopen if prints lift at corners under an offset the limit allows, or if tips in narrow places
still chip edges a finer step would have cleared.

## Alternatives considered

### Raise the inset alone

One number and no new code, but a strip narrower than it falls through to sampling on its own
cells, right up to its edge: worse there than no offset.

### Stand each narrow piece on its middle line

As far in as can be, but it needs a distance field for every piece of every layer, for at most a
quarter of the offset.

### The option that won, and what it costs

Up to four more shrinks of a layer that has something to hold, and only with an offset set. A tip in a
narrow place may stand a quarter of the offset nearer the edge than it had to.
