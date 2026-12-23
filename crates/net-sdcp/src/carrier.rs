//! What carries a version 3 board's messages: the desk's own sockets, or the page's in a
//! browser. Both offer the same `Socket` and `Poster`; see docs/decisions/0515.

#[cfg(target_arch = "wasm32")]
pub(crate) mod browser;
#[cfg(not(target_arch = "wasm32"))]
mod desk;

#[cfg(any(target_arch = "wasm32", test))]
use std::net::IpAddr;

#[cfg(any(target_arch = "wasm32", test))]
use crate::access::Access;
#[cfg(any(target_arch = "wasm32", test))]
use crate::error::SdcpError;

#[cfg(target_arch = "wasm32")]
pub(crate) use browser::{Poster, Socket};
#[cfg(not(target_arch = "wasm32"))]
pub(crate) use desk::{Poster, Socket};

/// The board serves its control socket and its upload endpoint here, see docs/formats/sdcp.md.
const PORT: u16 = 3030;

/// Why a page's socket to `address` did not open: the browser says only that it closed, and what
/// it lets the page reach.
#[cfg(any(target_arch = "wasm32", test))]
fn unopened(address: IpAddr, access: Access) -> SdcpError {
    match access {
        Access::Denied => SdcpError::KeptOff,
        _ => SdcpError::NoAnswer { address },
    }
}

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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_socket_kept_shut_by_the_browser_is_told_from_a_board_that_is_not_there() {
        let address = IpAddr::from([192, 168, 1, 42]);
        let kept_off = unopened(address, Access::Denied);
        assert!(matches!(kept_off, SdcpError::KeptOff), "{kept_off:?}");
        for access in [Access::Ask, Access::Granted, Access::Unsupported] {
            let silent = unopened(address, access);
            assert!(
                matches!(silent, SdcpError::NoAnswer { address: at } if at == address),
                "{access:?}: {silent:?}"
            );
        }
    }
}
