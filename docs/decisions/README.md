# Architecture decision records

One decision per file: what forced it, what was decided, what it costs. It exists so the
reasoning does not have to be reconstructed from the code, and so a decision is revisited
deliberately rather than drifted away from.

## Rules

- `NNNN-<slug>.md`, numbered from `0001`, never reused. A number may be missing: a record
  whose decision was replaced outright is removed once its successor carries the argument.
  `0000-template.md` is the template, not a decision.
- Write one when a change adds, removes or re-scopes a crate; picks a dependency that
  would hurt to swap; fixes a data format, convention or unit; chooses an algorithm
  family; or changes a public trait other crates implement. Not for a bug fix, a
  behaviour-preserving refactor, or a choice with an obvious default.
- **A decision that does not leave its crate does not come here.** If it changes no public
  API, no data format and no dependency, it is rustdoc on the item or a page in
  `docs/design/`. Several decisions taken together in one step are one record, not one
  each.
- Short: argument only, a few lines per heading, well under a page.
- **The ADR ships in the same commit as its code.** While it is still in the working diff
  it is editable — rewrite, renumber or delete it. Once committed, only its Status changes
  and a new ADR supersedes it — unless the new decision continues it: one taken in the same
  piece of work, or a correction of it before anything else builds on it, is folded into
  that ADR rather than written beside it. A record superseded whole moves, unchanged, to
  `archive/` and to *Replaced outright* below (ADR 0466); its number is kept.
- Status is `Proposed`, `Accepted`, `Superseded by NNNN` or `Deprecated`. The index
  gives it in short — the word and the numbers that amend it; what each changed is the
  record's own Status line.
- At most 100 lines a record, 300 a page in `docs/`: `cargo xtask hygiene` holds both.
- *Alternatives considered* carries the honest cost of the option that won, not only of
  the ones that lost.

## Index

Grouped by what the decision governs; the number is still the order it was taken in.

### Foundations and process

| # | Decision | Status |
|---|---|---|
| [0001](0001-workspace-layout.md) | Workspace split into nine crates | Accepted |
| [0002](0002-gui-framework-egui.md) | egui and eframe for the GUI | Accepted |
| [0003](0003-math-library.md) | glam and parry3d, f32 scalars | Accepted |
| [0004](0004-error-handling.md) | thiserror in libraries, anyhow in binaries | Accepted |
| [0037](0037-the-dev-profile-is-optimised.md) | The dev profile is optimised | Accepted |
| [0096](0096-the-product-is-encrust.md) | The product is Encrust, and its project file `.encrust` | Accepted |
| [0127](0127-orchestration-is-a-crate-not-a-binary.md) | Orchestration is a crate, not a binary | Accepted |
| [0209](0209-a-front-end-names-a-container-through-core-pipeline.md) | A front end names a container through `core-pipeline` | Accepted |
| [0129](0129-what-a-model-carries-lives-in-its-core.md) | What a model carries lives in the core that makes it | Accepted |
| [0159](0159-agpl-with-a-contributor-licence-agreement.md) | AGPL-3.0 with a contributor licence agreement | Accepted |
| [0160](0160-a-release-is-an-installer-per-platform.md) | A release is an installer per platform, built in CI | Superseded in part by 0162, 0454 |
| [0161](0161-the-readers-are-fuzzed-outside-the-workspace.md) | The readers are fuzzed from a crate outside the workspace | Superseded in part by 0173 |
| [0162](0162-release-please-cuts-the-release.md) | release-please cuts the release, and the build workflow is called by it | Accepted |
| [0172](0172-the-window-offers-a-signed-update-and-never-applies-one.md) | The window offers a signed update, and never applies one by itself | Accepted; amended by 0213 |
| [0213](0213-the-daily-update-check-is-on-by-default.md) | The daily update check is on by default | Accepted |
| [0389](0389-a-support-profile-is-saved-by-a-press.md) | Save a support profile's form by a press, and ask before leaving it unsaved | Accepted |
| [0388](0388-the-update-feed-dates-its-release-and-sizes-each-archive.md) | Date the release and size each archive in the update feed | Accepted |
| [0530](0530-the-macos-update-replaces-the-whole-bundle.md) | Replace the whole app bundle in a macOS update, sealed ad-hoc | Accepted |
| [0531](0531-an-installed-copy-is-updated-by-its-installer.md) | Update an installed copy with the file that installs it | Accepted |
| [0532](0532-a-file-manager-shows-a-file-by-its-own-picture.md) | Show a file in the file manager by the picture it carries | Accepted |
| [0533](0533-the-system-offers-encrust-for-every-file-it-opens.md) | Offer Encrust for every file it opens, and open them in the window already open | Accepted |
| [0286](0286-the-windows-build-also-ships-through-the-microsoft-store.md) | The Windows build also ships through the Microsoft Store | Accepted; amended by 0292, 0454 |
| [0454](0454-windows-and-linux-also-ship-for-arm64.md) | Windows and Linux also ship for ARM64, and the Store takes a bundle | Accepted |
| [0463](0463-a-trial-tag-is-drafted-as-a-prerelease.md) | Draft a trial tag as a prerelease, made on the branch the run starts from | Accepted |
| [0292](0292-the-store-copy-asks-the-store-for-its-update.md) | The Store copy asks the Store for its update and sends the user there | Accepted |
| [0174](0174-a-plate-is-a-crate-live-and-written-down.md) | A plate is a crate, live and written down | Accepted |
| [0176](0176-the-command-line-is-encrust-with-subcommands.md) | The command line is `encrust`, with subcommands, JSON and a clean Ctrl-C | Accepted |
| [0400](0400-the-report-locates-every-finding-on-the-plate.md) | Locate every finding of the JSON report in plate millimetres, in schema 1 | Proposed |
| [0177](0177-the-cores-build-for-a-browser.md) | The cores build for a browser: wasm32, one thread, no clock, a cavity budget | Accepted |
| [0179](0179-a-plate-file-is-toml-read-by-the-command-line.md) | A plate file is TOML, read by the command line alone | Accepted |
| [0181](0181-the-window-runs-in-a-browser-on-workers.md) | The window runs in a browser, on workers sharing its memory | Accepted |
| [0183](0183-the-web-build-works-offline-and-the-command-line-completes-and-remembers.md) | The web build works offline, and the command line completes and remembers its flags | Accepted; amended by 0399 |
| [0207](0207-a-test-run-rebuilds-nothing-it-does-not-have-to.md) | A test run rebuilds nothing it does not have to | Accepted |
| [0214](0214-the-libraries-terms-ship-generated-from-the-lockfile.md) | The libraries' terms ship with the binary, generated from the lockfile | Accepted |
| [0215](0215-the-panels-are-pictured-and-compared-by-hand.md) | The panels are pictured and compared, by hand | Accepted |
| [0272](0272-a-dependency-is-built-once-at-one-feature-set.md) | A dependency is built once, at one feature set, and a bump is checked once over the workspace | Accepted |
| [0381](0381-dependabot-pull-requests-regenerate-what-the-lockfile-drives.md) | A dependabot pull request regenerates what the lockfile drives | Accepted |
| [0398](0398-the-browser-build-is-opened-in-chromium-before-and-after-it-ships.md) | The browser build is opened in Chromium before it ships and once a week after | Proposed |
| [0399](0399-a-reload-opens-a-newer-browser-build-and-the-page-keeps-the-module.md) | A reload opens a newer browser build, and the page keeps the module it downloaded | Proposed |
| [0511](0511-the-browser-module-ships-in-parts.md) | The browser module ships in parts under the host's limit for one file | Accepted |
| [0512](0512-the-browser-window-starts-on-the-memory-it-is-granted.md) | The browser window starts on the memory it is granted | Proposed |
| [0516](0516-a-slice-draws-as-many-layers-at-once-as-the-memory-left-holds.md) | A slice draws as many layers at once as the memory left holds | Proposed |
| [0513](0513-fingers-reach-the-window-in-a-mouses-steps.md) | Fingers reach the window in a mouse's steps, and two of them move the view | Proposed |
| [0514](0514-a-narrow-window-shows-one-card-at-a-time.md) | A narrow window shows one card at a time over the stage | Proposed |
| [0288](0288-the-windows-binaries-carry-their-c-runtime-and-the-window-no-console.md) | The Windows binaries carry their C runtime, and the window opens no console | Accepted |
| [0466](0466-documents-are-held-to-a-size-their-links-resolve-and-a-replaced-record-is-archived.md) | Hold documents to a size, check their links, and archive a record replaced whole | Proposed |
| [0467](0467-ci-checks-a-tree-once-on-three-linux-jobs-that-keep-their-caches.md) | CI checks a tree once, on three Linux jobs that keep their caches | Proposed; amended by 0508 |
| [0508](0508-ci-builds-the-tests-once-and-runs-them-in-shards.md) | CI builds the tests once and runs them in shards, and keeps main's caches under a week old | Accepted; amended by 0523 |
| [0523](0523-ci-builds-the-shells-unoptimised-and-keeps-one-cache-of-a-kind.md) | CI builds the shells unoptimised and keeps one cache of a kind | Accepted |
| [0524](0524-sigterm-stops-a-run-as-ctrl-c-does.md) | SIGTERM stops a run as Ctrl-C does | Accepted |
| [0509](0509-the-windows-widgets-and-languages-are-a-crate.md) | The window's widgets and languages are a crate, `encrust-ui` | Accepted; amended by 0535 |
| [0535](0535-one-crate-carries-the-text-face.md) | One crate carries the text face | Accepted |
| [0468](0468-a-group-follows-the-saved-profile-it-is-linked-to.md) | A group follows the saved profile it is linked to, keeping what the plate edited | Proposed |

### Geometry

| # | Decision | Status |
|---|---|---|
| [0005](0005-mesh-repair.md) | Mesh repair in core-geometry; orientation only | Accepted |
| [0016](0016-raycasting-in-core-geometry.md) | Ray casting lives in core-geometry | Accepted |
| [0036](0036-rays-go-through-a-bounding-volume-hierarchy.md) | Every ray is cast through a bounding volume hierarchy | Accepted |
| [0053](0053-nearest-surface-queries-live-beside-the-ray-ones.md) | Nearest-surface queries live beside the ray ones, in `core-geometry` | Accepted |
| [0054](0054-inside-is-decided-by-the-generalised-winding-number.md) | Inside is decided by the generalised winding number | Accepted |
| [0055](0055-the-sign-is-pseudonormal-with-winding-behind-it.md) | The sign is the pseudonormal, with the winding number behind it | Accepted; amended by 0448 |
| [0075](0075-a-cut-is-its-own-operation.md) | A cut is its own operation, not part of hollowing | Accepted; amended by 0346, 0414 |
| [0086](0086-an-edit-is-taken-back-by-restoring-a-scene.md) | An edit is taken back by restoring a scene, not by inverting it | Accepted |
| [0089](0089-a-cut-is-exact-on-the-mesh.md) | A cut is exact on the mesh, capped with `earcutr` | Accepted |
| [0194](0194-a-hole-is-closed-only-when-it-is-asked-for.md) | A hole is closed only when it is asked for, by the triangulator the cut already uses | Accepted; amended by 0270 |
| [0195](0195-a-mended-model-is-sound-and-an-open-one-is-never-capped.md) | Repair drops the faces drawn twice, and an open model is never capped | Accepted; amended by 0270 |
| [0205](0205-a-surface-closes-when-its-edges-pair-off.md) | A surface closes when its edges pair off, and repair drops what no winding covers | Accepted; amended by 0269, 0270 |
| [0269](0269-orientation-never-worsens-and-a-fold-is-only-noted.md) | Orientation never worsens a file, and a fold is noted rather than asked about | Accepted |
| [0270](0270-repair-cancels-what-encloses-nothing-and-never-worsens.md) | Repair cancels what encloses nothing, patches by least area, and never worsens | Accepted |
| [0349](0349-repair-is-a-core-call-the-command-line-reaches.md) | Repair is a core call the command line reaches | Accepted |
| [0350](0350-repair-stitches-a-seam-before-it-patches.md) | Repair stitches a seam before it patches | Accepted |
| [0351](0351-repair-has-methods-and-drops-open-specks.md) | Repair has methods, and drops open specks but never a closed shell | Accepted |
| [0352](0352-wrap-unions-exactly-and-takes-the-field-only-when-better.md) | Wrap unions a model's shells exactly, and takes the field only when it is better | Accepted; amended by 0357, 0358 |
| [0353](0353-a-summary-counts-holes-and-inspect-counts-crossings.md) | A summary counts holes, and inspect counts crossing faces | Accepted |
| [0354](0354-repair-is-a-tool-of-the-rail.md) | Repair is a tool of the rail, first of Modify | Accepted |
| [0355](0355-the-camera-flies-to-what-a-tool-points-at.md) | The camera flies to what a tool points at, face on and round what is in the way | Accepted |
| [0356](0356-faces-and-shells-are-edited-by-hand-and-by-number.md) | Faces and shells are edited by hand in the window and by number on the command line | Accepted |
| [0357](0357-wrap-has-no-sampled-fallback.md) | Wrap unions exactly or leaves the repair alone, with no sampled fallback | Accepted |
| [0358](0358-a-shell-inside-another-follows-its-holder.md) | A closed shell inside another follows its holder's turning | Accepted |
| [0359](0359-the-printer-catalogue-is-kept-by-hand.md) | Keep the printer catalogue by hand, checked against the makers' machine settings | Accepted |
| [0360](0360-write-photon-workshop-revision-518.md) | Write revision 518 of the Photon Workshop container, without its second preview | Accepted |
| [0373](0373-write-photon-workshop-revision-515.md) | Write revision 515 of the Photon Workshop container | Accepted |
| [0361](0361-read-and-write-the-pwsz-archive-in-format-anycubic.md) | Read and write the PWSZ archive in `format-anycubic`, its layers in PW0 | Accepted |
| [0362](0362-write-cxline-phz-and-photons-in-the-family-crates.md) | Write `.cxline`, `.phz` and `.photons` in the crates of their families, and trace masks in `core-raster` | Accepted |
| [0374](0374-write-prz-as-goo-and-crmaslice-as-zip.md) | Write `.prz` as `.goo` and `.crmaslice` as the gcode archive | Accepted |
| [0376](0376-write-goo-revision-5-1-for-the-machines-that-read-it.md) | Write `.goo` revision 5.1 for the machines that read it | Accepted |
| [0271](0271-import-geometry-runs-on-rayon.md) | Weld, index and sort a mesh's edges on rayon, with the same result one thread gives | Accepted |
| [0306](0306-a-cut-is-joined-in-core-joint-by-exact-booleans.md) | Join a cut in `core-joint`, by pins, dowels, magnets or a key | Accepted; amended by 0475, 0476 |
| [0307](0307-a-model-is-split-by-edges-and-parted-at-narrow-joins.md) | Split a model by shared edges, with its scraps, and cut a marked part off at its narrowest join | Accepted |
| [0470](0470-a-cut-along-a-line-follows-the-line.md) | Cut along a drawn line: a knife or a press by a cutter, a loop along its own line | Proposed |
| [0471](0471-a-loop-is-cut-on-the-region-round-it.md) | Cut a loop on the region round it, not the whole piece | Accepted |
| [0473](0473-a-figure-is-painted-into-parts-by-its-spectrum-in-core-segment.md) | Paint a figure into parts by the spectrum of its patches, in `core-segment`, each off along one loop | Proposed |
| [0474](0474-a-loop-given-carries-its-own-joint.md) | Give a loop to cut into parts its own joint, and write out the loops found | Proposed |
| [0475](0475-fixings-on-a-curved-seam-stand-the-way-it-comes-apart.md) | Stand every fixing on a curved seam the one way its halves come apart | Proposed |
| [0476](0476-joints-for-resin-in-eight-kinds-kept-inside-the-model.md) | Join a cut as cured resin needs: eight kinds, placed by hand, sized by what holds, kept inside | Proposed |
| [0477](0477-parts-are-joined-after-every-cut-each-seam-beside-the-others.md) | Join parts after every cut, each seam's joint planned beside the others, by hand first | Proposed |
| [0308](0308-a-relief-reads-its-grey-and-holds-level-faces.md) | Read a relief's grey and hold its level faces in the press | Accepted |
| [0309](0309-ship-a-dozen-height-maps-in-the-window.md) | Ship a dozen height maps in the window | Accepted |
| [0310](0310-a-field-is-moved-as-it-is-built-and-flat-faces-collapse.md) | Move a relief's field as it is built, and collapse faces with no area | Accepted |
| [0318](0318-a-relief-is-pressed-only-where-it-is-painted.md) | Press a relief only where it is painted, by moving the painted faces | Accepted |
| [0400](0400-a-walk-over-a-surface-is-a-corridor-pulled-taut.md) | Find a walk over a surface as an A* corridor pulled taut | Accepted |
| [0493](0493-a-plane-cut-stands-at-any-angle.md) | Stand a plane cut at any angle, by its normal or through three points | Accepted |

### Mesh and texture input

| # | Decision | Status |
|---|---|---|
| [0038](0038-models-are-imported-on-a-worker-thread.md) | Models are imported on a worker thread | Accepted; amended by 0442 |
| [0442](0442-an-import-can-be-cancelled-and-a-rebuild-stops.md) | Let an import be cancelled, and stop a sliced file's rebuild | Accepted |
| [0111](0111-parse-obj-with-tobj.md) | OBJ is parsed with `tobj`, not by hand | Accepted |
| [0395](0395-read-3mf-with-quick-xml-and-the-workspace-zip.md) | 3MF is read with `quick-xml` and the workspace's `zip` | Proposed; amended by 0451 |
| [0451](0451-read-3mf-with-quick-xml-0-42-and-refuse-what-is-not-utf-8.md) | 3MF is read with `quick-xml` 0.42, and a model part that is not UTF-8 is refused | Proposed |
| [0115](0115-uvs-are-a-sidecar-beside-the-mesh.md) | UVs are a sidecar beside the mesh, and the OBJ loader reads `map_Kd` | Accepted |
| [0121](0121-a-map-may-cover-part-of-a-mesh.md) | A UV map may cover part of a mesh; what it misses does not move | Accepted |
| [0123](0123-a-face-names-its-own-image.md) | A face names its own image, so a model is textured by material | Accepted |
| [0484](0484-the-plate-is-exported-as-a-3mf-or-an-stl-as-it-prints.md) | Export the models as a 3MF or an STL, as they print | Accepted |

### Slicing

| # | Decision | Status |
|---|---|---|
| [0006](0006-slicing-degenerate-cases.md) | Strict-sign vertex classification, stitching by mesh edge | Superseded in part by 0186, 0537 |
| [0537](0537-a-broken-outline-is-joined-before-it-is-closed.md) | Join a broken outline before closing it | Proposed |
| [0007](0007-slicing-performance-and-parallelism.md) | Z buckets for faces, rayon over layers | Accepted |
| [0008](0008-non-zero-winding-fill.md) | Non-zero winding fill, not even-odd | Accepted |
| [0066](0066-a-stack-is-sliced-a-window-at-a-time.md) | A stack is sliced a window of layers at a time | Accepted |
| [0071](0071-material-is-what-a-positive-winding-encloses.md) | Material is what a positive winding number encloses | Accepted; amended by 0188 |
| [0091](0091-a-stack-is-planned-not-counted.md) | A stack is a plan of boundaries, not a count times a height | Accepted |
| [0114](0114-unite-a-layers-planes-by-brightness.md) | A layer is sampled at several planes, united by brightness on the runs | Accepted |
| [0134](0134-a-layer-starts-at-the-near-edge-of-the-plate.md) | Write the plate as it stands, and leave mirroring to the header | Accepted; amended by 0366 |
| [0366](0366-a-file-lays-the-plate-out-as-known-files-do.md) | Lay a file's plate out as known files do, and name the panel by the maker's mirror | Accepted; amended by 0478, 0480, 0518 |
| [0518](0518-a-conversion-reads-the-plate-as-the-files-own-machine-lays-it.md) | A conversion reads the plate as the file's own machine lays it | Accepted |
| [0478](0478-a-dlp-projector-takes-the-plate-as-it-stands.md) | Lay a DLP projector's `.goo` plate out as it stands | Accepted |
| [0480](0480-the-mars-4-max-and-explorer-max-lay-the-plate-out-as-it-stands.md) | Lay the Mars 4 Max's and Explorer Max's plate out as it stands | Accepted |
| [0187](0187-nothing-under-the-plate-is-cut.md) | Nothing under the plate is cut | Accepted; amended by 0199 |
| [0199](0199-a-bake-says-how-high-the-material-stands.md) | A bake says how high the material stands, and the stack stops there | Accepted; amended by 0203 |
| [0203](0203-a-bake-says-how-low-the-material-stands.md) | A bake says how low the material stands, and the plate is warned about that | Accepted |
| [0258](0258-copies-of-a-model-are-cut-once.md) | Cut a model once however many copies of it stand on the plate | Accepted |
| [0259](0259-the-viewport-draws-heavy-models-at-levels-the-card-can-afford.md) | Draw heavy models at levels the card can afford, chosen by what they show on screen | Accepted; amended by 0391 |
| [0391](0391-a-moving-frame-gives-up-only-so-much.md) | Let a moving frame give up only so much, and give up effects before faces | Accepted |
| [0260](0260-the-window-keeps-cavity-fields-to-a-budget.md) | Keep cavity fields in the window, to a fixed budget, so cuts re-carve without a build | Accepted |

### Rasterisation

| # | Decision | Status |
|---|---|---|
| [0010](0010-streaming-raster-stack.md) | Rasterise the stack in windows, bounded memory | Accepted |
| [0020](0020-layers-are-runs-not-pixels.md) | A rasterised layer leaves core-raster as runs, not pixels | Accepted |
| [0021](0021-exact-area-coverage.md) | Anti-alias by exact pixel area, not by sub-scanlines | Accepted |
| [0023](0023-preview-masks-are-downsampled.md) | Preview masks are max-pooled down to at most 2048 pixels | Accepted |
| [0039](0039-near-empty-and-near-full-pixels-snap.md) | Coverage within 2% of empty or full snaps to the panel's own black and white | Accepted |
| [0113](0113-write-only-the-grey-the-panel-cures.md) | A mask carries only the grey the panel will cure | Accepted |
| [0117](0117-blur-the-coverage-before-the-floor.md) | Blur is a box filter on the runs' coverage, before the floor | Accepted |
| [0139](0139-the-edge-grey-follows-a-file-that-prints.md) | Let the edge carry every grey | Accepted; amended by 0378 |
| [0145](0145-tolerance-moves-the-contours-not-the-mask.md) | Tolerance moves the contours, not the mask | Accepted |
| [0377](0377-a-machine-may-take-masks-without-grey-only.md) | A machine may take masks without grey only | Accepted |
| [0378](0378-an-edge-grey-is-spread-over-the-machines-grey-range.md) | Spread an edge grey over the machine's grey range | Accepted |
| [0380](0380-print-settings-start-from-the-profiles-and-last-while-the-plate-is-in-hand.md) | Print settings start from the profiles and last while the plate is in hand | Accepted |
| [0494](0494-a-step-between-layers-is-dimmed-where-it-faces-the-plate.md) | Dim a step between layers where the surface faces the plate | Accepted |
| [0495](0495-a-printer-writing-svgx-takes-masks-without-grey.md) | A printer writing `.svgx` takes masks without grey | Accepted |

### Exposure and the written stack

| # | Decision | Status |
|---|---|---|
| [0012](0012-streaming-sliced-file-writer.md) | Sliced-file writers take layers one at a time | Accepted |
| [0013](0013-exposure-settings-in-the-material-profile.md) | Exposure and motion settings live in MaterialProfile | Accepted |
| [0045](0045-sliced-files-are-written-to-a-seekable-sink.md) | Every sliced file is written to a seekable sink | Accepted |
| [0175](0175-a-sliced-file-leaves-through-a-sink.md) | A sliced file leaves through a sink, not a path | Accepted |
| [0375](0375-a-sliced-file-sink-reads-back.md) | A sliced-file sink can be read back | Accepted |
| [0067](0067-the-resin-volume-is-patched-in-at-finish.md) | The resin volume is patched into the header at `finish` | Accepted |
| [0090](0090-exposure-is-banded-by-height.md) | Exposure varies by bands of height, and the bottom block is out of reach | Accepted |
| [0128](0128-the-exposure-follows-the-layer-in-sight.md) | The exposure follows the layer in sight | Accepted; amended by 0517 |
| [0517](0517-a-number-typed-for-a-run-is-the-number-printed.md) | A number typed for a run is the number printed | Accepted |
| [0133](0133-a-written-height-is-a-whole-micron.md) | Round every height a file states to the micron | Accepted |
| [0143](0143-exposure-follows-the-working-curve.md) | Exposure follows the working curve, measured or assumed | Accepted |
| [0144](0144-compensation-belongs-to-the-resin-on-a-machine.md) | Compensation belongs to the resin on a machine | Accepted |

### Analysis

| # | Decision | Status |
|---|---|---|
| [0163](0163-the-stack-is-measured-from-its-runs.md) | The stack is measured from its runs, in a crate of its own | Accepted; amended by 0281 |
| [0164](0164-risks-are-read-off-the-stack-with-a-neck-carried-up.md) | Risks are read off the stack, each piece carrying the narrowest neck under it | Accepted; amended by 0228, 0281 |
| [0206](0206-a-report-counts-what-is-there-once.md) | A report counts what is there once, and resin only from the masks | Accepted |
| [0224](0224-cups-and-thin-sections-are-read-off-the-stack.md) | Read suction cups and thin sections off the stack | Accepted |
| [0228](0228-removing-an-island-takes-the-island-alone.md) | Removing islands takes the island alone | Accepted |

### Supports

| # | Decision | Status |
|---|---|---|
| [0026](0026-supports-are-meshed-before-slicing.md) | Supports are meshed and merged into the model before slicing | Accepted |
| [0027](0027-support-profiles-live-in-printer-profiles.md) | SupportProfile lives in printer-profiles | Accepted |
| [0028](0028-supports-are-vertical-columns-anchored-in-model-space.md) | Contacts are kept in model space; columns are vertical | Accepted |
| [0029](0029-overhangs-are-found-on-the-slice-stack.md) | Islands and peninsulas are found on the slice stack | Accepted |
| [0031](0031-overhangs-are-measured-over-a-rise.md) | An overhang is measured over a rise, not from one layer to the next | Accepted |
| [0032](0032-layer-areas-are-read-as-grid-spans.md) | Layer areas are read as spans on a raster grid, not as polygons | Accepted |
| [0033](0033-placement-reads-layers-in-parallel-blocks.md) | Placement reads and examines layers in parallel blocks | Accepted |
| [0034](0034-overhangs-are-shaded-in-the-viewport.md) | Overhangs are shaded in the viewport shader, by face angle | Accepted |
| [0040](0040-nearby-tips-merge-into-shared-trunks.md) | Nearby tips merge into shared trunks, greedily, highest meeting point first | Superseded in part by 0242, 0338 |
| [0041](0041-a-support-is-a-set-of-overlapping-tubes.md) | A support is meshed as overlapping closed tubes, not one welded solid | Accepted |
| [0042](0042-support-shapes-are-profile-data-swept-by-one-mesher.md) | Support shapes are data in the profile, swept by the one mesher | Accepted; amended by 0243 |
| [0043](0043-the-base-is-three-solids-beside-the-supports.md) | The raft, the skate and the braces are solids beside the supports | Accepted; amended by 0266 |
| [0044](0044-joints-are-balls-and-every-foot-is-bevelled.md) | A joint is covered by a ball, every foot is bevelled, braces cross | Accepted; amended by 0238 |
| [0072](0072-trapped-resin-is-found-on-the-stack.md) | Trapped resin is found on the slice stack, in `core-supports` | Accepted; amended by 0411 |
| [0411](0411-the-trap-scan-grows-the-material-a-cell-on-a-finer-grid.md) | Grow the material a cell before reading the air, on a 0.05 mm grid | Proposed |
| [0077](0077-a-support-body-is-checked-as-a-beam.md) | A support body is checked as a beam, not as its axis | Accepted; amended by 0337 |
| [0078](0078-a-blocked-tip-leans-until-it-finds-room.md) | A blocked tip leans until it finds room | Accepted; amended by 0338 |
| [0079](0079-a-standing-support-holds-a-ball.md) | A standing support holds a ball, not a column of air | Accepted |
| [0080](0080-a-step-is-an-overhang-whatever-the-lean-says.md) | A step is an overhang, whatever the lean says | Accepted |
| [0081](0081-a-support-holds-only-the-part-it-stands-under.md) | A support holds only the part it stands under | Accepted |
| [0092](0092-a-painted-patch-is-a-set-of-faces.md) | A painted patch is a set of faces, filled on the plate's grid | Accepted; amended by 0331 |
| [0093](0093-a-blocker-is-a-keep-out-not-a-hint.md) | A support blocker is a keep-out, not a hint | Accepted |
| [0094](0094-a-supports-parameters-are-its-groups.md) | A support's parameters are its group's | Accepted; amended by 0248, 0252, 0253 |
| [0095](0095-a-support-the-hand-touched-is-frozen.md) | A support the hand has touched is frozen into the scene | Accepted; amended by 0244 |
| [0208](0208-carrying-a-support-is-settled-in-core-supports.md) | Carrying a support by hand is settled in `core-supports` | Accepted |
| [0119](0119-support-profiles-join-the-catalogue.md) | Support profiles join the catalogue; a group tunes a copy | Accepted |
| [0124](0124-a-support-standing-on-the-part-ends-in-a-contact.md) | End a support that stands on the part in a contact, and let a profile refuse one | Accepted |
| [0125](0125-a-tip-leaves-the-surface-along-its-normal.md) | Leave the surface along its normal, and merge from the neck | Accepted; amended by 0249 |
| [0130](0130-a-pillar-flares-into-its-pad-at-forty-five-degrees.md) | Flare a pillar into its pad at forty-five degrees | Accepted; amended by 0238, 0341, 0432 |
| [0131](0131-the-shipped-presets-are-field-measurements.md) | Ship the field's measurements, and the two rules they broke | Accepted; amended by 0254 |
| [0237](0237-a-pad-is-fitted-to-the-room-it-has.md) | Fit a pad to the room it has, and lift a part by what its support needs | Accepted; amended by 0239, 0432 |
| [0238](0238-a-support-has-one-width-and-its-joints-are-domes.md) | Give a support one width, round its joints, and let a raft lift the part | Accepted; amended by 0341 |
| [0239](0239-a-pad-is-as-wide-as-its-profile-says.md) | Make a pad as wide as its profile says, and move it rather than narrow it | Accepted |
| [0240](0240-braces-follow-a-gabriel-graph-and-a-lone-trunk-leans-in.md) | Tie trunks along a Gabriel graph, and lean a lone trunk into reach | Accepted; amended by 0250 |
| [0241](0241-a-raft-covers-the-part-and-comes-in-three-styles.md) | Draw a raft around the part by a margin in millimetres, in one of three styles | Accepted; amended by 0266 |
| [0242](0242-a-trunk-is-a-cone-sized-by-its-height-and-load.md) | Make a trunk a cone sized by its height and load, and no brace wider than it | Accepted |
| [0243](0243-a-tip-is-a-plane-or-a-sphere-and-a-plane-bites-by-moving-in.md) | Offer a plane or a sphere tip, and bite a plane tip by pushing it in | Accepted; amended by 0323, 0339, 0525 |
| [0525](0525-a-sphere-tip-has-a-neck-of-its-own.md) | Give a sphere tip a neck of its own, and read a tip's strength at its narrowest | Accepted |
| [0244](0244-a-press-on-a-support-carries-it-and-the-aim-has-slack.md) | Carry a support by the press that picks it, and give the aim slack | Accepted; amended by 0435, 0510 |
| [0323](0323-presets-differ-in-thickness-and-a-tip-meets-the-surface.md) | Ship presets that differ mostly in thickness, place densely, and let a tip meet the surface | Accepted; amended by 0424, 0447 |
| [0447](0447-medium-and-heavy-space-their-contacts-by-what-a-tip-holds.md) | Space Medium's contacts 3.5 mm apart and Heavy's 4.5 mm, by what a tip holds | Accepted |
| [0324](0324-contact-spacing-follows-the-angle-of-the-face.md) | Space contacts by the angle of the face they hold | Accepted |
| [0527](0527-an-edge-offset-keeps-automatic-tips-off-a-faces-edges.md) | Keep automatic tips off a face's edges by an offset that narrow places give up | Accepted |
| [0325](0325-an-automatic-profile-sizes-each-support-by-what-it-holds.md) | Size each support by what it holds, through an automatic profile over groups | Accepted; amended by 0422, 0423, 0468 |
| [0326](0326-a-step-and-a-gentle-slope-are-held-by-shapes-of-their-own.md) | Size a step by the resin it puts out, and steady a part sparsely on its gentle slopes | Accepted; amended by 0422, 0424 |
| [0422](0422-placement-is-strengthened-where-a-tip-carries-too-much.md) | Strengthen automatic placement where a tip carries too much, on tips no thinner than 0.30 mm | Accepted; amended by 0469 |
| [0423](0423-an-automatic-support-is-sized-by-its-share-of-what-it-holds.md) | Size each automatic support by its share of the model it holds | Accepted |
| [0424](0424-auto-places-contacts-3-mm-apart-and-steadies-on-thin-supports.md) | Place Auto's contacts 3.0 mm apart, past 45 degrees, on 1.0 mm pillars, and steady a part on thin supports | Accepted; amended by 0469 |
| [0469](0469-grown-supports-are-checked-as-springs-and-mended-where-a-part-sways.md) | Check grown supports as springs, and mend where a part sways, a trunk buckles or a tip tears | Accepted |
| [0425](0425-auto-holds-the-painted-side-sparser-on-its-lightest-tips.md) | Hold the side painted to be seen sparser, on Auto's lightest tips | Accepted |
| [0426](0426-sweep-a-head-from-past-its-seat.md) | Sweep a head, and test a drawn tip, from past the seat its rim finds | Accepted |
| [0427](0427-a-part-near-the-plate-stands-on-a-short-head.md) | Stand a part near the plate on a short head, and fillet a trunk at its own width | Accepted |
| [0428](0428-no-branch-is-led-back-and-a-dragged-trunk-stands-upright.md) | Lead no branch back the way it came, and stand a dragged trunk upright | Accepted |
| [0429](0429-a-support-with-no-room-turns-its-head-or-steps-along-its-face.md) | Turn a head or step a contact along its face before a support is left out, and say why | Accepted; continued by 0528 |
| [0528](0528-a-head-keeps-the-clearance-of-its-profile.md) | Keep a profile's clearance round the head too, and say where it does not fit | Accepted |
| [0430](0430-a-merge-joint-stands-as-high-as-its-branches-are-long-and-holds-three.md) | Stand a merge's joint as high as its branches are long, and hang three branches at most | Accepted |
| [0431](0431-a-support-standing-on-another-goes-with-it.md) | A support standing on another goes where that one is carried | Proposed |
| [0432](0432-a-part-stands-two-millimetres-up-on-pads-bevelled-at-forty-five-degrees.md) | Lift a part 2 mm, on pads bevelled at forty-five degrees | Proposed |
| [0433](0433-the-end-of-a-toe-is-held-by-a-support-of-its-own.md) | Hold the end of a toe with a support of its own | Proposed |
| [0434](0434-a-front-runs-into-a-thicker-support-before-it-joins-another.md) | Run a front into a thicker support before it joins another front | Proposed |
| [0435](0435-a-carried-support-follows-the-cursor-and-stands-only-where-allowed.md) | A carried support follows the cursor from the point taken, and stands only where growth would let it | Proposed |
| [0436](0436-the-joints-beside-a-carried-part-give-way.md) | The joints beside a carried part give way before the carry is refused | Proposed |
| [0437](0437-one-footing-rule-for-growing-and-carrying.md) | Growing and carrying stand a foot by one rule, and a refusal says why | Proposed |
| [0438](0438-a-carried-small-pillar-is-grown-again-from-its-contact.md) | A carried small pillar is grown again from its contact | Proposed; amended by 0510 |
| [0510](0510-a-carried-end-of-a-support-leaves-the-other-where-it-stands.md) | A carried end of a support leaves the other where it stands, and a hand keeps 0.2 mm of air | Accepted |
| [0439](0439-growth-stands-beside-frozen-supports-and-counts-what-each-trunk-carries.md) | Growth stands beside frozen supports, counts what each trunk carries, and frozen supports follow their model | Proposed |
| [0440](0440-picked-supports-merge-into-one-tree-by-the-growth-rule.md) | Merge picked supports into one tree by the rule growth joins two fronts by | Proposed |
| [0327](0327-a-pad-is-tested-from-its-middle-and-cut-back.md) | Test a pad from its middle out, and cut it back where it cannot move | Accepted; amended by 0492 |
| [0328](0328-bracing-is-zoned-and-starts-from-a-preset.md) | Zone the bracing up a pair, prop a free top, and start from a preset | Accepted |
| [0329](0329-every-island-is-touched-where-it-begins.md) | Touch every island where it begins, and hold a contact inside the part on its underside | Accepted |
| [0330](0330-a-line-of-supports-is-drawn-from-the-last-one-placed.md) | Draw a line of supports from the last one placed, along the chord taken to the surface | Accepted |
| [0331](0331-a-fill-is-measured-in-from-its-footprint.md) | Measure a fill's rims and inside in from the patch's footprint, each to a profile of its own | Accepted |
| [0332](0332-supports-stand-against-the-shell.md) | Stand supports against what prints, and hold a cavity up by a run of its own | Accepted |
| [0333](0333-trunks-stand-on-a-grid.md) | Stand trunks on the nodes of a square grid when a profile asks for it | Accepted |
| [0334](0334-a-panel-is-left-as-it-was-between-runs.md) | Leave every panel as it was between runs, and keep automatic sizing with the tools | Accepted; amended by 0345 |
| [0345](0345-a-kept-panel-choice-is-forgotten-when-no-widget-uses-it.md) | Forget a kept panel choice that no widget has used for twenty runs | Accepted |
| [0335](0335-a-shipped-preset-lives-only-in-its-file.md) | Keep a shipped support preset only in its file | Accepted |
| [0336](0336-one-card-makes-the-supports.md) | Make the supports in one card, its click modes in its heading | Accepted |
| [0337](0337-a-support-is-checked-as-it-is-drawn.md) | Check a support as it is drawn, fill a beam with balls, and leave out what still meets the part | Accepted |
| [0338](0338-a-tree-is-held-near-its-tips-and-searches-far-for-ground.md) | Keep a tree near its tips, and search far for ground before a front is given up | Accepted |
| [0339](0339-only-a-tip-meets-the-model-square-on-and-seated.md) | Let only a tip meet the model: a half ball seated on its face, its head square on or behind a pin | Accepted |
| [0340](0340-a-contact-a-head-cannot-reach-is-held-by-a-small-pillar.md) | Hold a contact a head cannot reach, and a short run between faces, by a small pillar square on both | Accepted |
| [0341](0341-supports-are-drawn-round-filleted-and-shaded-smooth.md) | Draw supports round and filleted on twelve sides, end a buried strut flat, and shade them smooth | Accepted |
| [0342](0342-support-trees-grow-off-the-drawing-thread-on-every-core.md) | Grow and mesh support trees off the drawing thread, on every core, keeping each model's clearance answers | Accepted; amended by 0492 |
| [0255](0255-a-small-pillar-has-a-longest-run.md) | Thin a support between two surfaces only up to a longest run | Accepted; amended by 0340 |
| [0485](0485-the-supports-panel-acts-on-what-is-picked.md) | The Supports panel acts on what is picked, never on the plate unasked | Accepted |
| [0491](0491-a-leaning-support-ends-level-on-what-it-stands-on.md) | End a leaning support level on what it stands on | Accepted |
| [0492](0492-a-model-keeps-what-its-pads-looked-out-and-found.md) | Keep what a model's pads looked out and found, beside its clearance answers | Accepted |
| [0500](0500-supports-remember-the-resin-they-were-made-on.md) | Mark supports with the resin they were made on | Accepted |
| [0503](0503-supports-drawn-whole-as-tips-or-as-contacts.md) | Draw the supports whole, as their tips or as their contacts, and tips from under the plate | Accepted |

### Volume: hollowing, infill and relief

| # | Decision | Status |
|---|---|---|
| [0057](0057-a-field-is-band-tiles-and-solid-runs-on-a-global-lattice.md) | A field is band tiles and solid runs, on one global lattice | Accepted |
| [0058](0058-the-band-is-built-around-an-isosurface.md) | The band is built around an isosurface, not around the mesh | Accepted; amended by 0189 |
| [0059](0059-a-hollow-is-the-model-with-its-cavity-appended.md) | A hollow is the model with its cavity appended, not welded | Superseded in part by 0185, 0189 |
| [0063](0063-a-field-is-built-to-a-memory-budget.md) | A field is priced and built to a memory budget | Accepted; amended by 0189 |
| [0064](0064-marching-cubes-merges-by-lattice-edge-in-layers.md) | Marching cubes merges by lattice edge, a layer at a time | Accepted |
| [0065](0065-a-fields-distances-are-quantised-to-its-band.md) | A field's distances are quantised to its band | Accepted |
| [0069](0069-the-band-walks-out-to-the-isosurface.md) | The band walks out to the isosurface rather than taking every tile near it | Accepted |
| [0076](0076-a-channel-is-a-pipe-through-the-part.md) | A channel is a pipe through the part, not a slot in it | Superseded in part by 0188 |
| [0082](0082-scatter-the-field-and-carry-it-coarse.md) | The field is scattered from the faces and carried across the wall coarse | Superseded in part by 0186 |
| [0083](0083-precision-is-capped-by-the-surface-it-pays-for.md) | Precision is capped by the surface a field pays for, not by the longest side | Accepted |
| [0084](0084-a-cavity-is-clustered-surface-nets.md) | A cavity is extracted as surface nets clustered onto the lattice | Superseded in part by 0186 |
| [0085](0085-a-build-is-priced-by-its-larger-phase.md) | A build is priced by its larger phase, not by one constant a tile | Accepted |
| [0116](0116-a-texture-is-pressed-into-the-field.md) | A texture is pressed into the field, not onto the vertices | Accepted |
| [0225](0225-a-picture-is-tiled-on-from-three-sides.md) | Tile a picture onto a model from three sides | Accepted |
| [0122](0122-a-reliefs-depth-is-a-plate-millimetre.md) | A relief's depth is a plate millimetre, pressed after placement | Accepted |
| [0185](0185-a-wall-is-measured-on-the-plate.md) | A wall is measured on the plate, not in the model's own space | Accepted |
| [0186](0186-a-cavity-is-a-closed-surface-and-a-slice-follows-it-through-a-branch.md) | A cavity is a closed surface, and a slice follows it through a branch | Accepted |
| [0188](0188-a-cut-outweighs-what-it-lands-in-and-a-channel-stays-a-pipe.md) | A cut outweighs what it lands in, and a channel stays a pipe | Accepted; amended by 0201, 0322 |
| [0189](0189-resin-leaves-through-a-hole-and-a-lattice-never-closes-a-cell.md) | Resin leaves through a hole, and a lattice never closes a cell | Accepted; amended by 0190, 0198, 0302 |
| [0190](0190-the-space-that-holds-resin-is-painted-and-the-model-is-seen-through.md) | Paint the space that holds resin, and see the model through | Accepted; amended by 0198, 0200 |
| [0200](0200-a-pocket-is-painted-on-its-own.md) | A pocket of trapped resin is painted on its own | Accepted |
| [0198](0198-a-drainage-check-is-asked-for.md) | A drainage check is asked for, and the view it needs is the user's | Accepted |
| [0201](0201-the-surface-of-a-cut-is-the-cut-itself.md) | The surface of a cut is the cut's own body, kept where it stands in material | Accepted; amended by 0322 |
| [0302](0302-a-lattice-is-cut-exactly-from-the-cavity.md) | Cut the lattice exactly from the cavity's mesh, its cells joined by crossing holes | Accepted; amended by 0320 |
| [0320](0320-an-infill-is-a-cell-and-a-density.md) | State an infill by its cell and its density, and derive its walls and holes | Accepted |
| [0313](0313-a-hole-takes-a-shape-and-a-plug-and-a-shell-an-open-floor.md) | A hole takes a shape and a plug, and a shell can open its floor | Accepted; amended by 0321, 0488, 0490 |
| [0396](0396-a-blocker-reaches-past-the-wall-and-can-fit-the-model.md) | A blocker reaches past the wall, can fit the model, and runs on as a rod | Proposed |
| [0321](0321-a-plug-is-the-model-cut-to-its-hole.md) | A plug is the model cut down to its hole | Accepted; amended by 0346, 0414 |
| [0322](0322-a-hole-is-taken-out-of-its-own-model-exactly.md) | Take a hole out of its own model exactly | Accepted |
| [0412](0412-a-model-is-read-once-for-its-drill-and-its-plugs.md) | Read a model into the engine once for its drill and its plugs, and build its shell on that read | Proposed |
| [0346](0346-a-hole-drilled-before-the-cavity-is-part-of-the-shape.md) | A hole drilled before the cavity is part of the shape | Accepted; amended by 0414 |
| [0347](0347-a-hole-can-be-drilled-into-the-supports.md) | A hole can be drilled into the supports | Accepted; amended by 0441 |
| [0441](0441-a-hole-cuts-the-raft-and-never-a-support-tree.md) | A hole cuts the raft and never a support tree | Accepted |
| [0443](0443-a-hole-takes-away-the-supports-whose-tips-it-drills-out.md) | A hole takes away the supports whose tips it drills out | Accepted |
| [0414](0414-a-hole-set-by-hand-stops-at-its-depth.md) | A hole set by hand stops at its depth | Accepted |
| [0415](0415-checks-buttons-answer-what-it-finds.md) | Check's buttons answer what it finds, through the calls the command line makes | Accepted; amended by 0488 |
| [0416](0416-check-lays-out-its-issues-as-cards-and-fixes-them-by-a-recipe.md) | Check lays out its issues as cards and fixes them all by a built-in recipe | Accepted |
| [0417](0417-check-vents-a-cup-by-its-thinnest-wall-and-holds-a-neck-by-its-stress.md) | Vent a cup through its thinnest wall, hold a neck by its stress, name a cup by its pull | Accepted |
| [0418](0418-a-model-in-the-way-slides-then-turns-about-the-vertical.md) | Move a model onto the plate by a slide, then by the least turn about the vertical | Accepted |
| [0419](0419-a-quick-check-runs-in-the-background-and-the-full-one-refines-it.md) | Check the plate quickly in the background, and let the full check refine it | Proposed |
| [0420](0420-a-fix-that-had-its-turn-keeps-its-button.md) | Keep a fix's button on its card after the fix has had its turn | Proposed |
| [0401](0401-drain-holes-are-proposed-and-proven-by-scanning-again.md) | Propose drain holes and prove each by scanning again | Proposed |
| [0402](0402-prepare-is-the-engines-defaults-filling-the-flags-left-out.md) | Prepare a model by the engine's defaults, filling in the flags left out | Superseded in part by 0403 |
| [0403](0403-a-recipe-orders-and-conditions-the-steps-prepare-runs.md) | A recipe orders and conditions the steps Prepare runs | Proposed |
| [0404](0404-keep-thin-parts-solid-by-opening-the-model.md) | Keep thin parts solid by opening the model with a ball | Proposed |
| [0405](0405-a-users-recipe-is-kept-in-the-profile-store.md) | Keep a user's recipe in the profile store, and look recipes up in core-recipe | Proposed |
| [0406](0406-prepare-for-print-stands-over-the-plate-card.md) | Stand Prepare for print over the plate card as a recipe and a run | Proposed; amended by 0482 |
| [0407](0407-a-failed-or-paused-recipe-waits-with-the-plate-free.md) | Wait at a recipe's pause or failed step with the plate given back to the user | Proposed; amended by 0482 |
| [0408](0408-ship-two-built-in-recipes-prepare-and-miniatures.md) | Ship two built-in recipes: prepare and miniatures | Proposed; amended by 0410 |
| [0303](0303-exact-booleans-live-in-core-csg-over-boolmesh.md) | Do exact mesh booleans in `core-csg`, over `boolmesh` | Accepted; amended by 0315 |
| [0314](0314-a-solid-is-readied-on-every-core.md) | Ready a solid for the engine on every core | Accepted |
| [0315](0315-boolmesh-comes-from-our-fork.md) | Take `boolmesh` from our fork, threaded and deterministic | Accepted |
| [0316](0316-many-solids-are-unioned-by-groups-and-set-apart-ones-side-by-side.md) | Union many solids by groups, and set apart ones side by side | Accepted |
| [0317](0317-a-run-tells-how-far-it-has-got-through-its-cancel.md) | A run tells how far it has got through its `Cancel` | Accepted |
| [0384](0384-repair-the-drainage-check-and-auto-orient-tell-how-far-they-have-got.md) | Repair, the drainage check and Auto-orient tell how far they have got | Accepted |
| [0304](0304-models-are-combined-exactly-and-sampled-where-they-are-torn.md) | Combine models exactly, and through the field where one is not a solid | Accepted; amended by 0321 |
| [0305](0305-a-label-is-outlined-by-ttf-parser-in-core-text.md) | Outline a label with `ttf-parser` in `core-text`, offer the machine's fonts, and let it follow the surface | Accepted |
| [0311](0311-a-label-is-joined-through-the-side-of-the-model-it-stands-on.md) | Join a label through the side of the model it stands on | Accepted |
| [0204](0204-a-field-build-is-given-up-on-between-tiles.md) | A field build is given up on between tiles | Accepted |
| [0448](0448-a-cavity-keeps-only-what-lies-inside-the-model.md) | Sign by pseudonormal only on one manifold shell, and keep only the cavity inside the model | Accepted |
| [0449](0449-the-wall-asked-for-is-the-thinnest.md) | Cut the cavity half a voxel past the wall, so the wall asked for is the thinnest | Accepted |
| [0450](0450-faces-buried-in-another-body-are-left-out-of-the-field.md) | Leave out of the field the faces a closed body of the surface buries | Accepted |
| [0486](0486-a-hollow-is-kept-under-a-relief-or-a-label.md) | Keep a hollow as it was cut under a relief or a label | Accepted |
| [0487](0487-a-combination-carries-the-hollows-it-keeps.md) | Carry the cavities of hollow models into what a combination makes | Accepted |
| [0504](0504-plugs-off-leaves-new-holes-bare.md) | A switch leaves the holes drilled while it is off without a plug | Accepted |

### The plate

| # | Decision | Status |
|---|---|---|
| [0087](0087-orientation-is-scored-on-the-peel.md) | An orientation is scored on the peel, and measured in two passes | Accepted; amended by 0274 |
| [0222](0222-an-orientation-is-searched-for-a-goal-within-a-tilt.md) | Search an orientation for a goal, within a tilt | Accepted; amended by 0236, 0274, 0284 |
| [0236](0236-an-orientation-goal-is-asked-for-on-the-command-line.md) | Ask for an orientation goal and a tilt limit on the command line | Accepted; amended by 0282, 0284 |
| [0274](0274-an-orientation-is-scored-on-supports-tips-and-stefans-pull.md) | Score an orientation as it stands on supports, by its tips and by Stefan's pull | Accepted; amended by 0275, 0281 |
| [0275](0275-an-orientation-is-chosen-by-priority-and-stays-unless-a-turn-is-worth-it.md) | Choose an orientation by priority, refuse cups and tearing pulls, and stay unless a turn is worth it | Accepted; amended by 0278 |
| [0276](0276-an-orientation-is-judged-on-the-model-as-it-prints.md) | Judge an orientation on the model as it prints: sized, hollowed and drilled | Accepted |
| [0277](0277-an-orientation-is-proven-by-printing-its-finalists.md) | Prove an orientation by printing its finalists, and search the poses a person tries | Accepted; amended by 0278, 0280 |
| [0278](0278-one-rule-ranks-every-stage-and-a-proof-stands-its-supports.md) | Rank the search and the proof by one rule, and prove a pose with its supports | Accepted; amended by 0279 |
| [0279](0279-the-fewest-supports-is-support-volume-proven-on-the-prints-layer.md) | Choose the fewest supports by support volume, proven on the print's layer | Accepted; amended by 0285, 0291 |
| [0280](0280-a-seat-is-ranked-with-the-lifted-poses-by-one-rule.md) | Rank a pose set on the plate with the lifted ones, by one rule | Accepted |
| [0281](0281-a-section-pulls-by-its-area-and-reach-and-the-least-peel-stops-at-enough.md) | A section pulls by its area and reach, and the least peel stops at enough | Accepted; amended by 0410 |
| [0282](0282-the-window-asks-which-goal-to-orient-for.md) | Ask which goal to orient for in the window | Accepted; amended by 0284, 0291 |
| [0283](0283-the-shortest-print-reads-the-stack-and-takes-a-pull-past-the-limit.md) | The shortest print reads the stack, and takes a pull past the limit | Accepted; amended by 0410 |
| [0284](0284-auto-orient-balances-every-goal-by-the-product-of-its-shares.md) | Auto-orient balances every goal by the product of its shares, and the clean top goes | Accepted; amended by 0409 |
| [0409](0409-a-clean-surface-keeps-supports-off-what-shows.md) | Orient for a clean surface: supports off what shows, read from the shape | Proposed; amended by 0410, 0425 |
| [0410](0410-a-single-goal-minimises-its-own-reading-alone.md) | A single goal minimises its own reading alone, and a clean surface is asked beside any preset | Proposed |
| [0285](0285-a-proof-counts-islands-at-the-prints-own-pixel-over-the-low-points.md) | A proof counts islands at the print's own pixel and layer, over the low points | Accepted |
| [0289](0289-the-search-checks-every-pose-against-the-build-volume.md) | The search checks every pose against the build volume | Accepted |
| [0290](0290-the-window-and-the-command-line-orient-through-one-entry-point.md) | The window and the command line orient through one entry point | Accepted |
| [0291](0291-the-window-orients-for-auto-at-the-models-own-lift.md) | The window orients for auto, at the model's own lift, on one plate raft | Accepted |
| [0343](0343-a-proof-stands-supports-to-the-plan-the-window-builds-them-to.md) | A proof stands supports to the plan the window builds them to, automatic sizing included | Accepted |
| [0088](0088-the-plate-is-packed-as-a-bitmap.md) | The plate is packed as a bitmap into the corner, and the block centred | Accepted; amended by 0256, 0488 |
| [0256](0256-a-footprint-carries-the-supports-and-the-raft.md) | Pack a model with its supports and its raft | Accepted; amended by 0488 |
| [0488](0488-a-model-lands-on-free-room-and-arrange-scores-its-places.md) | Land a model on free room, keep the plugs laid, and let Arrange score its places | Accepted; amended by 0490, 0526 |
| [0489](0489-every-front-end-places-models-by-one-core-call.md) | Place models by one core call from the window, the command line and the agents | Accepted |
| [0526](0526-arrange-tries-near-orders-before-leaving-a-model-out.md) | Try near orders and every quarter turn before leaving a model out | Accepted |
| [0490](0490-a-project-keeps-what-its-plugs-were-cut-for.md) | Keep what a model's plugs were cut for in the project, and keep them in the core | Accepted |
| [0392](0392-models-meeting-on-the-plate.md) | Warn of models that meet on the plate, by their faces and by winding, and of supports past it | Proposed; amended by 0472, 0501, 0502 |
| [0472](0472-bodies-meet-where-they-share-room.md) | Take two bodies to meet only where they share room | Proposed |
| [0393](0393-check-warns-of-a-sealed-cavity-and-a-solid-model-worth-hollowing.md) | Warn of a cavity with no drain hole and of a solid model worth hollowing | Proposed; amended by 0414 |
| [0098](0098-a-plate-is-a-number-on-the-object.md) | A plate is a number on the object, not a scene of its own | Accepted; superseded in part by 0498 |
| [0101](0101-a-tool-works-on-the-selection-or-the-plate.md) | A tool works on what is picked, and on the whole plate only when nothing is | Superseded in part by 0485 |
| [0227](0227-a-model-may-keep-its-own-hollow-and-drain-numbers.md) | Let a model keep its own Hollow and Drain numbers | Accepted; amended by 0246, 0319, 0397 |
| [0319](0319-a-picked-model-is-edited-without-a-switch.md) | Edit the picked model's Hollow and Drain numbers without a switch | Accepted |
| [0397](0397-the-next-clicks-size-is-the-windows.md) | The size the next click puts down is the window's, not a model's | Proposed |
| [0246](0246-a-model-keeps-the-support-profile-it-was-edited-to.md) | Keep an edited support profile on the picked models until it is saved | Accepted; amended by 0247, 0468 |
| [0247](0247-a-chosen-profile-is-a-group-of-its-own.md) | Make a profile chosen from the list a group of its own | Accepted; amended by 0468 |
| [0248](0248-a-thinner-support-stands-on-a-thicker-one-of-another-group.md) | Stand a thinner support on the trunk of a thicker one of another group | Accepted; amended by 0325, 0434 |
| [0249](0249-nothing-that-carries-a-support-leans-past-45-degrees.md) | Hold everything that carries a support to 45 degrees, branches apart, and give a stranded tip a strut | Accepted; amended by 0339 |
| [0250](0250-a-trunk-leans-for-a-brace-no-further-than-a-branch-reaches.md) | Lean a trunk for a brace no further than a branch reaches, towards any group, and tie a brace to the trunk's own axis | Accepted; amended by 0252 |
| [0251](0251-a-small-pillar-stands-on-a-support-and-nothing-is-built-in-the-solid.md) | Stand a small pillar on the support beside it, never a support on a small pillar, and build nothing inside the model | Accepted; amended by 0340 |
| [0252](0252-a-brace-is-built-to-the-groups-it-ties.md) | Build a brace to the groups of the trunks it ties | Accepted |
| [0253](0253-the-raft-is-the-models-not-a-groups.md) | Make the raft the model's and the plate's, not a group's | Accepted; amended by 0266, 0291 |
| [0266](0266-a-support-on-a-raft-flares-onto-it-without-a-pad.md) | Stand a support on a raft by its flare, without a pad | Accepted |
| [0191](0191-a-project-holds-the-plate-as-it-stands.md) | A project holds the plate as it stands, and opening it builds nothing | Accepted; amended by 0261, 0380 |
| [0261](0261-a-project-names-its-printer-and-resin-by-id.md) | Name a project's printer and resin by id, give the user's own ids a random tail, and picture the plate in the file | Accepted |
| [0496](0496-a-project-names-the-oldest-format-that-reads-it.md) | A project names the oldest format that reads it | Accepted |
| [0498](0498-each-plate-prints-on-its-own-printer-and-resin.md) | Print each plate on its own printer and resin | Accepted; amended by 0499, 0500 |
| [0501](0501-the-seam-drawn-is-one-budget-for-the-plate.md) | Draw the seam of every meeting within one budget, and give up a search the plate left behind | Accepted |
| [0502](0502-the-meeting-search-asks-only-what-changed.md) | Ask the meeting search only what changed, a place at a time, on half the cores | Accepted |
| [0505](0505-project-meshes-are-packed-by-meshoptimizers-codec.md) | Pack a project's meshes with meshoptimizer's codec | Accepted |
| [0506](0506-a-project-keeps-its-models-drilled.md) | Keep each model with its holes taken out in the project, as a cache | Accepted |
| [0507](0507-a-project-keeps-the-lift-asked.md) | Keep the lift asked for a model in the project, and lift by one edit | Accepted |

### Sliced-file formats

| # | Decision | Status |
|---|---|---|
| [0047](0047-the-output-extension-picks-the-format.md) | The output extension picks the sliced-file format, in each binary | Accepted |
| [0048](0048-thumbnails-are-rendered-in-software.md) | A sliced file's thumbnail is rendered in software, in `core-thumbnail` | Accepted; amended by 0402, 0403 |
| [0402](0402-a-preview-record-is-cropped-to-the-parts-on-its-own-background.md) | A preview record is cropped to the parts, on its own background | Proposed; amended by 0403 |
| [0403](0403-a-thumbnail-is-shaded-smooth-and-pwsz-previews-take-their-known-form.md) | Shade the thumbnail smooth with lines, and write `.pwsz` previews in their known form | Proposed |
| [0404](0404-a-thumbnail-takes-the-viewport-colours-and-darkens-its-folds.md) | Draw the thumbnail in the viewport's colours, darken its folds, dither it into 16 bits | Proposed |
| [0146](0146-the-chitu-family-is-one-crate-and-cbddlp-carries-grey-in-eight-passes.md) | Keep the Chitu family in one crate, and buy `.cbddlp` grey with eight passes | Accepted |
| [0147](0147-one-crate-writes-every-anycubic-extension-at-version-one.md) | Write every Anycubic extension from one crate, at version 1 | Accepted |
| [0148](0148-the-sl1-settings-go-in-last-and-a-varying-stack-is-refused.md) | Write the `.sl1` settings last, and refuse a stack it cannot carry | Accepted; amended by 0296 |
| [0149](0149-a-reader-is-a-trait-and-a-container-names-itself.md) | Make a reader a trait, and let a container name itself | Accepted |
| [0150](0150-an-open-file-owns-the-source-it-reads-from.md) | Let an open file own the source it reads from | Accepted |
| [0401](0401-a-reader-hands-over-the-largest-preview-it-carries.md) | A reader hands over the largest preview a file carries | Proposed |
| [0167](0167-the-gcode-zip-is-its-own-crate-and-the-png-codec-moves-down.md) | Give the gcode zip its own crate, and move the PNG codec down into `core-format` | Accepted |
| [0379](0379-an-archive-failure-is-turned-into-a-format-error-in-core-format.md) | Turn an archive's failure into a `FormatError` in `core-format` | Accepted |
| [0168](0168-one-creality-crate-holds-both-revisions-and-the-chitu-codecs-move-down.md) | Write both `.cxdlp` revisions from one crate, and move the Chitu codecs down | Accepted; amended by 0367 |
| [0169](0169-the-vector-container-traces-its-polygons-out-of-the-mask.md) | Trace the `.svgx` polygons out of the mask rather than carry contours to the writer | Accepted |
| [0170](0170-the-cws-is-its-own-crate-and-only-the-plain-variant-is-written.md) | Write the `.cws` from its own crate, and only the plain variant | Accepted |
| [0171](0171-a-count-read-from-a-file-is-checked-against-the-file.md) | Check every count a file states against the file before reserving for it | Accepted |
| [0180](0180-a-sliced-file-is-converted-in-the-write-stage.md) | A sliced file is converted in the write stage, never resampled | Accepted; amended by 0401 |
| [0210](0210-a-picker-offers-only-what-the-machine-can-be-written.md) | A picker offers only the containers the machine in hand can be written | Accepted |
| [0365](0365-write-the-ctb-the-printers-read.md) | Write the `.ctb` the printers read, and pick its revision by the panel | Accepted |
| [0367](0367-write-the-cxdlpv4-the-printers-read.md) | Write the `.cxdlpv4` the printers read, with its own codec and model codes | Accepted; amended by 0413 |
| [0413](0413-a-cxdlpv4-layer-takes-the-codec-its-machine-reads.md) | A `.cxdlpv4` layer takes the codec its machine reads | Accepted |

### Printer and material profiles

| # | Decision | Status |
|---|---|---|
| [0049](0049-profiles-ship-in-the-binary-with-a-user-directory-over-them.md) | Profiles ship inside the binary, with a user directory over them by id | Accepted; amended by 0344 |
| [0344](0344-an-unreadable-profile-gives-way-to-the-shipped-one.md) | Leave an unreadable profile out, use the shipped one in its place, and offer a reset | Accepted |
| [0050](0050-one-resin-catalogue-retuned-per-printer.md) | One resin catalogue, retuned per printer by a `[printers.<id>]` table | Accepted |
| [0051](0051-a-printer-profile-names-its-file-format.md) | A printer profile names the sliced-file format its firmware reads | Accepted |
| [0052](0052-profiles-are-edited-in-the-window.md) | Profiles are edited in a Settings screen and saved into the user's directory | Accepted; amended by 0220, 0233 |
| [0235](0235-a-profile-is-imported-by-the-catalogue.md) | Import and export a profile through the catalogue | Accepted |
| [0293](0293-a-resin-is-taken-from-a-sliced-file.md) | Take a resin from a sliced file, keeping only what a printer could use | Accepted; amended by 0479 |
| [0479](0479-the-bottom-block-rests-on-its-own.md) | Let the bottom block rest on its own | Accepted |
| [0294](0294-a-sliced-file-opens-as-a-model.md) | Open a sliced file as a model, built back from its layers | Accepted |
| [0295](0295-a-resin-is-taken-from-another-programs-profile.md) | Take a resin from another program's exported profile | Accepted |
| [0296](0296-the-sl1-fade-is-the-bottom-block-and-the-ramp.md) | State the `.sl1` fade as the bottom block and the ramp together | Accepted |
| [0297](0297-the-pws-is-read-by-its-own-layer-codec.md) | Read the `.pws` with its own layer codec, named by the extension | Accepted |
| [0298](0298-the-encrypted-ctb-is-read-and-written-in-a-crate-of-its-own.md) | Read and write the encrypted `.ctb` in a crate of its own | Accepted |
| [0299](0299-a-plate-says-what-it-lacks-and-an-empty-list-offers-zones.md) | Say at the stage's foot what a plate lacks, and offer the first machine and resin as zones | Accepted |
| [0300](0300-the-window-speaks-the-users-language-through-fluent-catalogues.md) | Write the window in the user's language through Fluent catalogues, the system's first by default | Accepted |
| [0120](0120-a-resin-is-tuned-per-printer.md) | A printer's resins are its own presets, edited in place | Accepted; amended by 0268 |
| [0140](0140-a-profile-carries-the-machine-name-its-firmware-matches.md) | A profile carries the machine name its firmware matches | Accepted |
| [0141](0141-advance-mode-follows-the-firmware-flag.md) | Advance mode follows the machine's firmware flag | Accepted |
| [0142](0142-a-tilting-vat-reads-the-header-alone.md) | A tilting vat reads the header alone | Superseded in part by 0301 |
| [0301](0301-a-printer-locks-the-settings-its-firmware-runs-itself.md) | A printer locks the settings its firmware runs itself, and a shipped machine's locks are the build's | Accepted; amended by 0364 |
| [0364](0364-a-lock-is-the-machines-default.md) | A printer's lock is its default, which a resin's table for it overrides | Accepted |
| [0363](0363-a-peel-has-two-stages.md) | A peel has two stages, and the bottom layers a light-off delay of their own | Accepted |
| [0368](0368-a-printer-states-the-limits-of-a-resin.md) | A printer states the limits of a resin's settings | Accepted |
| [0369](0369-a-printer-names-the-plate-edge-that-is-its-front.md) | A printer names the plate edge that is its front | Accepted |
| [0370](0370-a-halot-buffer-is-a-resin-setting-from-the-machines-default.md) | A HALOT buffer is a resin setting that starts from the machine's default | Accepted |
| [0371](0371-a-plate-inset-warns-and-never-clips.md) | A plate inset warns and never clips | Accepted; amended by 0481 |
| [0481](0481-centring-stands-a-model-in-the-middle-of-the-inset.md) | Centre a model in the middle of the plate inset | Accepted |
| [0372](0372-an-installed-printer-is-kept-as-its-edits.md) | An installed printer is kept as its edits over the shipped one | Accepted |
| [0156](0156-a-printer-profile-names-its-format-and-its-machine.md) | A printer profile names its format, and is bound to its machine | Accepted; amended by 0265 |
| [0158](0158-the-shipped-catalogue-is-a-library-not-a-list-of-machines-you-own.md) | The shipped catalogue is a library, not the machines you own | Accepted; amended by 0372 |
| [0165](0165-the-catalogue-is-generated-and-only-what-we-can-write-ships.md) | The catalogue is generated, and only machines we can write a file for ship | Accepted; amended by 0359, 0365 |
| [0166](0166-a-machine-states-which-photon-workshop-revision-it-reads.md) | A machine states which Photon Workshop revision it reads | Accepted; amended by 0373 |
| [0196](0196-a-resin-is-measured-not-shipped.md) | A resin is measured, not shipped, and a copy says where it came from | Superseded in part by 0197, 0382 |
| [0197](0197-a-resin-off-a-printer-waits-in-the-pool.md) | A resin taken off a printer waits in the pool | Accepted |
| [0226](0226-a-tools-settings-are-kept-as-named-presets.md) | Keep a tool's settings as named presets in the profile catalogue | Accepted |
| [0267](0267-a-compensation-group-is-switched-off-without-losing-its-numbers.md) | Switch a compensation group off without losing its numbers | Accepted |
| [0268](0268-undo-reaches-the-form-in-view.md) | Undo reaches the profile form in view | Accepted |

### Printers over the network

| # | Decision | Status |
|---|---|---|
| [0136](0136-a-network-protocol-is-a-crate-of-its-own.md) | A network protocol is a crate of its own | Accepted; amended by 0515 |
| [0137](0137-the-network-client-is-synchronous.md) | The network client is synchronous | Accepted |
| [0152](0152-the-file-goes-up-as-one-put-and-nothing-else.md) | The file goes up as one PUT and nothing else | Accepted |
| [0153](0153-a-prusa-machine-is-set-up-not-discovered.md) | A Prusa machine is set up, not discovered | Superseded in part by 0182 |
| [0154](0154-sdcp-version-one-is-the-same-crate-with-a-second-transport.md) | SDCP version 1 is the same crate with a second transport | Accepted |
| [0155](0155-the-broker-and-the-file-server-are-written-here.md) | The broker and the file server are written here | Accepted |
| [0182](0182-sending-is-a-crate-both-front-ends-share-and-a-browser-downloads.md) | Sending is a crate both front ends share, and a browser downloads | Superseded in part by 0515 |
| [0515](0515-a-page-sends-to-a-board-through-the-browsers-permission.md) | A page sends to a version 3 board through the browser's permission | Accepted |
| [0262](0262-discovery-asks-every-interface-and-the-window-watches-each-printer.md) | Ask every interface for printers, and watch each printer the window lists | Accepted |
| [0263](0263-the-window-drives-the-printer-and-its-notices-stand-at-the-foot.md) | Let the window drive a printer, and stack its notices at the foot of the stage | Accepted; amended by 0264, 0482 |
| [0264](0264-a-ring-in-the-top-bar-and-one-row-in-export.md) | Put a ring for the current printer in the top bar, and leave Export one row | Accepted; amended by 0265 |
| [0265](0265-a-printer-profile-lists-its-printers-on-the-network.md) | A printer profile lists the printers of its model on the network | Accepted |
| [0497](0497-a-file-sliced-to-send-is-kept-for-the-next-printer.md) | Keep a file sliced to send for the next printer | Accepted; amended by 0499 |
| [0499](0499-every-plate-is-sent-to-its-own-printer.md) | Send every plate to its own printer | Accepted |

### The window and the command line

| # | Decision | Status |
|---|---|---|
| [0011](0011-png-stack-in-the-cli.md) | The PNG stack lives in encrust-cli, written with png | Accepted |
| [0014](0014-viewport-in-the-egui-render-pass.md) | The viewport paints into egui's own render pass | Superseded in part by 0184 |
| [0015](0015-scene-owns-meshes-behind-arc.md) | The window owns the scene; meshes are shared behind Arc | Accepted |
| [0017](0017-transform-gizmo-crate.md) | transform-gizmo-egui for the transform handles | Accepted |
| [0018](0018-background-slicing-job.md) | Slicing runs on a worker thread and reports over a channel | Accepted |
| [0019](0019-slicing-job-thread-budget.md) | A background job runs on its own pool, one thread short of the machine | Accepted |
| [0024](0024-design-tokens-and-bundled-typeface.md) | One token module paints the window; the typeface is compiled in | Superseded in part by 0216, 0534 |
| [0536](0536-chinese-is-drawn-with-one-more-face.md) | Chinese is drawn with one more face, which a page fetches when it needs it | Accepted |
| [0534](0534-draw-the-window-with-its-own-icon-face.md) | Draw the window with its own icon face | Accepted |
| [0216](0216-the-window-is-set-in-plex-on-graphite.md) | The window is set in IBM Plex, on graphite, with figures in the text face | Accepted |
| [0025](0025-fixed-window-layout.md) | Fixed panels instead of egui_dock | Accepted; amended by 0217 |
| [0061](0061-the-section-slider-is-one-rail-in-both-modes.md) | The section slider is one rail, in both modes | Accepted; amended by 0217 |
| [0062](0062-cap-the-section-cut-with-the-stencil-plane.md) | The section cut is capped with the stencil plane | Superseded in part by 0184 |
| [0068](0068-the-window-holds-no-stack.md) | The window holds no stack: it cuts the window it is showing | Accepted |
| [0070](0070-a-mesh-is-drawn-in-buffer-sized-pieces.md) | A mesh is drawn in pieces the card will take | Accepted; amended by 0190 |
| [0073](0073-the-viewport-subtracts-a-drain-per-fragment.md) | The viewport subtracts a drain per fragment | Superseded in part by 0188, 0201, 0322 |
| [0074](0074-the-section-cap-counts-material-not-crossings.md) | The section cap counts material, not crossings | Accepted |
| [0184](0184-the-viewport-draws-into-its-own-target.md) | The viewport draws into its own target | Accepted |
| [0099](0099-unsaved-work-is-a-digest-asked-for-at-the-door.md) | Unsaved work is a digest of the manifest, asked for only at the door | Accepted |
| [0100](0100-a-batch-is-the-single-run-once-per-model.md) | A batch is the single run, once per model, in the same binary | Accepted |
| [0102](0102-the-plate-is-a-panel-not-a-card.md) | The plate is a panel, not a card over the viewport | Accepted; amended by 0217, 0221 |
| [0103](0103-preview-splits-the-stage.md) | Preview splits the stage between the model and the mask | Accepted; amended by 0217 |
| [0104](0104-the-title-strip-is-the-title-bar.md) | The title strip is the window's title bar | Accepted; amended by 0217 |
| [0105](0105-a-panel-belongs-to-its-tool.md) | A panel belongs to its tool | Superseded in part by 0118, 0217, 0218 |
| [0106](0106-a-shortcut-lives-in-the-table.md) | Every key the window answers lives in one table | Accepted; amended by 0386 |
| [0386](0386-the-user-chooses-the-keys-in-the-sheet.md) | Let the user choose the keys, in the sheet that lists them | Accepted |
| [0387](0387-a-sliced-file-is-named-by-the-users-template.md) | Name a sliced file by a template the user writes, dated with `jiff` | Accepted |
| [0107](0107-take-a-colour-token-not-floats.md) | A colour crosses into the renderer as a token, not as floats | Accepted |
| [0109](0109-the-preview-is-read-against-the-plate.md) | The preview is read against the plate, not against the panel | Accepted |
| [0110](0110-the-gizmo-stands-on-the-centre-of-mass.md) | The gizmo stands on the model's centre of mass | Accepted |
| [0118](0118-one-placing-panel-and-a-standing-gizmo.md) | One placing panel, and a gizmo that is always out | Accepted; amended by 0218 |
| [0135](0135-the-macos-icon-is-squircled-at-source.md) | The macOS icon is squircled at source, not only in the bundle | Accepted |
| [0157](0157-the-slice-row-carries-two-actions.md) | The Slice row carries two actions, not a destination | Accepted; amended by 0217, 0262, 0348 |
| [0217](0217-the-window-is-a-top-bar-a-flat-rail-and-a-layer-strip.md) | The window is a top bar, a flat rail, a docked inspector and a layer strip | Accepted; amended by 0218, 0221, 0230, 0231, 0263 |
| [0444](0444-the-macos-app-menu-is-the-windows-own.md) | Build the macOS application menu in the window, and date About by the binary | Accepted; amended by 0522 |
| [0522](0522-the-menus-are-written-once-and-macos-shows-them.md) | Write the menus once, and let macOS show them in its menu bar | Accepted |
| [0445](0445-a-project-opens-from-the-system.md) | Register `.encrust` with each system, and take the files macOS hands over | Accepted; amended by 0533 |
| [0446](0446-a-crash-is-offered-at-the-next-start-and-the-report-fills-the-issue-form.md) | Offer the panic a run closed on at the next start, and carry the report into the issue form | Accepted |
| [0452](0452-an-unsaved-plate-is-copied-aside-and-offered-back.md) | Copy an unsaved plate aside every two minutes, and offer it back after a run that did not close | Proposed |
| [0218](0218-twelve-tools-on-the-rail-and-print-settings-as-a-form.md) | Twelve tools on the rail, and the print settings as a form | Accepted; amended by 0231, 0336, 0348 |
| [0219](0219-the-viewport-is-lit-shadowed-and-turned-by-a-cube.md) | Light the viewport by a sky, a key and a fill, shadow it by contact, and turn it by a cube | Accepted; amended by 0245 |
| [0245](0245-an-overhang-is-filled-not-hatched.md) | Fill an overhang with its colour instead of hatching it | Accepted |
| [0390](0390-the-render-view-draws-the-print-as-it-comes-off.md) | Draw the print as it comes off the printer in a view of its own | Accepted |
| [0220](0220-machines-and-resins-are-a-window-and-the-window-starts-on-a-page.md) | Edit the machines and resins in a window over the plate, and start on a page | Accepted; amended by 0232, 0234, 0233 |
| [0221](0221-the-columns-float-over-a-stage-the-width-of-the-window.md) | Float the side columns over a stage the width of the window | Accepted; amended by 0230 |
| [0229](0229-tab-walks-the-controls-and-every-control-has-a-name.md) | Tab walks the controls, and every control has a name | Accepted |
| [0230](0230-find-is-a-palette-and-the-columns-stay-out.md) | Find is a palette, the plate column stays out, and a block explains itself on its question mark | Accepted; amended by 0421 |
| [0421](0421-nothing-is-written-under-a-primary-button.md) | Write nothing under a primary button | Accepted |
| [0231](0231-select-is-position-and-check-supports-its-islands.md) | Fold Select into Position, and let Check support the islands it finds | Accepted |
| [0348](0348-the-plate-card-slices-and-sends-and-the-rail-stands-over-the-inspector.md) | Slice and send from the plate's card, and stand the rail over the inspector | Accepted; amended by 0382, 0497 |
| [0382](0382-tools-over-the-stage-a-shorter-plate-card-and-motion.md) | Stand the tools over the stage, shorten the plate card, ask by a second press, and move | Accepted; amended by 0534 |
| [0383](0383-a-light-palette-chosen-each-frame.md) | Add a light palette, chosen each frame from egui's resolved theme | Accepted |
| [0453](0453-the-interface-is-sized-by-egui-zoom-and-kept-with-the-preferences.md) | Size the interface by egui's zoom, kept with the preferences and capped by the screen | Proposed |
| [0385](0385-a-picture-is-kept-as-shade-and-coverage.md) | Keep a plate's picture as shade and coverage, tinted when shown | Accepted |
| [0312](0312-the-command-line-shapes-models-before-it-slices-them.md) | Combine, label, cut and split models on the command line before slicing them | Accepted |
| [0232](0232-the-start-page-offers-resin-test-prints-of-its-own.md) | The start page offers resin test prints of its own, and leaves the machine to the top bar | Accepted; amended by 0234, 0394 |
| [0233](0233-settings-is-a-window-and-a-profile-travels-as-its-file.md) | Make Settings a window like Machine and resin, and carry a profile out as its file | Accepted; amended by 0235 |
| [0234](0234-recent-files-are-pictured-and-share-a-shelf-with-test-prints.md) | Show the recent files as pictures, and switch between them and the test prints | Accepted |
| [0394](0394-a-test-print-too-large-to-bundle-is-fetched-from-the-repository.md) | A test print too large to bundle is fetched from the repository on its first click | Proposed |
| [0192](0192-a-tool-value-is-remembered-and-taken-back-on-its-own-entry.md) | A tool value is remembered between runs and taken back on its own entry | Accepted; amended by 0257, 0380, 0498 |
| [0257](0257-what-an-edit-sets-off-is-part-of-it.md) | Record what an edit sets off as part of it, and do it again after an undo | Accepted |
| [0193](0193-the-window-reads-its-own-input-before-egui-does.md) | The window reads its own input before egui does | Accepted; amended by 0229 |
| [0455](0455-a-chat-client-drives-the-command-line-over-mcp.md) | A chat client drives the command line over MCP: jobs of revisions, a bench, an extension per release, `agent-link` | Accepted |
| [0456](0456-one-plate-document-is-edited-by-one-apply-and-the-open-window-owns-it.md) | One plate document is edited by one apply, and the open window owns it | Accepted |
| [0457](0457-a-plate-knows-no-machine-and-is-analysed-at-one-step.md) | A plate knows no machine, is analysed at one step, and is checked on the standard one | Accepted |
| [0458](0458-the-command-line-runs-on-the-document-and-shapes-objects-by-id.md) | The command line runs on the document and shapes a plate's objects by id | Accepted |
| [0459](0459-the-command-line-and-the-server-reach-the-windows-model-work.md) | The command line and the server reach the window's model work | Accepted; amended by 0489 |
| [0460](0460-a-client-chooses-among-poses-the-engine-proved.md) | A client chooses among the poses the engine proved | Accepted |
| [0461](0461-resin-recipes-and-print-failures-with-no-window.md) | A chat client sets up a resin, keeps a recipe and reads a failed print with no window | Accepted |
| [0462](0462-the-window-lists-agents-and-shows-each-job-on-its-own-plate.md) | The window lists its agents and shows each job on a plate of its own | Accepted |
| [0464](0464-an-orientation-search-is-kept-on-disk-by-what-it-was-asked.md) | Keep an orientation search on disk by the hash of what it was asked | Accepted |
| [0465](0465-a-chat-client-is-answered-short-by-one-encrust-serve-that-keeps-each-step.md) | Answer a chat client short, from one `encrust serve` that keeps each step by its hash | Accepted |
| [0482](0482-a-job-shows-its-progress-only-at-the-stages-foot.md) | Show a job's progress and Cancel only in the notice stack at the stage's foot | Proposed |
| [0483](0483-a-piece-keeps-what-it-is-apart-from-its-name.md) | Keep what a piece is apart from its model's name | Proposed |
| [0519](0519-a-setting-has-one-range-and-a-point-one-model.md) | A setting has one range, and a point names a place on its model | Accepted |
| [0520](0520-a-profile-file-is-read-as-strictly-as-a-flag.md) | A profile file is read as strictly as a flag | Accepted |
| [0521](0521-import-stitches-seams.md) | Import stitches seams | Accepted |
| [0529](0529-a-repair-keeps-the-supports-its-surface-still-holds.md) | A repair keeps the supports whose surface it leaves | Proposed |

### Replaced outright

Superseded whole; read the successor. Kept in `archive/` for the argument it records.

| # | Decision | Status |
|---|---|---|
| [0009](archive/0009-coverage-anti-aliasing.md) | Sub-scanline coverage anti-aliasing | Superseded by 0021 |
| [0046](archive/0046-ctb-layer-data-is-written-in-the-clear.md) | `.ctb` layer data is written unencrypted | Superseded by 0365 |
| [0060](archive/0060-a-lattice-is-boxes-clipped-to-the-cavity.md) | A lattice is boxes clipped to the cavity, not a field | Superseded by 0302 |
| [0097](archive/0097-a-project-is-a-zip-of-a-manifest-and-the-meshes.md) | A project is a zip of a JSON manifest and the meshes | Superseded by 0191 |
| [0108](archive/0108-the-machine-is-drawn-from-the-build-volume.md) | The build platform is drawn from the build volume, not loaded from a model | Superseded by 0219 |
| [0112](archive/0112-resolve-the-3mf-graph-ourselves.md) | 3MF is parsed with `threemf2`, and its graph resolved here | Superseded by 0395 |
| [0132](archive/0132-the-shipped-asset-is-the-preset.md) | The shipped TOML is the preset, and the constructor mirrors it | Superseded by 0335 |
| [0138](archive/0138-the-destination-lives-on-the-slice-button.md) | The destination lives on the Slice button | Superseded by 0157 |
| [0151](archive/0151-the-preview-shows-a-source-not-a-plate.md) | Let the preview show a source, which is either a plate or a file | Superseded by 0294 |
| [0173](archive/0173-a-pull-request-runs-linux-and-main-runs-the-rest.md) | A pull request runs Linux, and main runs the rest | Superseded by 0273 |
| [0178](archive/0178-a-project-names-its-cavities-and-the-engine-opens-it.md) | A project names its cavities, and the engine opens it into a plate | Superseded by 0191 |
| [0202](archive/0202-an-opened-file-closes-when-the-plate-changes.md) | An opened sliced file closes when the plate changes | Superseded by 0294 |
| [0223](archive/0223-a-cut-is-pinned-by-a-shell-and-a-drain.md) | Pin a cut by an added shell and a drain hole | Superseded by 0306 |
| [0254](archive/0254-the-shipped-presets-are-tuned-on-prints.md) | Ship presets tuned on prints, and let Heavy stand fewer, thicker supports | Superseded by 0323 |
| [0273](archive/0273-ci-checks-a-tree-once-and-the-other-platforms-nightly.md) | CI checks a tree once, and the other platforms nightly | Superseded by 0467 |
