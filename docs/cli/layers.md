# Exposure bands, adaptive layers, layer steps and islands

Part of [the command line](../cli.md).

Exposure of its own over a band of print height, repeatable. The bottom block keeps the
resin's ramp whatever a band says:

```sh
encrust slice model.stl \
  --printer elegoo-mars-4-ultra --resin my-grey --exposure-at 4:6:9.5 -o model.goo
```

Thick layers on a vertical wall, thin on a shallow slope, against a cusp target. Needs a
printer profile whose `[firmware]` claims `variable_layer_height`, which no profile of the
catalogue claims — the plate has to step to each layer's own Z, and that is a property of a
machine's firmware rather than of its container. Run it against a profile of your own, and
the refusal comes before the stack is cut rather than when the file is written.
`--min-layer-height` defaults to half the layer height, because every thickness is a whole
number of it: a floor the layer height is not a multiple of lowers the thickest layer the
run can reach, and the run says so.

```sh
encrust slice model.stl \
  --profile my-printer.toml --adaptive --cusp 0.03 --min-layer-height 0.025 -o model.goo
```

The step between layers dimmed on a surface facing the plate: each layer is cut at five
planes, and an overhang's edge pixel takes the dose that cures the share of the layer it
fills, by the resin's `penetration_depth_mm` or 0.10 mm. Tops keep their steps. It needs a
printer that takes grey, and works with `--no-anti-alias` too, the step then the only grey
(ADR 0494):

```sh
encrust slice model.stl \
  --printer elegoo-saturn-4-ultra --resin my-grey --smooth-layer-steps -o model.goo
```

Every island taken out of the file, and nothing that stood on one: what stood on it is
named as floating (ADR 0228). `--hanging-passes N` takes N layers more of what is left
hanging, one layer a pass, as the Check tool does:

```sh
encrust slice model.stl \
  --printer elegoo-mars-4-ultra --resin my-grey --remove-islands --hanging-passes 2 -o model.goo
```
