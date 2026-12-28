# 0534. Draw the window with its own icon face

- **Status:** Accepted
- **Date:** 2026-12-27

## Context

The window renders glyphs in controls and mixed text runs. Operations such as hollowing,
placing supports and showing an exposure mask need shapes that describe the model or the
printing process. The drawings need to remain legible at the tool rail and menu sizes.

## Decision

Keep the source vectors in `assets/icons/`. Compile the main silhouette and an optional
second plane into one bundled outline font and generate the names in `ui::icon` from the
source filenames. Each main glyph has one square of advance. The second plane has zero
advance, so both can be drawn in one layout with the same baseline. The window uses the
control's foreground ink. The second plane, a quieter form of that ink, is painted only while
the control is on: at tool row sizes a permanent fill closes the outline.

Remove the external icon face dependency. Keep the same path for desktop and browser builds.

## Consequences

The glyphs inside ordinary text keep their one-colour silhouettes. The two planes of a
control that is on share its ink and alignment while retaining the existing text layout and atlas.
Editing source art requires running the font generator and refreshing the panel pictures.

## Alternatives considered

### Paint every icon as an SVG or raster image

Separate images fit standalone controls. The mixed strings used by menus, text hints and
keyboard shortcuts would still need a glyph path. The bundled face serves both uses and
requires a generation step when the drawings change.

### The option that won, and what it costs

Every glyph is ours to draw and keep in one style. A new icon is work for a hand rather than a
name picked from a family, and regenerating the face needs Python with two packages that no
build or CI job installs, so a drawing changed without its face is caught only in review.
