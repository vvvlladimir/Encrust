# Working in the window

Part of [what Encrust can do](../features.md).

- **Find (⌘K):** search every tool, action and model on the plate by name, found under
  those three headings.
- **macOS menu bar:** File, Edit, View, Window and Help are the system's own menus: Help
  searches them, and System Settings → Keyboard → Keyboard Shortcuts → App Shortcuts gives an
  item other keys, in place of Encrust's (its tooltips keep showing its own). While
  a sheet or Settings turns the item off they do nothing, and only Encrust's own keys work. A
  picked item brings back a window that is minimised, covered or on another desktop.
- **Closing a window over the plate on Apple devices:** on a Mac, and in a browser on a Mac,
  an iPad or an iPhone, Settings, Keyboard shortcuts and the other windows over the plate close
  by a red dot at the left of their title, as the system's own windows do; elsewhere by the
  cross at the right. Esc and a click outside close them as before.
- **macOS menu Encrust:** About Encrust shows the version that runs, also after an update.
  Settings… and Check for Updates… open Settings, the second on Updates while it looks.
  Services, Hide, Show All and Quit work as in any Mac app, in the window's language.
- **Quitting on macOS**, from that menu, the Dock or by logging out, asks about models that are
  not saved as closing the window does. The question calls off a log-out or restart, which
  is then asked for again; with nothing to save Encrust quits at once.
  A project still being written calls it off too, without a question, and Encrust closes once
  the file is on disk.
- **Tool row:** sits centred at the top of the stage between the inspector and the models,
  no wider than its tools need, each tool's name under its icon while there is room, icons alone when there is not. Drag
  the inspector's edge to set its width; double-click it to go back to the default. The
  plate column's edge resets the same way. A width dragged before this row moved is
  forgotten once.
- **Tool icons** show a knife for Cut, a stamp above its impression for Relief
  and two cross-braced posts for Supports, and the tool in hand is filled in. The projection button shows a cube in the
  current camera mode. Press it to switch between Perspective and Orthographic.
- **At any size:** the window can be resized by dragging any edge or corner (on Windows and Linux with a mouse, not a finger), snapped to a half, a third or a quarter of the screen, or
  made as small as a phone's, 360 × 480 points, and lays itself out for the room it has.
- **On a tablet held upright**, or in any window under 900 points wide or 560 tall, the model has
  the whole window: a tool pressed opens its settings over it, pressed again or closed by the cross
  they go. Models at the right end of the tool row opens the plates and the models. The plate's
  time and resin, Prepare for print and Slice stay across the foot; press the figures for the
  rest of them. Wider again, the window is as it was.
- **On a phone**, or in a window under 500 points wide, the tools lie along the foot, swiped, dragged or scrolled sideways for the rest, and a tool's settings
  come up over them as a sheet: draw it by its head to make it taller or put it away. Models at
  the top left opens the models the same way. The menus are behind the button at the top left,
  the printer and the resin on one chip, and Find, Settings and Redo behind the dots. On its
  side, the settings stand beside the model, and the models over the plate's figures. Settings
  and Machine and resin fill the screen, the list first or the page, with an arrow back.
- **Keyboard:** digits 1 to 9 pick the tools of the row in order, each shown on its tool while
  the pointer is on the row, H hides the picked models, or shows them again once every one
  of them is hidden, Shift+H shows every model on the plate being edited, Alt+H (`⌥H` on a Mac)
  or Home goes back to the home view, there is a shortcut sheet, Tab walks every control, and every
  control has a name for screen readers.
- **Your own keys:** in Keyboard shortcuts click a key, press the combination (press again
  to correct it) and Done, or `+` to give an action a second; Esc leaves it as it was. A key another action holds asks before it moves; the arrow puts an
  action's keys back, Reset every key all of them. Menus, tooltips and Find follow at once,
  and the keys are remembered between runs.
- **Undo and redo** across the plate and the settings forms. A run that lands its result
  after an undo is a new edit, so what could be redone before it can no longer be.
- Tool values are remembered between runs, and so is how each panel was left: which
  sections are folded, which tab is open, what a click places, and what Measure snaps to.
  A panel left unopened for twenty runs opens as it ships.
  A setting this version cannot read goes back to its default and the others stay; the file
  as it was is kept beside `preferences.json` as `preferences.unread.json`.
- **Updates:** checks once a day (can be turned off), downloads, verifies the signature and
  installs only when you press it. A release found is announced once by a notice and kept
  as a pill in the top bar; its sheet and the Updates page say when the release went out
  and how big its download is; the sheet lists every change, and shows the download's amount,
  time left and steps, with Cancel while it downloads. You can skip a version. A copy from
  the Microsoft Store is updated by the Store instead: it says when the Store has a new
  version, and its button opens Encrust in the Store app to update. On macOS, and where
  the Windows installer put it, an update brings the whole app, the file types it opens
  included; a copy an earlier version updated in part is offered the version it runs once more,
  to complete it. Opened from the `.dmg` or straight from Downloads on macOS, Encrust asks to be
  moved to Applications before it updates. On Windows the installer finishes the update as Encrust closes, and asks for
  any other Encrust window to be closed first. On Linux an `.AppImage` is replaced by the new one
  where it lies, and a `.deb` is installed over the old one once you enter your password.
- **Find a setting** at the top of Settings narrows its pages as you type (`⌘F`).
- **Recovery:** while a plate holds models that are not saved, a copy of it is kept every two
  minutes. If Encrust ends without closing — a crash, a forced quit, the power going — the
  next start offers the copy over the empty plate, saying how long ago it was taken: Restore
  opens it as it was, still unsaved and under its project's name, and the cross, pressed
  twice, throws it away. Closing the window, saved or not, deletes the copy; several windows
  each keep their own. Turned off in Settings → General. Not in the browser.
- **Bug report:** builds a Markdown report (what happened, how to reproduce it, the
  settings you changed, profiles) and gives it to you to copy, save or carry into a new
  GitHub issue, filled in when it fits and on your clipboard to paste when it does not.
  Encrust never sends it itself, and network addresses are removed from it. After the
  window closes on an error, the next start opens the report with that error already in it
  (not in the browser).
- Choose where sliced files are saved and whether the window opens on the start page.
- **Remember the window size** in Settings → General: the next start opens the window as large
  as it was left, maximised if it was. Off by default; the position is not kept, and the
  browser sizes its own window.
- **File name** in Settings → General: a template a sliced file is named by, saved or sent
  to the printer — `{model}`, `{ext}` (the model's file type), `{printer}`, `{resin}`, `{layer}` (µm), `{plate}`, `{date}`,
  `{time}` — with the name it makes now shown under it; `encrust batch --name` takes the same.
  Slicing every plate at once fills it for each plate, its own number and first model; a name
  typed over the proposal is kept for all, each plate's name after it.
- **Reduce motion** in Settings → Appearance stops every animation in the window.
- **Winter on the start page:** in December and January, where winters are snowy by the
  computer's time zone, snow falls and settles on the tiles. Drag it to roll a snowball, and
  carry, stack or throw the ball; one that lands hard breaks back into snow. What lies there
  stays until the page is left. From 20 December to 8 January a string of lights hangs under
  the top bar, everywhere. The snowflake at the bottom right turns both off, and stays so.
- **Interface size** in Settings → Appearance draws text, panels and buttons from 75 to 200 %
  of the system's size, kept between runs; `⌘ =` / `Ctrl =` and `⌘ -` / `Ctrl -` step it from
  anywhere, a text box too, `⌘ 0` / `Ctrl 0` returns to 100 %. A screen too small for the window at a size
  holds it at the largest that fits, and says so.
- **Appearance** in Settings → Appearance: Light, Dark, or System, which follows the computer's own light or dark setting as it changes — on macOS, Windows and in a browser; on Linux where the desktop reports it, otherwise dark.
- **Hint bar:** while a tool does something with the pointer in the viewport — Measure,
  Hollow, Drain, Relief's text and brush, Supports' pick, place and area, Repair's faces and
  edges, Cut's part mark — a pill under the tool row names the keys and what each does,
  every one a click or a drag with its modifier. In a narrow window only the keys show, as
  icons, at the tool row's left, each saying what it does under the pointer. On a tablet held
  upright it stands at the left edge, or beside the open tool's settings.
- **Without a keyboard**, on a tablet or a phone, buttons on the hint bar stand for the keys: turn
  on Remove, Steps, Several or Surface and a tap or a drag does that until you tap the button
  again, a line beside it saying what; Clear, Close and Take back act at once. The question mark
  says what a plain tap does. On a phone they stand at the foot, over the settings.
  Hold a finger on any button to read what it is.
  Shortcuts are named nowhere until you press a key of a connected keyboard.
- **Numbers by touch:** tap a box to type, or swipe it left or right to change it, the figure shown
  over your finger. Swiping up or down scrolls the settings and changes nothing.
- With nothing on the plate the models card says so and offers Open a model; the stage
  stays clear.
- A model's row leaves off its file's extension. A piece cut or drilled from a model says
  what it is after the name, in a grey tinted by its kind — *Upper*, *Dowel 1*, *Plug 2* —
  and a long name is cut short before that is.
- **Check:** Previous and Next step through every issue, the plate's first, and go round; each
  kind of issue has its own card with what fixes it; the plate card gives the plate's time,
  resin, weight and price.
- The support group picker lists what stands on the plate, then the profiles holding
  nothing, then *Edit the profiles*.
- Hollow and Drain keep named settings as Supports does: a picker that marks `· edited`,
  Save over the one in use or as a new one, and a bin that asks before it deletes. In
  Settings a preset is renamed by a double click on its name, and a link opens its tool.
- A bin asks before it removes: the first press arms it for 3 s, the second removes; Esc or a
  click elsewhere puts it back. Deleting a profile, a preset or a machine, taking a resin off
  a machine and stopping a print ask the same way, the cost read on hover; none opens a
  dialog.
- **Language:** the window follows the system's or the browser's first language, or the one
  you pick in Settings → Appearance. A system language with no translation shows the window in
  English, and Settings says so. English, Brazilian Portuguese, Russian and Simplified
  Chinese are complete; a message a translation lacks shows in English. In a browser Chinese
  appears once its typeface has been fetched. The test prints keep English file names in
  every language. The command line stays English.
