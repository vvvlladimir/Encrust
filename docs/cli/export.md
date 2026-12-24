# Export

Part of [the command line](../cli.md).

`export` takes what `slice` takes — models, a plate file or a project, `--plate N`, and every
flag that places, orients, hollows, drills and supports — builds the plate as `slice` would,
and writes its models as a model file another program opens instead of cutting them (ADR
0484). `-o` names the file, and its extension the format:

- `.3mf`: each model an object under its name, and its supports and raft an object of their
  own, `<model> supports`, in millimetres.
- `.stl`: binary, every triangle in one list, millimetres.

Each model stands where it stands on the plate, with its drain holes and channels cut out
and a hollow model's cavity inside it. No shrinkage is applied: the file is the model at the
size it was modelled. `--without-supports` leaves the supports and the raft out; `--only ID`
writes only the objects of a project with those ids, as `inspect` lists them. A model whose
drain holes could not be cut is written whole there, with a warning. No printer needs naming,
for a project that names none or one you have not either; the one given only shapes the supports. `--strict` exits 3 and writes nothing when a model
has a defect of its own — a repair left undone, a hollow that failed, a model off the plate or
meeting another; the layer check of `slice` is not run. Its `--json` report then has no
`path`.

```sh
encrust export model.stl --prepare -o model.3mf
encrust export plate.encrust --only 2 --without-supports -o part.stl
```

`--json` lists each model written under its object's name, with its triangles and its
supports':

```json
{
  "schema": 1,
  "path": "model.3mf",
  "models": [
    { "name": "model", "triangles": 1828, "support_triangles": 12048, "holes_left_out": false }
  ]
}
```
