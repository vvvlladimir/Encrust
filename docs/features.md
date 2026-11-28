# What Encrust can do

A plain-language list of every feature, with what you can change and what you cannot.
Command-line flags and worked examples are in [`cli.md`](cli.md); how each part works is in
[`design/`](design/); why it works that way is in [`decisions/`](decisions/).

Encrust is a free, open-source slicer for MSLA and SLA resin printers. It takes a 3D model
and turns it into the file your printer prints. Everything runs on your own computer: no
account, no cloud, nothing uploaded.

**Status: beta.** Every step works end to end, from opening a model to starting the print,
but only one printer, the ELEGOO Saturn 4 Ultra, has printed a file Encrust wrote.

---

## Where it runs

| | What you get | What you don't |
|---|---|---|
| **Desktop window** | Windows 10/11 (installer, or the Microsoft Store), macOS 12+ (Apple silicon and Intel), Linux (AppImage, `.deb`); Windows and Linux on x86-64 and ARM64. Every feature. | Downloaded builds are not code-signed yet, so the first launch needs one extra step; the Store copy does not. Needs a GPU with Vulkan, Metal or DirectX 12. |
| **Browser** | The same core, at encrust.app/app. Nothing to install, shows its progress while it loads, keeps working offline after the first visit, takes a new release on the next reload, and the model never leaves your machine. | Needs WebGPU (a recent Chrome or Edge, or Safari 26). It cannot send to a printer: the sliced file is downloaded instead. No Crustling test print. No self-update. No recovery copy of an unsaved plate. A browser keeps Cmd N and Cmd Shift N for its own windows; use the menu for a new plate or project. |
| **Command line** (`encrust`) | The same pipeline with no window, for scripts and batches. | No painting, no manual supports. Anything you would click on a model is done in the window and saved as a project, which the command line can then slice. |

---


## Pages

| Page | What it covers |
|---|---|
| [Opening files and projects](features/files-and-projects.md) | what opens, from where, and the `.encrust` project |
| [Fixing a model (Repair)](features/repair.md) | what import finds, welding, flipped faces, holes, the Repair tool |
| [Placing models on the plate](features/placing.md) | mirror, lay on a face, orientation, arrange, duplicate, several plates |
| [Changing the shape](features/shape.md) | cut, relief, text and combining, hollow, drains |
| [Supports](features/supports.md) | automatic and manual supports, groups and profiles |
| [Print settings](features/print-settings.md) | layers, exposure, anti-aliasing, motion, shrinkage |
| [Checking the print before it prints](features/checking.md) | islands, suction cups, thin necks, peel, and the fixes |
| [Viewing](features/viewing.md) | the viewport, see-through, the section slider, the layer view |
| [File formats](features/file-formats.md) | the containers written and read |
| [Printers, profiles and sending](features/printers.md) | printer and resin profiles, sending and watching a print |
| [Working in the window](features/window.md) | Find, menus, keys, undo, updates, recovery, appearance |
| [Command line](features/command-line.md) | what the command line and the chat client can do |

---

## Known limits at a glance

- Only the **ELEGOO Saturn 4 Ultra** is confirmed by a real print. Start every other printer
  with a small calibration piece and check the build area and mirroring.
- **No bundled resins.** Calibrate your own exposure.
- **Orientation:** every file lays the plate out as the twenty known files checked do;
  `.sl1`, the DLP machines and nine FlashForge and Nova3D profiles have no known file.
- **Adaptive layer height** needs a custom printer profile; no bundled one allows it.
- **Convert** cannot carry varying layer heights.
- **Browser build:** no network sending, no updates.
- **Camera:** the address only, no video inside Encrust.
- **Translations:** messages from inside the slicing engine (a file that cannot be read, a
  format it does not know) stay in English under a translated first line.
- It is beta: before a long print, compare the output with a slicer you already trust.
