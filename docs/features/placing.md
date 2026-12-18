# Placing models on the plate

Part of [what Encrust can do](../features.md).

In every tool, Cmd-click (Ctrl-click off a Mac) a model on the plate to add it to the
selection or take it out, instead of what a click does in that tool. In the Supports card's **Area** mode, the
whole-surface fill is Cmd-Shift-click.

**Position tool:**
- Move, rotate and scale with typed numbers or the on-screen gizmo, in global or local axes;
  in local axes Move and Rotate take a step from where the model stands and read zero again.
  The circle between the arrows slides the model across the plate at its height, whatever
  the view; the Z arrow lifts or lowers it. Hold Shift to drag in 1 mm and 15° steps; a drag
  shows how far it has moved or turned beside the cursor, and where the model started.
- Scale uniformly or per axis, keep the proportions, scale to fit the build volume, or go
  back to the imported size.
- **Mirror** the model, or mirror a copy beside it.
- With several models picked, the fields show the last one picked; a turn, **Reset**,
  **On the plate**, a lift and a mirror act on every picked model, each about its own centre.
- **Lay on face:** click a face and the model lies on it.
- Put a model back in the middle of the plate — inside the plate inset where the printer keeps
  one, as the Mars 2, Mars 2 Pro and Mars Pro do — back on the plate, or lift it off by a set
  height, typed or a millimetre a press of − or +. Auto-orient keeps that height for a pose
  on supports, and a project keeps it; nought, or **On the plate**, hands it back to the
  support profile's lift. On the command line, `--lift`, kept as the window keeps it; `--center` stands it in the same middle. A model opened from a
  file starts there too, or, where another model stands there, on the free room nearest it,
  in the window, on the command line and for an agent alike. With no printer chosen, the
  window's plate is the standard printer's, the one the command line places on.

**Prepare for print:** from its row over the plate card — the recipe and the run — and in
the Edit menu, for the picked models or the whole plate, it runs the steps of the recipe
picked — the built-in `prepare` until you pick another of the built-in ones or one of your own
(`docs/design/recipes.md`), remembered between runs and taken back by undo — each model
decided step by step. A gate that holds, or a step that fails and does not skip, stops the
run at that step with the plate yours: mend it by hand, then **Continue** (the play button)
runs the step again and goes on, or **End** (the stop button) keeps the plate as it is, what
the run did before it one undo. Like `--prepare`, it turns a model you have not turned
by the auto preset, repairs one with defects, hollows a solid one at a 2 mm wall where that
saves enough resin, drills the holes that drain it with a vent, and stands it on the
catalogue's automatic supports, its cavity too. A model you turned keeps its turn, as
`--rotate` keeps it. Run again with the same orient step on models still standing as the
last run turned them, it stands each the next good way that search found instead of
searching again, as Auto-orient pressed again does. A recipe's other steps run as their tools do: `check` measures the
layers as Check does and, by its `retry`, supports the islands again; `arrange` is Arrange
plate; `save` writes the file as Slice to does, and sends it on to the printer when asked;
`pause` waits the same way, the plate yours to change, for **Continue** or **End**, even
when every step before it was skipped. A notice at the foot of the view names the step
under way and the share done, or why the run waits, with **Continue**, or **Retry** after a
failed step, and **End**; the row is held until the run ends. **Cancel** on the notice stops
a step under way and puts the plate back as the run, or its last **Continue**, found it,
and one undo takes a finished run back. While a step runs the
tools' own Auto-orient, Repair, Hollow, Check drainage, Auto and Grow wait. A recipe of yours that no longer reads or passes its check cannot be started, and
its run button says why. **Settings → Recipes** lists every recipe, the built-in ones
first: a built-in one opens to read and **Duplicate** makes a copy of your own, and **New
recipe** starts one of no steps; yours you rename, give variables, and change step by step —
the steps a chain of folded cards, each saying in one line when it runs and what it sets,
unfolded by a press and remembered so, and saying what it does behind its question mark —
add a step of any kind before, between or after the others, switch it off,
drag it by its grip to another place or move it up or down, remove it, type its condition (checked as you type, the error under the
field, and the button beside it listing every name a condition can read, what each means and
its unit, your variables and the functions, to put one in),
choose what a failure does, set or leave out each setting (a word by what it means, the
file's word beside it), work a number or a switch out by an
expression, add rules that choose other settings, and a gate's, a pause's or a check's own
fields. **Save** writes it only once it passes its check, under a new file name when you
renamed it, the picker following; a draft that does not pass stays in the form. **Delete**
asks by a second press; **Import** and **Export** carry a recipe as its file.

**Auto-orient:**
- Searches for the best angle for one of four presets: **fewest supports**, **least
  peel**, **shortest print** or **auto**, picked in Position beside **Auto-orient**; the
  plate-wide **Auto-orient plate** uses the same preset. The preset resets to auto when
  the window reopens; **Clean surface** and the brush size are remembered and undone with
  the other tool settings.
- The search shows its step at the foot of the view, with **Cancel**: first it scores the ways to stand,
  then prints the best of them to compare, on the printer chosen or, with none, on the standard
  Elegoo Saturn 4 Ultra. Cancel leaves the models as they stand.
- **Clean surface**, a switch under the presets, works with any of them: of the poses that
  put the fewest contacts where the model shows — within about one contact — the preset
  takes its best. A pose with a few more contacts on show is offered beside the choice
  when it wins at least a quarter more of the preset, such as a quarter less resin.
- The brush in the **Clean surface** row paints the faces that must stay clean, such as a
  face: alt to erase, **Clear what shows** to start again. The same switch and brush stand in
  the Where section of Supports, painting the same faces. While it paints, the move and turn
  handles are put away, so a stroke over them paints the model. Painted faces are drawn in
  rose while the switch is on. Once
  a model has any face painted, only the painted faces count as showing; with none, what
  shows is found from the shape: open surface with fine detail, while folds, the underside
  and smooth areas take the contacts. Painting is saved with the project and cleared when
  the model is reshaped.
- **Auto** balances supports, pull and print time for each model. It never lets one of
  supports, pull or print time go far worse for the sake of the others. Where some pose is
  about as good as the best on all three, it takes that one. Otherwise it takes the pose
  where each gives up the smallest, most even share of its best. Unlike the single
  presets, it never takes a suction cup or a pull past the warning.
- When there are other good poses, pressing **Auto-orient** again with nothing changed
  stands the model the next of them, round to the first, without searching again. A
  change to the model, its supports, its lift, the preset, the printer or the resin
  searches again. With a printer chosen, the notice shows each pose's supports, pull and
  height (the supports built as the plate builds them, by the automatic profile's sizes
  where one is chosen), green where it beats the pose before and red where it loses. Auto offers every
  trade that no other pose beats on all three; a single goal offers the poses it reads as
  just as good.
- You can cap the tilt with **Limit tilt** under the presets, off at first (for example "no
  more than 30° from how it stands now"). A cap of 0 leaves the model as it is. It is
  remembered and undone with the other tool settings.
- It never picks an angle worse than the current one.
- With a printer chosen, it only picks a pose that fits the build volume, supports and
  all, if any pose does. It turns a part about the vertical, even across the plate's
  diagonal, when that is the only way it fits.
- A turned model stays over the spot it stood on. It is slid only as far as needed to
  keep it on the plate.
- With a printer chosen, it tries its best few poses with their supports and counts the
  islands each would leave at the printer's own pixel and layer, down to specks a tenth of
  a millimetre across. A pose standing on the plate with something hanging off it is
  turned down by auto.
- Every preset but auto minimises its one problem alone. It takes the pose that reads
  least on it, however small the saving, and ignores suction cups, pulls past the
  warning, islands and supports with no room to stand; it only never picks a pose that
  would not fit the printer or that would balance on a point. Use **auto** to have those
  avoided, or fix them with the tools that do: **Drain** for a cup, Check for the rest.
- **Fewest supports** picks the pose with the least resin in its supports, raft included,
  whichever way up that is.
- **Least peel** takes the pose whose hardest layer pulls least on the film, whatever
  support it takes. The newtons are an estimate good to about a factor of three, not a
  measurement of your printer.
- **Shortest print** takes the pose with the fewest layers — the model's height plus its
  lift onto supports, since a layer takes as long whatever its area — whatever support
  it takes: a flat part lies flat, a figure on its side.
- It either leaves a model standing on the plate, with supports only under what hangs
  over it, or lifts it onto supports by the support profile's **Lift** — whichever the
  goal prefers. Your raft setting is counted either way.

**Past the plate:**
- Whatever stands past the build volume, model, supports or raft, is striped red in the
  view, and so is what reaches into the plate inset a printer keeps clear along its edges.
- Models standing into each other, or a model's supports or raft reaching into another
  model, are found once the plate stops moving, and the seam they cut is traced in a thin
  red line in every tool, only where the section leaves the models drawn, and never in the
  render view. Where many models meet, each seam is traced sparser. A model moved while the
  plate is searched starts a new search once it stops.
  Their rows in the models card are tagged **Meets**, naming the others on hover. Mirrored
  models use the same overlap test.
  Touching does not count, as the parts of a cut model left in place do, though models that
  touch print as one; a model's own supports, and supports or
  rafts meeting each other, never do. They would slice as one piece.
- The Check tool lists each of these under **On the plate** at once, before any layer is
  read: past the build volume (its overhang is cut off the layers) or in the inset (it
  still slices whole) once a printer is chosen, and meeting another model. A click on a row, or on a
  **Meets** tag, flies the camera there; on a meeting each further click goes to the next
  place. None of it stops the slice. The Check tool on the tool row carries a dot while any of
  them stands, before Check is opened: red past the build volume or for a meeting, amber for
  the rest, gone once each is fixed.
- Under **On the plate** too: a hollowed model with no drain hole, whose cavity prints full of
  resin, and a solid model a wall Hollow would build would save at least 10 ml and 40 % of
  the resin of, marked worth hollowing. A click picks the model and opens Drain or Hollow.
- Check reads the plate in the background once it has stood still for a moment, on half the
  cores and at half the panel's resolution, so the dot on the Check tool and its first list
  are there before Check is opened. Opening Check reads every pixel; until that is in, the
  quick list is marked and its fixes wait. An island near the smallest one named can be missed
  or wrongly named by the quick read, never by the full one. Nothing within the bottom layers
  is an island: their long exposure cures it to the plate. While Fix all or another recipe
  runs, Check reads nothing of its own: it reads again once the run ends or pauses.
- Check keeps each kind of issue on a card of its own, with its rows and the buttons that
  answer it: **Placement**, **Hollow and drain**, **Supports for another resin**, then in the layers **Islands**, **Suction cups**,
  **Weak necks**, **Hard peel** and **Thin sections**, one card open at a time. A fix folds its
  card to what it did, with Undo on the latest, and opens the next. What a fix could not reach
  stays on the card with the reason and with every button, the fix just made among them, so
  issues a later step brought back can still be answered. **Fix all** at the foot takes every automatic answer on
  the whole plate in a safe order, as one undo and with Cancel; `--recipe fix-issues` does the
  same on the command line. The arrows step through every issue, of the plate and of the layers
  alike, and go round. Move to free space and Arrange keep 2 mm from the plate's edge, and stand
  a model flush with it where that is all the room there is.

**Many models:**
- **Arrange the plate** automatically, largest model first, clear of a printer's plate inset,
  packed into as small a pile as it finds and turned a quarter about the vertical where that
  packs tighter; a model longer than the plate is turned about the vertical by the least that
  fits it. Models keep the gap from each other and from each other's supports and rafts;
  supports and rafts of two models may overlap. What finds no room is set down past the
  plate's right edge, never on another model; a plate whose models already all stand clear
  on it stays as it is rather than lose one.
- **Picking another printer** keeps every model where it stands, on every plate; only a model
  the new plate no longer holds moves, to the free room nearest it, as a project sliced on
  another printer from the command line does. Removing the last printer moves nothing.
- **Opening a model** stands it over the middle of the usable plate, then on the free room
  nearest; one too big for the plate is set down past its right edge.
- **Duplicate**, or lay copies out as an **array** of rows and columns: over the middle of a
  plate the model stands on alone, spread evenly where they fit, else beside the model; a copy
  with no free room on the plate is set down past its right edge, never on another model. A
  single copy, mirrored or not, stands beside its model, or on the free room nearest there.
  Arrange, copies and Move to free space keep models 3 mm apart. On the command line,
  `--copies`, `--mirror-copy` and `--array` lay them the same way, and an agent's edits run the
  same call. A model with nothing to stand on is not copied: the notice says so.
  A copy is cut and hollowed once, not once per copy.
- **Several plates in one project.** Move models between plates, duplicate a plate, slice
  one plate or all of them at once: **Slice all N plates** in the File menu, or the arrow
  at the right of the plate card's button once two plates hold a model.
- **A printer and resin for each plate.** The printer and resin picked are the ones of the
  plate in front; switching plates brings each plate's own, and a new plate takes those of
  the plate in front. Picking a plate's printer or resin is undone like any edit. Hovering
  over a plate's number shows its machine; its right-click menu puts every plate on it, which
  Undo takes back. A model moved to a plate on another resin, or on a plate whose resin you
  change, is named by Check under **Supports for another resin** until its supports are made
  again. Each plate keeps its print settings until the window closes. Slice
  all writes each plate in its printer's format: `.goo` for one, `.ctb` for the next, and
  names each file with its own printer and resin. A plate whose printer is not among yours
  holds the run back before anything is cut, and the notice names it.
- **All plates side by side** (the square at the right of the plate numbers once there are
  two, the View menu, or P): the plates in rows that fill a wide window, each at its
  printer's size in the middle of its place, with its number, printer and resin written on
  it, the ones beside the plate in front drawn muted, a model standing past its own plate's
  printer still marked there. Click one to bring it to the front
  where it stands, or press its number in the plate bar to fly the view over it; drag a model
  over one with the move handles to set it down there. Off by default; the plate bar works the same either way.

**Measure tool:**
- Distance between two points, angle, or the gap between two flat faces.
- Snap to a corner, an edge or the exact spot (hold Alt for free placement). It can also show
  dX, dY and dZ in the view.
- Measure from a support as well as a model: a click on a tip, a joint or the foot takes
  that point, one on a strut or the trunk the nearest point of its axis, or its nearer end
  when snapping to corners.
- **Measure along the surface:** the shortest way over the model between the two points,
  drawn on it and read beside the straight distance. Both points must be on one model. A
  long search shows its progress at the foot of the view, with Cancel.
- Two faces that are not parallel have no single gap, and the tool says so.
