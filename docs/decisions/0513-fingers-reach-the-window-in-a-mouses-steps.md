# 0513. Fingers reach the window in a mouse's steps, and two of them move the view

- **Status:** Proposed
- **Date:** 2026-12-22

## Context

The browser build runs on tablets, where the window read a finger as a left button and nothing
more. Two fingers turned the camera, so there was no way to slide or zoom the view. A finger
presses in the frame it arrives and is gone in the frame it lifts. The window relies on a
cursor being there before the press and at the release: the move and turn handles take a press
only once they know the cursor is over them, and a click acts at the cursor.

## Decision

- Before egui sees a frame's input, a finger's pointer events are spread over frames: over the
  thing for two, then the press. A release never waits, for a browser opens a keyboard or a
  file picker only from inside the event that lifted the finger; gone is a frame of its own.
  A mouse's events pass untouched.
- A browser reports a finger twice, as a pointer and as a touch. The page holds back the
  pointer's press, which would run a frame before the window can tell it from a mouse's, and of
  two presses or two releases the window takes the first.
- One finger is the left button. Two or more pan by the movement of their middle and zoom by
  how they spread, towards what lies between them, in the 3D view and in the layer view.
- A second finger turns an orbit or a brush stroke under way into that gesture. It never takes
  one begun on a panel or a handle, and nothing turns or clicks until every finger is up.
- Once a finger has touched the window the handles are drawn twice as thick, which widens where
  they are taken.
- A press held for 0.5 s reads the control's tooltip and does not press it; the tooltip stays
  1.5 s after the finger lifts, the pointer being told gone only then.
- Where the browser's main pointer is a finger no key is named, until a key of a real keyboard
  is pressed. One typed into a box is taken for the screen's own unless it is a chord.
- What a tool does with Shift, Alt, Cmd, Esc, Enter or Backspace is a chip on the hint bar: held
  until tapped again or the tool no longer has it, or pressed once. It reaches the tools as the
  key itself, so none of them knows of it.
- It is one path on every platform, so touch screens at the desk have it too.

## Consequences

Every tool that reads the cursor works by finger without knowing of it. A press lands two
frames late, about 30 ms. A brush may leave one dab before the second finger comes down. A
hint that asks for a key has to name its chip.

## Alternatives considered

### Teach each tool to read touches

No delay, but the handles belong to a library that reads egui's pointer, and some ten tools
read the cursor at the press or the release.

### Have a second finger zoom and keep panning on a button

Fewer gestures to tell apart, but every other touch application slides with two fingers.

### A gesture for each key, such as a second finger held down

Nothing on the screen, and nothing to tell anyone it is there; two fingers already move the view.

### A row of Shift, Alt and Cmd on the screen

One control for every tool, but it asks the user to know what each key does in each.

### The option that won, and what it costs

The delay, and a rule about frames that anything reading raw events before egui has to know.
