//! Files on another machine, over SFTP.

use crate::dropbox::{free, safe_name};
use crate::ssh::{Connection, Target};
use crate::{Result, TermError};
use russh_sftp::client::SftpSession;
use russh_sftp::client::error::Error as SftpError;
use russh_sftp::protocol::StatusCode;
use serde::{Deserialize, Serialize};
use std::error::Error;
use std::path::{Path, PathBuf};
use tokio::io::{AsyncRead, AsyncReadExt, AsyncWriteExt};
use ts_rs::TS;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct RemoteFile {
    pub name: String,
    pub folder: bool,
    pub link: bool,
    #[ts(type = "number")]
    pub size: u64,
    /// Seconds since 1970.
    pub modified: u32,
    /// `rwxr-x---`
    pub rights: String,
}

/// An open SFTP session.
pub struct Files {
    session: SftpSession,
    connection: Connection,
}

/// What a file server answered, in words. Its own text only follows where the
/// code says nothing.
fn why(path: &str, e: &(dyn Error + 'static)) -> String {
    let inside = e.downcast_ref::<std::io::Error>().and_then(|e| e.get_ref());
    match inside.and_then(|e| e.downcast_ref()).or_else(|| e.downcast_ref()) {
        Some(SftpError::Status(s)) => match s.status_code {
            StatusCode::NoSuchFile => format!("there is no {path}"),
            StatusCode::PermissionDenied => format!("this user is not allowed to do that with {path}"),
            StatusCode::OpUnsupported => format!("this server cannot do that with {path}"),
            code if s.error_message.is_empty() || s.error_message == code.to_string() => {
                format!("this did not work with {path}")
            }
            _ => format!("{path}: {}", s.error_message),
        },
        Some(SftpError::Timeout) => "no answer in time".to_owned(),
        _ => format!("{path}: {e}"),
    }
}

/// Joins a folder and a name with a slash, whatever this computer uses.
pub fn join(folder: &str, name: &str) -> String {
    if folder.is_empty() { name.to_owned() } else { format!("{}/{name}", folder.trim_end_matches('/')) }
}

/// Makes a file under a name that is still free.
async fn create_free(folder: &Path, name: &str) -> std::io::Result<(tokio::fs::File, PathBuf)> {
    loop {
        let path = free(folder, name);
        match tokio::fs::File::create_new(&path).await {
            Ok(file) => return Ok((file, path)),
            // Somebody else was faster.
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {}
            Err(e) => return Err(e),
        }
    }
}

impl Files {
    pub async fn open(target: &Target) -> Result<Self> {
        let connection = Connection::open(target).await?;
        let channel = connection.channel().await?;
        channel.request_subsystem(true, "sftp").await.map_err(|e| connection.failed(e))?;
        let session = SftpSession::new(channel.into_stream())
            .await
            .map_err(|_| connection.failed("this device has no file service (SFTP)"))?;
        Ok(Self { session, connection })
    }

    fn failed(&self, path: &str, e: impl Error + 'static) -> TermError {
        self.connection.failed(why(path, &e))
    }

    pub async fn home(&self) -> Result<String> {
        self.session.canonicalize(".").await.map_err(|e| self.failed(".", e))
    }

    /// Folders first, then by name.
    pub async fn list(&self, folder: &str) -> Result<Vec<RemoteFile>> {
        let found = self.session.read_dir(folder).await.map_err(|e| self.failed(folder, e))?;
        let mut out: Vec<RemoteFile> = found
            .map(|f| {
                let m = f.metadata();
                RemoteFile {
                    name: f.file_name(),
                    folder: m.is_dir(),
                    link: m.is_symlink(),
                    size: m.len(),
                    modified: m.mtime.unwrap_or(0),
                    rights: m.permissions().to_string(),
                }
            })
            .filter(|f| f.name != "." && f.name != "..")
            .collect();
        out.sort_by_key(|f| (!f.folder, f.name.to_lowercase()));
        Ok(out)
    }

    /// Copies a file into a folder of this computer and says where it is. The
    /// other side cannot choose the place, and nothing is replaced.
    pub async fn fetch(
        &self,
        path: &str,
        folder: &Path,
        mut progress: impl FnMut(u64, u64),
    ) -> Result<PathBuf> {
        let name = safe_name(path)
            .ok_or_else(|| TermError::Failed(format!("{path} cannot be the name of a file here")))?;
        let mut source = self.session.open(path).await.map_err(|e| self.failed(path, e))?;
        let size = source.metadata().await.map(|m| m.len()).unwrap_or(0);
        let local = |e: std::io::Error| TermError::Failed(format!("{}: {e}", folder.display()));
        let (mut target, part) = create_free(folder, &format!("{name}.part")).await.map_err(local)?;
        let mut buffer = vec![0; 256 * 1024];
        let mut done = 0;
        let copied: Result<()> = async {
            loop {
                let n = source.read(&mut buffer).await.map_err(|e| self.failed(path, e))?;
                if n == 0 {
                    return Ok(());
                }
                target.write_all(&buffer[..n]).await.map_err(local)?;
                done += n as u64;
                progress(done, size);
            }
        }
        .await;
        let flushed = target.flush().await.map_err(local);
        drop(target);
        if let Err(e) = copied.and(flushed) {
            // Half a file is of no use to anybody.
            let _ = tokio::fs::remove_file(&part).await;
            return Err(e);
        }
        // It takes the place of an empty file, so that nobody else gets the name.
        let (_, to) = create_free(folder, &name).await.map_err(local)?;
        if let Err(e) = tokio::fs::rename(&part, &to).await {
            let _ = tokio::fs::remove_file(&part).await;
            let _ = tokio::fs::remove_file(&to).await;
            return Err(local(e));
        }
        Ok(to)
    }

    /// Copies a file from this computer.
    pub async fn send(&self, from: &Path, path: &str, progress: impl FnMut(u64, u64)) -> Result<u64> {
        let local = |e: std::io::Error| TermError::Failed(format!("{}: {e}", from.display()));
        let source = tokio::fs::File::open(from).await.map_err(local)?;
        let size = source.metadata().await.map_err(local)?.len();
        self.send_from(source, size, path, progress).await
    }

    /// The same with contents that are not in a file.
    pub async fn send_from(
        &self,
        mut source: impl AsyncRead + Unpin,
        size: u64,
        path: &str,
        mut progress: impl FnMut(u64, u64),
    ) -> Result<u64> {
        let mut target = self.session.create(path).await.map_err(|e| self.failed(path, e))?;
        let mut buffer = vec![0; 256 * 1024];
        let mut done = 0;
        loop {
            let n = source.read(&mut buffer).await.map_err(|e| self.failed(path, e))?;
            if n == 0 {
                break;
            }
            target.write_all(&buffer[..n]).await.map_err(|e| self.failed(path, e))?;
            done += n as u64;
            progress(done, size);
        }
        target.close().await.map_err(|e| self.failed(path, e))?;
        Ok(done)
    }

    pub async fn remove(&self, path: &str, folder: bool) -> Result<()> {
        let done =
            if folder { self.session.remove_dir(path).await } else { self.session.remove_file(path).await };
        done.map_err(|e| self.failed(path, e))
    }

    pub async fn rename(&self, from: &str, to: &str) -> Result<()> {
        self.session.rename(from, to).await.map_err(|e| self.failed(from, e))
    }

    pub async fn make_folder(&self, path: &str) -> Result<()> {
        self.session.create_dir(path).await.map_err(|e| self.failed(path, e))
    }
}
