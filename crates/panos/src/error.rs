use crate::tls::Fingerprint;

pub type Result<T, E = Error> = std::result::Result<T, E>;

/// Why a request failed, in terms somebody can act on.
#[derive(Debug, Clone, thiserror::Error)]
pub enum Error {
    #[error("‘{0}’ is not a host name or address")]
    Endpoint(String),
    #[error("{host} cannot be reached: {reason}")]
    Unreachable { host: String, reason: String },
    #[error("{host} did not answer within {seconds} seconds")]
    Timeout { host: String, seconds: u64 },
    #[error("The certificate of {host} is not trusted: {reason}")]
    Untrusted { host: String, reason: String, fingerprint: Option<Fingerprint> },
    #[error("The certificate of {host} has changed since it was accepted")]
    CertificateChanged { host: String, expected: Fingerprint, presented: Fingerprint },
    #[error("{host} refused the credentials")]
    Credentials { host: String },
    #[error("This administrator may not do that: {0}")]
    Forbidden(String),
    #[error("The device answered: {message}")]
    Device { code: Option<u16>, message: String },
    /// Panorama has nobody to pass the request on to.
    #[error("{name} is not connected to Panorama")]
    Away { name: String },
    /// It is there, but nobody has published how it answers.
    #[error("{0}")]
    Unsupported(String),
    #[error("This connection is read-only")]
    ReadOnly,
    #[error("The device sent something unexpected: {0}")]
    Malformed(String),
    #[error("Job {id} failed: {message}")]
    Job { id: u64, message: String },
    #[error(
        "{host} accepted job {id}, but has not answered for {minutes} minutes. How it ended is not known"
    )]
    Lost { host: String, id: u64, minutes: u64 },
    #[error("The file cannot be written: {0}")]
    File(String),
    #[error("Cancelled")]
    Cancelled,
}

/// Why there is no connection, without the words of the libraries in between.
pub(crate) fn why(e: &(dyn std::error::Error + 'static)) -> String {
    use std::io::ErrorKind as K;
    // The innermost cause says what went wrong; the outer ones only where.
    let (mut cause, mut kind) = (e, None);
    loop {
        let io = cause.downcast_ref::<std::io::Error>();
        kind = io.map(std::io::Error::kind).or(kind);
        // One that wraps another names the cause of that one as its own, and
        // so passes over it.
        let within = io.and_then(|e| e.get_ref()).map(|e| e as &(dyn std::error::Error + 'static));
        match within.or_else(|| cause.source()) {
            Some(next) => cause = next,
            None => break,
        }
    }
    match kind {
        Some(K::ConnectionRefused) => "the connection was refused".into(),
        Some(K::ConnectionReset | K::ConnectionAborted | K::BrokenPipe | K::UnexpectedEof) => {
            "it closed the connection".into()
        }
        Some(K::HostUnreachable | K::NetworkUnreachable) => "there is no route to it".into(),
        _ => cause.to_string(),
    }
}

impl Error {
    /// Whether asking again could help.
    pub fn is_transient(&self) -> bool {
        matches!(self, Self::Unreachable { .. } | Self::Timeout { .. } | Self::Away { .. })
    }
}

#[cfg(test)]
mod tests {
    use super::why;
    use std::io::{Error, ErrorKind};

    #[test]
    fn a_lost_connection_is_put_in_plain_words() {
        let closed = Error::new(ErrorKind::UnexpectedEof, "see https://docs.example/manual#eof");
        assert_eq!(why(&closed), "it closed the connection");
        assert_eq!(why(&Error::from(ErrorKind::ConnectionRefused)), "the connection was refused");
        assert_eq!(why(&Error::other("no such host is known")), "no such host is known");
        let wrapped = Error::other(Error::other(Error::from(ErrorKind::ConnectionReset)));
        assert_eq!(why(&wrapped), "it closed the connection");
    }
}
