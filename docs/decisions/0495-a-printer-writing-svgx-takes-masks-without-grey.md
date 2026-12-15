# 0495. A printer writing `.svgx` takes masks without grey

- **Status:** Proposed
- **Date:** 2026-12-15

## Context

An `.svgx` holds each layer as polygons: a pixel is lit or dark, cut at half coverage
(ADR 0169). The seven shipped printers that write it did not state `binary_only`
(ADR 0377), so the window offered Edge smoothing for them and a plate cut with grey. The
writer then thresholded it away: a blur only rounded corners, a dimmed layer step
(ADR 0494) moved an overhang's outline instead of fading it while cutting five planes a
layer, and cured area and islands were measured from greys the file never carries.

Each of the seven writes `.svgx` and nothing else, so a mask without grey is a fact of
the machine as Encrust drives it, which is what `binary_only` states.

## Decision

Every shipped printer profile whose `output` is `svgx` states `binary_only = true`: six by
FlashForge and the Voxelab Proxima 6 `.svgx` profile. Nothing else changes: ADR 0377's one
call, `core_pipeline::raster_settings`, already turns grey, blur and dimmed steps off for
them, and the window and the command line already hide or warn. A test holds every `.svgx`
profile to it.

## Consequences

The window shows no Edge smoothing for these printers, and the command line warns on
`--anti-alias`, `--blur`, `--grey-levels`, `--grey-range` and `--smooth-layer-steps`. A
mask is lit where a pixel's centre is inside, against half coverage before: the outline
moves by less than a pixel at a corner. Cured area, volume and islands are measured on the
mask the file holds. A resin keeps its edge settings and takes them back on a printer with
grey.

Reopen if one of these printers gains a format with grey, or `.svgx` gains grey.

## Alternatives considered

### Decide grey by the format rather than the printer

`SlicedFormat` would say which containers carry grey and `raster_settings` would read it.
It is the truer key, but a printer has one output, the window's choices hang on the
printer, and it is a second rule beside ADR 0377 for the same outcome.

### Leave them as they were

Costs nothing now, and keeps offering settings the file throws away.

### The option that won, and what it costs

`binary_only` now means "no grey reaches the machine", whether the panel or the container
refuses it. A hand-made `.svgx` profile without the line still gets grey thresholded away.
