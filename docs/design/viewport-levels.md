# Levels of a heavy model

How the viewport (`docs/design/viewport.md`) draws a heavy model lighter while the card cannot
afford it whole.

A plate of sixteen copies of a million-face model is eighteen million faces a frame, which
one card draws in 6 ms and another in 30. So every mesh over `MIN_FACES` has a chain of
lighter levels, and each frame draws every model at the finest level the card can afford;
ADR 0259 holds why.

**The chain.** Each level is simplified from the one before to about half its faces, by
edge collapse, or where that stalls on a surface it may not tear, by merging corners on a
grid; it stops at `FEWEST_FACES`. A level's error, mm, is the sum of the simplifier's own
along the chain, or what the middles of a sample of its faces stand off the mesh, whichever
is more: the simplifier measures corners, and on a curved surface a face sinks in between
them by five times what it reports. A million faces take a second on a worker, the first
level half of it; the chain is keyed by the mesh's `Arc`, so copies share one.

**What the card can afford.** Where the device has timestamp queries the scene pass is
timed on the card itself and read back a few frames late. A least-squares line through the
passes, the older weighing less, tells the frame's own cost — its pixels, the plate — from
the cost of a face, and the budget is the faces left in 12 ms while the camera moves and
30 ms at rest. A pass dearer than the line foresees is believed at once and a cheaper one
over a second, so the budget falls at the first heavy frame and climbs back. Without such
a clock — a WebGL canvas — runs of slow frame intervals cut the moving budget instead,
nothing raises it, and a resting frame draws everything whole.

A model out of the view costs the frame no faces, so the budget goes to those in it, and
any level of it shows nothing: it is drawn light, and only by the light's passes.

**A level going up.** The first frame to draw a level the card does not hold sets a worker
cutting it and draws the model's own mesh, which the card holds, in its place until the
pieces are back; the frame never waits for a level.

**Which level.** A level's error times the pixels a millimetre spans at the model's
nearest to the eye is what it shows on screen. `allot` starts every model whole and, while
the frame is over its budget, takes the step that shows least next. While the camera
moves no step past 4 px may be taken (ADR 0391), so a model in motion still reads as
itself and a frame past that is slower instead; at rest only those under half a pixel,
which cannot be seen, so a card with room to spare draws everything whole and one without
gives up only what is not seen. A picked model keeps a fifth of its faces at least. The
budget is learnt afresh when the render view is turned on or off, which costs more a face
and a frame, and while the camera moves that view draws a clear resin opaque. Once the camera stops, every model comes back a level a frame towards what
the rest allows, never coarser than it is, so detail sharpens over a few frames instead
of all at once.

A level may not be a cap's count or a cavity's faces: while a cut is capped every model is
drawn whole, and at rest a hollowed model is too, since the trapped resin it shows is drawn
from its own mesh's face ranges. A hole's inside is drawn against the level drawn, so it
still meets the surface around it. The shadow is not baked while levels still change.

A model moved — dragged by the gizmo or the pointer, or typed into the inspector — counts
as motion for the same 0.3 s as the camera: every model is drawn at the moving levels, the
one in hand keeping its fifth. Unlike a turn of the camera, its shadow and the key light's
map are baked again each frame, from the light levels, or they would stay where it was. A
model added or taken away, or another plate shown, moves nothing. The budget learns only
from the camera's motion, whose frames bake no shadow.
