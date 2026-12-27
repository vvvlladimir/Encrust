# 0531. Update an installed copy with the file that installs it

- **Status:** Accepted
- **Date:** 2026-12-27

## Context

[ADR 0530](0530-the-macos-update-replaces-the-whole-bundle.md) found that an update of two
binaries leaves behind everything the system was told when the app was installed, and settled it
for macOS. The Windows installer has the same gap: it writes the version, the shortcuts and the
`.encrust` association of [ADR 0445](0445-a-project-opens-from-the-system.md) to the registry, and
the window's update wrote none of it.

## Decision

An update of an installed copy does what a fresh install does, with the same file.

- **Windows:** a copy with the installer's `uninstall.exe` beside it downloads the next
  `Encrust-windows-<arch>-setup.exe`, already on every release, and runs it once the window has
  closed. The feed signs it and names it under `windows-<arch>-setup`.
- **Linux:** a window running from an `.AppImage` puts the next `.AppImage` in place of its file,
  under `linux-<arch>-appimage`. A `.deb` stays with the package manager.
- An installed copy the system knows under an older version than its binary is offered the
  running version again, as a macOS bundle is.
- A copy unpacked from an archive has nothing registered and keeps the swap of
  [ADR 0172](0172-the-window-offers-a-signed-update-and-never-applies-one.md).

The installer ends every window of the app by name, so it never runs while another one is open.

## Consequences

What an installer learns to register reaches those who update, with no code in the window. The
feed gains a key for each file and the release gains none.

The update depends on the installer's switches (`/P`, `/R`, `/S`, `/NS`, `/D=`) and on the names
of its uninstaller and registry key, all from the packager's template: a packager upgrade must be
checked against them. Reopen this if the installer changes to another format.

## Alternatives considered

### Writing the registry from the window

No installer run and no wait for the window to close, but it is a second copy of what the installer
does, and the two would part.

### The installer, and what it costs

The update finishes only after the window closes, and another open window holds it up.
