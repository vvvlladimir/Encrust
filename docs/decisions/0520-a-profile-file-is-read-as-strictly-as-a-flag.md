# 0520. A profile file is read as strictly as a flag

- **Status:** Accepted
- **Date:** 2026-12-23

## Context

ADR 0519 gave a setting one range, held by the window's field and the flag. A profile file was
held to little more than "above zero": an exposure of 1e30 s was sliced, a build volume of 1e30 mm
or a support of 100 000 sides crashed the run or hung it. A misspelt key did nothing and nobody was
told, except inside a resin's `[printers.<id>]`. One file that was no UTF-8, or a dangling link in
the user's folder, stopped every command.

## Decision

- Every number of a printer, resin, support or automatic profile is held to
  `printer_profiles::ranges` as it is read, and refused by its key. The window's fields read the
  same constants.
- A key a profile does not have is refused by name, in every table, and so is a recipe's
  `[vars]` name no step reads. Keys an earlier release wrote and this one dropped are listed in the
  code and passed over.
- Strictness is the file's. A project holds support profiles too, and stays readable by an older
  release (ADR 0496), so its reader passes unknown keys over as before.
- A file of the user's folder that cannot be read, whatever the reason, is left out with a warning.
- What prints badly but is somebody's to choose, no light, no lift or a retract unlike its lift, is
  a caution in the report, not a refusal.

## Consequences

A hand-written profile with a slip in it stops the run where it used to print wrong. Dropping a key
from a profile means adding it to the retired ones. A new number takes its range from the shared
module.

## Alternatives considered

### Warn of an unknown key

A warning scrolls past, and the print runs on the number that was not taken.

### Refuse unknown keys wherever the type is read

A project saved by a newer release would no longer open in this one.

### A crate that reports ignored keys

One more dependency for what a comparison with the profile's own keys does in a page.

### The option that won, and what it costs

Profiles written for a later release, with a key this one lacks, are refused by name until Encrust
is updated.
