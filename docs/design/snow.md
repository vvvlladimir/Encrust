# Snow and lights on the start page

The only things in the window that move for decoration. They are kept to the start page, where
nobody is working yet: over a plate a white speck reads as a defect, and a stage at rest would
have to be drawn again every frame. The simulation and its drawing are `encrust-ui`'s
`ui/snow/` and `ui/garland.rs`; the season is `encrust-app`'s `season.rs`.

## When

Snow falls from 1 December to 31 January by the computer's clock, in an IANA time zone whose
December is snowy; the lights hang from 20 December to 8 January everywhere. The zones are
listed: neither the language nor the clock's offset tells a hemisphere, and a zone that is not
listed has no snow. The season is read once, as the window opens. The snowflake in the page's
corner turns both off and on and is remembered; *Reduce motion* takes the snow away, and the
snowflake with it where no lights hang, and leaves the lights shining evenly.

## Lying

Each ledge — the drop zone, a tile — holds a height for every 3 points of its width. Neighbours
steeper than snow's angle of repose, 38°, give a quarter of the excess a step; at the ends the
excess falls off in clumps, which land on the ledge below or leave the page. A flake adds less
the deeper the drift, nothing at 14 points, so falling snow alone never covers the row above.
Some flakes pass in front of up to three ledges before they lie down, or only the drop zone
would have snow.

Snow never melts. A ledge the page stops showing, such as the other shelf's tiles, keeps its
snow for when it is back; a new width stretches the heights and keeps their area. The page is
left for good, and its snow with it.

## Balls

A press on a drift drawn 4 points on starts a ball; a click still reaches the tile. A ball's
area is the snow taken for it, so all snow is conserved until it falls off the page. Rolling,
held or loose, takes a share `24 / (24 + r)` of what it passes over: a ball has no greatest
size, only slower growth.

Ledges stop what comes down on them and let through what rises or passes beside. The crossing
is found along the step's path, so no speed falls through. A held ball rests on a ledge until
the pointer is 40 points under its top.

A landing faster than 900 points a second, about a 220 point drop, turns a ball into clumps of
the same area; each point of snow under it takes 20 more. So do a side of the page and another
ball, the smaller of the two breaking. A ball that comes down nearly over another stays on it.

## Lights

The wire hangs from the top bar in spans of about 168 points, each a parabola 13 to 19 deep: so
shallow a catenary differs from one by less than a pixel. The lowest bulb stays above the page's
title. A light fades to 30 % and back in 4.4 s, its neighbours out of step, far under the three
flashes a second that can harm. A bulb is a damped pendulum the pointer sets swinging as it
passes; it takes no clicks.

## Cost

Steps are 1/120 s; a step costs the columns shown, the flakes and the balls that overlap along
x. Flakes alone ask for 30 frames a second, anything else moving for every frame. With the
window in the background, or 90 s after the pointer last moved, no new flakes come and the
lights hold; once the last flake is down the window asks for no frames.
