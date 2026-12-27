# 0533. Offer Encrust for every file it opens, and open them in the window already open

- **Status:** Accepted
- **Date:** 2026-12-27

## Context

[ADR 0445](0445-a-project-opens-from-the-system.md) told each system of `.encrust` alone. A model or
a sliced file could be opened from the window but not from a file manager: *Open with* did not list
Encrust. These types are not ours, and people have programs that open them already.

On Windows and Linux every file opened started another window, and of several files only the first
was read. macOS sends files to the running copy.

## Decision

Every installed copy offers itself for `.stl`, `.obj`, `.3mf` and the sliced extensions of
`picture_extensions`, and is the default of none of them. `cargo xtask file-types`
writes the lists into the systems' files from the code's own, and a test fails on one out of date.

- **macOS:** two more `CFBundleDocumentTypes` of rank `Alternate`, by extension: a file may bear a
  type another app declared for it, and an extension matches it all the same.
- **Windows installer:** `encrust-explorer`, which the installer already registers, writes
  `OpenWithProgids` and `Applications\encrust-gui.exe`. The packager's `file-associations` is not
  used, as it makes the app the default.
- **Microsoft Store:** two more `FileTypeAssociation`s; Windows leaves the choice to the user.
- **Linux:** `assets/linux/encrust.desktop` replaces the packager's entry and names every type.

A copy started with files hands them to the open window over the window link of
[ADR 0455](0455-a-chat-client-drives-the-command-line-over-mcp.md) as a line of
schema 5, and ends; with no window it opens one with all of them. Files opened together stand on
one plate, a project first. Explorer starts a copy for each file of a selection, so the window
waits until none has come for 300 ms and takes them as one. This replaces the second window and the dropped files of ADR 0445.

## Consequences

A new sliced format is one entry in its reader's table and a run of `cargo xtask file-types`.
`encrust-explorer` depends on `core-mesh-io` for the models' extensions.

The last window opened of those still open takes the files, and one project replaces another in it once unsaved work
is settled; two projects side by side need Encrust started twice from its icon. On Linux with no
other program for a type, the desktop may take Encrust as its default.

An AppImage and the archives still register nothing. Reopen this if a system changes how it lists
programs, or if the packager learns to register without taking the default.

## Alternatives considered

### Taking the types as the default

One double-click fewer for some, and for everyone else a program replaced without being asked.

### A window for each file

It keeps two projects apart, but ten models selected open ten windows with one model each.

### The window link, and what it costs

The files wait for a window that hangs, since its listener has already said it took them.
