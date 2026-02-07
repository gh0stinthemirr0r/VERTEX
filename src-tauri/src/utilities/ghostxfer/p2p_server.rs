// P2P SFTP Server for GHOSTXFER
// Enables peer-to-peer file transfers using embedded SFTP server

use std::collections::HashMap;
use std::net::SocketAddr;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use async_trait::async_trait;
use russh::server::{Auth, Handler, Msg, Server, Session};
use russh::{Channel, ChannelId, CryptoVec};
use russh_sftp::protocol::{
    FileAttributes, OpenFlags, StatusCode,
};

// Custom Name struct for SFTP directory entries (russh-sftp 2.0 changed their API)
#[derive(Debug, Clone)]
struct SftpName {
    filename: String,
    longname: String,
    attrs: FileAttributes,
}
use serde::{Deserialize, Serialize};
use tokio::io::{AsyncReadExt, AsyncSeekExt, AsyncWriteExt};
use tokio::sync::Mutex;

// ═══════════════════════════════════════════════════════════════════════════════
// Types
// ═══════════════════════════════════════════════════════════════════════════════

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct P2pServerInfo {
    pub running: bool,
    pub port: u16,
    pub root_path: String,
    pub local_ip: String,
    pub connected_clients: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct P2pStatus {
    pub server_running: bool,
    pub port: u16,
    pub connected_clients: usize,
    pub local_ip: String,
}

// ═══════════════════════════════════════════════════════════════════════════════
// Global State
// ═══════════════════════════════════════════════════════════════════════════════

lazy_static::lazy_static! {
    pub static ref P2P_SERVER: Arc<Mutex<Option<P2pServerState>>> = Arc::new(Mutex::new(None));
}

pub struct P2pServerState {
    pub port: u16,
    pub password: String,
    pub root_path: PathBuf,
    pub running: Arc<AtomicBool>,
    pub connected_clients: Arc<Mutex<usize>>,
    pub shutdown_tx: Option<tokio::sync::oneshot::Sender<()>>,
}

// ═══════════════════════════════════════════════════════════════════════════════
// SSH Server Implementation
// ═══════════════════════════════════════════════════════════════════════════════

struct P2pSshServer {
    password: String,
    root_path: PathBuf,
    connected_clients: Arc<Mutex<usize>>,
}

impl Server for P2pSshServer {
    type Handler = P2pSshHandler;

    fn new_client(&mut self, _addr: Option<SocketAddr>) -> Self::Handler {
        P2pSshHandler {
            password: self.password.clone(),
            root_path: self.root_path.clone(),
            connected_clients: self.connected_clients.clone(),
            sftp_handles: HashMap::new(),
            handle_counter: 0,
            authenticated: false,
        }
    }
}

// ═══════════════════════════════════════════════════════════════════════════════
// SSH Session Handler
// ═══════════════════════════════════════════════════════════════════════════════

struct P2pSshHandler {
    password: String,
    root_path: PathBuf,
    connected_clients: Arc<Mutex<usize>>,
    sftp_handles: HashMap<String, SftpHandle>,
    handle_counter: u64,
    authenticated: bool,
}

enum SftpHandle {
    File {
        path: PathBuf,
        file: tokio::fs::File,
        flags: OpenFlags,
    },
    Dir {
        path: PathBuf,
        entries: Vec<SftpName>,
        index: usize,
    },
}

#[async_trait]
impl Handler for P2pSshHandler {
    type Error = russh::Error;

    async fn channel_open_session(
        &mut self,
        _channel: Channel<Msg>,
        _session: &mut Session,
    ) -> Result<bool, Self::Error> {
        if self.authenticated {
            // Increment connected clients
            let mut count = self.connected_clients.lock().await;
            *count += 1;
            Ok(true)
        } else {
            Ok(false)
        }
    }

    async fn auth_password(
        &mut self,
        _user: &str,
        password: &str,
    ) -> Result<Auth, Self::Error> {
        if password == self.password {
            self.authenticated = true;
            Ok(Auth::Accept)
        } else {
            Ok(Auth::Reject { proceed_with_methods: None })
        }
    }

    async fn subsystem_request(
        &mut self,
        channel_id: ChannelId,
        name: &str,
        session: &mut Session,
    ) -> Result<(), Self::Error> {
        if name == "sftp" {
            session.channel_success(channel_id);
        } else {
            session.channel_failure(channel_id);
        }
        Ok(())
    }

    async fn data(
        &mut self,
        channel_id: ChannelId,
        data: &[u8],
        session: &mut Session,
    ) -> Result<(), Self::Error> {
        // Handle SFTP protocol messages
        if let Ok(response) = self.handle_sftp_data(data).await {
            session.data(channel_id, CryptoVec::from(response));
        }
        Ok(())
    }

    async fn channel_close(
        &mut self,
        _channel: ChannelId,
        _session: &mut Session,
    ) -> Result<(), Self::Error> {
        // Decrement connected clients
        let mut count = self.connected_clients.lock().await;
        if *count > 0 {
            *count -= 1;
        }
        Ok(())
    }
}

impl P2pSshHandler {
    async fn handle_sftp_data(&mut self, data: &[u8]) -> Result<Vec<u8>, String> {
        // Parse SFTP packet
        if data.len() < 5 {
            return Err("Invalid SFTP packet".to_string());
        }

        let packet_type = data[4];
        let request_id = if data.len() >= 9 {
            u32::from_be_bytes([data[5], data[6], data[7], data[8]])
        } else {
            0
        };

        match packet_type {
            // SSH_FXP_INIT (1)
            1 => self.handle_init(),
            // SSH_FXP_OPEN (3)
            3 => self.handle_open(data, request_id).await,
            // SSH_FXP_CLOSE (4)
            4 => self.handle_close(data, request_id).await,
            // SSH_FXP_READ (5)
            5 => self.handle_read(data, request_id).await,
            // SSH_FXP_WRITE (6)
            6 => self.handle_write(data, request_id).await,
            // SSH_FXP_OPENDIR (11)
            11 => self.handle_opendir(data, request_id).await,
            // SSH_FXP_READDIR (12)
            12 => self.handle_readdir(data, request_id).await,
            // SSH_FXP_STAT (17) / SSH_FXP_LSTAT (7)
            7 | 17 => self.handle_stat(data, request_id).await,
            // SSH_FXP_REALPATH (16)
            16 => self.handle_realpath(data, request_id).await,
            _ => self.status_response(request_id, StatusCode::OpUnsupported),
        }
    }

    fn handle_init(&self) -> Result<Vec<u8>, String> {
        // SSH_FXP_VERSION response
        let mut response = Vec::new();
        response.extend_from_slice(&[0, 0, 0, 5]); // length
        response.push(2); // SSH_FXP_VERSION
        response.extend_from_slice(&[0, 0, 0, 3]); // version 3
        Ok(response)
    }

    async fn handle_open(&mut self, data: &[u8], request_id: u32) -> Result<Vec<u8>, String> {
        if data.len() < 13 {
            return self.status_response(request_id, StatusCode::BadMessage);
        }

        // Parse path from SFTP packet
        let path_len = u32::from_be_bytes([data[9], data[10], data[11], data[12]]) as usize;
        if data.len() < 13 + path_len + 4 {
            return self.status_response(request_id, StatusCode::BadMessage);
        }

        let path_str = String::from_utf8_lossy(&data[13..13 + path_len]).to_string();
        let flags_offset = 13 + path_len;
        let pflags = u32::from_be_bytes([
            data[flags_offset],
            data[flags_offset + 1],
            data[flags_offset + 2],
            data[flags_offset + 3],
        ]);

        let full_path = self.resolve_path(&path_str);

        // Open file based on flags
        let file_result = if pflags & 0x0002 != 0 {
            // SSH_FXF_WRITE
            if pflags & 0x0008 != 0 {
                // SSH_FXF_CREAT
                tokio::fs::OpenOptions::new()
                    .write(true)
                    .create(true)
                    .truncate(pflags & 0x0010 != 0)
                    .open(&full_path)
                    .await
            } else {
                tokio::fs::OpenOptions::new()
                    .write(true)
                    .open(&full_path)
                    .await
            }
        } else {
            tokio::fs::File::open(&full_path).await
        };

        match file_result {
            Ok(file) => {
                let handle = self.create_handle();
                self.sftp_handles.insert(
                    handle.clone(),
                    SftpHandle::File {
                        path: full_path,
                        file,
                        flags: OpenFlags::empty(),
                    },
                );
                self.handle_response(request_id, &handle)
            }
            Err(_) => self.status_response(request_id, StatusCode::NoSuchFile),
        }
    }

    async fn handle_close(&mut self, data: &[u8], request_id: u32) -> Result<Vec<u8>, String> {
        if let Some(handle) = self.parse_handle(data) {
            self.sftp_handles.remove(&handle);
            self.status_response(request_id, StatusCode::Ok)
        } else {
            self.status_response(request_id, StatusCode::BadMessage)
        }
    }

    async fn handle_read(&mut self, data: &[u8], request_id: u32) -> Result<Vec<u8>, String> {
        let handle = match self.parse_handle(data) {
            Some(h) => h,
            None => return self.status_response(request_id, StatusCode::BadMessage),
        };

        let handle_len = 4 + handle.len();
        if data.len() < 9 + handle_len + 16 {
            return self.status_response(request_id, StatusCode::BadMessage);
        }

        let offset_start = 9 + handle_len;
        let offset = u64::from_be_bytes([
            data[offset_start],
            data[offset_start + 1],
            data[offset_start + 2],
            data[offset_start + 3],
            data[offset_start + 4],
            data[offset_start + 5],
            data[offset_start + 6],
            data[offset_start + 7],
        ]);
        let len_start = offset_start + 8;
        let len = u32::from_be_bytes([
            data[len_start],
            data[len_start + 1],
            data[len_start + 2],
            data[len_start + 3],
        ]) as usize;

        if let Some(SftpHandle::File { file, .. }) = self.sftp_handles.get_mut(&handle) {
            let mut buf = vec![0u8; len.min(65536)];
            if let Err(_) = file.seek(std::io::SeekFrom::Start(offset)).await {
                return self.status_response(request_id, StatusCode::Failure);
            }
            match file.read(&mut buf).await {
                Ok(0) => self.status_response(request_id, StatusCode::Eof),
                Ok(n) => {
                    buf.truncate(n);
                    self.data_response(request_id, &buf)
                }
                Err(_) => self.status_response(request_id, StatusCode::Failure),
            }
        } else {
            self.status_response(request_id, StatusCode::BadMessage)
        }
    }

    async fn handle_write(&mut self, data: &[u8], request_id: u32) -> Result<Vec<u8>, String> {
        let handle = match self.parse_handle(data) {
            Some(h) => h,
            None => return self.status_response(request_id, StatusCode::BadMessage),
        };

        let handle_len = 4 + handle.len();
        let offset_start = 9 + handle_len;

        if data.len() < offset_start + 12 {
            return self.status_response(request_id, StatusCode::BadMessage);
        }

        let offset = u64::from_be_bytes([
            data[offset_start],
            data[offset_start + 1],
            data[offset_start + 2],
            data[offset_start + 3],
            data[offset_start + 4],
            data[offset_start + 5],
            data[offset_start + 6],
            data[offset_start + 7],
        ]);

        let data_len_start = offset_start + 8;
        let data_len = u32::from_be_bytes([
            data[data_len_start],
            data[data_len_start + 1],
            data[data_len_start + 2],
            data[data_len_start + 3],
        ]) as usize;

        let write_data_start = data_len_start + 4;
        if data.len() < write_data_start + data_len {
            return self.status_response(request_id, StatusCode::BadMessage);
        }

        let write_data = &data[write_data_start..write_data_start + data_len];

        if let Some(SftpHandle::File { file, .. }) = self.sftp_handles.get_mut(&handle) {
            if let Err(_) = file.seek(std::io::SeekFrom::Start(offset)).await {
                return self.status_response(request_id, StatusCode::Failure);
            }
            match file.write_all(write_data).await {
                Ok(_) => self.status_response(request_id, StatusCode::Ok),
                Err(_) => self.status_response(request_id, StatusCode::Failure),
            }
        } else {
            self.status_response(request_id, StatusCode::BadMessage)
        }
    }

    async fn handle_opendir(&mut self, data: &[u8], request_id: u32) -> Result<Vec<u8>, String> {
        if data.len() < 13 {
            return self.status_response(request_id, StatusCode::BadMessage);
        }

        let path_len = u32::from_be_bytes([data[9], data[10], data[11], data[12]]) as usize;
        if data.len() < 13 + path_len {
            return self.status_response(request_id, StatusCode::BadMessage);
        }

        let path_str = String::from_utf8_lossy(&data[13..13 + path_len]).to_string();
        let full_path = self.resolve_path(&path_str);

        match tokio::fs::read_dir(&full_path).await {
            Ok(mut entries) => {
                let mut names = Vec::new();
                while let Ok(Some(entry)) = entries.next_entry().await {
                    if let Ok(meta) = entry.metadata().await {
                        let name = entry.file_name().to_string_lossy().to_string();
                        names.push(SftpName {
                            filename: name.clone(),
                            longname: name,
                            attrs: FileAttributes {
                                size: Some(meta.len()),
                                uid: None,
                                user: None,
                                gid: None,
                                group: None,
                                permissions: Some(if meta.is_dir() { 0o755 } else { 0o644 }),
                                atime: None,
                                mtime: None,
                            },
                        });
                    }
                }

                let handle = self.create_handle();
                self.sftp_handles.insert(
                    handle.clone(),
                    SftpHandle::Dir {
                        path: full_path,
                        entries: names,
                        index: 0,
                    },
                );
                self.handle_response(request_id, &handle)
            }
            Err(_) => self.status_response(request_id, StatusCode::NoSuchFile),
        }
    }

    async fn handle_readdir(&mut self, data: &[u8], request_id: u32) -> Result<Vec<u8>, String> {
        let handle = match self.parse_handle(data) {
            Some(h) => h,
            None => return self.status_response(request_id, StatusCode::BadMessage),
        };

        if let Some(SftpHandle::Dir { entries, index, .. }) = self.sftp_handles.get_mut(&handle) {
            if *index >= entries.len() {
                return self.status_response(request_id, StatusCode::Eof);
            }

            // Return up to 100 entries at a time
            let batch_size = 100.min(entries.len() - *index);
            let batch: Vec<_> = entries[*index..*index + batch_size].to_vec();
            *index += batch_size;

            self.names_response(request_id, &batch)
        } else {
            self.status_response(request_id, StatusCode::BadMessage)
        }
    }

    async fn handle_stat(&mut self, data: &[u8], request_id: u32) -> Result<Vec<u8>, String> {
        if data.len() < 13 {
            return self.status_response(request_id, StatusCode::BadMessage);
        }

        let path_len = u32::from_be_bytes([data[9], data[10], data[11], data[12]]) as usize;
        if data.len() < 13 + path_len {
            return self.status_response(request_id, StatusCode::BadMessage);
        }

        let path_str = String::from_utf8_lossy(&data[13..13 + path_len]).to_string();
        let full_path = self.resolve_path(&path_str);

        match tokio::fs::metadata(&full_path).await {
            Ok(meta) => {
                let attrs = FileAttributes {
                    size: Some(meta.len()),
                    uid: None,
                    user: None,
                    gid: None,
                    group: None,
                    permissions: Some(if meta.is_dir() { 0o755 } else { 0o644 }),
                    atime: None,
                    mtime: None,
                };
                self.attrs_response(request_id, &attrs)
            }
            Err(_) => self.status_response(request_id, StatusCode::NoSuchFile),
        }
    }

    async fn handle_realpath(&mut self, data: &[u8], request_id: u32) -> Result<Vec<u8>, String> {
        if data.len() < 13 {
            return self.status_response(request_id, StatusCode::BadMessage);
        }

        let path_len = u32::from_be_bytes([data[9], data[10], data[11], data[12]]) as usize;
        if data.len() < 13 + path_len {
            return self.status_response(request_id, StatusCode::BadMessage);
        }

        let path_str = String::from_utf8_lossy(&data[13..13 + path_len]).to_string();
        let full_path = self.resolve_path(&path_str);
        let canonical = full_path.to_string_lossy().to_string();

        let names = vec![SftpName {
            filename: canonical.clone(),
            longname: canonical,
            attrs: FileAttributes::default(),
        }];

        self.names_response(request_id, &names)
    }

    // Helper functions

    fn resolve_path(&self, path: &str) -> PathBuf {
        let cleaned = path.trim_start_matches('/');
        if cleaned.is_empty() || cleaned == "." {
            self.root_path.clone()
        } else {
            self.root_path.join(cleaned)
        }
    }

    fn create_handle(&mut self) -> String {
        self.handle_counter += 1;
        format!("h{}", self.handle_counter)
    }

    fn parse_handle(&self, data: &[u8]) -> Option<String> {
        if data.len() < 13 {
            return None;
        }
        let handle_len = u32::from_be_bytes([data[9], data[10], data[11], data[12]]) as usize;
        if data.len() < 13 + handle_len {
            return None;
        }
        Some(String::from_utf8_lossy(&data[13..13 + handle_len]).to_string())
    }

    fn status_response(&self, request_id: u32, code: StatusCode) -> Result<Vec<u8>, String> {
        let mut response = Vec::new();
        let code_num: u32 = match code {
            StatusCode::Ok => 0,
            StatusCode::Eof => 1,
            StatusCode::NoSuchFile => 2,
            StatusCode::PermissionDenied => 3,
            StatusCode::Failure => 4,
            StatusCode::BadMessage => 5,
            StatusCode::OpUnsupported => 8,
            _ => 4,
        };

        let message = match code {
            StatusCode::Ok => "Success",
            StatusCode::Eof => "End of file",
            StatusCode::NoSuchFile => "No such file",
            StatusCode::PermissionDenied => "Permission denied",
            StatusCode::Failure => "Failure",
            StatusCode::BadMessage => "Bad message",
            StatusCode::OpUnsupported => "Operation unsupported",
            _ => "Unknown error",
        };

        let msg_bytes = message.as_bytes();
        let total_len = 1 + 4 + 4 + 4 + msg_bytes.len() + 4;

        response.extend_from_slice(&(total_len as u32).to_be_bytes());
        response.push(101); // SSH_FXP_STATUS
        response.extend_from_slice(&request_id.to_be_bytes());
        response.extend_from_slice(&code_num.to_be_bytes());
        response.extend_from_slice(&(msg_bytes.len() as u32).to_be_bytes());
        response.extend_from_slice(msg_bytes);
        response.extend_from_slice(&0u32.to_be_bytes()); // empty language tag

        Ok(response)
    }

    fn handle_response(&self, request_id: u32, handle: &str) -> Result<Vec<u8>, String> {
        let handle_bytes = handle.as_bytes();
        let total_len = 1 + 4 + 4 + handle_bytes.len();

        let mut response = Vec::new();
        response.extend_from_slice(&(total_len as u32).to_be_bytes());
        response.push(102); // SSH_FXP_HANDLE
        response.extend_from_slice(&request_id.to_be_bytes());
        response.extend_from_slice(&(handle_bytes.len() as u32).to_be_bytes());
        response.extend_from_slice(handle_bytes);

        Ok(response)
    }

    fn data_response(&self, request_id: u32, data: &[u8]) -> Result<Vec<u8>, String> {
        let total_len = 1 + 4 + 4 + data.len();

        let mut response = Vec::new();
        response.extend_from_slice(&(total_len as u32).to_be_bytes());
        response.push(103); // SSH_FXP_DATA
        response.extend_from_slice(&request_id.to_be_bytes());
        response.extend_from_slice(&(data.len() as u32).to_be_bytes());
        response.extend_from_slice(data);

        Ok(response)
    }

    fn attrs_response(&self, request_id: u32, attrs: &FileAttributes) -> Result<Vec<u8>, String> {
        let mut attrs_data = Vec::new();
        let mut flags: u32 = 0;

        if attrs.size.is_some() {
            flags |= 0x00000001;
        }
        if attrs.permissions.is_some() {
            flags |= 0x00000004;
        }

        attrs_data.extend_from_slice(&flags.to_be_bytes());
        if let Some(size) = attrs.size {
            attrs_data.extend_from_slice(&size.to_be_bytes());
        }
        if let Some(perms) = attrs.permissions {
            attrs_data.extend_from_slice(&perms.to_be_bytes());
        }

        let total_len = 1 + 4 + attrs_data.len();

        let mut response = Vec::new();
        response.extend_from_slice(&(total_len as u32).to_be_bytes());
        response.push(105); // SSH_FXP_ATTRS
        response.extend_from_slice(&request_id.to_be_bytes());
        response.extend_from_slice(&attrs_data);

        Ok(response)
    }

    fn names_response(&self, request_id: u32, names: &[SftpName]) -> Result<Vec<u8>, String> {
        let mut names_data = Vec::new();
        names_data.extend_from_slice(&(names.len() as u32).to_be_bytes());

        for name in names {
            let filename_bytes = name.filename.as_bytes();
            let longname_bytes = name.longname.as_bytes();

            names_data.extend_from_slice(&(filename_bytes.len() as u32).to_be_bytes());
            names_data.extend_from_slice(filename_bytes);
            names_data.extend_from_slice(&(longname_bytes.len() as u32).to_be_bytes());
            names_data.extend_from_slice(longname_bytes);

            // Attrs
            let mut flags: u32 = 0;
            if name.attrs.size.is_some() {
                flags |= 0x00000001;
            }
            if name.attrs.permissions.is_some() {
                flags |= 0x00000004;
            }
            names_data.extend_from_slice(&flags.to_be_bytes());
            if let Some(size) = name.attrs.size {
                names_data.extend_from_slice(&size.to_be_bytes());
            }
            if let Some(perms) = name.attrs.permissions {
                names_data.extend_from_slice(&perms.to_be_bytes());
            }
        }

        let total_len = 1 + 4 + names_data.len();

        let mut response = Vec::new();
        response.extend_from_slice(&(total_len as u32).to_be_bytes());
        response.push(104); // SSH_FXP_NAME
        response.extend_from_slice(&request_id.to_be_bytes());
        response.extend_from_slice(&names_data);

        Ok(response)
    }
}

// ═══════════════════════════════════════════════════════════════════════════════
// Public API
// ═══════════════════════════════════════════════════════════════════════════════

pub async fn start_server(port: u16, password: String, root_path: PathBuf) -> Result<P2pServerInfo, String> {
    let mut state = P2P_SERVER.lock().await;

    if state.is_some() {
        return Err("Server already running".to_string());
    }

    let running = Arc::new(AtomicBool::new(true));
    let connected_clients = Arc::new(Mutex::new(0usize));
    let (shutdown_tx, mut shutdown_rx) = tokio::sync::oneshot::channel();

    // Generate server key
    let key = russh_keys::key::KeyPair::generate_ed25519();

    let config = russh::server::Config {
        keys: vec![key],
        ..Default::default()
    };

    let config = Arc::new(config);
    let running_clone = running.clone();
    let connected_clients_clone = connected_clients.clone();
    let password_clone = password.clone();
    let root_path_clone = root_path.clone();

    // Start server in background
    tokio::spawn(async move {
        let addr: std::net::SocketAddr = format!("0.0.0.0:{}", port)
            .parse()
            .expect("Invalid address");

        let mut server = P2pSshServer {
            password: password_clone,
            root_path: root_path_clone,
            connected_clients: connected_clients_clone,
        };

        tokio::select! {
            result = server.run_on_address(config, &addr) => {
                if let Err(e) = result {
                    log::error!("P2P server error: {:?}", e);
                }
            }
            _ = &mut shutdown_rx => {
                log::info!("P2P server shutdown requested");
            }
        }

        running_clone.store(false, Ordering::SeqCst);
    });

    let local_ip = get_local_ip().unwrap_or_else(|_| "unknown".to_string());

    *state = Some(P2pServerState {
        port,
        password,
        root_path: root_path.clone(),
        running,
        connected_clients,
        shutdown_tx: Some(shutdown_tx),
    });

    Ok(P2pServerInfo {
        running: true,
        port,
        root_path: root_path.to_string_lossy().to_string(),
        local_ip,
        connected_clients: 0,
    })
}

pub async fn stop_server() -> Result<(), String> {
    let mut state = P2P_SERVER.lock().await;

    if let Some(server_state) = state.take() {
        server_state.running.store(false, Ordering::SeqCst);
        if let Some(tx) = server_state.shutdown_tx {
            let _ = tx.send(());
        }
        Ok(())
    } else {
        Err("Server not running".to_string())
    }
}

pub async fn get_status() -> P2pStatus {
    let state = P2P_SERVER.lock().await;

    if let Some(ref server_state) = *state {
        let clients = *server_state.connected_clients.lock().await;
        P2pStatus {
            server_running: server_state.running.load(Ordering::SeqCst),
            port: server_state.port,
            connected_clients: clients,
            local_ip: get_local_ip().unwrap_or_else(|_| "unknown".to_string()),
        }
    } else {
        P2pStatus {
            server_running: false,
            port: 0,
            connected_clients: 0,
            local_ip: get_local_ip().unwrap_or_else(|_| "unknown".to_string()),
        }
    }
}

pub fn get_local_ip() -> Result<String, String> {
    // Try to get local IP by creating a UDP socket
    let socket = std::net::UdpSocket::bind("0.0.0.0:0")
        .map_err(|e| e.to_string())?;
    socket.connect("8.8.8.8:80")
        .map_err(|e| e.to_string())?;
    let local_addr = socket.local_addr()
        .map_err(|e| e.to_string())?;
    Ok(local_addr.ip().to_string())
}
