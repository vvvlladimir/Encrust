# Checking the print before it prints

Part of [what Encrust can do](../features.md).

The **Check** tool reads the layers that will really be cured, after supports, hollowing and
smoothing, not the original model.

**It finds:**
- **Islands:** parts that start in mid-air with nothing under them, a model lifted off the
  plate with no supports included.
- **Suction cups:** closed hollows that pull on the film.
- **Thin sections and weak necks:** places too thin to hold. A neck is weak past the stress
  printed support tips were measured to tear at; tips spread under a part bend as the
  separate tips they are, as placement reads them, not as one stem of their area.
- **Hard peel:** the layers that pull the film hardest, the widest step and the levers. A
  section's pull follows its area, less for a thin strip than for a disc of the same area.

**It lets you:**
- Jump to the layer of each issue: the 3D view is cut at that layer, the issue is ringed
  on the cut, and the camera flies to it past the models and supports in the way.
- **Support every island** in one press. Each support Check stands, under an island or a weak
  neck, is built to the lightest shape of the automatic profile that bears what it holds,
  whatever profile the Supports panel holds; a recipe's run keeps its own profiles.
- **Fix the rest from the same panel:** vent a suction cup through the thinnest wall at its
  bottom, a notch along the plate for one that stands on it, hold a weak neck
  with as many supports, 0.6 mm across at least, as bring it under its limit (in their own
  **Weak necks** group), or Auto-orient for a pose without them; turn for the least peel, or open
  the lift settings on a printer that leaves them to the file. A cup on the plate with walls too
  thick to drill is left for you to lift onto supports or turn, and the notice says so; a cup
  with no wall thin enough and a neck with no underside to stand on are left to you, counted.
  A cup is only named when a full vacuum in it would pull 10 N or more. Thin
  sections have no fix here: nothing thickens a model.
- **Fix the plate:** Move to free space moves only the models in the way, turns one longer
  than the plate about the vertical by the least that fits it, and packs the whole plate when
  no clear place is left; Scale to fit scales a model too large for it, Combine opens on two models that meet, and
  Drill drain holes runs Drain's Auto on a hollow model with no way out.
- **Remove islands** from the file, then step by step remove whatever was left hanging.
  Put them back if you change your mind.

**Estimates:** print time, resin by volume and weight, and cost if the resin has a price.
Resin is counted from what is actually cured. Before slicing, the plate's card states
them from the meshes, and the time from the plate up to the top of what stands on it,
lift included: time, resin, weight
and price in view, the models' and the supports' share, vertices and triangles under
*Details*, which stays open or shut between runs. In Preview the card states the layer
shown: its exposure, the print time until it is done, the area it cures and the resin that comes to.
