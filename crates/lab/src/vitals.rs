//! How the machines are doing at any moment, incidents included.

use crate::noise::{key, unit, wave, working_day};
use crate::world::Device;
use serde::{Deserialize, Serialize};

/// Something going wrong, for as long as it is switched on.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, ts_rs::TS)]
#[serde(rename_all = "camelCase")]
pub enum Trouble {
    /// One outside address opens sessions as fast as it can.
    Flood,
    /// Packet buffers fill up a little more every minute.
    BufferLeak,
    /// The management plane runs out of memory.
    MemoryLeak,
    /// A cable or transceiver corrupts frames.
    BadLink,
    /// A provider's routing session keeps going down.
    UnstablePeer,
    /// The tunnel to a branch is down.
    TunnelDown,
    /// The standby firewall has a different configuration.
    OutOfSync,
    /// The agent that maps addresses to users cannot be reached.
    AgentDown,
    /// A branch has lost its line, and nobody can reach its firewall.
    CutOff,
}

impl Trouble {
    pub const ALL: [Self; 9] = [
        Self::Flood,
        Self::BufferLeak,
        Self::MemoryLeak,
        Self::BadLink,
        Self::UnstablePeer,
        Self::TunnelDown,
        Self::OutOfSync,
        Self::AgentDown,
        Self::CutOff,
    ];

    /// The machine it happens to.
    pub fn device(self) -> &'static str {
        match self {
            Self::Flood | Self::BufferLeak => "dc1-fw-a",
            Self::MemoryLeak => "dc2-fw",
            Self::BadLink => "br1-fw",
            Self::UnstablePeer | Self::TunnelDown | Self::OutOfSync | Self::AgentDown => "hq-fw-a",
            Self::CutOff => "br2-fw",
        }
    }

    pub fn title(self) -> &'static str {
        match self {
            Self::Flood => "Flood of new sessions",
            Self::BufferLeak => "Packet buffer leak",
            Self::MemoryLeak => "Management memory leak",
            Self::BadLink => "Damaged link",
            Self::UnstablePeer => "Unstable provider",
            Self::TunnelDown => "Branch tunnel down",
            Self::OutOfSync => "Pair out of step",
            Self::AgentDown => "User agent unreachable",
            Self::CutOff => "Branch cut off",
        }
    }

    /// What happens, in a sentence.
    pub fn about(self) -> &'static str {
        match self {
            Self::Flood => "One outside address opens sessions as fast as it can.",
            Self::BufferLeak => "Packet buffers fill up a little more every minute.",
            Self::MemoryLeak => "A process of the management plane keeps growing.",
            Self::BadLink => "A cable or transceiver corrupts frames.",
            Self::UnstablePeer => "The routing session with a provider keeps going down.",
            Self::TunnelDown => "The tunnel to a branch does not come up.",
            Self::OutOfSync => "The standby firewall has another configuration.",
            Self::AgentDown => "The agent that maps addresses to users cannot be reached.",
            Self::CutOff => "A branch has lost its line, and nobody can reach its firewall.",
        }
    }
}

/// Troubles switched on, each with the time it began.
pub type Troubles = Vec<(Trouble, f64)>;

/// Seconds since `trouble` began on `device`, if it has.
pub fn since(troubles: &Troubles, device: &str, trouble: Trouble, t: f64) -> Option<f64> {
    let hit = troubles.iter().find(|(k, from)| *k == trouble && *from <= t && k.device() == device);
    hit.map(|(_, from)| t - from)
}

#[derive(Debug, Clone, Default)]
pub struct Vitals {
    pub sessions: f64,
    pub per_second: f64,
    pub megabits: f64,
    pub packets: f64,
    /// Percent per core. The first does housekeeping only.
    pub cores: Vec<f64>,
    pub buffers: f64,
    pub descriptors: f64,
    pub management: f64,
    pub memory: f64,
    pub swap: f64,
}

pub fn vitals(d: &Device, t: f64, troubles: &Troubles) -> Vitals {
    let seed = key(d.name);
    let busy = working_day(t) / working_day(1_766_397_600.0);
    let sway = |k: u64, period: f64, by: f64| 1.0 + by * wave(seed ^ k, t, period);
    let level = busy * sway(1, 240.0, 0.07) * sway(2, 11.0, 0.03);
    let flood = since(troubles, d.name, Trouble::Flood, t).map_or(0.0, |s| (s / 45.0).min(1.0));
    let forwards = if d.active { 1.0 } else { 0.0 };
    let sessions = d.sessions * level + flood * d.max_sessions as f64 * 0.31;
    let per_second = (d.sessions / 32.0 * level * sway(3, 5.0, 0.12) + flood * 61_000.0) * forwards;
    let megabits = (d.megabits * level * sway(4, 7.0, 0.1) + flood * 420.0) * forwards;
    let load = d.data_plane * level * forwards + flood * 38.0 + 1.5;
    let cores = (0..d.cores).map(|c| {
        if c == 0 {
            return 0.0;
        }
        // Traffic never spreads evenly over the cores.
        let share = 0.86 + 0.28 * unit(&[seed, u64::from(c)]);
        let own = 1.0 + 0.16 * wave(seed ^ (u64::from(c) << 8), t, 4.0);
        (load * share * own).clamp(0.0, 100.0)
    });
    let leak = since(troubles, d.name, Trouble::BufferLeak, t).map_or(0.0, |s| s / 60.0 * 1.1);
    let grown = since(troubles, d.name, Trouble::MemoryLeak, t).map_or(0.0, |s| s / 60.0 * 0.6);
    let management = d.management_plane * (0.7 + 0.3 * busy) * sway(5, 13.0, 0.35);
    Vitals {
        sessions,
        per_second,
        megabits,
        packets: megabits * 1e6 / 8.0 / 710.0 + flood * 61_000.0,
        cores: cores.collect(),
        buffers: (2.0 + load * 0.06 + leak + flood * 24.0).min(97.0),
        descriptors: (3.0 + load * 0.09 + flood * 46.0).min(98.0),
        management: (management + grown * 0.4).clamp(1.0, 99.0),
        memory: (d.memory + 1.5 * wave(seed ^ 6, t, 900.0) + grown).min(97.0),
        swap: (grown - 20.0).clamp(0.0, 80.0),
    }
}

/// Bytes received and sent per second by an interface.
pub fn interface_rate(d: &Device, name: &str, t: f64, troubles: &Troubles) -> (f64, f64) {
    let v = vitals(d, t, troubles);
    let total = v.megabits * 1e6 / 8.0;
    let seed = key(name) ^ key(d.name);
    let share = 0.04 + 0.3 * unit(&[seed, 1]);
    let own = 1.0 + 0.2 * wave(seed, t, 9.0);
    let lean = 0.3 + 0.4 * unit(&[seed, 2]);
    (total * share * own * lean * 2.0, total * share * own * (1.0 - lean) * 2.0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::device;

    #[test]
    fn troubles_show_where_they_happen() {
        let (dc1, hq) = (device("dc1-fw-a").unwrap(), device("hq-fw-a").unwrap());
        let t = 1_766_397_600.0;
        let calm = vitals(dc1, t, &Vec::new());
        let on: Troubles = vec![(Trouble::Flood, t - 120.0), (Trouble::BufferLeak, t - 1800.0)];
        let bad = vitals(dc1, t, &on);
        assert!(bad.per_second > calm.per_second * 5.0 && bad.buffers > calm.buffers + 30.0);
        assert_eq!(vitals(hq, t, &on).sessions, vitals(hq, t, &Vec::new()).sessions);
        assert!(calm.cores.iter().all(|c| (0.0..=100.0).contains(c)));
        // Nothing has gone wrong yet at a time before it began.
        assert_eq!(vitals(dc1, t - 3600.0, &on).buffers, vitals(dc1, t - 3600.0, &Vec::new()).buffers);
    }
}
