//! PAN-OS configuration and API responses as compact, queryable documents.
//!
//! A [`Doc`] is an arena: nodes refer to each other by index, names are interned
//! and every node carries its source line and a hash of its whole subtree. That
//! makes "show me the evidence" and "what changed" cheap even on Panorama
//! configurations with millions of nodes.

mod diff;
mod doc;
mod parse;
mod write;

pub use diff::{Change, ChangeKind, Detail, diff};
pub use doc::{Children, Doc, NodeId, NodeRef, xpath_literal};
pub use parse::{MAX_DEPTH, XmlError};
pub use write::escape;
