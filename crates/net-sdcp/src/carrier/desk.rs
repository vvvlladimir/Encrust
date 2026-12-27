use std::net::{IpAddr, SocketAddr, TcpStream};
use std::time::Duration;

use tungstenite::client::IntoClientRequest as _;
use tungstenite::handshake::client::ClientHandshake;
use tungstenite::{Message, WebSocket};
use web_time::Instant;

use super::{PORT, Posted};
use crate::control::POLL;
use crate::error::SdcpError;

/// The control socket of a version 3 board.
pub(crate) struct Socket(WebSocket<TcpStream>);

impl Socket {
    pub(crate) fn open(address: IpAddr, timeout: Duration) -> Result<Self, SdcpError> {
        let address = SocketAddr::from((address, PORT));
        let stream = TcpStream::connect_timeout(&address, timeout)?;
        stream.set_read_timeout(Some(timeout))?;
        let url = format!("ws://{address}/websocket");
        let (socket, _) = tungstenite::client(url.into_client_request()?, stream)
            .map_err(|error| handshake_failed(error, timeout))?;
        socket.get_ref().set_read_timeout(Some(POLL))?;
        Ok(Self(socket))
    }

    pub(crate) fn send(&mut self, text: &str) -> Result<(), SdcpError> {
        Ok(self.0.send(Message::text(text.to_owned()))?)
    }

    /// One message, or `None` when none came within a poll.
    pub(crate) fn read(&mut self, _deadline: Instant) -> Result<Option<String>, SdcpError> {
        match self.0.read() {
            Ok(Message::Text(text)) => Ok(Some(text.to_string())),
            Ok(_) => Ok(None),
            Err(error) if would_block(&error) => Ok(None),
            Err(error) => Err(error.into()),
        }
    }
}

/// Posts packets to one board over a connection it keeps.
pub(crate) struct Poster {
    agent: ureq::Agent,
    url: String,
}

impl Poster {
    /// Whether a page's rules may hide the board's answers, so a file is confirmed another way.
    pub(crate) const MAY_MISS_ANSWERS: bool = false;

    pub(crate) fn new(address: IpAddr, path: &str, timeout: Duration) -> Self {
        let agent = ureq::config::Config::builder()
            .timeout_global(Some(timeout))
            .build()
            .new_agent();
        let url = format!("http://{}{path}", SocketAddr::from((address, PORT)));
        Self { agent, url }
    }

    pub(crate) fn post(&self, content_type: &str, body: &[u8]) -> Result<Posted, SdcpError> {
        let response = self
            .agent
            .post(&self.url)
            .header("Content-Type", content_type)
            .send(body)?;
        Ok(Posted::Answered(response.into_body().read_to_string()?))
    }
}

/// What `url` serves, up to `limit_bytes`. A redirect is refused: it would lead off the board.
pub(crate) fn get(url: &str, timeout: Duration, limit_bytes: u64) -> Result<Vec<u8>, SdcpError> {
    let agent = ureq::config::Config::builder()
        .timeout_global(Some(timeout))
        .max_redirects(0)
        .build()
        .new_agent();
    let mut response = agent.get(url).call()?;
    let body = response.body_mut().with_config().limit(limit_bytes);
    Ok(body.read_to_vec()?)
}

/// A handshake that was interrupted cannot be resumed here, because the socket is
/// blocking; either way the connection did not open.
fn handshake_failed(
    error: tungstenite::HandshakeError<ClientHandshake<TcpStream>>,
    timeout: Duration,
) -> SdcpError {
    match error {
        tungstenite::HandshakeError::Failure(error) => error.into(),
        tungstenite::HandshakeError::Interrupted(_) => SdcpError::TimedOut {
            what: "the control handshake",
            seconds: timeout.as_secs(),
        },
    }
}

fn would_block(error: &tungstenite::Error) -> bool {
    match error {
        tungstenite::Error::Io(io) => matches!(
            io.kind(),
            std::io::ErrorKind::WouldBlock | std::io::ErrorKind::TimedOut
        ),
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_read_timeout_is_not_a_broken_connection() {
        let timed_out =
            tungstenite::Error::Io(std::io::Error::from(std::io::ErrorKind::WouldBlock));
        assert!(would_block(&timed_out));
        assert!(!would_block(&tungstenite::Error::ConnectionClosed));
    }
}
