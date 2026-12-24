# Arranging

How models are packed over the plate and placed on free room: footprints, the pile score,
and the nearest free place. Why: ADR 0088, 0256, 0418, 0488.

Footprints are bitmaps, not polygons: one bit a cell of `cell_mm` (1 mm), packed into
64-bit words a row, so testing a part against the plate is an `and` of a few words a row.
A triangle marks the cells its centre-test covers and the cells its edges cross, so a
sliver thinner than a cell is still covered.

A clearance is a dilation of the part before it is painted onto the plate, which is why
`Mask::grown` returns a mask bigger on every side rather than one of the same size.

A footprint keeps the model and its supports on two masks, and the plate two layers: a model
is tested against everything laid, supports only against models, so supports may overlap
supports.

Packing goes by decreasing area. Each part is tried as it stands and turned a quarter about
the vertical, unless turning leaves its cells as they were; in each row it takes the leftmost free cell, and of those the one leaving the
smallest pile, then the lowest row and column. Rows above the pile are tried only while nothing
lower fits. A second packing takes the first free cell row by row, as it stands; the one that
fits more, then leaves the smaller pile, is kept, and only it is tried again flush with the
edge. A plate whose models all stand clear on it is kept as it stands rather than traded for a
packing that leaves some out. The pile is moved to the middle of the plate once at the end:
packing from the middle splits the free space in two and loses a plate of three models to one.
Why bitmaps rather than no-fit polygons: `docs/decisions/0088`; the score and the turn: 0488.

`place` stands a few models among others that stay: one clear where it stands stays, any other
goes to the free cell nearest where it stands brought inside the area, searched ring by ring
outwards from there, inside the margin first and then flush. Copies of one shape from one
start share what was found taken: laying a model only takes room, so the next copy starts at the
ring the last one ended on. Import, copies, Array, a printer change, plugs and Move to free space go through it.

What the window, the command line and the agents do with it is one logic in `core_document`'s
`room.rs` and `room/placing.rs`: what is astray or meets another, clearing the way, bringing a
plate back after a printer change, a copy beside its model and a grid of copies. Each is a
function over a `PlacingPlate`, which the document and the window's scene implement only as
storage: what stands where, a copy, a mirror, a move. The edits `Arrange`, `MakeRoom`,
`ClearTheWay`, `OntoThePlate`, `Copy` and `Array` reach the same functions (ADR 0489).

What finds no room, by packing or by `place`, is set aside: `place` again, on a strip past the
plate's right edge as deep as the plate and wide enough for all of it, clear of what already
stands there. Nothing is left on another model.
