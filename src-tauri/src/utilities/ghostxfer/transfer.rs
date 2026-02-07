// GHOSTXFER - Remote Transfer Protocols (SFTP, SCP, FTP)

use serde::{Deserialize, Serialize};
use ssh2::Session;
use std::io::{Read, Write};
use std::net::{TcpStream, ToSocketAddrs};
use std::path::Path;
use std::sync::Mutex;
use std::time::Duration;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ConnectionType {
    SFTP,
    SCP,
    FTP,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConnectionConfig {
    pub connection_type: ConnectionType,
    pub host: String,
    pub port: u16,
    pub username: String,
    pub password: Option<String>,
    pub private_key_path: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RemoteFileEntry {
    pub name: String,
    pub path: String,
    pub is_dir: bool,
    pub size: u64,
    pub modified: Option<String>,
    pub permissions: Option<String>,
}

pub struct SftpConnection {
    session: Session,
}

impl SftpConnection {
    pub fn connect(config: &ConnectionConfig) -> Result<Self, String> {
        // Resolve the address first
        let addr_str = format!("{}:{}", config.host, config.port);
        let addr = addr_str.to_socket_addrs()
            .map_err(|e| format!("Invalid address '{}': {}", addr_str, e))?
            .next()
            .ok_or_else(|| format!("Could not resolve address: {}", addr_str))?;

        // Connect with a 10-second timeout to fail fast on unreachable peers
        let tcp = TcpStream::connect_timeout(&addr, Duration::from_secs(10))
            .map_err(|e| {
                if e.kind() == std::io::ErrorKind::TimedOut {
                    format!("Connection timed out - peer at {} is not responding. Check that:\n  \
                        1. The peer's P2P server is running\n  \
                        2. The IP address is correct\n  \
                        3. No firewall is blocking port {}", config.host, config.port)
                } else if e.kind() == std::io::ErrorKind::ConnectionRefused {
                    format!("Connection refused - peer at {}:{} is not accepting connections. \
                        Make sure the P2P server is started on the peer.", config.host, config.port)
                } else {
                    format!("Failed to connect to {}:{}: {}", config.host, config.port, e)
                }
            })?;

        // Set read/write timeouts for the TCP stream
        tcp.set_read_timeout(Some(Duration::from_secs(30)))
            .map_err(|e| format!("Failed to set read timeout: {}", e))?;
        tcp.set_write_timeout(Some(Duration::from_secs(30)))
            .map_err(|e| format!("Failed to set write timeout: {}", e))?;

        let mut session = Session::new()
            .map_err(|e| format!("Failed to create session: {}", e))?;

        // Set SSH session timeout (in milliseconds)
        session.set_timeout(30000);

        session.set_tcp_stream(tcp);
        session.handshake()
            .map_err(|e| format!("SSH handshake failed: {}", e))?;

        // Authenticate
        if let Some(ref key_path) = config.private_key_path {
            session.userauth_pubkey_file(
                &config.username,
                None,
                Path::new(key_path),
                config.password.as_deref(),
            ).map_err(|e| format!("Key authentication failed: {}", e))?;
        } else if let Some(ref password) = config.password {
            session.userauth_password(&config.username, password)
                .map_err(|e| format!("Password authentication failed: {}", e))?;
        } else {
            return Err("No authentication method provided".to_string());
        }

        if !session.authenticated() {
            return Err("Authentication failed".to_string());
        }

        Ok(Self { session })
    }

    pub fn list_directory(&self, path: &str) -> Result<Vec<RemoteFileEntry>, String> {
        let sftp = self.session.sftp()
            .map_err(|e| format!("Failed to open SFTP channel: {}", e))?;

        let _dir = sftp.opendir(Path::new(path))
            .map_err(|e| format!("Failed to open directory: {}", e))?;

        let mut entries = Vec::new();

        for entry in sftp.readdir(Path::new(path))
            .map_err(|e| format!("Failed to read directory: {}", e))?
        {
            let (file_path, stat) = entry;
            let name = file_path.file_name()
                .map(|n| n.to_string_lossy().to_string())
                .unwrap_or_default();

            // Skip . and ..
            if name == "." || name == ".." {
                continue;
            }

            let is_dir = stat.is_dir();
            let size = stat.size.unwrap_or(0);

            let modified = stat.mtime.map(|t| {
                use chrono::{DateTime, Utc};
                let datetime: DateTime<Utc> = DateTime::from_timestamp(t as i64, 0)
                    .unwrap_or_default();
                datetime.format("%Y-%m-%d %H:%M:%S").to_string()
            });

            let permissions = stat.perm.map(|p| format!("{:o}", p));

            entries.push(RemoteFileEntry {
                name,
                path: file_path.to_string_lossy().to_string(),
                is_dir,
                size,
                modified,
                permissions,
            });
        }

        // Sort: directories first, then by name
        entries.sort_by(|a, b| {
            match (a.is_dir, b.is_dir) {
                (true, false) => std::cmp::Ordering::Less,
                (false, true) => std::cmp::Ordering::Greater,
                _ => a.name.to_lowercase().cmp(&b.name.to_lowercase()),
            }
        });

        Ok(entries)
    }

    pub fn download_file(&self, remote_path: &str, local_path: &str) -> Result<u64, String> {
        let sftp = self.session.sftp()
            .map_err(|e| format!("Failed to open SFTP channel: {}", e))?;

        let mut remote_file = sftp.open(Path::new(remote_path))
            .map_err(|e| format!("Failed to open remote file: {}", e))?;

        let mut local_file = std::fs::File::create(local_path)
            .map_err(|e| format!("Failed to create local file: {}", e))?;

        let mut buffer = [0u8; 65536];
        let mut total_bytes = 0u64;

        loop {
            let bytes_read = remote_file.read(&mut buffer)
                .map_err(|e| format!("Failed to read remote file: {}", e))?;

            if bytes_read == 0 {
                break;
            }

            local_file.write_all(&buffer[..bytes_read])
                .map_err(|e| format!("Failed to write local file: {}", e))?;

            total_bytes += bytes_read as u64;
        }

        Ok(total_bytes)
    }

    pub fn upload_file(&self, local_path: &str, remote_path: &str) -> Result<u64, String> {
        let sftp = self.session.sftp()
            .map_err(|e| format!("Failed to open SFTP channel: {}", e))?;

        let mut local_file = std::fs::File::open(local_path)
            .map_err(|e| format!("Failed to open local file: {}", e))?;

        let mut remote_file = sftp.create(Path::new(remote_path))
            .map_err(|e| format!("Failed to create remote file: {}", e))?;

        let mut buffer = [0u8; 65536];
        let mut total_bytes = 0u64;

        loop {
            let bytes_read = local_file.read(&mut buffer)
                .map_err(|e| format!("Failed to read local file: {}", e))?;

            if bytes_read == 0 {
                break;
            }

            remote_file.write_all(&buffer[..bytes_read])
                .map_err(|e| format!("Failed to write remote file: {}", e))?;

            total_bytes += bytes_read as u64;
        }

        Ok(total_bytes)
    }

    pub fn create_directory(&self, path: &str) -> Result<(), String> {
        let sftp = self.session.sftp()
            .map_err(|e| format!("Failed to open SFTP channel: {}", e))?;

        sftp.mkdir(Path::new(path), 0o755)
            .map_err(|e| format!("Failed to create directory: {}", e))?;

        Ok(())
    }

    pub fn delete_file(&self, path: &str) -> Result<(), String> {
        let sftp = self.session.sftp()
            .map_err(|e| format!("Failed to open SFTP channel: {}", e))?;

        sftp.unlink(Path::new(path))
            .map_err(|e| format!("Failed to delete file: {}", e))?;

        Ok(())
    }

    pub fn delete_directory(&self, path: &str) -> Result<(), String> {
        let sftp = self.session.sftp()
            .map_err(|e| format!("Failed to open SFTP channel: {}", e))?;

        sftp.rmdir(Path::new(path))
            .map_err(|e| format!("Failed to delete directory: {}", e))?;

        Ok(())
    }

    pub fn rename(&self, old_path: &str, new_path: &str) -> Result<(), String> {
        let sftp = self.session.sftp()
            .map_err(|e| format!("Failed to open SFTP channel: {}", e))?;

        sftp.rename(Path::new(old_path), Path::new(new_path), None)
            .map_err(|e| format!("Failed to rename: {}", e))?;

        Ok(())
    }

    pub fn stat(&self, path: &str) -> Result<RemoteFileEntry, String> {
        let sftp = self.session.sftp()
            .map_err(|e| format!("Failed to open SFTP channel: {}", e))?;

        let stat = sftp.stat(Path::new(path))
            .map_err(|e| format!("Failed to stat file: {}", e))?;

        let name = Path::new(path)
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_default();

        let modified = stat.mtime.map(|t| {
            use chrono::{DateTime, Utc};
            let datetime: DateTime<Utc> = DateTime::from_timestamp(t as i64, 0)
                .unwrap_or_default();
            datetime.format("%Y-%m-%d %H:%M:%S").to_string()
        });

        let permissions = stat.perm.map(|p| format!("{:o}", p));

        Ok(RemoteFileEntry {
            name,
            path: path.to_string(),
            is_dir: stat.is_dir(),
            size: stat.size.unwrap_or(0),
            modified,
            permissions,
        })
    }
}

// Connection manager to hold active connections
pub struct ConnectionManager {
    sftp_connections: Mutex<Vec<(String, SftpConnection)>>,
}

impl ConnectionManager {
    pub fn new() -> Self {
        Self {
            sftp_connections: Mutex::new(Vec::new()),
        }
    }

    pub fn add_sftp_connection(&self, id: String, conn: SftpConnection) {
        let mut connections = self.sftp_connections.lock().unwrap();
        connections.push((id, conn));
    }

    pub fn get_sftp_connection(&self, _id: &str) -> Option<&SftpConnection> {
        // This is a simplified version - in production you'd use better patterns
        None
    }

    pub fn remove_connection(&self, id: &str) {
        let mut connections = self.sftp_connections.lock().unwrap();
        connections.retain(|(conn_id, _)| conn_id != id);
    }
}

lazy_static::lazy_static! {
    pub static ref CONNECTION_MANAGER: ConnectionManager = ConnectionManager::new();
}
