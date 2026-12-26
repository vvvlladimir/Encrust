# Render

Part of [the command line](../cli.md).

`render` takes what `slice` takes — models, a plate file or a project, `--plate N`, and
every flag that places, orients, hollows, drills and supports — builds the plate as `slice`
would, and draws it as PNG pictures instead of cutting it, with the drain holes taken out
(`docs/design/thumbnail.md`). `--view` names the sides, comma separated: `iso` (the sliced
file's thumbnail), `front`, `back`, `left`, `right`, `top` and `bottom`, which looks up from
under the plate with X to the right and the front edge at the top; `iso,bottom` without it.
`-o` is a `.png` name for one view or a directory for several, each written as
`<view>.png` (`render` without it). `--size PX` (512, 16 to 4096) is each picture's width
and height. `--mark X,Y,Z` marks a point in plate mm on every picture, and may repeat: a
disc where the point is seen, a hollow ring where the model stands in front of it. The
picture frames the models alone, so a far mark does not shrink them; one off the picture is
drawn at its edge nearest the point. Neither
a printer nor a resin has to be named, for models or in a project (`export` alike); `--strict` exits 3 and draws nothing when
the plate has a defect. A setting of the exposure, the motion, the layers or the masks has no
effect on a picture, nor on an `export`, and one typed is warned of.

```sh
encrust render model.stl --printer elegoo-mars-4-ultra --resin my-grey \
  --hollow 2 --drain-at 15,20,2 --supports auto --view iso,front,bottom -o shots
encrust render plate.encrust --view top -o top.png --mark 60,40,0 --size 1024
```

`--json` lists each picture written, in the order asked, with where each mark landed in it
(pixels from the top left), whether the model hid it and whether it was `pinned` to the edge:

```json
{
  "schema": 1,
  "pictures": [
    {
      "view": "bottom",
      "path": "shots/bottom.png",
      "width_px": 512,
      "height_px": 512,
      "markers": [
        { "at_mm": [15.0, 20.0, 2.0], "x_px": 143.4, "y_px": 256.0, "hidden": false,
          "pinned": false }
      ]
    }
  ]
}
```
