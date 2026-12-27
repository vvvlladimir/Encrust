# Updates

How the window learns about a release and replaces itself with it. Why it is built this way:
[ADR 0172](../decisions/0172-the-window-offers-a-signed-update-and-never-applies-one.md).
The code is `crates/encrust-app/src/updates/`.

The browser build never looks at the feed, whatever ADR 0213 expected: a page loads the latest
release each time it opens, and `ureq` panics on wasm reading a clock it does not have.

## The feed

`release.yml`'s `feed` job uploads `latest.json` to every release:

```json
{
  "version": "0.3.0",
  "published": "2026-10-28T12:00:00Z",
  "notes": "<the release notes, markdown, as the release-notes skill writes them>",
  "platforms": {
    "macos-aarch64":  { "url": "<repository>/releases/download/v0.3.0/encrust-macos-aarch64.tar.gz",
                        "signature": "<the whole .minisig file>", "size": 39845888 },
    "macos-aarch64-app": { "url": ".../encrust-macos-aarch64-app.tar.gz", "...": "..." },
    "macos-x86_64":   { "...": "..." },
    "macos-x86_64-app": { "...": "..." },
    "linux-x86_64":   { "...": "..." },
    "linux-x86_64-appimage": { "url": ".../encrust-linux-x86_64.AppImage", "...": "..." },
    "linux-x86_64-deb": { "url": ".../encrust-linux-x86_64.deb", "...": "..." },
    "linux-aarch64":  { "...": "..." },
    "linux-aarch64-appimage": { "...": "..." },
    "linux-aarch64-deb": { "...": "..." },
    "windows-x86_64": { "url": ".../encrust-windows-x86_64.zip", "signature": "..." },
    "windows-x86_64-setup": { "url": ".../encrust-windows-x86_64-setup.exe", "...": "..." },
    "windows-aarch64": { "...": "..." },
    "windows-aarch64-setup": { "...": "..." }
  }
}
```

The window reads `<repository>/releases/latest/download/latest.json`, `<repository>` being
`[workspace.package] repository`. GitHub answers that path only for the newest published
release, so a draft is never offered. A platform key is the file name between `encrust-`
and the extension, with `-appimage` for an `.AppImage` and `-deb` for a `.deb`; a platform the
feed has no key for still hears about the release and is sent to the release page. The signatures are in the feed alone; only a `.mcpb`, which the feed
does not name, has a `.minisig` file beside it.

`published` (UTC) and each `size` (bytes) are what the update sheet shows (ADR 0388); a feed without
them still offers, and a time the window cannot read is left out. The job writes the time it
runs, since the draft has none yet; the release-notes skill's publish command restamps it.
Notes headed `### <Area>`, `## ⚡ Faster`, `## 🐛 Fixed` and `## Before you update` are
tinted by the sheet, an area green, Faster orange, the others grey.

A version is `major.minor.patch` and compares as numbers. Nothing at or below the running
version is offered, but for an installed copy older than its binary (below).

## What is checked before a byte is unpacked

1. The URL is `<repository>/releases/download/v<version>/<archive>`, with `<archive>` a bare
   file name. Anything else is refused before it is fetched.
2. The archive is fetched over TLS, at most 512 MiB.
3. Its minisign signature verifies against `assets/update-key.pub`, compiled in.
4. The signature's trusted comment, which the signature covers, reads exactly
   `encrust <version> <archive>`. A sound signature of `0.2.0` served as `0.3.0`, or of the
   Linux archive served to macOS, fails here.

## The swap

The archive holds `Encrust/encrust-gui` and `Encrust/encrust` (`.exe` on Windows); the
directory is capitalised so a window from before ADR 0176 never takes the CLI for itself. The
new window binary is written beside the running one as `encrust-gui.new`, given the old
file's permissions and renamed over it, so a failure halfway leaves the old binary whole. `encrust` is replaced
the same way, and only when it already stands beside the window.

Windows will not overwrite a running binary but will rename it, so there the running one
is first renamed to `encrust-gui.old`; the next start deletes it. The path of the running
binary is read before the swap, because on Linux it reads `(deleted)` afterwards.

"Restart" closes the window through the usual unsaved-changes question and starts the new
binary as the process exits. "Keep working" in that question cancels the restart.

A development build (`debug_assertions`) is offered but never replaced, and so is a copy under
`/usr` that no `.deb` put there (its package manager owns it); those are sent to the release page.

## A copy replaced whole

Binaries are not all an installer brings: it also tells the system the version, the shortcuts and
the file types. So an installed copy takes the file that installs it, by a key of its own in the
feed (`updates/whole.rs`, [ADR 0531](../decisions/0531-an-installed-copy-is-updated-by-its-installer.md)).
Only a copy run from an unpacked archive swaps binaries as above, and so does any other when the
release has no such file.

Windows from before this replaced the binaries alone. So a copy the system was told is older than
its binary is offered the running version again, whole, and never one older than the binary.

### The macOS bundle

A window inside an app bundle takes the `-app` archive, which holds `Encrust.app`, and replaces
the bundle's whole `Contents` ([ADR 0530](../decisions/0530-the-macos-update-replaces-the-whole-bundle.md),
`updates/bundle.rs`). The archive is unpacked into `.update` inside the bundle, the old `Contents`
is renamed into it and the new one out of it; if the second rename fails the old goes back. The
system's version is the one in `Info.plist`. A copy let through by hand keeps its
`com.apple.quarantine` mark, so the swap clears it: the system would judge the new contents afresh.
"Restart" opens the bundle with `open -n`, on which the system reads the new `Info.plist`.

A bundle on a read-only volume cannot be replaced: one opened from the `.dmg`, or a downloaded one
that macOS runs from a read-only place of its own until it is moved. Its offer stands with the
install button off and asks to move Encrust to Applications.

### The Windows installer

A window with `uninstall.exe` beside it was installed by `-setup.exe` and takes the next one
(`updates/setup.rs`). The verified installer waits in the temporary folder until the window has
closed, past the unsaved-changes question, and then runs over the same folder (`/D=`):

- after "Restart" with `/P /R`, which shows its progress alone and starts the new window;
- after an ordinary close with `/S`, unseen.

The process ends at once after starting it, as the installer gives up when a window it found is
already ending as it ends it.

It ends every running `encrust-gui.exe` by name, unsaved work included, so it is not run while
another window is open, `tasklist` cannot tell, or the installed `encrust.exe` is in use; "Restart"
asks to close them. If it cannot start, the old window starts again. The system's version is
`DisplayVersion` under the installer's uninstall key. Installers a day old are deleted from the
temporary folder at start.

### The AppImage

A window whose binary lies under `$APPDIR` runs from the `.AppImage` that `$APPIMAGE` names, and
the verified new file is renamed over that one. The running window keeps its mount of the old
file; "Restart" starts the new one. The mount is read-only, so a release without an `.AppImage`
sends the user to the release page instead of falling back to binaries.

### The Debian package

A window whose binary `dpkg` lists in the `encrust` package takes the next `.deb`
(`updates/package.rs`), where the system has `pkexec` and the package its helper. The verified bytes go through a pipe to
`/usr/lib/encrust/install-update`, which `pkexec` runs as root: it writes them where only root
can, checks the signature again and hands them to `apt-get install`. Any program can start the
helper under Encrust's name, so it trusts none: `encrust-gui --verify-package <file> <version>
<signature>`, the installed binary only root can change, holds the package to the release key.

`app.encrust.update.policy` gives the system the words it asks for the password with, and has it
ask every time. A question put away (exit 126) leaves the offer standing; no leave given (127), by a
wrong password or with no one to ask, sends the user to the release page; any other failure says
the last line `apt` wrote, and the old version stays. `apt` replaces the files under the running window, and "Restart" starts the new one.

### The Microsoft Store

A copy installed from the Microsoft Store runs from under a `WindowsApps` directory, which
Windows keeps read-only. It never reads the feed and never replaces itself: it asks the Store
for a newer package of itself, offers that, and its button opens the app's page in the Store
app, whose Update button installs it ([ADR 0292](../decisions/0292-the-store-copy-asks-the-store-for-its-update.md)).

## Seeing an update in a development build

Two switches, read only with `debug_assertions`; either makes the window look once on start,
whatever the day and the daily-check setting (`crates/encrust-app/src/updates/dev.rs`).

- `ENCRUST_FAKE_UPDATE=<notes.md>` offers a 9.9.9 carrying those notes, released three days
  ago, 38 MB. "Download and install" touches neither network nor disk: the progress runs ten
  seconds through its steps, Cancel stops it, and "Restart" then does nothing.
- `ENCRUST_UPDATE_FEED=<url>` reads the feed from there, e.g. a `latest.json` served by
  `python3 -m http.server` as `http://localhost:8000/latest.json`. Its `version` must be newer
  than the build; install is refused as in any development build.

A version skipped or a notice put by this way is remembered in the preferences like any other.

## The signing key

The public half is `assets/update-key.pub`. The private half is the repository secret
`UPDATE_SIGNING_KEY`, the whole minisign secret key file, made without a password
(`minisign -G -W`) because the job has no terminal to type one into. It is kept outside
GitHub as well: without it no release can be signed for the builds already out.

To rotate it, make a new pair, replace `assets/update-key.pub` and the secret in one
release. Builds before it keep trusting the old key and must be updated by hand once.
