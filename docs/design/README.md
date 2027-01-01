# Design notes

How things work: algorithms, maths, data layouts. One file per topic, named after the
topic (`slicing.md`, `contour-stitching.md`, `support-generation.md`).

This is where material goes when it is too long to be a comment. Code points here with a
single line; see `.claude/rules/code-style.md`.

A design note explains **how**. If you are explaining **why one option was chosen over
another**, that is an ADR and belongs in `docs/decisions/`.

| File | Topic |
|---|---|
| [mesh-repair.md](mesh-repair.md) | Welding, topology diagnostics, orientation |
| [slicing.md](slicing.md) | Plane intersection, degenerate cases, contour stitching |
| [slice-memory.md](slice-memory.md) | What a run holds at its peak, and how it is told beforehand |
| [rasterisation.md](rasterisation.md) | Pixel mapping, fill rule, coverage anti-aliasing |
| [viewport.md](viewport.md) | Plate coordinates, orbit camera, the wgpu frame, vertex layouts |
| [viewport-levels.md](viewport-levels.md) | Lighter levels of a heavy model, what the card affords, a level going up |
| [preview.md](preview.md) | The preview stack, shrinking a layer to a texture, what the panel reports |
| [thumbnail.md](thumbnail.md) | The view, the depth buffer and the resampling behind a sliced file's previews |
| [file-previews.md](file-previews.md) | How Finder, Explorer and the Linux desktops show a file by its picture |
| [profiles.md](profiles.md) | The profile catalogue, the user directory, and one resin retuned per printer |
| [ui-design-system.md](ui-design-system.md) | The Encrust tokens, motion, the widget set, its states and glyphs |
| [ui-icons.md](ui-icons.md) | Draw, bind, regenerate and compare window glyphs |
| [ui-standards.md](ui-standards.md) | How every panel is built: text, units, undo, what is remembered |
| [touch-bar.md](touch-bar.md) | What stands in place of the hint bar under fingers |
| [snow.md](snow.md) | The start page's snow and lights: when they come, how snow lies, rolls and breaks |
| [ui-screens.md](ui-screens.md) | Where every part of every screen stands, and how big it is |
| [distance-queries.md](distance-queries.md) | The nearest point on a mesh, and the winding number that signs it |
| [surface-path.md](surface-path.md) | The shortest walk over a surface between two of its points |
| [volume.md](volume.md) | The distance field, its sparse storage, the CSG operators and extraction |
| [arranging.md](arranging.md) | Packing the plate, and a model placed on the free room nearest it |
| [hollowing.md](hollowing.md) | The three hollow modes, the blockers, and the lattices that fill a cavity |
| [recipes.md](recipes.md) | A recipe's file, its steps and their order, the variables and the condition language |
| [cli-on-document.md](cli-on-document.md) | Each command-line flag as an edit of the document |
| [parts.md](parts.md) | How a model is split into parts: shells by edges, nesting, scraps, narrow joins |
| [segmentation.md](segmentation.md) | How a figure is painted into parts by its spectrum, and the loops that cut them off |
| [joints.md](joints.md) | Where a cut's pins, dowels, magnets and key go, how big they are, and the pillars under them |
| [supports.md](supports.md) | Where a column can stand, the shape it is meshed as, placing one by hand |
| [support-air.md](support-air.md) | How a support, tip included, keeps its clearance from the model beside it, and how one that cannot is named |
| [edge-inset.md](edge-inset.md) | How far automatic contacts stand from a face's edges, and where the edge offset gives way |
| [support-handles.md](support-handles.md) | The arrows and squares on picked supports, what they carry and when they give way |
| [support-springs.md](support-springs.md) | How a grown support gives at each tip, and how placement is firmed on it |
| [prominence.md](prominence.md) | How much each face of a model shows: its exposure to the open and its detail |
| [analysis.md](analysis.md) | A layer's pieces from its runs, the pull on the film, islands and levers |
| [hostile-files.md](hostile-files.md) | What a reader believes of a header, and the three guards under every count |
| [ai-integration.md](ai-integration.md) | A model driving the pipeline: the tools, the transports, the plate state, the bench |
| [document.md](document.md) | The plate document: its objects, the edits and the one `apply` every front end runs |
| [window-link.md](window-link.md) | How `encrust-mcp` hands each revision to the open window and what lands |
| [print-failures.md](print-failures.md) | How a failed print is read against the check of its file |
| [updates.md](updates.md) | The release feed, what an archive passes before it is unpacked, and the swap |
