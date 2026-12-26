//! A place on this computer that firewalls can copy files to and from.
//!
//! PAN-OS moves large files only with SCP, and always as the client: `scp
//! export tech-support to user@host:path`. So somebody has to be the server.
//! Newer copies of `scp` speak SFTP underneath, so both are understood.
//! This one lives as long as it is needed, invents a new password every time,
//! and never touches anything outside its folder.

mod delivery;
mod sftp;

use crate::{Result, TermError};
use aws_lc_rs::constant_time::verify_slices_are_equal;
use delivery::Running;
pub use delivery::{Delivery, DeliveryState};
use russh::keys::{Algorithm, PrivateKey};
use russh::server::{Auth, Config, Handler, Msg, Session};
use russh::{Channel, ChannelId, ChannelStream};
use std::collections::{HashMap, HashSet};
use std::net::{IpAddr, SocketAddr};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;
use tokio::io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader};
use tokio::net::TcpListener;
use tokio::sync::{Semaphore, watch};

pub const USER: &str = "vertex";
/// Connections at the same time.
const GUESTS: usize = 32;

/// A running server. It stops when dropped.
pub struct Dropbox {
    pub address: SocketAddr,
    pub password: String,
    pub fingerprint: String,
    pub folder: PathBuf,
    stop: watch::Sender<bool>,
}

/// 16 characters without any that look alike or mean something to a shell.
fn invent() -> Result<String> {
    const SET: &[u8; 32] = b"abcdefghjkmnpqrstuvwxyz23456789A";
    let mut random = [0u8; 16];
    aws_lc_rs::rand::fill(&mut random).map_err(|_| TermError::Failed("No random numbers".into()))?;
    Ok(random.iter().map(|b| char::from(SET[usize::from(b & 31)])).collect())
}

impl Dropbox {
    /// Port 0 chooses a free one. PAN-OS can only use port 22 without extra
    /// options, so that is the usual one. `tell` hears of every file, when it
    /// begins, on the way, and when it is over.
    pub async fn start(
        folder: PathBuf,
        address: IpAddr,
        port: u16,
        tell: impl Fn(&Delivery) + Send + Sync + 'static,
    ) -> Result<Self> {
        let failed = |e: &dyn std::fmt::Display| TermError::Failed(format!("The drop box cannot start: {e}"));
        if !folder.is_dir() {
            return Err(failed(&"the folder does not exist"));
        }
        let listener = TcpListener::bind((address, port)).await.map_err(|e| match e.kind() {
            std::io::ErrorKind::AddrInUse => failed(&format!("another program already uses port {port}")),
            _ => failed(&e),
        })?;
        let address = listener.local_addr().map_err(|e| failed(&e))?;
        let key = PrivateKey::random(&mut russh::keys::key::safe_rng(), Algorithm::Ed25519)
            .map_err(|e| failed(&e))?;
        let fingerprint = key.public_key().fingerprint(russh::keys::HashAlg::Sha256).to_string();
        let password = invent()?;
        let mut config = Config {
            keys: vec![key],
            auth_rejection_time: Duration::from_secs(1),
            auth_rejection_time_initial: Some(Duration::ZERO),
            max_auth_attempts: 3,
            inactivity_timeout: Some(Duration::from_secs(120)),
            nodelay: true,
            ..Config::default()
        };
        // Older versions of PAN-OS only offer these to a server.
        config.preferred.kex.to_mut().extend([russh::kex::ECDH_SHA2_NISTP256, russh::kex::DH_G14_SHA1]);
        config.preferred.mac.to_mut().push(russh::mac::HMAC_SHA1);
        let config = Arc::new(config);
        let (stop, stopped) = watch::channel(false);
        let shared = Arc::new(Shared {
            folder: folder.clone(),
            password: password.clone(),
            tell: Box::new(tell),
            taken: Mutex::default(),
        });
        tokio::spawn(async move {
            let mut end = stopped.clone();
            let room = Arc::new(Semaphore::new(GUESTS));
            loop {
                let (stream, from) = tokio::select! {
                    a = listener.accept() => match a {
                        Ok(a) => a,
                        Err(_) => {
                            // What is missing now may be there in a moment.
                            tokio::time::sleep(Duration::from_millis(100)).await;
                            continue;
                        }
                    },
                    _ = end.changed() => return,
                };
                let Ok(place) = room.clone().try_acquire_owned() else { continue };
                let (config, shared, mut end) = (config.clone(), shared.clone(), stopped.clone());
                tokio::spawn(async move {
                    let _place = place;
                    let guest = Guest {
                        shared,
                        from: from.ip().to_canonical().to_string(),
                        channels: HashMap::new(),
                    };
                    let Ok(running) = russh::server::run_stream(config, stream, guest).await else { return };
                    let handle = running.handle();
                    tokio::select! {
                        _ = running => {}
                        _ = end.changed() => {
                            let why = russh::Disconnect::ByApplication;
                            let _ = handle.disconnect(why, String::new(), String::new()).await;
                        }
                    }
                });
            }
        });
        Ok(Self { address, password, fingerprint, folder, stop })
    }
}

impl Drop for Dropbox {
    fn drop(&mut self) {
        let _ = self.stop.send(true);
    }
}

struct Shared {
    folder: PathBuf,
    password: String,
    tell: Box<dyn Fn(&Delivery) + Send + Sync>,
    /// Names that files on their way have or will get.
    taken: Mutex<HashSet<String>>,
}

/// Where a file goes that is on its way. Nobody else gets its name. Half a file
/// is of no use to anybody, so it is gone when this is dropped too early.
struct Slot {
    shared: Arc<Shared>,
    target: PathBuf,
    part: PathBuf,
}

/// Windows and macOS do not tell large letters from small ones.
fn same_name(p: &Path) -> String {
    p.to_string_lossy().to_lowercase()
}

fn name_of(p: &Path) -> String {
    p.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default()
}

impl Slot {
    fn new(shared: &Arc<Shared>, name: &str) -> Self {
        let mut taken = shared.taken.lock().unwrap_or_else(PoisonError::into_inner);
        let mut pick = |name: &str| {
            let found = free_unless(&shared.folder, name, |p| taken.contains(&same_name(p)));
            taken.insert(same_name(&found));
            found
        };
        let target = pick(name);
        let part = pick(&format!("{}.part", name_of(&target)));
        Self { shared: shared.clone(), target, part }
    }

    fn name(&self) -> String {
        name_of(&self.target)
    }

    async fn begin(&self) -> std::io::Result<tokio::fs::File> {
        tokio::fs::File::create_new(&self.part).await
    }

    /// Gives the complete file its name, and says where it is.
    async fn keep(self) -> std::io::Result<PathBuf> {
        // What another program has put there in the meantime stays as well.
        let to =
            if self.target.exists() { free(&self.shared.folder, &self.name()) } else { self.target.clone() };
        tokio::fs::rename(&self.part, &to).await?;
        Ok(to)
    }
}

impl Drop for Slot {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.part);
        let mut taken = self.shared.taken.lock().unwrap_or_else(PoisonError::into_inner);
        taken.remove(&same_name(&self.target));
        taken.remove(&same_name(&self.part));
    }
}

struct Guest {
    shared: Arc<Shared>,
    from: String,
    channels: HashMap<ChannelId, Channel<Msg>>,
}

impl Handler for Guest {
    type Error = russh::Error;

    async fn auth_password(&mut self, user: &str, password: &str) -> Result<Auth, Self::Error> {
        let right = verify_slices_are_equal(password.as_bytes(), self.shared.password.as_bytes()).is_ok();
        if right && user == USER {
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
        self.channels.insert(channel.id(), channel);
        reply.accept().await;
        Ok(())
    }

    async fn subsystem_request(
        &mut self,
        id: ChannelId,
        name: &str,
        session: &mut Session,
    ) -> Result<(), Self::Error> {
        let channel = self.channels.remove(&id).filter(|_| name == "sftp");
        let Some(channel) = channel else {
            session.channel_failure(id)?;
            return Ok(());
        };
        session.channel_success(id)?;
        let visit = sftp::Visit::new(self.shared.clone(), self.from.clone());
        russh_sftp::server::run(channel.into_stream(), visit).await;
        Ok(())
    }

    async fn exec_request(
        &mut self,
        id: ChannelId,
        command: &[u8],
        session: &mut Session,
    ) -> Result<(), Self::Error> {
        let command = String::from_utf8_lossy(command).into_owned();
        let (Some(wish), Some(channel)) = (Wish::parse(&command), self.channels.remove(&id)) else {
            session.channel_failure(id)?;
            return Ok(());
        };
        session.channel_success(id)?;
        let (shared, from, handle) = (self.shared.clone(), self.from.clone(), session.handle());
        tokio::spawn(async move {
            let mut stream = channel.into_stream();
            let done = match wish {
                Wish::Put => shared.receive(&mut stream, &from).await,
                Wish::Get(path) => shared.give(&mut stream, &path, &from).await,
            };
            let code = match done {
                Ok(()) => 0,
                Err(reason) => {
                    // 1 is the mark of an error in this protocol.
                    let _ = stream.write_all(format!("\x01scp: {reason}\n").as_bytes()).await;
                    1
                }
            };
            let _ = stream.flush().await;
            // The device may have hung up already.
            let _ = handle.exit_status_request(id, code).await;
            let _ = handle.eof(id).await;
            let _ = handle.close(id).await;
        });
        Ok(())
    }
}

#[derive(Debug, PartialEq, Eq)]
enum Wish {
    Put,
    Get(String),
}

impl Wish {
    /// Reads `scp -v -t path`. Nothing else is ever run.
    fn parse(command: &str) -> Option<Self> {
        let mut words = command.split_whitespace();
        if words.next()?.rsplit('/').next()? != "scp" {
            return None;
        }
        let words: Vec<&str> = words.collect();
        let flags: String = words.iter().filter(|w| w.starts_with('-')).copied().collect();
        let path = words.iter().filter(|w| !w.starts_with('-')).copied().collect::<Vec<_>>().join(" ");
        match (flags.contains('t'), flags.contains('f')) {
            (true, false) => Some(Self::Put),
            (false, true) => Some(Self::Get(path.trim_matches(['"', '\'']).to_owned())),
            _ => None,
        }
    }
}

/// Only the last part of a path, without anything that could leave the folder.
pub fn safe_name(path: &str) -> Option<String> {
    let name = path.rsplit(['/', '\\']).next()?;
    let clean: String =
        name.chars().map(|c| if c.is_control() || r#"<>:"|?*"#.contains(c) { '_' } else { c }).collect();
    let clean = clean.trim_end_matches(['.', ' ']).to_owned();
    // Names that Windows reserves for devices.
    let stem = clean.split('.').next().unwrap_or_default().to_uppercase();
    let device = matches!(stem.as_str(), "CON" | "PRN" | "AUX" | "NUL")
        || (stem.len() == 4 && (stem.starts_with("COM") || stem.starts_with("LPT")));
    (!clean.is_empty() && !device && clean.len() < 200).then_some(clean)
}

/// A name that is still free: `file.tgz`, `file (2).tgz`...
pub(crate) fn free(folder: &Path, name: &str) -> PathBuf {
    free_unless(folder, name, |_| false)
}

fn free_unless(folder: &Path, name: &str, taken: impl Fn(&Path) -> bool) -> PathBuf {
    let (stem, end) = name.split_once('.').map_or((name, String::new()), |(a, b)| (a, format!(".{b}")));
    let names = std::iter::once(name.to_owned()).chain((2..).map(|n| format!("{stem} ({n}){end}")));
    let mut places = names.map(|n| folder.join(n));
    places.find(|p| !p.exists() && !taken(p)).unwrap_or_else(|| folder.join(name))
}

/// Takes in one file of a known size, and says where it is.
async fn store(
    s: &mut BufReader<&mut ChannelStream<Msg>>,
    slot: Slot,
    run: &mut Running,
    size: u64,
) -> Result<PathBuf, String> {
    let gone = |e: std::io::Error| e.to_string();
    let mut file = slot.begin().await.map_err(gone)?;
    s.write_all(&[0]).await.map_err(gone)?;
    let mut buffer = vec![0; 128 * 1024];
    let mut done = 0;
    while done < size {
        let room = buffer.len().min(usize::try_from(size - done).unwrap_or(usize::MAX));
        let n = s.read(&mut buffer[..room]).await.map_err(gone)?;
        if n == 0 {
            return Err("the connection ended early".into());
        }
        file.write_all(&buffer[..n]).await.map_err(gone)?;
        done += n as u64;
        run.reached(done);
    }
    file.flush().await.map_err(gone)?;
    drop(file);
    if s.read_u8().await.map_err(gone)? != 0 {
        return Err("the device reports an error".into());
    }
    slot.keep().await.map_err(gone)
}

impl Shared {
    async fn receive(self: &Arc<Self>, stream: &mut ChannelStream<Msg>, from: &str) -> Result<(), String> {
        let mut s = BufReader::new(stream);
        let gone = |e: std::io::Error| e.to_string();
        s.write_all(&[0]).await.map_err(gone)?;
        loop {
            let mut line = Vec::new();
            (&mut s).take(4096).read_until(b'\n', &mut line).await.map_err(gone)?;
            let line = String::from_utf8_lossy(&line).trim_end().to_owned();
            match line.as_bytes().first() {
                None => return Ok(()),
                // Times, and folders, whose files all land in the same place.
                Some(b'T' | b'D' | b'E') => s.write_all(&[0]).await.map_err(gone)?,
                Some(b'C') => {
                    let mut parts = line.splitn(3, ' ').skip(1);
                    let size =
                        parts.next().and_then(|s| s.parse::<u64>().ok()).ok_or("the size is missing")?;
                    let name = parts.next().and_then(safe_name).ok_or("this file name cannot be used")?;
                    let slot = Slot::new(self, &name);
                    let mut run = Running::start(self, slot.name(), from, false, size);
                    match store(&mut s, slot, &mut run, size).await {
                        Ok(to) => run.complete(&to, size),
                        Err(reason) => {
                            run.failed(&reason);
                            return Err(reason);
                        }
                    }
                    s.write_all(&[0]).await.map_err(gone)?;
                }
                Some(_) => return Err("unexpected message".into()),
            }
        }
    }

    async fn give(
        self: &Arc<Self>,
        stream: &mut ChannelStream<Msg>,
        path: &str,
        from: &str,
    ) -> Result<(), String> {
        let gone = |e: std::io::Error| e.to_string();
        let name = safe_name(path).ok_or("no such file")?;
        let mut file = tokio::fs::File::open(self.folder.join(&name))
            .await
            .map_err(|_| format!("{name}: no such file"))?;
        let meta = file.metadata().await.map_err(gone)?;
        if !meta.is_file() {
            return Err(format!("{name}: not a file"));
        }
        let size = meta.len();
        let ready = async |s: &mut ChannelStream<Msg>| match s.read_u8().await {
            Ok(0) => Ok(()),
            _ => Err("the device stopped".to_owned()),
        };
        ready(stream).await?;
        let run = Running::start(self, name.clone(), from, true, size);
        let sent = async {
            stream.write_all(format!("C0644 {size} {name}\n").as_bytes()).await.map_err(gone)?;
            ready(stream).await?;
            tokio::io::copy(&mut file, stream).await.map_err(gone)?;
            stream.write_all(&[0]).await.map_err(gone)?;
            ready(stream).await
        };
        let sent = sent.await;
        match &sent {
            Ok(()) => run.complete(&self.folder.join(&name), size),
            Err(reason) => run.failed(reason),
        }
        sent
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_copies_are_allowed() {
        assert_eq!(Wish::parse("scp -v -t /tmp/x"), Some(Wish::Put));
        assert_eq!(Wish::parse("/usr/bin/scp -f 'a b.tgz'"), Some(Wish::Get("a b.tgz".into())));
        for bad in ["", "sh -c scp", "scp x y", "scp -t -f x", "rm -t"] {
            assert_eq!(Wish::parse(bad), None, "{bad}");
        }
    }

    #[test]
    fn names_stay_inside_the_folder() {
        assert_eq!(safe_name("../../etc/passwd").as_deref(), Some("passwd"));
        assert_eq!(safe_name(r"C:\Windows\x:y.txt").as_deref(), Some("x_y.txt"));
        for bad in ["", "..", "a/", "nul", "COM1.txt", ". . ."] {
            assert_eq!(safe_name(bad), None, "{bad}");
        }
        let folder = tempfile::tempdir().unwrap();
        std::fs::write(folder.path().join("a.tar.gz"), "").unwrap();
        assert_eq!(free(folder.path(), "a.tar.gz"), folder.path().join("a (2).tar.gz"));
    }
}
