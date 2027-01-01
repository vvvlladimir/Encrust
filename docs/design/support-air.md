# Air beside a support

How a support keeps its profile's clearance from the model beside it, its tip included. Part of
[supports](supports.md); the decision is [ADR 0528](../decisions/0528-a-head-keeps-the-clearance-of-its-profile.md).

## What counts as beside

A tip is built to touch its face, so a body widened by the clearance always meets that face.
`air::has_air` walks a ball down the body, as wide as the body there plus the air, and asks each
face the `Bvh` offers inside it. A face counts unless

- it is turned within 60 degrees of the surface an end meets: a fold or a facet of that surface;
- the contact lies behind its plane: the surface curves away there, as a bead does round its lowest
  point or the side of a slab over a contact near its edge;
- the body lies behind its plane, or the nearest point of it is past the body's lower end.

A wall standing at the face a tip holds is in front of both the contact and the body, so it counts
from the contact down. A trunk right under a head leaves out the head's face, and every body of a
support standing on the part leaves out what it stands on. Balls stand a quarter of their radius
apart, which reads a wall at most 2 % of that radius too far.

## Where the air is found

`column` places a head by the rules of ADR 0339 and 0429, then `aired` asks whether it keeps the
clearance. Where it does not, the nearest spot within 1 mm along the face whose straight head does
is taken: no more than 0.01 mm over the contact, the face going on at that height all the way, no
wall between, the whole tip on the face, and with somewhere to land if the head it replaces had. A head is never turned for air, only off a collision (ADR 0429).

If none keeps the clearance the same is asked for 0.2 mm (`LEAST_AIR_MM`), and if none keeps that
the head stays where it was. A small pillar leans for 0.2 mm alone (ADR 0340). `rescue` tries first
the heads with their clearance that hold what the contact did, by the same rules, and last goes back
to the contact a step was taken from.

## What is reported

`crowded` asks every body of every tree as drawn, frozen ones included, and lists the contacts of
those nearer than their clearance less a 0.05 mm graze. A tip too near names its own contact; a
strut or trunk too near names every contact of its tree. A foot is not asked: it is tested where it
is placed. A support so listed stands and prints.
