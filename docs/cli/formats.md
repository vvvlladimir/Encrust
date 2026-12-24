# Formats and print settings

Part of [the command line](../cli.md).

The output extension picks the format (ADR 0047): `.goo`, `.prz`, `.ctb`, `.cbddlp`, `.photon`,
`.sl1`, `.sl1s`, `.zip`, `.crmaslice`, `.cxdlp`, `.cxdlpv4`, `.svgx`, `.cws`, `.fdg`, `.phz`, `.photons`, `.cxline`, one of the Anycubic extensions in
`docs/formats/anycubic.md` or `docs/formats/pwsz.md`, or a name with no extension for a directory of PNGs. Any other
extension is refused as a slip; a directory whose name holds a dot is typed with a `/` after it. A container
name is refused without `--printer` or `--profile`: the panel is what the masks are drawn on,
and a run that cannot write the file it was asked for fails rather than reports success.
A `.ctb` name is written at the revision the printer profile names: version 5, or the
encrypted container for a panel past 4095 pixels a side, as the printers read them
(ADR 0298, 0365). `--ctb-version 4`, `5` or `encrypted` overrides it, and is read only by a
`.ctb` name. A `.cxdlp` or `.cxdlpv4` name is written at the revision the printer
profile names, as the Halot Mage and X1 lines name 4, else at the one the name says
(ADR 0168, 0367). A `.goo` name is written at revision 5.1 where the printer profile names
it, as the Jupiter 2's does, else at 3.0 (ADR 0376).

Each container pays for grey differently. A `.cbddlp` carries it in eight one-bit passes, so
it is eight times the layer data of the others (ADR 0146). An Anycubic file carries four bits
of it in one pass, which costs nothing but loses an edge dimmer than 16 (ADR 0147). An `.sl1`
carries all eight bits and loses nothing, because its layers are PNGs, and so do a `.zip` and
a `.cws`. A `.cxdlp` carries eight bits, a `.cxdlpv4` three, six or seven by machine and a `.goo` 5.1 three. An `.svgx` carries
none at all: its layers are polygons, and a pixel is lit or dark at half coverage (ADR 0169),
so its printers take masks without grey (ADR 0495).
Those two cost by the panel rather than by the model, so a run writing one for a panel larger
than any of its own machines have — a `.cbddlp` above 1440 x 2560 px, an `.svgx` above
3840 x 2400 — says so before it writes a layer.

The resin's print settings can be typed for one run over its own numbers, as the window's
Print settings change the plate in hand (ADR 0459): `--exposure` and `--bottom-exposure`
seconds, `--bottom-layers` and `--transition-layers`, `--light-off-delay`, `--lift-distance`,
`--lift-speed`, `--retract-distance` and `--retract-speed`, `--wait-before-lift`, `--wait-after-lift` and
`--wait-after-retract` (any wait makes the printer rest rather than hold the light off), the
bottom layers' own `--bottom-wait-before-lift`, `--bottom-wait-after-lift` and
`--bottom-wait-after-retract` (ADR 0479), and
`--light-power` and `--bottom-light-power`, 0 to 255. A resin must still be named. Each number is
written as typed, whatever the layer height, over the resin's table for the printer; the plate
comes down as far as `--lift-distance` lifts it unless told otherwise, and a setting the printer
holds itself is refused (ADR 0517).

An `.sl1`, `.cxdlp`, `.cxline` or `.svgx` states one exposure and one layer height for the
whole stack, so `--exposure-at` and `--adaptive` are refused, by `estimate` as by `slice`,
rather than flattened under its name (ADR 0148). A `.cxdlpv4` carries both. A `.zip` is the other archive and carries both, because every number it states is per layer in its
`run.gcode` (ADR 0167).

`info` opens any of those containers, whoever wrote it, prints what the file states, and
then decodes every layer to check that it does: a header can be read from a file no machine
would print. A file whose name says nothing is recognised by its own first bytes (ADR 0149).
