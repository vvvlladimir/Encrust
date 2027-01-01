### The window's text in English, the language every other catalogue translates.
### A group comment names the source file its messages are read in; see docs/design/i18n.md.

## Shared by many panels

common-already-done = Already done
common-cancel = Cancel
common-export = Export
error-cannot-hand-over = cannot hand over { $name }
error-cannot-open = cannot open { $path }
error-cannot-read = cannot read { $path }
error-cannot-write = cannot write { $path }
profiles-delete = Delete
profiles-edit = Edit
profiles-every = Every profile
profiles-shipped = A profile this build ships cannot be deleted.
status-exported = Exported { $path }
status-opened = Opened { $path }
status-saved = Saved { $name }
table-profile = Profile
unit-deg = °
unit-g = g
unit-ml = ml
unit-g-ml = g/ml
unit-h = h
unit-m = m
unit-mm = mm
unit-mm2 = mm²
unit-mm3 = mm³
unit-mm-min = mm/min
unit-percent = %
unit-um = µm
unit-px = px
unit-s = s
unit-times = ×
value-deg = { $value }°
value-ml = { $value } ml
value-mm = { $value } mm
value-mm-min = { $value } mm/min
value-mm2 = { $value } mm²
value-s = { $value } s
value-um = { $value } µm

## panels/settings/general.rs

general-language = Language
general-language-system = As the system ({ $name })
general-language-untranslated = The window is not translated into the system's language ({ $tag }) yet, so it shows in English.
general-start = Start
general-start-page = Open on the start page
general-start-page-hint = Off, a run opens straight on the plate.
general-window-size = Remember the window size
general-appearance = Theme
general-appearance-system = System
general-appearance-light = Light
general-appearance-dark = Dark
general-appearance-light-sub = Slate and white
general-appearance-dark-sub = Graphite
general-appearance-now-light = Now light
general-appearance-now-dark = Now dark
general-appearance-hint = System follows the desktop as it changes, the viewport with it.
settings-page-appearance = Appearance
settings-group-help = Help
settings-find = Find a setting
settings-words-appearance = theme light dark system language interface size scale zoom larger smaller motion animation
settings-words-general = start page window size viewport zoom recovery autosave copy crash sliced files folder file name template profiles
settings-words-updates = update release version
updates-this-build = This is { $version }
general-viewport = Viewport
general-invert-zoom = Scroll down to zoom in
general-recovery = Recovery
general-autosave = Keep a copy of an unsaved plate
general-autosave-hint = Every two minutes, so an unsaved plate is not lost if Encrust stops unexpectedly. The copy is removed when you close the window.
general-motion = Motion
general-scale = Interface size
# Under the size chosen, when the screen is too small for the window at it.
general-scale-capped = This screen is too small for a larger window, so it is shown at { $percent }.
general-scale-help = The size of text, panels and buttons, not of the model. { $larger } and { $smaller } change it anywhere in the window. { $actual } goes back to the system's size.
general-reduce-motion = Reduce motion
general-sliced-files = Sliced files
general-sliced-dir-system = The save dialog opens here; forgotten, wherever the system last left it.
general-sliced-dir-none = Not chosen
general-choose-folder = Choose
general-forget-folder = Forget it
general-file-name = File name
general-file-name-reset = Back to the model's name
general-file-name-example = Now saved as { $name }
general-file-name-unknown = Not a placeholder, kept as written: { $tags }
general-file-name-help = What a sliced file is called, the extension added and what no file system takes made an underscore: {"{"}model{"}"}, {"{"}ext{"}"} its file type, {"{"}printer{"}"}, {"{"}resin{"}"}, {"{"}layer{"}"} in µm, {"{"}plate{"}"}, {"{"}date{"}"} and {"{"}time{"}"}.
general-profiles = Profiles
general-profiles-nowhere = This system has nowhere to keep your profiles.
general-profiles-dir = Your machines, resins and profiles are kept here.
general-open-folder = Open the folder

## panels/inspector/cut.rs

cut-plane = Plane
cut-select-model = Select a model to cut.
cut-height = Height
cut-offset = Offset
cut-measured-from-plate = Measured from the plate.
cut-measured-from-centre = Measured from the model's centre of mass.
cut-tilt = Tilt about { $axis }
cut-tilt-note = Turns the plane about the point where the axis passes through it. At zero in both, the plane is square to the axis.
cut-through = Through three points
cut-through-picking = { $left ->
    [one] Pick one more point
   *[other] Pick { $left } more points
}
cut-afterwards = Afterwards
cut-lay-flat = Lay the halves flat
cut-lay-flat-note = Each half stands on the face the cut left.
cut-joints = Join the halves
cut-joints-note = Fixings and sockets so the halves glue back true.
cut-joint-dowels = Dowels
cut-joint-pins = Pins
cut-joint-magnets = Magnets
cut-joint-key = Key
cut-joint-dowels-note = Sockets in both halves and dowels printed beside them, so both cut faces stay flat for supports.
cut-joint-pins-note = Pins stand on the lower half and go into sockets in the upper.
cut-joint-magnets-note = A socket in each half for every disc magnet, to glue them in.
cut-joint-key-note = A tongue round the lower half's cut face into a groove in the upper, for walls too thin for a peg.
cut-joint-frustum = Cones
cut-joint-rod = Metal rod
cut-joint-dovetail = Dovetail
cut-joint-ball = Ball joint
cut-joint-frustum-note = Pins that narrow to the tip: they bring the halves together by themselves and print without an overhang.
cut-joint-rod-note = A hole in each half for a piece of brass rod or a paper clip. The strongest joint for a thin limb, where a resin pin would break.
cut-joint-dovetail-note = A rail across the cut face, wider at its top. The halves slide together along it, in at the open end of the groove. Only for a flat cut.
cut-joint-ball-note = A ball on one half is held in a cup in the other, so the part can be turned and tilted.
cut-profile = Profile
cut-profile-note = The outline of a fixing seen along its axis. Any but the round one keeps the halves from turning on a single fixing.
cut-profile-round = Round
# A circle with one side cut flat, like the letter D.
cut-profile-d = D-shaped
cut-profile-hexagon = Hexagon
cut-profile-square = Square
cut-profile-triangle = Triangle
cut-rotation = Rotation
cut-rod-depth = Into each half
cut-depth = Depth
# How far the sides of a cone lean in.
cut-taper = Taper
cut-taper-note = How far the sides of the cone lean in from upright.
# How far the sides of a dovetail lean out.
cut-flank = Side angle
cut-direction = Direction
cut-direction-note = How far the rail is turned from the long side of the cut face.
cut-swing = Tilt
cut-swing-note = How far the part can tilt on the ball. At 0 it only turns; above that the cut face is cut away at an angle to make room.
cut-grip = Cup
cut-grip-note = How much of the height of the ball is inside the cup. More holds better but is harder to push in.
cut-clearance-note = Clearance is the gap on each side. When the resin's tolerance compensation is off, the clearance is reduced by the resin's own offsets, so the fit prints as set.
cut-joint-flip = On the upper half
cut-joint-flip-note = What stands on the lower half stands on the upper one instead. Across a line, the upper half is the part.
cut-place-by-hand = Place by hand
cut-place-by-hand-note = Click the seam to add a fixing, drag one to move it, click one with Alt to remove it. A red one does not fit where it is and is left out.
cut-place-by-hand-note-touch = Tap the seam to add a fixing, and drag one to move it. To remove one, turn on Remove above the model and tap it. A red one does not fit where it is and is left out.
# $lengths is one length, or several apart by a dot, each with its unit.
cut-rod-length =
    { $count ->
        [one] { $count } piece: { $lengths }
       *[other] { $count } pieces: { $lengths }
    }
# One line of a list; $why is one of the four below.
cut-spot-refused = Fixing { $index }: { $why }
cut-spot-off-face = off the cut face
cut-spot-at-edge = too near the edge
cut-spot-crowded = too near another one
cut-spot-another-ball = this piece of the cut face already has a ball joint
cut-spot-shallow = not deep enough here
cut-spot-taken = the joint of cut { $cut } is in the way
cut-per-piece = Per piece
cut-auto-size = Size from the face
cut-auto-size-note = Each piece of the cut face takes pegs as wide as it has room for.
# A reading: the size the pegs came out at when sized from the cut face.
cut-auto-built = Built size
# The widest peg's diameter by its length.
cut-auto-built-size = { $diameter } × { $length } mm
cut-diameter = Diameter
cut-length = Length
cut-thickness = Thickness
cut-width = Width
cut-clearance = Clearance
cut-keyed = One narrower
cut-keyed-note = One peg is narrower than the rest, so the halves go together one way only.
cut-cutting = Cutting the model
cut-cancelled = Cutting cancelled
cut-parts = Parts
cut-parts-mark = Mark a part
cut-parts-click = Pick the part on the model
cut-parts-unmark = Clear the mark
cut-parts-mark-note = With a part marked, Split cuts it off flat where it narrows into the rest of the model, and leaves the rest of the surface as it was.
cut-parts-smallest = Smallest part
cut-parts-smallest-note = A smaller piece is joined to the part it touches, or dropped if it touches none.
cut-fit-none = The joint does not fit here
cut-fit-none-why = The model will be cut without it.
cut-fit-try-key = Try a key: it may fit.
cut-fit-unjoined = The halves cannot be joined here
cut-fit-changed = The joint will differ from what is set
cut-fit-fewer-why = There is no room for the others.

# Tooltips of the button beside a size at which fewer fixings fit than asked.
cut-fit-take = Set { $value }, the most that fits
cut-fit-take-all = Set both sizes to the most that fits
cut-without-joint = The model will be cut without a joint. Undo puts it back.
cut-replaces = Two models replace one. Undo puts it back.
cut-cut = Cut
cut-split = Split
# The Cut tool's button in the Parts mode, cutting the model into all its parts at once.
cut-parts-cut-all =
    { $count ->
        [one] Cut into { $count } part
       *[other] Cut into { $count } parts
    }
cut-parts-unpainted = The model is still being painted into parts.
cut-parts-no-cuts = There is no cut to make: no part borders another.
cut-parts-settling = The cut lines are still being updated.
cut-parts-paint = Paint into parts

## cut.rs

cut-nothing-selected = nothing is selected to cut
cut-misses = the plane misses { $name }, so there is nothing to cut
cut-through-in-line = the three points lie on a straight line, so they do not define a plane; click them again
cut-undrilled = the holes in { $name } cannot be cut into it exactly, so its halves would lose them
cut-parts-paint-cancelled = Painting cancelled
cut-lower-name = { $name } (lower)
cut-upper-name = { $name } (upper)
cut-part-name = { $name } (part { $index })
cut-dowel-name = { $name } (dowel { $index })
cut-no-room-for-joint = The cut face has no room for a joint.
# A verdict under the joint's sizes, before the cut is made and in the notice after it.
cut-fit-some = { $placed } of { $asked } fixings fit.
# A changed size, by the name of its row: "Height: 1.50 mm instead of 2.00 mm".
cut-fit-smaller = { $size }: { $built } instead of { $asked }
cut-fit-thin-wall = Only { $wall } of wall is left round the joint.
cut-fit-most = { $size }: up to { $value } fits
cut-fit-most-together = { $size }: up to { $value } fits if the other size is reduced too
cut-fit-not-relief = the halves cannot be pulled apart in one direction
cut-fit-not-flat = a dovetail needs a flat cut
cut-fit-blocked = the halves cannot be pushed together in the joint's direction: the model is in the way
cut-fit-no-tip = the cone comes to a point: at this angle and diameter it can be at most { $most } tall
cut-fit-no-grip = the cup would not hold the ball: with this clearance it has to take in at least { $least }% of it
cut-joint-failed = The joint could not be built into the halves, which are left plain: { $reason }
# Each starts with a space: it follows the cut's position directly.
cut-with-pins =
    { $count ->
        [one] One pin stands on the lower half.
       *[other] { $count } pins stand on the lower half.
    }
cut-with-dowels =
    { $count ->
        [one] Both halves have a socket for one dowel, printed beside them.
       *[other] Both halves have sockets for { $count } dowels, printed beside them.
    }
cut-with-magnets =
    { $count ->
        [one] Each half has a socket for one magnet.
       *[other] Each half has sockets for { $count } magnets.
    }
cut-with-key =
    { $count ->
        [one] A key runs round the cut face.
       *[other] A key runs round { $count } pieces of the cut face.
    }
cut-with-cones =
    { $count ->
        [one] One cone joins the halves.
       *[other] { $count } cones join the halves.
    }
cut-with-rods =
    { $count ->
        [one] Both halves have a hole for one metal rod.
       *[other] Both halves have holes for { $count } metal rods.
    }
cut-with-dovetail =
    { $count ->
        [one] A dovetail joins the halves.
       *[other] A dovetail joins { $count } pieces of the cut face.
    }
cut-with-balls =
    { $count ->
        [one] One ball joint holds the halves.
       *[other] { $count } ball joints hold the halves.
    }
cut-bare =
    { $count ->
        [one] One piece of the cut face had no room for a fixing.
       *[other] { $count } pieces of the cut face had no room for a fixing.
    }
cut-done = Cut { $name } at { $axis } { $position } mm
cut-done-tilted = Cut { $name } across { $axis }, tilted { $degrees }°
cut-done-open =
    { $open ->
        [one] Cut { $name }; one cut loop was open and left uncapped
       *[other] Cut { $name }; { $open } cut loops were open and left uncapped
    }
cut-nothing-to-split = nothing is selected to split
cut-line-unfinished = Draw a line on the model first: two points, or three to close it.
cut-line-misses = the line leaves nothing of { $name } on one side, so there is nothing to cut
cut-line-not-solid = { $name } is not a closed solid, which a cut along a line needs; repair it first
cut-line-done = Cut { $name } along the line
cut-line-too-few =
    { $count ->
        [one] the line needs at least { $count } point apart from the others
       *[other] the line needs at least { $count } points apart from each other
    }
cut-line-crosses = the line crosses itself; put a point elsewhere
cut-line-flat = the loop goes round no area to cut across
cut-line-no-direction = the view the line was drawn in has no direction
cut-one-piece = { $name } is one piece
cut-split-done = Split { $name } into { $count } parts
cut-cleaned = Cleaned up { $name }, which is one piece
cut-split-joined =
    { $count ->
        [one] One scrap was joined to the part it touches.
       *[other] { $count } scraps were joined to the parts they touch.
    }
cut-split-dropped =
    { $count ->
        [one] One stray scrap was dropped.
       *[other] { $count } stray scraps were dropped.
    }
cut-split-failed = the model could not be split: { $reason }
cut-parted-off = Cut the marked part off { $name } where it joins the rest
cut-no-neck = there is no narrow join to cut at from the marked point
cut-mended =
    { $count ->
        [one] One piece was mended to close it.
       *[other] { $count } pieces were mended to close them.
    }
cut-parts-done =
    { $count ->
        [one] Cut { $name } into { $count } part
       *[other] Cut { $name } into { $count } parts
    }
cut-parts-one = no cut took a part off { $name }; it is left whole
cut-parts-failed-which =
    { $count ->
        [one] Cut { $cuts } took nothing off; its parts stay together.
       *[other] Cuts { $cuts } took nothing off; their parts stay together.
    }
cut-parts-unjoined =
    { $count ->
        [one] One cut was left without its joint.
       *[other] { $count } cuts were left without their joints.
    }
cut-parts-short =
    { $count ->
        [one] One cut has fewer or smaller fixings than set.
       *[other] { $count } cuts have fewer or smaller fixings than set.
    }

## panels/inspector/cut.rs

cut-keep-both = Keep both
cut-keep-lower = Lower
cut-keep-upper = Upper
# The two sides of a cut along a line: the side the line cuts off, and the model left.
cut-keep-part = Part
cut-keep-rest = Rest
cut-mode-plane = Plane
cut-mode-line = Line
cut-mode-parts = Parts
cut-line = Line

## panels/inspector/cut/line.rs

cut-line-empty = Press on the model to put the first point down.
cut-line-points = Points
cut-line-shape = Shape
cut-line-open = Open
cut-line-closed = Closed
cut-line-knife-note = An open line cuts like a knife: straight through the model along the view it was drawn in. Close it to cut round a part.
cut-line-take-back = Remove the last point
cut-line-clear = Clear the line
cut-snap-corner = Corner
cut-snap-edge = Edge
cut-snap-free = Free
cut-snap-note = Where a point goes: the nearest corner or edge where the surface turns, or exactly where you put it.
# A closed line either cuts across a surface spanned over it, or straight through the model.
cut-line-film = Across
cut-line-through = Through
cut-line-film-note = The cut runs across a surface spanned over the loop, and takes off only what the loop goes round.
cut-line-through-note = The loop is pressed straight through the whole model along the view it was drawn in.

## panels/inspector/cut/parts.rs

# The three steps of the Parts mode: painting the parts, going over the cuts between them, joining them.
cut-parts-step-parts = Parts
cut-parts-step-cuts = Cuts
cut-parts-step-joints = Joints
cut-parts-reading = Painting the model into parts…
cut-parts-precision = Precision
# The three counts of parts the model's own shape offers, fewest first.
cut-parts-precision-low = Low
cut-parts-precision-middle = Middle
cut-parts-precision-high = High
cut-parts-precision-note = How many parts the model is painted into, of three counts its shape offers: low gives a few large parts, high many small ones. Changing it undoes merging and painting by hand.
cut-parts-count = Parts
cut-parts-part = Part { $index }
cut-parts-size = { $x } × { $y } × { $z } mm
cut-parts-too-big =
    { $count ->
        [one] One part does not fit the printer
       *[other] { $count } parts do not fit the printer
    }
cut-parts-too-big-which =
    { $count ->
        [one] Part { $parts }
       *[other] Parts { $parts }
    }
cut-parts-merge = Merge the selected parts
cut-parts-brush = Paint by hand
cut-parts-brush-note = A stroke paints with the part selected in the list, or with the part it starts on. With Alt it gives that part's faces to the parts next to it.
cut-parts-brush-note-touch = A stroke paints with the part selected in the list, or with the part it starts on. Turn on Give above the model, and a stroke gives that part's faces to the parts next to it.
cut-parts-plain = Other ways to split
cut-parts-finding = Finding the cuts…
cut-parts-cuts = Cuts
cut-parts-cut = Cut { $index }
# Which two parts a cut runs between, as part numbers.
cut-parts-between = { $part } · { $other }
# A cut the user drew on the model, not one found between two parts.
cut-parts-drawn = Drawn
cut-parts-remove-cut = Remove the cut and merge its parts
cut-parts-draw = Draw a cut
cut-parts-cuts-note = Each cut runs round where two parts meet. Click one to go to it and drag its points over the model. A drawn cut takes off what its loop goes round.
cut-parts-joints = Joints
cut-parts-joints-all = Every cut
cut-parts-joints-chosen = Selected cut
cut-parts-joints-note = Every cut takes the joints set for all, unless the selected cut is given its own.
cut-parts-joints-reading = Finding where the joints go…
cut-parts-joints-joined = Cuts joined
# The value beside "Cuts joined".
cut-parts-joints-joined-of = { $joined } of { $cuts }
cut-parts-joints-plain =
    { $count ->
        [one] { $count } cut gets no joint
       *[other] { $count } cuts get no joint
    }
# Clicked, the notice selects the next such cut, brings the camera round to it and shows why.
cut-parts-joints-plain-go = Click to go to the next of them and see why.

## workspace.rs

tool-select = Select
tool-measure = Measure
tool-repair = Repair
tool-hollow = Hollow
tool-drain = Drain
tool-cut = Cut
tool-relief = Relief
tool-supports = Supports
tool-paint = Paint
tool-shape = Shape
tool-check = Check
tool-print-settings = Print settings

## shortcuts.rs

action-undo = Undo
action-redo = Redo
action-select-all = Select all
action-deselect = Deselect
action-duplicate = Duplicate
action-remove = Remove from the plate
action-toggle-shown = Hide or show the selected models
action-show-all = Show every model on the plate
action-close-line = Close the line
action-next-view = Next view
action-previous-view = Previous view
action-frame-view = Frame the view
# Draws every plate of the project in a row beside the one being edited, or only that one.
action-all-plates = All plates side by side
action-interface-larger = Larger interface
action-interface-smaller = Smaller interface
action-interface-actual = Interface at the system's size
action-settings = Settings
action-sheet = This sheet
action-find = Find
action-layer-on = One layer on
action-layer-back = One layer back
action-ten-layers-on = Ten layers on
action-ten-layers-back = Ten layers back
action-play = Play
action-new-plate = New plate
action-new-project = New project
action-open-project = Open a project
action-save-project = Save the project
action-save-project-as = Save the project as
action-import-model = Import a model
action-slice = Slice
shortcut-group-tools = Tools
shortcut-group-plate = The plate
shortcut-group-window = The window
shortcut-group-layers = The layers
shortcut-group-files = Files
shortcut-group-view = The view
shortcut-group-pointer = Mouse and trackpad
gesture-move-focus = Move between the controls
gesture-move-focus-keys = Tab, Shift Tab
gesture-press-focus = Press the control in focus
gesture-press-focus-keys = Enter or Space
gesture-leave-focus = Leave the control in focus
gesture-leave-focus-keys = Esc
gesture-add-selection = Add to the selection
gesture-add-selection-keys = Cmd click
gesture-pick-between = Pick everything between, in the list
gesture-pick-between-keys = Shift click
gesture-orbit = Orbit
gesture-orbit-keys = Drag
gesture-pan = Pan
gesture-pan-keys = Right drag
gesture-zoom = Zoom
gesture-zoom-keys = Scroll
gesture-zoom-mask = Zoom into the mask
gesture-zoom-mask-keys = Scroll or pinch
gesture-move-mask = Move the mask
gesture-move-mask-keys = Drag
gesture-whole-mask = Show the whole mask
gesture-whole-mask-keys = Double click
status-removed-models =
    { $count ->
        [one] Removed { $count } model
       *[other] Removed { $count } models
    }

## panels/shortcuts_sheet.rs

shortcuts-title = Keyboard shortcuts
shortcuts-find = Find a key
shortcuts-all = All keys
shortcuts-list-keyboard = Keyboard
shortcuts-list-pointer = Pointer
shortcuts-changed =
    { $count ->
        [one] { $count } changed
       *[other] { $count } changed
    }
shortcuts-none-found = No key by that name
shortcuts-taken = { $keys } already does { $action }
shortcuts-taken-why = Replace takes it from { $action }, which keeps its other keys.
shortcuts-replace = Replace
shortcuts-keep = Cancel
shortcuts-reset-all = Reset every key
shortcuts-reset-all-asked = Reset every key?
shortcuts-reset-all-tooltip = Every action goes back to the keys it came with
shortcuts-stop = Stop without keeping it

## ui/widgets/binding.rs

binding-change = Press to record another key
binding-listening = Press the keys
binding-done = Done
binding-stop = Stop without keeping it
binding-add = Add a key
binding-clear = Take this key off
binding-reset = Back to the keys it came with

## settings.rs

settings-page-supports = Supports
settings-page-hollow = Hollow
settings-page-drain = Drain
settings-page-recipes = Recipes
settings-page-general = General
settings-page-updates = Updates
settings-tab-resins = Resins
settings-tab-machine = Machine
settings-tab-network = Network
settings-new-resin = New resin
settings-new-printer = New printer
settings-new-profile = New profile
settings-new-recipe = New recipe
settings-copy-name = { $name } copy

## supports.rs

supports-placing-place = Place
supports-placing-fill = Fill
supports-placing-block = Block
supports-placing-erase = Erase
supports-nothing-visible = Nothing visible on the plate to hold up.
supports-pick-a-model = Pick a model to grow its supports. Cmd-click adds another model.
supports-pick-a-model-touch = Pick a model to grow its supports.
# Beside the cursor while a carried support is refused: what stops it standing there.
supports-refused-collides = Touches the model
supports-refused-leans = Leans too far
supports-refused-no-footing = Nowhere for the foot to stand
supports-refused-no-hold = No surface for the tip to hold
supports-refused-too-long = Too long for a small pillar
supports-nothing-visible-error = nothing visible on the plate to hold up
supports-placed =
    { $count ->
        [0] Nothing on the plate needs holding up
        [one] Placed { $count } support
       *[other] Placed { $count } supports
    }
supports-cancelled = Placement cancelled
supports-placed-sized =
    { $count ->
        [one] Placed 1 support: { $light } light, { $medium } medium, { $heavy } heavy and { $steady } steadying
       *[other] Placed { $count } supports: { $light } light, { $medium } medium, { $heavy } heavy and { $steady } steadying
    }
supports-auto-no-shape = { $name } builds to the support profile { $id }, which is not in the catalogue
supports-no-automatic = The catalogue has no automatic support profile
supports-no-profile = The catalogue has no support profile { $id }
supports-group-name = Group { $index }
supports-cannot-grow = The supports could not be built: { $reason }
supports-growth-stopped = Building the supports stopped without an answer
surfaces-cannot-build = The surface supports stand on could not be prepared: { $reason }
surfaces-build-stopped = Preparing the surface supports stand on stopped without an answer

## panels/title_bar/agents.rs

# The agents' ring, as a screen reader names it.
agents-title = Agents
# A group of the list, one an agent: its chat client's name, then what it does now.
agents-working = { $client } · working
agents-idle = { $client } · waiting
# A second agent of the same chat client, numbered.
agents-numbered = { $client } { $number }
# The name of an agent whose chat client gave none.
agents-unnamed = Agent
# Under an agent while it opens a model as a new job, before the job has a revision.
agents-opening = Opening a model…
# Under a model's name in the list: its latest revision and what the check found in it.
agents-revision-clean = Revision { $revision } · no problems found
agents-revision-problems = Revision { $revision } · problems found
agents-revision = Revision { $revision }
agents-revision-project = Revision { $revision } · project
# Under a model's name while its agent works on it: what the agent does now.
agents-starting = Revision { $revision } · starting
agents-checking = Revision { $revision } · checking
agents-drawing = Revision { $revision } · making pictures
agents-writing = Revision { $revision } · writing the file
agents-sending = Revision { $revision } · sending to the printer
agents-reading-print = Revision { $revision } · looking at a print
agents-changing = Revision { $revision } · changing the model
agents-show-tooltip = Show this revision on the plate
agents-open-project-tooltip = Open this project
agents-hide-tooltip = Hide from the list until the agent takes another model
agents-delete-tooltip = Delete this job and its revisions from the disk
# The delete button while the agent runs a tool on this job.
agents-delete-busy-tooltip = The agent is working on this job
# The agents' ring on hover, a line an agent at work: its group name, the model, what it does, and for how long.
agents-ring-line = { $agent }: { $model }, { $detail }, { $time }
# The same while the agent works on no model yet.
agents-ring-busy = { $agent }, { $time }
# A row under the agents when one's chat client extension is of another version than this window.
agents-extension-update = Update the chat client extension
agents-extension-version = Extension { $extension } · window { $window }
agents-extension-update-tooltip = Download and open the extension of this window's version
agents-follow = Follow agents
agents-follow-tooltip = Run each revision an agent saves on the plate straight away

## link.rs

# A chat client prepares a model over MCP; each change it keeps is a numbered revision of its job, shown again on the plate.
link-replaying = Showing revision { $revision } of the chat client's job { $job }
# The name of the plate an agent's job stands on, when the model's name is a plate's already.
link-plate-numbered = { $model } { $number }
# A revision the user asked to see from the agents' list that was made by edits on the plate shown, so it is there already.
link-revision-on-plate = revision { $revision } of the job { $job } was made on this plate and is on it already
link-revision-unreadable = cannot read revision { $revision } of the job { $job }
# The agents' list named a job whose folder name is not a job's.
link-no-job = there is no job named { $job }
# The system stopped the window from reading a revision's plate off the drawing thread.
link-plate-unread = cannot read the revision's plate

## measure.rs

measure-snapped-corner = on a corner
measure-snapped-edge = on an edge
measure-snapped-free = free

## panels/inspector/supports.rs

supports-grow-inside = Support the cavity
supports-grow-inside-tooltip = Takes away the supports inside the cavities of hollow models and grows them again by the profile above. Grow the supports holds a model up only from outside.
supports-remove-inside = Delete the cavity supports
supports-remove-inside-tooltip =
    { $count ->
        [one] Takes away the { $count } support standing inside the cavities of hollow models, one edited by hand included.
       *[other] Takes away the { $count } supports standing inside the cavities of hollow models, ones edited by hand included.
    }
supports-removed-inside =
    { $count ->
        [one] Took { $count } support out of the cavities
       *[other] Took { $count } supports out of the cavities
    }
supports-where = Where
supports-clean-surface-about = Paint the faces meant to be seen. An automatic run sets the contact spacing wider there and uses its lightest tips.
supports-picked = Picked
supports-picked-help = Grow again hands the picked supports back to the automatic run, and the next growth builds them afresh. To the group builds them to the profile of the group in hand. Merge joins supports of one model into a single tree on one trunk.
supports-stat-parts = Parts
supports-stat-supports = Supports
supports-move-to-group = To the group
supports-grow-these-again = Grow again
supports-merge-these = Merge into one
supports-merge-refused-collides = These supports cannot be merged: the model is in the way.
supports-merge-refused-leans = These supports cannot be merged: a strut would lean too far.
supports-merge-refused-no-footing = These supports cannot be merged: the trunk has nowhere to stand.
supports-merge-refused-no-hold = These supports cannot be merged: a tip has no surface to hold.
supports-merge-refused-too-long = These supports cannot be merged: a small pillar would be too long.
supports-remove-these = Remove these supports
supports-grow-again = Grow them again
supports-grow = Grow the supports
supports-grow-tooltip = Cuts { $scope } to find what hangs over nothing.
supports-placing = Placing supports
supports-sizes = Sizes
support-sizes-help = A support is built heavier where it holds more. A support's share is the volume of model above its tip under an island or overhang, divided among it and every support above it; a step is sized by the resin it puts out in one layer. Each value is the least at which a support is built to that shape.
support-islands-help = Tips under a small island stand closer together than the contact spacing. From the first area below they stand wider apart, and from the second at the full spacing.
support-island-wider = Wider island spacing from
support-island-full = Full island spacing from
supports-place = Place
support-size-share = Share for { $shape }
support-size-step = Step for { $shape }
support-group-steps = Steps
support-group-steadying = Steadying
support-steps-help = A step is a shelf put out in one layer, sized by the resin it puts out. The faces rising from a step's edge are held as part of it up to its reach, where they lean from vertical past the lean near a step.
support-step-height = Reach for { $shape }
support-step-lean = Lean near a step
support-steadying-help = A part rising on faces too gentle to sag is steadied by a few thin supports, so the peel does not rock it. Lean is how far from vertical a face leans before it is steadied, spacing how far apart those supports go, and the least slope how large a face must be to get any.
support-steady-lean = Lean
support-steady-spacing = Spacing
support-steady-area = Least slope
supports-remove-picked-tooltip = Remove the supports of the picked models
supports-on-picked = On the picked models
supports-profiles = Profiles
supports-edit-profiles = Edit the profiles
supports-mode-pick = Pick supports
supports-mode-place = Place supports
supports-mode-area = Paint or block an area
supports-mode-shape = Shape of the supports
supports-lost-head-blocked =
    { $count ->
        [one] { $count } support has no room for its tip
       *[other] { $count } supports have no room for their tips
    }
supports-lost-faces-up =
    { $count ->
        [one] { $count } support is on a face that looks up
       *[other] { $count } supports are on faces that look up
    }
supports-lost-no-ground =
    { $count ->
        [one] { $count } support has nothing to stand on
       *[other] { $count } supports have nothing to stand on
    }
supports-under-clearance =
    { $count ->
        [one] { $count } support stands nearer the model than its clearance
       *[other] { $count } supports stand nearer the model than their clearance
    }
supports-drop-preset =
    { $count ->
        [one] Remove { $name } and its { $count } support
       *[other] Remove { $name } and its { $count } supports
    }
supports-clear-preset =
    { $count ->
        [one] Remove its { $count } support
       *[other] Remove its { $count } supports
    }
bin-click-again = Press again to remove

## panels/settings.rs

settings-title = Settings
settings-group-profiles = Tool profiles
settings-group-window = Application
settings-shortcuts = Keyboard shortcuts
settings-import = Import
settings-cannot-export = cannot export the profile
settings-cannot-delete = cannot delete the profile
settings-cannot-reset = cannot reset the profiles that would not read
settings-name = Name

## panels/settings/machines.rs

machines-title = Machine and resin
machines-search = Your machines
machines-no-match = No machine of that name.
machines-from-library = Pick yours from the library
machines-add = Add a machine
machines-from-file = From a printer profile file, or drop one here
machines-import = Import a machine
machines-remove = Remove this machine
machines-import-file = Import a machine from a file
machines-pick = Pick a machine, or add one from the library.
machines-in-hand = The plate prints on this
machines-maker-format = { $maker } · .{ $format }
machines-use = Use this machine
machines-cannot-add-printer = cannot add a printer
machines-cannot-add-machine = cannot add the machine
machines-cannot-add-a-resin = cannot add a resin
machines-cannot-add-resin = cannot add the resin
machines-cannot-duplicate-resin = cannot duplicate the resin
machines-cannot-remove = cannot remove the machine
machines-cannot-take-resin-off = cannot take the resin off
machines-cannot-delete-resin = cannot delete the resin

## panels/inspector/check.rs

check-filter-islands = Islands
check-support-islands = Support them
check-previous = Previous issue
check-next = Next issue
check-stood =
    { $count ->
        [0] No island had an underside to stand a support on
        [one] Stood { $count } support in { $group }
       *[other] Stood { $count } supports in { $group }
    }
check-fact-checking = checking
check-fact-none = no issues
check-fact-issues =
    { $count ->
        [one] { $count } issue
       *[other] { $count } issues
    }
check-reading = Reading every layer of the stack...
# Shown under the issues a quick background check found, while the full check runs.
check-quick-found = Found by a quick check. Reading every pixel...
check-reads-layers = The check reads the layers, which are cut as soon as there is a model on the plate and a machine to cut it for.
check-measuring = measuring
check-hardest-pull = Hardest pull
check-disc = Pulls like a disc of
check-widest-step = Widest step
check-grows-by = Grows by
check-layer = Layer { $layer }
check-layer-lower = layer { $layer }
check-peel = Peel
check-nothing-found = Nothing found to fail on
check-nothing-found-why = No islands, no neck pulled past its limit, and no layer pulling the film too hard.
check-issues-help = Islands start in mid-air and stay stuck to the film. Levers are thin necks a pull to one side can snap, cups are closed hollows the lift sucks on, and thin sections may not form at all. Click a row to go to its layer.
check-peel-help = Each lift tears the fresh layer off the film, and a wider layer pulls harder. The hardest pull is the worst layer, shown as the disc that would pull the same; the widest step is where the area grows most from one layer to the next. Tilting or hollowing the model lowers both.
check-put-islands-back = Put the islands back
check-remove-islands = Remove them
check-remove-islands-note = Erases them from the written file and checks again. Only the islands go; what stood on them stays, and is listed to be supported.
check-hanging-passes =
    { $count ->
        [one] And { $count } layer more of what stood on them.
       *[other] And { $count } layers more of what stood on them.
    }
check-remove-next =
    { $count ->
        [one] Remove the next { $count } island
       *[other] Remove the next { $count } islands
    }
check-remove-next-note = Takes one layer more off each part left hanging, the one it starts on, and checks again.
check-no-islands-to-take = No islands to take out
check-erased-note = Erased from the file; anything left hanging is listed below.
check-more-layers = and { $count } more layers
check-section-cups = Suction cups
check-section-levers = Weak necks
check-drill-cups = Drill them
check-support-levers = Support them
check-auto-orient = Auto-orient
check-least-peel = Reduce peel
check-lift-settings = Lift settings
check-place = Move to free space
check-fit-volume = Scale to fit
check-combine = Combine
check-drill-drains = Drill drain holes
check-cups-vent-help = Drill them makes a vent through the thinnest wall at the bottom of each suction cup, so air gets in and the cup lets go. A cup that stands on the plate or whose walls are too thick is left to you: lift the model onto supports or turn it. Auto-orient looks for a pose with no suction cups.
check-necks-held-help = Support them stands supports under the part each weak neck carries, as many as it takes for the neck to bear the load. Auto-orient looks for a pose that puts less load on the necks.
check-stood-levers =
    { $count ->
        [0] No weak neck had an underside to stand a support on
        [one] Stood { $count } support in { $group }
       *[other] Stood { $count } supports in { $group }
    }
check-vented-cups =
    { $count ->
        [0] No suction cup had a wall thin enough to drill
        [one] Drilled { $count } vent into a suction cup
       *[other] Drilled { $count } vents into suction cups
    }
check-cups-on-the-plate =
    { $count ->
        [one] { $count } suction cup stands on the plate: lift the model onto supports or turn it
       *[other] { $count } suction cups stand on the plate: lift the models onto supports or turn them
    }
# Set after a fix's result: how many issues it could not fix.
check-left-to-you = { $count } left to fix by hand
# A section of Check's panel: what reading the layers of the stack found.
check-layers = In the layers
# A card of Check: models past the plate, in its inset, or meeting another.
check-card-way = Placement
# A card of Check: models that hold resin they should not.
check-card-resin = Hollow and drain
# A card of Check: models whose supports were made while their plate printed another resin.
check-card-other-resin = Supports for another resin
check-card-thin = Thin sections
# Beside a kind of issue that has no automatic fix.
check-card-by-hand = by hand
# Beside a kind of issue found on several layers.
check-card-layers = layers { $first }–{ $last }
check-thin-no-fix = No automatic fix: thicken these sections in the model.
check-fact-fixing = fixing
check-undo-fix = Undo this fix
check-fix-all = Fix all
check-fix-issues-tip = Moves models out of the way, drills drain holes and suction cup vents, then stands supports, in that order. A single undo reverts it all.
check-place-tip = Moves only the models in the way, each to the nearest free spot, and turns a model that fits no other way. When there is no room left, arranges the whole plate again.
check-fit-volume-tip = Scales down a model too big for the build volume until it fits.
check-combine-tip = Opens Relief with the two touching models, to join them into one.
check-drill-drains-tip = Finds drain holes that let each sealed model empty.
check-support-islands-tip = Stands a support under every island, in a separate group.
check-put-islands-back-tip = Puts the removed islands back into the file.
check-least-peel-tip = Turns the models to the pose with the least peel force on the film.
check-lift-settings-tip = Opens the lift settings.
check-plate = On the plate
check-plate-help = Found as soon as the models stand still, before any layer is read. Click a row to go to it.
# Beside a model's name, where it, its supports or its raft stand.
check-row-past = outside the build volume
# Beside a model's name, where it, its supports or its raft stand.
check-row-inset = in the plate inset
# The other model's name.
check-row-meets = meets { $name }
# Beside the name of a hollowed model none of whose holes drains its cavity.
check-row-sealed = hollow with no drain hole
# Beside the name of a solid model that hollowing would save much resin on.
check-row-solid = worth hollowing
# Beside a model's name: its supports were made while it stood on a plate printing this resin.
check-row-other-resin = supports made for { $resin }
check-row-hanging = hangs over nothing · { $area } mm²
check-row-islands =
    { $count ->
        [one] { $area } mm²
       *[other] { $count } islands · { $area } mm²
    }
check-row-lever = { $lever } mm · { $stress } MPa
check-row-levers = { $count } levers · { $stress } MPa
check-row-cup = { $area } mm²
check-row-cups = { $count } suction cups · { $area } mm²
check-row-thin =
    { $count ->
        [one] { $width } mm
       *[other] { $count } thin · { $width } mm
    }
check-row-peel = { $force } N
check-issue-island = Island
check-issue-hanging = Part left hanging
check-issue-lever = Weak neck
check-issue-peel = Hard peel
check-issue-cup = Suction cup
check-issue-thin = Thin section
check-removed =
    { $count ->
        [one] { $count } island taken out of the file
       *[other] { $count } islands taken out of the file
    }

## panels/prepare_row.rs

prepare-row-tooltip = Prepares { $scope } for print.
prepare-row-recipe = The recipe that Prepare for print uses
# Over the held run square while a run waits; Continue and End are in its notice.
prepare-row-waiting = Prepare for print waits: continue or end it in its notice.
# Group names in the list of recipes.
prepare-row-built-in = Built-in
prepare-row-yours = Yours
prepare-row-edit-recipes = Edit recipes

## panels/plate_summary.rs

summary-layer = Layer
summary-layer-range = { $fewest } to { $most }
summary-layers = Layers
summary-vertices = Vertices
summary-triangles = Triangles
summary-price = Price
summary-exposure = Exposure
summary-cured-area = Cured area
summary-volume = Volume
summary-weight = Weight
summary-time = Time
summary-resin = Resin
summary-time-to-layer = Time to here
summary-details = Details
summary-model = Model
summary-supports = Supports
summary-broken =
    { $count ->
        [one] { $count } model is broken
       *[other] { $count } models are broken
    }
summary-broken-why =
    { $count ->
        [one] What is sliced from it may not print.
       *[other] What is sliced from them may not print.
    }

## ui/widgets.rs

duration-hours = { $hours }h{ $minutes }m{ $seconds }s
duration-minutes = { $minutes }m{ $seconds }s
ago-never = never
ago-just-now = just now
ago-minutes = { $count } min ago
ago-hours = { $count } h ago
ago-days =
    { $count ->
        [1] yesterday
       *[other] { $count } days ago
    }
ago-weeks =
    { $count ->
        [1] last week
       *[other] { $count } weeks ago
    }

## ui/widgets/field.rs

field-back-to = Back to { $value } { $unit }
field-printer-address = Printer address

## ui/widgets/field/condition.rs

# The button beside a condition box that lists the names it can read.
condition-insert = Insert a value

## ui/widgets/layout.rs

dialog-close = Close  Esc
# The same tooltip where there is no Esc key.
dialog-close-touch = Close
# Tooltip of the arrow in the title row of the Settings, Machine and resin and Keyboard shortcuts windows on a phone: one step back, out of an open form or brand, or to the window's list.
dialog-back = Back

## ui/widgets/list.rs

list-hide = Hide in the view
list-show = Show in the view

## ui/widgets/colour.rs

# Hover text of a colour swatch: what it colours, then its hex code.
colour-swatch = { $name } { $hex }
colour-opacity = Opacity { $percent }%

## ui/widgets/touch_bar.rs

# One line of the list behind the touch bar's question mark. $gesture is `hint-tap` or `hint-drag`,
# $what one of the `hint-*` texts, a thing or a verb: "Tap: two points", "Drag: erase".
touch-gesture = { $gesture }: { $what }

## panels/inspector/measure.rs

measure-reading = Reading
measure-caught = Caught
measure-clear = Clear
measure-points = Points
measure-planes = Planes
measure-snap-to = Snap to
measure-snap-corner = Corner
measure-snap-edge = Edge
measure-snap-free = Free
measure-snap-corner-note = A point goes to the nearest corner where the surface turns.
measure-snap-edge-note = A point goes to the nearest edge where the surface turns.
measure-snap-free-note = A point stays exactly where you put it.
measure-show-axes = Show dX, dY, dZ in the view
measure-along-surface = Measure along the surface
# A reading's label: the length of the shortest way between the points over the model.
measure-on-surface = Along the surface
measure-walk-finding = Finding the shortest way along the surface…
measure-walk-apart = The points are not on one model, so no surface joins them.
measure-walk-unreachable = The points are on separate shells of the model, so no surface joins them.
measure-walk-stopped = Cancelled before the way along the surface was found.
measure-walk-failed = No way along the surface was found: { $why }.
measure-second-point = Pick the second point.
measure-two-points = Pick two points on a model.
measure-distance = Distance
measure-second-face = Pick the second flat face.
measure-two-faces = Pick two flat faces on a model.
measure-gap = Gap
measure-angle = Angle
measure-between-centres = Between centres
measure-not-parallel = Not parallel, so there is no one gap between them.

## panels/inspector/hollow.rs

hollow-shell = Shell
hollow-infill = Infill
hollow-keep-solid = Keep solid
hollow-keep-thin = Keep thin parts solid
hollow-keep-thin-note = Where the model is thinner than this, it stays solid, so thin parts such as fingers and blades are not hollowed.
hollow-thinner-than = Thinner than
hollow-keep-solid-clicks = Click the model to keep its wall solid there, shift-click to run a rod on from the last blocker, alt-click a blocker to take it away.
hollow-keep-solid-clicks-touch = Tap the model to keep its wall solid there. Turn on Rod above the model, and a tap runs a rod on from the last blocker; turn on Remove, and a tap on a blocker takes it away.
hollow-drainage = Drainage
hollow-looking = Looking for trapped resin
hollow-drains = The resin can get out of every cavity on the plate.
hollow-trapped =
    { $count ->
        [one] Resin is trapped in { $count } place
       *[other] Resin is trapped in { $count } places
    }
hollow-trapped-note = Each one needs a hole of its own. Turn the x-ray on to see the space it fills.
hollow-drain-trapped = Drain the trapped resin
hollow-inside = Inside
hollow-outside = Outside
hollow-inside-note = The wall grows inward; the outside is untouched.
hollow-outside-note = The wall grows outward, making a mould of the model.
hollow-bottom-through = Bottom open
hollow-fact = Wall { $value } mm
hollow-nothing-done = Nothing hollowed yet
hollow-bottom-through-note = The wall grows inward and the floor the model stands on is cut away, so the cavity drains with no hole. On the plate it stays sealed until the print comes off, so add a small vent near the top.
hollow-shell-help = A hollow model takes less resin and pulls less on the film. The wall is how thick its skin stays; about 2 mm suits most parts. A cavity needs a drain hole, or the resin trapped inside can crack the part later.
hollow-wall = Wall
hollow-precision = Precision
hollow-precision-note = Precision is how smooth the cavity comes out, on a { $lattice } mm lattice. It is not the layer height.
hollow-empty = The cavity is left empty.
hollow-hive = Hive
hollow-grid = Grid
hollow-scaffold = Scaffold
hollow-cell = Cell
hollow-cell-hive = Hexagon diameter
hollow-cell-grid = Cell width
hollow-density = Density
hollow-infill-walls-are = The walls come out { $mm } mm thick.
hollow-infill-struts-are = The struts come out { $mm } mm thick.
hollow-infill-thin = The lattice comes out { $mm } mm thick, too thin to print: make the cells bigger or the density higher.
hollow-walled-note = Cells stand on the plate, joined to each other by round holes row above row, so resin runs from cell to cell towards a drain hole.
hollow-scaffold-note = Struts on the edges of a cube stood on its corner: every one leans, so none starts in mid-air, and the lattice braces sideways as well.
hollow-blocker-fit = Fit to thickness
hollow-blocker-fixed = Fixed size
hollow-blocker-fit-note = Each blocker fills the model where you click, as thick as the model is there.
hollow-blocker-reach = Past the wall
hollow-blocker-reach-note = How far each blocker reaches through the wall into the cavity.
hollow-clear-blockers =
    { $count ->
        [one] Clear { $count } blocker
       *[other] Clear { $count } blockers
    }
hollow-hollow = Hollow
hollow-hollowing = Hollowing
hollow-hollowed = Hollowed
hollow-resin-saved = Resin saved
hollow-coarsened = This model needed more memory than the budget allows, so the cavity was cut on a { $lattice } mm lattice.
hollow-stale = The numbers have moved since. Hollow again to catch up.
hollow-make-solid = Make solid again

## panels/inspector/print_settings.rs

print-bottom-layers = Bottom layers
print-exposure = Exposure
print-bottom-exposure = Bottom exposure
print-light-off = Light off
print-before-lift = Before lift
print-after-lift = After lift
print-after-retract = After retract
# Heading over the bottom layers' own rests, beneath every layer's.
print-bottom-rests = Bottom layers
print-lift = Lift
print-lift-speed = Lift speed
print-retract-speed = Retract speed
print-use-profiles = Use the profiles' settings
print-exposure-help = How long the screen lights each layer. Too short and thin parts fail or layers come apart; too long and detail swells and holes close up. The bottom layers are lit longer so the print sticks to the plate, and transition layers step down between the two.
print-waiting-help = Pauses that let the resin settle. Light off is one wait before each layer is lit; rest times wait after the exposure, at the top of the lift and once the plate is back. Longer waits help thick resin and large layers, at the cost of print time.
print-motion-help = After each layer the plate lifts to peel it off the film, then comes back down. A slower lift peels gentler, which large or fragile layers need, and the lift has to be high enough for the film to let go.
print-motion-waits = Motion and waits
print-motion = Motion
print-carried = Carried from { $exposure } s at { $from } µm to the { $to } µm layer.
print-transition = Transition
print-transition-layers = Transition layers
print-transition-type = Transition type
print-linear = Linear
print-step = Step between layers
print-resting = Resting
print-no-light = Light power is 0 for the normal layers, so they do not cure.
print-no-light-bottom = Light power is 0 for the bottom layers, so they do not cure.
print-no-lift = The plate never lifts between the layers, so they do not peel off the film.
print-no-lift-bottom = The plate never lifts between the bottom layers, so they do not peel off the film.
# $lift and $retract carry their unit.
print-uneven = The plate lifts { $lift } between the layers and comes back { $retract }. It has to come back as far as it lifted.
print-uneven-bottom = The plate lifts { $lift } between the bottom layers and comes back { $retract }. It has to come back as far as it lifted.
# The file keeps exposures in coarse steps; $format is its extension.
print-rounded = A .{ $format } file keeps exposure in coarser steps: { $asked } s is written, and printed, as { $stated } s.
print-rounded-bottom = A .{ $format } file keeps bottom exposure in coarser steps: { $asked } s is written, and printed, as { $stated } s.

## panels/inspector/relief.rs

relief-tile-size = Tile size
relief-angle = Angle
relief-depth = Depth
relief-precision = Precision
relief-builtins = Textures
relief-texture-leather = Leather
relief-texture-matte = Matte grain
relief-texture-carbon = Carbon weave
relief-texture-weave = Basket weave
relief-texture-honeycomb = Honeycomb
relief-texture-hex-blocks = Hex blocks
relief-texture-reptile = Reptile
relief-texture-ripples = Ripples
relief-texture-wood = Wood
relief-texture-bark = Bark
relief-texture-stone = Stone
relief-texture-rock = Rock
relief-invert = Invert the picture
relief-smoothing = Smoothing
relief-symmetric = Symmetric about mid grey
relief-hold = Leave flat
relief-hold-bottom = Faces down
relief-hold-top = Faces up
relief-hold-note = Faces within this many degrees of facing the plate, or of facing straight up, keep their shape, and the relief stops at their edge. Zero leaves none.
relief-paint = Where
relief-paint-brush = Paint where to press
relief-paint-note = Once any face of a model is painted, the texture is pressed into the painted faces only, the rest of the model keeps its own mesh, and the view shows the texture only there.
relief-paint-clear = Clear painted areas
relief-nothing-painted = Nothing painted to press into: paint where the texture goes, or put the brush down to press the whole model.
relief-image = Image
relief-image-note = A model's own texture becomes geometry: white moves the surface out, black leaves it where it is. Or pick a texture below, or a picture of your own, to tile over any model.
relief-picture-size = { $width } × { $height } px
relief-choose-another = Choose another
relief-choose-picture = Choose a picture
relief-own = The models' own textures
relief-own-none = None on the plate: click the square to pick a texture
relief-own-textures = Use the models' own textures
relief-tiling-note = The picture is laid from the three sides the model faces, and each face reads it from the side it faces most.
relief-lattice-note = The relief is cut on a { $lattice } mm lattice, and the whole model is meshed again at it. A negative depth sinks the texture in.
relief-no-texture = No texture on the plate. It is read from the file a model is opened from, and is gone once it has been pressed in.
relief-textures =
    { $count ->
        [1] Texture
       *[other] { $count } textures
    }
relief-cancelled = Pressing cancelled
relief-press = Press it in
relief-pressing-status = Pressing the relief
text-words = Text
text-words-hint = What to write; a new line starts a second row
text-reading-fonts = Reading the fonts installed on this machine...
text-find-family = Find a font
text-no-family = No installed font has that name
text-raised = Raised
text-sunk = Sunk
text-height = Letter height
text-depth = Depth
text-angle = Angle
text-flat = Flat
text-follow = Follow the surface
text-shape-note = The letters stand the depth out of the face or into it, measured from the face where you click, and follow it no further than that depth; on a curved face they stay flat.
text-follow-note = Every letter is bent onto the face under it and stands the depth out of it or into it all over, however the face curves.
text-click-note = Press on the model to place the text.
text-stamping = Stamping the text
text-cancelled = Lettering cancelled
text-nothing-under = there is no model there to write on
text-done = Wrote on { $name }
text-bad-font = this font cannot be read: { $reason }
text-missing-glyph = this font has no letter for { $character }
text-blank = there is nothing to write
text-too-long = the text is longer than the { $most } characters a label takes
text-bad-size = the letters need a height and a depth
text-off-the-model = the text does not stand on the model there
relief-mode-texture = Texture
relief-mode-text = Text
relief-mode-combine = Combine
relief-mode-texture-note = A texture or a picture pressed into the surface of the models on the plate.
relief-mode-text-note = Text raised out of a model or sunk into it, where you click.
relief-mode-combine-note = The picked models joined into one, one cut out of another, or what they share.
text-lettering = Lettering
boolean-operation = Operation
boolean-models = Models
boolean-none-picked = Nothing picked yet.
boolean-models-note = In the order they were picked. Click a model to pick it, and Shift or Cmd click to add the next.
boolean-models-note-touch = In the order they were picked. Turn on Several above the model, then tap each model you want to combine.
boolean-role-kept = kept
boolean-role-taken-out = taken out
boolean-role-joined = joined
boolean-role-shared = shared part kept
boolean-union = Union
boolean-difference = Subtract
boolean-intersection = Intersect
boolean-union-note = The picked models become one model that holds everything any of them holds.
boolean-difference-note = The other picked models are taken out of the one you picked first.
boolean-intersection-note = Only what every picked model holds is kept.
boolean-combine-none = Combine
boolean-combine =
    { $count ->
        [one] Combine { $count } model
       *[other] Combine { $count } models
    }
boolean-combining = Combining the models
boolean-cancelled = Combining cancelled
boolean-pick-two = Pick two or more models on the plate to combine, holding Shift or Cmd.
boolean-pick-two-touch = Turn on Several above the model, then tap two or more models to combine.
boolean-not-solid = the model is not a closed solid, so it cannot be cut exactly; repair it first
boolean-nothing-left = the models combined leave nothing behind
boolean-failed = the models could not be combined: { $reason }
boolean-done =
    { $count ->
        [one] Combined { $count } model into { $name }
       *[other] Combined { $count } models into { $name }
    }
boolean-done-sampled =
    { $count ->
        [one] Combined { $count } model into { $name } on a { $lattice } mm lattice, as one was not a closed solid
       *[other] Combined { $count } models into { $name } on a { $lattice } mm lattice, as one was not a closed solid
    }
job-thread-stopped-boolean = the combining thread stopped without finishing
job-thread-stopped-cut = the cutting thread stopped without finishing
job-thread-stopped-split = the splitting thread stopped without finishing
job-thread-stopped-measure-walk = the measuring thread stopped without finishing
job-thread-stopped-plugs = the thread cutting the plugs stopped without finishing
job-thread-stopped-drill = the thread cutting the holes stopped without finishing
job-thread-stopped-text = the lettering thread stopped without finishing
job-model-changed = { $name } changed while it was being worked on, so the result was dropped
# Said after a relief, text or combination on a hollow model.
cavity-kept = The cavity was kept as it was cut.
cavity-cut-again = The cavity was cut again, because the model is a mould, has an open floor or was resized after it was hollowed.

## app_menu.rs
# The menu macOS shows under the app's name; its rows use the words macOS gives them.

app-menu-about = About Encrust
app-menu-settings = Settings…
app-menu-check-for-updates = Check for Updates…
app-menu-services = Services
app-menu-hide = Hide Encrust
app-menu-hide-others = Hide Others
app-menu-show-all = Show All
app-menu-quit = Quit Encrust
app-menu-full-screen = Enter Full Screen
app-menu-window = Window
app-menu-minimise = Minimize
app-menu-zoom = Zoom
app-menu-bring-all-to-front = Bring All to Front
app-menu-help = Help
# Opens the list of what Encrust can do, a page in the browser.
app-menu-encrust-help = Encrust Help
# Opens the sheet named by report-title.
app-menu-report = Report a problem…

## panels/title_bar.rs

menu-file = File
menu-edit = Edit
menu-view = View
chip-machine = Machine, { $name }
chip-resin = Resin, { $name }
chip-machine-tooltip = The machine this plate is printed on
chip-resin-untuned = The resin, not measured on this printer
chip-resin-tooltip = The resin
chip-layers = { $layer } µm · { $exposure } s
chip-settings = { $tool }, { $summary }
find-button = Find
find-tooltip = Find a tool, an action or a model
# Tooltip of the button on a phone's top bar that opens the File, Edit and View menus.
bar-menu = Menu
# Tooltip of the "⋯" button on a phone's top bar: Redo, Find, Settings, Report a problem.
bar-more = More
bar-source = Source
bar-source-tooltip = Encrust is free software under the AGPL-3.0; this is the code it runs
bar-close = Close
bar-restore = Restore
bar-maximise = Maximise
bar-minimise = Minimise
bar-restart-to-update = Restart to update
bar-restart-tooltip = Close the window and start the new build
bar-update-tooltip = A new release is out: see what changed
bar-update-percent = Updating · { $percent } %
update-sheet-title = Update
update-sheet-from-to = { $from } → { $to }
update-group-new = New
update-released = released { $when }
update-size = { $mb } MB
update-later = Later
update-downloading-of = Downloading · { $got } of { $total } MB
update-downloading = Downloading · { $got } MB
update-time-left = about { $seconds } s left
update-step-download = Download
update-step-verify = Check the signature
update-step-install = Install
update-cancel = Cancel
notice-release-out = Encrust { $version } is out
app-version = Encrust { $version }
name-numbered = { $name } { $number }
name-and-detail = { $name }, { $detail }
value-percent = { $value }%
printer-last-print = { $how }: { $file }
notice-release-and-more = { $first } and { $count } more
notice-what-is-new = What is new
notice-release-later = Later: the pill stays in the top bar
updates-release-found = Release found
updates-looking-block = Looking
updates-every-change = Every change
updates-and-more = And { $count } more.
updates-last-looked = Last looked { $when }
bar-beta = Beta
bar-beta-tooltip = Encrust is in beta: say what went wrong
menu-new-plate = New plate
menu-new-project = New project
menu-open-project = Open project...
menu-open-recent = Open recent
menu-save-project = Save
menu-save-project-as = Save as...
menu-export-models = Export models...
menu-export-without-supports = Export without supports...
# Why Export models cannot run.
menu-exporting-already = Models are already being exported
menu-export-supports-growing = The supports are still being built
menu-open-model = Add model...
menu-open-test-print = Test prints
menu-import-machine = Machine profile...
menu-import-resin = Resin profile...
menu-machine-and-resin = Machine and resin...
# Downloads the extension that lets a chat client on this computer prepare models with Encrust, and opens it, which installs it.
menu-chat-extension = Use with an AI chat client...
menu-settings = Settings...
menu-quit = Quit Encrust
menu-nothing-recent = Nothing opened yet
menu-arrange-plate = Arrange plate
menu-auto-orient-plate = Auto-orient plate
menu-prepare = Prepare for print
menu-move-to-plate = Move to plate
menu-frame-view = Frame view
menu-plate-grid = Plate grid
menu-xray = See through models
menu-render = Show as printed
menu-depth-of-field = Depth of field when shown as printed
menu-supports = Supports
# View menu: how the supports are shown. Whole turns to tips alone while the view is from under the plate.
menu-supports-whole = Whole
menu-supports-tips = Tips only
# A ball on each contact and a line along the way its tip leaves the model.
menu-supports-contacts = Contacts and direction
# View tools: the supports button's tooltip in each of its three states; a click steps to the next.
view-supports-whole = Supports are shown whole
view-supports-tips = Only the tips of the supports are shown
view-supports-contacts = Only the contacts and direction of the supports are shown
menu-orthographic = Orthographic view
menu-import = Import
menu-clear-recent = Clear the list
menu-slicing-already = A plate is slicing already
# File menu: a file sliced earlier, by Encrust or another program, sent unchanged to the plate's printer.
menu-send-file = Send a sliced file...
# Tooltip of menu-send-file: the plate's printer, named; the file is picked after the click.
menu-send-file-to = The file goes to { $name } unchanged.
menu-pick-first = Pick a model first
menu-plate-empty = The plate is empty
menu-camera = Camera
menu-camera-perspective = Perspective
menu-camera-orthographic = Orthographic
menu-show = Show

## panels/support_fields.rs

support-contact = Contact
support-bite = Bite
# How wide a sphere tip is where its cone leaves the ball.
support-neck = Neck
support-length = Length
support-diameter = Diameter
support-clearance = Clearance
support-trunk-cap = Trunk cap
support-thickness = Thickness
support-flare = Flare
support-upper-depth = Upper depth
support-lower-depth = Lower depth
support-max-length = Max length
support-branch-angle = Branch angle
support-merge-within = Merge within
support-longest-strut = Longest strut
support-tips-per-trunk = Tips per trunk
support-margin = Margin
support-wall-slope = Wall slope
support-span = Span
support-first-at = First at
support-every = Every
support-lift = Lift
support-overhang = Overhang
support-contact-spacing = Contact spacing
support-steep-contact-spacing = Spacing on steep faces
support-density = Density
support-edge-offset = Edge offset
support-group-top = Top
support-group-pillar = Pillar
support-group-bottom = Bottom
support-group-small-pillar = Small pillar
support-group-branching = Branching
support-group-grid = Grid
support-group-raft = Raft
support-group-bracing = Cross bracing
support-group-automatic = Automatic
support-shape-plane = Plane
support-shape-sphere = Sphere
support-foot-round = Round
support-foot-tapered = Tapered
support-foot-prism = Prism
support-foot-cube = Cube
support-foot-skate = Skate
support-land-on-model = Stand on the model
support-land-on-model-off = A support with the model under it leans aside for the plate, or is dropped. Nothing is left cured onto the part.
support-thin-down = Thin these down
support-thin-down-off = A support that lands on the model keeps the regular pillar's width.
support-small-pillar-note = Used where a support runs from one part of the model to another. Both ends sink into a surface; a longer run keeps the regular width.
support-no-branching = Every tip stands on a column of its own.
support-no-grid = Trunks stand where the tips merge, wherever that is.
support-no-raft = The feet stand straight on the plate.
support-no-bracing = Every trunk stands on its own.
support-tip-help = The only part that touches the model. A wider contact holds better but leaves a bigger mark; the bite sinks it in so it does not tear off mid-print. Length is the cone from the tip to the column.
support-neck-help = The neck is where the cone leaves the sphere. It is usually the narrowest place of the tip, so the tip breaks there first: a wider neck holds better, and the mark on the model stays the same.
support-body-widths-help = Diameter is how thick the column is: thicker is stiffer and takes more resin. Clearance is the air a support, tip included, keeps from every surface beside it, so it does not cure onto the part. Where there is no room for that much air, the support stands nearer, and the tooltip of the Grow button says how many do. Trunk cap is the widest a trunk may grow at its base.
support-foot-help = The foot holds the support to the plate. Wider and thicker grips harder and is harder to take off; Tapered and Skate leave an edge a scraper gets under. Flare is how wide the column spreads before it meets the foot.
support-branching-help = Nearby tips merge into shared trunks, like a tree: fewer columns, less resin and fewer marks on the plate. A wider branch angle merges more but leans the branches further; tips farther apart than Merge within keep columns of their own.
support-grid-help = Every trunk stands on a node of a square grid on the plate, each tip leaning to its nearest node at 45 degrees and the tips of one node sharing one trunk. The forest comes out regular, braces evenly and cuts away in rows. A tip no node can take stands as it would without the grid.
support-grid-spacing = Spacing
support-raft-help = A slab the supports stand on instead of the plate: it spreads the peel over one footprint and comes off in one piece. Grid sucks less on the plate, Connected joins a pad under each foot. Margin is how far it reaches past the model, and a sloped wall grips harder yet still pries off.
support-bracing-help = Struts that tie tall trunks together so they do not sway when a layer peels. Span is the widest gap they bridge; First at and Every set the height of the first one and the step between them. Up each pair the top and bottom zones take a few levels and the middle fills the rest: a zigzag is one strut a level, a cross is two. A tall trunk left free at the top gets buttresses: a pair once it stands Pair above its highest brace, one once it stands One above its second.
support-held-up-help = Overhang is how far a surface may lean from vertical before it gets supports: 90° is a ceiling, and a lower number supports more. Contact spacing is the distance between tips under a face looking straight down, and spacing on steep faces is the distance under one leaning just past the overhang angle; between them it follows the angle. Density multiplies how many go down: 1 is what Encrust reckons is enough.
support-edge-offset-help = Edge offset keeps automatic tips this much further from the edges of a face, so an edge does not chip when the supports come off. A part too narrow for that still gets tips, as far in as they fit. It goes up to half the contact spacing, density included.
support-lift-help = How high the model stands off the plate. Supports need room under it, and the first layers stick to the plate hardest, so a part printed straight on it is hard to free.
support-raft = Raft under the feet
support-raft-skates = Skates
support-raft-grid = Grid
support-raft-connected = Connected
support-raft-hull = Hull
support-raft-rectangle = Rectangle
support-bracing = Brace tall trunks
support-bracing-fine-tune = Fine-tune: every number instead of the presets
support-bracing-preset-none = These numbers are your own. Pick a preset to start over from one.
support-bracing-standard = Standard
support-bracing-strong = Strong
support-bracing-tall = Tall
support-bracing-small = Small
support-bracing-standard-help = Zigzags all the way up, crossed once at the top. Enough for most parts.
support-bracing-strong-help = Crossed all the way up, from the very foot. For heavy parts.
support-bracing-tall-help = Zigzags between two crossed levels at the top and one at the bottom, as thick as the trunks allow. For tall parts.
support-bracing-small-help = Crossed all the way up with thin struts. For small parts.
support-brace-top = Top
support-brace-top-levels = Top levels
support-brace-middle = Middle
support-brace-bottom = Bottom
support-brace-bottom-levels = Bottom levels
support-brace-zigzag = Zigzag
support-brace-cross = Cross
support-buttress = Buttress tall trunks
support-buttress-pair-above = Pair above
support-buttress-one-above = One above

## panels/settings/supports.rs

support-table-auto = Automatic sizing
support-tab-off = OFF
settings-save = Save
support-save-first = Save the profile first: this takes it as last saved.
unsaved-title = Save the changes to { $name }?
unsaved-what = Your edits to this profile are not saved yet.
unsaved-discard = Discard
support-table-manual = By hand
support-table-tip = Tip
support-table-spacing = Spacing
support-cannot-add = cannot add a support profile
support-pick-profile = Pick a support profile.
support-reset = Reset to defaults
support-reset-shipped-help = Reset to defaults puts back every number this build ships the profile with and keeps its name; under its shipped name it then changes with each update. A number in amber is not saved yet; the arrow beside it puts back the saved one. Undo takes a reset back.
support-reset-auto-help = Reset to defaults puts back every number this build ships the automatic profile with; from then on it changes with each update. A number in amber is not saved yet; the arrow beside it puts back the saved one. Undo takes a reset back.
support-reset-stock-help = Reset to defaults puts back the numbers a new profile starts with and keeps its name. Undo takes a reset back.
support-cannot-save = cannot save the support profile

## panels/inspector/shape.rs

shape-part = Part
shape-regular = Regular
shape-raft-own = The raft is this model's own, brought by its project.
shape-raft-plate = The raft is the plate's: every model stands on it.
shape-use-plate-raft = Use the plate's raft
shape-use-profile-raft = Use the raft of { $name }
shape-save = Save
shape-save-tooltip = Save over the profile these numbers were taken from
shape-save-as-new = Save as new
shape-saved = Saved the support profile
# A menu item under Save: the group's profile was saved again, here or in Settings, since its supports were built.
shape-take-up-saved = Update to the saved profile
shape-taken-up = Updated to the saved profile; numbers changed on the plate are kept
shape-cannot-take-up = cannot update to the saved profile

## panels/support_diagram.rs

diagram-tip = Tip
diagram-body = Body
diagram-base = Base
diagram-raft = Raft
diagram-brace = Brace
diagram-no-branching = no branching
diagram-no-raft = no raft
diagram-every = every { $value }
diagram-first = first { $value }
diagram-no-bracing = no bracing
diagram-brace-bottom = bottom
diagram-brace-middle = middle
diagram-brace-top = top
diagram-max = max { $value }
diagram-model = model
diagram-plate = plate

## settings/recipes.rs

recipes-nothing-open = no recipe is open
recipes-built-in-why = A built-in recipe cannot be changed or deleted; duplicate it to make one of your own.
recipes-cannot-save = the recipe cannot be saved
recipes-unreadable-why = the recipe file has errors
# The name a copy of a recipe starts with.
recipes-copy-name = { $name } copy
# The name a new recipe starts with; numbered when one is already called that.
recipes-new-name = New recipe
recipes-new-name-numbered = New recipe { $number }

## panels/settings/recipes.rs

recipes-table-recipe = Recipe
# Where a recipe is kept: one of the built-in ones, or the user's.
recipes-table-kept = Type
recipes-table-steps = Steps
recipes-kept-built-in = Built-in
recipes-kept-yours = Yours
recipes-kept-broken = Has errors
recipes-fix-first = Fix what is marked in red before saving.
recipes-saved = Saved the recipe { $recipe }

## panels/settings/recipes/form.rs

recipes-built-in = Built-in recipe
recipes-built-in-how = Duplicate it to get your own copy that you can change.
recipes-block-recipe = Recipe
recipes-block-recipe-help = The name is shown in the Prepare for print list. Variables are your own numbers that step conditions and settings can use, for example how much resin hollowing must save before a model is hollowed.
recipes-does-not-run = The recipe cannot run until it is fixed
recipes-var-value = Value
recipes-var-remove = Remove the variable
recipes-var-add = Add a variable
# The tooltip of the + before, between and after the steps, which adds one there.
recipes-step-add = Add a step
recipes-no-steps = The recipe has no steps yet.

## panels/settings/recipes/chain.rs

# The tooltip of the grip a step is dragged by to another place in the list.
recipes-step-drag = Drag to move the step
# What a folded step says of itself, each its own part of one line.
recipes-summary-off = Switched off
recipes-summary-when = When { $condition }
recipes-summary-skips = Skipped if it fails
recipes-summary-set = { $count ->
    [one] { $count } setting changed
   *[other] { $count } settings changed
}
recipes-summary-rules = { $count ->
    [one] { $count } rule
   *[other] { $count } rules
}

## panels/settings/recipes/step.rs

recipes-step-help = Steps run in list order, each on the model as the steps before it left it. When is a condition on the model, such as saves_ml >= 30; leave it empty to always run the step. On failure decides whether a failed step stops the run or is skipped. A setting you leave out uses its default; a number or a switch can also be calculated by an expression. Rules change settings when their condition is true; the first matching rule is used.
recipes-step-up = Move the step up
recipes-step-down = Move the step down
recipes-step-remove = Remove the step
# A condition: the step runs when it holds.
recipes-when = When
recipes-stop-if = Stop if
recipes-message = Message
recipes-on-fail = On failure
recipes-on-fail-stop = Stop
recipes-on-fail-skip = Skip
recipes-retry = Add supports to islands found
# A condition: the islands are supported again while it holds.
recipes-retry-while = While
recipes-retry-max = Max attempts
# Rules that choose other settings for the step.
recipes-choose = Rules
recipes-rule-remove = Remove the rule
recipes-rule-add = Add a rule
# What an empty condition box says: the step runs always.
recipes-when-empty = Always
# What an empty Stop if box says: the gate never stops the run.
recipes-stop-if-empty = Never
recipes-retry-while-empty = for example islands > 0
recipes-rule-when-empty = for example height_mm > 120
recipes-conditions-help = A condition compares values and numbers with < <= > >= == !=, combines them with && (and), || (or) and ! (not), and can calculate with + - * / and min, max, abs and clamp. The button beside a condition lists every value you can use.
recipes-step-help-repair = Repair fixes the mesh so that it can be sliced: it closes holes and turns faces outward. Method sets how thorough it is.
recipes-step-help-orient = Orientation rotates the model on the plate. Goal sets what to keep low: supports, the pull on the film, or print time. Max tilt limits how far the model can lean.
recipes-step-help-hollow = Hollowing removes the inside of the model and leaves a wall of the given thickness, to save resin.
recipes-step-help-drain = Drain holes let resin flow out of a hollow model: where a search finds they work, or at the points you give.
recipes-step-help-supports = Supports adds supports under the model using a support profile.
recipes-step-help-check = Check slices the plate and looks for islands, trapped resin and a strong pull on the film. Conditions can use islands, peel_n and support_ml only after a check.
recipes-step-help-arrange = Arrangement lays out the models on the plate with the given spacing.
recipes-step-help-save = Save slices the plate into a file in the given folder and can send it to the printer.
recipes-step-help-gate = A stop condition stops the run and shows its message when Stop if is true.
recipes-step-help-pause = A pause shows its message and waits until you press Continue.

## panels/settings/recipes/setting.rs

recipes-setting-set = Set
recipes-setting-default = Reset to default
recipes-setting-expression = Calculate with an expression
# Said of a setting left out of a step: the engine's default stands.
recipes-setting-left-out = Default
recipes-point-remove = Remove the point
recipes-point-add = Add a point
recipes-set-method = Method
recipes-set-goal = Goal
recipes-set-max-tilt = Max tilt
recipes-set-clean-surface = Clean surface
recipes-set-wall = Wall
recipes-set-mode = Mode
recipes-set-infill = Infill
recipes-set-keep-solid = Keep solid if thinner than
# Where the drain holes go: found by the search, or at the points given.
recipes-set-at = Placement
recipes-set-points = Points
recipes-set-diameter = Diameter
recipes-set-depth = Depth
recipes-set-vent = Vent
recipes-set-plugs = Plugs
recipes-set-profile = Support profile
recipes-set-cavity = Supports in the cavity
recipes-set-spacing = Spacing
recipes-set-only-in-the-way = Move only what is in the way
recipes-set-drill-cups = Drill suction cups
recipes-set-hold-levers = Support weak necks
recipes-set-folder = Folder
recipes-set-name = File name
recipes-set-send = Send to the printer
# What an empty expression box says.
recipes-expression-empty = for example height_mm / 50
recipes-word-repair = Repair
recipes-word-close-holes = Close holes
recipes-word-wrap = Wrap
recipes-word-deep = Deep repair
recipes-word-auto = Auto
recipes-word-fewest-supports = Fewest supports
recipes-word-least-peel = Least pull
recipes-word-shortest-print = Shortest print
recipes-word-inside = Inside
recipes-word-outside = Outside
recipes-word-open-floor = Open floor
# Drain holes drilled at the points the recipe gives.
recipes-word-points = At the points

## panels/settings/recipes/names.rs

# Headings of the names a condition can read.
recipes-names-model = The model
recipes-names-measured = After a check
recipes-names-yours = Your variables
recipes-names-functions = Functions
recipes-names-your-value = Your variable, { $value }
recipes-names-min = The smaller of two
recipes-names-max = The larger of two
recipes-names-abs = Absolute value
recipes-names-clamp = Limited to a range
recipes-names-height = Height, mm
recipes-names-width = Width, mm
recipes-names-depth = Depth, mm
recipes-names-volume = Volume, ml
recipes-names-surface = Surface area, cm²
recipes-names-faces = Number of faces
recipes-names-sound = The mesh has no defects
recipes-names-defects = Number of mesh defects
recipes-names-turned = Turned by hand
recipes-names-hollow = The model is hollow
recipes-names-saves-ml = Resin saved by hollowing, ml
recipes-names-saves-share = Share of resin saved by hollowing
recipes-names-worth-hollowing = Hollowing is worth it
recipes-names-fits = Fits the build volume
recipes-names-trapped = Pockets of trapped resin, counting drain holes
recipes-names-islands = Islands with no support
recipes-names-peel = Strongest pull on the film, N
recipes-names-support-ml = Resin in the supports, ml

## panels/settings/presets.rs

presets-depth = Depth
presets-taper = Taper
presets-empty =
    { $kind ->
        [hollow] No hollow profile yet. Keep one from the tool's Profile row, or import one.
       *[drain] No drain profile yet. Keep one from the tool's Profile row, or import one.
    }
presets-open-tool =
    { $kind ->
        [hollow] Open the Hollow tool
       *[drain] Open the Drain tool
    }
presets-none = None
presets-cannot-rename = cannot rename the profile

## panels/inspector/presets.rs

presets-unsaved = Unsaved
presets-edited = · edited
presets-new-name = My settings
presets-none-saved = None saved yet
presets-delete-named = Delete { $name }
presets-deleted =
    { $kind ->
        [hollow] Deleted the hollow profile
       *[drain] Deleted the drain profile
    }

## panels/settings/machines/resins.rs

resins-type = Type
resins-layer = Layer
resins-bottom = Bottom
resins-every = Every resin
resins-by-hand = The exposure and layers off the bottle or the resin maker's site
resins-add = Add a resin
resins-from-file = A file sliced for this machine (.goo, .ctb, ...) or a resin profile (.cfgx, .ini), or drop one here
resins-import = Import a resin
resins-all-types = All types
resins-from-pool = From the pool
resins-delete = Delete this resin
resins-all-here = Every resin you have is already on this machine.
resins-none-here = No resin on this machine yet. Add one with Add a resin above.
resins-row-in-hand = The plate prints with this resin. Double-click to edit it.
resins-row = Double-click to edit it.
resins-take-off = Take off this machine
resins-use = Use this resin

## files.rs

filter-model = Model
filter-mesh = Mesh
filter-sliced = Sliced file
filter-model-or-project = Model or project
filter-project = Encrust project
filter-printer-profile = Printer profile
filter-resin = Resin profile or sliced file
filter-picture = Picture
filter-profile = Profile

## panels/settings/resin.rs

resin-density = Density
resin-layer-height = Layer height
resin-bottom-lift-speed = Bottom lift speed
resin-bottom-retract-speed = Bottom retract speed
resin-buffer = Buffer
resin-buffer-help = A slow stretch the machine's firmware runs itself: over this height near the vat it moves at this speed, then waits before lighting the layer. Written into the file; the machine starts from its maker's numbers.
resin-buffer-on = Use the buffer
resin-buffer-height = Buffer height
resin-buffer-speed = Buffer speed
resin-buffer-light-off = Wait after the buffer
resin-bottom-light-off = Bottom light off
resin-resin = Resin
resin-exposure-on = Exposure on the { $printer }
resin-waits = Waits
resin-compensation = Compensation
resin-cannot-save = cannot save the resin
resin-cannot-rename = cannot rename the resin
resin-colour = Colour
resin-per = per
resin-per-kg = kg
resin-per-litre = l
resin-light-off-delay = Light-off delay
resin-rest-times = Rest times
resin-waits-note = Counted into the print time, and written into the file.
resin-carried = Carried from { $exposure } s at { $from } mm to { $to } mm.
resin-light-power = Light power
resin-bottom-power = Bottom power
resin-transition-note = Linear: each layer { $step } s shorter than the one under it.
limit-takes-between = This machine takes { $low }–{ $high } { $unit }.
limit-takes-from = This machine takes { $low } { $unit } or more.
limit-takes-up-to = This machine takes { $high } { $unit } at most.
limit-advised-between = Its maker advises { $low }–{ $high } { $unit }.
limit-advised-from = Its maker advises { $low } { $unit } or more.
limit-advised-up-to = Its maker advises { $high } { $unit } at most.
limit-why-thin-layer = A thinner layer means more layers and a longer print.
limit-why-few-bottom-layers = With fewer bottom layers the print may come off the plate.

## panels/settings/resin/motion.rs

# A group heading: the plate's move up off the film after each layer.
motion-lift = Lift
# A group heading: the plate's move back down to the film.
motion-retract = Retract
motion-bottom-lift = Bottom layers' lift
motion-bottom-retract = Bottom layers' retract
# A distance row under Lift or Retract: the stretch of the move nearest the film.
motion-near-film = Near the film
motion-near-film-speed = Speed near the film
# A distance row under Lift: the stretch after the one near the film.
motion-further-up = Further up
motion-further-up-speed = Speed further up
# A distance row under Retract: the stretch before the one near the film.
motion-down = Down
motion-down-speed = Speed down
# Column headings over a motion group's boxes: how far a stretch runs, and how fast.
motion-distance = Distance
motion-speed = Speed
motion-two-speeds-help = Each move runs in two stretches at two speeds. A lift is slow near the film and faster further up; a retract is fast on the way down and slow near the film. Set the second stretch (further up for a lift, near the film for a retract) to { $zero } and the move keeps one speed.

## panels/settings/compensation.rs

comp-every-second-layer = Every second layer
comp-unaccounted = Unaccounted per layer
comp-shrinkage = Shrinkage
comp-from-measured = Work it out from a measured part
comp-tolerance = Tolerance
comp-bottom-tolerance = Bottom tolerance
comp-print-time = Print time
comp-from-print = Work it out from a finished print
comp-shrinkage-title = Shrinkage from a measured part
comp-layer-time-title = Unaccounted time from a print
comp-shrinkage-note = A test part printed at 100 %, cured and measured cold.
comp-drawn = Drawn
comp-measured = Measured
comp-scale = Scale
comp-use-these = Use these
comp-limit = The field takes { $least } to { $most } { $unit }, so it will be held at { $kept }.
comp-same-print = Both times from the same print.
comp-predicted = Predicted
comp-actual = Actual
comp-per-layer = Per layer
comp-use-this = Use this
comp-hours = hours
comp-minutes = minutes
comp-seconds = seconds

## panels/inspector/layers.rs

layers-cusp = Cusp
layers-thinnest = Thinnest layer
layers-from = From
layers-to = To
layers-thickest = Thickest layer
layers-bands =
    { $count ->
        [one] { $count } band
       *[other] { $count } bands
    }
layers-by-height = By height
layers-levels = { $count } levels
layers-levels-blur = { $count } levels, { $blur } px blur
layers-all-greys = All greys
layers-all-greys-blur = All greys, { $blur } px blur
# Aside of the "Edge smoothing" heading: the look ("Off", "8 levels") with the note that layer steps are smoothed too.
layers-with-steps ={ $edges }, smooth steps
layers-edge-smoothing = Edge smoothing
layers-edge-note = Grey levels on the mask edge, to hide the pixel stairs.
layers-look = Look
layers-number = Number
layers-anti-aliased = Anti-aliased masks
look-off = Off
look-sharp = Sharp
look-balanced = Balanced
look-soft = Soft
look-off-line = Raw masks
look-sharp-line = Crisp text
look-balanced-line = The default
look-soft-line = Organic curves
layers-by-hand = The numbers were set by hand. Pick a look to replace them.
layers-open-printer = Open printer settings
layers-planes = Planes a layer
layers-planes-note = a feature thinner than a layer survives, at that many times the cut
layers-height-help = Thinner layers show fewer steps on curved surfaces but take longer: the time grows with the layer count. Adaptive height cuts thin layers where the surface curves and thick ones where it runs straight.
layers-round-grey = Limit edge greys
layers-grey-levels = Grey levels
layers-edge-blur = Edge blur
layers-blur-note = a wide blur dims the wall inside the edge as well; one or two pixels is usual
layers-smooth-steps = Smooth layer steps
layers-smooth-steps-note = The edge of an overhang is dimmed by how little of the layer it fills, so a shallow underside fades from layer to layer instead of stepping. Tops keep their steps.
layers-thickest-reached = The thickest layer reached is { $thickest } µm, not { $asked } µm, so a normal layer takes { $exposure } s rather than { $resin } s.
layers-adaptive = Adaptive height
layers-adaptive-refused = This printer steps the plate by the header's height, so no layer can have one of its own.
layers-no-bands = Every layer takes the resin's exposure. A band replaces it over a height.
layers-bands-note = The bottom block keeps the resin's own exposure whatever a band says.
layers-bands-refused = This printer reads the header alone, so exposure cannot vary by height.
layers-add-band = Add a band
layers-band = Band { $index }
layers-remove-band = Remove this band

## panels/settings/printer.rs

printer-panel-width = Panel width
printer-panel-height = Panel height
printer-lit-width = Lit width
printer-lit-height = Lit height
printer-volume-x = Volume X
printer-volume-y = Volume Y
printer-volume-z = Volume Z
printer-per-layer = Per-layer settings
printer-variable-height = Variable layer height
printer-manufacturer = Manufacturer
printer-display = Display
printer-build-volume = Build volume
printer-output = Output
printer-firmware = Firmware
printer-browser-unsupported = This browser does not let a page reach the printers on your network. Chrome and Edge do; here a sliced file is downloaded.
printer-edited-copy = Your edits to a machine this build also ships. The fields you changed keep your values; every other field follows each release.
printer-use-shipped = Use the shipped profile
printer-cannot-put-back = cannot put the shipped profile back
printer-cannot-save = cannot save the printer
printer-grey-min = Dimmest edge grey
printer-grey-max = Brightest edge grey
printer-grey-range-full = Every edge grey is written as it is.
printer-grey-range-spread = An edge grey is raised to the dimmest, then spread up to the brightest; black and full white stay as they are.
printer-pitch = { $x } × { $y } µm a pixel
printer-mirror = Mirror
printer-mirror-normal = Normal (LCD)
printer-mirror-lcd = Mirrored (LCD)
printer-mirror-dlp = DLP projector
# "Normal", "LCD mirror" and "DLP normal" are the names a maker's slicer shows; keep them in English.
printer-mirror-normal-note = For an LCD screen that takes each layer unmirrored, which the maker's slicer calls Normal.
printer-mirror-lcd-note = For an LCD screen that takes each layer mirrored left to right, as most LCD printers do, which the maker's slicer calls LCD mirror.
printer-mirror-dlp-note = For a DLP projector, which the maker's slicer calls DLP normal.
printer-mirror-wrong = The wrong choice prints the model mirrored.
printer-inset = Plate inset
printer-inset-min-x = Inset at the −X edge
printer-inset-max-x = Inset at the +X edge
printer-inset-min-y = Inset at the −Y edge
printer-inset-max-y = Inset at the +Y edge
printer-inset-note = A model standing in the band is marked, and still slices whole.
printer-per-layer-on = Exposure and motion are read from each layer; .goo calls this advance mode.
printer-per-layer-off = Every layer prints at the header's numbers, and the machine ramps the bottom block itself.
printer-variable-height-note = Off means the plate steps by the header's height, so an adaptive stack is refused.
printer-output-note = What this machine is sliced into, dialog and printer alike.

## network.rs

network-advice-app = If it is switched on, macOS may be keeping Encrust off the local network: allow it under System Settings, Privacy & Security, Local Network.
network-advice-terminal = If it is switched on, macOS may be keeping this window off the local network. Started from a terminal, it has that terminal's permission: start it from Terminal.app, allow your terminal or editor under System Settings, Privacy & Security, Local Network, or run it as an app with `cargo xtask app`.
network-advice-browser = Allow this page to reach the local network in the site settings, opened from the icon left of the address, then scan again.
network-not-reached = not reached yet
network-printing = { $printer } is printing { $file }
network-busy = { $name } is busy: { $state }
network-prusa-sl1 = A Prusa machine prints .sl1; set that as this printer's output.
network-sending = Sending to { $name }
network-not-answering = { $name } is not answering
network-takes-no-files = { $printer } takes no files over the network
network-lists-no-printer = { $printer } lists no printer on the network
network-starting = Starting { $file } on { $name }
network-sent = { $file } is on { $printer }
network-cancelled = Transfer cancelled
network-usb-only = USB only

## panels/settings/printer/connection.rs

connection-usb-note = What is sliced is saved to a file and carried over on a stick.
connection-protocol = Protocol
connection-printers = Printers
connection-found = Found nearby
found-add = Add
connection-scanning = Scanning...
connection-scan-again = Scan again
connection-add = Add
connection-address-hint = Add by address, 192.168.1.42
connection-none-listed = None yet: tick them below, or add one by its address.
# In a browser, where nothing is found nearby and each printer is typed in.
connection-none-typed = None yet: add a printer by its address.
connection-browser-note = A page cannot search the network for printers. Type the address the printer shows in its network settings. The first time, the browser asks whether this page may reach devices on your local network: allow it.
# PrusaLink is a protocol's name.
connection-prusa-in-browser = A page cannot send a file over PrusaLink. Use the desktop app, or download the file and carry it over on a stick.
connection-speaks = Speaks { $theirs }, not { $ours }
connection-not-found = Not found on the network
connection-not-looked = Not looked for yet
connection-take-off = Take off this machine's list
connection-looking = Looking for printers on the network
connection-all-listed = Every printer found is listed.
connection-other-model = Another model than this profile's
connection-add-all = Add all { $count } of this model
connection-set-up-here = Set up in this window
connection-forget-login = Forget the login for { $host }
connection-set-up-another = Set up another
connection-login-note = The login is kept in this window's settings, not in the profile.
connection-password = password
connection-api-key = or an API key

## panels/printer_card.rs

card-open-printer = Open the printer
card-search-failed = The search could not go out on any network
card-nothing-answered = Nothing answered at { $address }
card-destination-several = The printer this profile sends to; press for the others it lists and a new scan
card-not-answering = Not answering
card-connecting = Connecting
card-not-asked = Not asked yet
card-paused = Paused
card-ready = Ready
card-stopped-error = Stopped: { $error }
card-finished = Finished
card-stopped = Stopped
card-last-print = Last print
card-layer-of = Layer { $layer } of { $count }
card-light-source = Light source
card-hood = Hood
card-celsius = { $name } { $value } °C
card-almost-done = Almost done
card-minutes-left = { $minutes } min left
card-hours-left = { $hours } h left
card-time-left = { $hours } h { $minutes } min left

## panels/slice.rs

slice-to = Slice to .{ $extension }
slice-tooltip = Rasterise the plate into a printable file
slice-send-tooltip = Rasterise the plate and send the file to the printer
slice-all = Slice all { $count } plates to .{ $extension }
# Plates on printers writing different containers: each file takes its printer's own.
slice-all-files = Slice all { $count } plates
# Each plate goes to the printer on the network it prints on.
slice-send-all = Send all { $count } plates…
# The Send plates sheet: where each plate goes before Send all starts.
send-plates-title = Send plates
# A plate's row: its name and how many models it holds.
send-plates-plate = { $name } · { $count ->
        [one] 1 model
       *[other] { $count } models
    }
# The resin box of a plate whose printer has no resin set up.
send-plates-no-resin = Pick a resin
# The run picks the first machine of the plate's printer that no other plate takes.
send-plates-first-free = First free
# A plate whose printer takes files only on a drive, not over the network.
send-plates-no-network = No network
send-plates-summary = { $count } of { $total ->
        [one] 1 plate
       *[other] { $total } plates
    } to { $printers ->
        [one] 1 printer
       *[other] { $printers } printers
    }
send-plates-send = Send { $count ->
        [one] 1 plate
       *[other] { $count } plates
    }
# The foot of the Send plates sheet while no plate has a printer to go to yet.
send-plates-count = { $count } of { $total ->
        [one] 1 plate
       *[other] { $total } plates
    }
# Why Send cannot start: every plate is switched off.
send-plates-none = Switch on a plate to send
slice-every-tooltip = All plates with a model: { $count }
slice-send = Slice and send
# The send primary once the plate as it stands is sliced: the file goes as it is, not sliced twice.
slice-send-sliced = Send
slice-send-sliced-tooltip = Send the sliced file to { $name } without slicing again
slice-start-tooltip = Start printing the file that landed on { $name }
slice-start-print = Start print
slice-saved-instead = { $why }; the file will be saved instead.
slice-cannot-send = cannot slice the stack to send
slice-slicing = Slicing
slice-cannot-slice-into = cannot slice into { $path }

## slicing.rs

slicing-cannot-read-profiles = cannot read your profiles in { $dir }
slicing-cannot-read-profiles-browser = cannot read your profiles in this browser
slicing-select-resin = Select a resin
slicing-pick-machine = Pick a machine to know the panel to slice for.
slicing-add-resin = Add a resin to this printer: an exposure is measured on your machine.
slicing-nothing-visible = Nothing visible on the plate to slice.
slicing-supports-growing = The supports are still being built.
# Why a run over every plate cannot start, naming the plate by its number in the plate bar.
slicing-plate-cannot = Plate { $number }: { $reason }
slicing-plate-no-printer = Plate { $number } has no printer
slicing-steps-by-header = This printer steps the plate by the header's layer height.
slicing-one-for-the-stack = A .{ $format } file has one exposure and one layer height for the whole print, so remove the exposure bands and turn off adaptive height.
slicing-no-printer = no printer profile is loaded
slicing-no-resin = no resin is chosen, and an exposure is measured rather than shipped
slicing-nothing-visible-error = nothing visible on the plate to slice
slicing-supports-growing-error = the supports are still being built
slicing-no-format = { $path } names no sliced-file format
slicing-clipped = , { $count } layers cut off at the edge of the panel
slicing-wrote = Wrote { $path } : { $layers } layers, { $volume } ml, { $weight } g{ $cost }{ $clipped }
slicing-cancelled = Slicing cancelled

## panels/destination.rs

slice-speaks-other = { $name } speaks { $theirs }, but this profile sends over { $ours }: set its network in the printer's settings.

## hollow.rs

hollow-nothing-visible = Nothing visible on the plate to hollow.
hollow-nothing-visible-error = nothing visible on the plate to hollow
hollow-done =
    { $count ->
        [0] Nothing on the plate to hollow
        [one] Hollowed { $count } model, saving { $saved } ml
       *[other] Hollowed { $count } models, saving { $saved } ml
    }
hollow-cancelled = Hollowing cancelled

## orient.rs

orient-nothing-visible = Nothing visible on the plate to orient.
orient-nothing-visible-error = nothing visible on the plate to orient
orient-pose = Pose { $index } of { $count }
orient-stepped =
    { $count ->
        [0] No other good pose: change the preset, the supports or the lift to search again
        [one] Stood { $count } model its next good way
       *[other] Stood { $count } models their next good way
    }
orient-turned =
    { $count ->
        [0] Everything already stands the way it prints best
        [one] Turned { $count } model
       *[other] Turned { $count } models
    }
orient-seated =
    { $count ->
        [one] { $turned }; { $count } stands on the plate
       *[other] { $turned }; { $count } stand on the plate
    }
orient-others =
    { $count ->
        [one] { $turned }; Auto-orient again for { $count } other good pose
       *[other] { $turned }; Auto-orient again for { $count } other good poses
    }
orient-supports-ml = { $value } ml of supports
orient-pull = { $value } N of pull
orient-tall = { $value } mm tall

## prepare.rs

prepare-nothing-visible = Nothing visible on the plate to prepare.
prepare-busy = Wait until the current task on the plate finishes.
prepare-running-why = Wait for Prepare for print to end.
prepare-step-orient = Orienting
prepare-step-repair = Repairing
prepare-step-hollow = Hollowing
prepare-step-drain = Looking for drain holes
prepare-step-supports = Placing supports
prepare-step-cavity = Placing supports in the cavity
prepare-step-scan = Checking drainage
prepare-step-check = Checking the layers
prepare-step-arrange = Arranging the plate
prepare-step-save = Saving the file
prepare-step-pause = Waiting for you
# What a paused run says when the recipe's pause gives no message of its own.
prepare-paused = Prepare for print is paused
prepare-check-unread = The layers could not be checked
prepare-save-no-printer-to-send = No printer to send the file to
prepare-cancelled = Prepare for print cancelled; the plate is back as it was
prepare-ended = Prepare for print stopped; the changes made so far are kept
prepare-gate-held = The recipe stopped at this step
prepare-step-cannot-run-yet = The { $step } step does not work here yet
prepare-done =
    { $count ->
        [one] Prepared { $count } model for print
       *[other] Prepared { $count } models for print
    }

## prepare/recipes.rs

prepare-recipe-missing = there is no recipe { $recipe }
# The window's line over the recipe's own error, which stays in English.
prepare-recipe-cannot-run = the recipe { $recipe } cannot run
# The kind of a recipe's step, a noun naming what the step does.
recipe-kind-repair = Repair
recipe-kind-orient = Orientation
recipe-kind-hollow = Hollowing
recipe-kind-drain = Drain holes
recipe-kind-supports = Supports
recipe-kind-check = Check
recipe-kind-arrange = Arrangement
recipe-kind-save = Save
# A step that ends the run when its condition holds.
recipe-kind-gate = Stop condition
recipe-kind-pause = Pause

## relief.rs

relief-nothing-visible = Nothing visible on the plate to press a texture into.
relief-no-textures = None of these models carries a texture. Choose a picture to tile over them, or open an OBJ with its image beside it, or a 3MF with one inside it.
relief-nothing-to-press = nothing on the plate carries a texture to press in
relief-done =
    { $count ->
        [one] Pressed { $depth } mm of relief into { $count } model
       *[other] Pressed { $depth } mm of relief into { $count } models
    }
relief-done-coarsened =
    { $count ->
        [one] Pressed { $depth } mm of relief into { $count } model; { $coarsened } came out on a coarser lattice than precision asked for
       *[other] Pressed { $depth } mm of relief into { $count } models; { $coarsened } came out on a coarser lattice than precision asked for
    }
relief-picked-picture = { $name } is the picture to press

## panels/inspector/position.rs

position-global = Global
position-local = Local
position-move = Move
position-move-reset = Back to the middle of the plate
position-move-along = Move along { $axis }
position-rotation = Rotate
position-rotation-reset = Back to the way the model was imported
position-rotation-about = Rotation about { $axis }
position-scale = Scale
position-scale-reset = Back to the size the model was imported at
position-size = Size
position-ratio = Ratio
position-keep-proportions = Keep proportions
position-axis-size = { $axis } size
position-axis-ratio = { $axis } ratio
position-place = Place
position-on-plate = On the plate
position-centre = Centre
position-scale-to-fit = Scale to fit
position-lift = Lift off the plate
position-click-face = Pick a face
position-lay-on-face = Lay on face
position-auto-orient = Auto-orient
position-limit-tilt = Limit tilt
position-limit-tilt-note = Keeps the turn within this many degrees of the way the model stands now; 0 leaves it as it is.
position-max-tilt = Max tilt
position-clean-surface = Clean surface
position-clean-surface-about = Keeps supports off where the model shows, then searches for the preset among those poses. A pose that shows a few more contacts for far more of the preset is offered beside the choice. Where nothing is painted, what shows is read off the shape: open, detailed faces.
position-paint-shown = Paint
position-paint-shown-clear = Clear
orient-looking = Scoring the ways to stand
orient-proving = Printing the best ones to compare
orient-cancelled = Auto-orient cancelled
orient-preset-supports = Supports
orient-preset-peel = Peel
orient-preset-shortest = Time
orient-preset-auto = Auto
orient-preset-supports-hint = The least resin in supports, whichever way up.
orient-preset-peel-only-hint = The lightest pull on the film; cups and islands are not weighed.
orient-preset-shortest-only-hint = The fewest layers; cups and islands are not weighed.
orient-preset-auto-hint = Supports, pull and print time balanced: none gives up much for the others.
position-mirror-across = Mirror across { $axis }
position-mirror-copy = Mirror a copy
position-place-about = On the plate stands the model on the plate; Centre moves it over the middle of the plate; Lay on face turns the face you click down onto the plate; Mirror flips the picked models, or copies of them stood beside them.

## panels/inspector/paint.rs

paint-brush = Brush
paint-surface-angle = Surface angle
paint-inside = Inside
paint-hint-point = Click to place, shift-click for a line from the last one, alt-click to remove.
paint-hint-point-touch = Tap to place. Above the model, turn on Line for a line from the last one, or Remove to take one away.
paint-hint-paint = Drag to paint, Cmd-Shift-click a surface, alt to erase.
paint-hint-paint-touch = Drag to paint. Above the model, turn on Surface to paint a whole surface at a tap, or Erase to take paint off.
paint-hint-block = Drag to block, Cmd-Shift-click a surface, alt to erase.
paint-hint-block-touch = Drag to block. Above the model, turn on Surface to block a whole surface at a tap, or Erase to take blocks off.
paint-hint-erase = Drag to take paint and blocks off, Cmd-Shift-click a surface.
paint-hint-erase-touch = Drag to take paint and blocks off. Turn on Surface above the model, and a tap clears a whole surface.
paint-fill-help = How a filled area is held: Rim along its edge, Inside across the rest. Offset is how far in each starts — the rim from the edge, the inside from the rim. A second rim stands inside the first for large flat areas. The inside is laid on a grid, in rings that follow the rim, or scattered. Each can be built to a profile of its own, or to the group in hand. Smaller spacing is denser and holds better, but leaves more marks.
paint-rim = Rim
paint-line-spacing = Line spacing
paint-offset = Offset
paint-second-rim = Second rim
paint-second-rim-gap = Inside the first
paint-pattern-grid = Grid
paint-pattern-rings = Rings
paint-pattern-random = Random
paint-profile = Profile
paint-profile-in-hand = Group in hand
paint-fill = Fill painted areas
paint-filled =
    { $count ->
        [0] The painted areas had nowhere to put a support
        [one] Filled the painted areas with { $count } support
       *[other] Filled the painted areas with { $count } supports
    }
paint-clear-blocked = Clear blocked areas
paint-clear-both = Clear painted and blocked areas
paint-clear-painted = Clear painted areas
paint-dropped =
    { $count ->
        [one] Dropped { $name } and { $count } support
       *[other] Dropped { $name } and { $count } supports
    }

## panels/inspector/drain.rs

drain-hole-size = Hole size
drain-trapped-resin = Trapped resin
drain-opening = Opening
drain-raft-opening-note = Click the model or its raft to put one down, alt-click a hole to take it away. Each one is cut the moment it is placed, hollow or not, and a click on the floor of a hole drills on through it. Supports are never cut: a click passes through them.
drain-raft-opening-note-touch = Tap the model or its raft to put one down; to take one away, turn on Remove above the model and tap the hole. Each one is cut the moment it is placed, hollow or not, and a tap on the floor of a hole drills on through it. Supports are never cut: a tap passes through them.
drain-fact = { $count } trapped
drain-fact-unchecked = Not checked
drain-dig = Dig the channel ({ $count } points)
drain-dig-tooltip = A tube of the hole size runs under every point, open at its two ends alone.
drain-dug =
    { $count ->
        [one] { $count } channel dug
       *[other] { $count } channels dug
    }
drain-check-again = Check again
drain-check = Check drainage
drain-check-tooltip = Cuts the plate and follows the air through it, looking for resin with no way out.
drain-cancelled = Drainage check cancelled
# A word in the tight companion button beside Check drainage: drills the holes found for you.
drain-auto = Auto
drain-auto-tooltip = Looks for a drain hole and a vent for each pocket of trapped resin in the selected models, and drills those that a new check confirms let the resin out.
drain-auto-looking = Looking for drain holes
drain-hole = Hole
drain-channel = Channel
drain-channel-note = Each press on the model adds a point; the channel takes the hole's width and outline and runs under all of them, open at its two ends alone.
drain-sizes-note = The depth is measured from the surface inwards. A taper under 1 makes it a cone.
drain-round = Round
drain-polygon = Polygon
drain-sides = Sides
drain-turn = Turn
drain-polygon-note = The corners lie on the hole size and the turn is measured from the level. In a side wall, turn it until a corner is at the top: a pointed roof prints without sagging.
drain-plugs = Plugs
drain-plugs-switch-note = While this is on, each hole you drill gets a plug on the plate beside its model as soon as it is cut: what the hole took out of the wall, narrower all round by the gap, its outer face following the surface so it closes flush. While it is off, new holes get no plug, and plugs already on the plate stay.
drain-plug-gap = Gap per side
drain-plug-drift = The resin's tolerance compensation is off, so the plug is drawn { $drift } mm wider a side to print at this gap.
drain-plug-name = { $name } (plug { $index })
drain-plugs-failed = The plugs for the drain holes could not be cut.
drill-refused = The holes in { $name } are cut by approximation: the model could not be read as a solid, even mended, so they may cut what stands in them too.
drain-plugs-closed = { $count ->
    [one] One hole gets no plug: the gap per side is as wide as its mouth.
   *[other] { $count } holes get no plug: the gap per side is as wide as their mouths.
}
drain-plugs-sampled = { $count ->
    [one] One plug follows the surface only approximately: the model could not be read as a solid, even mended.
   *[other] { $count } plugs follow the surface only approximately: the model could not be read as a solid, even mended.
}
drain-plugs-aside = { $count ->
    [one] One plug finds no free room on the plate and stands past the plate's right edge.
   *[other] { $count } plugs find no free room on the plate and stand past the plate's right edge.
}
drain-none-cut = No hole and no channel is cut yet.
drain-clear-cuts =
    { $count ->
        [one] Clear { $count } cut
       *[other] Clear { $count } cuts
    }
drain-nothing-trapped = Nothing is trapped: the resin can get out of every model on the plate.
drain-not-checked = Not checked yet
drain-not-checked-why = Check finds the cavities resin cannot leave.
drain-held = { $volume } ml cannot get out
drain-held-note = It cures inside and adds weight the peel has to pull. Each pocket is painted red under the x-ray, and each needs a hole of its own.
drain-holes-placed =
    { $count ->
        [one] { $count } hole placed
       *[other] { $count } holes placed
    }
drain-drill-each = Drill a hole into each
drain-lowest-point = Each hole goes in at the lowest point of its pocket.
drain-pocket = pocket { $index }
drain-drill = Drill
drain-drill-tooltip = A hole at this pocket's lowest point

## updates.rs

update-error-fetch = cannot fetch { $url }
update-error-feed = the update feed is not readable
update-error-version = `{ $version }` is not a release version
update-error-foreign = the feed points outside this project's releases: { $url }
update-error-signature = the download is not signed with the Encrust release key
update-error-signed = the signature is for `{ $found }`, not `{ $expected }`
update-error-archive = the downloaded archive cannot be unpacked
update-error-missing = the downloaded archive holds no `{ $name }`
update-error-replace = cannot replace { $path }
update-error-package = the package manager refused the new package: { $said }
update-error-password = the system gave no permission to install; download the new package from the release page
update-error-cancelled = the download was cancelled
update-error-store = the Microsoft Store did not answer
update-no-build = This release has no build for this platform.
update-cannot-check = cannot check for updates
update-installed = Encrust { $version } is installed
update-close-others = Close the other Encrust windows and tools, then restart.
update-cannot-install = cannot install Encrust { $version }
update-cannot-open-store = cannot open the Microsoft Store

## updates/install.rs

update-dev-build = A development build is updated by building it.
update-no-exe = The running program cannot be located.
update-by-store = This copy is updated by the Microsoft Store.
update-by-package = This copy is updated by downloading the new package.
# macOS: the app was opened from a disk image or from Downloads, where it cannot be replaced.
update-move-app = To update Encrust, move it to the Applications folder and open it from there.

## panels/settings/updates.rs

updates-by-store = The Microsoft Store keeps this copy up to date.
updates-store-link = Encrust in the Microsoft Store
updates-daily = Look for a new release once a day
updates-privacy = One request a day to GitHub for the newest release. It carries this build's version and nothing else, and GitHub sees your address. Nothing is downloaded or installed until you ask.
updates-check-now = Check now
updates-looking = Looking for a new release
updates-newest = This is the newest release.
updates-installing = Downloading and checking the signature
updates-restart-now = Restart now
updates-in-store = Update in the Microsoft Store
updates-install = Download and install
updates-skip = Skip this version
updates-release-page = Release page

## panels/start.rs

start-title = Start a plate
# The button in the page's corner, for the snow and the string of lights together.
start-decorations-off = Turn off the decorations
start-decorations-on = Turn on the decorations
start-setup = { $machine } · { $resin } · { $layer } µm
start-zone = Open a model or a project
start-drop-here = Drop a model or a project
start-drop-formats = STL, OBJ, 3MF, a sliced file, or an .encrust project
start-open-model = Open a model
start-open-project = Open a project
start-recent = Recent
start-test-prints = Test prints
start-clear-recent = Clear the list
start-models =
    { $count ->
        [one] { $count } model
       *[other] { $count } models
    }
start-nothing-recent = Nothing opened yet. A model or a project you open is shown here.
start-test-print = Test print
start-gone = { $path } is no longer there
# A test print's tile, before it is fetched.
start-download = Download
# A test print's tile, while it is fetched and its size is not known yet.
start-downloading = Downloading
# Why a fetched test print could not be put on disk; the reason follows in English.
start-download-write = cannot write { $path }
# A test print that could not be fetched, and why.
start-download-failed = { $name } was not downloaded: { $error }
start-project = Project

## panels/unreadable_profiles.rs

notice-unreadable =
    { $count ->
        [one] One of your profiles would not read and was left out
       *[other] { $count } of your profiles would not read and were left out
    }
notice-unreadable-file = { $path }: { $reason }
notice-reset-profiles = Reset to shipped
notice-delete-profiles = Delete them

## panels/stage_notice.rs

notice-cutting-preview = Cutting the layers to preview
notice-finding-walk = Finding the shortest way along the surface
notice-exporting = Exporting the models
# A project file being written; $name is its file name.
notice-saving-project = Saving { $name }
notice-drain-reading = Reading the model for its holes and plugs
notice-drain-drilling = Drilling the holes
notice-drain-plugs = { $count ->
    [one] Cutting the plug
   *[other] Cutting { $count } plugs
}
notice-drain-stopped = Stopped: the holes stay, cut approximately, and the new ones get no plug.
# $step is one of the prepare-step messages: what the run is doing now.
notice-preparing = Preparing for print: { $step }
# Moves a paused Prepare for print on to its next step.
notice-prepare-continue = Continue
# Tries the failed step of a waiting Prepare for print again and goes on.
notice-prepare-retry = Retry
# Tooltip of the close square on a waiting Prepare for print's notice.
notice-prepare-end = Stop here and keep the plate as it is now
# A waiting run's notice. $number is the recipe's step it waits at, $why the reason it waits.
notice-prepare-waits-at = Step { $number }: { $why }
notice-broken-one = { $name } is broken
notice-broken-several = { $count } models on this plate are broken
notice-repair = Repair
notice-repair-all = Repair all
notice-keep-as-is = Keep as it is
notice-no-printer-resin = No printer or resin yet
notice-no-printer = No printer yet
notice-no-resin = No resin on this printer yet
notice-no-resin-why = Slicing needs exposure times.
notice-no-printer-why = Slicing needs the screen and the volume of a machine.
notice-set-up = Set up
notice-put-away = Put away
# A file made in a browser on a tablet or a phone; $name is its file name.
notice-ready-one = { $name } is ready
notice-ready-several = { $count ->
    [one] { $count } file is ready
   *[other] { $count } files are ready
}
notice-ready-how = Save it or send it to another app
# Opens the system's share sheet.
notice-ready-share = Share
# Beside Share: saves the file on the device through the browser.
notice-ready-download = Download
notice-ready-put-away = Put away without saving
# A cut into parts was asked for, but some of its cuts would be made with no joint.
notice-cut-plain = { $count ->
    [one] { $count } cut would get no joint
   *[other] { $count } cuts would get no joint
}
# $cuts is the numbers of those cuts, as in the Cuts list: "2, 5".
notice-cut-plain-which = { $count ->
    [one] Cut { $cuts }: change or turn off its joint, or move the cut
   *[other] Cuts { $cuts }: change or turn off their joints, or move the cuts
}
# Makes the cut into parts though those cuts get no joint.
notice-cut-anyway = Cut anyway
# A slice was held back: what the browser lets Encrust use would not hold it.
notice-slice-short = Slicing may run out of memory
# Both are megabytes: what the slice takes, and what is left.
notice-slice-short-by = Needs about { $needs } MB, { $free } MB free
# Both of the above in one line, for a recipe's run that stops at it.
notice-slice-short-told = Slicing may run out of memory: needs about { $needs } MB, { $free } MB free
# Slices the plate though the memory may run out.
notice-slice-anyway = Slice anyway
# Over a copy of a plate Encrust kept while it was not saved, from a run that ended without closing.
notice-recover = The last run ended without saving
notice-recover-when = Copied { $when }
# The name of the project file the plate belonged to, and how long ago it was copied.
notice-recover-of = { $name }, copied { $when }
notice-recover-restore = Restore
notice-recover-discard = Discard the copy
notice-recover-discard-again = Press the cross again to discard

## project.rs

project-save-and-close = Save and close
project-save-and-new = Save and start a new project
project-close-without-saving = Close without saving
project-new-without-saving = Start a new project without saving
project-save-and-open = Save and open the other project
project-open-without-saving = Open the other project without saving
project-cannot-open = cannot open the project { $path }
project-opened-note = Opened { $path }; { $note }
# $count is how many projects opened together with it were not opened.
projects-left-out = { $count ->
    [one] One project was opened; { $count } more was left out, since a window holds one project at a time.
   *[other] One project was opened; { $count } more were left out, since a window holds one project at a time.
}
# $release is the version number of the newer Encrust, such as 0.12.0.
project-opened-newer = The project { $path } was saved by a newer version, Encrust { $release }: settings this version does not know are left out, and Save asks for a new name.
# $release is the version number of the newer Encrust, such as 0.12.0.
project-save-newer = The project { $path } was saved by a newer version, Encrust { $release }, and is not overwritten: choose a new name for the plate.
project-cannot-draw = cannot draw the project's picture
project-cannot-write = cannot write the project { $path }
project-write-lost = the thread writing the project stopped without finishing
project-unsaved = This plate has changes that are not in a project file.
project-recovered = Restored the plate as Encrust last copied it; it is not saved yet.
# $names lists support groups, comma separated. "Update to the saved profile" is the menu item under Save.
project-supports-behind = Support groups whose profile was saved again since this project was saved: { $names }. Choose Update to the saved profile under Save to bring them up to date.
project-keep-working = Keep working

## project/state.rs

project-missing-printer = the printer { $printer } it names is not among yours, so yours stays
project-missing-resin = the resin { $resin } it names is not among yours, so yours stays
project-missing-both = the printer { $printer } and the resin { $resin } it names are not among yours, so yours stay

## autosave.rs

autosave-cannot-write = Could not keep a copy of the unsaved plate: { $reason }

## panels/section.rs

view-model = Model
view-side-by-side = Model and layer side by side
view-mask = Layer mask
section-pause = Pause
section-of = of { $count }
section-no-layers = No layers
section-no-layers-yet = No layers yet
section-height-of = { $height } of { $top } mm
section-type-layer = Type a layer to go to
section-layer-field = Layer { $layer }, type a layer to go to
section-go-to-issue = { $issue } on layer { $layer }: click to go to it
section-slider = Layer, of { $count }
section-nothing-to-cut = Nothing on the plate to cut through yet
section-layers-range = Layers { $first } to { $layer }

## panels/settings/confirm.rs

confirm-cannot-undo = This cannot be undone.
confirm-click-again = Press again to go ahead
confirm-asked-delete = Delete?
confirm-asked-take-off = Take off?
confirm-asked-stop = Stop?
confirm-machine-stays = The machine stays in the library, so it can be added again with the numbers this build ships.
confirm-untouched-resin = Nothing was ever typed into it, so it is not kept in the pool.
confirm-stays-in-pool = It stays in the pool, for this or any other printer to take back.
confirm-stays-measured = It stays in the pool, measured on { $printers }.
confirm-comes-off = It comes off { $printers } as well.
confirm-reset-unreadable = Reset the profiles that would not read
confirm-delete-unreadable = Delete the profiles that would not read
confirm-reset-named = Throw away your copies of { $names } and use the ones this version ships?
confirm-reset = Reset
confirm-reset-own-gone = Profiles of your own that would not read are deleted too, as nothing ships in their place: { $names }.
confirm-delete-own-named = Delete { $names }? They are your own, they would not read, and nothing ships in their place.
confirm-delete = Delete

## panels/report.rs

report-what-happened = What happened, and what you expected instead
report-steps = How to reproduce it
report-title = Report a problem
report-stays-here = Nothing is sent from here, and your model is never in the report.
report-crashed = Encrust closed because of an error last time
report-crashed-why = Say below what you did just before. The error is already in the report.
report-include = Add to the report
report-handed-why = The issue form opened in your browser. If its Report from Encrust field is empty, paste the report there.
# The tooltip of Open an issue.
report-open-issue-tooltip = Opens the issue form on GitHub with the report filled in, and copies the report as well
report-include-profiles = The printer and resin profiles
report-include-settings = What the tool panels are set to
report-include-plate = How much stands on the plate
report-the-report = The report
report-open-issue = Open an issue
report-copy = Copy the report
report-copied = The report is on your clipboard
report-save = Save it as a file
report-cannot-write = cannot write the report to { $path }
report-cannot-hand-over = cannot hand over the report

## sliced.rs

sliced-no-panel = the file states no panel size and no printer of its panel is known; choose the printer it was cut for first
sliced-no-layers = { $name } has no layers
sliced-layer-unreachable = layer { $layer } of { $name } stands nowhere a printer reaches
sliced-cannot-decode = cannot decode layer { $layer } of { $name }
sliced-no-pixel = { $name } lights no pixel

## scene.rs

defect-open = The surface is not closed: { $count } edges have nothing on the other side
defect-degenerate = { $count } faces with no area
defect-duplicate = { $count } faces drawn twice over
note-folded = { $count } edges where faces lie folded onto each other, sliced as they stand
repaired-faces-removed = Repaired: { $count } collapsed or doubled faces removed
repaired-flipped = Repaired: { $count } faces turned the right way round
repaired-inverted = Repaired: { $count } shells turned the right way out
scene-plate-name = Plate { $index }
scene-copy-numbered = { $name } copy { $count }
# The scope-* messages are what a tool works on, set into the tooltips of the Hollow,
# Supports and Relief buttons as their { $scope }.
scope-selected-one = the selected model
scope-selected = the { $count } selected models
scope-plate-one = the one model on the plate
scope-plate = all { $count } models on the plate

## panels/scene_panel.rs

models-broken = Broken
# A model standing into another model, or its supports into one.
models-meets = Meets
# The models it meets, by name, joined by commas.
models-meets-names = Meets { $names }. Click to go to where they meet.
models-title = Models
# Tooltip of the Models button in a narrow window; counts the models of every plate.
models-button = { $count ->
    [one] { $count } model in the project
   *[other] { $count } models in the project
}
# The button on a phone that opens the list of models; counts the models of every plate.
models-count = Models · { $count }
# Tooltip of the cross that closes that list on a phone; the models stay in the project.
models-close = Close the model list
models-selected = { $count } selected
models-picked = { $count } picked
models-project = · { $name }
models-arrange = Arrange the plate
models-duplicate = Duplicate { $count } models
models-array = Array
models-columns = Columns
models-rows = Rows
models-lay-out = Lay out
models-show = Show { $name }
# The edit that made a model, one or two words after the file name in the model's row; keep it short.
models-step-lower = Lower
models-step-upper = Upper
models-step-dowel = Dowel { $index }
models-step-part = Part { $index }
models-step-plug = Plug { $index }
models-import-found = What the import found

## samples.rs

sample-detail = Detail test
sample-detail-about = Spikes, ledges at three angles and the mark's overhangs, all without supports.
sample-exposure = Exposure check
sample-exposure-about = Pins and fins break off underexposed, slots and holes close up overexposed.
sample-surface = Surface finish
sample-surface-about = A dome and a column show the pixel steps and anti-aliasing, a ramp the layers.
sample-fit = Fit gauge
sample-fit-about = Pins 0.3 mm under to 0.1 mm over a 6 mm hole, shortest smallest: which go in.
sample-crustling = Crustling
sample-crustling-about = The project's mascot: a small stone tortoise with crystals growing out of its shell, 30 mm across. Its claws, sharp crystal faces and pitted plates show how fine a detail your resin and supports can hold. Fetched from the project's repository on the first click, about 9 MB.
# A test print that could not be made into a file to open; the reason follows in English.
sample-cannot-open = cannot open { $name }: { $reason }

## job.rs

job-rasterising = Rasterising
job-thread-stopped = the slicing thread stopped without finishing
job-cancelling = Cancelling
job-progress = { $stage } layer { $done } of { $total }
job-working = { $stage }...

## job/pipeline.rs

job-cannot-start-threads = cannot start the slicing threads
job-cannot-slice = cannot slice the model
job-cannot-measure = cannot measure the stack

## panels/inspector.rs

# Tooltip of the cross on a tool's card: closes the card and goes back to Select.
inspector-close = Close the tool
inspector-about-select = Pick a model, then move, turn, size, lay down and mirror it.
inspector-about-measure = Pick two points or two flat faces on a model.
inspector-about-hollow = Cut a cavity to save resin and lighten the peel.
inspector-about-drain = Let resin out of a hollow model.
inspector-about-cut-tool = Split a model along a plane, along a line drawn on it, or into its parts.
inspector-about-relief = Press a texture into a model's surface, write text on it, or combine models into one.
inspector-about-supports = Hold up what hangs over nothing.
inspector-about-repair = What is wrong with the surface of the models, and the repair that closes, turns or wraps it.
inspector-about-check = What will fail on the machine, with the layer it fails on.
inspector-about-print-settings = How this plate is cut and exposed. It starts from the printer's and resin's settings, and what you change here is for this plate only: opening a project, starting a new one, adding a plate or restarting takes them again. To change what every plate starts from, edit the printer or the resin in Settings.

## web/files.rs

web-cannot-open-dialog = cannot open the file dialog: { $error }
web-cannot-hand-over = cannot hand over { $name }: { $error }
web-cannot-keep = the browser cannot keep the sliced file to send it: { $error }
web-cannot-read = cannot read { $name }: { $error }
web-nothing-to-open = nothing to open among the files picked; pick a .{ $extensions }

## preview/picture.rs

preview-no-stack = no sliced stack to preview
preview-no-plate = no plate to preview
preview-cannot-cut-under = cannot cut the layer under the one being previewed
preview-not-in-stack = layer { $index } is not in the stack
preview-cannot-rasterise = cannot rasterise the layer at z = { $z } mm

## panels/printer_card/controls.rs

controls-stop-cost = A stopped print cannot be resumed.
controls-film = Release film { $lifts } of { $max } lifts
controls-copy = Copy
controls-camera-off = Turn the camera off
controls-rtsp = The stream is RTSP: open the address in a player that takes it.
controls-camera = Camera stream

## import.rs

import-and-more = { $first }, and { $count } more
import-cancelled = Opening cancelled
import-no-extension = { $name } has no file extension
import-cannot-load = cannot load { $name }
import-no-vertices = { $name } has no vertices

## repair.rs

repair-gone = { $name } is no longer on the plate
repair-kept = { $name } could not be repaired without leaving more wrong with it, so it is as it came
repair-nothing = { $name } had nothing left to repair
repair-no-patch = { $name } has { $count } boundaries with no patch that would close them
repair-done = Repaired { $name }: { $what }
repair-done-open = Repaired { $name }: { $what }; { $count } boundaries could not be closed
repair-closed-holes =
    { $count ->
        [one] closed { $count } hole
       *[other] closed { $count } holes
    }
repair-dropped-faces =
    { $count ->
        [one] dropped { $count } face drawn twice
       *[other] dropped { $count } faces drawn twice
    }
repair-stitched-seams =
    { $count ->
        [one] stitched { $count } seam
       *[other] stitched { $count } seams
    }
repair-dropped-shells =
    { $count ->
        [one] dropped { $count } speck enclosing nothing
       *[other] dropped { $count } specks enclosing nothing
    }

repair-cancelled = Repair cancelled
repair-failed = { $name } could not be repaired: { $reason }
repair-turned-faces =
    { $count ->
        [one] turned { $count } face
       *[other] turned { $count } faces
    }
repair-removed-supports =
    { $count ->
        [one] removed { $count } support
       *[other] removed { $count } supports
    }
# Supports shaped by hand that the mended surface stood in the way of, or took the footing of.
repair-regrew-supports =
    { $count ->
        [one] regrew { $count } support edited by hand
       *[other] regrew { $count } supports edited by hand
    }
# After several models were repaired together, none losing a support but some regrowing one:
# $mended of the $total came out sound.
repair-several = Repaired { $mended } of { $total } models
# The same where $count supports were removed from the models in all.
repair-several-removed-supports =
    { $count ->
        [one] Repaired { $mended } of { $total } models, removed { $count } support
       *[other] Repaired { $mended } of { $total } models, removed { $count } supports
    }
# $said is what was done or why it was not, as "Dropped 1 shell of Bust" or "Repair cancelled".
repair-and-removed-supports =
    { $count ->
        [one] { $said }; { $count } support was removed
       *[other] { $said }; { $count } supports were removed
    }
# $said as in the message before; the supports are those shaped by hand.
repair-and-regrew-supports =
    { $count ->
        [one] { $said }; { $count } support edited by hand was regrown
       *[other] { $said }; { $count } supports edited by hand were regrown
    }
# Said beside a Repair button before it is pressed.
repair-may-remove-supports = Repair removes supports left without a surface.
repair-wrapped = wrapped in one surface
repair-not-wrapped = not wrapped, as the shells do not union exactly

## panels/inspector/repair.rs

repair-mode-model = Model: find what is wrong and repair it
repair-mode-faces = Faces: turn, drop and bridge by hand
repair-shells-title = Shells
repair-shells-one = Pick one model to list its shells.
repair-shells-note = Every part of the model whose faces join each other. A press on one picks it and brings the camera to it; the eye hides it from view while this list is open, to see what lies behind or inside it; the bin drops it at once. The buttons in the heading pick every shell under a hundredth of the largest one's area, or turn the pick over.
repair-listing = Listing the shells
repair-shell = Shell { $number }
repair-shell-faces =
    { $count ->
        [one] { $count } face
       *[other] { $count } faces
    }
repair-shell-faces-open =
    { $count ->
        [one] { $count } face, open
       *[other] { $count } faces, open
    }
repair-drop-shell = Drop this shell
repair-drop-shells =
    { $count ->
        [one] Drop { $count } shell
       *[other] Drop { $count } shells
    }
repair-pick-small = Pick the small shells
repair-pick-invert = Invert the pick
repair-pick = Pick
repair-pick-faces = Faces
repair-pick-edges = Edges
repair-pick-faces-note = Drag the brush over a model to pick faces, with alt to let them go; Cmd and Shift together pick a whole surface, as far as it turns no more than the angle. Flip turns them over, Delete drops them.
repair-pick-faces-note-touch = Drag the brush over a model to pick faces. Above the model, turn on Let go to take faces off the pick, or Surface to pick a whole surface, as far as it turns no more than the angle. Flip turns them over, Delete drops them.
repair-pick-edges-note = Pick two open edges, drawn round the holes, and Bridge lays faces between them, wound as the faces beside them. A third pick lets the first go.
repair-brush = Brush
repair-brush-radius = Radius
repair-flood-angle = Surface angle
repair-picked = Picked
repair-picked-model = Model
repair-picked-faces = Faces
repair-picked-edges = Open edges
repair-of-two = { $count } of 2
repair-nothing-picked = Nothing picked.
repair-no-edge-near = No open edge near the pointer: click on the outline of a hole
repair-no-open-edges = No open edges: the models are closed, with no hole to bridge
repair-finding-edges = Finding the open edges
repair-clear-picks = Clear
repair-flip-faces = Flip
repair-delete-faces = Delete
repair-bridge = Bridge
repair-pick-faces-first = Pick faces with the brush first.
repair-pick-two-edges = Pick two open edges first.
repair-editing = Changing the faces
edit-flipped =
    { $count ->
        [one] Turned { $count } face of { $name }
       *[other] Turned { $count } faces of { $name }
    }
edit-removed =
    { $count ->
        [one] Dropped { $count } face of { $name }
       *[other] Dropped { $count } faces of { $name }
    }
edit-bridged =
    { $count ->
        [one] Bridged with { $count } face on { $name }
       *[other] Bridged with { $count } faces on { $name }
    }
edit-dropped-shells =
    { $count ->
        [one] Dropped { $count } shell of { $name }
       *[other] Dropped { $count } shells of { $name }
    }
edit-mended =
    { $count ->
        [one] Made { $count } change to the faces of { $name }
       *[other] Made { $count } changes to the faces of { $name }
    }
edit-no-such-face = { $name } has no face { $number }; faces are numbered from 0
edit-no-such-shell = { $name } has no shell { $number }; shells are numbered from 1
edit-nothing-left = That is the whole of { $name }: dropping it would leave nothing
edit-bridge-not-open = One of the edges is not open any more, so there is nothing to bridge
edit-bridge-same = An edge cannot be bridged to itself
edit-bridge-in-line = The two edges lie on one line, so no face spans them
job-thread-stopped-edit = the thread changing the faces stopped without finishing
repair-found = Found
repair-found-note = What import found in the models the tool works on: those picked, or every model on the plate. A press on a row marks it on the models and brings the camera to the first of them, each press after to the next, and the press after the last puts the marks away. Faces crossing each other are counted by the magnifier, which takes a while on a large model.
repair-nothing-found = Nothing to repair.
repair-count-crossings = Count crossing faces
repair-nothing-on-plate = No model on the plate.
repair-holes = Holes
repair-open-edges = Open edges
repair-flat-faces = Faces without area
repair-doubled-faces = Faces drawn twice
repair-shells = Shells
repair-crossing-faces = Crossing faces
repair-uncounted = –
repair-counting = …
repair-method = Method
repair-method-repair = Repair
repair-method-close-holes = Close holes
repair-method-close-small-holes = Close small holes
repair-method-turn = Turn faces
repair-method-wrap = Wrap
repair-method-deep = Deep repair
repair-method-repair-note = Stitches seams, drops faces drawn twice and specks enclosing nothing, closes every hole and turns the patches outward. Leaves the model as it came if that would leave more wrong.
repair-method-close-holes-note = Closes every hole and turns the patches outward, and nothing else.
repair-method-close-small-holes-note = Closes only the holes one missing face leaves, and turns nothing.
repair-method-turn-note = Turns the faces wound the wrong way so every shell faces outward, and adds nothing.
repair-method-wrap-note = Repairs, then wraps the model in one outer surface: overlapping shells are joined exactly, and a part standing wholly inside another is lost in it. A hollow inside keeps its cavity. Where shells cannot be joined, as where one crosses itself, only the repair is kept.
repair-method-deep-note = Repairs, wraps and repairs again, for a model the other methods leave broken. As with Wrap, a part wholly inside another is lost in it.
repair-settings = Settings
repair-settings-note = A vertex standing off an open edge within the seam tolerance is stitched into it. A shell enclosing nothing with less area than the smallest speck is dropped.
repair-seam-tolerance = Seam tolerance
repair-smallest-shell = Smallest speck
repair-repair = Repair
repair-repairing = Repairing

## panels/view_cube.rs

cube-top = Top
cube-bottom = Bottom
cube-front = Front
cube-back = Back
cube-right = Right
cube-left = Left
# The button under the cube, and the action in the View menu, the key sheet and Find.
cube-home = Home view

## panels/mask_pane.rs

mask-pick-machine = Pick a machine to know the panel to draw the layers on.
mask-no-stack = No stack to show yet.
mask-pixels = { $width } × { $height } px
zoom-out = Zoom out
zoom-in = Zoom in
zoom-whole = Show the whole of it, or double click
mask-cannot-draw = cannot draw the layer
mask-cannot-draw-full = cannot draw the layer in full

## network/errands.rs

errand-pausing = Pausing
errand-resuming = Resuming
errand-stopping = Stopping
errand-camera-on = Turning the camera on
errand-camera-off = Turning the camera off
errand-no-answer = the errand ended without an answer

## app.rs

app-cannot-build-preview = cannot build the layer preview

## job/hollow.rs

job-thread-stopped-hollowing = the hollowing thread stopped without finishing
hollow-no-room = the wall is too thick to leave room for a cavity inside the model
job-hollow-stopping = Stopping...
# The model of a plate being hollowed, then the step it is in.
job-hollow-model-step = Model { $index } of { $total }: { $step }
job-step-preparing = Checking the model
job-step-seeding = Measuring the surface
job-step-carrying = Building the field
job-step-refining = Refining the field
job-step-surfacing = Building the surface
job-step-shaping = Finishing
job-step-reading = Reading the models
job-step-combining = Combining them
job-step-finishing = Building the result
job-step-mending = Repairing the mesh
job-step-crossing = Finding where it crosses itself
job-step-searching = Finding the best way to stand it
job-step-parting = Cuts made: { $done } of { $total }
job-step-surveying = Reading the model's shape
job-step-painting = Painting the model into parts
job-hollow-preparing = Checking the model
job-hollow-seeding = Measuring the surface
job-hollow-carrying = Reaching across the wall
job-hollow-refining = Shaping the wall
job-hollow-surfacing = Building the inner surface
job-hollow-shaping = Finishing the shell

## job/import.rs

job-thread-stopped-import = the import thread stopped without finishing
import-stage-reading = Reading
import-stage-repairing = Repairing
import-stage-surfacing = Surfacing
import-stage-indexing = Indexing
import-stage = { $stage } { $name }

## job/measure.rs

# Both are megabytes: what measuring the plate takes in a browser, and what is left.
job-measure-short = Not enough memory to measure this plate: needs about { $needs } MB, { $free } MB free
job-thread-stopped-measuring = the measuring thread stopped without finishing

## job/orient.rs

job-thread-stopped-orientation = the orientation thread stopped without finishing
job-orient-none = the search found no orientation

## job/place.rs

job-thread-stopped-support = the support thread stopped without finishing
printer-printing-file = { $state }, { $file }, { $percent }%
job-cutting-plate = Cutting the plate...

## job/preview.rs

job-thread-stopped-preview = the preview thread stopped without finishing

## job/relief.rs

job-thread-stopped-relief = the relief thread stopped without finishing
job-relief-no-texture = a model has no texture to press

## job/send.rs

job-thread-stopped-network = the network thread stopped without finishing
job-send-starting = Starting { $printer }
job-send-connecting = Connecting to { $printer }

## job/drains.rs

job-thread-stopped-drain-search = the drain hole search thread stopped without finishing

## job/trapped.rs

job-thread-stopped-drainage = the drainage thread stopped without finishing

## job/repair.rs

job-thread-stopped-repair = the repair thread stopped without finishing

## arrange.rs

# A placing the core refused (Arrange, Duplicate, Array, a printer change, an import).
placing-no-footprint = a model on the plate covers nothing to place it by
arrange-nothing = Nothing visible on the plate to arrange
# A placing the core refused, as above; the reason follows in English.
placing-failed = the models could not be placed: { $reason }
arrange-done = Arranged { $count } models
arrange-cleared =
    { $count ->
        [one] Moved { $count } model out of the way
       *[other] Moved { $count } models out of the way
    }
arrange-turned =
    { $count ->
        [one] Turned { $count } model to fit the plate
       *[other] Turned { $count } models to fit the plate
    }
arrange-short =
    { $count ->
        [one] Arranged the plate; { $count } model found no room
       *[other] Arranged the plate; { $count } models found no room
    }

## drain.rs

drain-nothing-visible = nothing visible on the plate to check
drain-found =
    { $count ->
        [0] No trapped resin: everything can drain
        [one] { $count } pocket of trapped resin
       *[other] { $count } pockets of trapped resin
    }

## drain/auto.rs

drain-auto-cancelled = Drain hole search cancelled
drain-auto-drilled =
    { $count ->
        [0] No hole drilled
        [one] { $count } hole drilled
       *[other] { $count } holes drilled
    }
drain-auto-trapped = 
    { $count ->
        [one] { $count } pocket could not be drained and stays red.
       *[other] { $count } pockets could not be drained and stay red.
    }
drain-auto-moved = 
    { $count ->
        [one] { $count } model changed during the search and got no holes.
       *[other] { $count } models changed during the search and got no holes.
    }

## exchange.rs

exchange-cannot-import = cannot import { $path }
exchange-imported = Imported { $path }
exchange-choose-printer-file = choose the printer this file was cut for first
exchange-choose-printer-resin = choose the printer this resin was set up for first

## export.rs

export-undrilled = The drain holes of { $model } could not be cut, so it was exported without them.
# The reason follows in English.
export-failed = cannot export the models: { $reason }
export-lost = the thread writing the models stopped without finishing
export-stopped = Export stopped: nothing was written.
# The name, without extension, a file of several models is offered under.
export-plate-name = plate
filter-3mf = 3MF model
filter-stl = STL model

## panels/find.rs

find-group-tools = Tools
find-group-actions = Actions
find-group-models = Models
find-move = move
find-open = open
find-nothing = Nothing goes by that name

## panels/inspector/scope.rs

scope-keeping =
    { $count ->
        [one] { $count } model keeps numbers of its own.
       *[other] { $count } models keep numbers of their own.
    }

## panels/inspector/select.rs

select-selection = Selection
select-on-plate = { $count } on the plate
select-how = Click a model to pick it. Cmd-click adds one to the selection and shift-click takes everything between, and every tool then works on what is picked.
select-how-touch = Tap a model to pick it. Turn on Several above the model, and a tap adds a model to the selection or takes it out; every tool then works on what is picked.

## panels/plate_strip.rs

plates-gather = Move the selection here
# Puts every plate of the project on the printer and resin of the plate right-clicked.
plates-share-machine = Use its printer and resin on every plate
plates-remove = Remove with what is on it

## panels/printer_card/history.rs

history-none = It remembers no prints.
history-read-again = Read again
history-at-layer-of = at layer { $layer } of { $total }
history-at-layer = at layer { $layer }
history-finished = Finished { $when }
history-stopped = Stopped { $at }, { $when }
history-failed = Failed { $at }, { $when }

## panels/printer_card/ring.rs

ring-printers = Printers on the network
ring-open = Open this printer

## panels/printer_card/sheet.rs

sheet-recent-prints = Recent prints
sheet-firmware = firmware { $version }

## panels/settings/machines/library.rs

library-all-brands = All brands
library-import = Import a profile
library-custom = Custom printer
library-search = Search every machine
library-machines =
    { $count ->
        [one] { $count } machine
       *[other] { $count } machines
    }

## panels/stage.rs

stage-empty = Nothing on the plate
stage-empty-how = Drop a model into the window
stage-open = Open a model

## plate.rs

plate-select-printer = Select a printer

## preview/job.rs

preview-nothing-visible = nothing visible on the plate to preview
preview-cannot-cut = cannot cut the layers being previewed

## relief.rs

relief-no-pixels = the picture has no pixels

## web/opfs.rs

web-no-storage = this browser has no private file storage

## job/reports.rs, in a browser

web-memory-ran-out = The browser ran out of memory, and the work under way stopped. Save the project and reload the page before going on.
web-thread-failed = An error in Encrust stopped the work under way. Save the project and reload the page before going on.

## profiles.rs

picker-no-machine = No machine yet. Add one in Machine and resin.
picker-no-resin = No resins on this printer yet. Add them in Machine and resin.
picker-your-machines = Your machines
picker-machine-detail = { $maker } · .{ $extension }
picker-add-machine = Add a machine
picker-on-machine = On { $name }
picker-resin-detail = { $kind } · { $layer } µm
picker-add-resin = Add a resin

hint-click = Click
hint-drag = Drag
hint-shift = Shift
hint-esc = Esc
hint-modifier-click = { $key } click
hint-modifier-drag = { $key } drag
hint-clear = clear
hint-remove = remove
hint-paint = paint
hint-paint-shown = paint what shows
hint-erase = erase
hint-measure-two-points = two points
hint-measure-second-point = the second point
hint-measure-two-faces = two flat faces
hint-measure-second-face = the second flat face
hint-measure-freely = measure freely
hint-drain-hole = the model to cut a hole
hint-drain-channel = the model to add a point to the channel
hint-relief-write = a model to write there
hint-pick-without-writing = pick without writing
hint-supports-pick = a part of a support to pick it
hint-supports-carry = carry what is picked
hint-supports-level = carry across the plate
hint-supports-add = add to what is picked
hint-supports-steps = a handle in 1 mm steps
hint-hollow-solid = the model to keep it solid there
hint-hollow-rod = a rod on from the last blocker
hint-area-paint = where supports must go
hint-area-block = where no support may go
hint-repair-faces = the faces to pick
hint-repair-edge = an open edge to pick it
hint-let-go = let go
hint-supports-place = the model to place a support
hint-supports-line = a line of them
hint-cut-part = the part to mark
hint-cut-through-point = the next point of the plane
hint-cut-through-stop = stop picking points
hint-cut-parts-pick = a part to select it
hint-cut-parts-choose = a cut line or a part to select it
hint-cut-parts-paint = paint with a part
hint-cut-parts-give = give a part's faces to the parts next to it
hint-gizmo-steps = a handle in 1 mm and 15° steps
hint-enter = Enter
hint-backspace = Backspace
hint-cut-line-first = the model to start a line
hint-cut-line-next = the next point
hint-cut-line-freely = a point where it lands
hint-cut-line-insert = the line to add a point
hint-cut-line-move = a point to move it
hint-cut-line-remove = a point to remove it
hint-cut-line-close = close the line
hint-cut-line-take-back = remove the last point
hint-cut-spot-add = the seam to add a fixing
hint-cut-spot-move = a fixing to move it
hint-cut-spot-remove = a fixing to remove it
# Where fingers work the window: stands where `hint-click` does, before the same texts.
hint-tap = Tap
# Chips over the model, one or two short words each, as they share a phone's width. These stay on
# until tapped again and change what a tap or a drag does. A message naming one writes it as here.
touch-remove = Remove
touch-erase = Erase
# The handles move in 1 mm and 15° steps.
touch-steps = Steps
# A tap adds to the selection.
touch-several = Several
touch-rod = Rod
touch-line = Line
# A dragged support is carried level, across the plate. Not the levelling of the printer.
touch-level = Level
touch-freely = No snap
# A tap picks a model without writing text on it.
touch-pick = Pick only
# The brush gives a part's faces to the parts next to it.
touch-give = Give
# The brush takes faces off the pick.
touch-let-go = Let go
# A tap takes a whole surface.
touch-surface = Surface
# From here on the chips act once: start again, stop picking points, close the line, remove its last point.
touch-clear = Clear
touch-stop = Stop
touch-close-line = Close
touch-take-back = Take back
# What a chip that stays on says while it is on: a whole sentence on a plate beside it.
touch-remove-blocker = Tap a blocker to remove it.
touch-remove-hole = Tap a hole to remove it.
touch-remove-support = Tap a support to remove it.
touch-remove-point = Tap a point to remove it.
touch-remove-fixing = Tap a fixing to remove it.
touch-erase-said = Drag over what is painted to erase it.
touch-steps-said = Drag a handle to move in 1 mm steps or turn in 15° steps.
touch-steps-supports = Drag a handle to move what is picked in 1 mm steps.
touch-several-models = Tap a model to add it to the selection or take it out.
touch-several-supports = Tap a part of a support to add it to what is picked or take it out.
touch-rod-said = Tap the model to run a rod there from the last blocker.
touch-line-said = Tap the model to place a line of supports from the last one to there.
touch-level-said = Drag what is picked to carry it level, across the plate.
touch-freely-said = Tap to put the point exactly there, without snapping.
touch-pick-said = Tap a model to pick it without writing on it.
touch-give-said = Drag over a part to give its faces to the parts next to it.
touch-let-go-said = Drag over picked faces to let go of them.
touch-whole-surface = Tap a surface to take the whole of it.

## panels/send_file.rs

send-file-not-sliced = { $file } is not a sliced file Encrust can send

## chat_extension.rs

chat-extension-fetching = Downloading the chat client extension…
chat-extension-opened = Opened the chat client extension from { $path }
# After the error, where the user can download it by hand.
chat-extension-failed = The chat client extension was not opened, download it from { $url }: { $error }
chat-extension-write = cannot write { $path }
chat-extension-open = cannot open { $path }
