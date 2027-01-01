# Edge inset

How far automatic contacts stand from the edges of a face, part of [supports](supports.md).

## The least inset

A head centred on the layer's outline is half off the surface it
holds: its nearest face is the wall above the edge, so the tip leans out and cures onto
that wall. Every sample is therefore taken `edge_inset_mm` in from the outline of the
*layer* — the head's radius and one cell — which leaves the side a ledge is carried along
alone, since material lies on both sides of it. Where a piece is further than twice the
inset from any such room, it is narrower than a head and is sampled on its own cells:
a contact that cannot stand clear is still better than none.

## The offset

`edge_offset_mm` adds to that inset (ADR 0527), and `sample/room.rs` gives it up in quarters:
cells further than one and a half insets from the room at one step, past what a square corner
is, are asked again at the next, down to the inset alone. What is narrow for that inset is read
off the whole piece, so the last cells of a corner with room beside them are not taken for a
place too narrow for a head.

A toe is held at the widest step that stands within half the spacing of its end, else at the
inset, so one that tapers is not held at its root. The three that steady a part give up no more
than an eighth of its width. Under an automatic profile the offset is counted from its widest
tip. A support that strengthening or firming adds takes a seat clear of the edge where one is
free: sixteen rays round it find the underside going on.

Four things pass the offset over: a low point, held at the point itself; an island read on the
fine grid, which draws the nearest contact onto it; an added support with no clear seat; and a
contact with no room for its head, moved along its face.
