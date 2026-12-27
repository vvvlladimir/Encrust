# Supports

Part of [what Encrust can do](../features.md).

## Automatic
- **Grow the supports** for the models you picked: one, several, or the whole plate with
  Cmd-A (Ctrl-A off a Mac). With nothing picked, Grow waits, and a click on a model picks it. The button and
  the bin beside it count only the supports of what is picked, as do the groups in the
  preset's list; a group's bin there empties it on the picked models, and drops it only
  when no other model holds it.
  **Grow them again** builds the group in hand anew, or every group Auto builds to while
  Auto is chosen, in place of what stood in it; other groups stay and are grown around.
- Supports go only under what actually hangs over nothing, stay out of the model, and each
  one holds only the part it stands under.
- Supports, the automatic drain search and the trapped-resin scan are worked out at one
  analysis step, 0.05 mm, and no longer follow the printer's layer height.
- A point or a needle hanging down is held at its very tip, however thin, and every
  island Check would name is touched where it begins, even with a bite of nought; a speck
  too small for Check to name is left alone. Small islands are held closer than large
  ones, by areas and shares the support profile sets. A tip ends in a half ball as wide as
  its contact, centred on the surface, so even with a bite of nought half of it is in the
  part and its mark is a circle of the contact's width, however its head leans.
- A face looking straight down is held at the contact spacing, and one leaning just past
  the overhang angle at the wider **spacing on steep faces**; between them the spacing
  follows the angle. A long narrow part leaning just past the angle is held along its
  length, not only at its foot.
- **Edge offset** keeps automatic tips further from the edges of a face, so an edge or corner
  does not chip when they come off: at least that many millimetres from a tip's rim to the
  edge, up to half the contact spacing, nought to begin with. A part too narrow for it is still
  held, its tips as far in as they fit; the lowest point of a part, an island too small for
  the offset and a tip added where one carries too much may stand nearer an edge. Supports placed
  by hand stay where they were put.
- **Auto**, the first preset in the Supports card's list and the one a new plate starts on,
  sizes every support by what it holds: the model above an island or overhang shared among
  the supports holding it, each one's share from 100 mm³ taking **Auto Medium**, from
  500 mm³ **Auto Heavy**, anything less **Auto Light**; so a few supports under much of a
  heavy part are heavy, and the many under a wide base stay light. Auto places contacts
  3.0 mm apart under a face looking straight down and 5.5 mm under a steep one, holds faces
  leaning past 45°, and stands them on pillars of 1.0 mm (light), 1.3 mm (medium) and 1.6 mm
  (heavy). The end of a toe or spike under 2 mm
  across gets a contact of its own, however near one stands at its root. Each shape is a group of its own, tuned like any
  other, and the notice says how many of each were placed. A shelf put out in one layer
  is sized by its resin — from 7 mm³ medium, 12 mm³ heavy — and faces leaning past 20° just
  above it are held with it. A gentle slope too shallow to sag — past 10° from vertical
  — gets a few thin **Auto Stabilization** supports about 8 mm apart, on 0.27 mm tips and 0.7 mm pillars, so the part does not
  rock on the peel. While **Clean surface** is on, on the faces its brush painted Auto puts its
  contacts 1.3 times as far apart, all on Auto Light tips, and where one carries too much it
  adds a neighbour rather than a heavier tip. **Sizes**, at the foot of the shape mode, sets where each heavier shape
  starts; a merged support shows each tip in its own group's colour. Choose **Light**, **Medium**,
  **Heavy** or a preset of your own instead, and supports are built to it. The preset in
  hand, the automatic profile and its edited numbers are saved with the project and
  remembered between runs, and Undo takes them back. **Save** writes an edited Auto over the
  one that ships; Auto cannot be saved as a new preset, and no other automatic preset can be
  added. Auto saved in Settings, edited or reset to defaults, carries to a plate whose Auto
  was not edited; a plate with numbers of its own keeps them, marked edited.
- Every placement then reads what the film pulls on each tip, layer by layer, and
  strengthens a tip left with less than half again what it holds: Auto builds it one size
  heavier, and at its heaviest, or under one preset, puts a second tip beside it on the same
  underside, low enough to share the load before it peaks. Supports you placed are never
  changed. Auto's tips are 0.30, 0.35 and 0.40 mm, its steadying ones 0.27 mm.
- Then the supports are grown and read as they give: a long thin trunk bends more than a
  short one, a part bends above its highest support, and its weight pulls with each layer.
  Where a layer would move more than 0.1 mm under the pull, such as a wing held only along its
  lower edge, a support is added under it, higher up; where a trunk would buckle as the plate
  goes down or a tip would tear, the tip is strengthened as above. A support standing on the
  model moves with the part under it and passes its load down to that part's supports, and
  one tying a part to itself counts as holding nothing.
- Nearby tips merge into shared **branching trunks**, a higher tip running down onto the
  trunk of a lower one beside it. Where the part is in the way of a merge, the two drop
  straight down past it and merge lower. A support that has to step aside for room steps
  the least it can, a millimetre at a time. No strut of a merge runs
  longer than **Longest strut** (6 mm as shipped, 10 mm in Auto's light and steadying shapes) and no trunk carries more than **Tips
  per trunk** (6), so a wide spread of tips stands on several trees rather than one fan.
  Tips merge only where the trunk under them stands at least as tall as their branches are
  long, and no more than three branches meet at one joint.
  Trunks are cones sized by their height and load, and nothing carrying a load leans more
  than 45°. A tip's head meets its face square on wherever that is within 45° of straight
  down; off a steeper face it is turned back down to 45°, by at most 33°, so a support under
  a wall no longer runs out level. What is under it leans and bends.
- The trunks are built in the background after every change, so the window keeps
  answering on a dense model; until they are, the supports shown last stay, and slicing
  and the preview wait for them.
- With **Grid** on in the **Shape** mode, trunks stand on a square grid instead, 5 mm apart
  unless set (1–15 mm): each tip leans to its nearest node at 45°, the tips of one node
  share one trunk, and the bracing ties the rows evenly. A tip no node can take stands as
  it would without the grid.
- Only the tip touches the model, and its mark is the contact's width, at most 9 % wider on
  one side under a turned head. A support whose head would run into the part beside its
  contact, and that no small pillar can hold, turns its head up to 33° off its face or a
  shorter head. Failing that, its contact steps along the face, never past a wall, up to 1 mm
  to where a head fits. One that still has no room, or that rises from a face looking up with
  nowhere to come down, is not placed, by Grow or by a click. A tip on a curved or faceted underside
  that rises a little under its rim is seated there, not counted. A part from the pad's
  height and 0.2 mm over the plate stands on its own pad, its head cut short and straight, with
  no bulge at its neck or fillet round it, and a leaning trunk's fillet rings its axis; one
  lower than that stands on its head alone, run into the plate. A leaning support meets its pad,
  the raft or the plate with all of its end, cut level, never a rim in the air. A pad beside a
  part that cannot be moved aside is cut back on that side.
  Every support is checked once more as it is drawn, down to a rib thinner than itself; a
  merged one whose trunk meets the part is split into its two halves, each grown again.
- A tip that has no room leans until it finds some, as far as a 25 mm strut at 45° reaches.
  A support that still has no room is grown again on its own, from a turned head or a
  contact stepped up to 1 mm along its face. One that still finds none is left out of the
  print, never forced into the model. The tooltip of Grow gives one line for each reason: no
  room for its tip, on a face that looks up, or nothing to stand on. `encrust` prints the same
  counts and lists each reason in `--json`.
- Supports are drawn round, 12 sides to a pillar shaded smooth, with rounded joints, and
  widen into their pad on a curved fillet.
- Supports stand against the model **as it prints**: hollowed, its cavity, and drilled,
  its holes, so the crown of a drain hole or any bore is held up like other overhangs.
  **Grow the supports** holds a model up from outside; **Support the cavity**, shown for
  hollow models, grows the supports inside the cavity by the profile chosen above, and
  becomes **Delete the cavity supports** once they stand. With the section cut open, the
  supports inside can be clicked and edited like any other. A hole is seen once it has
  been cut exactly.
- **Lift off the plate** stands every picked model that high, so supports have room. It is
  the same number in Position and in Supports.

## Manual
- Supports are made in one **Supports** card. Four click modes sit in its heading: **Pick**
  standing supports, **Place** them one by one, **Area** to paint or block, and **Shape**.
- **Place** a support with a click; Alt-click removes it. Shift-click places a line of
  supports from the last one, evenly spaced at most **Line spacing** apart along the
  model's surface; dots show where they will stand before you click.
- In **Area**, **Paint** areas with a brush where supports must go, then **Fill** them at a spacing you
  set. You can fill the inside of an area or only its rim, filtered by surface angle.
  The rim stands an **offset** in from the edge (1 mm to start), with an optional
  **second rim** inside it; the inside starts its own offset in from the rim and is laid
  on a **grid**, in **rings** following the rim, or **scattered**. Rim and inside can each
  be built to a saved profile of their own, which gets a group, or to the group in hand.
- **Block** areas where no support may go, the other half of Area. Alt erases whichever of
  the two is in hand, and **Clear** takes all of it off the
  picked models.
- Click a standing support to select it, then rebuild, remove or move it to another group.
  Shift-click adds a part to what is picked, or takes it back out. Drag to move what is picked
  the way the cursor goes on screen, the point you took staying under the cursor, or hold Alt
  to move it level with the plate. The cursor turns to a hand over a part you can take. It
  follows the cursor everywhere; where it would run into the model or lean too far it turns red
  and a plate beside the cursor names why (touches the model, leans too far, no room for
  the foot, no surface to hold); let go there it stays where it last could stand. A tip slides
  over the model's surface, and a joint moved aside drops as far as its branches need. A foot
  on the model slides over it as you move, and stands on a face up to 75° as a grown one may; a
  head never turns off the face it holds, so a column whose head sits on its trunk bends on a
  knee instead. Over an edge the foot keeps to the plate or the model it stood on until that is
  2 mm away, so it switches once instead of jumping back and forth. Before a move is refused,
  the joints next to what you hold step aside or down by up to 5 mm to make room. The trunk,
  its foot and the joint on top move as one: the trunk stays upright and what it carries leans
  down to it at 45 degrees, onto the plate or the model, and goes no further than that lean
  reaches; no drag leaves a strut flatter than 45 degrees. Supports that stand on the one you
  move go with it, climbing its trunk where they would lean further than 45 degrees, and taking
  hold of one freezes what it stands on too. Removing a support, or growing it again, grows
  again the ones that stood on it, so none is left in the air. A tip dragged off a joint other
  branches share takes a neck of its own and leaves them as they were, and no drag turns a head
  more than 33° off the face it holds. Supports grown later may stand on the ones you edited,
  and are grown again if those go. Raising or turning a model keeps its edited supports on the
  plate; tilting or resizing it grows them again from the same contacts. While supports grow
  again after a model is moved or turned about the vertical, they are shown moving with it,
  not where it stood. The two ends of a support move
  apart: drag its tip and the foot stays, drag its foot and the tip stays, the support bending up
  to 45 degrees between them. A tip taken further than that stands straight on a foot of its own
  again. A small pillar does the same and keeps the bends you gave it; only where its tip is taken
  somewhere it cannot reach is it built again, as Grow would build it.
- What is picked carries **arrows** along the plate's X, Y and Z and **squares** between them:
  drag one to move it along that line or plane alone, the amount beside the cursor, in 1 mm
  steps with Shift. The same rules hold as for a drag on the part: a joint carried aside still
  drops as far as its branches need, and a tip keeps to the surface it holds. A support moved by
  hand may stand as near the model as 0.2 mm, whatever its Clearance. What cannot move
  up and down, a foot or a trunk with a head on it and that head's neck, shows only the handles
  level with the plate.
- Pick two or more supports of one model and **Merge into one** joins them into a single tree
  on one trunk, each tip kept however many there are; where the model is in the way or the
  trunk has nowhere to stand, the supports stay as they were and the stage says why.
  `encrust --merge-supports` does the same by the contacts `--json` lists, and a chat client
  by `set_supports`' `merge_at_mm`.

## Groups and profiles
- Supports belong to **groups**, one per preset, so one model can have heavy supports
  underneath and light ones on its details. A group appears when its preset first holds
  supports and is named for it; none is made or renamed by hand.
- The preset list at the top of the Supports card is also the list of groups: each preset
  that holds supports shows its colour and count, to switch to, hide or remove, and Auto
  lists the shapes it built under it. Choosing a group takes its preset in hand.
- A bin asks twice: the first click turns it red, the second removes. The bin beside the
  preset removes the group in hand with its supports, the one beside **Grow** every support.
- A thin support may stand on a thicker one from another group, and goes to it directly
  rather than first joining a thin neighbour, never past the tips the thicker one's trunk
  may carry. Tips of groups as thick as
  each other merge into one trunk, built to the group with the heavier tip; each tip keeps
  its own.
- Bundled profiles: **light**, **medium**, **heavy**, and the four shapes **Auto** builds
  to, **auto light**, **auto medium**, **auto heavy** and **auto stabilization**. Light,
  medium and heavy place contacts 1.8, 3.5 and 4.5 mm apart, each tip carrying a like share
  of what it holds, hold surfaces leaning past 40° (heavy past 45°), lift a part 2 mm and centre their tips on the part's surface without biting further. Duplicate one, edit it, save it under a new name,
  export it or import it. A bundled profile cannot be deleted. Settings lists the automatic
  shapes apart from the profiles chosen by hand. In a profile's form every group is there,
  from the tip down, tabs over it scrolling to each; branching, the grid, the raft and
  cross bracing turn on or off in their titles, saying while off what stands instead;
  a number changed since the last save is marked with an arrow putting it back, and
  **Reset to defaults** puts back them all, undoably. Edits are kept until **Save**;
  leaving the form with any unsaved asks whether to save or discard them. The automatic profile opens in a form
  of its own: where its supports go, the island, load and step that move a support to a
  heavier shape, how far above a step it reaches, and how gentle slopes are steadied; it
  is edited in place, never duplicated or exported.
- Each model remembers the profile it was edited with.
- A profile saved again, in Settings or by **Save** in the card, reaches every group built
  to it at once and rebuilds its supports; a number changed on the plate, or on one model,
  stays. A project opens as it was saved: where a profile was saved since, opening names
  its groups, and **Update to the saved profile** under **Save** takes it up, the plate's
  edits kept. `encrust --update-profiles` does the same for a project.

## What a profile lets you shape
- **Tip:** a plane or a sphere contact, with its diameter, contact spacing, how deep it
  bites into the part (nought centres the tip's rounded end on the surface).
  A sphere also has a neck, how wide its cone leaves the ball: wider holds better and leaves
  the same mark. Every strength the supports are judged by is read where the tip is narrowest,
  for a sphere usually its neck.
- **Body:** diameter, overhang angle, branch angle, branching on or off, merge distance,
  longest strut, tips per trunk, maximum length, standing on the model on or off.
- **Clearance:** the air a support keeps from every surface beside it, tip included; the face
  the tip holds is not beside it. A tip too near a wall steps up to 1 mm along the face, its head
  as straight as before, by Grow or by a click. Where that much air fits nowhere, the support still
  stands and the tooltip of Grow counts it; `encrust` prints `under clearance` and lists where in
  `--json`.
- **Small pillar:** a separate thin shape for short supports from the part to the part.
  Tips that could each stand as one are not merged into a full support on the part. Each
  end is rounded and meets the part square on, leaving a round mark of the pillar's
  diameter, and a small pillar runs as one straight strut wherever one fits. A small pillar
  is at most 30 of its diameters long; a longer one keeps the regular width.
- **No room for a head:** a contact a hair too near a wall moves up to 0.3 mm along the face
  to where a regular support fits, and one near an edge moves in until its whole tip lies on
  the face. Where it has no room even so — in a crevice, beside a lip
  — a small pillar holds the spot instead, leaning up to 45 degrees to find a face to stand on.
- **Base:** the pad's shape (round, cube, prism or tapered), its size, flare and wall slope.
- **Raft:** **Skates** (a saucer-shaped slab), **Grid** (rim and bars) or **Connected** (a
  pad under each foot, joined by strips), drawn to the model's outline (hull) or a
  rectangle, with margin and thickness. A supported model stands up by that thickness, on the
  command line and for a chat client too; cut, split or pressed with a texture it loses its
  supports and comes down by as much, never below the plate. The raft is the plate's, whichever model is picked,
  and is kept when the window reopens. A model a project gave a raft of its own keeps it
  until **Use the plate's raft**.
- **Bracing:** braces between tall trunks, from one of four presets (Standard, Strong,
  Tall, Small) or, under **Fine-tune**, by the numbers: where the first brace goes, how
  often they repeat, and whether the bottom, middle and top of each pair are zigzagged or
  crossed, the bottom and top over how many levels. A tall trunk the bracing leaves free
  at the top is propped by one or two buttresses leaning out to the plate.
