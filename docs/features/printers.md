# Printers, profiles and sending

Part of [what Encrust can do](../features.md).

## Printers and profiles

**First setup:** while the plate has no printer or no resin, a notice at the foot of the
window says which, with **Set up** to open **Machine and resin**. There, an empty list of
printers offers **Add a machine** and **Import a machine**, and a printer with no resin
offers **Add a resin** and **Import a resin**. A file dropped on the window is imported
rather than opened: as a resin while a printer's resins are in view, or when it is a sliced
file or a resin profile, and as a printer otherwise. The first printer and resin you add
are the ones the plate prints on, with no second click.

**Printers:** about 200 bundled profiles from Anycubic, Elegoo, Creality, Phrozen, EPAX,
FlashForge, Nova3D, Peopoly, QIDI, Wanhao, Prusa, Kelant, UniFormation, Voxelab, HIFUN,
ApexMaker, EMAKE3D, Newbie Box, JAMG HE, LYNcase, Carima, Zortrax, PIOCREAT and PioNext,
the Creality HALOT X1, X1 Max, X1 Neo, SKY 2025, MAGE S, PLAY and R6 and the PIOCREAT C02
among them.
Search the library by name or brand, or add a **custom printer**.

**What a printer profile holds:** name and maker, screen size in pixels, lit area in mm,
build volume, the panel's mirror (Normal (LCD), Mirrored (LCD) or DLP projector, the maker's Normal, LCD mirror and DLP normal; the wrong one prints the model mirrored), the range of edge greys, output format and version, firmware
abilities (per-layer settings, variable layer height), the printers on your network it
sends to, and the limits its maker puts on each resin setting: a field takes nothing past
what the machine takes, and a value past what its maker advises is framed in red with the
span, and why where the maker says. `encrust slice` warns of both and writes the file.

**Resins:** **none are bundled**, on purpose. A correct exposure depends on your machine and
your bottle, so you create the first resin yourself. A resin holds exposure, bottom layers,
transition, light power, lifts, retracts, waits, density, price, colour with its opacity (picked, or typed as `#RRGGBBAA`) and compensation.
A profile file with a number out of range or a key Encrust does not know is refused by name.
One resin can be tuned differently for each printer. A resin taken from a printer is kept
until you set it up on another one.

**Switching in the top bar:** the machine and the resin in the chip each open a list: your
machines with their maker, the file they write and whether a printer they list answers;
the resins set up on the machine with their colour, kind, layer height and exposure. A
row takes it in hand; *Add a machine* and *Add a resin* lead to the window. In a narrow
window the chip names the machine without its maker.

**Take a resin from a sliced file:** in **Machine and resin**, press **Import** on a
printer's resins (**Import a resin** on a printer with none yet) and pick a file another slicer wrote for it; the resin is saved on that
printer. You get what the
file states: exposure and bottom layers always, and transition, waits, lifts, speeds and
light power where the format holds them (`.goo` holds all of them, `.sl1` only the
transition). Anything
else keeps our defaults, and so does a lift the file states as a placeholder, as files for a
tilting vat do. Colour, price and compensation are not in sliced files.

**Take a resin from another program's profile:** import the resin profile it exports, a
`.cfgx` or an `.ini`, the same way; it goes on the printer you have chosen, or else on the
one the profile names. A `.cfgx` brings everything its resin holds: exposure, layers,
waits, lifts, light power, compensation, colour, density and price. An `.ini` brings
exposure, the faded layers, the XYZ correction, the elephant-foot compensation, colour,
density and price per litre; it holds no lifts or light power for other machines. An
encrypted profile, and a bundle of several materials in one file, cannot be read.

**Flexibility:**
- Every profile (printer, resin, support, hollow and drain presets) is a plain TOML text
  file you can open and edit. Unknown keys are refused, so a typo fails loudly instead of
  being ignored.
- Your own profiles live in a folder of their own, layered over the bundled ones. Open it
  from Settings.
- A bundled printer you added keeps only the fields you changed; an update brings every
  other field, new ones included. One added in 0.5.0 or before is put back to the
  bundled profile once, its old file kept beside it as `.toml.bak`. A custom printer is
  never touched.
- An edited bundled support or automatic profile is kept whole and keeps its numbers
  through updates; **Reset to defaults** puts it back to the bundled one, which then
  changes with each update.
- A profile file of yours that no longer reads, after an update for instance, is left out
  and the bundled one of the same name is used. The start page and the stage say so and
  offer to reset those files to the bundled profiles. A broken profile of your own, which
  nothing replaces, is deleted with them after a question that names it. The note can be
  put away for the session; it comes back if another file breaks.
- Export and import any profile as a file. An import never overwrites one you already have.
  A file Encrust cannot read is refused with what that profile is imported from, and a
  printer imported as a resin, or the other way round, is named for what it holds.
- Profile forms have undo.
- A project names its printer and resin by id, so it opens with your own profiles. When you
  have its printer among your machines, the plate, the layers and the send target all switch
  to it; when you do not, the printer in hand stays and the stage says which one it named.

---

## Sending to a printer

| | Elegoo and Chitu boards (SDCP v3 and v1) | Prusa (PrusaLink) |
|---|---|---|
| Find on the network | automatic discovery, or add by IP address | added by host, not discovered |
| Send a file | yes, with a progress bar | yes, as one upload |
| Start the print | yes | yes |
| Pause, resume, stop | yes | yes |
| Live status (layer, progress) | yes | yes |
| Last prints, film wear | yes | no |
| Camera | turns it on and gives you the RTSP address | no |

- With a printer set up, the window looks for printers on the network when it opens and
  every 30 s while it is open, and Scan again looks at once; with none set up, it does not
  look.
- **From a browser:** Chrome and Edge, on a computer and on Android, send to Elegoo and Chitu
  boards that speak SDCP v3, start, pause and stop the print and show its progress. A page
  cannot search the network, so type the printer's address in Settings, Network; the browser
  asks once whether the page may reach your local network. A file whose name is already on the
  printer is sent under a numbered one, `cube-2.goo`. In Safari and Firefox the sliced file is
  downloaded, or shared from a tablet or a phone.
- Printer cards in the window show each printer's status, a picture of the plate, and its
  controls. Stop needs a second press, because a stopped print cannot be resumed. In a browser
  the picture shows for prints sent from that browser.
- Slice to a file from the plate's card, or, while the printer answers and is free, slice
  and send in one press from the button over it: a notice at the foot of the view shows the
  slicing and the upload, its Cancel stopping either, while the button is held, its tooltip
  saying which runs; then the same button starts the print on that printer, Slice to a file
  the square beside it. Choose another printer and the button reads Send: it sends the file
  already sliced, as it is, while nothing on the plate or in its print settings has changed
  since. The card names the printer and what it is doing; a press on it lists the others and
  scans again. A printer busy printing gets no file: Slice
  saves it instead, its tooltip says why. **File > Slice to .goo** (Cmd Enter, named for the
  format in hand) writes a file too. A file goes to the printer it was sent to even if you
  switch plates while it is sliced.
- **A printer for each plate.** The printer picked on the card is remembered by the plate in
  front and saved with the project, so two plates on two printers of one model go each to
  its own. **Send all N plates…**, from the arrow on the card's button or the File menu,
  opens **Send plates**: every plate with its printer, resin and the machine it goes to,
  each changed right there (and undone like any edit), and a switch to leave a plate out.
  A plate on a printer with no network is listed but left for a file. **Send** slices every
  plate switched on on its own printer and resin and sends each to its own machine, one
  upload after another; a plate left on *First free* takes the next machine that answers and
  is not printing. It starts only when every plate switched on can go, and the row of one
  that cannot says why. Each plate keeps its Start print and its sliced file for Send.
- **File > Send a sliced file** sends a file sliced earlier, by Encrust or another program,
  as it is: pick it, watch its notice at the foot of the view, then Start print on the plate's
  card. It goes to the printer the plate's card names, once it answers and is free; a Prusa
  machine is offered only `.sl1` and `.sl1s`. `encrust printer send FILE HOST --start` does
  the same from the command line.
- A sliced file carries a picture of the plate for the printer's screen: what prints, the
  models and their supports in the viewport's resin and support colours, shaded smooth,
  darker in folds, with a line where one part passes in front of another, cropped to fill
  each preview the format holds, on that preview's own background. A model past the plate's
  edge is left out, and one across it is cut there, as in the layers.
- A Prusa login is kept in the window's settings, never in the profile.

**You cannot:** send from Safari or Firefox, send over PrusaLink or SDCP v1 from any browser, or watch the camera inside Encrust (open the
address in a video player).
