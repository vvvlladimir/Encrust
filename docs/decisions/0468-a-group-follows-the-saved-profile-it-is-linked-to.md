# 0468. A group follows the saved profile it is linked to, keeping what the plate edited

- **Status:** Proposed
- **Date:** 2026-11-28

## Context

A plate's group holds a whole copy of the profile it was built to (ADR 0094), found again by
that profile's name (ADR 0247, 0325). Only Save in the Supports card wrote the copy back to
the plate (ADR 0246). A profile saved in Settings, reset there, or an automatic shape saved
anywhere else never reached the plate: a run found the group of the shape's name and built
to its stale copy, so a 2 mm ball tip saved in Settings stood as the old 0.3 mm one (#270).
Matching by name also breaks when a profile is renamed. The command line and a chat client
went through `core-document`, which matched by name the same way.

## Decision

- **A group carries a `Link`**: the catalogue id it is built to and `base`, that profile as
  the group last took it up (`core_engine::project::Link`). A field where the group differs
  from `base` is an edit made on the plate; every other field is the profile's.
- **Saved again, a profile reaches every group linked to it.** The window looks at the
  catalogue each frame (`SupportTool::follow_catalogue`, O(profiles)); a profile that changed
  since the last look is taken up by each group whose `base` was what it replaced, by a
  three-way merge field by field (`printer_profiles::rebase`; a list is one field). A
  model's own numbers of that group (ADR 0246) are carried the same way and let go where they
  are the group's again. So every path that saves a profile — Settings, the card, Reset, an
  import — reaches the plate, and the card's Save no longer has a path of its own.
- **Groups are found by link, not name**: a run, a fill, the list, `--supports` and an edit
  of `core-document`. A group with no link, from an older file or a front end that names
  none, is linked to the profile of its very numbers, else of its name.
- **A project opens as saved.** A group whose profile was saved since it took it up is left
  as it was where supports stand in it; opening says which, and **Update to the saved
  profile** under Save takes the profile up, the plate's edits kept. A group nothing stands
  in takes it up at once. `encrust --update-profiles` does the same on a project.
- **The automatic profile** keeps ADR 0325's rule, taking up a copy saved over it only where
  it still reads as the one replaced, now from any path that saves it.
- The project's `Group` gains `link`, left out when empty and read as none, so the manifest
  stays version 7.

## Consequences

Editing a profile anywhere is editing what stands built to it, as resins and printers
already are (ADR 0380). Saving rebuilds every support of the groups linked to it. A plate's
edit outlives a later save of its profile, field by field; an edit equal to the saved value
is no longer one. A group stays behind only by a choice: opening a project, or undoing a save.
Reopen this if users want an opened project to follow its profiles without asking.

## Alternatives considered

### Write the copy back from every save path

The narrow fix, but each new path that changes the catalogue must remember to, as Settings
did not, and a group still loses every plate edit or every saved change.

### A group holding only its edits over the profile

The cleanest model, but every reader of a group's numbers would have to resolve them through
the catalogue, the command line included, and a project could not open where its profiles
are missing.

### The option that won, and what it costs

Each group carries its base, a second profile, in memory and in the file. The window compares
the catalogue with what it last saw every frame. A merge cannot tell a value edited back to
the saved one from one never edited.
