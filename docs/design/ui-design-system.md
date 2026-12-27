# The window's design system

The tokens, the widgets made of them, and the layout they sit in; how a panel must use them
is [`ui-standards.md`](ui-standards.md); where each sits on each screen, and how big, is
[`ui-screens.md`](ui-screens.md) (ADR 0382). Why not stock egui: ADR 0024; why the layout is
fixed: ADR 0025.

Everything here is `crates/encrust-ui/src/ui/`, and the rule the module exists for is:
**no colour, radius, gap or font size is written anywhere else in the window.** It is
enforced, not asked for: `clippy.toml` bans every `Color32` constructor and `ui/theme.rs`
carries the one `#![expect]` that licenses them, while the renderer's constructors take a
token rather than floats so a raw colour does not type-check. See `docs/decisions/0107`.

## Tokens

`ui::theme` holds two `Palette`s and two `Scene`s, dark and light, and a set of density
constants: graphite or slate surfaces, one ember accent, and colours kept for state. Why these
values and this face: ADR 0216; how the light one is chosen each frame: ADR 0383. The tables
below are the dark palette; the light one is `ui/theme/palette.rs`, its raised surfaces
darkening from a white panel rather than lightening.

### Surfaces, lightest last

| Token | Hex | Where |
|---|---|---|
| `sunken` | `#0c0e11` | The viewport backdrop, the mask frame, and the box a value is typed in |
| `base` | `#111418` | Top bar, the foot of a side card: a tool's action, the plate's summary |
| `panel` | `#161a1f` | Every card over the stage: the rail, the inspector, the plate, the layer strip |
| `raised` | `#1e2329` | Unpressed buttons, list rows, the tool in use |
| `hover` | `#272d34` | Hover state |
| `active` | `#313840` | A pressed control, the track of a switch that is off |
| `hairline` | `#252a31` | Section dividers, panel edges, a box's border at rest |
| `line` | `#39414b` | A box's border under the pointer, rules |

A test asserts this ladder is monotonic in luminance: a surface is always lighter than the
one it sits on.

### Text and accent

`text_high` for values and headings, `text_mid` for labels, `text_low` for units, hints and
the names of readings. One accent, with `accent_deep` pressed, `accent_soft` for the accent as
text or a glyph — the tool in use, the active segment, a picked row — and `accent_wash` (14%)
behind an active segment; `picked_wash` (10%) is the selection. `on_accent` is the only thing
drawn on an accent fill.
`ok`, `warn` and `danger` are functional — a machine that answered, a repair notice, a
mesh that cannot be oriented — each with a wash behind a verdict or an armed control
(`ok_wash`, `warn_wash` 14%; `danger_wash` 12%, so `danger` on it still reads at AA). Every card over the stage stands on one shadow,
`CARD_SHADOW`; nothing else casts one but a window over the plate. The axis colours are the CAD
convention (X red, Y green, Z blue), for the transform letters and the gizmo, never decoration.
`piece_ink` are three greys a little apart in hue: a half or part, a dowel, a plug.

Contrast is tested, not asserted: every text tone meets WCAG AA on `panel`, `on_accent`
on `accent`.

### The viewport

`theme::Scene` is the other half of the tokens: the cool resin of the model (`object`), the
warm grey `support` and a `support_tint` per group after it, `selected`, `unsound`,
the translucent `blocker` and the red `trapped` the space resin cannot leave is painted
with, `painted` and `blocked`, the rose `shown` a clean surface keeps supports off, the `fault` the Repair tool marks the finding in view with and the `fault_rest` the others, nearer the plate than it, the magenta `fault_picked` of an open edge picked to be bridged, the `section_cap` and the `section_wash` behind it, the
`overhang` a leaning face is marked with, the `outside` of what stands past the build
volume, the full red `meets` of the seam where models meet, the full red `refused` of a cut left plain and a fixing that cannot stand, the `gizmo` handles, the plate's `grid_minor` and `grid_major`, the translucent
`plate_border` and `volume`, the `plate` the plate is filled with, the dashed `section_frame`, the three `plate_axis` arrows, the
`shadow` the models cast, and the `light` they are lit by: a sky and a ground, a key and a
fill, with the directions the two lights travel. It is separate from the `Palette` because
none of it is window chrome and the luminance ladder above does not apply.

The light `Scene` keeps each dark token's OKLCH hue at a lower lightness. A model, picked or
unsound, stands 3:1 off the light plate (tested); every mark parts from the model, lit as
the shader lights it, about as far as under the dark one.

Two numbers stand beside them: `SEEN_THROUGH`, how much of itself a surface keeps at most
when the viewport is drawing the models through, which is the x-ray view in `viewport.md`;
and `MARK_LINE_W`, the points across an edge a tool marks on a model.

It reaches the GPU through `theme::gamma`, which is `Color32::to_normalized_gamma_f32` and
deliberately does **not** decode to linear: `egui-wgpu` writes gamma to a non-sRGB target
and our pipeline shares egui's `target_format`, so a decode here would wash the viewport
out. `ModelInstance::new`, `LineVertex::new` and `ExposureBand::new` take the token and
call it; the shader's own colours and the lights arrive as `Globals` fields.

### Type

IBM Plex Sans for text and figures, IBM Plex Mono for what is read as code — an address, a
file name, a report — both compiled in from `assets/fonts/` so the window looks the same on
any machine. Three weights of the sans are named families: regular, Medium for headings and the primary button's words,
SemiBold for section titles. Every millimetre, second, layer index, triangle
count and byte size goes through `theme::figures`: Plex Sans draws its digits at one width,
which is what makes a column of fields line up without a mono face.

Phosphor is merged into the same `FontDefinitions` as a fallback, so an icon is a glyph in
an ordinary text run. `ui::icon` names the ones in use; a new icon is a name there, never
a codepoint pasted into a panel.

### Density

Row 30 points, every box a value is typed in as tall as a button, 32, a named field's box 128 wide, primary button 40,
section heading 36, panel padding 12, item gap 8, the lines of a sheet 10 apart, buttons in a row 6 apart, mode icons 2, a row of buttons 4 under its reading. Tool row centred between the side cards and at most that room, padded 4, its tools sharing it at 50 tall and at most 56 wide, 2 apart and 4 either side of a rule, 36 tall without their names; plate
panel 272, inspector 316 until dragged, top bar 44, layer strip 64, a chip 32. An icon button beside a bigger control is a square of its height: 40 beside a primary, 32 beside a picker or a box.
The two side columns are the widths a drag on their edge leaves them at; everything else is
fixed. A size one screen alone uses is a constant of `theme::layout`, a module per panel, so
no panel writes a number of points. A card over the stage stands 8 from its edge and from the next card. A form block's title column is 180 wide beside at most 460 of fields, or a row of its groups in a block made of them; a window over
the plate is at most 1080 by 720, its title row 48 and its list 260; a table row is 36 and a
two-line row 48. Rounding is one scale: controls 6 (`R_CONTROL`); what holds them is theirs plus
its room and 1-point stroke, so corners nest — a sunken group 9, `GROUP_PAD` 2 in (`R_GROUP`), every
surface (card, rail, strip, menu, chooser, notice) 11, `TOOLBAR_PAD` 4 in (`R_SURFACE`); windows 12
(`R_PANEL`); a keycap, tag or thumb 4 (`R_KEY`), a mark or swatch 2 (`R_MARK`), pills round
(`R_PILL`). Nothing else is rounded.

### Motion

`theme::motion` holds every duration and curve; nothing else in the crate names one.

| Token | Value | For |
|---|---|---|
| `FAST` | 120 ms, ease out | hover, press, a switch's knob, a tab's underline |
| `OPEN` | 220–260 ms, ease out `(.2,.8,.2,1)` | a fold, a window, a notice coming in |
| `CLOSE` | 160–180 ms, ease in | the same going away: faster than it came |
| `ARMED` | 3 s | how long a `confirm_button` waits for its second press |

A size grows from nought or shrinks to it (a fold's height), what it holds fades and
slides 6 points with it; a pressed control shrinks to 96 %, a hovered one eases to its
hover fill (`hover_mix`), a tab's underline grows from its middle. A window fades its scrim
in and rises `LIFT_PT` as it comes; a menu fades in by egui's own `animation_time`, set to
`FAST`; a notice whose job ended fades out as it last stood. A job's bar runs a sheen, a
running job's glyph turns, a busy printer's dot breathes, an armed control's ring pulses:
the only motions that loop, each a function of `motion` (`spin`, `sheen`, `breathe`,
`pulse`) or, for the start page's lights, timed by its `TWINKLE_S` and `BREEZE_S`. The
camera's swing to a view is `turn_s`. *Reduce motion* sets every duration to nought, stops
every loop and takes the snow away, but not the wait `ARMED`. At rest no frame is asked for.

## Widgets

`ui::widgets` holds what egui does not have. Each is a plain function of `&mut Ui` and
paints from tokens only.

| Widget | What it is |
|---|---|
| `section` | An inspector block: a caret and title that fold it, optional hint, body, hairline under it; rows spaced `ITEM_GAP` |
| `section_with_action`, `section_with_actions` | A `section` with one icon button in its heading, such as a reset, or a few, left to right |
| `subheading`, `group_columns` | A group of fields inside a block, its name in medium `text_mid` under a `hairline` that parts it from the group before, nearer its own fields than the line; a block's groups side by side, as many to a row as fit at the least width the block names (`GROUP_MIN_W`, 300, unless it names more) and evened over the rows, each at most 460, stacked when narrow |
| `describe` | What a block or a setting is for, kept out of the panel and read from a question mark beside the block's title |
| `nested` | What a switch reveals, set in under it with a rule down its left edge |
| `list`, `list_row` | Rows a panel adds to — support groups, bands, holes — on one hairline |
| `rename_box` | A table row's name being typed, on `sunken`, after `start_rename` on a double click |
| `card` | The frame of anything floating over the viewport |
| `card_foot` | The foot of a side card, on `base` and rounded to fit inside the card |
| `progress_bar`, `progress_bar_of` | A running job: filled to its fraction, or running on its own when the job cannot count its work; the second as tall as asked, the printer sheet's 6 |
| `spinner` | A running job's glyph, turning: every wait in the window, never egui's own |
| `hover_mix` | A fill easing to its hover by `FAST`, for every control painted by hand |
| `readings`, `stats` | Measured values, one to a row: name, dotted leader, figure |
| `meta` | Lines of numbers under a picker: the build volume, the exposure the resin asks for |
| `issue_row`, `issue_list` | One finding: a dot in its colour, what it is, a quieter aside (its layer), a count or figure at the right; the row goes there. The list shows seven and scrolls the rest inside itself |
| `issue_card`, `IssueHead` | A kind of issue on `raised`, `BUTTON_H` heading: a glyph in its colour, the name cut to fit, an aside small at the right cut first and gone while open, the count, a caret; a press folds it, its body unfolds under it 6 in |
| `issue_lines`, `issue_line` | A card's rows in a sunken group, 30 tall, one apart, five shown and the rest scrolling: where it is, and a reading at the right in the ink given; hovered in `hover`, in hand washed and ringed in the accent |
| `answered_row` | A kind already answered: a tick in `ok`, its name in `text_mid`, what was done small at the right cut to fit and read whole on hover, a small Undo where it is the latest edit |
| `summary_button` | A card opening a view of its own: a glyph in the colour of what it found, a title, a line, a chevron |
| `picture_square` | A square of a picture, or an empty raised one, a caret on a dark disc saying a click opens more: the relief's picture |
| `notice`, `notice_go` | A verdict in a block: a glyph in its colour, the verdict in plain ink, what to do under it; no stripe; `notice_go` goes to what it is about on a click, the pointing hand over it |
| `notice_card`, `notice_card_beside`, `message_notice`, `job_notice`, `JobLine` | A notice over the stage's foot, 40 tall and at most 440 wide: the glyph alone coloured, the words with an optional small line under them, one action washed in the accent, at most one lesser one a glyph beside it, and a close; a message's words wrapping from the top, its first line level with the glyph; a job's turning glyph, share done, a quiet Cancel unless it cannot stop, and bar. The only place a job's progress shows (ADR 0482); every kind in `notice_kinds.png` |
| `hint_bar`, `touch_bar`, `touch_said` | How to work the viewport with the tool in hand: a pill over the stage under the tool row, a key in `text_high` then what it does, pairs split by a rule; short of room, the keys alone as glyphs, what each does on hover; [under fingers](touch-bar.md) what a tap does, a chip for each key and a plate for the held one |
| `figure_grid` | Two by two figures in one bordered box: each name over its figure, the name cut with an ellipsis, the figure never wrapped but shrunk, down to 60 %, to fit its cell, the letters in it (`m`, `s`) set small as its units |
| `details_fold` | A *Details* row under a `figure_grid`, caret turning; what it opens stands between the grid and the row, so a card standing on the stage's foot grows upward |
| `dropdown`, `dropdown_menu`, `dropdown_menu_wide`, `dropdown_row` | Every list that drops from a box, one look: the box on `raised` with a hairline, `FIELD_H` tall — a glyph or a colour's dot, what is chosen, `· edited` in `warn`, a count, the caret — none, and no press, over a list holding nothing; the list in the chooser card 6 under the box, as wide as the box or, `wide`, as the row the box shares with a button or as its names need; each row as tall with its lead, name cut with an ellipsis before its figure, a figure at its right and, when chosen, a wash and a tick. The supports' list is the groups on the picked models — colour, count, hide, remove, Auto's shapes set in under it — over the profiles holding nothing |
| `MenuRow`, `menu_row`, `menu_sub`, `menu_rule`, `menu_style` | A row of the File, Edit and View menus, 28 tall, drawn from an `Item` of `panels::menu_bar`, where every menu item is written once (ADR 0522): glyph, or a tick in `accent_soft` for what is on; name; keys or a figure at the right, or a caret that opens a submenu on hover; off, in `text_low` with why under it. A hairline between groups; the menu on `raised` ringed in `line` |
| `popup_menu`, `context_menu`, `menu_button` | Every menu egui opens, laid out top down and never justified, so a wrapped line keeps its letters' own spacing; `clippy.toml` bans egui's own |
| `theme_card` | A choice of how the window looks, 140 × 124: a picture of the window in that palette (both halved for System), then a radio, the name and a line under it; chosen, ringed in the accent |
| `tag_label`, `bullet` | A pill standing in the flow that takes no press, over a group of release notes; one line of prose after a bullet, wrapping under its first word |
| `boxed` | A box set into a page on `raised` ringed in a hairline, 14 inside: a release found |
| `release_hero`, `steps` | The release a sheet offers: its name, the line under it; the install's steps in a row, done ticked in `ok`, the one under way in the accent |
| `dropdown_search_menu` | A `dropdown_menu` a click inside keeps open, headed by a field that filters its rows: the text tool's font families |
| `choice_row`, `picker_row` | A named choice on one line, a `dropdown` with no glyph at a field box's width; or under a `field_label` of its own, for a choice too long for it |
| `primary_button`, `split_primary` | The one action a screen is for: its words alone, in Medium, `on_accent` on `accent`, no glyph — the tool's glyph already heads the card; unusable, it is the raised button's off look, bordered in `line`. Split, a caret 32 wide at its right in the primary's look, behind a rule in `accent_deep` (`line` when off), opens the other ways to run it; the caret answers clicks while the primary is off. There is never a second in view |
| `companion_button` | A second action beside the primary, raised rather than accented and as tall |
| `inline_button` | A button as wide as what it says, in a row of several |
| `secondary_button` | The ordinary full-width button |
| `flow_buttons`, `FlowButton` | Buttons sharing rows by the width of their words, each row filling its width, wrapping past it; the lead edged in the accent with its words in `accent_soft`; every one says on hover what it does |
| `toggle_button` | A full-width button that stays pressed, washed in the accent while its tool is on |
| `quiet_button` | A lesser action of a row with no surface until hovered, in `danger` when it cannot be taken back |
| `filter_chip` | One of a row of filters, bordered, washed in the accent while on |
| `dialog`, `palette_dialog`, `dialog_head` | A window over the plate on the stage dimmed by the scrim, rising as it comes in: its frame ringed in `line`, Find's hanging from the top over a lighter scrim, and its glyph, name and close button |
| `binding_row` | An action of the key sheet, 38 tall: its name, then at the right its keys, each a 26 tall button of keycaps with no surface until hovered that records a new chord, a faint `+` while it has room for a second, and the reset arrow while its keys are the user's; a key recording is `accent_wash` ringed in `accent`, asking for the keys until it shows the modifiers held or the chord pressed last, then Done (`accent`, quiet until a chord is pressed) and, on a key the action has, a `×` taking it off. A gesture's keys stand in the same column, no button |
| `find_line` | A window's box that narrows its list: a `text_box` with the find glyph in its hint and a faint `⌘F` keycap while empty, `⌘F` focusing it |
| `palette_field` | Find's typed field, 48 tall over a hairline, inset 16, holding the focus while the palette is up, an `Esc` keycap at its right |
| `palette_row` | One of Find's rows, `PALETTE_ROW_H` tall and inset 8: glyph, name, its keys quiet at the right; picked while lit |
| `nav_row`, `NavAside` | One page of a window's list, `BUTTON_H + 4` tall: glyph and name, washed in `accent_wash` while open, and at its right a count, a badge for a waiting release or the elsewhere arrow |
| `key_row` | The keys that work a window at its foot: each set of keycaps then what they do |
| `group_name` | The capital name of a group of rows standing flush with them: a window's list, the sheet of keys |
| `row_name` | A text row's name in a 150 column, so the boxes of a form start on one line |
| `field_note` | A figure worked out from the fields over it, flush with their right edge |
| `two_lines` | A name over the line that says more about it, in a list row |
| `entry_row`, `EntryRow` | An entry of a window's list, `TWO_LINE_ROW_H` tall: its `two_lines`, quiet glyphs in their tints at its right; picked in `picked_wash`: a machine |
| `model_row`, `ModelRow` | A model of the models card, `MODEL_ROW_H` tall: an eye that shows and hides it, its name cut short before the steps that made it, each after a dot in its `piece_ink`, the whole on hover, and the marks its panel draws at its right |
| `compact_button` | A button as tall as a field, to stand in a row of them |
| `icon_button`, `icon_toggle` | A borderless square with one glyph; the toggle stays lit while on |
| `mode_column` | Toggles stacked in one sunken group as narrow as they are, spaced as a `mode_group`, centred by its parent |
| `chooser_frame`, `chooser_group`, `chooser_row`, `chooser_row_with`, `chooser_foot`, `chooser_switch` | A list a part of the chip opens, 300 wide on `raised` with a window's shadow: a capital group name, 44 tall two-line rows — a glyph or a colour's dot, name over detail, a dot or a figure at the right, washed and ticked while in hand, or, `with`, the row's own quiet squares at its right and its lines cut before them — and under a rule rows leading elsewhere or a switch in line with the names |
| `small_icon_button`, `small_icon_toggle` | The same square at 26, for a card's own rows: the plates, the actions under the models; the toggle lit while on, All plates |
| `chain_step`, `ChainStep`, `chain_seam`, `chain_drop_mark`, `chain_ghost` | Steps run one after another: a folding card on a rail, its number in a disc on it, a grip, glyph, name, a one-line summary, question mark, switch, caret and its actions, some only while open; seams with a + on the rail; where a dragged card lands, and the card by the pointer |
| `tag` | A state named at the end of a row, a word in its tone on its wash, a pill; a click on it says more |
| `found_row` | Something found that is not the user's yet: a dashed row of glyph, name, a figure and Add |
| `zoom_bar`, `two_line_button` | Zoom out, the zoom in percent, zoom in and show the whole, small squares in a row for a card over a picture; a name over its figures, both cut with an ellipsis, pressed as one |
| `sheet_frame`, `sheet_ground`, `sheet_grip` | A phone's sheet: a card square at its foot, the stage's ground behind its corners, and the strip with a pill across its head it is drawn by |
| `bar_button`, `bar_confirm`, `heading_button`, `dialog_width` | A window's actions, in words or in a narrow window glyphs alone, and the width it has there |
| `split_readings` | Figures split two ways, the models' and the supports': the two heads in medium `text_mid` over their columns, a row a name and its two figures, a hairline under every row |
| `card_title` | The title of a card that states figures rather than a tool, in `text_high`, an aside quieter at its right |
| `companion_square` | A raised, bordered square of one glyph standing beside a bigger control and as tall as it: 40 beside a primary, 32 beside a picker |
| `quiet_square` | The same square bare, its glyph in the mid tone: a preset row's Save, lighter than the picker it serves. Both, the bin and the key sheet's glyphs paint through `SquareLook` |
| `confirm_button`, `bin_button` | An action undo cannot take back: the first press arms it — `danger_wash`, a question mark for its glyph, its name asked (*Delete?*) — for `ARMED`; the second acts; Esc, a click elsewhere or the time disarms it, Esc reaching it before the window it stands in. What it costs is its tooltip. The bin's framed look is a `companion_square`, its quiet one a `quiet_square` |
| `rail_button` | A tool in the tool row, a glyph over its name, washed in the accent when it is the tool in use, with a dot while the tool needs attention and its key's digit while the pointer is on the row |
| `vertical_hairline` | A one pixel rule standing between groups laid out in a row, as on the rail |
| `Segmented` | Mutually exclusive choices sunk in one bordered track, the chosen one a pill raised in the accent's wash and ringed in `line` |
| `switch` | A labelled toggle with an animated knob, its label cut to the row and read whole on hover |
| `switch_with_toggle` | A `switch` with an `icon_toggle` before its track while on: a tool for what it turns on |
| `field_label` | The name of a field with its unit in brackets after it: `Gap (mm)` |
| `axis_label` | The same, the name an axis letter in its axis colour: `X (mm)` |
| `number_field` | The one box a number is typed or dragged in: sunken, `FIELD_H` tall, the figure at its right |
| `text_box` | The shape of every box text is typed in: `FIELD_H` tall, as a button is, the text centred in it |
| `text_area`, `text_block` | Several lines typed into a full-width `sunken` box under its `field_label`; text shown to be read whole, in the code face on `base` in a hairline box as tall as the text, scrolling with what holds it |
| `number_row`, `count_row` | The name on the left, a `FIELD_W` box on the right with the unit inside it after the figure, in a slot as wide as the widest unit, so the figures of every box stand on one line |
| `carried_row`, `offered_row` | A `number_row` the window changed for the user: its name in `warn` and a button that puts the old value back; or whose value does not fit where it goes, a button named by what would fit taking it, the value as typed until then |
| `limited_row`, `limited_pair_row`, `pair_head`, `limit_verdict` | A `number_row` held to a machine's limit (ADR 0368): its box takes only what the machine takes, a value that strays is boxed in `danger` with the span under it; a pair row holds two quantities of one thing — a distance and its speed — under column names given once by `pair_head`, each a held box, greyed out when the other leaves it nothing to set, or a figure the printer fixes |
| `colour_field` | A `FIELD_H` swatch of a colour over a checkerboard; a click opens a picker: a saturation and value square, a hue strip, an opacity strip over the checkerboard, and the colour as `#RRGGBBAA` beside its opacity |
| `text_row`, `address_field` | A named line of text; the box an IP address is typed in |
| `condition_row`, `ConditionRow`, `field_error` | A named condition typed in the code face, a `text_row`'s shape, what it says while empty in the box; while it does not read, ringed in `danger` with why on one line under it, cut short and read whole on hover; at its right `BRACKETS_CURLY` listing, 340 wide and scrolling past 360, the names it can read under their headings, each by its meaning with the name at the right, a press adding it to the end; `field_error` that line alone, for an error a form shows elsewhere |
| `page_title`, `block_title`, `tool_title` | A page's title with a quieter aside in its face; a form block's title in `text_mid`; a tool card's glyph in the accent and its name |
| `page_heading` | A page's title and, smaller and quieter after it, the name it belongs under: a machine and its maker |
| `page_trail` | A form's title after the page it was opened from, which takes the way back, and a caret |
| `verdict_card` | A verdict on a card of its own in a wash: a glyph in its tint, the verdict, a line on what it means |
| `figure_line`, `name_line`, `title_line`, `state_word`, `address_label`, `share_figure` | One line that may be cut short: a figure in its tint, a name low or plain, a state in its colour, an address in the code face; a job's share, large |
| `TABLE.mark_row` | A table row's swatch before its name and a glyph at its end: a resin and the one in hand |
| `status_dot`, `file_line` | A dot in a state's tint, a listed printer's; a file's name in the code face, cut short |
| `picker_line`, `eye_square`, `picker_foot` | A line of a picker's open list (a group's dot, its name, its count, room for an eye and a bin); the eye on it; the list's foot that leads elsewhere |
| `numbered_square` | A plate of the strip by its number, lit in the accent while in front |
| `row_mark` | A quiet glyph at a row's end that says more on a click |
| `key_foot` | A palette's keys on a strip under a rule at its foot |
| `search_button` | The bar's way into Find: a sunken box of the glyph, the word and its keys, the glyph alone when compact |
| `bar_pill` | A round tag in the bar ringed in its tint: the update badges |
| `ChipPart`, `paint_chip` | The print chip: three parts of a glyph, what is chosen and a caret, side by side under one ring |
| `RingLook`, `paint_ring`, `ring_badge` | A round status beside the chip: a track, an arc for the share done or spinning, the percent or a glyph in the middle, a count in a disc at its corner |
| `device_row`, `print_picture` | A printer as one row on `raised`, its state word and dot breathing while busy; a print's picture, or the model glyph on `sunken` |
| `paint_layer_track`, `layer_readout` | The layer strip: its rule with the cured area behind it, scale, fill, risk bars and thumbs; the layer in a sunken box to type into, the count and the height, `brief` the box alone |
| `window_frame` | The Settings and Machine and resin windows' frame: title row, list, header, page, action bar, tabs and table |
| `section_tab` | One of the tabs over a form that scroll to its blocks: a pill washed in the accent while its block is in view, a quiet *OFF* after it while switched off |
| `start_title`, `drop_zone_box`, `picture_tile` | The start page's title and lede; the dashed zone a file is dropped on; a tile of a picture over a name, a fetch's `progress_bar` along the picture's foot |
| `Snow`, `Garland` | The start page's snow, in `snow` and `snow_shade`, and its string of `lights` on a `light_wire`: [`snow.md`](snow.md) |

A named number is a `number_row`, its unit inside the box in `text_low`; a box standing under
a `field_label` of its own carries the unit in that label's brackets instead.

### States

Every control is drawn in each state it can be in, and in no other look:

| State | Surface | Ink | Ring |
|---|---|---|---|
| Rest | its own (`raised` button, `sunken` box, none for a quiet or icon button) | `text_high`, a label `text_mid` | `hairline` on a box |
| Hover | one step up the ladder (`hover`) | `text_high` | `line` on a box |
| Pressed | `active`, shrunk to 96 % for `FAST` | unchanged | unchanged |
| Focused | unchanged | unchanged | `focus_ring`: `accent` 1 point and a 3 point `accent_wash` halo |
| On / chosen | `accent_wash` | `accent_soft` | a segment's raised pill takes `line` |
| Picked row | `picked_wash` | `text_high` | none — a picked row never carries a stripe |
| Disabled | unchanged | `text_low`, glyphs at 40 % | none; it states why once per panel |
| Armed | `danger_wash` | `danger`, glyph turned to a question mark | `danger` at 55 % |
| Invalid | unchanged | unchanged | `danger` (`limited_row`) |
| Carried | unchanged | name in `warn`, a reset square beside the box | unchanged |

### Glyphs

`ui::icon` names every glyph after its meaning; one meaning, one glyph, Phosphor regular
from `egui-phosphor` only. A glyph a screen needs and the table lacks is added to both.

| Meaning | `egui_phosphor::regular` |
|---|---|
| Select, Measure | `CURSOR`, `RULER` |
| Repair, Hollow, Drain | `BANDAIDS`, `CIRCLE_DASHED`, `DROP_HALF_BOTTOM` |
| Cut, Relief, Supports, Check | `KNIFE`, `STAMP`, `TREE_STRUCTURE`, `LIST_CHECKS` |
| Print settings, General and the profiles | `SLIDERS_HORIZONTAL`, `SLIDERS` |
| Machine, resin, network, agents | `PRINTER`, `FLASK`, `WIFI_HIGH`, `ROBOT` |
| Model view, model beside layer, layer | `CUBE`, `COLUMNS`, `SQUARE_HALF` |
| Frame, home, grid, see through, as printed, perspective; all plates | `FRAME_CORNERS`, `HOUSE`, `GRID_FOUR`, `CIRCLE_HALF`, `SPARKLE`, `PERSPECTIVE`; `SQUARES_FOUR` |
| Empty plate; the start page's decorations | `CUBE_FOCUS`; `SNOWFLAKE` |
| Duplicate, array, arrange, remove | `COPY`, `GRID_NINE`, `LAYOUT`, `TRASH` |
| Visible, hidden | `EYE`, `EYE_SLASH` |
| Slice, slice to a file, send, start | `STACK`, `DOWNLOAD_SIMPLE`, `PAPER_PLANE_TILT`, `PLAY` |
| Import, export | `DOWNLOAD_SIMPLE`, `UPLOAD_SIMPLE` |
| Reset, look again or rescan | `ARROW_COUNTER_CLOCKWISE`, `ARROWS_CLOCKWISE` |
| Drop to the plate, lay on face, centre | `ALIGN_BOTTOM`, `HAND_POINTING`, `CROSSHAIR` |
| Mirror, mirror a copy, auto-orient and auto drains, fit | `FLIP_HORIZONTAL`, `COPY_SIMPLE`, `MAGIC_WAND`, `ARROWS_OUT` |
| Prepare for print, pause | `SEAL_CHECK`, `PAUSE` |
| Points, planes; supports as tips, as contacts | `LINE_SEGMENT`, `PARALLELOGRAM`; `TRIANGLE`, `PUSH_PIN` |
| Pick, place, paint, shape | `CURSOR`, `PLUS`, `PAINT_BRUSH`, `WRENCH` |
| Texture, text, combine | `CHECKERBOARD`, `TEXT_T`, `UNITE` |
| A cut's line, its parts | `LINE_SEGMENTS`, `PUZZLE_PIECE` |
| Preset, save | `BOOKMARK_SIMPLE`, `FLOPPY_DISK` |
| Leads to another window | `ARROW_UP_RIGHT` |
| Warning, error, information, job, armed | `WARNING`, `WARNING_OCTAGON`, `INFO`, `CIRCLE_NOTCH`, `QUESTION` |
| Find, keys, settings, help | `MAGNIFYING_GLASS`, `KEYBOARD`, `GEAR_SIX`, `QUESTION_MARK` |
| The key sheet's tools, window, pointer | `TOOLBOX`, `APP_WINDOW`, `MOUSE` |
| Zoom | `MAGNIFYING_GLASS_MINUS`, `MAGNIFYING_GLASS_PLUS`, `ARROWS_OUT` |
| New project, recent, test prints | `FILE_PLUS`, `CLOCK_COUNTER_CLOCKWISE`, `TEST_TUBE` |
| Undo, redo, select all, move to plate | `ARROW_U_UP_LEFT`, `ARROW_U_UP_RIGHT`, `SELECTION_ALL`, `ARROW_SQUARE_RIGHT` |
| Appearance, a release's changes, a step not reached | `PALETTE`, `LIST_BULLETS`, `CIRCLE` |
| Move a step up, down, drag it; work a setting out by an expression | `ARROW_UP`, `ARROW_DOWN`, `DOTS_SIX_VERTICAL`, `FUNCTION` |
| A recipe's stop condition, put a name into a condition | `SIGN_OUT`, `BRACKETS_CURLY` |
| A phone's menus, the rest of its bar | `LIST`, `DOTS_THREE` |
| Click, drag, Shift, Option, Command | `MOUSE_LEFT_CLICK`, `HAND_GRABBING`, `ARROW_FAT_UP`, `OPTION`, `COMMAND` |

A glyph stands at one size of `theme::glyph`, named for where it stands: `HELP` 10, `CARET`
11, `MARK` 12, `ASIDE` 13, a row's lead `ROW` 14, in a 26 square `SQUARE` 15, in a button
other than the primary `BUTTON` 16, `FRAMED` 18, in the tool row `RAIL` 19, `LEAD` 20, `TILE`
24, `ZONE` 28, an empty state `EMPTY` 30, `PICTURE` 36. No other size is drawn.

### Accessibility

Every control painted by hand states what it is through `Response::widget_info` — role,
name, and whether it is on — and calls `focus_ring` once it is drawn, so Tab can reach it
and a screen reader can name it. A `number_field` is given its name, since the label beside
it is painted separately. A surface steered only by the pointer senses `Sense::DRAG` or
`Sense::CLICK`, which Tab skips (ADR 0229).

What a block `describe`s is read from the ringed question mark beside its title
(`help_mark`), on hover and in a popup a click holds open; nothing describing a block is
printed in it. A block or a group turned on by one switch carries that switch in its
heading (`section_with_switch`, `subheading_with_switch`) rather than naming it twice. A
tool's action stands at the card's foot with no caption and nothing under it: what it
does, or why it cannot run, is its tooltip (ADR 0230, 0421).

## Layout

Where each part stands and how big it is: [`ui-screens.md`](ui-screens.md); what follows is
how the parts behave. `panels::Window::show` builds the window in a fixed order. Nothing is dockable. Under the
top bar the viewport takes the whole window, and every column is a card floating over it,
as tall as what it holds; see `docs/decisions/0221`.

The top bar is the window's own title bar rather than a band under one: it drags the
window, double-clicks to maximise, and on every platform but macOS draws its own window
buttons; on macOS the system's are moved onto its centre line. Without a system frame the window is resized by its own edges, before any control under them but not by a finger (`window_edges.rs`). See `docs/decisions/0104`
and `0217`. The File, Edit and View menus stand at its left end, on macOS in the system's menu bar (ADR 0522). The chip in the middle of
the window names the machine and the resin, each opening its list, and the layer height
and exposure, which open the print settings. Left of it, once a printer on the network
answers, a ring fills with how far the current printer has got, in the colour of what it
is doing; a press opens that printer's sheet, or with more than one answering a list of
them first. A printer that stops answering leaves the ring until a scan hears it again (`panels/printer_card/ring.rs`, `docs/decisions/0264`). Find, at the right, opens a palette of every
tool, every action of the key table and every model on the plate (`panels/find.rs`,
`docs/decisions/0230`).

The tools are one row over the top of the stage, between the two side cards and 8 from
each, in groups split by a rule: what is picked opens in the inspector, which starts at the
stage's top. A window too narrow drops the names to glyphs in squares, and they return
when it widens (ADR 0382). The `hint_bar` stands under the row's centre, clear of the view cube, while the tool in
hand has something to say about the viewport. The plates are a row of numbered squares at the head of
the models card; a right click on one duplicates,
removes or gathers the selection onto it. The open project's name stands in the
card's Models heading, left of its +. The sheet of keys and the gear stand at the top bar's right end.

A side card past the room it has scrolls its list — the tool's sections, the plate's
models — and keeps its foot in view (`ui::body_and_foot`). Both side cards are dragged by
their inner edge, between a floor and a ceiling; neither folds away. Under the models, standing on the stage's foot, a card of
its own states time, resin, weight and price in a `figure_grid`, the rest under its
`details_fold` — or in Preview the layer's exposure, block, cured area and volume — then the
printer the file goes to, then Slice and send while that printer can take the file, held
while it runs, Start print once the file landed; Slice to a file is the square
beside it, or the primary when nothing can be sent. Every plate at once is in the File menu
and, from two plates holding a model, a square at the row's end (ADR 0348, 0382, 0499).

The layer strip stands the stage's full height at its right edge, in every view, its top
the top of the print. It switches the view — the model, the model beside its layer, the
layer alone, which M steps through and Shift M steps back — reads the layer and its height, and its track moves the cut, with a layer
up over it and a layer down and play under it. The track carries the cured area as a filled
silhouette either side of the rule and a bar across it at each risk, `warn` or `danger`, a
press on which goes to it; a
click on the layer figure opens it for typing, and Enter goes there. The profile and the risks show in the model view too while
the stack is still the plate's. See `docs/decisions/0061` and `0217`.

Everything over the stage is an `egui::Area` anchored to a rectangle by its corner. Between
the side cards stand the view cube and the home view at the top right
(`panels/view_cube.rs`), the view tools at the bottom right beside this plate's card
(`panels/view_column.rs`), and at the bottom centre, clear of the view tools, every notice
in one stack (`panels/stage_notice.rs`, ADR 0263, 0482): every running job with its Cancel, and
nearest the edge the last message. A failure stays
there until it is put away; any other message stands for four seconds. There is no status
line.

The viewport reads the raw pointer rather than its own `Response`, so what is drawn over
it would otherwise orbit the camera as well. None of these cards reports where it is:
whichever egui layer is under the pointer owns it, and the plate is only under the pointer
when that layer is the viewport's own; see `docs/decisions/0193`.

## A small window

A desktop window is never made smaller than 360 by 480 (`theme::WINDOW_MIN_W`, `_H`); one too
small for every card shows [one at a time](ui-screens/narrow.md). At 900 wide both side cards
fit at their floors beside 240 points of stage. In a window narrower than the widths their
edges were dragged to, the two give way in proportion to what each has above its floor and widen
again with the window; the dragged widths are kept (`panels::fit_side_cards`). The tool row at its glyphs alone needs 300 points between the side cards, so their floors at 900 leave it that. The chip cuts the machine's and the resin's names with an
ellipsis, the longer first; under 900 the bar's right end shows its glyphs alone. A window over the plate keeps 24 points from the
window's edge, its list giving way to the page down to 28 % of it. The start page holds as
many tiles to a row as fit at 180, and its drop zone drops its two buttons where they would
cover its words; a click on the zone still asks.

A browser's canvas has no floor, so no panel may ask egui for a negative size: a room is
clamped at zero where it is worked out. `app/small_window.rs` draws every screen from one
point square up past the floor.

## The Settings and Machine and resin windows, and the start page

**Settings** and **Machine and resin** are modals over the plate, both drawn in one frame
(`panels/settings/frame.rs`): a title row, a list down the left, and beside it a header,
what the page shows and an action bar along its foot. A set of profiles is a table — words
from the left, figures flush right — with a row's actions in the bar, and the form of the
one being edited takes the table's place. A form is blocks: a title in a column of its own,
the fields beside it, a hairline under them, and the title over its fields where the form
is too narrow for both. Settings lists its pages down the left; Machine and resin lists the
machines and gives the picked one tabs. A question or a calculator over either is a modal of
its own, and Esc takes it down before the window.

Until the first model, project or sliced file arrives, or a tool is picked, everything under
the top bar is the **start page** instead, unless General turns it off: a drop zone, and under
it a shelf of pictured tiles showing either the files opened lately or the resin test prints
drawn in code, switched by the card beside the zone. See `docs/decisions/0052`, `0220`, `0232`, `0233`, `0234`.

## Modes and tools

`workspace::Mode` is Prepare or Preview: the editing half of the application and the
reading half, switched from the layer strip's views. Entering Preview cuts the plate into
layers if the stack is stale or missing. Both modes carry the layer strip and cut at one
height: a switch into Preview parks on
the layer nearest where Prepare was cut, and a switch back cuts Prepare at the layer shown.

`workspace::Tool` is what a click in the viewport does and what the inspector shows, in
every view. `Tool::RAIL` groups nine of them as Place, Modify and Finish; the
print settings are a form the top bar opens. The first, `Tool::Position`, is named Select on
the rail: it picks, and carries the gizmo and the transform fields. See `docs/decisions/0218`.
A Global | Local pair over its fields sets whose axes the handles, the ±45° turns and the
Size column follow; in Global a size is what the model measures on the plate, and typing one
grows all three in proportion, since a stretch along the plate's axis would shear a turned
model. Move, the angles and Ratio read the same either way.

A click on a model that is not picked only picks it, whichever tool is in hand: the tool
works on what is picked, so aiming it somewhere else is its own click (ADR 0193).

The inspector shows the open tool and nothing else: a heading with its one fact, its
sections, and its action pinned to the foot; see `docs/decisions/0105` and `0218`. A
control the window cannot do yet is not drawn. The plate's row of actions — duplicate, array, arrange, remove — is the plate's and not a
tool's. The machine, the resin, the output format and every value a tool panel holds are
remembered in `preferences.json` beside the user's profile directory, and each of those
values answers undo; see `docs/decisions/0192`.
