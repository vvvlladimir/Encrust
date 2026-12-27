//! The page's side of it: its thread owns every socket and request and answers a worker's
//! errand over a channel. See docs/design/web-build.md, Printers.

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::net::{IpAddr, SocketAddr};
use std::sync::OnceLock;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::mpsc::{self, Receiver, Sender, TryRecvError};
use std::time::Duration;

use wasm_bindgen::JsCast as _;
use wasm_bindgen::prelude::*;
use wasm_bindgen_futures::{JsFuture, spawn_local};
use web_sys::{AbortSignal, MessageEvent, PermissionState, PermissionStatus, WebSocket};
use web_time::Instant;

use super::{PORT, Posted, unopened, unread};
use crate::access::Access;
use crate::error::SdcpError;

/// Work the page's thread does for a worker.
pub type PageTask = Box<dyn FnOnce() + Send>;

/// How often a worker looks for what the page heard. It never waits on a lock the page takes.
const LOOK: Duration = Duration::from_millis(10);

/// How long the user is given to answer the browser's question.
const ANSWER_WINDOW: Duration = Duration::from_secs(120);

static PAGE: OnceLock<fn(PageTask)> = OnceLock::new();

/// Names the way to run a task on the page's thread, once, before the first errand.
pub fn run_on_page_by(run: fn(PageTask)) {
    let _ = PAGE.set(run);
}

fn on_page(task: impl FnOnce() + Send + 'static) {
    if let Some(run) = PAGE.get() {
        run(Box::new(task));
    }
}

/// What the browser's record says now.
pub fn access_of(status: &PermissionStatus) -> Access {
    match status.state() {
        PermissionState::Granted => Access::Granted,
        PermissionState::Denied => Access::Denied,
        _ => Access::Ask,
    }
}

/// The browser's own record of the permission, which reports its changes; `None` where it has
/// none. Asked on the page's thread.
pub async fn permission() -> Option<PermissionStatus> {
    let query = js_sys::Object::new();
    // Only this name: some versions that knew the older one crashed on being asked it.
    js_sys::Reflect::set(&query, &"name".into(), &"local-network".into()).ok()?;
    let permissions = web_sys::window()?.navigator().permissions().ok()?;
    let answer = JsFuture::from(permissions.query(&query).ok()?).await;
    answer.ok()?.dyn_into().ok()
}

async fn access() -> Access {
    permission()
        .await
        .map_or(Access::Unsupported, |status| access_of(&status))
}

/// What the page tells the worker of one socket.
enum Heard {
    /// The browser is asking the user, who takes longer than a board.
    Asking,
    Opened,
    Text(String),
    Closed(Access),
}

/// A socket on the page and what it calls, dropped only from outside those calls.
struct Held {
    socket: WebSocket,
    _message: Closure<dyn FnMut(MessageEvent)>,
    _open: Closure<dyn FnMut()>,
    _close: Closure<dyn FnMut()>,
}

thread_local! {
    static SOCKETS: RefCell<BTreeMap<u32, Held>> = const { RefCell::new(BTreeMap::new()) };
}

/// The control socket of a version 3 board, held by the page.
pub(crate) struct Socket {
    id: u32,
    heard: Receiver<Heard>,
}

impl Socket {
    pub(crate) fn open(address: IpAddr, timeout: Duration) -> Result<Self, SdcpError> {
        static NEXT: AtomicU32 = AtomicU32::new(0);
        let id = NEXT.fetch_add(1, Ordering::Relaxed);
        let (sender, heard) = mpsc::channel();
        on_page(move || spawn_local(connect(id, address, sender)));
        let socket = Self { id, heard };
        let mut deadline = Instant::now() + timeout;
        loop {
            match next(&socket.heard, deadline) {
                Next::Got(Heard::Opened) => return Ok(socket),
                Next::Got(Heard::Asking) => deadline = Instant::now() + ANSWER_WINDOW,
                Next::Got(Heard::Text(_)) => {}
                Next::Got(Heard::Closed(access)) => return Err(unopened(address, access)),
                Next::Late | Next::Lost => {
                    return Err(SdcpError::NoAnswer { address });
                }
            }
        }
    }

    pub(crate) fn send(&mut self, text: &str) -> Result<(), SdcpError> {
        let (id, text) = (self.id, text.to_owned());
        // A socket that closed meanwhile says so to the next read.
        on_page(move || {
            SOCKETS.with_borrow(|sockets| {
                if let Some(held) = sockets.get(&id) {
                    let _ = held.socket.send_with_str(&text);
                }
            });
        });
        Ok(())
    }

    /// One message, or `None` when none came by `deadline`.
    pub(crate) fn read(&mut self, deadline: Instant) -> Result<Option<String>, SdcpError> {
        match next(&self.heard, deadline) {
            Next::Got(Heard::Text(text)) => Ok(Some(text)),
            Next::Got(Heard::Asking | Heard::Opened) | Next::Late => Ok(None),
            Next::Got(Heard::Closed(_)) | Next::Lost => Err(SdcpError::BoardClosed),
        }
    }
}

impl Drop for Socket {
    fn drop(&mut self) {
        let id = self.id;
        on_page(move || {
            if let Some(held) = SOCKETS.with_borrow_mut(|sockets| sockets.remove(&id)) {
                held.socket.set_onmessage(None);
                held.socket.set_onopen(None);
                held.socket.set_onclose(None);
                let _ = held.socket.close();
            }
        });
    }
}

/// Opens socket `id`, telling the worker before the browser asks the user.
async fn connect(id: u32, address: IpAddr, heard: Sender<Heard>) {
    let told = match access().await {
        Access::Denied => {
            let _ = heard.send(Heard::Closed(Access::Denied));
            return;
        }
        Access::Ask => heard.send(Heard::Asking),
        Access::Granted | Access::Unsupported => Ok(()),
    };
    let url = format!("ws://{}/websocket", SocketAddr::from((address, PORT)));
    let opened = told.ok().and_then(|()| WebSocket::new(&url).ok());
    let Some(socket) = opened else {
        let _ = heard.send(Heard::Closed(Access::Unsupported));
        return;
    };
    let held = listen(socket, heard);
    SOCKETS.with_borrow_mut(|sockets| sockets.insert(id, held));
}

fn listen(socket: WebSocket, heard: Sender<Heard>) -> Held {
    let texts = heard.clone();
    let message = Closure::new(move |event: MessageEvent| {
        if let Some(text) = event.data().as_string() {
            let _ = texts.send(Heard::Text(text));
        }
    });
    let (opened, ours) = (heard.clone(), socket.clone());
    let open = Closure::new(move || {
        // The worker gave up before the socket was here to be closed by it.
        if opened.send(Heard::Opened).is_err() {
            let _ = ours.close();
        }
    });
    let close = Closure::new(move || {
        let heard = heard.clone();
        spawn_local(async move {
            let _ = heard.send(Heard::Closed(access().await));
        });
    });
    socket.set_onmessage(Some(message.as_ref().unchecked_ref()));
    socket.set_onopen(Some(open.as_ref().unchecked_ref()));
    socket.set_onclose(Some(close.as_ref().unchecked_ref()));
    Held {
        socket,
        _message: message,
        _open: open,
        _close: close,
    }
}

/// Posts packets to one board through the page's `fetch`.
pub(crate) struct Poster {
    url: String,
    timeout: Duration,
}

/// How one `fetch` ended.
enum Fetched<T> {
    Answer(T),
    TimedOut,
    Failed(Access),
}

impl Poster {
    /// Whether a page's rules may hide the board's answers, so a file is confirmed another way.
    pub(crate) const MAY_MISS_ANSWERS: bool = true;

    pub(crate) fn new(address: IpAddr, path: &str, timeout: Duration) -> Self {
        let url = format!("http://{}{path}", SocketAddr::from((address, PORT)));
        Self { url, timeout }
    }

    pub(crate) fn post(&self, content_type: &str, body: &[u8]) -> Result<Posted, SdcpError> {
        let (url, timeout) = (self.url.clone(), self.timeout);
        let (content_type, body) = (content_type.to_owned(), body.to_vec());
        let answered = move || answer(url, content_type, body, timeout);
        match on_page_within(timeout, answered) {
            Fetched::Answer(text) => Ok(Posted::Answered(text)),
            Fetched::Failed(Access::Denied) => Err(SdcpError::KeptOff),
            Fetched::Failed(_) => Ok(Posted::Unread),
            Fetched::TimedOut => Err(SdcpError::TimedOut {
                what: "a packet of the file",
                seconds: timeout.as_secs(),
            }),
        }
    }
}

/// What `url` serves, up to `limit_bytes`, where the board lets a page read it. A redirect is
/// refused: it would lead off the board.
pub(crate) fn get(url: &str, timeout: Duration, limit_bytes: u64) -> Result<Vec<u8>, SdcpError> {
    let asked = url.to_owned();
    match on_page_within(timeout, move || bytes_of(asked, timeout, limit_bytes)) {
        Fetched::Answer(Some(bytes)) => Ok(bytes),
        Fetched::Answer(None) => Err(SdcpError::BadPacket {
            what: "more than was asked of it",
        }),
        Fetched::Failed(access) => Err(unread(url, access)),
        Fetched::TimedOut => Err(SdcpError::TimedOut {
            what: "the printer's answer",
            seconds: timeout.as_secs(),
        }),
    }
}

/// Runs a request on the page's thread and waits for how it ended. The page ends the request
/// itself after `timeout`; the wait is twice that, for a page busy drawing.
fn on_page_within<T, F>(
    timeout: Duration,
    request: impl FnOnce() -> F + Send + 'static,
) -> Fetched<T>
where
    T: Send + 'static,
    F: Future<Output = Result<T, JsValue>> + 'static,
{
    let (sender, fetched) = mpsc::channel();
    on_page(move || {
        spawn_local(async move {
            let ended = match request().await {
                Ok(answer) => Fetched::Answer(answer),
                Err(error) => failed(&error).await,
            };
            let _ = sender.send(ended);
        });
    });
    match next(&fetched, Instant::now() + timeout * 2) {
        Next::Got(ended) => ended,
        Next::Late | Next::Lost => Fetched::TimedOut,
    }
}

async fn failed<T>(error: &JsValue) -> Fetched<T> {
    let name = js_sys::Reflect::get(error, &"name".into()).ok();
    match name.and_then(|name| name.as_string()).as_deref() {
        Some("TimeoutError" | "AbortError") => Fetched::TimedOut,
        _ => Fetched::Failed(access().await),
    }
}

/// The request stays one a browser sends without asking the board first: a form, and no header
/// of ours beside its type.
async fn answer(
    url: String,
    content_type: String,
    body: Vec<u8>,
    timeout: Duration,
) -> Result<String, JsValue> {
    let options = web_sys::RequestInit::new();
    options.set_method("POST");
    // A copy out of the shared memory, which `fetch` refuses to read.
    options.set_body(&js_sys::Uint8Array::from(&body[..]));
    drop(body);
    let request = request(&url, &options, timeout)?;
    request.headers().set("Content-Type", &content_type)?;
    let text = JsFuture::from(sent(&request).await?.text()?).await?;
    Ok(text.as_string().unwrap_or_default())
}

/// The body `url` answers with, or `None` when it is over `limit_bytes`, which is known before
/// any of it is copied into the shared memory.
async fn bytes_of(
    url: String,
    timeout: Duration,
    limit_bytes: u64,
) -> Result<Option<Vec<u8>>, JsValue> {
    let options = web_sys::RequestInit::new();
    options.set_redirect(web_sys::RequestRedirect::Error);
    let response = sent(&request(&url, &options, timeout)?).await?;
    if !response.ok() {
        return Err(JsValue::NULL);
    }
    let body = js_sys::Uint8Array::new(&JsFuture::from(response.array_buffer()?).await?);
    Ok((u64::from(body.length()) <= limit_bytes).then(|| body.to_vec()))
}

fn request(
    url: &str,
    options: &web_sys::RequestInit,
    timeout: Duration,
) -> Result<web_sys::Request, JsValue> {
    let millis = u32::try_from(timeout.as_millis()).unwrap_or(u32::MAX);
    options.set_signal(Some(&AbortSignal::timeout_with_u32(millis)));
    web_sys::Request::new_with_str_and_init(url, options)
}

async fn sent(request: &web_sys::Request) -> Result<web_sys::Response, JsValue> {
    let window = web_sys::window().ok_or(JsValue::NULL)?;
    let response = JsFuture::from(window.fetch_with_request(request)).await?;
    response.dyn_into()
}

enum Next<T> {
    Got(T),
    Late,
    Lost,
}

/// The next thing the page said, waited for until `deadline`.
fn next<T>(heard: &Receiver<T>, deadline: Instant) -> Next<T> {
    loop {
        match heard.try_recv() {
            Ok(said) => return Next::Got(said),
            Err(TryRecvError::Disconnected) => return Next::Lost,
            Err(TryRecvError::Empty) if Instant::now() >= deadline => return Next::Late,
            Err(TryRecvError::Empty) => std::thread::sleep(LOOK),
        }
    }
}
