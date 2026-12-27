# The Encrust `.encrust` project

Our own format: a plate as it was left, down to the geometry, so that it opens as the
plate that was saved rather than as one built again from its settings (ADR 0191). Written
and read in `crates/core-engine/src/project.rs`, which has no front end in it, so a
window, a terminal and a browser all open the same file (ADR 0174). What the window
converts to and from it is `crates/encrust-app/src/project/state.rs`.

## Shape of a file

A zip. Deflate, no encryption, no comment.

```
project.json            the manifest, UTF-8
preview.png             the plate as a grey and alpha picture, 480 x 320, stored
models/0/source.mesh    the first object as it was imported and repaired
models/0/shell.mesh     the shell hollowing built from it, if it was hollowed
models/0/drilled.mesh   what prints, its holes and channels taken out, if the window had it
models/1/source.mesh    the second object
...
```

`models/<n>/` matches `objects[n]` of the manifest, by position. A `shell.mesh` is written
when and only when that object's `hollow.built` is there, and a file whose manifest names
a mesh the archive does not have is refused. A `drilled.mesh` is a cache: written beside
`hollow.drilled`, and a missing or damaged one, or one whose `made_of` is not the model's,
is cut again on opening rather than refused (ADR 0506). `preview.png` is the start page's picture of
the plate, there for whatever lists the file before opening it (ADR 0261): grey the shade,
alpha the coverage, tinted when shown (ADR 0385). A file without one reads, and a plate with
nothing on it has none.

## How a system knows it

| | Name | Declared in |
|---|---|---|
| MIME type | `application/x-encrust`, a subclass of `application/zip` | `assets/linux/encrust.xml`, `crates/encrust-app/Cargo.toml` |
| macOS UTI | `app.encrust.project`, conforming to `public.data` and `public.content` | `assets/macos/Info.plist` |
| Windows ProgID | `Encrust.Project` | `crates/encrust-app/Cargo.toml` |
| Store file type | `encrust` | `assets/msix/AppxManifest.xml` |

Each installer registers the window as the file's owner (ADR 0445). A file manager shows the
file by its `preview.png` ([file previews](../design/file-previews.md)).

## `project.json`

The header is read on its own before anything else (ADR 0496):

| Key | What it says |
|---|---|
| `version` | the format written; this build writes 10 |
| `min_reader` | the oldest format whose reader opens the file; this build writes 9 |
| `written_by` | the Encrust release that wrote it, such as `0.11.0` |

A reader whose format is older than `min_reader` refuses the file and names `written_by`.
Any other reader opens it, reading past the keys it does not know, and never writes over
it: it saves the plate under another name. A file without `min_reader` is of format 7 or
older, and reads as its `version`.

Format 8 and below named one `printer` and `resin` for the project, and each plate only by
name: every plate opens on that machine (ADR 0498). Format 7's `array.gap_mm` is read past. Format 6 is read too, its layer
height, adaptive layers, bands, planes a layer and edge smoothing ignored: a project keeps
no print settings (ADR 0380). Format 5 is read as well: its lattice had one `size_mm` for
cells and walls, read as the `cell_mm`, and the fields it lacks take their defaults.
Format 4 is read as well: it carried its printer and resin whole, and only their ids are
kept. Format 3 and below are refused: they hold no built geometry or diagnostics.

### When `min_reader` rises

A change to the manifest that an older reader would misread raises `MIN_READER` to the
new `VERSION`: a field removed, renamed or given another meaning or unit, or a new value of
an enum. A new field with a default does not: an older reader reads past it.

### When `version` rises

The first change to the manifest after a release raises `VERSION`; the changes after it, up
to the next release, go into the same number, which no release has written yet.

`crates/core-engine/tests/manifest_shape.rs` holds the manifest's fields, types and enum
values to the format they were written down under, and beside it the last release before that
format. The crates keep the last release's version until the next one, so while the two are
the same the format has not shipped. The test fails when a shape that shipped changes without
`VERSION`, and when `VERSION` is raised past a format that has not shipped, or by more than
one. It names which, and run once with `ENCRUST_BLESS_MANIFEST=1` writes an allowed new
shape down. A new meaning or unit under an old name is not seen by it.

### Which release writes which format

| Release | `version` |
|---|---|
| 0.2 | 4 |
| 0.3, 0.4 | 5 |
| 0.5 | 6 |
| 0.6 to 0.10 | 7 |
| 0.11 | 9 |
| after 0.11 | 10 |

The format is not the release number: most releases leave it as it was, and a file of a newer
format is never written over, so a number that rose with every release would keep an older
release from saving to files it reads whole.

| Key | Type |
|---|---|
| `slicing` | island removal and its hanging passes, `OutputFormat`; the active plate's, taken up only with its printer. The print settings are the printer's and resin's (ADR 0380) |
| `supports` | the group table, the active group, `ProjectSettings` for a fill, the brush |
| `hollow` | what the Hollow tool is set to, not what it built; an older file's `blocker_mm` and `fit_blocker` are read past (ADR 0397) |
| `hollow.infill` | the lattice's `pattern`, `cell_mm` and `density`, from which its walls and crossing holes follow; an older file's `wall_mm` reads as the density it made (ADR 0320); `null` for an empty cavity |
| `hollow.open_floor` | whether a shell opens through the floor it stands on (ADR 0313); absent in older files and read as closed |
| `drain`, `cut`, `array` | what the next hole, the cut plane and the copy grid are set to; of `drain`, only `plug_gap_mm` and `plugs` are taken up on opening, the hole being the window's (ADR 0397) |
| `drain.shape`, `drain.turn_deg`, `drain.plug_gap_mm` | the next hole's outline, its turn from the plate's level in degrees, and a plug's gap a side (ADR 0313); absent in older files and read as round, unturned and 0.15 mm |
| `drain.plugs` | whether a hole the Drain tool drills gets a plug (ADR 0504); absent in older files and read as on |
| `cut.parts` | what Split into its parts goes by: the smallest part (ADR 0307); absent in older files and read as the defaults, and the narrow-join fields of files written before it are ignored |
| `cut.tilt_deg` | the cut plane's turn off square to `cut.axis`, degrees, about each of the two other axes in turn, round the point where it crosses its axis's line (ADR 0493); absent in older files and read as square |
| `cut.joints` | how a cut's halves are joined and what each kind is set to (ADR 0306); absent in older files and read as a plain cut |
| `plates[]` | `{ name, printer, resin, send_to }` per build plate, in the plate bar's order: its name, the catalogue ids of the machine it prints on, either absent for none, never the profile itself (ADR 0261, 0498); and the address of the printer its profile lists that it is sent to, absent for the one last chosen (ADR 0499) |
| `active_plate` | the plate the project was left on |
| `objects[]` | name, plate, `Transform`, visibility, the import summary, and what each tool placed |
| `objects[].id` | the object's id, unique on the plate and kept across saves, which an edit names it by (ADR 0456); absent in older files, and a repeated one, read as the next free id |
| `next_id` | the id the next object made takes, so one deleted is never given again; absent in older files, and in those the window writes, and read as one past the highest id present |
| `objects[].supports.grown` | every tree the automatic run grew, in the model's own space |
| `objects[].supports.grown[].landing.pad_offset` | how far a tree's pad stands off its trunk on the plate, on `frozen` trees too (ADR 0239); absent in older files and read as none |
| `objects[].supports.grown[].landing.pad_cut` | how far a tree's pad reaches in each of 16 sectors where the model cut it back, `reach_mm`, mm (ADR 0327); absent in older files and read as a whole pad |
| `objects[].supports.grown[].landing.on_support` | the tree ends on the trunk of a thicker tree of another group, on `frozen` trees too (ADR 0248); absent in older files and read as false |
| `objects[].supports.grown[].landing.in_plate` | the tree's head runs into the plate with no foot, under a part lower than a pad and the shortest pillar (ADR 0427); absent in older files and read as false |
| `objects[].supports.made_on` | the resin the supports were made on, `{ resin, supports }`: its catalogue id and a key of the supports it was taken for, refreshed on every save (ADR 0500); absent for a model without supports; absent in an older file, the resin of its plate as opened |
| `objects[].supports.raft_lift_mm` | how much of the height in `transform` is the raft's lift (ADR 0238); absent in older files and read as 0 |
| `supports.raft` | the raft every model without its own stands on (ADR 0253); absent in older files, where it is read from the first group's profile |
| `supports.groups[].link` | the saved support profile a group is built to, `{ id, base }`: its catalogue id and that profile as the group last took it up, the fields the group differs in being the plate's edits (ADR 0468); absent in older files, and linked on opening by the profile's numbers, else its name |
| `supports.groups[].profile.tip.neck_diameter_mm` | how wide a sphere tip's cone leaves its ball, mm, in every profile the file holds (ADR 0525); `null`, or absent in format 9 and below, for half the contact |
| `supports.groups[].profile.edge_offset_mm` | how far past the whole tip lying on a face automatic tips are kept from its edges, mm, in every support and automatic profile the file holds (ADR 0527); absent in format 9 and below and read as 0 |
| `supports.sizing` | the automatic profile supports are sized by, numbers as edited, and whether a run uses it (ADR 0334); absent when none was chosen, and in older files |
| `supports.inline_spacing_mm` | how far apart a line of supports drawn with shift stands, mm (ADR 0330); absent in older files and read as the default |
| `supports.fill_profiles` | the saved support profiles a fill builds its `rim` and its `inside` to, by id (ADR 0331); absent, or either one, builds to the group in hand |
| `objects[].own_hollow`, `objects[].own_drain` | the Hollow numbers and plugs' gap this model keeps instead of the plate's (ADR 0227); `own_drain` is `{ plug_gap_mm }`, an older file's hole sizes in it read past (ADR 0397); absent when it keeps none |
| `objects[].own_raft` | the raft this model stands on instead (ADR 0253); absent when it keeps none, and in older files |
| `objects[].own_supports` | the profile this model is built to in place of a group's, by group number (ADR 0246); absent when it keeps none, and in older files |
| `objects[].supports.frozen` | every tree a hand took hold of, in the same space |
| `objects[].hollow.drains[]`, `objects[].hollow.channels[]` | `shape` and `turn_deg`, the outline and its turn in the model's own space (ADR 0313); absent in older files and read as round |
| `objects[].roles` | what edits made this object of the model it is named after, in order: `"lower"`, `"upper"`, `{ "dowel": n }`, `{ "part": n }` or `{ "plug": n }` (ADR 0483); absent for a model no edit made, and in older files, whose pieces carry their role in `name` |
| `objects[].plug_of` | the place in `objects[]` of the model this one is a plug for (ADR 0313); absent on any other model, and in older files |
| `objects[].plugs_laid` | `{ holes, wall_mm, gap_mm, unplugged }`, what this model's plugs were last cut for in its own space, so the next cut keeps those that still hold (ADR 0490); absent when unknown, and in older files, which cut every plug again; `unplugged`, the holes drilled with plugs off (ADR 0504), absent when none |
| `objects[].relief_painted` | the faces the Relief brush painted, the only ones a texture is pressed into, as `supports.painted` writes a set of faces (ADR 0318); absent while none are painted, and in older files |
| `objects[].hollow.built` | the shell standing on the model, or `null` for a solid one |
| `objects[].lift_mm` | how high over its raft the model was asked to stand, mm, which an orient onto supports lifts it by in place of the profile's (ADR 0507); absent when none was asked, and in older files |
| `objects[].hollow.drilled` | `{ made_of, cavity }` for its `drilled.mesh`: the SHA-256, as hex, of the mesh it was cut out of and of its cuts, and which of its faces bound the cavity (ADR 0506); absent where none was kept and in older files; the command line keeps the one it read and makes none |
| `objects[].hollow.built.wall.open_toward` | the way to the plate its floor was opened toward (ADR 0313); absent for a closed shell, and in older files |

`built` is what the run measured, not what it was asked for: `wall` is the thickness, mode,
precision and infill asked for, and beside it stand `cavity_faces` — which faces of
`shell.mesh` bound the resin — `cavity_mm3`, the lattice `voxel_mm` the cavity came out on,
whether that lattice was `coarsened` to fit a memory budget, and the `scale` the wall was
measured under. A hole is deepened through that wall on opening, so the same wall has to
come back.

The Relief tool has no entry here: what it is set to is remembered between runs instead,
in `preferences.json` (ADR 0192).

The printers and resins travel by id alone, so a file never changes the profiles of whoever
opens it. Where the catalogue has the active plate's ids the window takes them, and the
plate's slicing with the printer; where it does not, the window keeps its own printer, resin
and slicing and says so. Another plate's machine is taken when that plate comes to the
front. The command line asks for `--printer` or `--resin` instead, and a browser's
`web-engine` is handed both as TOML (ADR 0261).

## A mesh blob

```
"ENCP"            4 bytes
vertex count      u32 le
face count        u32 le
packed length     u32 le, of the vertices
vertices          meshoptimizer's vertex codec, 12-byte vertices of f32 le x3
indices           meshoptimizer's index-sequence codec, u32
```

A reader refuses a packed blob whose counts outrun its bytes rather than unpack for a count
alone: more indices than packed index bytes, or more vertices than three a face and 128 a
packed vertex byte. A mesh whose vertices or indices unpack past 512 MB is written raw, as
every file before ADR 0505 holds it, and both are read:

```
"ENCM"          4 bytes
vertex count    u32 le
face count      u32 le
vertices        f32 le x3, per vertex
faces           u32 le x3, per face
```

Not STL, and not re-welded on load. A painted patch is a set of **face indices**
(`core_supports::Region`, ADR 0092), so a format that renumbered or dropped a face would
move every patch on the model. The index buffer is written as it stands: the sequence codec
keeps each face's corners in order, which the triangle codec does not.

## What is not in the file

Only what is a cheap pure function of what is: the bounding hierarchies, the meshes of the
support columns, the bodies the drains and channels cut, the painted patches as geometry,
the slice stack, the layer preview, the undo history. `core_engine::project::hollow_of`
and `supports_of` work them out, and are the only two places that do, so every front end
opens a file the same way.
