# 0530. Replace the whole app bundle in a macOS update, sealed ad-hoc

- **Status:** Accepted
- **Date:** 2026-12-27

## Context

The update of [ADR 0172](0172-the-window-offers-a-signed-update-and-never-applies-one.md)
replaces two binaries. On macOS the system reads everything else about the app from the bundle
around them, and that stayed as first installed: a copy from 0.2.0 ran 0.11.0 under an
`Info.plist` that never heard of `.encrust`, so [ADR 0445](0445-a-project-opens-from-the-system.md)
reached nobody who updates from the window. An app extension would not arrive either.

The bundle was also not sealed: only the linker's own signature was on the window's binary, and
`codesign --verify` refused the bundle. An Apple certificate costs money every year; an ad-hoc
signature costs nothing.

## Decision

Each macOS build also uploads `encrust-macos-<arch>-app.tar.gz`, the packaged `Encrust.app`,
which the feed names under `macos-<arch>-app`. A window running from a bundle takes that archive
and puts its `Contents` in place of its own. The archive of loose binaries stays: windows from
before this read only that one, as does a copy run outside a bundle.

A bundle whose `Info.plist` states an older version than the binary in it is offered the running
version again, whole. A release older than the binary is never offered.

"Restart" opens a bundle through the system rather than starting its binary, so the system reads
the new `Info.plist`.

`cargo packager` signs the bundle ad-hoc (`signing-identity = "-"`), and the release workflow
verifies the seal before it packs the archive.

## Consequences

What a release declares to macOS arrives with it. A copy updated by an older window is put right
by one more update, which the sheet shows as the version that already runs.

Each macOS release carries one more archive per processor. An ad-hoc signature names no
developer, so the first start of a downloaded copy still needs the user's leave. Reopen this if
the project gets a Developer ID.

## Alternatives considered

### The bundle inside the existing archive

No second archive, but every older window would download the binaries twice over to use one pair,
and the archive's layout would serve two readers.

### Rewriting only `Info.plist`

Smaller, but it breaks the seal and carries neither resources nor extensions.

### The whole bundle, and what it costs

A second archive to build and sign, and a swap of its own beside the one for loose binaries.
