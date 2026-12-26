//! Consoles over SSH and serial lines, and files over SSH.

pub mod dropbox;
pub mod files;
pub mod serial;
pub mod ssh;

use tokio::sync::mpsc;

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum TermError {
    /// Nobody has confirmed this host yet.
    #[error("{host} is not known yet. Its key is {fingerprint}")]
    UnknownHost { host: String, algorithm: String, fingerprint: String },
    #[error("{host} identifies itself with another key than before. It is now {fingerprint}")]
    ChangedHost { host: String, expected: String, fingerprint: String },
    #[error("{host} refuses the user name or the password")]
    Refused { host: String },
    #[error("{host} does not answer: {reason}")]
    Unreachable { host: String, reason: String },
    #[error("{host} did not answer within {seconds} seconds")]
    Timeout { host: String, seconds: u64 },
    #[error("The private key cannot be read: {0}")]
    Key(String),
    #[error("The connection was closed")]
    Closed,
    #[error("{0}")]
    Failed(String),
}

pub type Result<T, E = TermError> = std::result::Result<T, E>;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Output {
    Data(Vec<u8>),
    /// The last thing that is ever sent.
    Closed(String),
}

enum Input {
    Keys(Vec<u8>),
    Size(u32, u32),
}

/// The keyboard of an open console. The connection ends when it is dropped.
#[derive(Clone)]
pub struct Terminal(mpsc::Sender<Input>);

impl Terminal {
    fn new() -> (Self, mpsc::Receiver<Input>) {
        let (send, receive) = mpsc::channel(256);
        (Self(send), receive)
    }

    pub async fn write(&self, keys: impl Into<Vec<u8>>) -> Result<()> {
        self.0.send(Input::Keys(keys.into())).await.map_err(|_| TermError::Closed)
    }

    pub async fn resize(&self, columns: u32, rows: u32) -> Result<()> {
        self.0
            .send(Input::Size(columns.clamp(2, 1000), rows.clamp(1, 1000)))
            .await
            .map_err(|_| TermError::Closed)
    }

    pub fn is_open(&self) -> bool {
        !self.0.is_closed()
    }
}
