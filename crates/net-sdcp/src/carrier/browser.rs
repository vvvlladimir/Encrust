//! The page's side of it. An errand runs on a worker, which may block but hears no events and
//! whose `fetch` the browser refuses, so the page's thread owns every socket and request and
//! answers over a channel. See docs/design/web-build.md.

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

use super::{PORT, Posted};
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
                Next::Got(Heard::Closed(Access::Denied)) => return Err(SdcpError::KeptOff),
                Next::Got(Heard::Closed(_)) | Next::Late | Next::Lost => {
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
enum Fetched {
    Answer(String),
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
        let (sender, fetched) = mpsc::channel();
        let (url, timeout) = (self.url.clone(), self.timeout);
        let (content_type, body) = (content_type.to_owned(), body.to_vec());
        on_page(move || {
            spawn_local(async move {
                let ended = fetch(&url, &content_type, body, timeout).await;
                let _ = sender.send(ended);
            });
        });
        // The page ends the request itself; the margin is for a page busy drawing.
        match next(&fetched, Instant::now() + timeout * 2) {
            Next::Got(Fetched::Answer(text)) => Ok(Posted::Answered(text)),
            Next::Got(Fetched::Failed(Access::Denied)) => Err(SdcpError::KeptOff),
            Next::Got(Fetched::Failed(_)) => Ok(Posted::Unread),
            Next::Got(Fetched::TimedOut) | Next::Late | Next::Lost => Err(SdcpError::TimedOut {
                what: "a packet of the file",
                seconds: timeout.as_secs(),
            }),
        }
    }
}

async fn fetch(url: &str, content_type: &str, body: Vec<u8>, timeout: Duration) -> Fetched {
    match answer(url, content_type, body, timeout).await {
        Ok(text) => Fetched::Answer(text),
        Err(error) => {
            let name = js_sys::Reflect::get(&error, &"name".into()).ok();
            match name.and_then(|name| name.as_string()).as_deref() {
                Some("TimeoutError" | "AbortError") => Fetched::TimedOut,
                _ => Fetched::Failed(access().await),
            }
        }
    }
}

/// The request stays one a browser sends without asking the board first: a form, and no header
/// of ours beside its type.
async fn answer(
    url: &str,
    content_type: &str,
    body: Vec<u8>,
    timeout: Duration,
) -> Result<String, JsValue> {
    let options = web_sys::RequestInit::new();
    options.set_method("POST");
    // A copy out of the shared memory, which `fetch` refuses to read.
    options.set_body(&js_sys::Uint8Array::from(&body[..]));
    drop(body);
    let millis = u32::try_from(timeout.as_millis()).unwrap_or(u32::MAX);
    options.set_signal(Some(&AbortSignal::timeout_with_u32(millis)));
    let request = web_sys::Request::new_with_str_and_init(url, &options)?;
    request.headers().set("Content-Type", content_type)?;
    let window = web_sys::window().ok_or(JsValue::NULL)?;
    let response: web_sys::Response = JsFuture::from(window.fetch_with_request(&request))
        .await?
        .dyn_into()?;
    let text = JsFuture::from(response.text()?).await?;
    Ok(text.as_string().unwrap_or_default())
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
