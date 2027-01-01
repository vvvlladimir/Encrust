# Print settings

Part of [what Encrust can do](../features.md).

Every value here starts from the printer's and resin's settings and changes the plate in
hand only. Opening a project, starting a new one, adding a plate or restarting takes the
profiles' values again; a button at its foot takes them back at once. To change what every plate starts from, edit the printer or resin in Settings.

## Layers
- **Layer height.** When you change it, every exposure is moved along the resin's curve
  automatically. The old value is shown and can be restored with one press.
- **Adaptive layer height:** thick layers on steep walls, thin ones on gentle slopes, driven
  by a cusp target, with a thinnest and thickest layer.
  *Limit:* the printer must support variable layer height, and **no bundled profile claims
  it**, so you need a printer profile of your own with it turned on.
- **Several cutting planes per layer** for finer detail in each mask.

## Exposure
- Normal and bottom exposure, number of bottom layers, transition layers between them,
  falling evenly to the normal exposure of the layer height you print at.
- **Exposure bands:** a different exposure over a height range, as many bands as you like.
  The bottom layers always keep the resin's own exposure.
  *Limit:* some printers read only the file's header, so their exposure cannot change with
  height; Encrust says so. An `.sl1`, `.cxdlp`, `.cxline` or `.svgx` file has one
  exposure and one layer height for the whole stack, so bands and adaptive layers are refused
  for it.
- A `.cxdlp` or `.cxline` keeps exposures in coarser steps; the form says the time that will
  be printed when it is not the one you set.

## Edge smoothing (anti-aliasing)
- Ready-made looks: **Off** (raw masks), **Sharp**, **Balanced** or **Soft**; the section's
  heading names the greys and blur in use.
- Or set it by hand: edge blur, and a limit on the edge greys with their count.
- **Smooth layer steps:** a shallow overhang fades from one layer to the next instead of
  stepping. Works on undersides, which face the build plate when printing; tops and domes keep
  their steps, and so does the surface round each support contact, so it holds as firmly.
  It is a switch of its own: with anti-aliasing off, edges stay sharp and only the step
  fades. Off by default; the same switch is `--smooth-layer-steps` on the command line.
- Each resin carries its own, set in its settings; choosing the resin brings it to the plate.
- Edge greys are spread over the printer's grey range: on the
  ELEGOO Mars 2 and 3 series, for one, every edge grey is at least three quarters lit.
- How much grey reaches the printer depends on its format (see [File formats](file-formats.md)).
- Not offered for the Creality HALOT-X1, X1 Max, X1 Neo and SKY 2025, the PIOCREAT
  PioNext Mini and Ultra, or a printer that reads `.svgx`: their masks carry no grey.

## Motion and waits
- Lift distance and speed, retract speed, separate values for the bottom layers, each
  distance beside its speed. Where the printer takes two speeds, each move is set near the
  film and away from it: a lift slow off the film then faster, a retract fast then slow near
  the film; 0 mm leaves one speed and greys out the speed beside it. The bottom layers come down
  as far as they went up.
  Opening a `.ctb`, `.fdg` or `.phz` reads both speeds back, and the bottom layers' own
  light-off delay.
- A setting the printer's firmware runs itself is not offered either, and the file states
  the machine's default. On a tilting vat — the ELEGOO Saturn 4 Ultra, Saturn 4
  Ultra 16K and Mars 5 Ultra — there are no lift or retract settings, and the
  print time counts no lift; the Saturn 4 Ultra and the Mars 5 Ultra wait by resting only.
  Older Chitu machines have no light power or transition layers, Anycubic and Halot machines
  wait with the light off, and a Halot Mage's bottom lift is fixed.
- The form says when the plate would never lift, or would not come back as far as it lifted,
  and when the light has no power.
- Wait before lift, after lift and after retract, light-off delay. A resin that rests can
  rest the bottom layers apart; until changed they rest as the others. A `.goo` states
  both to any machine, a `.ctb` only to one that reads per-layer settings (ADR 0479).
- Light power, and bottom light power where the printer supports it.

## Shrinkage compensation
- Scale each part to make up for resin shrinkage. Each part is scaled about its own
  footprint, so it does not slide its neighbours or lift off the plate. Supports are
  corrected together with the part they hold.
- Tolerance: move walls in or out, separately for the bottom layers and optionally every
  second layer. The layer picture in Preview and the layer's area show the moved walls.
- **Two calculators:** work out shrinkage from a measured test part (drawn vs. actual), and
  the extra time per layer from a finished print (predicted vs. clock).
- A compensation group can be switched off without losing its numbers.
- Compensation belongs to a resin on a machine; there is no per-job switch.
- **Buffer on HALOT machines:** the slow stretch near the vat and the wait after it, which
  the firmware runs itself, is a resin setting starting from the maker's numbers, written
  into the `.cxdlpv4`.
