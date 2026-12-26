//! Every request there is, declared once.
//!
//! The list below finds the function for a request and writes the TypeScript
//! that the window is checked against. Neither can say something the other
//! does not know.

use crate::app::Call;
use crate::events::AppEvent;
use crate::fault::{Fault, Result};
use crate::rpc::*;
use futures::future::BoxFuture;
use serde::de::DeserializeOwned;
use serde_json::Value;
use std::any::TypeId;
use std::collections::{BTreeMap, HashSet};
use std::fmt::Write;
use ts_rs::{Config, TS, TypeVisitor};

fn read<P: DeserializeOwned>(params: Value) -> Result<P> {
    serde_json::from_value(params).map_err(|e| Fault::input(format!("The request is not complete: {e}")))
}

macro_rules! contract {
    ($( $(#[doc = $doc:literal])* $name:literal => $f:path, $params:ty => $result:ty $(, each $item:ty)?; )*) => {
        pub(crate) fn route<'a>(call: &'a Call, method: &str, params: Value) -> Option<BoxFuture<'a, Result<String>>> {
            Some(match method {
                $($name => Box::pin(async move {
                    let out: $result = $f(call, read::<$params>(params)?).await?;
                    Ok(serde_json::to_string(&out)?)
                }),)*
                _ => return None,
            })
        }

        /// The name of every request and what it does.
        pub fn methods() -> Vec<(&'static str, &'static str)> {
            vec![$(($name, concat!($($doc),*).trim_ascii())),*]
        }

        fn declare(w: &mut Writer) {
            $(
                let item: Option<String> = None;
                $(let item = Some(w.name::<$item>()).or(item);)?
                w.method::<$params, $result>($name, concat!($($doc),*).trim_ascii(), item);
            )*
        }
    };
}

type List<T> = Vec<T>;

contract! {
    // ------------------------------------------------------------ the application
    /// Version, folders and how much is built in.
    "app.info" => general::info, Nothing => general::AppInfo;
    /// Somebody is using the window, so the vault stays open.
    "app.used" => general::used, Nothing => Nothing;
    "app.settings" => general::settings, Nothing => crate::watch::Settings;
    "app.setSettings" => general::set_settings, crate::watch::Settings => crate::watch::Settings;
    /// Something a window wants to remember, such as a layout.
    "app.preference" => general::preference, String => general::Preference;
    "app.setPreference" => general::set_preference, general::Preference => Nothing;
    /// Stops a request that is still running.
    "app.cancel" => general::cancel, String => bool;
    /// What VERTEX is made of, and under which terms.
    "app.licences" => general::licences, Nothing => String;
    /// What would be cut off if the application ended now, in words.
    "app.unfinished" => general::unfinished, Nothing => List<String>;
    /// Writes everything into one new file. Secrets stay encrypted.
    "app.backUp" => general::back_up, String => Nothing;
    /// Proves a backup. It takes the place of the data with the next start,
    /// and what it replaces is kept.
    "app.restore" => general::restore, FileIn => crate::backup::Backup;
    /// Takes that back.
    "app.keepData" => general::keep_data, Nothing => Nothing;
    /// Finds rules, objects, devices, commands, procedures and cases, and
    /// understands addresses and flows.
    "app.search" => general::search, general::SearchFor => List<general::Suggestion>;

    "vault.status" => general::vault_status, Nothing => vertex_vault::VaultStatus;
    "vault.change" => general::vault_change, general::VaultStep => vertex_vault::VaultStatus;

    /// What was done, by whom and when.
    "activity.list" => general::activity, vertex_store::ActivityQuery => List<vertex_store::Activity>;
    /// Whether an entry of the activity log was changed or removed.
    "activity.check" => general::check_activity, Nothing => vertex_store::ActivityCheck;

    // --------------------------------------------------------------- where from
    /// Every firewall, Panorama and file that can be looked at.
    "sources.list" => sources::list, Nothing => List<crate::links::Source>;
    "connections.list" => sources::connections, Nothing => List<crate::links::Connection>;
    /// The certificate a device shows, before trusting it.
    "connections.inspect" => sources::inspect, String => vertex_panos::Certificate;
    "connections.add" => sources::add, sources::NewConnection => crate::links::Connection;
    "connections.update" => sources::update, sources::ConnectionChange => crate::links::Connection;
    "connections.remove" => sources::remove, String => Nothing;
    /// Asks a device again what it is and what it manages.
    "connections.refresh" => sources::refresh, String => crate::links::Connection;
    /// Opens an exported configuration or a tech-support file.
    "files.import" => sources::import, FileIn => crate::links::Source;

    "lab.status" => sources::lab_status, Nothing => crate::lab::LabStatus;
    /// Starts a simulated Panorama with nine firewalls on this computer.
    "lab.start" => sources::lab_start, Nothing => crate::lab::LabStatus;
    "lab.stop" => sources::lab_stop, Nothing => crate::lab::LabStatus;
    /// Lets something go wrong in the lab, or ends it.
    "lab.trouble" => sources::lab_trouble, sources::TroubleSwitch => crate::lab::LabStatus;

    /// Reads the running configuration of a device.
    "config.fetch" => sources::fetch, String => sources::Fetched;
    "snapshots.list" => sources::snapshots, Option<String> => List<vertex_store::Snapshot>;
    "snapshots.describe" => sources::describe_snapshot, sources::SnapshotNote => vertex_store::Snapshot;
    "snapshots.remove" => sources::remove_snapshot, i64 => Nothing;
    "snapshots.export" => sources::export_snapshot, sources::SnapshotExport => FileOut;

    // ------------------------------------------------------------------- policy
    /// Device groups, virtual systems and firewalls of a configuration.
    "policy.outline" => policy::outline, crate::models::On => policy::Outline;
    /// Security rules in the order they are applied.
    "policy.rules" => policy::rules, policy::RuleQuery => policy::RulePage;
    "policy.filterHelp" => policy::filter_help, Nothing => List<vertex_engine::filter::FieldHelp>;
    /// Which rules can never match and which change nothing.
    "policy.assess" => policy::assess, crate::models::On => policy::Assessment;
    /// Reads from the firewalls how often each rule matched.
    "policy.readHits" => policy::read_hits, policy::HitsWanted => policy::HitsRead;
    "policy.rule" => policy::rule, policy::RuleQuestion => policy::RuleDetail;
    /// Finds the rule that a log entry or session names.
    "policy.named" => policy::named, policy::NamedRule => policy::FoundRule;
    /// Rules other than security: NAT, decryption, forwarding and so on.
    "policy.other" => policy::other, policy::OtherQuery => policy::OtherPage;
    "policy.otherRule" => policy::other_rule, policy::OtherQuestion => policy::OtherDetail;
    "policy.matrix" => policy::matrix, crate::models::On => vertex_engine::ZoneMatrix;
    /// Everything that can be reached from outside.
    "policy.exposure" => policy::exposure, crate::models::OnInFull => vertex_engine::Exposure;
    /// Says which zones lead outside, where that was not recognised.
    "policy.outside" => policy::outside, policy::ZoneSides => Nothing;
    /// What happens to all traffic of some kind.
    "policy.ask" => policy::ask, policy::AskPolicy => vertex_engine::Answer;
    "policy.zonesBehind" => policy::zones_behind, policy::WhereQuestion => policy::ZonesBehind;
    /// Everything one host may reach.
    "policy.reachable" => policy::reachable, policy::ReachQuestion => vertex_engine::Answer;
    /// Suggests a narrower rule from the sessions it let through.
    "policy.tighten" => audit::tighten, audit::TightenRequest => audit::Observed;

    "objects.list" => objects::list, objects::ObjectQuery => objects::ObjectPage;
    "objects.get" => objects::get, objects::ObjectQuestion => objects::ObjectDetail;
    /// Names that lead nowhere, twins and what nothing uses.
    "objects.review" => objects::review, crate::models::On => objects::ObjectReview;
    /// Everything that is known about an address.
    "objects.whereIs" => objects::where_is, objects::WhereIs => objects::Whereabouts;
    /// Names that fit what somebody is typing.
    "objects.complete" => objects::complete, objects::CompleteQuery => List<objects::Completion>;
    "objects.kinds" => objects::kinds, Nothing => List<(String, String)>;

    /// Follows one session through a firewall.
    "trace.packet" => trace::packet, trace::TraceRequest => trace::Traced;
    /// Follows one session from firewall to firewall.
    "trace.path" => trace::path, trace::PathRequest => vertex_engine::Path;
    /// Asks the firewall whether it would decide the same.
    "trace.confirm" => trace::confirm, trace::ConfirmRequest => trace::Confirmation;
    /// Real sessions and log entries like the one traced.
    "trace.evidence" => trace::evidence, trace::EvidenceRequest => trace::Evidence;

    "audit.catalogue" => audit::catalogue, Nothing => List<vertex_engine::audit::CheckInfo>;
    "audit.run" => audit::run, crate::models::OnInFull => audit::AuditResult;
    "audit.accept" => audit::accept, audit::NewException => List<audit::Exception>;
    "audit.exceptions" => audit::exceptions, Nothing => List<audit::Exception>;
    "audit.withdraw" => audit::withdraw, String => Nothing;

    // ------------------------------------------------------------------ changes
    /// What was written differently, and what that means for traffic.
    "change.compare" => change::compare, change::CompareRequest => change::Compared;
    /// Runs logged sessions through two policies.
    "change.replay" => change::replay, change::ReplayRequest => change::Replay;
    /// Works out the rule somebody needs, and what else it would do.
    "change.propose" => change::propose, change::Wish => change::Proposal;
    /// Rules and objects that can go without changing anything.
    "change.cleanup" => change::cleanup, change::CleanupRequest => change::Cleanup;
    /// Writes a change into the candidate configuration of a device.
    "change.apply" => change::apply, change::ApplyRequest => change::Applied;
    /// Takes back everything that was not committed.
    "change.pending" => change::pending, String => change::Pending;
    "change.discard" => change::discard, String => Nothing;
    /// Makes the candidate configuration the running one.
    "change.commit" => change::commit, change::CommitRequest => change::Committed;

    /// Statements about traffic that have to stay true.
    "guards.list" => guards::all, Nothing => List<guards::Guard>;
    "guards.save" => guards::save, guards::Guard => guards::Guard;
    "guards.remove" => guards::remove, String => Nothing;
    /// Understands statements written as text, without saving them.
    "guards.read" => guards::read, String => List<guards::Guard>;
    /// All statements as text, which a pipeline can read as well.
    "guards.write" => guards::write, Nothing => String;
    /// Replaces all statements by those in a text.
    "guards.replace" => guards::replace, String => List<guards::Guard>;
    /// Proves for all traffic whether the statements hold.
    "guards.check" => guards::check, guards::GuardCheck => List<guards::GuardResult>;

    // ------------------------------------------------------------------ devices
    /// Examines devices one by one.
    "fleet.check" => device::check_fleet, List<String> => List<device::DeviceCheck>, each device::DeviceCheck;
    "device.facts" => device::facts, device::FactsRequest => vertex_diag::Facts;
    "device.health" => device::health, String => device::DeviceCheck;
    /// Keeps the state of a device, to compare with later.
    "device.keep" => device::keep, device::KeepRequest => device::Keepsake;
    "device.kept" => device::kept, Option<String> => List<device::Keepsake>;
    "device.dropKept" => device::drop_kept, String => Nothing;
    "device.compareKept" => device::compare_kept, device::CompareFacts => device::ComparedFacts;
    "logs.query" => device::logs, device::LogRequest => device::LogPage;
    "logs.kinds" => device::log_kinds, Nothing => List<vertex_panos::logs::LogKind>;
    "sessions.list" => device::sessions, device::SessionRequest => List<vertex_panos::read::SessionState>;
    "commands.list" => device::commands, Nothing => List<vertex_diag::CommandInfo>;
    /// Runs commands on one or many devices.
    "commands.run" => device::run, device::RunRequest => List<device::Printout>, each device::Printout;
    /// The XML a command becomes for the API.
    "commands.translate" => device::translate, String => String;
    "api.raw" => device::raw, device::RawRequest => device::RawReply;

    // ----------------------------------------------------------------- watching
    "observe.switch" => observe::switch, observe::WatchSwitch => Nothing;
    "observe.hurry" => observe::hurry, String => Nothing;
    "observe.state" => observe::state, String => observe::Watching;
    "observe.all" => observe::all, Nothing => List<observe::WatchLine>;
    "observe.series" => observe::series, observe::SeriesRequest => List<observe::MetricSeries>;
    /// What was different during a time span.
    "observe.explain" => observe::explain, observe::SpanRequest => observe::Explanation;
    "observe.signatures" => observe::signatures, Nothing => List<vertex_signal::Signature>;
    "observe.history" => observe::history, Option<String> => observe::AlertHistory;

    // ----------------------------------------------------------------- networks
    "network.bgpRoutes" => network::bgp_routes, network::BgpRequest => List<vertex_panos::read::BgpRoute>;
    "network.ospfDatabase" => network::ospf_database, String => List<vertex_panos::read::OspfLsa>;
    "network.userMappings" => network::user_mappings, String => List<vertex_panos::read::UserMapping>;
    "network.remoteUsers" => network::remote_users, String => List<vertex_panos::read::RemoteUser>;
    /// Whether rules that name users really match.
    "network.userRules" => network::user_rules, crate::models::On => network::UserRules;
    /// How firewalls hang together.
    "network.topology" => network::topology, List<String> => network::Topology;
    /// Every network that is known, and where they collide.
    "network.plan" => network::plan, List<String> => network::AddressPlan;
    "network.importPlan" => network::import_plan, FileIn => network::Imported;
    "network.clearPlan" => network::clear_plan, Nothing => Nothing;

    // ---------------------------------------------------------------- diagnosis
    "runbooks.list" => diagnose::runbooks, Nothing => List<vertex_diag::Runbook>;
    "runbooks.step" => diagnose::step, diagnose::StepRequest => vertex_diag::StepResult;
    "runbooks.conclude" => diagnose::conclude, diagnose::ConcludeRequest => vertex_diag::Conclusion;
    /// What the counters of the data plane mean.
    "runbooks.counters" => diagnose::counters, Nothing => List<vertex_diag::CounterInfo>;

    "bundles.open" => diagnose::open_bundle, String => diagnose::BundleInfo;
    "bundles.text" => diagnose::bundle_text, diagnose::BundleText => diagnose::TextPart;
    "bundles.search" => diagnose::search_bundle, diagnose::BundleSearch => vertex_diag::FoundLines;
    "bundles.health" => diagnose::bundle_health, String => List<vertex_diag::Health>;
    /// Has a firewall collect a tech-support file, and opens it. Takes minutes.
    "bundles.fetch" => diagnose::fetch_bundle, String => crate::links::Source;

    "captures.open" => diagnose::open_capture, FileIn => diagnose::OpenCapture;
    /// Names of the captures on a firewall, and one of them opened.
    "captures.remote" => diagnose::remote_captures, String => List<String>;
    "captures.fetch" => diagnose::fetch_capture, diagnose::RemoteCapture => diagnose::OpenCapture;
    "captures.close" => diagnose::close_capture, String => Nothing;
    "captures.conversations" => diagnose::conversations, String => List<vertex_tools::capture::Conversation>;
    "captures.packets" => diagnose::packets, diagnose::PacketQuery => vertex_tools::capture::PacketPage;
    "captures.packet" => diagnose::packet, diagnose::OnePacket => vertex_tools::capture::PacketDetail;
    "captures.stream" => diagnose::stream, diagnose::OnePacket => List<(bool, String)>;
    /// Compares captures of the stages a firewall can record.
    "captures.stages" => diagnose::stages, List<diagnose::StageFile> => vertex_tools::capture::StageReport;

    // -------------------------------------------------------------------- tools
    "tools.network" => tools::describe_network, String => vertex_tools::address::NetworkInfo;
    "tools.split" => tools::split_network, tools::SplitRequest => List<String>;
    "tools.compareSets" => tools::compare_sets, tools::SetRequest => vertex_tools::address::SetInfo;
    "tools.planNetworks" => tools::plan_networks, tools::PlanRequest => vertex_tools::address::Plan;
    "tools.aggregate" => tools::aggregate, String => List<String>;
    "tools.dns" => tools::ask_dns, vertex_tools::dns::Question => vertex_tools::dns::DnsAnswer;
    "tools.dnsServers" => tools::dns_servers, Nothing => List<String>;
    "tools.compareDns" => tools::compare_dns, List<vertex_tools::dns::Question> => List<tools::DnsOutcome>;
    "tools.ping" => tools::ping, tools::PingRequest => vertex_tools::reach::Reachability, each vertex_tools::reach::Reply;
    "tools.route" => tools::trace_route, String => List<vertex_tools::reach::Hop>, each vertex_tools::reach::Hop;
    "tools.wake" => tools::wake, tools::WakeRequest => Nothing;
    "tools.scan" => tools::scan, vertex_tools::scan::ScanRequest => vertex_tools::scan::ScanSummary, each vertex_tools::scan::OpenPort;
    "tools.certificates" => tools::read_certificates, FileIn => vertex_tools::certificate::Bundle;
    "tools.tls" => tools::inspect_tls, tools::TlsRequest => vertex_tools::tls::TlsReport;
    "tools.snmpOverview" => tools::snmp_overview, vertex_tools::snmp::SnmpTarget => vertex_tools::snmp::SnmpOverview;
    "tools.snmpWalk" => tools::snmp_walk, tools::WalkRequest => vertex_tools::snmp::SnmpWalk;
    "syslog.start" => tools::syslog_start, tools::SyslogStart => vertex_tools::syslog::SyslogStatus;
    "syslog.stop" => tools::syslog_stop, Nothing => Nothing;
    "syslog.status" => tools::syslog_status, Nothing => Option<vertex_tools::syslog::SyslogStatus>;
    "syslog.messages" => tools::syslog_messages, tools::SyslogQuery => List<vertex_tools::syslog::SyslogMessage>;
    "syslog.clear" => tools::syslog_clear, Nothing => Nothing;

    // ----------------------------------------------------------------- consoles
    "terminal.open" => terminal::open, terminal::OpenTerminal => terminal::OpenedTerminal;
    "terminal.write" => terminal::write, terminal::Keys => Nothing;
    "terminal.resize" => terminal::resize, terminal::Resize => Nothing;
    "terminal.close" => terminal::close, String => Nothing;
    "terminal.serialPorts" => terminal::serial_ports, Nothing => List<vertex_term::serial::SerialPort>;
    /// How the console of a device is reached.
    "terminal.login" => terminal::console, String => Option<terminal::ConsoleLogin>;
    "terminal.setLogin" => terminal::set_console, terminal::ConsoleSettings => terminal::ConsoleLogin;
    "remote.open" => terminal::open_files, terminal::Place => terminal::OpenedFiles;
    "remote.step" => terminal::file_step, terminal::FileRequest => terminal::FilesNow;
    "remote.close" => terminal::close_files, String => Nothing;
    /// Lets devices send files here.
    "dropbox.start" => terminal::dropbox_start, terminal::DropboxStart => terminal::DropboxInfo;
    "dropbox.stop" => terminal::dropbox_stop, Nothing => Nothing;
    "dropbox.status" => terminal::dropbox_status, Nothing => Option<terminal::DropboxInfo>;
    "dropbox.addresses" => terminal::own_addresses, Nothing => List<String>;
    "dropbox.deliveries" => terminal::deliveries, Nothing => List<vertex_term::dropbox::Delivery>;

    // -------------------------------------------------------- cases and reports
    "cases.list" => cases::list, Nothing => List<cases::Case>;
    "cases.get" => cases::get, String => cases::Case;
    "cases.save" => cases::save, cases::Case => cases::Case;
    /// Steps from elsewhere. Those that lead to the same place are kept once.
    "cases.add" => cases::add, cases::AddSteps => cases::Case;
    "cases.remove" => cases::remove, String => Nothing;
    /// Keeps a copy of a file with a case.
    "cases.attach" => cases::attach, cases::Attach => cases::Case;
    /// The kept copy, once it is certain that nobody has changed it.
    "cases.openFile" => cases::open_file, cases::KeptFile => FileIn;
    "cases.saveFile" => cases::save_file, cases::SaveKeptFile => FileOut;
    /// Writes a report in one of seven formats.
    "reports.write" => report::write, report::ReportRequest => FileOut;
    "reports.preview" => report::preview, report::Subject => vertex_report::Document;
    "reports.sarif" => report::sarif, report::SarifRequest => FileOut;
}

/// Collects types and writes them down once each.
struct Writer {
    config: Config,
    seen: HashSet<TypeId>,
    /// Declarations by name, with the type behind each.
    types: BTreeMap<String, (TypeId, &'static str, String)>,
    clashes: Vec<String>,
    methods: String,
}

impl TypeVisitor for Writer {
    fn visit<T: TS + 'static + ?Sized>(&mut self) {
        let id = TypeId::of::<T>();
        if !self.seen.insert(id) {
            return;
        }
        // Built-in types have a name but no declaration.
        if T::output_path().is_some() {
            let name = T::ident(&self.config);
            let docs = T::docs().map(|d| comment(&d, "")).unwrap_or_default();
            let text = format!("{docs}export {}\n", T::decl(&self.config));
            let path = std::any::type_name::<T>();
            if let Some((_, other, _)) = self.types.insert(name.clone(), (id, path, text)) {
                self.clashes.push(format!("{name}: {other} and {path}"));
            }
        }
        T::visit_dependencies(self);
        T::visit_generics(self);
    }
}

fn comment(text: &str, indent: &str) -> String {
    let lines: Vec<&str> = text
        .lines()
        .map(|l| {
            l.trim().trim_start_matches("/**").trim_end_matches("*/").trim().trim_start_matches('*').trim()
        })
        .filter(|l| !l.is_empty())
        .collect();
    match lines.as_slice() {
        [] => String::new(),
        [one] => format!("{indent}/** {one} */\n"),
        many => format!(
            "{indent}/**\n{}{indent} */\n",
            many.iter().map(|l| format!("{indent} * {l}\n")).collect::<String>()
        ),
    }
}

impl Writer {
    fn name<T: TS + 'static>(&mut self) -> String {
        self.visit::<T>();
        T::name(&self.config)
    }

    fn method<P: TS + 'static, R: TS + 'static>(&mut self, name: &str, docs: &str, item: Option<String>) {
        let (params, result) = (self.name::<P>(), self.name::<R>());
        let item = item.map(|i| format!("; item: {i}")).unwrap_or_default();
        let _ = writeln!(
            self.methods,
            "{}  '{name}': {{ params: {params}; result: {result}{item} }};",
            comment(docs, "  ")
        );
    }
}

/// The contract as TypeScript. Fails if two types share a name.
pub fn typescript() -> std::result::Result<String, String> {
    let mut w = Writer {
        config: Config::new().with_large_int("number"),
        seen: HashSet::new(),
        types: BTreeMap::new(),
        clashes: Vec::new(),
        methods: String::new(),
    };
    declare(&mut w);
    w.visit::<AppEvent>();
    w.visit::<Fault>();
    if !w.clashes.is_empty() {
        return Err(format!("These names are used twice:\n{}", w.clashes.join("\n")));
    }
    let mut out = String::from(
        "// Written by `cargo run -p vertex-core --example contract`. Do not edit.\n\n/** Every request, with what it takes and what it returns. */\nexport interface Api {\n",
    );
    out.push_str(&w.methods);
    out.push_str("}\n");
    for (.., text) in w.types.values() {
        out.push('\n');
        out.push_str(text);
    }
    Ok(out)
}
