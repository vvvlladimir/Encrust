use net_prusalink::PrusaLinkError;
use net_sdcp::SdcpError;

/// Why an errand to a printer ended badly, in the words of the protocol that failed.
#[derive(Debug, thiserror::Error)]
pub enum SendError {
    #[error(transparent)]
    Sdcp(#[from] SdcpError),

    #[error(transparent)]
    Prusa(#[from] PrusaLinkError),

    #[error("{printer} takes a file only from the desktop app or the command line")]
    NeedsAPath { printer: String },

    #[error("{printer} prints {supported} files, not .{extension}")]
    UnsupportedFileType {
        printer: String,
        extension: String,
        supported: String,
    },

    #[error("{printer} is not printing anything")]
    Idle { printer: String },
}

impl SendError {
    /// Whether the errand stopped because it was asked to rather than because it failed.
    pub fn is_cancelled(&self) -> bool {
        matches!(
            self,
            Self::Sdcp(SdcpError::Cancelled) | Self::Prusa(PrusaLinkError::Cancelled)
        )
    }

    /// Whether the system found no route to the printer: it is off, on another network,
    /// or macOS is keeping this program off the local network.
    pub fn is_unreachable(&self) -> bool {
        match self {
            Self::Sdcp(error) => error.is_unreachable(),
            Self::Prusa(error) => error.is_unreachable(),
            Self::Idle { .. } | Self::NeedsAPath { .. } | Self::UnsupportedFileType { .. } => false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cancelling_is_told_from_failing_whichever_protocol_reports_it() {
        assert!(SendError::from(SdcpError::Cancelled).is_cancelled());
        assert!(SendError::from(PrusaLinkError::Cancelled).is_cancelled());
        let refused = SendError::from(PrusaLinkError::Unauthorized {
            host: "sl1.local".to_owned(),
        });
        assert!(!refused.is_cancelled());
        assert!(refused.to_string().contains("sl1.local"), "got {refused}");
    }

    #[test]
    fn no_route_to_the_printer_is_told_from_a_printer_that_refused() {
        let no_route = std::io::Error::from(std::io::ErrorKind::HostUnreachable);
        assert!(SendError::from(SdcpError::Io(no_route)).is_unreachable());
        let no_route = std::io::Error::from(std::io::ErrorKind::HostUnreachable);
        assert!(SendError::from(PrusaLinkError::Io(no_route)).is_unreachable());
        assert!(!SendError::from(SdcpError::Cancelled).is_unreachable());
    }
}
