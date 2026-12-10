# 0479. Let the bottom block rest on its own

- **Status:** Accepted
- **Date:** 2026-12-08

## Context

A resin rests before lift, after lift and after retract with one value each for every layer
(ADR 0293 keeps only the common set a file states). Issue #277 asks for the bottom layers'
own: they are exposed far longer and lift off a plate, where a longer rest helps adhesion and
the vat settling.

The containers differ in where they put it. A `.goo` header holds six rests, the bottom
block's three first. A `.ctb`, plain or encrypted, and a `.cxdlpv4` hold one set in the
header and the rest in each layer's own block, which a machine reads once the per-layer flag
is set. The gcode of a `.zip` and a `.cws` states every layer's waits itself. The maker's
slicer offers one set in its window and writes it into both.

## Decision

`Waits` gains an optional `bottom`, a `[waits.bottom]` table of the same three rests; without
it the bottom block rests as every other layer. It means something only while the resin rests:
a light-off resin, or a machine held to the light-off delay, rests nowhere.

Every writer takes a layer's rests from its block: the `.goo` header and layers, each layer's
block of a `.ctb`, `.cxdlpv4` and the gcode containers, and the bottom rests of a P1 Max's
`.pwsz` settings. A bottom block resting otherwise sets the per-layer flag, as a varying
exposure does. A reader takes the bottom rests from the `.goo` header, from the first layer's
block of a `.ctb` or `.fdg`, and keeps them only where they differ. A `.cfgx` profile's
`bottomresttime*` are not read: its maker's writer, sliced on 61 machines, puts the common rests
into the bottom block whatever they say, so an imported resin rests as it printed there. This
amends the rest clause of ADR 0293.

## Consequences

A `.goo` states both sets to any machine; a `.ctb` states the bottom ones only to firmware
that reads per-layer settings (ADR 0141), and a machine that does not rests the common set.
The time estimate counts each block's own rests. Reopen on a machine shown to ignore the
`.goo` header's bottom rests.

## Alternatives considered

### Flat `bottom_*` fields beside the three rests

The way `bottom_light_off_delay_s` sits. Three more top-level keys spread one concept over
the resin; one table keeps the rests together and absent means the same as before.

### Keep one set, as the maker's window does

The containers already carry the bottom set, and the request is for the very thing the window
leaves out.

### The option that won, and what it costs

Every writer reaches for the layer's block rather than the resin's set, and a `.ctb` resting
its bottom block apart always writes per-layer settings.
