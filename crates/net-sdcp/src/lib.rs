//! Client for SDCP 3.0, the network protocol Elegoo printers speak.
//! Protocol details live in `docs/formats/sdcp.md`.

mod access;
mod carrier;
mod control;
mod discover;
mod error;
#[cfg(test)]
mod fixtures;
mod introduce;
mod landing;
mod message;
mod mqtt;
mod printer;
mod serve;
mod task;
mod upload;

pub use access::Access;
#[cfg(target_arch = "wasm32")]
pub use carrier::browser::{PageTask, access_of, permission, run_on_page_by};
pub use control::Control;
pub use discover::{discover, probe, report};
pub use error::SdcpError;
pub use introduce::introduce;
pub use printer::{
    Attributes, Fetching, FileTransferInfo, Machine, PrintInfo, Printer, Stage, Status, Transport,
};
pub use task::{Ending, SliceInformation, Task, picture};
pub use upload::{Contents, Transfer, push, upload};
