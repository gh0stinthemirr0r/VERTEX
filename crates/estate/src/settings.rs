//! Device settings, looked up through template layers.

use crate::model::{Device, Estate};
use rustc_hash::FxHashSet;
use vertex_xml::NodeRef;

/// The settings that apply to one device, highest priority first.
///
/// Paths start below `<config>`; `entry` steps into the first entry, so
/// `devices/entry/deviceconfig/system` reads the same on every platform.
pub struct Settings<'e> {
    layers: Vec<NodeRef<'e>>,
}

impl Estate {
    pub fn settings(&self, device: &Device) -> Settings<'_> {
        Settings { layers: device.layers.iter().filter_map(|n| self.doc.node(*n)).collect() }
    }
}

impl<'e> Settings<'e> {
    pub fn node(&self, path: &str) -> Option<NodeRef<'e>> {
        self.layers.iter().find_map(|l| l.at(path))
    }

    pub fn text(&self, path: &str) -> Option<&'e str> {
        self.layers.iter().find_map(|l| l.text_at(path))
    }

    /// `None` when no layer sets it, so callers can apply the platform default.
    pub fn flag(&self, path: &str) -> Option<bool> {
        self.text(path).map(|t| t == "yes")
    }

    pub fn number(&self, path: &str) -> Option<u32> {
        self.text(path)?.parse().ok()
    }

    /// Entries under `path` from every layer; a higher layer hides equal names.
    pub fn entries(&self, path: &str) -> Vec<NodeRef<'e>> {
        let mut seen = FxHashSet::default();
        let all = self.layers.iter().filter_map(|l| l.at(path)).flat_map(|n| n.entries());
        all.filter(|e| seen.insert(e.name().unwrap_or_default())).collect()
    }
}
