//! The estate model.
//!
//! A running firewall, a Panorama, an exported XML file, a tech-support bundle
//! and a stored snapshot all become an [`Estate`]. Engines only ever see this
//! type, so an answer means the same thing wherever the configuration came from.

mod build;
pub mod catalog;
mod emit;
mod model;
mod objects;
mod resolve;
mod settings;
mod xref;

pub use build::{BuildError, rule_settings};
pub use catalog::Catalog;
pub use emit::{quote, set_commands, set_path};
pub use model::*;
pub use objects::{ObjectInfo, ObjectKey, ObjectKind};
pub use resolve::{
    AddressMatch, ApplicationMatch, Expansion, OpenFilter, Resolver, ServiceMatch, Symbol, SymbolKind,
    TagFilter,
};
pub use settings::Settings;
pub use xref::{Referrer, Unresolved, Usage, XrefIndex};
