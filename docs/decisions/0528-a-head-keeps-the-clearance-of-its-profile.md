# 0528. Keep a profile's clearance round the head too, and say where it does not fit

- **Status:** Accepted
- **Date:** 2026-12-26

## Context

ADR 0339 says a head is swept with `clearance_mm` round it. It was swept bare: a head widened by
the clearance meets the very face it holds, so every contact would have been refused. A profile's
clearance therefore held trunks and struts only. A contact 0.81 mm from a wall left 0.41 mm beside
a 0.8 mm pillar's neck at 0.6, 1.2 and 3 mm of clearance alike, and one at 0.18 mm left 0.03 mm
(issue 374). A small pillar was held to a fixed 0.2 mm. Cured resin that near a wall can join it,
and a support that near is hard to cut away. Nothing told the user.

## Decision

- **A head keeps `clearance_mm`** from every surface beside it but the one it holds. Which faces
  those are is in `docs/design/support-air.md`.
- **Where it does not, its contact is stepped** up to 1 mm along its face to where a straight head
  does: the step of ADR 0429, now made for air and not only for a collision. A step that leaves the
  support nothing to land on is not taken, nor one that rises over 0.01 mm or leaves the face, which
  could be off the island the contact holds. A head is never turned for air.
- **Then 0.2 mm is asked for, then nothing.** A support is never left out for want of air.
- **A small pillar** keeps its 0.2 mm: it is counted, not leant further.
- **Supports nearer than their clearance are named**: `ModelSupports::crowded`, the tooltip of
  Grow, and `supports.under_clearance` with `under_clearance_at_mm` in `--json`, which
  `encrust-mcp` passes on. A hand may still carry a support to 0.2 mm (ADR 0510); it is named too.

This makes ADR 0339's sweep what it says, and continues ADR 0429.

## Consequences

On six figures by Medium and Light, 5 880 supports, those nearer than their 0.5 mm fall from 802
to 662. No contact more is left without a support, islands go from 41 to 28 over eight models and
rise on none, and the run takes the same time within noise. The contact 0.81 mm off a
wall now leaves 0.6 and 1.2 mm where that is asked, and at 3 mm stays and is named.

A contact beside a wall now stands up to 1 mm from where it was found or put. A clearance wider
than the part leaves room for moves nothing and fills the count. Reopen if Check finds islands
beside stepped contacts, or if supports with 0.2 mm of air are reported grown onto the wall.

## Alternatives considered

### Widen the head's sweep by the clearance

Every head then meets its own face. Starting the sweep a clearance down the head avoids that, but
at a clearance as long as the head nothing is left to sweep.

### Step to any spot at about the contact's height

It frees more, 520 left near, but steps tips off islands a few tenths across, which then begin on
nothing: a near support costs a mark, an island the print.

### Turn the head off the wall before its contact steps

Built and looked at: at 3 mm of clearance a row of heads leant 30 degrees for a few tenths of air a
short step gives as well, each with a sharp bend under it.

### Refuse a head without its clearance

The number is then always kept, and overhangs in tight places print unheld, which costs the print
where a near support costs a mark.

### Less air for a thinner support

It fits more often, but the number in the profile would again not be the one kept, unsaid.

### The option that won, and what it costs

The clearance is a wish with a count of where it failed, not a promise. A contact near a wall costs
up to 240 spots more, looked at twice where 0.2 mm is asked for too, and each growth a walk down every body to count.
