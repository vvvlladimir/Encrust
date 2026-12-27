# Opening files and projects

Part of [what Encrust can do](../features.md).

## Opening files

**You can:**
- Open **STL, OBJ and 3MF** models. OBJ and 3MF keep their UVs and one texture per
  material, which the Relief tool uses.
- Open an **`.encrust` project**. It opens exactly as it was saved, with its supports,
  cavities and drain holes already cut, so nothing is recalculated. A project whose holes
  were last changed on the command line, or saved by a version before this, cuts them again
  once on opening.
- **Double-click an `.encrust` project** to open it in Encrust: after the macOS app, the Windows
  installer or Store copy, or the `.deb` is installed. An open window takes the project;
  on macOS a drop on the Dock icon or `open` does the same. The `.AppImage` and the archives register nothing; use Open With.
- Open **any sliced file** Encrust can read, whoever made it, as a model: its layers are
  built back into a mesh that stands where it stood on the plate, so you can move it,
  support it again or cut it for another printer. Its supports and raft come back as part
  of the model, edges are rounded by about a layer height (0.05 mm at the finest), and layer steps stay. A notice
  shows how far the rebuild has got and can cancel it; a full 16K plate of 521 layers opens
  in about 3 s. A `.sl1` is slow to open (a minute for a full 16K stack). The window
  goes by the extension, so a file with the wrong one is read as a mesh; `encrust info`
  recognises a sliced file by its first bytes.
- Drag and drop onto the window, or use the **Recent** list, which shows a picture of each
  file in the window's light or dark colours and can be cleared from the start page or File →
  Open recent.
- The **File, Edit and View menus** list every action with its keys; one that cannot run says
  why under itself (Slice to a file with no model, Duplicate with nothing picked). On macOS they
  are in the system's menu bar, and the reason is the item's tooltip.
- Start from **Crustling**, the mascot, 30 mm across, downloaded from the project's
  repository on the first click and opened from disk on the next; or from one of **four
  built-in test prints**: detail test, exposure check, surface finish and fit gauge. The
  start page and the File menu's Test prints list all five, Crustling first; the browser
  build lists the four built-in ones only.

**You cannot:**
- Open other 3D formats (STEP, PLY, AMF and so on).
- Open a 3MF whose model is not UTF-8, such as an object named in Latin-1: it is refused
  as malformed.
- Open a project saved by version 3 or older of the project format.
- Open a project saved by Encrust 0.11 or later in Encrust 0.10 or earlier.

## Saving in a browser

- On a computer every file Encrust makes, a sliced one, a project, an exported model or a
  bug report, is a download.
- On a tablet or a phone that can share files, a card says the file is ready, and **Share**
  opens the system's sheet: save it to Files, or send it to another app or device. Several
  plates sliced at once are shared together. The arrow beside **Share** downloads them
  instead. Elsewhere the file is a download.
- Slicing fits itself to the memory the browser gives the page. Where a plate may still need
  more, a notice says how much it needs and how much is free: close it and put fewer or
  simpler models on the plate, or press **Slice anyway**.

## Exporting models

- **File › Export models** writes the picked models, or the whole plate when none is
  picked, as a 3MF or an STL for another program, a print service or a model site: each
  where it stands on the plate, repaired, cut, hollowed, with its drain holes cut out and
  its supports and raft. **Export without supports** leaves those out.
- A 3MF keeps each model, and its supports, as an object under its name; an STL is one
  list of triangles. Both are in millimetres, at the size the model was modelled: the
  printer's shrinkage correction is not applied.
- The command line does the same with `encrust export`; a browser downloads the file as a
  3MF.

**You cannot:** export OBJ or any other format; join a model and its supports into one
body (they are separate bodies that touch); keep in an STL which triangles were supports.

## Projects

- Save the whole job as an `.encrust` project: every plate, model, support tree, cavity and
  tool setting exactly as it stands. The print settings are not kept: a project opens with
  its printer's and resin's.
- While a project is being saved, a card at the foot of the view says so, and *Saved*
  follows once it is on disk. You keep working meanwhile; a second Save writes once the first
  is on disk, and closing the window, or Save and close, waits for the file to be written.
- A save cut short, by a full disk or a crash, leaves the project saved before it whole.
- It reopens instantly, without rebuilding anything, and the command line can slice it
  directly.
- Opening a project, from the menu, the recent list or by dropping it on the window, over
  models that are not saved asks first: save them, let them go, or keep working.
- Open a project saved by a newer Encrust, unless it needs what this one cannot read: then
  it says which version saved it, so you know what to update to. What this version does
  not know is left out, and Save asks for a new name, so the original keeps everything
  (ADR 0496). The command line warns, and `--project-out` will not write over it either.

## In the file manager

- A project and a sliced file show the picture of their plate as their icon in Finder on a Mac,
  in Explorer on Windows and in a Linux file manager that uses thumbnailers. On a Mac it stands
  on a dark card, with the Encrust logo in the corner for a project.
- On a Mac the space bar opens the picture large, a project's with the logo in the corner too.
- It comes with the `.dmg`, the Windows installer, the Microsoft Store copy and the `.deb`. On a Mac, open Encrust once
  first; it needs macOS 12 or later.
- *Open with* offers Encrust for everything it opens: `.stl`, `.obj`, `.3mf` and every sliced file
  but a `.zip`. It takes only `.encrust` for its own; the others keep the program that opens them
  until you choose Encrust.
- The files open in the window already open, several at once too. Of several projects one is
  opened, since a window holds one at a time; unsaved work is asked about first, and if you keep
  working, nothing of what you opened with the project is added.
- After the `.deb` is installed, a Linux software centre shows Encrust with its description.
- `encrust thumbnail` writes the same picture to a PNG.

**You cannot:** see a picture for a file that carries none, or for a `.zip`; get these icons from
the AppImage or the Windows archive; open the large picture from the
file manager on Windows or Linux; be offered an AppImage or an unpacked archive under *Open
with*, unless a tool of your own has added it to the system.
