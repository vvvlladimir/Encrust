# What a slice holds in memory

A run never holds the stack (ADR 0010, 0068), so its peak does not grow with height. It grows
with what one window of layers crosses and with the layers drawn at once. `core-engine`
(`memory.rs`) tells both before a layer is drawn, so a front end granted only so much memory
draws fewer layers at once, or says that not even one fits (ADR 0516).

## Two peaks

**Baking.** The plate becomes one mesh, and the file's picture is drawn from it. Told from
face counts alone, before anything is allocated (`Plate::fits_to_bake`): 25 MB, 105 bytes for
each face of a distinct mesh, 55 for each face of every copy.

**Writing.** Each window of the stack is cut, then drawn a few layers at a time
(`Run::peak_bytes`), on top of the baked plate:

    max(6 MB + 44 C,  6 MB + 12 K + n · 45 E · blur · steps)

| | |
|---|---|
| `C` | faces crossed by all planes of the fullest window, a mesh in several copies once |
| `K` | the same with every copy, and supports twice: a layer keeps them as material and as supports |
| `E` | pixels the edges pass in the fullest layer |
| `n` | layers drawn at once, `Plate::raster_window` |
| `blur` | 1 + 0.75 for each pixel of blur |
| `steps` | 1.6 where steps between layers are dimmed, which also cuts five planes a layer |

A measurement folds one group of layers while it draws the next, so it needs room for two
layers at the least.

A layer is kept as runs and spans, so its cost follows its edges and not its area.

## Counting the edges

Planes of one height cut a face in lines whose length, summed over its height, is the area it
shows sideways. A face of area vector `a` and height `h` therefore passes on average
`|a.x| / h` mm along Y and `|a.y| / h` mm along X in each layer it stands in: divided by the
pixel pitch, its edge pixels. Each face adds itself at its first layer and takes itself away
after its last, and one pass over the layers sums them: work grows with faces plus layers.

## Measured

`cargo run --release -p core-engine --example slice_memory`, Saturn 4 Ultra 16K, 0.05 mm
layers, MB told / taken by a counting allocator:

| Plate | Baking | Writing, 1 at once | Writing, 7 at once |
|---|---|---|---|
| Ball, 998k faces | 185 / 148 | 12 / 7 | 15 / 10 |
| 200 balls of 8 mm, one mesh | 252 / 191 | 74 / 41 | 149 / 140 |
| 200 balls, copies | 104 / 89 | 42 / 36 | 149 / 142 |
| 20 balls, steps dimmed | 34 / 32 | 18 / 15 | 35 / 33 |
| 20 balls, 4 px of blur | 34 / 32 | 15 / 16 | 58 / 54 |
| 9000 pillars, one mesh | 785 / 796 | 386 / 353 | 801 / 767 |
| 9000 pillars, supports | 785 / 796 | 386 / 351 | 905 / 781 |
| 9000 pillars, copies | 286 / 270 | 208 / 183 | 801 / 739 |

wasm32 pointers are half as wide, so a browser takes a little less.
