//! The same folder over SFTP, which newer versions of `scp` use instead of
//! their own protocol. Files can be added and fetched, nothing else.

use super::{Running, Shared, Slot, safe_name};
use russh_sftp::protocol::{
    Attrs, Data, File, FileAttributes, Handle, Name, OpenFlags, SftpHandle, Status, StatusCode,
};
use std::collections::HashMap;
use std::io::SeekFrom;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::UNIX_EPOCH;
use tokio::io::{AsyncReadExt, AsyncSeekExt, AsyncWriteExt};

/// Files one visitor can have open at the same time.
const MOST_OPEN: usize = 32;
/// What a single answer carries at most.
const MOST_READ: u32 = 256 * 1024;

enum Open {
    Incoming {
        file: tokio::fs::File,
        at: u64,
        slot: Slot,
        run: Running,
    },
    /// Nothing runs any more once the last piece was fetched.
    Outgoing {
        file: tokio::fs::File,
        size: u64,
        run: Option<Running>,
        path: PathBuf,
    },
    Folder {
        listed: bool,
    },
}

pub(super) struct Visit {
    shared: Arc<Shared>,
    from: String,
    open: HashMap<Vec<u8>, Open>,
    next: u64,
}

impl Visit {
    pub(super) fn new(shared: Arc<Shared>, from: String) -> Self {
        Self { shared, from, open: HashMap::new(), next: 0 }
    }

    fn keep(&mut self, id: u32, open: Open) -> Result<Handle, StatusCode> {
        if self.open.len() >= MOST_OPEN {
            return Err(StatusCode::Failure);
        }
        self.next += 1;
        let handle = self.next.to_be_bytes().to_vec();
        self.open.insert(handle.clone(), open);
        Ok(Handle { id, handle: handle.into() })
    }

    /// The file a path means, if there is one. `None` for the folder itself.
    async fn find(&self, path: &str) -> Result<Option<(String, FileAttributes)>, StatusCode> {
        if matches!(path.trim_matches('/'), "" | ".") {
            return Ok(None);
        }
        let name = safe_name(path).ok_or(StatusCode::NoSuchFile)?;
        let meta = tokio::fs::metadata(self.shared.folder.join(&name)).await;
        let meta = meta.ok().filter(std::fs::Metadata::is_file).ok_or(StatusCode::NoSuchFile)?;
        Ok(Some((name, attributes(&meta))))
    }
}

fn attributes(m: &std::fs::Metadata) -> FileAttributes {
    let changed = m.modified().ok().and_then(|t| t.duration_since(UNIX_EPOCH).ok());
    let changed = changed.and_then(|d| u32::try_from(d.as_secs()).ok());
    FileAttributes {
        size: Some(m.len()),
        permissions: Some(if m.is_dir() { 0o040_755 } else { 0o100_644 }),
        atime: changed,
        mtime: changed,
        ..FileAttributes::empty()
    }
}

fn root() -> FileAttributes {
    FileAttributes { permissions: Some(0o040_755), ..FileAttributes::empty() }
}

fn done(id: u32) -> Status {
    Status { id, status_code: StatusCode::Ok, error_message: "Ok".into(), language_tag: "en-US".into() }
}

impl russh_sftp::server::Handler for Visit {
    type Error = StatusCode;

    fn unimplemented(&self) -> StatusCode {
        StatusCode::PermissionDenied
    }

    async fn open(
        &mut self,
        id: u32,
        path: String,
        flags: OpenFlags,
        attrs: FileAttributes,
    ) -> Result<Handle, StatusCode> {
        let name = safe_name(&path).ok_or(StatusCode::NoSuchFile)?;
        if !flags.contains(OpenFlags::WRITE) {
            let (name, about) = self.find(&path).await?.ok_or(StatusCode::NoSuchFile)?;
            let path = self.shared.folder.join(&name);
            let file = tokio::fs::File::open(&path).await.map_err(|_| StatusCode::NoSuchFile)?;
            let size = about.size.unwrap_or(0);
            let run = Some(Running::start(&self.shared, name, &self.from, true, size));
            return self.keep(id, Open::Outgoing { file, size, run, path });
        }
        // What is there already is never replaced.
        let slot = Slot::new(&self.shared, &name);
        let file = slot.begin().await.map_err(|_| StatusCode::Failure)?;
        let run = Running::start(&self.shared, slot.name(), &self.from, false, attrs.size.unwrap_or(0));
        self.keep(id, Open::Incoming { file, at: 0, slot, run })
    }

    async fn close(&mut self, id: u32, handle: SftpHandle) -> Result<Status, StatusCode> {
        match self.open.remove(handle.as_bytes()).ok_or(StatusCode::Failure)? {
            Open::Folder { .. } | Open::Outgoing { run: None, .. } => {}
            Open::Outgoing { run: Some(run), .. } => run.failed("only a part was fetched"),
            Open::Incoming { mut file, slot, run, .. } => {
                let written = file.flush().await;
                let size = file.metadata().await.map_or(0, |m| m.len());
                drop(file);
                let kept = match written {
                    Ok(()) => slot.keep().await,
                    Err(e) => Err(e),
                };
                match kept {
                    Ok(to) => run.complete(&to, size),
                    Err(e) => {
                        run.failed(&e.to_string());
                        return Err(StatusCode::Failure);
                    }
                }
            }
        }
        Ok(done(id))
    }

    async fn read(&mut self, id: u32, handle: SftpHandle, offset: u64, len: u32) -> Result<Data, StatusCode> {
        let Some(Open::Outgoing { file, size, run, path }) = self.open.get_mut(handle.as_bytes()) else {
            return Err(StatusCode::Failure);
        };
        if offset >= *size {
            if let Some(run) = run.take() {
                run.complete(path, *size);
            }
            return Err(StatusCode::Eof);
        }
        file.seek(SeekFrom::Start(offset)).await.map_err(|_| StatusCode::Failure)?;
        let mut data = Vec::new();
        let n = file.take(u64::from(len.min(MOST_READ))).read_to_end(&mut data).await;
        match n {
            Ok(0) => Err(StatusCode::Eof),
            Ok(_) => Ok(Data { id, data }),
            Err(_) => Err(StatusCode::Failure),
        }
    }

    async fn write(
        &mut self,
        id: u32,
        handle: SftpHandle,
        offset: u64,
        data: Vec<u8>,
    ) -> Result<Status, StatusCode> {
        let Some(Open::Incoming { file, at, run, .. }) = self.open.get_mut(handle.as_bytes()) else {
            return Err(StatusCode::PermissionDenied);
        };
        if offset != *at {
            file.seek(SeekFrom::Start(offset)).await.map_err(|_| StatusCode::Failure)?;
        }
        file.write_all(&data).await.map_err(|_| StatusCode::Failure)?;
        *at = offset + data.len() as u64;
        run.reached(*at);
        Ok(done(id))
    }

    async fn stat(&mut self, id: u32, path: String) -> Result<Attrs, StatusCode> {
        Ok(Attrs { id, attrs: self.find(&path).await?.map_or_else(root, |f| f.1) })
    }

    async fn lstat(&mut self, id: u32, path: String) -> Result<Attrs, StatusCode> {
        self.stat(id, path).await
    }

    async fn fstat(&mut self, id: u32, handle: SftpHandle) -> Result<Attrs, StatusCode> {
        let attrs = match self.open.get(handle.as_bytes()).ok_or(StatusCode::Failure)? {
            Open::Folder { .. } => root(),
            Open::Incoming { file, .. } | Open::Outgoing { file, .. } => {
                attributes(&file.metadata().await.map_err(|_| StatusCode::Failure)?)
            }
        };
        Ok(Attrs { id, attrs })
    }

    /// Times and rights are accepted politely and ignored.
    async fn setstat(&mut self, id: u32, _: String, _: FileAttributes) -> Result<Status, StatusCode> {
        Ok(done(id))
    }

    async fn fsetstat(&mut self, id: u32, _: SftpHandle, _: FileAttributes) -> Result<Status, StatusCode> {
        Ok(done(id))
    }

    async fn opendir(&mut self, id: u32, path: String) -> Result<Handle, StatusCode> {
        match self.find(&path).await? {
            None => self.keep(id, Open::Folder { listed: false }),
            Some(_) => Err(StatusCode::NoSuchFile),
        }
    }

    async fn readdir(&mut self, id: u32, handle: SftpHandle) -> Result<Name, StatusCode> {
        let Some(Open::Folder { listed }) = self.open.get_mut(handle.as_bytes()) else {
            return Err(StatusCode::Failure);
        };
        if std::mem::replace(listed, true) {
            return Err(StatusCode::Eof);
        }
        let mut files = Vec::new();
        let mut list = tokio::fs::read_dir(&self.shared.folder).await.map_err(|_| StatusCode::Failure)?;
        while let Ok(Some(e)) = list.next_entry().await {
            if let Ok(m) = e.metadata().await
                && m.is_file()
                && files.len() < 5000
            {
                files.push(File::new(e.file_name().to_string_lossy().into_owned(), attributes(&m)));
            }
        }
        Ok(Name { id, files })
    }

    async fn realpath(&mut self, id: u32, path: String) -> Result<Name, StatusCode> {
        let name = match path.trim_matches('/') {
            "" | "." => "/".to_owned(),
            _ => format!("/{}", safe_name(&path).ok_or(StatusCode::NoSuchFile)?),
        };
        Ok(Name { id, files: vec![File::dummy(name)] })
    }
}
