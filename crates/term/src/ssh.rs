//! SSH consoles.

use crate::{Input, Output, Result, TermError, Terminal};
use russh::client::{self, AuthResult, Handle, KeyboardInteractiveAuthResponse};
use russh::keys::{HashAlg, PrivateKey, PrivateKeyWithHashAlg, PublicKeyOrCertificate};
use russh::{Channel, ChannelMsg, cipher, kex, mac};
use secrecy::{ExposeSecret, SecretString};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tokio::sync::mpsc;
use tokio::time::timeout;

const CONNECT: Duration = Duration::from_secs(12);

#[derive(Debug, Clone)]
pub enum Login {
    Password(SecretString),
    /// A private key in any of the usual formats.
    Key {
        text: SecretString,
        passphrase: Option<SecretString>,
    },
}

#[derive(Debug, Clone)]
pub struct Target {
    pub host: String,
    pub port: u16,
    pub user: String,
    pub login: Login,
    /// Fingerprint of the key the host had before, `SHA256:...`.
    pub known: Option<String>,
    /// Also allow algorithms that are no longer considered safe, which old
    /// devices need.
    pub old_algorithms: bool,
}

impl Target {
    fn label(&self) -> String {
        if self.port == 22 { self.host.clone() } else { format!("{}:{}", self.host, self.port) }
    }
}

/// Checks the host's key and remembers it for the error message.
struct Checker {
    known: Option<String>,
    seen: Arc<Mutex<Option<(String, String)>>>,
}

impl client::Handler for Checker {
    type Error = russh::Error;

    async fn check_server_key(&mut self, key: &PublicKeyOrCertificate) -> Result<bool, Self::Error> {
        let PublicKeyOrCertificate::PublicKey { key, .. } = key else { return Ok(false) };
        let fingerprint = key.fingerprint(HashAlg::Sha256).to_string();
        let same = self.known.as_deref() == Some(fingerprint.as_str());
        if let Ok(mut seen) = self.seen.lock() {
            *seen = Some((key.algorithm().as_str().to_owned(), fingerprint));
        }
        Ok(same)
    }
}

/// An authenticated connection. Shells, commands and files run over it.
pub struct Connection {
    handle: Handle<Checker>,
    host: String,
}

fn config(old: bool) -> client::Config {
    let mut c = client::Config {
        keepalive_interval: Some(Duration::from_secs(20)),
        keepalive_max: 3,
        ..client::Config::default()
    };
    if old {
        let p = &mut c.preferred;
        // The extensions at the end of the list are no algorithms, so the old
        // ones may follow them.
        p.kex.to_mut().extend([
            kex::ECDH_SHA2_NISTP256,
            kex::ECDH_SHA2_NISTP384,
            kex::DH_G14_SHA1,
            kex::DH_GEX_SHA1,
            kex::DH_G1_SHA1,
        ]);
        p.cipher.to_mut().extend([cipher::AES_256_CBC, cipher::AES_192_CBC, cipher::AES_128_CBC]);
        p.mac.to_mut().extend([mac::HMAC_SHA1_ETM, mac::HMAC_SHA1]);
    } else {
        // Elliptic curves of NIST are fine, and all that some devices offer.
        c.preferred.kex.to_mut().extend([kex::ECDH_SHA2_NISTP256, kex::ECDH_SHA2_NISTP384]);
    }
    c
}

fn read_key(text: &SecretString, passphrase: Option<&SecretString>) -> Result<PrivateKey> {
    let phrase = passphrase.map(ExposeSecret::expose_secret).filter(|p| !p.is_empty());
    russh::keys::decode_secret_key(text.expose_secret(), phrase).map_err(|e| {
        let text = match (&e, phrase) {
            (russh::keys::Error::KeyIsEncrypted, _) => "It is protected by a passphrase".to_owned(),
            (_, Some(_)) => format!("{e}. The passphrase may be wrong."),
            _ => e.to_string(),
        };
        TermError::Key(text)
    })
}

impl Connection {
    pub async fn open(target: &Target) -> Result<Self> {
        let host = target.label();
        let seen = Arc::new(Mutex::new(None));
        let checker = Checker { known: target.known.clone(), seen: seen.clone() };
        let key = match &target.login {
            Login::Key { text, passphrase } => Some(Arc::new(read_key(text, passphrase.as_ref())?)),
            Login::Password(_) => None,
        };
        let opened = timeout(CONNECT, async {
            let line = vertex_net::dial(&target.host, target.port).await?;
            // Every key that is typed goes out at once.
            line.set_nodelay(true)?;
            client::connect_stream(Arc::new(config(target.old_algorithms)), line, checker).await
        });
        let late = || TermError::Timeout { host: host.clone(), seconds: CONNECT.as_secs() };
        let mut handle = match opened.await.map_err(|_| late())? {
            Ok(h) => h,
            Err(russh::Error::UnknownKey) => {
                let (algorithm, fingerprint) = seen.lock().ok().and_then(|s| s.clone()).unwrap_or_default();
                return Err(match &target.known {
                    None => TermError::UnknownHost { host, algorithm, fingerprint },
                    Some(e) => TermError::ChangedHost { host, expected: e.clone(), fingerprint },
                });
            }
            Err(e) => {
                let reason = match &e {
                    russh::Error::NoCommonAlgo { kind, .. } if !target.old_algorithms => {
                        format!(
                            "no common {kind:?} algorithm. Old devices need the option for old algorithms."
                        )
                    }
                    russh::Error::IO(e) if e.kind() == std::io::ErrorKind::ConnectionRefused => {
                        "it refuses connections on this port".to_owned()
                    }
                    e => e.to_string(),
                };
                return Err(TermError::Unreachable { host, reason });
            }
        };
        let done = match (&target.login, key) {
            (Login::Password(p), _) => password(&mut handle, &target.user, p),
            (_, Some(key)) => {
                let hash = handle.best_supported_rsa_hash().await.ok().flatten().flatten();
                let key = PrivateKeyWithHashAlg::new(key, hash);
                let done = handle.authenticate_publickey(&target.user, key).await;
                let done = done.map(|r| matches!(r, AuthResult::Success));
                return finish(done, handle, host);
            }
            (_, None) => return Err(TermError::Key("There is none".into())),
        };
        let done = timeout(CONNECT, done).await.map_err(|_| late())?;
        finish(done, handle, host)
    }

    pub(crate) async fn channel(&self) -> Result<Channel<client::Msg>> {
        self.handle.channel_open_session().await.map_err(|e| self.failed(e))
    }

    pub(crate) fn failed(&self, e: impl std::fmt::Display) -> TermError {
        TermError::Failed(format!("{}: {e}", self.host))
    }

    /// Opens an interactive console.
    pub async fn shell(self, columns: u32, rows: u32) -> Result<(Terminal, mpsc::Receiver<Output>)> {
        let mut channel = self.channel().await?;
        let columns = columns.clamp(2, 1000);
        channel
            .request_pty(false, "xterm-256color", columns, rows.clamp(1, 1000), 0, 0, &[])
            .await
            .map_err(|e| self.failed(e))?;
        channel.request_shell(false).await.map_err(|e| self.failed(e))?;
        let (terminal, mut input) = Terminal::new();
        let (send, output) = mpsc::channel(256);
        tokio::spawn(async move {
            let reason = loop {
                tokio::select! {
                    message = channel.wait() => match message {
                        Some(ChannelMsg::Data { data } | ChannelMsg::ExtendedData { data, .. }) => {
                            if send.send(Output::Data(data.to_vec())).await.is_err() {
                                break String::new();
                            }
                        }
                        Some(ChannelMsg::Close) => break "The device ended the session".to_owned(),
                        Some(_) => {}
                        None => break "The connection was lost".to_owned(),
                    },
                    keys = input.recv() => match keys {
                        Some(Input::Keys(k)) => {
                            if channel.data_bytes(k).await.is_err() {
                                break "The connection was lost".to_owned();
                            }
                        }
                        Some(Input::Size(c, r)) => {
                            let _ = channel.window_change(c, r, 0, 0).await;
                        }
                        None => break String::new(),
                    },
                }
            };
            // Nobody may be listening any more, and the other side may be gone.
            let _ = send.send(Output::Closed(reason)).await;
            let bye = self.handle.disconnect(russh::Disconnect::ByApplication, "", "");
            let _ = timeout(Duration::from_secs(1), bye).await;
        });
        Ok((terminal, output))
    }
}

fn finish(done: Result<bool, russh::Error>, handle: Handle<Checker>, host: String) -> Result<Connection> {
    match done {
        Ok(true) => Ok(Connection { handle, host }),
        Ok(false) => Err(TermError::Refused { host }),
        Err(e) => Err(TermError::Failed(format!("{host}: {e}"))),
    }
}

/// Tries the password directly, and then as the answer to a question.
async fn password(
    handle: &mut Handle<Checker>,
    user: &str,
    password: &SecretString,
) -> Result<bool, russh::Error> {
    if matches!(handle.authenticate_password(user, password.expose_secret()).await?, AuthResult::Success) {
        return Ok(true);
    }
    let mut answer = handle.authenticate_keyboard_interactive_start(user, None::<String>).await?;
    // The password answers the first question. A second one wants something
    // that is not known here.
    let mut used = false;
    loop {
        match answer {
            KeyboardInteractiveAuthResponse::Success => return Ok(true),
            KeyboardInteractiveAuthResponse::Failure { .. } => return Ok(false),
            KeyboardInteractiveAuthResponse::InfoRequest { prompts, .. } => {
                if used && !prompts.is_empty() {
                    return Ok(false);
                }
                used |= !prompts.is_empty();
                let replies = prompts.iter().map(|_| password.expose_secret().to_owned()).collect();
                answer = handle.authenticate_keyboard_interactive_respond(replies).await?;
            }
        }
    }
}
