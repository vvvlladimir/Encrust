# The PWSZ archive

What the newer Anycubic machines read: a plain zip of JSON settings, two binary entries and
one entry per layer. It is not the table container of `docs/formats/anycubic.md`, but its
layers are that container's PW0 runs, so it is written by the same crate (ADR 0361).

| Extension | Machine |
|---|---|
| `.pwsz` | Photon Mono M7 Pro |
| `.pm7` | Photon Mono M7 |
| `.pm7m` | Photon Mono M7 Max |
| `.pm4u` | Photon Mono 4 Ultra |
| `.pp1m` | Photon P1 Max |

The Photon P1 reads it too, as `.pp1`, but it has two panels side by side, and a profile
states one; it waits for a profile that can say two.

## Where the knowledge comes from

None of these machines is in the room. Two known files, for the M7 Pro and the
Mono 4 Ultra, have been read and our archive checked against them entry by entry.

| Source | What it settles |
|---|---|
| The two known files | Which entries an archive holds and in what order, the keys in each, that a layer is `layer_N.pw0Img` in the PW0 codec, the scene head (388 bytes), every field of `calc_layer_volumes.data`, and every constant below: the previews' sizes and colours, the firmware's motion and exposure constants, the resin's depth curve |
| An open-source reader and writer of the archive | The field order of a `scene.slice` row, which known files fill only in part |

Known files and the open-source writer store the layers in PW0, though the settings call the
codec `pwszImg`: that name is a vector codec of contour segments, which neither uses.

## Entries

Every entry is deflated, as in known files: a PW0 layer still shrinks to a fiftieth. Known
files hold the layers last; we write what the job alone decides first, the layers as they
come, then `print_info.json`, `scene.slice` and `calc_layer_volumes.data`, which sum them up,
and a reader finds an entry by name.

| Entry | What it holds |
|---|---|
| `preview_images/preview_0.png` | 224 × 168, 168 × 126 in `.pm7`, an RGBA PNG; behind the model `#0A0A0B`, opaque |
| `preview_images/preview_1.png` | 336 × 252, 168 × 126 in `.pm7`, the same |
| `software_info.conf` | `mark`, `os` and `version`: which program wrote it; `opengl` is `3.3-CoreProfile`, as known files state |
| `layer_images/layer_N.pw0Img` | layer `N`, from 0, in the PW0 codec, nothing in front |
| `layers_controller.conf` | `count`, then per layer `exposure_time` s, `layer_index`, `layer_minheight` mm (its floor), `layer_thickness` mm, `zup_height` mm, `zup_speed` mm/s |
| `print_info.json` | `cost`, `currency` (always `$`, as known files carry it), `print_time` s, `volume` ml |
| `anycubic_photon_resins.pwsp` | the machine and its resin, below |
| `scene.slice` | the model's extent and each layer's, below |
| `calc_layer_volumes.data` | the area each layer cures, below |

## `anycubic_photon_resins.pwsp`

Two objects: `machine_type` and `machine_extern`, both at version `"3"` and `"2"`.

`machine_type` states the panel from the profile — `res_x`, `res_y`, `xy_pixel` and
`xy_pixel_y` in micrometres, `print_xsize`, `print_ysize`, `print_zsize` in millimetres, one
`child_screen` covering it — and `name`, the profile's machine name. `key_suffix` is the
M7 Pro's, `key_image_format` is `pwszImg`, `max_file_version` 518. Known files carry the M7
Pro's machine settings for every machine but the P1 family, and so do we: its suffix stays `pwsz`
under `.pm7`, `.pm7m` and `.pm4u` alike. The M7 Max alone moves by its own numbers:
`raster_segments_capacity` 0 for 100000, the plate's `MACHINE_MAX_ACCELERATION` 20 for 160 and
the resin's `max_acceleration` 20 for 2. The P1 Max's own settings have `pp1m`, adds
`rotate_z` 180 and `print_platform_zheights` `[0, 35]`, and gives the resin a second bottom
exposure and the rests around a lift. Its `cloudprev_back_color` is a light grey, and its resin is
named by four parts, `User@normal@NFEP@Standard Resin_Normal`, each stated apart too as
`brand_name`, `resin_name`, `film_name` and `setting_name`, with the type `standard resin normal`.
We write all of these for it alone.

`machine_extern` names the machine again as `alias`, and as `picture` a file of the firmware's:
`Anycubic_Photon_Mono_M7Pro.png` for every machine but the P1 Max, whose is
`Anycubic_Photon_P1_Max.png`. It carries the firmware's motion and
exposure constants unchanged from the known files, and one user resin, which is also the
active one: named `user_resin` whatever the resin is called, but for the P1 Max, code
`"10"` (standard resin), and the job's exposure, bottom layers, light-off (the bottom's
apart), lift, retract and transition layers in `slicepara` and `slice_extpara`. Speeds are
millimetres a second. `multi_state_used` is 1 where a lift has a second stage and 0 where none
does, as known files have it: an M7 Pro is reported to stop on its last layer with it set over
a second stage of no height. With it, stage 0 is the first lift with the second retract and
stage 1 the second lift with the first retract, as the `EXTRA` block of `anycubic.md`. The flag
covers the bottom layers and the rest at once, so where only one of them has a second stage the
other's lift is written as two halves at its own speeds. Without it, stage 1 climbs nothing at
stage 0's speeds, since a firmware estimating time divides by them, and a second retract alone
sets the speed of the whole way down. `zup_height` and `zup_speed` are stage 0's, here and in
`layers_controller.conf`; a reader adds stage 1's height under the flag.
`use_indivi_layerpara` asks the firmware to print by the rows of `layers_controller.conf`
instead of these settings. Known files leave it 0 under a transition ramp, which
`transition_layercount` states, and a Mono 4 Ultra is reported to stop on the last layer of
a long print with it set. We set it only for an exposure band or a varying layer height,
which nothing else here can state. `exposure_time` is the resin's at the sliced layer height.
`zdown_speed` is stage 0's speed down. `gray_level` states the edge blur again, as known
files do. `anti_count` and `blur_level` are the panel's anti-alias level and edge
blur, 2 with none, as in the table container's header. Known files also list the machine's
three factory resins, which we leave out.
`intelli_mode` is 1, the known value for a user resin; what the firmware does with it is
not known.

## `scene.slice`

All little-endian.

| Offset | Field | What we write |
|---|---|---|
| 0x000 | mark, 16 bytes | `ANYCUBIC-PWSZ`, nul-padded |
| 0x010 | software, 64 bytes | `Encrust` and its version |
| 0x050 | binary type, version, slice type, model unit, `u32` | 3, 1 (3 for the P1 Max), 0, 0 |
| 0x060 | point ratio, `f32` | 1 |
| 0x064 | layer count, `u32` | |
| 0x068 | the model's near and far corner, six `f32` | zero, as known files carry them |
| 0x080 | model stats, `u32` | 0 |
| 0x084 | 256 reserved bytes | zero |
| 0x184 | `<---`, then the row count `u32` | |
| 0x18C | one 64-byte row per layer | below |
| | `--->` | |

A row: the layer's top in mm, its cured area in mm², its lit box (four zero `f32`), the
number of separate pieces it cures as a `u32`, the area of the largest in mm², and 32 zero
bytes. As known files carry it, the box is zero and a layer is one piece as large as itself.

## `calc_layer_volumes.data`

A 16-byte head — `0x20251024`, 0.2 as `f32`, a `u32` 1, the layer count — then 48 bytes a
layer: its number counted from 1, its top in mm, the sliced layer height in mm, 32 zero
bytes, and the area it cures in mm², `f32`, the quantity `.cxline` states per layer.

## What we do not write

- **The `pwszImg` vector codec**: no writer known to us uses it.
- **The Photon P1's two panels.**
- **`lcd_function.json`**, which the open-source writer adds and known files do not.

## Reading

`PwszReader` takes the panel and machine from `machine_type`, the active resin's single-stage
settings from `slicepara`, each layer's top and exposure from `layers_controller.conf`, the
time and volume from `print_info.json`, and each layer from its `layer_N.pw0Img`. A renamed
archive is told from the other zips by its `anycubic_photon_resins.pwsp`.
