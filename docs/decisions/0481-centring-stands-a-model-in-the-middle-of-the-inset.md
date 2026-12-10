# 0481. Centre a model in the middle of the plate inset

- **Status:** Accepted
- **Date:** 2026-12-09

## Context

ADR 0371 keeps a printer's plate inset as advice only: slicing, arranging and placing ignore
it. The maker's slicer, slicing one part centred on the Mars 2, Mars 2 Pro and Mars Pro, stands
it in the middle of the area the inset leaves, not of the plate: its part sits 3.5 × 10.5 px
off ours on the Mars 2 and 11.5 × 14.5 px on the Mars Pro, where the inset's middle predicts
3.1 × 10.2 and 11 × 14.3. On every machine without an inset the two middles are one.

## Decision

Centring, by `--center`, by the window's button, and on opening a model, stands the model over
the middle of `PrinterProfile::usable_area_mm`, through `core_geometry::center_over_area`. This
amends ADR 0371's placing clause; slicing still ignores the inset, and a model may still be
moved into the band.

## Consequences

A centred part prints where the maker's slicer prints it on the three machines, a fraction of a
millimetre from the plate's middle. A user who drew the inset on another machine sees the part
move with it. Reopen if a maker's file centres on the plate whatever the inset.

## Alternatives considered

### Keep centring on the plate

The inset stays pure advice, but the part lands off from where every Mars 2 owner's slicer
puts it.

### The option that won, and what it costs

Centring depends on one more profile setting, so editing the inset moves the next centred part.
