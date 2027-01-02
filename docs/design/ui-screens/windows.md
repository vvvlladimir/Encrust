# Windows over the plate

Part of [the screens](../ui-screens.md): every window that opens over the plate, its size and
what it holds.

A window is on `panel` with a 12 radius and a `line` ring, over a scrim of the stage at
62 %, at most 1080 by 720 and 24 from the window's edge; its title row is 48 — glyph, name,
close. In the Mac app out of full screen it is laid out under the top bar's 44, where the
system's own window buttons stand (`keep_clear_of_system_buttons`), on a phone's width too.
On an Apple device (`os().is_mac()`: the Mac app, and the browser on a Mac, an iPad or an
iPhone) the close is a red dot 12 across at the row's left end, 20 wide to press and 8
before the glyph, ahead of a page's way back: drawn in Apple's colours, as these windows are
painted inside Encrust's own and have no system button to show. It greys while the window is
not in front and shows its cross on hover, under focus or under a finger.

**Settings** and **Machine and resin** share one frame: a list 260 wide on `base` down the
left, beside it a page header (title 17, a muted second name, and tabs or actions at the
right), the page, and a bar 56 tall on `base` along its foot with the row's actions left
and the one that applies right.

- *Settings* lists, under *Find a setting* (`⌘F`, narrowing the pages by name and by the
  settings they hold), Tool profiles (Supports, Hollow, Drain, Recipes, each with its count),
  Application (Appearance, General, Updates, an accent `1` while a release waits) and Help
  (Keyboard shortcuts ↗) under 10.5 capital group names, and Machine and resin ↗ at the foot.
- *Appearance*: Theme as three `theme_card`s, System (both halves, *Now light* or *Now
  dark*), Light, Dark, the hint under them; Language; Interface size, a dropdown of the
  steps in percent, *This screen is too small for a larger window, so it is shown at 150%*
  under it when capped, the keys behind the question mark; Motion. *General*: Start (the start page
  switch, its hint, then *Remember the window size*), Viewport,
  Recovery (a switch and its hint), Sliced files, File name and Profiles, each folder a read-only path box (`~` for home) with its button
  beside it and a hint under; File name an editable box in code type, the reset arrow beside
  it once it differs from `{model}`, *Now saved as …* under it, an unknown `{tag}` named
  under that, the placeholders behind the question mark. Browser: Start, Viewport, File name. *Updates*, its title followed by *This is 0.6.0* in `text_low`:
  Release found, a `boxed` box with the New pill, the version, three changes, *And N more*,
  then Download and install (accent), Every change (opens the sheet), Skip this version;
  Looking, the daily switch, *Last looked …* with Check now at its right.
- A set of profiles is a `table`: words left, figures right (`text_mid`), group rows in
  `text_low`, the picked row washed with a 2-point accent mark at its left edge and its
  figures in `text_high`. The bar: Edit, Duplicate, Export, Delete (`confirm_button`).
- *Hollow* and *Drain*: the table alone, a double click turning a name into a `sunken` box
  over 60 % of its column (Enter or a click elsewhere renames), and under it at the right
  *Open the Hollow tool* ↗ (or Drain). The bar: Export, Delete.
- *Recipes*: the `table` of every recipe, the built-in ones first — name, *Type* (Built-in,
  Yours, or Has errors for one of yours that no longer reads or passes its check, why it
  does not as a `hint` under the table once picked) and the steps it takes — Import and
  *New recipe*, which keeps one of no steps and opens it, in the header. The bar: Edit (a double click too), Duplicate, Export, Delete (`confirm_button`,
  off with why for a built-in one). The form, under the trail *Recipes › Busts* (*Built-in*
  after a built-in one's name): a built-in one is read under a `notice` saying to duplicate
  it, every field off but its steps' folds. Blocks: *Recipe* (Name, the variables as a code-face name box, its
  figure and a bin a row, *Add a variable*), then the steps as a `chain_step` each on a rail:
  the number in a 22 disc on the rail, the grip, the kind's glyph, *Orientation*, and while
  folded, in `text_low` after it, *When …*, *Skipped if it fails*, *2 settings changed*, *1 rule*
  (*Switched off* alone for a step off; in `danger`, the disc ringed so, while it does not
  read); at the right its question mark — what that kind of step does, how a step runs and
  how a condition is written — its switch and the caret, and before the question mark move
up and move down, each off at its end. A press on the heading unfolds it,
  every step folded at first and each fold kept; one that does not read stands open. Open,
  the heading carries the bin before move up, the disc, filled over the rail so the rail stops at its ring,
  washed in `accent_wash` and ringed in `accent`; under it
  *When* as a `condition_row` (*Always* while empty), *On failure* Stop / Skip, its settings by kind — a setting left out its
  name and *Default* with a + to set it; one set its field (`number_row` with the unit its key
  names, `switch`, a `dropdown` of its words by what each means, the file's word at the row's right, `text_row`, points as rows of three fields and
  a bin) with the reset arrow back to the default and, for a number or a switch, the
  expression glyph trading it for a `condition_row` —, a gate's *Stop if* and *Message*, a
  pause's *Message*, a check's *Add supports to islands found* switch with *While* and *Max attempts*
  `nested` under it, then *Rules*: each rule `nested`, its *When* and settings and *Remove
  the rule*, and *Add a rule*; why the recipe does not run as a `field_error` at the top of
  the step it names, else a `danger` `notice` over the steps. A step dragged by its grip
  stands at 35 % while a card of its glyph and name follows the pointer, the page scrolling
  near its edges, and the seam it would land at is an accent line from the rail with a dot
  on it. Before, between and after the steps a `chain_seam`, 30 tall, a + on the rail, its
  list every kind, the one chosen added there and open; none while a step is dragged.
  *The recipe has no steps yet.* as a `hint` over the lone + while there are none. Every
  condition's list offers, under *The model*, *After a check*, *Your variables* and
  *Functions*, each name by what it means with its unit, the name at the right. Save at the bar's right is the accent only while there are unsaved edits
  that pass the check, its why on hover otherwise; leaving with unsaved edits asks as a
  profile's form does.
- A profile's form is blocks one under another. Its header: the way back, the trail
  *Supports › Heavy* (an automatic profile's kind, *Automatic sizing*, after the name),
  Reset to defaults at the right; Save at the bar's right, in the accent while anything is
  unsaved, Duplicate and Export greyed until then. Leaving with unsaved edits asks *Save the
  changes to Heavy?* over Save (accent), Discard and Cancel. Under it a 52 band of
  `section_tab`s, one a block, *OFF* after a block switched off; a press scrolls to the block
  and the one at the top of the view is lit. A support profile's blocks run Profile, Top,
  Pillar, Bottom, Small pillar, Branching, Grid, Raft, Cross bracing, Automatic, an automatic
  profile's Placing supports (its island areas under it), Sizes, Steps, Steadying; a switched
  block carries its switch beside its title and, while off, one line of what stands instead.
  Cross bracing: its presets, *Fine-tune* trading them for every number, then the buttress.
  An automatic profile's name is shown, not typed. A 180 title column, the title wrapping in it, beside at most 460 of fields, a hairline under each. A text row's name stands in a 150 column so
  every box starts on one line; every box ends on the block's right edge, and a figure
  worked out from them (*19.00 × 24.00 µm a pixel*) is a `field_note` flush with it. See Appearance and General above.
- *Machine and resin* lists the machines (search, then two-line rows with a network glyph and
  a tick on the one in use, Add a machine with import and a delete `bin_button` at the
  foot) and gives the picked one tabs: Resins (filter chips, Import, Add a resin, a table,
  *Take off this machine* as a `confirm_button`, *Use this resin*; a resin's form names its
  colour and opacity in one `colour_field`, its Motion as a group per move (lift, retract, then the bottom layers'), Distance and Speed named once over its columns, each stretch a `limited_pair_row` named by where the plate is, a second stretch's speed greyed out at 0 mm, the bottom retract's first distance a figure; on a printer with one speed the groups go unnamed, each row named by its move, and Compensation as `group_columns`), Machine (blocks:
  Machine, Display with the pixel size right-aligned under its fields and Mirror (Normal (LCD), Mirrored (LCD), DLP projector; what it does behind the question mark), Build volume) and
  Network (protocol, printers as rows with their live state, add by address, the ones found
  nearby as dashed rows with Add; in a browser that reaches printers one block: the rows, add
  by address, Scan again once a printer is listed, what the last scan could not do, how a page
  finds a printer behind the question mark, and for PrusaLink a line saying to use the desktop
  app; in any other, one line that the file is downloaded).
- With no machine yet the page is the library: a search over every machine, Import a
  profile and Custom printer at its right, and makers as 4-column tiles of glyph, name and
  count; a maker opened shows its models under a way back to every brand.

**Printer sheet**, 700 by 640: under its title the model, address and firmware; the plate's
picture beside the state (its word in the state's colour, the file, the percent at 22, a 6
point bar, layer and time left), Pause and Stop (`confirm_button`), light source and film
readings; the camera's address with copy and its switch; Recent prints three to a row, each
a 60 tall tile on `panel` of a 44 picture beside the file and its outcome in `ok`, `warn` or
`danger`.

**Send plates**, 640 wide, opened by *Send all N plates*: its head (the network glyph,
*Send plates*), then a row a plate holding a model, on `raised` ringed in `hairline`, 8
apart and scrolling past five: a `switch` named by the plate and how many models it holds,
and under it three `dropdown`s sharing the row — the printer (its glyph; the user's
machines), the resin (the bottle; the resins set up on that printer) and where it goes (a dot
in that printer's state; each machine its profile lists with its state at the right, and
*First free*). A plate whose printer takes no files over the network has its switch off and
held and *No network* in the last box; why a plate switched on cannot go now stands under its
row in `warn`. A printer, resin or machine picked is one undo step; the plates switched off
last while the sheet is open. The foot: how many plates go to how many printers in
`text_low` at the left; Cancel (quiet) and *Send N plates* (the primary, 200 wide, off with
why on hover) at the right. Esc closes it.

**Find**, 500 wide, 70 from the stage's top over a 40 % scrim: a 48 tall field over a
hairline, results grouped under capital names as Tools, Actions, Models with their keys,
the lit row on `picked_wash`, Esc as a keycap at the field's right, and a strip over a
hairline at its foot with the keys to move and open (`key_row`).

**Report a problem**, 560 wide: its head; the line that nothing is sent; a `notice` when
there is something to say — `warn` *Encrust closed because of an error last time* after a
crash, `ok` *The report is on your clipboard* once the issue form was opened; the two
questions as 72 tall `text_area`s; *Add to the report* (three `switch`es) as a `section`;
*The report* under a `heading`, the whole of it in a `text_block`, the body scrolling; the
foot Save it as a file (quiet) left, Copy the report and Open an issue (accent, ↗) right.
Closing the sheet drops the crash it was opened on.

**Update**, 640 wide, carries a release through: its head, then a `release_hero` (*Encrust
0.15.0* over *0.14.2 → 0.15.0*) with Release page ↗ at the
right; the changes scrolling, a `tag_label` over each group (New in `ok`, Better in the
accent, Fixed plain) and a `bullet` per change; the foot Skip this version left, Later and
Download and install right, why it is off on a line above them. Downloading, the foot turns to *Downloading · 12.4 of 38 MB*
and *about 6 s left* over the bar, the three `steps` (Download, Check the signature,
Install) and Cancel while it downloads; closing the sheet keeps it going, the pill in the
top bar showing the percent. A release found is said once a version by a notice at the
stage's foot (*Encrust 0.15.0 is out*, its first change and how many more, What is new,
the cross leaving the pill).

**Keyboard shortcuts** shares the Settings frame. The list: *Find a key* (`⌘F`, narrowing
the rows by name), All keys, then Keyboard (Tools, The plate, The view, The layers, Files,
The window) and Pointer (Mouse and trackpad), each with its count. The page: its name, *N
changed* in `text_low` after it, then `binding_row`s, under a `group_name` each group on
All keys. A key recording shows the chord pressed last, or the modifiers held, then Done
(accent once a chord was pressed). Done is answered under its row, if another action holds
the chord, by a warn `notice` (*⌘D already does Duplicate*) over Replace (accent) and Cancel. The bar:
Reset every key (`confirm_button`), and while a key records `Esc` Stop without keeping it.
