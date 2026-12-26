//! The organisation the lab simulates.
//!
//! Every name is made up. Inside addresses are private; the outside uses only
//! the ranges reserved for documentation:
//!
//! * `192.0.2.0/24` is what the organisation publishes and where it connects,
//! * `198.51.100.0/24` stands for services on the internet,
//! * `203.0.113.0/24` stands for everybody else, `.192` and above hostile.

/// One simulated machine.
#[derive(Debug, Clone, Copy)]
pub struct Device {
    pub name: &'static str,
    pub serial: &'static str,
    pub model: &'static str,
    pub family: &'static str,
    pub version: &'static str,
    pub management: &'static str,
    /// Device group and template stack, when Panorama manages it.
    pub group: Option<&'static str>,
    pub stack: Option<&'static str>,
    /// The other half of a high-availability pair.
    pub peer: Option<&'static str>,
    pub active: bool,
    pub cores: u32,
    pub max_sessions: u64,
    /// Sessions and megabits per second in a normal working hour.
    pub sessions: f64,
    pub megabits: f64,
    /// Percent of data plane and management plane in a normal working hour.
    pub data_plane: f64,
    pub management_plane: f64,
    pub memory: f64,
}

pub const PANORAMA: Device = Device {
    name: "panorama-01",
    serial: "000000000001",
    model: "Panorama",
    family: "pc",
    version: "11.2.7",
    management: "10.20.250.5",
    group: None,
    stack: None,
    peer: None,
    active: true,
    cores: 16,
    max_sessions: 0,
    sessions: 0.0,
    megabits: 0.0,
    data_plane: 0.0,
    management_plane: 22.0,
    memory: 61.0,
};

const BASE: Device = Device {
    name: "",
    serial: "",
    model: "PA-440",
    family: "400",
    version: "11.1.10",
    management: "",
    group: None,
    stack: None,
    peer: None,
    active: true,
    cores: 4,
    max_sessions: 200_000,
    sessions: 4_000.0,
    megabits: 120.0,
    data_plane: 14.0,
    management_plane: 18.0,
    memory: 48.0,
};

const HQ: Device = Device {
    model: "PA-3430",
    family: "3400",
    group: Some("Headquarters"),
    stack: Some("HQ-Stack"),
    cores: 8,
    max_sessions: 2_500_000,
    sessions: 86_000.0,
    megabits: 2_900.0,
    data_plane: 38.0,
    management_plane: 24.0,
    memory: 57.0,
    ..BASE
};

const DC1: Device = Device {
    model: "PA-5420",
    family: "5400",
    group: Some("Datacenter-1"),
    stack: Some("DC1-Stack"),
    cores: 12,
    max_sessions: 9_000_000,
    sessions: 214_000.0,
    megabits: 9_400.0,
    data_plane: 44.0,
    management_plane: 31.0,
    memory: 63.0,
    ..BASE
};

pub const FIREWALLS: &[Device] = &[
    Device {
        name: "hq-fw-a",
        serial: "000000000101",
        management: "10.10.250.11",
        peer: Some("hq-fw-b"),
        ..HQ
    },
    Device {
        name: "hq-fw-b",
        serial: "000000000102",
        management: "10.10.250.12",
        peer: Some("hq-fw-a"),
        active: false,
        ..HQ
    },
    Device {
        name: "dc1-fw-a",
        serial: "000000000201",
        management: "10.20.250.11",
        peer: Some("dc1-fw-b"),
        ..DC1
    },
    Device {
        name: "dc1-fw-b",
        serial: "000000000202",
        management: "10.20.250.12",
        peer: Some("dc1-fw-a"),
        active: false,
        ..DC1
    },
    Device {
        name: "dc2-fw",
        serial: "000000000301",
        management: "10.30.250.11",
        group: Some("Datacenter-2"),
        stack: Some("DC2-Stack"),
        sessions: 96_000.0,
        megabits: 4_100.0,
        data_plane: 27.0,
        ..DC1
    },
    Device {
        name: "br1-fw",
        serial: "000000000401",
        management: "10.101.250.11",
        group: Some("Branches"),
        stack: Some("Branch-Stack"),
        ..BASE
    },
    Device {
        name: "br2-fw",
        serial: "000000000402",
        management: "10.102.250.11",
        version: "11.1.4-h7",
        group: Some("Branches"),
        stack: Some("Branch-Stack"),
        sessions: 2_600.0,
        megabits: 74.0,
        ..BASE
    },
    Device {
        name: "cloud-fw",
        serial: "000000000501",
        model: "PA-VM",
        family: "vm",
        version: "11.2.7",
        management: "10.60.250.11",
        group: Some("Cloud"),
        stack: Some("Cloud-Stack"),
        cores: 8,
        max_sessions: 1_200_000,
        sessions: 31_000.0,
        megabits: 860.0,
        data_plane: 24.0,
        ..BASE
    },
    Device {
        name: "ot-fw",
        serial: "000000000601",
        model: "PA-450",
        version: "10.2.13",
        management: "172.20.250.11",
        max_sessions: 300_000,
        sessions: 1_100.0,
        megabits: 22.0,
        data_plane: 6.0,
        ..BASE
    },
];

pub fn device(name: &str) -> Option<&'static Device> {
    FIREWALLS.iter().chain(std::iter::once(&PANORAMA)).find(|d| d.name == name || d.serial == name)
}

/// Device groups from the top down, each with its parent.
pub const GROUPS: &[(&str, Option<&str>)] = &[
    ("All-Sites", None),
    ("Campus", Some("All-Sites")),
    ("Headquarters", Some("Campus")),
    ("Branches", Some("Campus")),
    ("Datacenters", Some("All-Sites")),
    ("Datacenter-1", Some("Datacenters")),
    ("Datacenter-2", Some("Datacenters")),
    ("Cloud", Some("All-Sites")),
];

/// A group and its ancestors, nearest first.
pub fn lineage(group: &str) -> Vec<&'static str> {
    let mut out = Vec::new();
    let mut next = Some(group);
    while let Some((name, parent)) = next.and_then(|n| GROUPS.iter().find(|(g, _)| *g == n)) {
        out.push(*name);
        next = *parent;
    }
    out
}

/// Template stacks with their templates, highest priority first.
pub const STACKS: &[(&str, &[&str])] = &[
    ("HQ-Stack", &["HQ-Network", "Global"]),
    ("DC1-Stack", &["DC1-Network", "Datacenter-Base", "Global"]),
    ("DC2-Stack", &["DC2-Network", "Datacenter-Base", "Global"]),
    ("Branch-Stack", &["Branch-Network", "Global"]),
    ("Cloud-Stack", &["Cloud-Network", "Global"]),
];

/// Values the branch template leaves open, per firewall.
pub const VARIABLES: &[(&str, &[(&str, &str)])] = &[
    (
        "000000000401",
        &[
            ("$outside", "192.0.2.130/30"),
            ("$gateway", "192.0.2.129"),
            ("$users", "10.101.10.1/24"),
            ("$voice", "10.101.20.1/24"),
            ("$guest", "10.101.30.1/24"),
            ("$tunnel", "10.255.10.2/30"),
            ("$hub", "10.255.10.1"),
        ],
    ),
    (
        "000000000402",
        &[
            ("$outside", "192.0.2.134/30"),
            ("$gateway", "192.0.2.133"),
            ("$users", "10.102.10.1/24"),
            ("$voice", "10.102.20.1/24"),
            ("$guest", "10.102.30.1/24"),
            ("$tunnel", "10.255.10.6/30"),
            ("$hub", "10.255.10.5"),
        ],
    ),
];

/// A business application with a web, an application and a database tier.
#[derive(Debug, Clone, Copy)]
pub struct Service {
    pub key: &'static str,
    pub purpose: &'static str,
    /// Directory groups that may use it; nobody in particular when empty.
    pub groups: &'static str,
    pub tier_port: u16,
    pub database: &'static str,
    pub database_port: u16,
    /// Sessions per hour in a normal working hour.
    pub weight: f64,
    /// Also runs in the second data centre.
    pub twin: bool,
}

const fn service(
    key: &'static str,
    purpose: &'static str,
    groups: &'static str,
    tier_port: u16,
    database: (&'static str, u16),
    weight: f64,
    twin: bool,
) -> Service {
    Service { key, purpose, groups, tier_port, database: database.0, database_port: database.1, weight, twin }
}

const ORACLE: (&str, u16) = ("oracle", 1521);
const MSSQL: (&str, u16) = ("mssql-db", 1433);
const POSTGRES: (&str, u16) = ("postgres", 5432);
const MYSQL: (&str, u16) = ("mysql", 3306);
const MONGO: (&str, u16) = ("mongodb-base", 27017);

pub const SERVICES: &[Service] = &[
    service(
        "ERP",
        "Finance and purchasing",
        "lab\\grp-finance lab\\grp-operations",
        8443,
        ORACLE,
        5200.0,
        true,
    ),
    service("CRM", "Customer records", "lab\\grp-sales", 8443, MSSQL, 4100.0, true),
    service("HR", "Personnel records", "lab\\grp-hr", 9443, POSTGRES, 380.0, false),
    service("Payroll", "Salaries", "lab\\grp-hr lab\\grp-finance", 9443, MSSQL, 90.0, false),
    service("Intranet", "Internal news and forms", "", 8080, MYSQL, 7400.0, true),
    service("Wiki", "Documentation", "", 8090, POSTGRES, 3300.0, false),
    service("Tickets", "Service desk", "", 8080, POSTGRES, 2900.0, true),
    service("Source", "Source control", "lab\\grp-engineering", 8443, POSTGRES, 6100.0, false),
    service("Build", "Build and test automation", "lab\\grp-engineering", 8080, POSTGRES, 8800.0, false),
    service("Artifacts", "Package storage", "lab\\grp-engineering", 8081, POSTGRES, 5400.0, false),
    service("Logistics", "Shipping and tracking", "lab\\grp-operations", 7443, ORACLE, 1900.0, true),
    service("Warehouse", "Stock keeping", "lab\\grp-operations", 7443, MSSQL, 1700.0, false),
    service(
        "Quality",
        "Inspection results",
        "lab\\grp-operations lab\\grp-engineering",
        8088,
        MYSQL,
        420.0,
        false,
    ),
    service("Planning", "Production planning", "lab\\grp-operations", 7443, ORACLE, 640.0, false),
    service("Reports", "Business reports", "lab\\grp-finance lab\\grp-sales", 8443, MSSQL, 1200.0, true),
    service("Documents", "Contracts and records", "", 8443, MONGO, 2300.0, true),
    service("Billing", "Invoices", "lab\\grp-finance", 9443, ORACLE, 760.0, true),
    service("Booking", "Rooms and vehicles", "", 8080, MYSQL, 510.0, false),
    service("Learning", "Courses", "", 8080, MYSQL, 340.0, false),
    service("Drawings", "Design files", "lab\\grp-engineering", 8443, POSTGRES, 980.0, false),
];

impl Service {
    fn index(&self) -> usize {
        SERVICES.iter().position(|s| s.key == self.key).unwrap_or(0)
    }

    /// Host addresses of a tier (10 web, 20 application, 30 database).
    pub fn hosts(&self, tier: u8) -> Vec<(String, String)> {
        let label = match tier {
            10 => "WEB",
            20 => "APP",
            _ => "DB",
        };
        let sites: &[(&str, u8)] = if self.twin { &[("DC1", 20), ("DC2", 30)] } else { &[("DC1", 20)] };
        let hosts = sites.iter().flat_map(|(site, net)| {
            (0..2).map(move |n| {
                let host = 20 + self.index() * 4 + n;
                let name = format!("HOST-{site}-{}-{label}-{:02}", self.key.to_uppercase(), n + 1);
                (name, format!("10.{net}.{tier}.{host}"))
            })
        });
        hosts.collect()
    }
}
