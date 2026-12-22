/// Whether a page may reach the printers on the local network. Only a browser asks; a program
/// of its own has no such record.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Access {
    /// The browser has no way to ask, so nothing on the network can be reached.
    #[default]
    Unsupported,
    /// The browser asks the user at the first connection.
    Ask,
    Granted,
    Denied,
}
