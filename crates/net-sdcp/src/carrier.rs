//! What carries a version 3 board's messages: the desk's own sockets, or the page's in a
//! browser. Both offer the same `Socket` and `Poster`; see docs/decisions/0515.

#[cfg(target_arch = "wasm32")]
pub(crate) mod browser;
#[cfg(not(target_arch = "wasm32"))]
mod desk;

#[cfg(target_arch = "wasm32")]
pub(crate) use browser::{Poster, Socket};
#[cfg(not(target_arch = "wasm32"))]
pub(crate) use desk::{Poster, Socket};

/// The board serves its control socket and its upload endpoint here, see docs/formats/sdcp.md.
const PORT: u16 = 3030;

/// What came of posting one packet.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Posted {
    Answered(String),
    /// The browser kept the answer from the page, or the packet never arrived: it says the
    /// same of both.
    #[cfg_attr(
        not(target_arch = "wasm32"),
        expect(dead_code, reason = "a desk reads every answer")
    )]
    Unread,
}
