//! The command line of the simulated devices, over SSH.
//!
//! What a command prints comes from whoever starts the consoles, so that it is
//! the same answer the XML API gives.

use crate::{ACCOUNTS, Lab, LabError};
use russh::keys::{Algorithm, PrivateKey};
use russh::server::{Auth, Config, Handler, Msg, Session};
use russh::{Channel, ChannelId, Pty};
use std::collections::HashMap;
use std::net::{Ipv4Addr, SocketAddr};
use std::pin::Pin;
use std::sync::Arc;
use std::time::Duration;
use tokio::net::TcpListener;

pub type Answer = Pin<Box<dyn Future<Output = String> + Send>>;

/// Gets the device, the user and the line, and returns what to print.
pub type Runner = Arc<dyn Fn(&'static str, String, String) -> Answer + Send + Sync>;

const ENTER: &str = "\r\n";

struct Line {
    text: String,
    /// Earlier lines, and which of them is shown.
    history: Vec<String>,
    shown: usize,
    configuring: bool,
    /// Rest of an arrow key that has only arrived in part.
    escape: Vec<u8>,
}

struct Console {
    device: &'static str,
    state: Arc<dyn Fn() -> String + Send + Sync>,
    run: Runner,
    user: String,
    lines: HashMap<ChannelId, Line>,
}

impl Console {
    fn prompt(&self, line: &Line) -> String {
        let end = if line.configuring { '#' } else { '>' };
        let head = if line.configuring { "[edit]\r\n" } else { "" };
        format!("{head}{}@{}{}{end} ", self.user, self.device, (self.state)())
    }

    /// Runs one line. `None` ends the session.
    async fn enter(&self, line: &mut Line) -> Option<String> {
        let text = std::mem::take(&mut line.text).trim().to_owned();
        if !text.is_empty() && line.history.last() != Some(&text) {
            line.history.push(text.clone());
        }
        line.shown = line.history.len();
        let known = ["set cli ", "set terminal "].iter().any(|s| text.starts_with(s));
        let out = match text.as_str() {
            "" => String::new(),
            _ if known => String::new(),
            "exit" | "quit" if line.configuring => {
                line.configuring = false;
                "Exiting configuration mode".into()
            }
            "exit" | "quit" => return None,
            "configure" => {
                line.configuring = true;
                "Entering configuration mode".into()
            }
            _ if line.configuring => match text.strip_prefix("run ") {
                Some(run) => (self.run)(self.device, self.user.clone(), run.to_owned()).await,
                None => "The lab cannot be configured over its console. Use the API.".into(),
            },
            _ => (self.run)(self.device, self.user.clone(), text).await,
        };
        let out = out.trim_end().replace("\r\n", "\n").replace('\n', ENTER);
        let gap = if out.is_empty() { "" } else { ENTER };
        Some(format!("{ENTER}{out}{gap}{}", self.prompt(line)))
    }

    /// What to send back for some keys. `None` ends the session.
    async fn keys(&self, line: &mut Line, keys: &[u8]) -> Option<String> {
        let mut out = String::new();
        for key in keys {
            if !line.escape.is_empty() || *key == 0x1b {
                line.escape.push(*key);
                let up = match line.escape.as_slice() {
                    [0x1b] | [0x1b, b'[' | b'O'] => continue,
                    [0x1b, _, b'A'] => line.shown.checked_sub(1),
                    [0x1b, _, b'B'] => Some(line.shown + 1).filter(|n| *n <= line.history.len()),
                    // Keys with a number, such as Delete, end with a tilde.
                    [0x1b, b'[', .., b'0'..=b'9' | b';'] => continue,
                    _ => None,
                };
                line.escape.clear();
                if let Some(n) = up {
                    out.push_str(&"\x08 \x08".repeat(line.text.chars().count()));
                    line.shown = n;
                    line.text = line.history.get(n).cloned().unwrap_or_default();
                    out.push_str(&line.text);
                }
                continue;
            }
            match key {
                b'\r' => out.push_str(&self.enter(line).await?),
                b'\n' if line.text.is_empty() => {}
                b'\n' => out.push_str(&self.enter(line).await?),
                0x7f | 0x08 => {
                    if line.text.pop().is_some() {
                        out.push_str("\x08 \x08");
                    }
                }
                // Ctrl-C, Ctrl-D and Ctrl-U.
                3 => {
                    line.text.clear();
                    out.push_str(&format!("^C{ENTER}{}", self.prompt(line)));
                }
                4 if line.text.is_empty() => return None,
                0x15 => {
                    out.push_str(&"\x08 \x08".repeat(line.text.chars().count()));
                    line.text.clear();
                }
                0x20..0x7f if line.text.len() < 4000 => {
                    line.text.push(char::from(*key));
                    out.push(char::from(*key));
                }
                _ => {}
            }
        }
        Some(out)
    }
}

impl Handler for Console {
    type Error = russh::Error;

    async fn auth_password(&mut self, user: &str, password: &str) -> Result<Auth, Self::Error> {
        if ACCOUNTS.iter().any(|a| a.0 == user && a.1 == password) {
            user.clone_into(&mut self.user);
            return Ok(Auth::Accept);
        }
        Ok(Auth::Reject { proceed_with_methods: None, partial_success: false })
    }

    async fn channel_open_session(
        &mut self,
        channel: Channel<Msg>,
        reply: russh::server::ChannelOpenHandle,
        _session: &mut Session,
    ) -> Result<(), Self::Error> {
        let line = Line {
            text: String::new(),
            history: Vec::new(),
            shown: 0,
            configuring: false,
            escape: Vec::new(),
        };
        self.lines.insert(channel.id(), line);
        reply.accept().await;
        Ok(())
    }

    async fn pty_request(
        &mut self,
        channel: ChannelId,
        _term: &str,
        _columns: u32,
        _rows: u32,
        _width: u32,
        _height: u32,
        _modes: &[(Pty, u32)],
        session: &mut Session,
    ) -> Result<(), Self::Error> {
        session.channel_success(channel)
    }

    async fn window_change_request(
        &mut self,
        channel: ChannelId,
        _columns: u32,
        _rows: u32,
        _width: u32,
        _height: u32,
        session: &mut Session,
    ) -> Result<(), Self::Error> {
        session.channel_success(channel)
    }

    async fn shell_request(&mut self, channel: ChannelId, session: &mut Session) -> Result<(), Self::Error> {
        session.channel_success(channel)?;
        let Some(line) = self.lines.get(&channel) else { return Ok(()) };
        let hello = "\r\nThis is a simulated device of the VERTEX lab.\r\n\r\nNumber of failed attempts since last successful login: 0\r\n\r\n";
        session.data(channel, format!("{hello}{}", self.prompt(line)))
    }

    async fn data(
        &mut self,
        channel: ChannelId,
        data: &[u8],
        session: &mut Session,
    ) -> Result<(), Self::Error> {
        let Some(mut line) = self.lines.remove(&channel) else { return Ok(()) };
        match self.keys(&mut line, data).await {
            Some(out) => {
                self.lines.insert(channel, line);
                if !out.is_empty() {
                    session.data(channel, out)?;
                }
            }
            None => {
                session.exit_status_request(channel, 0)?;
                session.close(channel)?;
            }
        }
        Ok(())
    }
}

impl Lab {
    /// Opens the command line of every device, on ports of their own.
    pub async fn open_consoles(
        &self,
        first_port: Option<u16>,
        run: Runner,
    ) -> Result<Vec<(&'static str, SocketAddr)>, LabError> {
        let mut out = Vec::new();
        for (i, m) in self.world.machines.iter().enumerate() {
            let port = first_port.map_or(0, |p| p.saturating_add(i as u16));
            let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, port)).await?;
            let device = m.device.name;
            out.push((device, listener.local_addr()?));
            let key = PrivateKey::random(&mut russh::keys::key::safe_rng(), Algorithm::Ed25519)
                .map_err(|e| LabError::Certificate(e.to_string()))?;
            let config = Arc::new(Config {
                keys: vec![key],
                auth_rejection_time: Duration::from_millis(400),
                auth_rejection_time_initial: Some(Duration::ZERO),
                inactivity_timeout: Some(Duration::from_secs(3600)),
                nodelay: true,
                ..Config::default()
            });
            let (world, run, here) = (self.world.clone(), run.clone(), self.world.clone());
            let state: Arc<dyn Fn() -> String + Send + Sync> =
                Arc::new(move || match world.machine(device).filter(|m| m.device.peer.is_some()) {
                    Some(m) => format!("({})", if m.device.active { "active" } else { "passive" }),
                    None => String::new(),
                });
            let mut stopped = self.stop.subscribe();
            tokio::spawn(async move {
                loop {
                    let (stream, _) = tokio::select! {
                        a = listener.accept() => match a { Ok(a) => a, Err(_) => continue },
                        _ = stopped.changed() => return,
                    };
                    if here.cut_off(device) {
                        continue;
                    }
                    let (config, state, run) = (config.clone(), state.clone(), run.clone());
                    let mut stopped = stopped.clone();
                    tokio::spawn(async move {
                        let console =
                            Console { device, state, run, user: String::new(), lines: HashMap::new() };
                        let Ok(running) = russh::server::run_stream(config, stream, console).await else {
                            return;
                        };
                        let handle = running.handle();
                        tokio::select! {
                            _ = running => {}
                            _ = stopped.changed() => {
                                let why = russh::Disconnect::ByApplication;
                                let _ = handle.disconnect(why, "The lab stops".into(), String::new()).await;
                            }
                        }
                    });
                }
            });
        }
        Ok(out)
    }
}
