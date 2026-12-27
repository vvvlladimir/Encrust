# Pictures in the file manager

How Finder, Explorer and the Linux desktops come to show a project or a sliced file by the
picture in it. Why it is built this way:
[ADR 0532](../decisions/0532-a-file-manager-shows-a-file-by-its-own-picture.md).

`core_engine::picture_of` takes a name, for the container, and a stream. A sliced file answers
its largest preview, a project its `preview.png` in the resin's colour. The picture is reduced to
the side asked for, never enlarged. A file without one gets the system's usual icon.

## macOS

`encrust-quicklook` is the executable of both bundles in `Encrust.app/Contents/PlugIns`. Its
`main` is Foundation's `NSExtensionMain`, which reads the bundle's `Info.plist` and makes the
class named there:

| Bundle | Point | Class | Answers |
|---|---|---|---|
| `EncrustThumbnail.appex` | `com.apple.quicklook.thumbnail` | `EncrustThumbnailProvider` | a block that draws the card |
| `EncrustPreview.appex` | `com.apple.quicklook.preview` | `EncrustPreviewProvider` | the picture as a PNG; a project's drawn with the logo |

- An icon is a card (`card.rs`) with the picture cropped to its models, which
  `core_engine::file_cutout` answers. The card is the window's near black; a project's model has
  the resin's colour and the logo in the corner, rimmed with the card's colour to keep it apart
  and larger on a small icon. A project saved without a picture shows the logo alone.
- The card fills its square to the corners. Finder rounds and frames a thumbnail itself, and a card
  with clear rounded corners of its own would show Finder's white through them.
- The preview of a project has the logo in its lower right corner, drawn at 960 points or more
  because the picture alone, 480 pixels wide, would blur it.
- A project's picture is transparent around the models. A sliced file's has a dark background
  baked in, so its darkest pixels are made transparent; a light background would stay.
- The drawing context is in pixels on a dense screen while the size asked for is in points, so
  the card fills the context's clip rather than that size.
- An extension's id must start with its app's, so `embed-previews.sh` writes it, along with the
  version. The system starts no extension without the sandbox entitlement, and `codesign --deep`
  on the app would drop it.
- Types match by exact id, not by conformance: both lists name `app.encrust.project` and
  `app.encrust.sliced-file`.
- The system learns of the extensions when the app is first opened. While the app
  carries a quarantine the user has not approved, a thumbnail is refused; with the quarantine
  approved or removed, it is drawn.

`cargo xtask app` builds a bundle with both. To try them without Finder's cache in the way, open
the bundle once, then `qlmanage -t -s 512 -o <folder> <file>` or `qlmanage -p <file>`;
`pluginkit -m -A -D -v | grep encrust` lists what the system knows.

## Windows

`encrust_explorer.dll` holds one COM class with `IInitializeWithStream` and `IThumbnailProvider`.
Explorer loads it into a `dllhost.exe` of its own, so a damaged file cannot take Explorer down,
and hands over a stream whose `Stat` tells the file's name.

`regsvr32` calls the library's `DllRegisterServer`, which writes under `HKCU\Software\Classes`: the
class, and for each extension the `ShellEx` key of thumbnail handlers. An extension with a handler
already, under this user's classes or `HKLM\Software\Classes`, is left alone: the user's own key
would hide the one for every user. Uninstalling removes only
the keys that still name this class. It does so last, from `un.onUninstSuccess`: the packager's own
section may ask to close a running window, and a cancel there keeps everything.

A process run as administrator ignores classes registered for one user, so it gets no pictures and
says the class is not registered. Explorer runs with the user's ordinary rights.

`dllhost.exe` may hold the library open for a while. Windows then refuses to overwrite it but lets
it be renamed on its own drive, so the installer first moves the old one to the temporary folder,
or, with that on another drive, gives it another name where it lies.

The same call offers the window under *Open with* (`associations.rs`, ADR 0533): the classes
`Encrust.Model` and `Encrust.Sliced`, each named in its extensions' `OpenWithProgids`, and
`Applications\encrust-gui.exe` with the types it takes. No extension's default is written.

The Store package registers the class by its manifest instead: a `com:SurrogateServer` with the
library, and a `desktop2:ThumbnailHandler` in the types of projects and of sliced files. Windows
adds and removes both with the package.

## Linux

The `.deb` installs `encrust.thumbnailer`, which runs `encrust thumbnail --size %s %i %o` for the
two MIME types of `encrust.xml`. An AppImage and the archive register nothing with the system.

`app.encrust.encrust.metainfo.xml` is what a software centre shows of the `.deb`. Its `launchable`
is the packager's `encrust-gui.desktop`, so `release.yml` pins the packager's version; release-please
writes the release's version and date. `appstreamcli validate` checks it.
