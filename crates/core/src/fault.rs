//! Why a request failed, in a form a window can act on.

use serde::{Deserialize, Serialize};
use ts_rs::TS;
use vertex_panos::Certificate;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum FaultKind {
    /// Something in the request is wrong.
    Input,
    Missing,
    /// The vault has to be opened first.
    Locked,
    /// A certificate or host key that nobody has accepted yet.
    Untrusted,
    /// One that differs from the one accepted before.
    Changed,
    Credentials,
    Unreachable,
    /// The connection may only read.
    ReadOnly,
    /// It can change something, and nobody has agreed to that yet.
    Unconfirmed,
    /// It was changed elsewhere after it was read.
    Outdated,
    /// The device or another program answered with an error.
    Refused,
    Cancelled,
    /// A mistake in VERTEX itself.
    Internal,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS, thiserror::Error)]
#[error("{message}")]
#[serde(rename_all = "camelCase")]
pub struct Fault {
    pub kind: FaultKind,
    pub message: String,
    /// What to compare before trusting it.
    pub fingerprint: Option<String>,
    pub certificate: Option<Box<Certificate>>,
}

pub type Result<T, E = Fault> = std::result::Result<T, E>;

impl Fault {
    pub fn new(kind: FaultKind, message: impl Into<String>) -> Self {
        Self { kind, message: message.into(), fingerprint: None, certificate: None }
    }

    pub fn input(message: impl Into<String>) -> Self {
        Self::new(FaultKind::Input, message)
    }

    pub fn missing(message: impl Into<String>) -> Self {
        Self::new(FaultKind::Missing, message)
    }

    pub fn internal(message: impl std::fmt::Display) -> Self {
        Self::new(FaultKind::Internal, message.to_string())
    }

    pub fn cancelled() -> Self {
        Self::new(FaultKind::Cancelled, "Cancelled")
    }

    fn with_fingerprint(mut self, fingerprint: Option<String>) -> Self {
        self.fingerprint = fingerprint;
        self
    }
}

impl From<vertex_panos::Error> for Fault {
    fn from(e: vertex_panos::Error) -> Self {
        use vertex_panos::Error as E;
        let print = match &e {
            E::Untrusted { fingerprint, .. } => fingerprint.map(|f| f.to_string()),
            E::CertificateChanged { presented, .. } => Some(presented.to_string()),
            _ => None,
        };
        let kind = match &e {
            E::Endpoint(_) => FaultKind::Input,
            E::Unreachable { .. } | E::Timeout { .. } | E::Lost { .. } | E::Away { .. } => {
                FaultKind::Unreachable
            }
            E::Untrusted { .. } => FaultKind::Untrusted,
            E::CertificateChanged { .. } => FaultKind::Changed,
            E::Credentials { .. } => FaultKind::Credentials,
            E::ReadOnly => FaultKind::ReadOnly,
            E::File(_) => FaultKind::Internal,
            E::Forbidden(_) | E::Device { .. } | E::Unsupported(_) | E::Malformed(_) | E::Job { .. } => {
                FaultKind::Refused
            }
            E::Cancelled => FaultKind::Cancelled,
        };
        Self::new(kind, e.to_string()).with_fingerprint(print)
    }
}

impl From<vertex_term::TermError> for Fault {
    fn from(e: vertex_term::TermError) -> Self {
        use vertex_term::TermError as E;
        let (kind, print) = match &e {
            E::UnknownHost { fingerprint, .. } => (FaultKind::Untrusted, Some(fingerprint.clone())),
            E::ChangedHost { fingerprint, .. } => (FaultKind::Changed, Some(fingerprint.clone())),
            E::Refused { .. } => (FaultKind::Credentials, None),
            E::Unreachable { .. } | E::Timeout { .. } => (FaultKind::Unreachable, None),
            E::Key(_) => (FaultKind::Input, None),
            E::Closed | E::Failed(_) => (FaultKind::Refused, None),
        };
        Self::new(kind, e.to_string()).with_fingerprint(print)
    }
}

impl From<vertex_vault::VaultError> for Fault {
    fn from(e: vertex_vault::VaultError) -> Self {
        use vertex_vault::VaultError as E;
        let kind = match &e {
            E::Locked => FaultKind::Locked,
            E::WrongPassword | E::Wait { .. } => FaultKind::Credentials,
            E::TooShort | E::NoPassword | E::LastProtection => FaultKind::Input,
            E::Missing(_) => FaultKind::Missing,
            E::System(_) | E::Damaged | E::TooNew | E::File(_) => FaultKind::Refused,
        };
        Self::new(kind, e.to_string())
    }
}

impl From<vertex_store::StoreError> for Fault {
    fn from(e: vertex_store::StoreError) -> Self {
        let kind = match &e {
            vertex_store::StoreError::Missing(_) => FaultKind::Missing,
            _ => FaultKind::Refused,
        };
        Self::new(kind, e.to_string())
    }
}

impl From<vertex_tools::ToolError> for Fault {
    fn from(e: vertex_tools::ToolError) -> Self {
        use vertex_tools::ToolError as E;
        let kind = match &e {
            E::Input(_) => FaultKind::Input,
            E::Unresolved { .. } | E::Timeout { .. } => FaultKind::Unreachable,
            E::Failed { .. } => FaultKind::Refused,
        };
        Self::new(kind, e.to_string())
    }
}

impl From<vertex_report::ReportError> for Fault {
    fn from(e: vertex_report::ReportError) -> Self {
        Self::internal(e)
    }
}

impl From<serde_json::Error> for Fault {
    fn from(e: serde_json::Error) -> Self {
        Self::internal(e)
    }
}

impl From<std::io::Error> for Fault {
    fn from(e: std::io::Error) -> Self {
        let kind = match e.kind() {
            std::io::ErrorKind::NotFound => FaultKind::Missing,
            _ => FaultKind::Refused,
        };
        Self::new(kind, e.to_string())
    }
}
