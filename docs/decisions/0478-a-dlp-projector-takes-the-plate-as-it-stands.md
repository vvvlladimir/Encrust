# 0478. Lay a DLP projector's `.goo` plate out as it stands

- **Status:** Accepted
- **Date:** 2026-12-08

## Context

ADR 0366 names a panel by the maker's three-way mirror and lays `dlp-normal` out as `normal`
because no file from a DLP machine was known: rows from the far edge, no X mirror. Issue #279
reported that an ELEGOO Mars 4 DLP prints Encrust's `.goo` mirrored, while the same model
mirrored by hand prints right.

Files an asymmetric body was sliced into by the maker's slicer settle it per container. The
Mars 4 DLP's `.goo` holds the plate unmirrored, row 0 at the near edge, both mirror flags of
the header at zero: ours flipped in Y. The `.zip` of the Phrozen Shuffle and Shuffle XL and
the `.ctb` of the LYNcase LY-01, all `DLP_normal`, are laid out as a Normal panel's, rows from
the far edge, as 0366 guessed; only the `.zip` header names the projector, `DLP_normal`.

## Decision

A `dlp-normal` panel is written to a `.goo` with the plate as it stands, near edge first,
columns unmirrored, and no mirror flag in the header; every other container lays it out as a
`normal` panel, and `.photons` and `.cxline` keep their own layouts. A file read back is laid
out by the same rule. A `.zip` states `projectType` `DLP_normal` for it. This amends the
`dlp-normal` clause of ADR 0366; its other rules stand.

The window names the three choices by what they are, Normal (LCD), Mirrored (LCD) and DLP
projector, and tells under each what the maker's slicer calls it.

## Consequences

The Mars 4 DLP's `.goo`, the Shuffle's and Shuffle XL's `.zip` and the LY-01's `.ctb` match
the maker's to an edge pixel. A `.goo` written for a Mars 4 DLP before this change opens
mirrored. Reopen on a `dlp-normal` machine whose known file this rule does not reproduce, such
as a projector writing another container.

## Alternatives considered

### Turn the plate half round, as the maker's other slicer does

The machine maker's own slicer writes the Mars 4 DLP half turned, with the X flag set: the
same hand, the part in the opposite corner. The file the profile's numbers were taken from
holds the plate as it stands, and a part landing where the window shows it matters more than
which of two slicers is followed.

### Set the Mars 4 DLP to `lcd-mirror`

It fixes the hand for one machine but writes an X flag that the maker's file does not carry,
and names the panel by something it is not.

### The option that won, and what it costs

One branch more in `file_layout`, keyed on the container, and a `.goo` written before it for
a `dlp-normal` machine reads back mirrored.
