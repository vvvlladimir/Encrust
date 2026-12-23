//! What the unit tests of this crate talk to.

use std::net::IpAddr;

use crate::{Printer, Transport};

/// A version 3 board as one answers to its name.
pub(crate) fn a_printer() -> Printer {
    Printer {
        name: "Saturn".into(),
        model: "Saturn 4 Ultra".into(),
        brand: "ELEGOO".into(),
        address: IpAddr::from([192, 168, 1, 42]),
        mainboard_id: "000000000001d354".into(),
        brand_id: "6b1c4a2e6b1c4a2e6b1c4a2e6b1c4a2e".into(),
        firmware: "V1.2.3".into(),
        protocol: "V3.0.0".into(),
        transport: Transport::WebSocket,
    }
}
