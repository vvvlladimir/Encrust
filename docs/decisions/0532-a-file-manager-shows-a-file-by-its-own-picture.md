# 0532. Show a file in the file manager by the picture it carries

- **Status:** Accepted
- **Date:** 2026-12-27

## Context

A project and most sliced files carry a picture of their plate, and the readers of every
container already give it back. A folder of such files still shows one icon for all of them
(#293). Each system asks for a picture in its own way: macOS loads an app extension, which must
be sandboxed and holds one role; Windows loads a COM library; the Linux desktops run a program.

Releases have no paid certificate (ADR 0530), and the Windows installer asks for no elevation.

## Decision

`core_engine::file_picture` answers a file's picture, and `picture_extensions` names the files
that have one: `.encrust` and every sliced extension but `.zip`, which is any archive. Every
system's part is a thin shell over the two, and so is `encrust thumbnail`.

- **macOS:** `encrust-quicklook`, one binary in two extensions inside `Encrust.app`: thumbnails
  and the space bar's preview. A thumbnail puts the picture on a card, `file_cutout` cropping it,
  so a project is known for Encrust's at any size. `assets/macos/embed-previews.sh` puts them in
  after the packager has sealed the bundle, since the packager signs without the sandbox
  entitlement, and seals the bundle again. The app declares the sliced files as one imported type, `app.encrust.sliced-file`.
- **Windows:** `encrust-explorer`, a library with a thumbnail handler. The installer places it and
  has it register itself in the user's own part of the registry. A type another program already
  draws, for this user or for every user, stays with that program.
- **Microsoft Store:** the same library, named in the package's manifest as a COM server and as the
  thumbnail handler of its two types. The package registers nothing itself.
- **Linux:** the `.deb` installs a thumbnailer entry that runs `encrust thumbnail`, and a MIME
  type for the sliced files.

`encrust-quicklook` and `encrust-explorer` are binaries by the rules of
`docs/architecture.md`: they alone name the systems' bindings, and are empty elsewhere.

## Consequences

A new container is shown everywhere once `cargo xtask file-types` has run (ADR 0533). An
update brings the previews along, as it replaces the whole bundle or runs the installer (ADR 0530, 0531).

Another app that claims an extension on macOS gives its files a type our extensions are not asked
about. A `.dmg` user opens Encrust once before Finder knows the extensions, and macOS draws no
thumbnail by them while the download is quarantined and not approved. Reopen this if macOS stops loading ad-hoc
signed extensions.

## Alternatives considered

### Render the plate rather than show the stored picture

It would serve files without a picture, but reads every layer in a process the system ends
after seconds.

### An extension written in Swift

The usual way, with a build of its own in Xcode and the readers behind a C interface. The Rust
bindings reach the same classes with the toolchain the repository has.

### One shell per system over one function, and what it costs

Two crates that only their own system compiles, so Linux CI lints neither, and unsafe code at
both edges.
