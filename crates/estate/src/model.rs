use crate::catalog::{Catalog, Flags};
use rustc_hash::FxHashMap;
use serde::{Deserialize, Serialize};
use std::fmt;
use std::sync::Arc;
use ts_rs::TS;
use vertex_net::{Cidr, IpSet, ServiceSet};
use vertex_xml::{Doc, NodeId, NodeRef};

/// A shared, interned configuration name.
pub type Name = Arc<str>;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize, TS)]
pub struct ScopeId(pub u16);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize, TS)]
pub struct NetworkId(pub u16);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize, TS)]
pub struct DeviceId(pub u16);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum EstateKind {
    Firewall,
    Panorama,
}

/// A fully parsed configuration.
pub struct Estate {
    pub kind: EstateKind,
    pub hostname: Option<Name>,
    /// The `version` attribute of the configuration, e.g. `11.1.0`.
    pub config_version: Option<Name>,
    /// Shared first, then parents before children.
    pub scopes: Vec<Scope>,
    pub devices: Vec<Device>,
    pub networks: Vec<Network>,
    /// Problems found while reading: never fatal, always worth showing.
    pub notes: Vec<Note>,
    /// What is known about applications; replaced by device content when available.
    pub catalog: Arc<Catalog>,
    /// Application names rules mention, sorted and unique.
    pub apps_used: Vec<Name>,
    /// What somebody said about zones: that they lead outside, or do not. It
    /// counts more than what the configuration looks like.
    pub outside: Vec<(Name, bool)>,
    /// Whether this Panorama prefers the objects of ancestors to the overrides
    /// of the groups below them.
    pub ancestors_first: bool,
    pub doc: Arc<Doc>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Note {
    pub message: String,
    pub node: Option<NodeId>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum ScopeKind {
    Shared,
    DeviceGroup,
    Vsys,
}

/// A place objects and rules are defined: shared, a device group or a vsys.
pub struct Scope {
    pub id: ScopeId,
    pub name: Name,
    /// Display name, where a vsys has one.
    pub label: Option<Name>,
    pub kind: ScopeKind,
    pub parent: Option<ScopeId>,
    pub description: Option<Name>,
    pub objects: Objects,
    pub pre: Rulebase,
    pub local: Rulebase,
    pub post: Rulebase,
    /// Overridden or explicit `intrazone-default` and `interzone-default`.
    pub defaults: Vec<SecurityRule>,
    pub node: Option<NodeId>,
}

/// Where in the evaluation order a rulebase sits.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum Section {
    Pre,
    Local,
    Post,
    Default,
}

impl fmt::Display for Section {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Section::Pre => "pre",
            Section::Local => "local",
            Section::Post => "post",
            Section::Default => "default",
        })
    }
}

#[derive(Default)]
pub struct Rulebase {
    pub security: Vec<SecurityRule>,
    pub nat: Vec<NatRule>,
    pub pbf: Vec<PbfRule>,
    pub decryption: Vec<DecryptionRule>,
    pub other: Vec<OtherRule>,
}

impl Rulebase {
    pub fn is_empty(&self) -> bool {
        self.security.is_empty()
            && self.nat.is_empty()
            && self.pbf.is_empty()
            && self.decryption.is_empty()
            && self.other.is_empty()
    }
}

/// Fields every rule type carries.
#[derive(Debug, Clone, Default)]
pub struct RuleMeta {
    pub name: Name0,
    pub uuid: Option<Name>,
    pub description: Option<Name>,
    pub tags: Vec<Name>,
    pub group_tag: Option<Name>,
    pub schedule: Option<Name>,
    pub disabled: bool,
    /// Firewalls this rule is limited to, or excluded from.
    pub target: Vec<RuleTarget>,
    /// The same by tags that Panorama gives to firewalls.
    pub target_tags: Vec<Name>,
    pub target_negate: bool,
    pub node: NodeId,
    pub line: u32,
}

/// A firewall that Panorama limits a rule to.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct RuleTarget {
    pub serial: Name,
    /// Its virtual systems, all of them when empty.
    pub vsys: Vec<Name>,
}

impl RuleTarget {
    /// One text for each place, such as `000000000101/vsys2`.
    pub fn places(&self) -> Vec<Name> {
        if self.vsys.is_empty() {
            return vec![self.serial.clone()];
        }
        self.vsys.iter().map(|v| format!("{}/{v}", self.serial).as_str().into()).collect()
    }
}

/// A [`Name`] with a default, so rule structs can derive `Default`.
#[derive(Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Name0(pub Name);

impl Default for Name0 {
    fn default() -> Self {
        Self("".into())
    }
}

impl std::ops::Deref for Name0 {
    type Target = Name;
    fn deref(&self) -> &Name {
        &self.0
    }
}

impl fmt::Debug for Name0 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Debug::fmt(&self.0, f)
    }
}

impl fmt::Display for Name0 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// The match half of a rule, as written: unresolved names, `any` included.
#[derive(Debug, Clone, Default)]
pub struct RuleMatch {
    pub from: Vec<Name>,
    pub to: Vec<Name>,
    pub source: Vec<Name>,
    pub destination: Vec<Name>,
    pub negate_source: bool,
    pub negate_destination: bool,
    pub users: Vec<Name>,
    pub applications: Vec<Name>,
    pub services: Vec<Name>,
    pub categories: Vec<Name>,
    pub source_hip: Vec<Name>,
    pub destination_hip: Vec<Name>,
    /// Anything else that limits it, such as a mobile subscriber, by the name it
    /// has in the configuration and with the values it may have.
    pub others: Vec<(Name, Vec<Name>)>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, TS)]
#[serde(rename_all = "kebab-case")]
pub enum Action {
    Allow,
    Deny,
    Drop,
    ResetClient,
    ResetServer,
    ResetBoth,
}

impl Action {
    pub fn parse(s: &str) -> Option<Self> {
        Some(match s {
            "allow" => Self::Allow,
            "deny" => Self::Deny,
            "drop" => Self::Drop,
            "reset-client" => Self::ResetClient,
            "reset-server" => Self::ResetServer,
            "reset-both" => Self::ResetBoth,
            _ => return None,
        })
    }

    pub fn is_allow(self) -> bool {
        self == Self::Allow
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Allow => "allow",
            Self::Deny => "deny",
            Self::Drop => "drop",
            Self::ResetClient => "reset-client",
            Self::ResetServer => "reset-server",
            Self::ResetBoth => "reset-both",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, TS, Default)]
#[serde(rename_all = "camelCase")]
pub enum ZoneScope {
    /// Within and between the listed zones.
    #[default]
    Universal,
    /// Only within each source zone.
    Intrazone,
    /// Only between different zones.
    Interzone,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum Inspection {
    #[default]
    None,
    Group(Name),
    /// `(profile type, profile name)` pairs.
    Profiles(Vec<(ProfileKind, Name)>),
}

impl Inspection {
    pub fn is_none(&self) -> bool {
        match self {
            Self::None => true,
            Self::Group(_) => false,
            Self::Profiles(p) => p.is_empty(),
        }
    }
}

#[derive(Debug, Clone)]
pub struct SecurityRule {
    pub meta: RuleMeta,
    pub on: RuleMatch,
    pub action: Action,
    pub zones: ZoneScope,
    pub inspection: Inspection,
    pub log_start: bool,
    pub log_end: bool,
    pub log_forwarding: Option<Name>,
    /// Everything else that is set, such as marking, with its value. None of
    /// it says which sessions the rule matches.
    pub options: Vec<(Name, Name)>,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum SourceNat {
    #[default]
    None,
    /// Dynamic IP and port, to an interface address or a pool.
    DynamicIpPort {
        pool: Vec<Name>,
        interface: Option<Name>,
    },
    DynamicIp {
        pool: Vec<Name>,
    },
    StaticIp {
        to: Name,
        bidirectional: bool,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum DestinationNat {
    #[default]
    None,
    Static {
        to: Name,
        port: Option<u16>,
    },
    /// Destination resolved at session time (FQDN) or spread across a group.
    Dynamic {
        to: Name,
        port: Option<u16>,
    },
}

#[derive(Debug, Clone)]
pub struct NatRule {
    pub meta: RuleMeta,
    pub from: Vec<Name>,
    pub to: Vec<Name>,
    pub to_interface: Option<Name>,
    pub source: Vec<Name>,
    pub destination: Vec<Name>,
    pub service: Name,
    pub source_nat: SourceNat,
    pub destination_nat: DestinationNat,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PbfAction {
    Forward {
        interface: Option<Name>,
        next_hop: Option<Name>,
        watched: Option<Watched>,
    },
    Discard,
    /// Hands the session to another virtual system.
    ToVsys(Name),
    /// Skip policy-based forwarding for this traffic.
    None,
}

/// What has to answer for a forwarding rule to take new sessions.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Watched {
    /// The next hop, where nothing else is named.
    pub address: Option<Name>,
    /// Whether the rules after it are tried when there is no answer. If not,
    /// the routing table decides at once.
    pub skipped: bool,
}

#[derive(Debug, Clone)]
pub struct PbfRule {
    pub meta: RuleMeta,
    /// Zones or interfaces, depending on `from_interfaces`.
    pub from: Vec<Name>,
    pub from_interfaces: bool,
    pub on: RuleMatch,
    pub action: PbfAction,
    pub symmetric: bool,
}

#[derive(Debug, Clone)]
pub struct DecryptionRule {
    pub meta: RuleMeta,
    pub on: RuleMatch,
    pub decrypt: bool,
    pub kind: Name,
    pub profile: Option<Name>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum PolicyKind {
    Security,
    Nat,
    Pbf,
    Decryption,
    Authentication,
    Qos,
    Dos,
    AppOverride,
    TunnelInspect,
    PacketBroker,
    Sdwan,
}

impl PolicyKind {
    pub const ALL: [PolicyKind; 11] = [
        Self::Security,
        Self::Nat,
        Self::Pbf,
        Self::Decryption,
        Self::Authentication,
        Self::Qos,
        Self::Dos,
        Self::AppOverride,
        Self::TunnelInspect,
        Self::PacketBroker,
        Self::Sdwan,
    ];

    /// What people call rules of this kind.
    pub fn rules(self) -> &'static str {
        match self {
            Self::Security => "Security rules",
            Self::Nat => "NAT rules",
            Self::Pbf => "Policy-based forwarding rules",
            Self::Decryption => "Decryption rules",
            Self::Authentication => "Authentication rules",
            Self::Qos => "QoS rules",
            Self::Dos => "DoS protection rules",
            Self::AppOverride => "Application override rules",
            Self::TunnelInspect => "Tunnel inspection rules",
            Self::PacketBroker => "Packet broker rules",
            Self::Sdwan => "SD-WAN rules",
        }
    }

    /// Element name under a PAN-OS rulebase.
    pub fn tag(self) -> &'static str {
        match self {
            Self::Security => "security",
            Self::Nat => "nat",
            Self::Pbf => "pbf",
            Self::Decryption => "decryption",
            Self::Authentication => "authentication",
            Self::Qos => "qos",
            Self::Dos => "dos",
            Self::AppOverride => "application-override",
            Self::TunnelInspect => "tunnel-inspect",
            Self::PacketBroker => "network-packet-broker",
            Self::Sdwan => "sdwan",
        }
    }
}

/// Rule types that are listed and searched but not simulated.
#[derive(Debug, Clone)]
pub struct OtherRule {
    pub kind: PolicyKind,
    pub meta: RuleMeta,
    pub on: RuleMatch,
    /// Written into the rule itself, as application override rules do.
    pub ports: Option<ServiceSet>,
}

/// Identifies one rule in an estate.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize, TS)]
pub struct RuleRef {
    pub scope: ScopeId,
    pub section: Section,
    pub index: u32,
}

// ---------------------------------------------------------------- objects ---

/// Objects defined in one scope, in configuration order with a name index.
pub struct Table<T> {
    items: Vec<T>,
    index: FxHashMap<Name, u32>,
}

impl<T> Default for Table<T> {
    fn default() -> Self {
        Self { items: Vec::new(), index: FxHashMap::default() }
    }
}

impl<T> Table<T> {
    /// Adds an object. A repeated name replaces the earlier definition.
    pub(crate) fn push(&mut self, name: Name, item: T) {
        match self.index.get(&name) {
            Some(at) => self.items[*at as usize] = item,
            None => {
                self.index.insert(name, self.items.len() as u32);
                self.items.push(item);
            }
        }
    }

    pub fn get(&self, name: &str) -> Option<&T> {
        self.index.get(name).map(|i| &self.items[*i as usize])
    }

    pub fn contains(&self, name: &str) -> bool {
        self.index.contains_key(name)
    }

    pub fn iter(&self) -> std::slice::Iter<'_, T> {
        self.items.iter()
    }

    pub fn len(&self) -> usize {
        self.items.len()
    }

    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }
}

#[derive(Default)]
pub struct Objects {
    pub addresses: Table<Address>,
    pub address_groups: Table<AddressGroup>,
    pub services: Table<Service>,
    pub service_groups: Table<ServiceGroup>,
    pub applications: Table<Application>,
    pub application_groups: Table<ApplicationGroup>,
    pub application_filters: Table<ApplicationFilter>,
    pub external_lists: Table<ExternalList>,
    pub regions: Table<Region>,
    pub schedules: Table<Schedule>,
    pub tags: Table<Tag>,
    pub url_categories: Table<UrlCategory>,
    pub profiles: Vec<Profile>,
    pub profile_groups: Table<ProfileGroup>,
    pub log_forwarding: Table<LogForwarding>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AddressValue {
    Ip(IpSet),
    Fqdn(Name),
    /// Kept as written so it can be reported.
    Invalid,
}

#[derive(Debug, Clone)]
pub struct Address {
    pub name: Name,
    pub value: AddressValue,
    /// The value exactly as configured.
    pub text: Name,
    pub tags: Vec<Name>,
    pub description: Option<Name>,
    pub node: NodeId,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GroupMembers {
    Static(Vec<Name>),
    /// Tag expression such as `'web' and 'prod'`.
    Dynamic(Name),
}

#[derive(Debug, Clone)]
pub struct AddressGroup {
    pub name: Name,
    pub members: GroupMembers,
    pub tags: Vec<Name>,
    pub description: Option<Name>,
    pub node: NodeId,
}

#[derive(Debug, Clone)]
pub struct Service {
    pub name: Name,
    pub ports: ServiceSet,
    /// Set when the service also constrains source ports.
    pub source_ports: Option<Name>,
    pub text: Name,
    pub tags: Vec<Name>,
    pub description: Option<Name>,
    pub node: NodeId,
}

#[derive(Debug, Clone)]
pub struct ServiceGroup {
    pub name: Name,
    pub members: Vec<Name>,
    pub tags: Vec<Name>,
    pub node: NodeId,
}

#[derive(Debug, Clone)]
pub struct Application {
    pub name: Name,
    pub category: Option<Name>,
    pub subcategory: Option<Name>,
    pub technology: Option<Name>,
    pub risk: u8,
    pub flags: Flags,
    pub default_ports: Option<ServiceSet>,
    pub node: NodeId,
}

#[derive(Debug, Clone)]
pub struct ApplicationGroup {
    pub name: Name,
    pub members: Vec<Name>,
    pub node: NodeId,
}

#[derive(Debug, Clone, Default)]
pub struct ApplicationFilter {
    pub name: Name0,
    pub categories: Vec<Name>,
    pub subcategories: Vec<Name>,
    pub technologies: Vec<Name>,
    pub risks: Vec<u8>,
    /// Characteristics it asks for.
    pub flags: Flags,
    /// Applications it leaves out.
    pub exclude: Vec<Name>,
    /// It also asks for something that only the firewall can tell, such as a
    /// tag that comes with the content.
    pub undecided: bool,
    pub node: NodeId,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum ExternalListKind {
    Ip,
    Domain,
    Url,
    Predefined,
    Other,
}

#[derive(Debug, Clone)]
pub struct ExternalList {
    pub name: Name,
    pub kind: ExternalListKind,
    pub url: Option<Name>,
    pub node: NodeId,
}

#[derive(Debug, Clone)]
pub struct Region {
    pub name: Name,
    pub addresses: IpSet,
    pub node: NodeId,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ScheduleKind {
    Recurring,
    /// `YYYY/MM/DD@hh:mm` pairs, compared as text because they sort correctly.
    Windows(Vec<(Name, Name)>),
}

#[derive(Debug, Clone)]
pub struct Schedule {
    pub name: Name,
    pub kind: ScheduleKind,
    pub node: NodeId,
}

impl Schedule {
    /// End of the last window, when the schedule cannot recur.
    pub fn ends(&self) -> Option<&Name> {
        match &self.kind {
            ScheduleKind::Recurring => None,
            ScheduleKind::Windows(w) => w.iter().map(|(_, end)| end).max(),
        }
    }
}

#[derive(Debug, Clone)]
pub struct Tag {
    pub name: Name,
    pub color: Option<Name>,
    pub comments: Option<Name>,
    pub node: NodeId,
}

#[derive(Debug, Clone)]
pub struct UrlCategory {
    pub name: Name,
    pub entries: Vec<Name>,
    pub node: NodeId,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum ProfileKind {
    Virus,
    Spyware,
    Vulnerability,
    UrlFiltering,
    FileBlocking,
    Wildfire,
    DataFiltering,
    Decryption,
    ZoneProtection,
    Dos,
    Gtp,
    Sctp,
}

impl ProfileKind {
    pub const INSPECTION: [ProfileKind; 7] = [
        Self::Virus,
        Self::Spyware,
        Self::Vulnerability,
        Self::UrlFiltering,
        Self::FileBlocking,
        Self::Wildfire,
        Self::DataFiltering,
    ];

    pub fn tag(self) -> &'static str {
        match self {
            Self::Virus => "virus",
            Self::Spyware => "spyware",
            Self::Vulnerability => "vulnerability",
            Self::UrlFiltering => "url-filtering",
            Self::FileBlocking => "file-blocking",
            Self::Wildfire => "wildfire-analysis",
            Self::DataFiltering => "data-filtering",
            Self::Decryption => "decryption",
            Self::ZoneProtection => "zone-protection-profile",
            Self::Dos => "dos-protection",
            Self::Gtp => "gtp",
            Self::Sctp => "sctp",
        }
    }

    pub fn parse(tag: &str) -> Option<Self> {
        [Self::Decryption, Self::ZoneProtection, Self::Dos, Self::Gtp, Self::Sctp]
            .into_iter()
            .chain(Self::INSPECTION)
            .find(|k| k.tag() == tag)
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Virus => "Antivirus",
            Self::Spyware => "Anti-Spyware",
            Self::Vulnerability => "Vulnerability Protection",
            Self::UrlFiltering => "URL Filtering",
            Self::FileBlocking => "File Blocking",
            Self::Wildfire => "WildFire Analysis",
            Self::DataFiltering => "Data Filtering",
            Self::Decryption => "Decryption",
            Self::ZoneProtection => "Zone Protection",
            Self::Dos => "DoS Protection",
            Self::Gtp => "Mobile Network Protection",
            Self::Sctp => "SCTP Protection",
        }
    }
}

#[derive(Debug, Clone)]
pub struct Profile {
    pub kind: ProfileKind,
    pub name: Name,
    pub node: NodeId,
}

#[derive(Debug, Clone)]
pub struct ProfileGroup {
    pub name: Name,
    pub members: Vec<(ProfileKind, Name)>,
    /// Profiles that do not look at the content, or of a kind unknown here.
    pub others: Vec<(Name, Name)>,
    pub node: NodeId,
}

#[derive(Debug, Clone)]
pub struct LogForwarding {
    pub name: Name,
    /// Log types with at least one destination.
    pub log_types: Vec<Name>,
    pub node: NodeId,
}

// ---------------------------------------------------------------- devices ---

/// A firewall: the one a configuration came from, or one Panorama manages.
#[derive(Debug, Clone)]
pub struct Device {
    pub id: DeviceId,
    pub serial: Name,
    pub hostname: Option<Name>,
    /// `(vsys, scope)` for each virtual system and where its policy comes from.
    pub bindings: Vec<(Name, ScopeId)>,
    pub template_stack: Option<Name>,
    /// Everything it has, with the zones of every virtual system.
    pub network: Option<NetworkId>,
    /// What concerns each virtual system, if there are several.
    pub parts: Vec<(Name, NetworkId)>,
    /// `<config>` elements its settings come from, highest priority first.
    pub layers: Vec<NodeId>,
}

impl Device {
    pub fn label(&self) -> &Name {
        self.hostname.as_ref().unwrap_or(&self.serial)
    }

    /// The network as the policy of one virtual system sees it.
    pub fn network_of(&self, vsys: &Name) -> Option<NetworkId> {
        let part = self.parts.iter().find(|(v, _)| v == vsys);
        part.map(|(_, n)| *n).or(self.network)
    }
}

// ---------------------------------------------------------------- network ---

/// Interfaces, zones and routing for one device or template stack.
#[derive(Default)]
pub struct Network {
    pub name: Name0,
    pub interfaces: Vec<Interface>,
    pub zones: Vec<Zone>,
    pub routers: Vec<Router>,
    pub ipsec_tunnels: Vec<IpsecTunnel>,
    pub ike_gateways: Vec<IkeGateway>,
    /// GlobalProtect gateways and portals.
    pub remote_access: Vec<RemoteAccess>,
    pub management_profiles: Vec<ManagementProfile>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum InterfaceKind {
    Ethernet,
    Aggregate,
    Subinterface,
    Loopback,
    Tunnel,
    Vlan,
    /// Several ways to the same place, of which the firewall picks the best.
    Sdwan,
    Cellular,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum InterfaceMode {
    Layer3,
    Layer2,
    VirtualWire,
    Tap,
    Ha,
    AggregateMember,
    Unconfigured,
}

#[derive(Debug, Clone)]
pub struct Interface {
    pub name: Name,
    pub kind: InterfaceKind,
    pub mode: InterfaceMode,
    /// Interface address and its connected prefix.
    pub addresses: Vec<(std::net::IpAddr, Cidr)>,
    /// A provider gives it its address, by DHCP or PPPoE.
    pub dhcp: bool,
    /// The metric of the default route that comes with such an address.
    pub default_route: Option<u32>,
    pub vlan: Option<u16>,
    /// Absent where the zone belongs to another virtual system.
    pub zone: Option<Name>,
    pub vsys: Option<Name>,
    pub router: Option<Name>,
    pub management_profile: Option<Name>,
    pub aggregate: Option<Name>,
    pub comment: Option<Name>,
    pub node: NodeId,
}

#[derive(Debug, Clone)]
pub struct Zone {
    pub name: Name,
    pub vsys: Option<Name>,
    pub mode: InterfaceMode,
    pub interfaces: Vec<Name>,
    pub protection: Option<Name>,
    pub user_id: bool,
    pub packet_buffer_protection: bool,
    pub node: NodeId,
}

#[derive(Debug, Clone)]
pub enum NextHop {
    Address(std::net::IpAddr),
    Router(Name),
    Discard,
    /// Out of an interface with no gateway, or an unresolvable name.
    Unspecified,
}

#[derive(Debug, Clone)]
pub struct StaticRoute {
    pub name: Name,
    pub destination: Cidr,
    pub next_hop: NextHop,
    pub interface: Option<Name>,
    pub metric: u32,
    /// The administrative distance, where it is not the usual one.
    pub distance: Option<u32>,
    /// Whether traffic follows it. Some are only for multicast or for show.
    pub installed: bool,
    pub monitored: bool,
    pub node: NodeId,
}

#[derive(Debug, Clone, Default)]
pub struct BgpConfig {
    pub enabled: bool,
    pub router_id: Option<Name>,
    pub local_as: Option<Name>,
    pub peers: Vec<BgpPeer>,
}

#[derive(Debug, Clone)]
pub struct BgpPeer {
    pub name: Name,
    pub group: Name,
    pub address: Option<Name>,
    pub remote_as: Option<Name>,
    pub enabled: bool,
}

#[derive(Debug, Clone, Default)]
pub struct OspfConfig {
    pub enabled: bool,
    pub router_id: Option<Name>,
    /// `(area, interfaces)`.
    pub areas: Vec<(Name, Vec<Name>)>,
}

/// A virtual router, or a VRF of a logical router.
#[derive(Debug, Clone, Default)]
pub struct Router {
    pub name: Name0,
    pub interfaces: Vec<Name>,
    pub static_routes: Vec<StaticRoute>,
    pub bgp: BgpConfig,
    pub ospf: OspfConfig,
    /// Other protocols that bring routes, with the interfaces they run on.
    pub others: Vec<(Name, Vec<Name>)>,
    pub node: NodeId,
}

#[derive(Debug, Clone)]
pub struct IpsecTunnel {
    pub name: Name,
    pub interface: Option<Name>,
    pub gateway: Option<Name>,
    pub crypto_profile: Option<Name>,
    pub node: NodeId,
}

#[derive(Debug, Clone)]
pub struct IkeGateway {
    pub name: Name,
    pub peer: Option<Name>,
    pub interface: Option<Name>,
    pub version: Option<Name>,
    pub node: NodeId,
}

#[derive(Debug, Clone)]
pub struct RemoteAccess {
    pub name: Name,
    pub portal: bool,
    pub interface: Option<Name>,
    pub node: NodeId,
}

/// What a firewall itself answers on the interfaces that use this profile.
#[derive(Debug, Clone)]
pub struct ManagementProfile {
    pub name: Name,
    /// Tags of the services that are on, such as `https` and `ping`.
    pub services: Vec<Name>,
    /// Who may use them; empty means everybody.
    pub permitted: IpSet,
    pub node: NodeId,
}

impl Network {
    pub fn zone(&self, name: &str) -> Option<&Zone> {
        self.zones.iter().find(|z| &*z.name == name)
    }

    pub fn interface(&self, name: &str) -> Option<&Interface> {
        self.interfaces.iter().find(|i| &*i.name == name)
    }

    pub fn router(&self, name: &str) -> Option<&Router> {
        self.routers.iter().find(|r| &**r.name == name)
    }
}

impl Estate {
    /// Uses applications read from a device instead of the built-in table.
    pub fn with_catalog(mut self, catalog: Arc<Catalog>) -> Self {
        self.catalog = catalog;
        self
    }

    pub fn scope(&self, id: ScopeId) -> &Scope {
        &self.scopes[id.0 as usize]
    }

    pub fn scope_named(&self, name: &str) -> Option<&Scope> {
        self.scopes.iter().find(|s| &*s.name == name)
    }

    pub fn shared(&self) -> ScopeId {
        ScopeId(0)
    }

    /// `scope` and its ancestors, nearest first.
    pub fn lineage(&self, scope: ScopeId) -> Vec<ScopeId> {
        let mut out = Vec::with_capacity(4);
        let mut at = Some(scope);
        while let Some(id) = at {
            // A cyclic hierarchy is corrupt input, not a reason to hang.
            if out.contains(&id) {
                break;
            }
            out.push(id);
            at = self.scope(id).parent;
        }
        out
    }

    /// The same scopes in the order in which the name of an object is looked
    /// up: the nearest first, unless ancestors take precedence.
    pub fn lookup_order(&self, scope: ScopeId) -> Vec<ScopeId> {
        let mut out = self.lineage(scope);
        if self.ancestors_first {
            out.reverse();
        }
        out
    }

    /// What a name stands for when it is used in `scope`.
    pub fn find<'e, T>(
        &'e self,
        scope: ScopeId,
        table: impl Fn(&'e Objects) -> &'e Table<T>,
        name: &str,
    ) -> Option<&'e T> {
        self.lookup_order(scope).into_iter().find_map(|s| table(&self.scope(s).objects).get(name))
    }

    pub fn network(&self, id: NetworkId) -> &Network {
        &self.networks[id.0 as usize]
    }

    pub fn device(&self, id: DeviceId) -> &Device {
        &self.devices[id.0 as usize]
    }

    pub fn device_by_serial(&self, serial: &str) -> Option<&Device> {
        self.devices.iter().find(|d| &*d.serial == serial)
    }

    pub fn node(&self, id: NodeId) -> Option<NodeRef<'_>> {
        self.doc.node(id)
    }

    /// How a rule is written. The two that decide last count without being
    /// written anywhere.
    pub fn written(&self, rule: &RuleMeta) -> Option<NodeRef<'_>> {
        self.node(rule.node).filter(|n| n.tag() == "entry")
    }

    /// Whether a firewall has this from Panorama, where alone it can be changed.
    pub fn is_pushed(&self, node: NodeId) -> bool {
        let mut at = self.node(node).filter(|_| self.kind == EstateKind::Firewall);
        while let Some(n) = at {
            at = n.parent();
            if n.tag() == "panorama" && at.is_some_and(|p| p.parent().is_none()) {
                return true;
            }
        }
        false
    }

    pub fn rulebase(&self, scope: ScopeId, section: Section) -> Option<&Rulebase> {
        let s = self.scope(scope);
        match section {
            Section::Pre => Some(&s.pre),
            Section::Local => Some(&s.local),
            Section::Post => Some(&s.post),
            Section::Default => None,
        }
    }

    pub fn security_rule(&self, r: RuleRef) -> Option<&SecurityRule> {
        match r.section {
            Section::Default => self.scope(r.scope).defaults.get(r.index as usize),
            s => self.rulebase(r.scope, s)?.security.get(r.index as usize),
        }
    }

    /// Devices whose policy comes from `scope` or one of its descendants.
    pub fn devices_under(&self, scope: ScopeId) -> impl Iterator<Item = &Device> {
        self.devices.iter().filter(move |d| d.bindings.iter().any(|(_, s)| self.lineage(*s).contains(&scope)))
    }

    /// Networks of the virtual systems whose policy comes from `scope` or one of
    /// its descendants.
    pub fn networks_under(&self, scope: ScopeId) -> Vec<&Network> {
        let mut ids: Vec<NetworkId> = Vec::new();
        for d in &self.devices {
            let here = d.bindings.iter().filter(|(_, s)| self.lineage(*s).contains(&scope));
            ids.extend(here.filter_map(|(v, _)| d.network_of(v)));
        }
        ids.sort_unstable();
        ids.dedup();
        ids.into_iter().map(|n| self.network(n)).collect()
    }

    /// Every security rule in configuration order, default rules included.
    pub fn security_rules(&self) -> impl Iterator<Item = (RuleRef, &SecurityRule)> {
        self.scopes.iter().flat_map(|s| {
            let sections = [
                (Section::Pre, &s.pre.security),
                (Section::Local, &s.local.security),
                (Section::Post, &s.post.security),
                (Section::Default, &s.defaults),
            ];
            sections.into_iter().flat_map(move |(section, rules)| {
                rules
                    .iter()
                    .enumerate()
                    .map(move |(i, r)| (RuleRef { scope: s.id, section, index: i as u32 }, r))
            })
        })
    }
}
