# 0515. A page sends to a version 3 board through the browser's permission

- **Status:** Accepted
- **Date:** 2026-12-22

## Context

ADR 0182 left the browser build downloading its files, because a page could not be sure of an
upload whose answer it might not read. Two things have changed. A phone or a tablet has no
other way to the printer, so the download means a stick. And Chromium now has one permission,
`local-network`, that lets an `https` page open `ws://` and `http://` to a private address
once the user agrees.

What a page isolated for threads gets was measured in Chromium 156, against a stand-in board
serving the socket and the upload without CORS headers:

| | Page's thread | Worker |
|---|---|---|
| WebSocket | works | works |
| `POST` of a form | arrives whole; its answer is an error unless the board sends CORS headers | refused before it leaves |

A refused permission, a board switched off and an answer kept from the page all look alike to
`fetch`. A page also has no UDP, which is how a board says who it is. PrusaLink's login header
needs a preflight no machine answers, and a version 1 board connects to a server a page cannot
be.

## Decision

`net-sdcp` gets a second carrier under the same `Control` and `push`: `carrier/desk.rs` on
sockets, `carrier/browser.rs` on `web-sys`, chosen by target. Errands stay on workers and
blocking; the page's thread owns each socket and request, and answers over a channel. The front
end names the way to the page's thread once, by `run_on_page_by`.

- **Who a board is** comes over the socket: `introduce` asks for its attributes addressed to
  nobody, and again by name once any report has named it.
- **Whether a file landed** is asked of the board, never assumed: it goes up under a name the
  board does not hold, and it is sent only once command `258` lists it.
- **The browser is made to ask only by a press.** The window looks for printers by itself only
  where the permission is already granted.
- **Where the browser has no such permission** the file is downloaded as before.

This supersedes the browser part of ADR 0182. `printer-link` and what it holds stay.

## Consequences

Chrome and Edge, on a computer and on Android, send, start, watch and control. Safari and
Firefox do not, and take it up without a change here the day they answer the same query. The
page's host must allow `connect-src http: ws:`; the site's policy did not.

A second send of one name lands as `cube-2.goo`, and old files stay on the printer until its
owner clears them. The picture of a print shows only if the board sends CORS headers. Reopen
this if a board does: with every answer read, the name need not change.

## Alternatives considered

### `Cross-Origin-Embedder-Policy: credentialless`

An answer to a `no-cors` request then reads as delivered, though not what it says. It lost
because Safari takes only `require-corp`, and a delivered packet is still not a kept file.

### A socket on the worker

One hop fewer, but its events reach a worker only between tasks, so `Control` would have to
become asynchronous on both targets, and the upload has to go through the page regardless.

### A relay in the user's network

It would serve every browser. It is a program to install beside the printer, which is what a
page is there to avoid.

### The option that won, and what it costs

A second transport to keep, tested by hand and in a browser rather than by `cargo test`, and a
listing taken as proof where a desk reads an answer.
