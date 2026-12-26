//! The application behind the window, the command line and the browser.
//!
//! [`App`] holds the state, [`contract`] lists every request that can be made
//! of it, and [`AppEvent`] is what it says on its own. Whoever shows the
//! results only ever passes JSON back and forth.

mod app;
pub mod backup;
pub mod contract;
mod deeds;
mod events;
mod fault;
pub mod lab;
pub mod links;
pub mod models;
pub mod rpc;
pub mod watch;

pub use app::{App, Call, Keys, data_folder, private_folder};
pub use events::AppEvent;
pub use fault::{Fault, FaultKind, Result};
pub use rpc::general::all_licences as licences;
