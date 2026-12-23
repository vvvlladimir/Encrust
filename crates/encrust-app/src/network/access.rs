//! What the build this runs as lets the window reach. A program on a desk reaches anything; a
//! page only a version 3 board, and only where its browser asks for it (ADR 0515).

use net_sdcp::Access;
use printer_profiles::{Connection, PrinterProfile};

/// What the browser lets this page reach; `None` for a program of its own.
pub fn of_page() -> Option<Access> {
    #[cfg(target_arch = "wasm32")]
    return Some(crate::web::access::now());
    #[cfg(not(target_arch = "wasm32"))]
    None
}

/// How a printer set to `connection` takes files from this build: not at all where the build
/// cannot reach it.
pub fn usable(connection: Connection) -> Connection {
    usable_on(of_page(), connection)
}

/// The same of the `printer` in hand; one not chosen takes none.
pub fn usable_of(printer: Option<&PrinterProfile>) -> Connection {
    printer.map_or(Connection::None, |printer| usable(printer.connection))
}

fn usable_on(page: Option<Access>, connection: Connection) -> Connection {
    match (page, connection) {
        (None, any) => any,
        (Some(Access::Unsupported), _) => Connection::None,
        (Some(_), Connection::Sdcp) => Connection::Sdcp,
        (Some(_), _) => Connection::None,
    }
}

/// Whether the window may look for printers without being told to. A page may not until it has
/// been let in, or the browser would ask the user out of nowhere.
pub(super) fn may_look_unasked() -> bool {
    looks_unasked(of_page())
}

fn looks_unasked(page: Option<Access>) -> bool {
    matches!(page, None | Some(Access::Granted))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_page_sends_only_to_a_board_and_only_where_the_browser_can_ask() {
        for access in [Access::Ask, Access::Granted, Access::Denied] {
            let usable = |connection| usable_on(Some(access), connection);
            assert_eq!(usable(Connection::Sdcp), Connection::Sdcp);
            assert_eq!(usable(Connection::PrusaLink), Connection::None);
        }
        let closed = usable_on(Some(Access::Unsupported), Connection::Sdcp);
        assert_eq!(closed, Connection::None);
        for connection in Connection::ALL {
            assert_eq!(usable_on(None, connection), connection, "a desk sends");
        }
    }

    #[test]
    fn the_browser_is_made_to_ask_only_by_a_press() {
        assert!(looks_unasked(None));
        assert!(looks_unasked(Some(Access::Granted)));
        for access in [Access::Ask, Access::Denied, Access::Unsupported] {
            assert!(!looks_unasked(Some(access)), "{access:?}");
        }
    }
}
