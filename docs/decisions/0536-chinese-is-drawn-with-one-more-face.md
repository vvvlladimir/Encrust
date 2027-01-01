# 0536. Chinese is drawn with one more face, which a page fetches when it needs it

- **Status:** Accepted
- **Date:** 2027-01-01

## Context

The window gains a Simplified Chinese catalogue (ADR 0300). The faces of ADR 0216 cover Latin
and Cyrillic, so every Chinese character drew as a box, in the catalogue and in a file's name
alike. A Chinese face has some 30 000 glyphs and is about 8 MB a weight; the Latin ones are
0.2 MB each. The desktop window must look the same with nothing installed and no network. The
browser's module is already a 10 MB download (ADR 0511) for every visitor, whatever they read.

## Decision

`assets/fonts/` gains IBM Plex Sans SC Regular, unmodified, under the same SIL OFL 1.1
terms as the other Plex faces. It is the last fallback of every family, so Latin text keeps its face.

- The desktop window compiles it in, whatever the language, so a Chinese file name reads in an
  English window too.
- `cargo xtask web` puts it beside the page. A window to be written in Chinese fetches it once
  and is in English until it arrives, or for good if it cannot be had. The service worker keeps
  it after that, so the language works offline.

`zh` is matched by its primary subtag like every language, so a system in Traditional Chinese
gets Simplified, and English is one choice away in Settings.

## Consequences

The desktop binary grows by 8.4 MB. Medium and SemiBold Chinese text is drawn in Regular. Other
visitors of the page download nothing more; a Chinese file name there shows boxes in another
language. Reopen if a Traditional catalogue arrives, whose shapes differ, or if the binary's
size becomes a complaint.

## Alternatives considered

### A subset of the characters the catalogue uses

A few hundred kilobytes. Rejected: a file, model or printer named in Chinese would still be boxes, and
every new string could need a new subset. The OFL also reserves the name "Plex", so a changed
file must be renamed.

### Noto Sans SC

The same size and licence, and it covers every character. Rejected: a second design beside Plex.
The few signs Plex Sans SC lacks, such as `²` and `µ`, are in Plex Sans.

### The system's own Chinese face

No bytes at all. Rejected: each system keeps another face in another place, a page cannot read
one, and ADR 0216 keeps the window the same everywhere.

### One weight compiled in, and what it costs

Every desktop user carries 8.4 MB most never see, and headings lose their weight in Chinese.
