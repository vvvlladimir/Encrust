# The browser build

Two things run in a page. `encrust-web` is the whole window, on threads (ADR 0181).
`web-engine` is the pipeline alone, a `.encrust` project in and a sliced file out, on one
thread with no file system and no clock (ADR 0177). This page is how each is built, run and
measured.

## The window

```sh
rustup toolchain install nightly --component rust-src
rustup target add wasm32-unknown-unknown --toolchain nightly
cargo install wasm-bindgen-cli --version <the wasm-bindgen in Cargo.lock> --locked
cargo xtask web            # into target/web/dist; --no-opt skips wasm-opt, --check only compiles
```

Threads in wasm rebuild the standard library with atomics, which only nightly does; the
flags are in `crates/xtask/src/web.rs` and build into `target/web/` so that they never
touch the stable builds. Serve `target/web/dist` with `Cross-Origin-Opener-Policy:
same-origin` and `Cross-Origin-Embedder-Policy: require-corp`; `_headers` says so to a host
that reads it, with `Cache-Control: no-cache` on everything, because a file keeps its name
from one build to the next.

### Publishing and working offline

The page always registers `sw.js` (ADR 0183). It adds the two headers to every response of
its origin, so a host that cannot send them still gets an isolated page: on a page that is
not isolated the script waits for the worker to be active and reloads once, and where even
that fails it says what the host must send. It also keeps every file of the build in a
cache named for the build, which `cargo xtask web` writes in as the version and a hash of
the files, with their list, so the window opens offline after the first visit. The module
is the exception: the page downloads it once, showing its progress against the size
`xtask` writes into the page, and puts it into that cache itself (ADR 0399). So is the Chinese typeface, `IBMPlexSansSC-Regular.ttf`:
a window written in Chinese fetches it, and the worker keeps it from then on (ADR 0536).

The host takes no file over 25 MiB, so `xtask` cuts the module into parts of 20 MiB, as many
as it needs: `encrust_web_bg.wasm`, `encrust_web_bg.1.wasm` and so on. The page fetches them
together and compiles them as one stream (ADR 0511). No part but the whole is a valid module.

A new build installs in the background. Before it imports anything, a starting page asks it
to take over, and it does if that page is the build's only tab, so one reload opens it. It
never takes over a running page: that page's threads import the module script as they
start, and the new script over the old memory would not run. With a second tab open, the
new build waits until the old tabs close. Only the first worker takes the page at once,
which is what isolates it. `manifest.webmanifest` and the icons
under `icons/` make the page installable. The top bar, or View in a narrow window, carries a Source link to the tag
the build was made from, which the AGPL asks of a program served over a network.

Each release carries the build as `encrust-web.tar.gz` (the `web` job in `release.yml`, on a
pinned nightly), outside the update feed. Publishing the release makes `notify-site.yml` tell
the site repository, which pins it in `src/data/web-app.json` and serves it at
`encrust.app/app/run/`; the site checks daily as well. The site moves this `_headers` under
that prefix and replaces its own Content-Security-Policy there with one allowing
`'wasm-unsafe-eval'` and the page's inline script, whose hash it takes from each build. A
build sends to printers only under a policy with `connect-src 'self' http: ws:`. A
build that needs anything more from the page's policy (another origin, `blob:` workers) needs
that script changed first: `scripts/web-app.mjs` in the site repository.

To fix the site alone, run `release.yml` by hand on the live release's tag with only *web*
ticked and `web_ref` naming the fixed commit or `main`: it replaces that release's
`encrust-web.tar.gz`, and the site's sync pins it by its new checksum.

### How it runs

- **Threads.** `web/thread.js` is both the page's way to start a worker and the worker:
  it imports the module's script, starts it on the shared memory with a 2 MiB stack, takes
  one task off the Rust channel in `web/thread.rs`, runs it and frees its stack. Only the
  page starts workers: Chromium starts a worker's child only once that worker returns to
  its event loop, which one blocked building a pool never does. The first job builds
  rayon's global pool; the page's thread is a pool of one with `use_current_thread`, so
  nothing it runs in parallel ever waits. Each worker's script has an address of its own, or
  WebKit starts all but the first outside the service worker and none of them runs offline.
- **Memory.** The page makes the shared memory and hands it to the module, at a
  limit of 4 GiB. Refused, it goes once through `fresh.html`, which `sw.js` answers and which
  gives the tab a new process, then takes the first of 4, 2, 1 and 0.5 GiB it is granted
  (ADR 0512). The window is told the limit and counts what is in use (`web/memory.rs`), so a
  slice draws no more layers at once than fit, and one that would not fit is held back behind
  a notice; the background check keeps to the same room (ADR 0516, [slice-memory.md](slice-memory.md)).
- **Starting.** The page names the stage it is in: *Loading* the module, *Preparing* it, which
  is compiling, and *Starting the graphics*, which is the GPU and the window. A stage that
  stands for 10 s offers a reload.
- **A thread that dies.** A panic, or a trap such as memory running out, drops nothing in
  wasm, so a job's channel stays open and nobody hears of it. The worker tells the page, which
  counts the thread as lost, and every job running then ends as failed (`job/reports.rs`),
  since any of them may be waiting on it. An errand to a printer runs *apart*, off the shared
  pool: its loss ends that errand alone. One lost before it took its task may have been anyone's,
  so it ends them all, and leaves its task in the queue: the next start brings a worker more for
  it, which passes over an errand so ended. The window goes on, on one thread fewer and without
  the memory that thread held, and asks for the project to be saved and the page reloaded. It
  blames memory only where the heap refused some (`web/memory.rs`). The worker keeps its error
  from the page, where it would pass for a trap on the page's own thread. That one leaves no
  window: the page says so in its place.
- **Never block the page's thread.** No contended lock, no blocking `recv`, no parallel
  loop expecting help there: wasm traps on `Atomics.wait` on that thread. Jobs report over
  channels the window drains with `try_recv`, as at the desk.
- **GPU objects** are not `Send` with atomics, so the viewport keeps its resources in a
  thread-local of the page's thread instead of egui's callback map (`render.rs`).
- **Files.** A sliced file is written on its worker to private storage through a
  `FileSystemSyncAccessHandle`, a megabyte per call: unbuffered, a million-face plate took
  36 s instead of 1.2 s. A file goes to the first free entry of `sliced-file`,
  `sliced-file-1` and on, so the storage keeps the files not yet handed over rather than all.
  The worker hands the file to the page, which alone may start a download. A browser without
  private storage, such as a private window, gets it written in memory.
- **Sharing.** Where the main pointer is a finger and `navigator.canShare` takes the file, it
  waits on a card at the stage's foot instead of downloading (`web/ready.rs`): the browser
  opens the system's sheet only from inside a press. Its entry stays taken until it is
  shared, downloaded or put away. A sheet closed keeps the card; a share refused downloads the
  file. A download holds its entry a minute, for the browser reads the file after it is told to.
- **Printers.** A worker's errand blocks as at the desk, while the page's thread holds its
  WebSocket and makes its requests: a worker's `fetch` to the local network is refused, and a
  blocked worker hears no events (`carrier/browser.rs` in `net-sdcp`, `run_on_page` in
  `web/thread.rs`). `web/access.rs` follows the `local-network` permission; without one the file
  is downloaded. A file to be sent is kept in private storage as `to-send-…` and deleted with
  the kept slice, or by a later page once a day old (ADR 0515). Once it has landed, the picture it
  carries is kept as `picture-of-<board>-<file>.png` (`web/pictures.rs`), for a board seldom lets a
  page read its own: a print shows it by its file's name, unless it began before the picture was
  kept. The newest 100 stay.
- **Edges.** The page pads its top by the safe area; the sides and the foot are the window's
  (`web/edges.rs`), which reads them off elements as big as the insets and hands them to egui.
  iOS gives a phone on its side both sides alike, so `window.orientation` tells the notch's.
  After a turn it can leave the page scrolled, which the page undoes unless the keyboard is up.
  iOS lays an installed app opened on its side out under an empty band as tall as the status bar,
  which no page can paint into; turning the phone upright and back takes it away.
- **Storage.** Preferences are the `localStorage` entry `encrust.preferences`, and each of
  the user's profiles one entry under `encrust.profiles/`.

### Checking a build

`.github/scripts/web-smoke/smoke.mjs` opens a build in Chromium, drops a cube on it and
fails unless the window draws it with no shader, GPU or start-up error (ADR 0398). A build on
disk must also start where the browser grants 1 GiB, and follow a print on a stand-in board
(`printing.mjs`), its picture shown, kept from the page or lost with its thread, as it starts and
after it has waited. It runs before a release attaches the build and on the live site after;
locally:

```sh
cd .github/scripts/web-smoke && npm ci && npx playwright install --no-shell chromium
node smoke.mjs --dist ../../../target/web/dist    # or --url https://encrust.app/app/run/
```

A Linux runner has no GPU: the check installs `libvulkan1` and `mesa-vulkan-drivers`, runs
Chromium with a window under `xvfb-run`, SwiftShader as its adapter and no Vulkan surface.
Headless, or without either package, the device is lost before the first frame and every
frame is blank. A failure keeps `chrome://gpu` as `gpu.txt` beside its log.

The desktop's shader compiler accepts WGSL a browser refuses, such as `>>` beside `&`
without brackets; only this check sees it.

### Checking on a device

A phone or a tablet runs what no desktop run shows: its memory limit, its storage, its share
sheet. The page is opened over `https`, or `localhost` by a port forwarded over the cable, as a
page isolated for threads needs either. Its console is read from a computer: Safari's Develop
menu for iOS, once Web Inspector is on in the device's Safari settings; `chrome://inspect` for
Android, once USB debugging is on.

```js
// Isolated for threads, and what the machine says of itself
({isolated: crossOriginIsolated, worker: !!navigator.serviceWorker?.controller, cores: navigator.hardwareConcurrency})
// The most shared memory it grants (ADR 0512); again after eight reloads
for (const gib of [4, 2, 1, 0.5, 0.25]) { try { new WebAssembly.Memory({initial: 256, maximum: gib * 16384, shared: true}); console.log(gib, "ok") } catch (e) { console.log(gib, e.message) } }
// The adapter's limits; Safari's console takes no `await`
navigator.gpu.requestAdapter().then(a => console.log(a.limits.maxBufferSize, a.limits.maxTextureDimension2D))
navigator.storage.estimate().then(r => console.log(JSON.stringify(r)))
```

Then by hand, from cleared site data: the first start; an STL, a 3MF, an OBJ with its texture,
an `.encrust` and a sliced file opened; the view turned, moved and pinched, a long press; a
plate sliced, then shared or downloaded; the page added to the home screen and opened in flight
mode; the device turned over; the page left and come back to.

### What a browser does not have yet

- Finding printers, PrusaLink and version 1 boards; Safari and Firefox reach no printer (ADR 0515).
- *Send a sliced file* from the File menu.
- Updates; the Updates page is hidden.
- A warning before the tab is closed over unsaved work.

### Measured, 2026-10-04

A 998 000-face sphere of radius 30 mm on a Mars 4 Ultra panel, 0.05 mm layers, 8 cores:
1.2 s from the Slice button to the download in headless Chromium on seven workers, against
1.24 s for one native thread and 0.72 s for seven. The window's `.wasm` is 13 MB, 3.7 MB
under brotli.

## The pipeline alone

### Building

```sh
rustup target add wasm32-unknown-unknown
cargo install wasm-bindgen-cli --version <the wasm-bindgen in Cargo.lock> --locked
# and wasm-opt, from binaryen, through the system's package manager

cargo build --release -p web-engine --target wasm32-unknown-unknown
wasm-bindgen --target web --out-dir crates/web-engine/www/pkg \
  target/wasm32-unknown-unknown/release/web_engine.wasm
wasm-opt -O3 --enable-bulk-memory --enable-nontrapping-float-to-int --enable-sign-ext \
  --enable-mutable-globals --enable-reference-types --enable-multivalue \
  crates/web-engine/www/pkg/web_engine_bg.wasm -o crates/web-engine/www/pkg/web_engine_bg.wasm
```

`wasm-bindgen-cli` must be the exact version of the crate. `wasm-opt` is told the features
rustc already emits, because it refuses what it was not told about. `-O3` and `-Oz` come
out within 2 % of each other, so the build optimises for speed.

### Running

`www/index.html` takes a printer and a resin profile, then a project, and downloads the
file — a project names its printer and resin by id only (ADR 0261); the work runs in `www/worker.js`
because a page's own thread may not block. Serve `www/` over HTTP — a module does not load
from `file://` — for instance `python3 -m http.server -d crates/web-engine/www`.

### Measuring

The same `slice_project` runs natively and in wasm, so the two numbers are one run on two
targets:

```sh
RAYON_NUM_THREADS=1 cargo run --release -p web-engine --example measure -- \
  plate.encrust printer.toml resin.toml
node crates/web-engine/www/measure.mjs crates/web-engine/www/pkg \
  plate.encrust printer.toml resin.toml
```

Natively, peak memory is the live bytes the allocator counts. In wasm it is the linear
memory after the run, which only grows, so it is the run's peak plus what the allocator
could not reuse.

### Measured, 2026-10-03, on format 2

Saturn 4 Ultra panel (11520 x 5120), 0.05 mm layers, supports grown from automatic points,
a 2 mm wall where hollowed, a 1 GB cavity budget. 8 cores, Node 24. A project then
hollowed and grew its supports on opening; since ADR 0191 it does neither, so the hollowed
rows are an upper bound and their files are larger than they would be now.

| Plate | Faces | File | Native, 1 thread | Native, 8 | Wasm, 1 | Native live | Wasm memory |
|---|---|---|---|---|---|---|---|
| Figure, 32 mm | 0.97 M | 6.7 MB | 0.7 s | 0.4 s | 1.0 s | 105 MB | 126 MB |
| the same, hollowed | | 7.3 MB | 2.6 s | 1.1 s | 4.1 s | 184 MB | 257 MB |
| Bust, 85 mm | 1.01 M | 177 MB | 5.6 s | 2.2 s | 7.4 s | 305 MB | 596 MB |
| the same, hollowed | | 275 MB | 27.4 s | 6.3 s | 34.6 s | 575 MB | 1138 MB |
| Stand, 85 mm | 0.87 M | 188 MB | 4.9 s | 2.1 s | 6.8 s | 308 MB | 587 MB |
| the same, hollowed | | 253 MB | 12.9 s | 3.8 s | 20.8 s | 313 MB | 665 MB |

One wasm thread is 1.3 to 1.6 times one native thread. Wasm memory runs to twice the native
peak on the plates with a large file, which are the plates whose output is a growing
`Vec` in the same memory; streaming the file out (step A4) is what lowers it. The
`.wasm` is 1.5 MB, 425 KB under brotli.
