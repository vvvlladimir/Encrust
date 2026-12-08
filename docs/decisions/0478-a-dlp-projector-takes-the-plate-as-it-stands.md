# 0478. Lay a DLP projector's plate out as it stands

- **Status:** Accepted
- **Date:** 2026-12-08

## Context

ADR 0366 names a panel by the maker's three-way mirror and lays `dlp-normal` out as `normal`
because no file from a DLP machine was known: rows from the far edge, no X mirror. Issue #279
reported that an ELEGOO Mars 4 DLP prints Encrust's `.goo` mirrored, while the same model
mirrored by hand prints right.

An asymmetric body sliced for that machine by its maker's slicer holds the plate unmirrored,
row 0 at the near edge, with both mirror flags of the header at zero: ours flipped in Y. The
maker's slicer branches on `DLP_normal` apart from `Normal` in its own code, so the guess of
0366 was ours, not the maker's. Its `.zip` files for the Phrozen Shuffle and Shuffle XL, both
`DLP_normal`, are laid out as a Normal panel's, rows from the far edge.

## Decision

A `dlp-normal` panel is written with the plate as it stands, near edge first, columns
unmirrored, and no mirror flag in the header, in every container `core_pipeline::file_layout`
lays out by the mirror but `.zip`, which keeps a Normal panel's layout as the maker's does;
`.photons` and `.cxline` keep their own layouts. A file read back is
laid out by the same rule. This amends the `dlp-normal` clause of ADR 0366; its other rules
stand.

The window names the three choices by what they are, Normal (LCD), Mirrored (LCD) and DLP
projector, and tells under each what it does to a layer and what the maker's slicer calls it.

## Consequences

A Mars 4 DLP file matches the maker's to an edge pixel, and the header states no mirror, as
the maker's does; so do the Shuffle's and Shuffle XL's `.zip`. The LYNcase LY-01 follows the
rule in `.ctb` without a file of its own; reopen on a known file that this rule does not
reproduce. A `.goo` written for a Mars 4 DLP before this change opens mirrored.
## Alternatives considered

### Turn the plate half round, as the maker's other slicer does

The machine maker's own slicer writes this machine half turned, with the X flag set: the
same hand, the part in the opposite corner. The file the profile's numbers were taken from
holds the plate as it stands, and a part landing where the window shows it matters more than
which of two slicers is followed.

### Set the Mars 4 DLP to `lcd-mirror`

It fixes the hand for one machine, but leaves every `dlp-normal` machine laid out by a guess
that a known file contradicts, and writes an X flag that the maker's file does not carry.

### The option that won, and what it costs

One branch more in `file_layout`, and files written before it for `dlp-normal` machines read
back mirrored.
