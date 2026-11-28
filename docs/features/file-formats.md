# File formats

Part of [what Encrust can do](../features.md).

Every file Encrust writes is read back and checked. The output extension picks the format;
its revision (`.ctb` v4, v5 or encrypted, `.goo` 3.0 or 5.1) is the printer's own, set under
Output in its settings, so the save dialog lists each extension once.

| Format | Printers | Grey on edges | Notes |
|---|---|---|---|
| `.goo`, `.prz` | Elegoo, Phrozen | yes | `.prz` is the same file under Phrozen's name; the Jupiter 2 gets revision 5.1, the revision it reads, with eight levels of grey; not yet printed from. |
| `.ctb` v5 (v4 on request) | Elegoo, Creality, Phrozen, EPAX, Peopoly, QIDI, Wanhao, EMAKE3D, LYNcase | yes | Laid out field for field as the printers read it. |
| `.ctb` encrypted | Chitu boards with a panel past 4095 px a side | yes | Written for every such shipped printer. Read whoever wrote it. |
| `.cbddlp`, `.photon` | older Chitu-board printers | yes, in 8 passes | 8 times the layer data. Warns above 1440 × 2560 px. |
| `.pwmx` and the other Anycubic extensions | Anycubic | 4 bits | Edges dimmer than 1/16 are lost. The `.pm5s`, `.m5sp` and `.pm4n` of the Photon Mono M5s, M5s Pro and Mono 4 have not yet been printed from. |
| `.pwsz`, `.pm7`, `.pm7m`, `.pm4u`, `.pp1m` | Anycubic Photon Mono M7 line, Mono 4 Ultra, P1 Max | 4 bits | Edges dimmer than 1/16 are lost. Not yet printed from; the Photon P1 is not supported. |
| `.sl1`, `.sl1s` | Prusa | full 8 bits | One exposure and one layer height for the whole print; the bottom layers fade to it from the first one rather than holding. |
| `.zip`, `.crmaslice` (PNG layers + G-code) | Phrozen, Wanhao, Kelant, Zortrax, Carima | full 8 bits | Per-layer exposure and height are kept, and the bottom block's own light-off delay. No second lift or acceleration. `.crmaslice` is the same archive under Carima's name; not yet printed from. |
| `.cxdlp`, `.cxdlpv4` | Creality, PIOCREAT, PioNext | 8 bits (`.cxdlp`); 3, 6 or 7 bits by machine (`.cxdlpv4`) | Each `.cxdlpv4` machine gets its own layer codec; only the HALOT X1 Max's is checked against a known file, the others are not yet printed from. The 3-bit machines (HALOT-X1, HALOT-SKY 2025, PioNext Ultra) light a row in pairs of pixels, halving its resolution. |
| `.cxline` | PioNext D158, D160 | none (vector polygons) | Edges below half grey are dropped. One exposure for the whole print. Not yet printed from. |
| `.svgx` | FlashForge, Voxelab | none (vector polygons) | Warns above 3840 × 2400 px. |
| `.cws` | Nova3D, Carima | full 8 bits | Only the plain variant is written. |
| `.fdg` | Voxelab, FlashForge Foto | none (1 bit) | Edges below half grey are dropped. Not yet printed from. |
| `.phz` | Phrozen Sonic Mini | none (1 bit) | Edges below half grey are dropped. Not yet printed from. |
| `.photons` | Anycubic Photon S | none (1 bit) | Edges below half grey are dropped. One exposure for the whole print. Not yet printed from. |
| PNG folder | any | full 8 bits | No extension on the output name. |

Encrust also opens the `.pws` of the original Photon and Photon S, which it does not write.

**Convert** a sliced file to another format for another printer.
*Limits:* the masks are copied, never resampled, so the new printer's screen must have the
same size in pixels. The file is taken as cut for that printer: where the new format lays
the plate from the other edge, each layer is turned to match, so the part prints where it
stood. The file's own preview picture goes with it, cut to the new format's sizes; a format
with no picture (`.cws`), or one that does not decode, leaves the new one blank. A stack with
varying layer heights cannot be converted yet.

The window offers only the machines whose format Encrust can actually write.
