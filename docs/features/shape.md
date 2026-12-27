# Changing the shape

Part of [what Encrust can do](../features.md).

## Cut
- The Cut tool has three modes in its heading: **Plane**, **Line** and **Parts**. What is
  kept, laying flat and the joints are the same for a plane and a line.
- Cut a model with a plane. Position the plane by height from the plate or by an offset
  from the centre of mass, and tilt it to any angle about the two other axes, turning about
  where it crosses its own; or click three points on the model, each taken exactly where it
  is clicked, and the plane passes through them. Three points on one line are refused. From the command
  line and an agent, a plane square to any direction, or through three plate points.
- The cut only divides: the halves keep the model's drain holes and channels, cut into them.
  A model whose holes cannot be cut into it exactly is left whole, and the window says so.
- **Join the halves** so they glue back true, choosing one of eight kinds:
  - **dowels**: sockets in both halves, with the dowels printed beside them, so both cut
    faces stay flat and can carry the supports where the glue hides them;
  - **pins**: pins on the lower half that go into the upper;
  - **cones**: pins that narrow to the tip by an angle you set, so the halves find their own
    place and nothing overhangs;
  - **magnets**: a socket in each half for every disc magnet, sized to the magnet, with
    0.4 mm of wall round it where 0.8 mm leaves no room;
  - **metal rod**: a hole in each half for brass rod or a paper clip, for a limb too thin for
    a pin; the notice after the cut and the report say how long to cut it;
  - **key**: a tongue round the cut face of the lower half that goes into a groove in the
    upper, for hollow walls too thin for a peg;
  - **dovetail**: a rail across a flat cut, wider at its top, that the halves slide along from
    one end, which is flush with the model; it runs the long way of the face, or turned as you set;
  - **ball joint**: a ball on one half held in a cup in the other, for a part that turns and
    leans over by an angle you set. Each connected piece of the cut face takes one ball.
    It needs a tough resin.
- Pins, dowels and cones are **round, D-shaped, hexagonal, square or triangular**, turned as you
  set; all but the round one keep the halves from turning on a single one. What stands on the
  lower half can be put **on the upper half** instead.
- **Place by hand**: click the seam, shown through the model, to put a fixing down, drag one
  along it, Alt-click to take one away. It starts from where they were spread. One that does not
  fit is red, with why, and is left out of the cut. Between parts, on the selected cut's own
  joint at the Joints step; a key and a dovetail are not placed. The points are not saved with the project.
- **The fit**: if the resin's tolerance compensation is off, its offsets are taken off the
  clearance, as for drain plugs.
- **Nothing comes out of the model**: every socket, groove and tongue keeps a wall from its
  sides as deep as it goes, and is moved in, made shorter or left out with why where there is
  no room. A dovetail's groove is open at the one end it slides in by, and a ball that tilts
  has the cut face cut away at its edge.
- Every separate piece of the cut face gets its own fixings, placed as far
  apart as it allows and only where both halves are deep enough to take a socket. Pegs can
  be sized from the width of each piece, with a gap you set. One peg can be made narrower,
  so the halves go together only one way.
- In a hollow model a pillar carries a socket over the cavity. Sockets are part of the
  half, not drain holes. The halves are built off the drawing thread, and the stage notice
  says how many went in and which pieces had no room. A half something stands on is not
  laid flat on its cut.
- Lay each half flat on its cut face.
- **Split into its parts**, in the Parts mode: bodies that touch only at a corner or along an edge become
  separate parts. A cavity, and the lattice in it, stay with their body. Pieces smaller than
  a size you set are scraps: one touching a part is joined to it, and a stray one is dropped
  rather than handed back as a part of its own. **Mark a part** and click on a thin part of
  the model, and Split cuts that part off flat where it narrows into the rest, leaving the
  rest of the surface as it was. A part only a fold of a scan's surface joins to the rest,
  with no material between them, is cut out whole along the gap round it; with no narrow join from the mark the stage notice says so
  and nothing is cut. The split runs off the drawing thread, and the stage notice says what
  it joined and dropped.
- **What fits** is shown before the cut, across a plane or along a line: the joint is seen
  faintly through the model, orange where it goes in and red where it does not; under the x-ray
  the model is the faint one. A size that does not fit, or fits fewer than asked, has a button
  that sets the largest at which as many go in as any size takes, and stays as typed until then. A
  joint built narrower, shorter, with a thinner wall or on fewer places says so before the cut
  and in the notice after it; the command line and an agent's report say the same. Pegs sized
  from the face show the size they are built at, on the cut selected.
- **Cut along a line**, in the window's Line mode, from the command line and an agent. In
  the window, each click on the model puts a point down, caught by the nearest corner or
  edge, or exactly where it lands (Alt). Click the line to add a point on it, drag a point to move it, Alt-click one to remove it, click the first point or
  press Enter to close the line, Backspace takes the last point back and Esc clears it.
  While the line is drawn the model is washed in two colours, the part and the rest, and a
  loop shows its film, all read off the drawing thread. A closed line cuts **Across** a
  smooth sheet or **Through**. A knife along an open line, through the whole model as it is
  seen; a loop round a wrist, neck or belt, cut along the line itself and closed by a smooth
  cap spanned over it, which cuts off the smaller side and leaves the rest of the model whole; or a loop pressed straight through. Hollow models are cut
  with their cavity. A line that crosses itself, or cuts nothing off, is refused. Every
  joint but a dovetail joins the two sides, a key following the seam, all standing the one way
  the part comes off; a key gets shorter, down to half, where there is no
  depth for it, and runs only where its groove stays inside. A
  seam that does not come apart along one direction, such as a knife that doubles back on
  both axes, is cut and left
  unjoined, with the reason. A pillar over a hollow model's cavity is for a flat cut
  only.
- **Cut into parts**, from the command line and an agent: the model is painted into the parts
  it is made of — head, arms, legs — by its folds, its necks and where it thins, and each is
  cut off along the border painted round its join, closed inside by a cap that bends
  with a bent knee or elbow rather than passing out through it, joined by the joint chosen. Low, middle or high
  precision gives fewer or more parts. A part that would come off along more than one loop,
  as a hand resting on a hip, or through a neck under 4 mm across, too thin for a joint, stays
  with the part beside it, so a small figure gets fewer parts. A loop that cannot cut its part off is named by its number and the two parts are left
  joined; a model that comes to one part is refused. The report names failed loops and gives
  each joint's fixing sizes, refusals and rod lengths.
- In the window's Parts mode, three steps. **Parts**: choose Low, Middle or High precision and
  press *Paint into parts*; the model itself is drawn in a colour a part, and hiding it hides
  them. Another precision chosen later paints it again. Progress and Cancel stand in a card at
  the window's foot. The list gives each part's size and says which do not fit the printer. Merge the selected parts, or paint by
  hand: a stroke carries the part picked, or the one it starts on, and Alt gives a part's
  faces to the parts beside. The border is drawn and cut as a smooth line, redrawn once the
  stroke is let go of. Pointing at a row shows that part alone in its colour. A click on
  the model, at any step, selects the part under it, drawn as a selected model, its border lit at Parts.
  **Cuts**: the loop between each two parts, along the border of their colours, a line as one drawn by hand; a click on it, here or at Joints,
  selects it and shows its points; picking one in the list brings the camera round to it and
  its points can be dragged over the model, the colours following once let go; a click on the selected line adds a point, Alt and a click on one removes it; removing one merges its two parts; Draw a cut
  adds a loop of your own. **Joints**: one set for every cut, or the selected cut's own, shown where they
  would stand, in red what does not fit; with every cut, how many are joined, and the cuts that
  get no joint are red on the model. A click on a cut on the model selects it to be given its own.
  Every stroke, merge, change of precision, removed, moved or drawn cut and joint can be undone; the
  painting comes back when a move of the model or the cut itself is undone.
  A moved cut is cut again with the cuts beside it alone, and
  what was read stays when another model or step is selected. A fixing stops short of the next
  cut and keeps clear of space claimed by another fixing. Fixings placed by hand claim space
  first, and a conflicting spot appears red with the number of the cut in its way. Keys and
  dovetails can cross each other on a thin part. Where the model would be in the way of a part going
  on, its fixings lean to the way it goes on furthest, and are no longer than that. Where some cuts get no joint, a
  click on that notice goes to each in turn, the camera coming round to it and the panel showing
  its own joint and why; change its size or shape, or place it by hand. Where some cut would get no joint, *Cut into N parts* waits and a notice names those
  cuts. Press *Cut anyway* to keep them plain. Changing the model, cuts or joints while the
  check is pending cancels the request. The cut is available once the contours finish updating.
  Press *Cut into N parts* again to use the new settings.
  *Cut into N parts* runs off the drawing thread, its card counting the cuts made, with Cancel; it
  cuts every loop as the Joints step shows it, then builds the joints shown. The
  parts stand where they were cut and one undo puts the model back. What was painted is not
  saved with the project. The command line and an agent cut along the same loops with
  `--parts-loops`, each with its own joint and fixings placed by hand where given, and
  `--parts-loops-out` writes the loops `--parts` found, to change and cut along; the report's
  `parts_cut.loops` gives them to an agent.
- A piece the cut leaves broken is repaired automatically. Undo puts the original back.

## Relief (texture, text and combining models)
- Three modes, switched at the head of the panel, each with its own settings and its own
  button at the foot.
- **Texture:** press the model's own texture, one of **twelve built-in textures** (leather,
  matte grain, carbon, basket weave, honeycomb, hex blocks, reptile, ripples, wood, bark,
  stone, rock), or **any picture** tiled over the model from three sides, into its
  surface. Set the depth (a negative depth sinks the picture in), the tile size, the angle
  and the precision. The model's own texture needs a model with UVs (OBJ or 3MF).
- The picture can be **inverted** (black raised, white left), **smoothed** to soften a
  noisy photo, and pressed **symmetrically** about mid grey, so white raises the surface,
  black sinks it and the model keeps about its size. The view shows the picture inverted
  and smoothed, as it will be pressed.
- **Leave flat:** faces within an angle you set of facing the plate, or of facing straight
  up, keep their shape, and the relief stops square at their edge — a base the model stands
  on stays flat.
- **Where:** paint the faces to press with a brush, alt to erase. Once a model has any
  face painted, the texture is pressed into the painted faces only, and the view shows it
  only there; the rest of the model keeps its own mesh untouched, and the press takes as
  long as the painted area, not the model. The relief tapers to nothing over a fraction of
  a millimetre at the edge of the paint. While the brush is on, nothing painted shows and
  presses nothing; with it off, nothing painted presses the whole model. The
  painting is saved with the project and cleared when the model is reshaped.
- A hollowed model keeps its cavity, blockers, holes and channels through a press or text,
  exactly as the cavity was cut. Text or a relief may go as deep as you like, and the model is
  not hollowed again. Text sunk through the wall cuts a real opening into the cavity, as a
  drain hole does. A mould, a model with an open floor or one resized since it was hollowed
  is hollowed again into the new surface; the notice says which. The supports are not kept.
- **Text:** click a model to write there, **raised** out of the surface or **sunk** into
  it, several lines if you like. Pick the **font** from the ones installed on your computer
  or the built-in IBM Plex Sans — type in the font field to find one by name — and set the
  letter height, the depth and the angle; a preview under the cursor shows what the click
  will write. **Flat** letters measure the
  depth from the face where you click and follow it no further than that depth, so nothing
  beside them is cut. **On the surface** bends every letter onto the face under it, so it
  stands the full depth out of a curved face or into it everywhere; on a steep slope the
  depth is measured along the direction you clicked from. Text is only ever cut
  exactly: a torn model is patched where it is broken first, one no patch can close is
  refused, and the model is left as it was.
  Scripts that join their letters (Arabic, Devanagari) are not shaped. The browser build
  offers only the built-in font.
- **Combine:** pick two or more models — the panel lists them in the order picked and what
  each does — move them into place with the on-screen gizmo, and **Union** them into one, **Subtract** the others from the one picked
  first, or **Intersect** them to keep only what they share. Closed models keep their sharp
  edges, a model made of parts pushed into each other included; a torn or folded model is
  patched where it is broken and combined exactly too. Only one no patch can close is
  combined through a field, its edges rounded to the lattice the notice names.
- Text and Combine replace the model, and Undo puts the original back. Both keep the
  cavities, holes and own hollow settings, but not the supports or texture. Combine keeps
  the cavity of every model it unites or intersects. A subtraction keeps the cavity of the
  model picked first, and the others cut by their outer surface. Where the models overlap,
  one model's wall stays inside the other's cavity. Each chamber this leaves needs its own
  drain hole. The result lands on the plate the models were taken from, at the height they
  stood, less the raft's thickness where one lifted them; the command line and a chat client
  do the same. Cmd click picks a model in Text mode without writing.
- A press, a stamp, a combination, a cut or a split runs off the drawing thread and can be
  cancelled from its notice at the foot of the view; a cancelled press stops inside the
  model it is on rather than finishing unseen. If the model is moved, resized, replaced or
  undone meanwhile, the result is dropped and the stage notice says so.
- While a press of one model, a combination or a split runs, its notice shows how much of
  it is done and the step it is on: a combination reads the models one by one, combines
  them and builds the result. A cut, a press into painted faces and a press of several
  models at once show a running bar only.
- The mode and the built-in texture chosen are remembered between runs.

## Hollow
- Hollow a model with a wall thickness and precision you choose. The thickness is the
  wall at its thinnest: on a coarse precision the wall comes out up to half a lattice step
  thicker rather than thinner than asked.
- The cavity holds only what can drain: a pocket smaller than a 3 mm drain hole's ball is
  left solid, and nothing of the cavity lands outside the model or loose inside it, even on
  a mesh with a stray film or shells crossing each other.
- A model made of overlapping parts gets one cavity through them rather than a cavity per
  part with walls along the faces where they meet, so it needs fewer drain holes.
- **Inside** grows the wall inward and leaves the outside untouched. **Outside** grows it
  outward, which gives you a mould of the model; a mould takes no infill and keeps no
  wall solid, so the panel hides both.
- **Bottom through** grows the wall inward like Inside and cuts away the floor the model
  stands on, so the resin runs out with no drain hole and the model shows the opening. It
  follows the plate: turn the model and it asks to be hollowed again. On the command line
  and through the agents' server a model scaled, or turned with its floor open, after it was
  hollowed is hollowed again at once to the same wall. Standing on the plate
  the cavity stays sealed until the print comes off, so add a small vent near the top. On a
  model with holes in its surface the floor is still drawn, though the layers are open.
- **Infill** inside the cavity, or leave it empty. Every pattern takes two numbers, the
  cell size and the density, the share of the cavity the lattice fills; the panel shows how
  thick the walls or struts come out and warns when they are too thin to print.
  - **Hive** (hexagonal cells) and **Grid** (square cells) stand on the plate, each cell
    joined to its neighbours by round holes sized to the cell, so one drain hole empties
    every cell. Walls come out flat and holes round, at any precision.
  - **Scaffold** is struts on the edges of a cube stood on its corner. None of them is
    level, so none starts in mid-air, and it braces the part sideways too.
- **Keep solid:** click spots on the model where the wall must stay solid (blockers). A
  blocker fits the thickness of the model where you click, or takes a size you set, which
  is how far it reaches past the wall into the cavity. Shift-click runs a rod on from the
  last blocker, to keep a whole limb solid. On the command line, `--keep-solid`.
- **Keep thin parts solid:** a switch in Keep solid, off at first, keeps the wall solid
  wherever the model is thinner than the thickness you set, so fingers, limbs and blades
  are not hollowed; a mould takes it too. On the command line, `--keep-solid-under`, and in
  a plate file's `hollow` and a recipe's hollow step, `keep_solid_under_mm`.
- With one model picked, the settings you change are that model's own and are there again
  when you come back to it; with none picked they are the plate's, which every other model
  uses. Fixed size or Fit to thickness, and the size, are the window's: whichever model is
  picked, and the same after a restart. You can save settings as named presets.
- While it runs, its notice at the foot of the view names the step the model is on and
  shows how much of the run is done.
- **Cancel** stops a run inside the model it is on, not only between models.
- Undo with **Make solid again**.

## Drain
- **Drill** a hole, with size, depth and taper, wherever you click: into a model or its
  raft. A click passes through a support tree; a support whose tip the hole drills out goes.
  A click on a hole already drilled at least as wide adds nothing; a wider hole over it is
  drilled, and so is one drilled on from its floor or wall, a narrower step for instance. A
  hole in the raft gets no plug.
- A hole or a channel cuts only the model it was made in and the raft under it, which the
  viewport shows open as they print, and never a support tree: a model set down in another's
  hole is printed whole. The cut is made for real in the
  background a moment after each change, and a change while one is under way stops it at its
  next step and starts over with every hole, plugs too, so holes can be clicked one after
  another without waiting; a model that cannot be read as a solid, even
  mended, keeps an approximate cut that also reaches what stands in it, and the window
  says so.
- A hole or a channel is **round** or a **polygon** of 3 to 12 sides that you can turn about
  its axis: turn a corner to the top of a hole in a side wall and its roof prints without
  sagging.
- A hole you click into a hollow model stops at the depth you set: it opens the cavity only
  if that depth reaches past the wall, and **Check drainage** says if it does not. Holes that
  **Auto** chooses, and those a trapped pocket's button drills, always go through into the
  cavity. A hole drilled before hollowing is part of the model's shape: it keeps its depth
  and its plug, the cavity keeps a wall around it, and it does not drain.
- **Plugs:** a switch on the Plugs heading, on at first and saved with the project, decides
  whether the holes you drill from then on get a plug: off, a new hole gets none and stays
  without one, and the plugs already laid stay where they are. A recipe, an agent and Check's
  repairs plug their holes as the command line does. A hole with a plug gets it standing on the plate beside its model as soon as it is
  cut, at the nearest spot clear of every model, support and raft, and on the plate wherever
  there is room left on it; where there is none, it stands past the plate's right edge and
  the window says so. Each plug is numbered after its hole. Adding or clearing a hole cuts
  only the plugs it changes: the others stay where they stand, arranged or moved by hand, and
  are numbered again where a hole before them went, on the command line and for an agent too,
  and a saved project remembers it. Changing the wall or the gap makes every plug again. A plug is what the hole took out of the wall, narrower all round by the gap you
  set (0.15 mm by default): the very piece of the model it took, so a hole over a cone's tip
  or an edge gives that tip or edge, and it closes flush. A hole drilled over an earlier one
  takes a plug with that hole through it, which the earlier hole's own plug closes; one
  wholly inside an earlier hole needs and gets no plug of its own. A tapered
  plug the gap narrows to nothing before its end stops there; a hole whose mouth the gap
  closes gets no plug, the window says so, and the other holes keep theirs. A model
  with flaws in its surface is mended for this first; one that cannot be mended gets plugs that follow its surface only
  approximately, and the window says so. The plugs are cut in the background from the model near
  their holes, all of it read, once for both, only where that cannot be done, with a notice at the foot of the view saying how far it has
  got and a Cancel that leaves the holes cut approximately and the new ones without plugs;
  the plugs appear once the holes are out, so a dense model keeps its old plugs for a moment after you change the holes or the gap; while you
  drag the gap, they follow when you let go. If the resin's tolerance compensation is off,
  its offsets are allowed for so the fit prints as set. Plugs are models like any other; a project opens with the plugs it was saved with,
  and a copied model gets plugs of its own.
- **Channel:** dig a tube of the hole's width and outline through a path of points, open
  only at its two ends.
- The hole's size, depth, taper and outline are the window's, kept after a restart, for
  whichever model you click; one picked model keeps its own plug gap, as in **Hollow**.
- **Check drainage:** Encrust follows the air through every layer and finds every pocket
  of resin with no way out, its progress and Cancel at the foot of the view, behind a wall as thin as a few hundredths
  of a millimetre. Pockets are painted in the view, and
  you can see through the model to find them.
- **Drill a hole into each** pocket automatically, at its lowest point.
- **Auto**, beside Check drainage, finds the holes itself in the picked models as they stand,
  hollowed, turned and lifted: a drain low on each pocket of trapped resin and a vent high on
  it, each kept only once a fresh scan shows the pocket empty, as `--drain-at auto` does. It
  runs with its progress and Cancel at the foot of the view; the holes are drilled as clicks drill them, with their plugs,
  one undo takes them all back, and a pocket no hole can drain stays painted red.
- Drain settings can be saved as presets too.
