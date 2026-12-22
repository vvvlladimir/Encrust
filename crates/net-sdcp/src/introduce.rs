use std::net::IpAddr;
use std::time::Duration;

use web_time::Instant;

use crate::control::{CMD_ATTRIBUTES, Control, POLL};
use crate::error::SdcpError;
use crate::printer::{Printer, Transport};

/// Asks the version 3 board at `address` who it is over its control socket, for a page, which
/// cannot send the probe `discover` does. See docs/formats/sdcp.md.
pub fn introduce(address: IpAddr, timeout: Duration) -> Result<Printer, SdcpError> {
    let stranger = Printer {
        name: String::new(),
        model: String::new(),
        brand: String::new(),
        address,
        mainboard_id: String::new(),
        brand_id: String::new(),
        firmware: String::new(),
        protocol: String::new(),
        transport: Transport::WebSocket,
    };
    let mut control = Control::connect(&stranger, timeout)?;
    control.say(CMD_ATTRIBUTES, ())?;
    let deadline = Instant::now() + timeout;
    let mut by_name = false;
    while control.reported_attributes().model.is_empty() {
        if Instant::now() >= deadline {
            return Err(SdcpError::Nameless { address });
        }
        control.pump(None, (Instant::now() + POLL).min(deadline))?;
        // A board that answers only to its own name gives it away in any report.
        if !by_name && control.reported_attributes().model.is_empty() {
            by_name = control.address_the_named();
            if by_name {
                control.say(CMD_ATTRIBUTES, ())?;
            }
        }
    }
    control.address_the_named();
    introduced(&control, address)
}

fn introduced(control: &Control, address: IpAddr) -> Result<Printer, SdcpError> {
    let said = control.reported_attributes().clone();
    // The body's own ID first: a topic in the specification's example names a stand-in.
    let mainboard_id = if said.mainboard_id.is_empty() {
        control.printer().mainboard_id.clone()
    } else {
        said.mainboard_id
    };
    if mainboard_id.is_empty() {
        return Err(SdcpError::Nameless { address });
    }
    Ok(Printer {
        name: said.name,
        model: said.model,
        brand: said.brand,
        address,
        mainboard_id,
        brand_id: control.printer().brand_id.clone(),
        firmware: said.firmware_version,
        protocol: said.protocol_version,
        transport: Transport::WebSocket,
    })
}
