//! A simulated Panorama and firewalls that answer the real XML API.
//!
//! The lab exists so that everything in VERTEX can be tried and tested without
//! a firewall, through the same client and over the same protocol. Nothing it
//! says is ever mixed with data from a real device.

mod answers;
mod captures;
pub mod config;
mod console;
mod details;
mod logs;
mod machine;
mod network;
mod noise;
pub mod policy;
mod server;
mod support;
pub mod traffic;
pub mod tree;
pub mod vitals;
pub mod world;

pub use console::{Answer as ConsoleAnswer, Runner};
pub use machine::Fate;
pub use policy::PLANTED;
pub use server::ACCOUNTS;
pub use vitals::Trouble;

use machine::World;
use std::collections::HashMap;
use std::net::{Ipv4Addr, SocketAddr};
use std::sync::Arc;
use std::sync::atomic::Ordering;
use tokio::net::TcpListener;
use tokio::sync::watch;
use tokio_rustls::TlsAcceptor;

#[derive(Debug, thiserror::Error)]
pub enum LabError {
    #[error("the lab cannot listen: {0}")]
    Listen(#[from] std::io::Error),
    #[error("the lab cannot make a certificate: {0}")]
    Certificate(String),
}

/// Where one simulated device can be reached.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Endpoint {
    pub name: &'static str,
    pub serial: &'static str,
    pub model: &'static str,
    pub address: SocketAddr,
}

/// A running lab. It stops when dropped.
pub struct Lab {
    world: Arc<World>,
    endpoints: Vec<Endpoint>,
    stop: watch::Sender<bool>,
}

impl Lab {
    /// Starts every device on its own port of this machine. With `first_port`
    /// the ports are consecutive from there, otherwise the system picks them.
    pub async fn start(first_port: Option<u16>) -> Result<Self, LabError> {
        let world = Arc::new(World::new(server::now()));
        let (stop, stopped) = watch::channel(false);
        let mut endpoints = Vec::new();
        for (i, m) in world.machines.iter().enumerate() {
            let port = first_port.map_or(0, |p| p.saturating_add(i as u16));
            let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, port)).await?;
            let d = m.device;
            endpoints.push(Endpoint {
                name: d.name,
                serial: d.serial,
                model: d.model,
                address: listener.local_addr()?,
            });
            tokio::spawn(server::listen(world.clone(), i, listener, certificate(d.name)?, stopped.clone()));
        }
        Ok(Self { world, endpoints, stop })
    }

    /// Has every device say in its system information that it is simulated. No
    /// real one says so, and VERTEX marks what comes from it, however somebody
    /// connects to it.
    pub fn declare(&self) {
        self.world.declared.store(true, Ordering::Relaxed);
    }

    pub fn endpoints(&self) -> &[Endpoint] {
        &self.endpoints
    }

    pub fn endpoint(&self, name: &str) -> Option<&Endpoint> {
        self.endpoints.iter().find(|e| e.name == name)
    }

    /// Lets something go wrong, as if it had begun `ago` seconds ago.
    pub fn begin(&self, trouble: Trouble, ago: f64) {
        let mut all = self.world.troubles.write();
        all.retain(|(t, _)| *t != trouble);
        all.push((trouble, self.world.now() - ago));
    }

    /// Moves the clock of the lab forward, so that slow troubles can be
    /// followed without waiting for them.
    pub fn advance(&self, seconds: f64) {
        *self.world.ahead.write() += seconds.max(0.0);
    }

    pub fn end(&self, trouble: Trouble) {
        self.world.troubles.write().retain(|(t, _)| *t != trouble);
    }

    /// Gets in the way of requests, for tests of what happens then. It is given
    /// the name of the device and the fields of the request.
    pub fn meddle(
        &self,
        with: impl Fn(&str, &HashMap<String, String>) -> Option<Fate> + Send + Sync + 'static,
    ) {
        *self.world.meddler.write() = Some(Arc::new(with));
    }

    pub fn leave_alone(&self) {
        *self.world.meddler.write() = None;
    }

    /// What is going wrong, and for how many seconds.
    pub fn troubles(&self) -> Vec<(Trouble, f64)> {
        let now = self.world.now();
        self.world.troubles.read().iter().map(|(t, from)| (*t, now - from)).collect()
    }
}

impl Drop for Lab {
    fn drop(&mut self) {
        let _ = self.stop.send(true);
    }
}

/// A certificate the device signed itself, as new firewalls have.
fn certificate(name: &str) -> Result<TlsAcceptor, LabError> {
    let failed = |e: &dyn std::fmt::Display| LabError::Certificate(e.to_string());
    let mut params =
        rcgen::CertificateParams::new(vec![format!("{name}.lab.example")]).map_err(|e| failed(&e))?;
    params.distinguished_name.push(rcgen::DnType::CommonName, name);
    params.distinguished_name.push(rcgen::DnType::OrganizationName, "VERTEX lab");
    let year = i32::from(jiff::ZonedDateTime::now().year());
    params.not_before = rcgen::date_time_ymd(year - 1, 3, 1);
    params.not_after = rcgen::date_time_ymd(year + 9, 3, 1);
    let key = rcgen::KeyPair::generate().map_err(|e| failed(&e))?;
    let cert = params.self_signed(&key).map_err(|e| failed(&e))?;
    let private = rustls::pki_types::PrivateKeyDer::try_from(key.serialize_der()).map_err(|e| failed(&e))?;
    let config =
        rustls::ServerConfig::builder_with_provider(Arc::new(rustls::crypto::aws_lc_rs::default_provider()))
            .with_safe_default_protocol_versions()
            .map_err(|e| failed(&e))?
            .with_no_client_auth()
            .with_single_cert(vec![cert.der().clone()], private)
            .map_err(|e| failed(&e))?;
    Ok(TlsAcceptor::from(Arc::new(config)))
}
