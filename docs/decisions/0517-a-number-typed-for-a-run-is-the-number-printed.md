# 0517. A number typed for a run is the number printed

- **Status:** Accepted
- **Date:** 2026-12-23

## Context

The command line lays print settings over the resin for one run (ADR 0459). Three rules
already changed a number between the resin and the file, and each was applied after the flag:

- the exposure follows the layer height (ADR 0128), so `--exposure 2 -l 0.1` wrote 4 s;
- a resin's table for its printer is laid over the resin, so on a saved project
  `--exposure` was replaced by the table's value;
- a printer holds what its firmware runs itself (ADR 0364), so `--lift-distance` or
  `--light-off-delay` changed nothing there, and nobody was told.

A plate file read none of the flags. The window has no such gap: a number typed in Print
settings is the one written, the lift carries its retract, and a held field is not drawn.

## Decision

- The resin is made ready first: its table for the printer, then the layer height of the run
  with the exposure carried along its curve. The typed numbers go in last, as typed, an
  `--exposure-at` band among them. `ResinSet::over` is the one place this order is held, for a
  model, a plate file and a project alike.
- `--lift-distance` brings the plate back as far as it goes up, as the window does;
  `--retract-distance` says otherwise.
- `--light-off-delay` makes the printer hold the light off, and is refused beside a wait.
- A typed number the printer would not print, because it holds the setting, is refused and
  the flag named.
- `convert` refuses the exposure flags: the file's layers keep their own.
- The warning of ADR 0128 that an exposure was carried is given only for one nobody typed.

## Consequences

A script that typed an exposure measured at one height and cut at another has to type the one
it wants, or keep it in the resin and leave the flag out. A run on a printer that holds its
lift now stops where it went on without the flag.

## Alternatives considered

### Carry a typed exposure along the curve too

It is right for a number read off a bottle at another height. But the flag names no height,
the window writes what is typed, and nothing in the file would match what was asked.

### Warn about a held setting and go on

An agent reads the exit code and not the log, and the print comes out by other numbers.

### The option that won, and what it costs

A typed number can be wrong for the height, and no curve corrects it any longer.
