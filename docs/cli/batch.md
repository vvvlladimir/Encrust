# Batch

Part of [the command line](../cli.md).

A folder of parts, hidden files left out: every flag of `slice` applies to each model, one file and one
`<name>.json` report each, named by `--name`, plus `batch.json` over the lot. `--jobs` cuts
several at once. A model that fails does not stop the others; it is exit code 4 at the end:

```sh
encrust batch models/ \
  --printer elegoo-mars-4-ultra --resin my-grey --center --orient --supports light -o out/
```

`--name` names each file by a template, as the window's File name setting does: `{model}`,
`{ext}` (the model's own extension), `{printer}`, `{resin}`, `{layer}` in µm, `{plate}`,
`{date}` and `{time}` (local, `09-05`); the printer's extension follows, and what a file
system refuses becomes `_`. A template giving two models one file is refused:

```sh
encrust batch models/ --printer elegoo-mars-4-ultra --resin my-grey \
  --name "{model}_{resin}_{layer}um_{date}" -o out/
```
