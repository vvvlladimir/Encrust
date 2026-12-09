# 0480. Lay the Mars 4 Max's and Explorer Max's plate out as it stands

- **Status:** Accepted
- **Date:** 2026-12-09

## Context

ADR 0366 lays an `lcd-mirror` panel's file out turned half round, except for four Elegoo
machines named by the maker's writer, whose files hold the plate as it stands. One part sliced
by a widely used slicer on its 188 printers, against ours of the same part, matches as it is
on 171 of 173 compared. The other two, the ELEGOO Mars 4 Max (`.goo`) and the Flashforge
Explorer Max (`.svgx`), both `LCD_mirror`, match only once ours is turned half round, on all
four layers checked, within 0.9 % of pixels. Nothing in that slicer's profiles for them sets
them apart from the Mars 5, whose file matches as it is; both names stand in its binary beside
the four.

## Decision

`core_pipeline::file_layout` keeps the plate as it stands on an `lcd-mirror` panel for the
ELEGOO Mars 4 Max and the Flashforge Explorer Max as well, matched by `machine_name` without
case like the other four. That slicer's file is taken as right for both.

## Consequences

A part prints in the corner that slicer's file puts it on both machines, and a file read back
turns the same way. Reopen on a file from either maker's own slicer laying either out
differently.

## Alternatives considered

### Wait for the makers' own slicers

The rule kept so far, since that slicer is wrong on some DLP machines (ADR 0478). Neither of
these is DLP, it is the slicer most of their owners use, and no maker's file is at hand.

### The option that won, and what it costs

Two more names in a list matched by name; a third machine sharing the trait is found only by
comparing a file.
