//! What a device says about itself at one moment.

use parking_lot::Mutex;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use ts_rs::TS;
use vertex_panos::read::{
    ArpEntry, BgpPeerState, Counter, DataPlane, HaState, InterfaceCounters, InterfaceState, License,
    ManagementPlane, OspfNeighbour, PanoramaLink, Partition, RouteState, Sensor, SessionStats, SystemInfo,
    TimeSync, TunnelState, UserAgent,
};
use vertex_panos::{Client, JobStatus};

macro_rules! facts {
    ($($part:ident $field:ident $ty:ty, $client:ident => $read:expr;)+) => {
        /// One thing that can be asked.
        #[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, TS)]
        #[serde(rename_all = "camelCase")]
        pub enum Part { $($part),+ }

        impl Part {
            pub const ALL: &[Self] = &[$(Self::$part),+];

            pub fn name(self) -> &'static str {
                match self { $(Self::$part => stringify!($field)),+ }
            }
        }

        /// Answers, as far as they were asked for and given.
        #[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, TS)]
        #[serde(rename_all = "camelCase", default)]
        pub struct Facts {
            /// Milliseconds since 1970.
            #[ts(type = "number")]
            pub at: i64,
            $(pub $field: Option<$ty>,)+
            /// What could not be read, and why.
            pub missing: BTreeMap<String, String>,
        }

        impl Facts {
            /// Takes over everything the newer facts know.
            pub fn absorb(&mut self, newer: Self) {
                self.at = self.at.max(newer.at);
                $(if newer.$field.is_some() {
                    self.$field = newer.$field;
                    self.missing.remove(stringify!($field));
                })+
                self.missing.extend(newer.missing);
            }

            /// Whether the device has answered this.
            pub fn has(&self, part: Part) -> bool {
                match part { $(Part::$part => self.$field.is_some()),+ }
            }

            /// Whether it was asked, answered or not.
            pub fn knows(&self, part: Part) -> bool {
                self.has(part) || self.missing.contains_key(part.name())
            }

            /// Packets a second that a device as busy as this one drops without
            /// anything being wrong: late ones of connections that are over,
            /// scans, hosts that are gone. The more connections are opened, the
            /// more there are.
            pub fn usual_drops(&self) -> u64 {
                self.sessions.as_ref().map_or(0, |s| s.per_second / 20)
            }
        }

        async fn ask(client: &Client, part: Part, facts: &Mutex<Facts>) {
            match part {
                $(Part::$part => {
                    let $client = client;
                    let answer = $read.await;
                    let mut facts = facts.lock();
                    match answer {
                        Ok(value) => facts.$field = Some(value),
                        Err(e) => { facts.missing.insert(part.name().to_owned(), e.to_string()); }
                    }
                })+
            }
        }
    };
}

facts! {
    Info info SystemInfo, c => c.system_info();
    Time time TimeSync, c => c.time_sync();
    Pair pair HaState, c => c.ha_state();
    Sessions sessions SessionStats, c => c.session_stats();
    DataPlane data_plane DataPlane, c => c.data_plane(60);
    Management management ManagementPlane, c => c.management_plane();
    Partitions partitions Vec<Partition>, c => c.partitions();
    Sensors sensors Vec<Sensor>, c => c.sensors();
    Licenses licenses Vec<License>, c => c.licenses();
    Jobs jobs Vec<JobStatus>, c => c.jobs();
    Pending pending bool, c => c.pending_changes();
    Panorama panorama Vec<PanoramaLink>, c => c.panorama_links();
    Drops drops Vec<Counter>, c => c.drop_counters();
    Interfaces interfaces Vec<InterfaceState>, c => c.interfaces();
    Traffic traffic Vec<InterfaceCounters>, c => c.interface_counters();
    Arp arp Vec<ArpEntry>, c => c.arp();
    Routes routes Vec<RouteState>, c => c.routes();
    Bgp bgp Vec<BgpPeerState>, c => c.bgp_peers();
    Ospf ospf Vec<OspfNeighbour>, c => c.ospf_neighbours();
    Tunnels tunnels Vec<TunnelState>, c => c.tunnels();
    RemoteUsers remote_users u32, c => async { c.remote_users().await.map(|u| u.len() as u32) };
    KnownUsers known_users u32, c => async { c.user_mappings().await.map(|u| u.len() as u32) };
    Agents agents Vec<UserAgent>, c => c.user_agents();
}

impl Part {
    /// What Panorama can answer about itself.
    pub const PANORAMA: &[Self] = &[
        Self::Info,
        Self::Time,
        Self::Pair,
        Self::Management,
        Self::Partitions,
        Self::Sensors,
        Self::Licenses,
        Self::Jobs,
        Self::Pending,
    ];
}

/// Asks for several things at once. The client limits how many requests are
/// really under way.
pub async fn capture(client: &Client, parts: &[Part]) -> Facts {
    let facts = Mutex::new(Facts { at: jiff::Timestamp::now().as_millisecond(), ..Facts::default() });
    futures::future::join_all(parts.iter().map(|p| ask(client, *p, &facts))).await;
    facts.into_inner()
}
