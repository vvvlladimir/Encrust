use std::hash::{BuildHasher as _, RandomState};
use std::sync::atomic::{AtomicU64, Ordering};

use serde::{Deserialize, Serialize};
use web_time::{SystemTime, UNIX_EPOCH};

use crate::printer::{Attributes, Printer, Status, Transport};

/// Marks the sender of a command as the client rather than the printer's own panel.
const FROM_CLIENT: u32 = 0;

/// One command on its way to a printer, wrapped in the envelope the board expects.
#[derive(Serialize)]
#[serde(rename_all = "PascalCase")]
pub(crate) struct Request<T: Serialize> {
    #[serde(rename = "Id")]
    id: String,
    data: Body<T>,
    /// Version 3 carries the topic in the body. Version 1 does not: the topic it was
    /// published to is the topic, and a field the board does not expect is not added.
    #[serde(skip_serializing_if = "Option::is_none")]
    topic: Option<String>,
}

#[derive(Serialize)]
#[serde(rename_all = "PascalCase")]
struct Body<T: Serialize> {
    cmd: u32,
    data: T,
    #[serde(rename = "RequestID")]
    request_id: String,
    #[serde(rename = "MainboardID")]
    mainboard_id: String,
    time_stamp: u64,
    from: u32,
}

impl<T: Serialize> Request<T> {
    /// Addresses a command at one printer, returning it beside the ID of its answer.
    pub(crate) fn new(printer: &Printer, cmd: u32, data: T) -> (Self, String) {
        let request_id = token();
        let topic = match printer.transport {
            Transport::WebSocket => Some(format!("sdcp/request/{}", printer.mainboard_id)),
            Transport::Mqtt => None,
        };
        let request = Self {
            id: printer.brand_id.clone(),
            data: Body {
                cmd,
                data,
                request_id: request_id.clone(),
                mainboard_id: printer.mainboard_id.clone(),
                time_stamp: seconds_now(),
                from: FROM_CLIENT,
            },
            topic,
        };
        (request, request_id)
    }
}

/// The topic a command is published to over MQTT, which unlike the version 3 spelling of
/// the same topic carries a leading slash.
pub(crate) fn request_topic(printer: &Printer) -> String {
    format!("/sdcp/request/{}", printer.mainboard_id)
}

/// Anything a printer sends us, sorted by the topic it arrived on.
#[derive(Debug)]
pub(crate) enum Incoming {
    Response {
        request_id: String,
        ack: Option<u32>,
        /// Whatever else the answer carries beside its `Ack`, such as a list of tasks.
        fields: Box<serde_json::Map<String, serde_json::Value>>,
    },
    Status(Box<Status>),
    Attributes(Box<Attributes>),
    Error(String),
    Other,
}

impl Incoming {
    /// Reads one report. `topic` is the topic it arrived on when the transport knows it,
    /// which is the MQTT case; over a WebSocket the body carries its own.
    pub(crate) fn parse(text: &str, topic: Option<&str>) -> Result<Self, serde_json::Error> {
        let envelope: Envelope = serde_json::from_str(text)?;
        let topic = topic.unwrap_or(envelope.topic.as_str());
        // Version 3 puts the report beside the topic; version 1 puts it inside `Data`.
        let body = envelope.data;
        Ok(match () {
            () if topic.contains("/status/") => {
                match envelope
                    .status
                    .or_else(|| body.as_ref().and_then(|body| body.status.clone()))
                {
                    Some(status) => Self::Status(Box::new(status)),
                    None => Self::Other,
                }
            }
            () if topic.contains("/attributes/") => {
                match envelope
                    .attributes
                    .or_else(|| body.as_ref().and_then(|body| body.attributes.clone()))
                {
                    Some(attributes) => Self::Attributes(Box::new(attributes)),
                    None => Self::Other,
                }
            }
            () if topic.contains("/response/") => body.map_or(Self::Other, |body| {
                let payload = body.data.unwrap_or_default();
                Self::Response {
                    request_id: body.request_id.unwrap_or_default(),
                    ack: payload.ack,
                    fields: Box::new(payload.fields),
                }
            }),
            () if topic.contains("/error/") => body
                .and_then(|body| body.data)
                .and_then(|inner| inner.error_code)
                .map_or(Self::Other, Self::Error),
            () => Self::Other,
        })
    }
}

/// Who a version 3 board says it is around its messages, whatever they are about.
#[derive(Debug, Default)]
pub(crate) struct Named {
    /// The `MainboardID` its topics end in.
    pub(crate) board: String,
    /// The brand identifier its answers carry as `Id`.
    pub(crate) brand: String,
}

impl Named {
    /// Takes the names out of one message; one that carries none changes nothing.
    pub(crate) fn learn(&mut self, text: &str) {
        #[derive(Deserialize)]
        #[serde(rename_all = "PascalCase")]
        struct Outside {
            #[serde(default)]
            id: String,
            #[serde(default)]
            topic: String,
        }
        let Ok(outside) = serde_json::from_str::<Outside>(text) else {
            return;
        };
        if let Some((_, board)) = outside.topic.rsplit_once('/')
            && !board.is_empty()
        {
            board.clone_into(&mut self.board);
        }
        if !outside.id.is_empty() {
            self.brand = outside.id;
        }
    }
}

/// The topics share one shape, so one struct reads them all and the topic sorts.
#[derive(Deserialize)]
#[serde(rename_all = "PascalCase")]
struct Envelope {
    #[serde(default)]
    topic: String,
    #[serde(default)]
    status: Option<Status>,
    #[serde(default)]
    attributes: Option<Attributes>,
    #[serde(default)]
    data: Option<ResponseBody>,
}

#[derive(Deserialize)]
#[serde(rename_all = "PascalCase")]
struct ResponseBody {
    #[serde(default, rename = "RequestID")]
    request_id: Option<String>,
    #[serde(default)]
    data: Option<Payload>,
    /// Where version 1 puts an unprompted report.
    #[serde(default)]
    status: Option<Status>,
    #[serde(default)]
    attributes: Option<Attributes>,
}

#[derive(Default, Deserialize)]
#[serde(rename_all = "PascalCase")]
struct Payload {
    #[serde(default)]
    ack: Option<u32>,
    #[serde(default)]
    error_code: Option<String>,
    #[serde(flatten)]
    fields: serde_json::Map<String, serde_json::Value>,
}

fn seconds_now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |since| since.as_secs())
}

/// A request is answered by its ID and a transfer is grouped by one, so two in flight
/// must never collide; the counter separates them inside one second, the hasher
/// separates two runs.
pub(crate) fn token() -> String {
    static COUNTER: AtomicU64 = AtomicU64::new(0);
    let state = RandomState::new();
    let tick = COUNTER.fetch_add(1, Ordering::Relaxed);
    let high = state.hash_one(tick);
    let low = state.hash_one(seconds_now() ^ tick);
    format!("{high:016x}{low:016x}")
}

#[cfg(test)]
mod tests;
