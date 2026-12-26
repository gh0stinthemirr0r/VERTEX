// Written by `cargo run -p vertex-core --example contract`. Do not edit.

/** Every request, with what it takes and what it returns. */
export interface Api {
  /** Version, folders and how much is built in. */
  'app.info': { params: Nothing; result: AppInfo };
  /** Somebody is using the window, so the vault stays open. */
  'app.used': { params: Nothing; result: Nothing };
  'app.settings': { params: Nothing; result: Settings };
  'app.setSettings': { params: Settings; result: Settings };
  /** Something a window wants to remember, such as a layout. */
  'app.preference': { params: string; result: Preference };
  'app.setPreference': { params: Preference; result: Nothing };
  /** Stops a request that is still running. */
  'app.cancel': { params: string; result: boolean };
  /** What VERTEX is made of, and under which terms. */
  'app.licences': { params: Nothing; result: string };
  /** What would be cut off if the application ended now, in words. */
  'app.unfinished': { params: Nothing; result: Array<string> };
  /** Writes everything into one new file. Secrets stay encrypted. */
  'app.backUp': { params: string; result: Nothing };
  /** Proves a backup. It takes the place of the data with the next start, and what it replaces is kept. */
  'app.restore': { params: FileIn; result: Backup };
  /** Takes that back. */
  'app.keepData': { params: Nothing; result: Nothing };
  /** Finds rules, objects, devices, commands, procedures and cases, and understands addresses and flows. */
  'app.search': { params: SearchFor; result: Array<Suggestion> };
  'vault.status': { params: Nothing; result: VaultStatus };
  'vault.change': { params: VaultStep; result: VaultStatus };
  /** What was done, by whom and when. */
  'activity.list': { params: ActivityQuery; result: Array<Activity> };
  /** Whether an entry of the activity log was changed or removed. */
  'activity.check': { params: Nothing; result: ActivityCheck };
  /** Every firewall, Panorama and file that can be looked at. */
  'sources.list': { params: Nothing; result: Array<Source> };
  'connections.list': { params: Nothing; result: Array<Connection> };
  /** The certificate a device shows, before trusting it. */
  'connections.inspect': { params: string; result: Certificate };
  'connections.add': { params: NewConnection; result: Connection };
  'connections.update': { params: ConnectionChange; result: Connection };
  'connections.remove': { params: string; result: Nothing };
  /** Asks a device again what it is and what it manages. */
  'connections.refresh': { params: string; result: Connection };
  /** Opens an exported configuration or a tech-support file. */
  'files.import': { params: FileIn; result: Source };
  'lab.status': { params: Nothing; result: LabStatus };
  /** Starts a simulated Panorama with nine firewalls on this computer. */
  'lab.start': { params: Nothing; result: LabStatus };
  'lab.stop': { params: Nothing; result: LabStatus };
  /** Lets something go wrong in the lab, or ends it. */
  'lab.trouble': { params: TroubleSwitch; result: LabStatus };
  /** Reads the running configuration of a device. */
  'config.fetch': { params: string; result: Fetched };
  'snapshots.list': { params: string | null; result: Array<Snapshot> };
  'snapshots.describe': { params: SnapshotNote; result: Snapshot };
  'snapshots.remove': { params: number; result: Nothing };
  'snapshots.export': { params: SnapshotExport; result: FileOut };
  /** Device groups, virtual systems and firewalls of a configuration. */
  'policy.outline': { params: On; result: Outline };
  /** Security rules in the order they are applied. */
  'policy.rules': { params: RuleQuery; result: RulePage };
  'policy.filterHelp': { params: Nothing; result: Array<FieldHelp> };
  /** Which rules can never match and which change nothing. */
  'policy.assess': { params: On; result: Assessment };
  /** Reads from the firewalls how often each rule matched. */
  'policy.readHits': { params: HitsWanted; result: HitsRead };
  'policy.rule': { params: RuleQuestion; result: RuleDetail };
  /** Finds the rule that a log entry or session names. */
  'policy.named': { params: NamedRule; result: FoundRule };
  /** Rules other than security: NAT, decryption, forwarding and so on. */
  'policy.other': { params: OtherQuery; result: OtherPage };
  'policy.otherRule': { params: OtherQuestion; result: OtherDetail };
  'policy.matrix': { params: On; result: ZoneMatrix };
  /** Everything that can be reached from outside. */
  'policy.exposure': { params: OnInFull; result: Exposure };
  /** Says which zones lead outside, where that was not recognised. */
  'policy.outside': { params: ZoneSides; result: Nothing };
  /** What happens to all traffic of some kind. */
  'policy.ask': { params: AskPolicy; result: Answer };
  'policy.zonesBehind': { params: WhereQuestion; result: ZonesBehind };
  /** Everything one host may reach. */
  'policy.reachable': { params: ReachQuestion; result: Answer };
  /** Suggests a narrower rule from the sessions it let through. */
  'policy.tighten': { params: TightenRequest; result: Observed };
  'objects.list': { params: ObjectQuery; result: ObjectPage };
  'objects.get': { params: ObjectQuestion; result: ObjectDetail };
  /** Names that lead nowhere, twins and what nothing uses. */
  'objects.review': { params: On; result: ObjectReview };
  /** Everything that is known about an address. */
  'objects.whereIs': { params: WhereIs; result: Whereabouts };
  /** Names that fit what somebody is typing. */
  'objects.complete': { params: CompleteQuery; result: Array<Completion> };
  'objects.kinds': { params: Nothing; result: Array<[string, string]> };
  /** Follows one session through a firewall. */
  'trace.packet': { params: TraceRequest; result: Traced };
  /** Follows one session from firewall to firewall. */
  'trace.path': { params: PathRequest; result: Path };
  /** Asks the firewall whether it would decide the same. */
  'trace.confirm': { params: ConfirmRequest; result: Confirmation };
  /** Real sessions and log entries like the one traced. */
  'trace.evidence': { params: EvidenceRequest; result: SessionEvidence };
  'audit.catalogue': { params: Nothing; result: Array<CheckInfo> };
  'audit.run': { params: OnInFull; result: AuditResult };
  'audit.accept': { params: NewException; result: Array<Exception> };
  'audit.exceptions': { params: Nothing; result: Array<Exception> };
  'audit.withdraw': { params: string; result: Nothing };
  /** What was written differently, and what that means for traffic. */
  'change.compare': { params: CompareRequest; result: Compared };
  /** Runs logged sessions through two policies. */
  'change.replay': { params: ReplayRequest; result: Replay };
  /** Works out the rule somebody needs, and what else it would do. */
  'change.propose': { params: Wish; result: Proposal };
  /** Rules and objects that can go without changing anything. */
  'change.cleanup': { params: CleanupRequest; result: Cleanup };
  /** Writes a change into the candidate configuration of a device. */
  'change.apply': { params: ApplyRequest; result: Applied };
  /** Takes back everything that was not committed. */
  'change.pending': { params: string; result: Pending };
  'change.discard': { params: string; result: Nothing };
  /** Makes the candidate configuration the running one. */
  'change.commit': { params: CommitRequest; result: Committed };
  /** Statements about traffic that have to stay true. */
  'guards.list': { params: Nothing; result: Array<Guard> };
  'guards.save': { params: Guard; result: Guard };
  'guards.remove': { params: string; result: Nothing };
  /** Understands statements written as text, without saving them. */
  'guards.read': { params: string; result: Array<Guard> };
  /** All statements as text, which a pipeline can read as well. */
  'guards.write': { params: Nothing; result: string };
  /** Replaces all statements by those in a text. */
  'guards.replace': { params: string; result: Array<Guard> };
  /** Proves for all traffic whether the statements hold. */
  'guards.check': { params: GuardCheck; result: Array<GuardResult> };
  /** Examines devices one by one. */
  'fleet.check': { params: Array<string>; result: Array<DeviceCheck>; item: DeviceCheck };
  'device.facts': { params: FactsRequest; result: Facts };
  'device.health': { params: string; result: DeviceCheck };
  /** Keeps the state of a device, to compare with later. */
  'device.keep': { params: KeepRequest; result: Keepsake };
  'device.kept': { params: string | null; result: Array<Keepsake> };
  'device.dropKept': { params: string; result: Nothing };
  'device.compareKept': { params: CompareFacts; result: ComparedFacts };
  'logs.query': { params: LogRequest; result: LogPage };
  'logs.kinds': { params: Nothing; result: Array<LogKind> };
  'sessions.list': { params: SessionRequest; result: Array<SessionState> };
  'commands.list': { params: Nothing; result: Array<CommandInfo> };
  /** Runs commands on one or many devices. */
  'commands.run': { params: RunRequest; result: Array<Printout>; item: Printout };
  /** The XML a command becomes for the API. */
  'commands.translate': { params: string; result: string };
  'api.raw': { params: RawRequest; result: RawReply };
  'observe.switch': { params: WatchSwitch; result: Nothing };
  'observe.hurry': { params: string; result: Nothing };
  'observe.state': { params: string; result: Watching };
  'observe.all': { params: Nothing; result: Array<WatchLine> };
  'observe.series': { params: SeriesRequest; result: Array<MetricSeries> };
  /** What was different during a time span. */
  'observe.explain': { params: SpanRequest; result: Explanation };
  'observe.signatures': { params: Nothing; result: Array<Signature> };
  'observe.history': { params: string | null; result: AlertHistory };
  'network.bgpRoutes': { params: BgpRequest; result: Array<BgpRoute> };
  'network.ospfDatabase': { params: string; result: Array<OspfLsa> };
  'network.userMappings': { params: string; result: Array<UserMapping> };
  'network.remoteUsers': { params: string; result: Array<RemoteUser> };
  /** Whether rules that name users really match. */
  'network.userRules': { params: On; result: UserRules };
  /** How firewalls hang together. */
  'network.topology': { params: Array<string>; result: Topology };
  /** Every network that is known, and where they collide. */
  'network.plan': { params: Array<string>; result: AddressPlan };
  'network.importPlan': { params: FileIn; result: Imported };
  'network.clearPlan': { params: Nothing; result: Nothing };
  'runbooks.list': { params: Nothing; result: Array<Runbook> };
  'runbooks.step': { params: StepRequest; result: StepResult };
  'runbooks.conclude': { params: ConcludeRequest; result: Conclusion };
  /** What the counters of the data plane mean. */
  'runbooks.counters': { params: Nothing; result: Array<CounterInfo> };
  'bundles.open': { params: string; result: BundleInfo };
  'bundles.text': { params: BundleText; result: TextPart };
  'bundles.search': { params: BundleSearch; result: FoundLines };
  'bundles.health': { params: string; result: Array<Health> };
  /** Has a firewall collect a tech-support file, and opens it. Takes minutes. */
  'bundles.fetch': { params: string; result: Source };
  'captures.open': { params: FileIn; result: OpenCapture };
  /** Names of the captures on a firewall, and one of them opened. */
  'captures.remote': { params: string; result: Array<string> };
  'captures.fetch': { params: RemoteCapture; result: OpenCapture };
  'captures.close': { params: string; result: Nothing };
  'captures.conversations': { params: string; result: Array<Conversation> };
  'captures.packets': { params: PacketQuery; result: PacketPage };
  'captures.packet': { params: OnePacket; result: PacketDetail };
  'captures.stream': { params: OnePacket; result: Array<[boolean, string]> };
  /** Compares captures of the stages a firewall can record. */
  'captures.stages': { params: Array<StageFile>; result: StageReport };
  'tools.network': { params: string; result: NetworkInfo };
  'tools.split': { params: SplitRequest; result: Array<string> };
  'tools.compareSets': { params: SetRequest; result: SetInfo };
  'tools.planNetworks': { params: PlanRequest; result: Plan };
  'tools.aggregate': { params: string; result: Array<string> };
  'tools.dns': { params: DnsQuestion; result: DnsAnswer };
  'tools.dnsServers': { params: Nothing; result: Array<string> };
  'tools.compareDns': { params: Array<DnsQuestion>; result: Array<DnsOutcome> };
  'tools.ping': { params: PingRequest; result: Reachability; item: Reply };
  'tools.route': { params: string; result: Array<Hop>; item: Hop };
  'tools.wake': { params: WakeRequest; result: Nothing };
  'tools.scan': { params: ScanRequest; result: ScanSummary; item: OpenPort };
  'tools.certificates': { params: FileIn; result: Bundle };
  'tools.tls': { params: TlsRequest; result: TlsReport };
  'tools.snmpOverview': { params: SnmpTarget; result: SnmpOverview };
  'tools.snmpWalk': { params: WalkRequest; result: SnmpWalk };
  'syslog.start': { params: SyslogStart; result: SyslogStatus };
  'syslog.stop': { params: Nothing; result: Nothing };
  'syslog.status': { params: Nothing; result: SyslogStatus | null };
  'syslog.messages': { params: SyslogQuery; result: Array<SyslogMessage> };
  'syslog.clear': { params: Nothing; result: Nothing };
  'terminal.open': { params: OpenTerminal; result: OpenedTerminal };
  'terminal.write': { params: Keys; result: Nothing };
  'terminal.resize': { params: Resize; result: Nothing };
  'terminal.close': { params: string; result: Nothing };
  'terminal.serialPorts': { params: Nothing; result: Array<SerialPort> };
  /** How the console of a device is reached. */
  'terminal.login': { params: string; result: ConsoleLogin | null };
  'terminal.setLogin': { params: ConsoleSettings; result: ConsoleLogin };
  'remote.open': { params: TerminalPlace; result: OpenedFiles };
  'remote.step': { params: FileRequest; result: FilesNow };
  'remote.close': { params: string; result: Nothing };
  /** Lets devices send files here. */
  'dropbox.start': { params: DropboxStart; result: DropboxInfo };
  'dropbox.stop': { params: Nothing; result: Nothing };
  'dropbox.status': { params: Nothing; result: DropboxInfo | null };
  'dropbox.addresses': { params: Nothing; result: Array<string> };
  'dropbox.deliveries': { params: Nothing; result: Array<Delivery> };
  'cases.list': { params: Nothing; result: Array<Case> };
  'cases.get': { params: string; result: Case };
  'cases.save': { params: Case; result: Case };
  /** Steps from elsewhere. Those that lead to the same place are kept once. */
  'cases.add': { params: AddSteps; result: Case };
  'cases.remove': { params: string; result: Nothing };
  /** Keeps a copy of a file with a case. */
  'cases.attach': { params: Attach; result: Case };
  /** The kept copy, once it is certain that nobody has changed it. */
  'cases.openFile': { params: KeptFile; result: FileIn };
  'cases.saveFile': { params: SaveKeptFile; result: FileOut };
  /** Writes a report in one of seven formats. */
  'reports.write': { params: ReportRequest; result: FileOut };
  'reports.preview': { params: ReportSubject; result: Document };
  'reports.sarif': { params: SarifRequest; result: FileOut };
}

export type Accepted = { exception: Exception, finding: Finding, checkTitle: string, };

/** What a connection may do. */
export type Access = "readOnly" | "full";

export type Action = "allow" | "deny" | "drop" | "reset-client" | "reset-server" | "reset-both";

export type Activity = { id: number, at: number, actor: string, 
/**
 * Such as `config.commit`.
 */
action: string, 
/**
 * The device or object concerned.
 */
target: string, detail: string, 
/**
 * `ok`, or why it failed.
 */
outcome: string, };

/** The result of checking the whole chain. */
export type ActivityCheck = { entries: number, 
/**
 * The first entry that does not fit what comes before it.
 */
brokenAt: number | null, };

export type ActivityQuery = { 
/**
 * Any part of the action, target, actor or detail.
 */
text: string, 
/**
 * Only entries before this one, for the next page.
 */
before: number | null, limit: number, };

export type AddSteps = { case: string, items: Array<CaseItem>, };

/** An interface or route that leads to an address. */
export type AddressPlace = { device: string, serial: string, router: string, interface: string | null, zone: string | null, 
/**
 * The network it belongs to there.
 */
network: string, 
/**
 * Directly connected, or by which kind of route.
 */
how: string, gateway: string | null, 
/**
 * The device itself has this address.
 */
own: boolean, 
/**
 * Only the default route leads there, so this is not where it is.
 */
byDefault: boolean, };

export type AddressPlan = { networks: Array<KnownNetwork>, planned: number, 
/**
 * Networks on firewalls that the imported list does not have.
 */
unplanned: number, conflicts: number, };

export type Advice = { serious: boolean, text: string, };

export type Alert = { signature: string, title: string, severity: AlertSeverity, 
/**
 * The interface, peer or tunnel concerned, if it is about one.
 */
subject: string | null, since: number, lastSeen: number, evidence: Array<Evidence>, meaning: string, advice: Array<string>, commands: Array<string>, runbook: string | null, };

export type AlertHistory = { 
/**
 * The latest first.
 */
alerts: Array<PastAlert>, 
/**
 * Older ones that are kept but not listed.
 */
more: number, };

export type AlertSeverity = "notice" | "warning" | "critical";

/**
 * Things besides security rules that differ and can change what happens to
 * traffic. They were not compared session by session.
 */
export type AlsoChanged = { 
/**
 * Their kind, such as "NAT rules".
 */
what: string, names: Array<string>, 
/**
 * How many there are beyond these.
 */
more: number, 
/**
 * The places where they count.
 */
places: Array<string>, };

export type Answer = { decided: Array<Decided>, complete: boolean, 
/**
 * What the question names without a zone, while nothing here tells where
 * it is. The answer is about every zone then.
 */
nowhere: Array<string>, };

export type AppEvent = { "type": "progress", call: string, done: number, total: number | null, note: string, } | { "type": "item", call: string, item: unknown, } | { "type": "sources" } | { "type": "cases", id: string, changedAt: number | null, } | { "type": "vault", status: VaultStatus, } | { "type": "reading", source: string, at: number, metrics: { [key in string]: number }, } | { "type": "alerts", source: string, news: Array<News>, } | { "type": "guards", source: string, name: string, by: string, broken: Array<[string, string]>, } | { "type": "terminal", id: string, data: string, } | { "type": "terminalClosed", id: string, reason: string, } | { "type": "syslog", messages: Array<SyslogMessage>, } | { "type": "dropbox", delivery: Delivery, } | { "type": "open", files: Array<string>, };

export type AppInfo = { version: string, folder: string, 
/**
 * Where files from elsewhere usually go on this computer.
 */
downloads: string, user: string, system: string, 
/**
 * Whether somebody who can change the database could also forge the log.
 */
sealedLog: boolean, 
/**
 * Everything a backup holds.
 */
dataBytes: number, 
/**
 * The backup that takes the place of the data with the next start.
 */
restoring: Backup | null, 
/**
 * Folders with data that a restore has replaced.
 */
replaced: Array<string>, checks: number, signatures: number, runbooks: number, commands: number, };

export type Applied = { done: number, 
/**
 * Why it stopped.
 */
problem: string | null, 
/**
 * It stopped, and nothing of it is on the device. If it stopped without
 * this, a part of it may be there.
 */
undone: boolean, };

export type ApplyRequest = { source: string, 
/**
 * The configuration the change was worked out for.
 */
snapshot: number, title: string, operations: Array<Operation>, };

export type Area = "policy" | "inspection" | "logging" | "hygiene" | "management" | "resilience" | "cryptography" | "network";

export type AreaScore = { area: Area, 
/**
 * `None` when every check in the area was skipped.
 */
score: number | null, passed: number, failed: number, skipped: number, };

export type ArpEntry = { address: string, mac: string | null, interface: string, port: string, status: string, expires: number, };

/** How something is written in a configuration. */
export type AsWritten = { 
/**
 * Empty for what counts without being written.
 */
xml: string, 
/**
 * Those that make it. None for what comes from Panorama, because they work
 * only there.
 */
commands: Array<string>, 
/**
 * A firewall has it from Panorama.
 */
pushed: boolean, };

export type AskPolicy = { on: On, question: TrafficQuestion, };

/** How many rules there are of each verdict. */
export type Assessment = { rules: number, verdicts: Array<[Verdict, number]>, 
/**
 * Rules without a single match, where every firewall was counted.
 */
unused: number | null, };

export type Attach = { case: string, file: FileIn, };

export type AuditReport = { 
/**
 * Weighted share of checks that pass, 0 to 100.
 */
score: number | null, areas: Array<AreaScore>, checks: Array<CheckResult>, };

export type AuditResult = { report: AuditReport, 
/**
 * Names for the subjects of all findings, in the same order.
 */
subjects: Array<Array<string>>, accepted: Array<Accepted>, 
/**
 * Whether matches were counted on every firewall that has one of the rules,
 * also those of other places. Some checks need that.
 */
counted: boolean, target: string, history: Array<Score>, };

/** What a backup says about itself. */
export type Backup = { format: number, 
/**
 * The version of VERTEX that wrote it.
 */
version: string, at: number, };

export type Bar = { label: string, value: number, 
/**
 * The value as it should be read.
 */
text: string, tone: Tone, };

export type BgpPeerState = { router: string, name: string, group: string, state: string, address: string, localAddress: string, remoteAs: string, secondsInState: number, received: number, accepted: number, advertised: number, flaps: number, lastError: string | null, };

export type BgpRequest = { source: string, table: BgpTable, };

export type BgpRoute = { router: string, prefix: string, nextHop: string, peer: string, asPath: string, localPreference: number, med: number, origin: string, best: boolean, flaps: number, };

export type BgpTable = "local" | "received" | "advertised";

export type Block = { "type": "heading", level: number, text: string, } | { "type": "text", text: string, } | { "type": "list", items: Array<string>, } | { "type": "facts", items: Array<[string, string]>, } | { "type": "table", table: Table, } | { "type": "callout", tone: Tone, title: string, text: string, } | { "type": "code", text: string, } | { "type": "tiles", tiles: Array<Tile>, } | { "type": "bars", title: string, bars: Array<Bar>, most: number | null, };

/** A name nothing defines. */
export type BrokenName = { name: string, usedBy: UsedBy, };

/** Several measurements seen as one, for drawing. */
export type Bucket = { at: number, low: number, high: number, mean: number, };

/** A file with certificates, as it would be imported into a firewall. */
export type Bundle = { 
/**
 * In the order of the file.
 */
certificates: Array<CertificateInfo>, keys: number, requests: number, 
/**
 * Whether each certificate is followed by its issuer.
 */
ordered: boolean, remarks: Array<Remark>, 
/**
 * The same certificates in the right order.
 */
sorted: string | null, };

export type BundleFile = { path: string, size: number, 
/**
 * Only the beginning was kept.
 */
cut: boolean, };

/** A tech-support file, opened. */
export type BundleInfo = { source: string, hostname: string, model: string, version: string, serial: string, commands: Array<string>, files: Array<BundleFile>, hasConfiguration: boolean, };

export type BundleSearch = { source: string, 
/**
 * A regular expression.
 */
pattern: string, 
/**
 * Only files with this in their path.
 */
within: string, };

export type BundleText = { source: string, 
/**
 * One of the two.
 */
command?: string, path?: string, 
/**
 * Lines to pass over, and lines wanted.
 */
offset: number, limit: number, };

export type CaptureStage = "receive" | "firewall" | "transmit" | "drop";

export type CaptureSummary = { packets: number, bytes: number, first: number, last: number, conversations: number, 
/**
 * Bytes per protocol, largest first.
 */
protocols: Array<[string, number]>, 
/**
 * Bytes per address, largest first.
 */
talkers: Array<[string, number]>, remarks: Array<Remark>, };

export type Case = { 
/**
 * Empty for a new one.
 */
id: string, title: string, 
/**
 * The number it has elsewhere, such as in a ticket system.
 */
reference: string, 
/**
 * Who reported it, or who else works on it.
 */
contact: string, state: CaseState, summary: string, createdAt: number, changedAt: number, items: Array<CaseItem>, };

/** One step of an investigation. */
export type CaseItem = { at: number, 
/**
 * What kind of view it came from, such as `trace` or `alert`.
 */
kind: string, title: string, 
/**
 * What it showed, in words.
 */
text: string, 
/**
 * Something somebody wrote down about it.
 */
note: string, 
/**
 * Where it can be opened again.
 */
link: string, 
/**
 * It was seen on a simulated device.
 */
lab: boolean, 
/**
 * The file that is kept, for a step that is one.
 */
file?: KeptFile, };

export type CaseState = "open" | "solved";

export type Cause = { id: string, title: string, 
/**
 * What to do when this is it.
 */
fix: string, };

export type Cell = { text: string, tone: Tone, };

/** What a device presented, for somebody to compare with the device's console. */
export type Certificate = { fingerprint: string, subject: string, issuer: string, names: Array<string>, notBefore: string, notAfter: string, selfSigned: boolean, 
/**
 * The operating system already trusts it for this host.
 */
trusted: boolean, };

export type CertificateInfo = { subject: string, commonName: string, issuer: string, serial: string, names: Array<string>, notBefore: string, notAfter: string, 
/**
 * Negative once it has expired.
 */
daysLeft: number, 
/**
 * `RSA 2048`, `ECDSA P-256` and so on.
 */
key: string, signature: string, 
/**
 * May sign other certificates.
 */
authority: boolean, selfSigned: boolean, usages: Array<string>, sha256: string, remarks: Array<Remark>, };

export type CheckInfo = { id: string, area: Area, severity: Severity, title: string, why: string, fix: string, references: Array<Reference>, };

export type CheckResult = { check: CheckInfo, state: CheckState, 
/**
 * How many things were examined.
 */
examined: number, findings: Array<Finding>, 
/**
 * Firewalls it says nothing about, because no template sets what it asks for.
 */
unknown: Array<string>, 
/**
 * What else it leaves out, and why.
 */
note: string | null, };

export type CheckState = { "type": "passed" } | { "type": "failed" } | { "type": "skipped", reason: string, };

/** One question put to the firewall, next to what was worked out here. */
export type Checked = { what: string, command: string, expected: string, got: string, 
/**
 * `None` when the firewall could not say.
 */
agrees: boolean | null, };

export type CipherInfo = { name: string, 
/**
 * Why it should be turned off. Empty when there is no reason.
 */
weakness: string, };

export type Cleanup = { scope: string, 
/**
 * Names of the places rules and objects are written in, by their number.
 */
places: Array<string>, plan: CleanupPlan, operations: Array<Operation>, 
/**
 * The state the plan was made for.
 */
snapshot: number, };

export type CleanupOptions = { shadowed: boolean, redundant: boolean, expired: boolean, disabled: boolean, objects: boolean, 
/**
 * Switch rules off instead of deleting them.
 */
disableOnly: boolean, };

export type CleanupPlan = { rules: Array<CleanupRule>, objects: Array<ObjectLink>, kept: Array<Kept>, 
/**
 * Rules that do nothing here either, but are written in a place that this
 * plan does not touch.
 */
elsewhere: Array<CleanupRule>, 
/**
 * Rules without effect that a firewall has from Panorama. They can only go
 * there.
 */
pushed: Array<CleanupRule>, commands: Array<string>, 
/**
 * Commands that put everything back.
 */
rollback: Array<string>, 
/**
 * The policy before and after was compared and no session changes.
 */
proven: boolean, 
/**
 * Policies the proof covers.
 */
checked: Array<string>, };

export type CleanupReason = "shadowed" | "redundant" | "expired" | "disabled";

export type CleanupRequest = { on: On, 
/**
 * What is written in any place, not just in the one that is open.
 */
everywhere: boolean, options: CleanupOptions, 
/**
 * Rules somebody wants to keep whatever happens.
 */
keep: Array<RuleRef>, };

export type CleanupRule = { rule: RuleLink, reason: CleanupReason, };

export type Clue = { when: Test, says: string, 
/**
 * Causes it speaks for.
 */
points: Array<string>, 
/**
 * Causes it speaks against.
 */
against: Array<string>, 
/**
 * How much it says. Direct evidence counts more than a hint.
 */
weight: number, };

export type Column = { name: string, kind: Kind, };

export type CommandInfo = { area: string, command: string, text: string, 
/**
 * The command as the API expects it. Empty when it has blanks to fill in.
 */
xml: string | null, 
/**
 * Exists only at the console.
 */
console: boolean, 
/**
 * Changes something on the device.
 */
changes: boolean, };

export type CommitRequest = { source: string, description: string, 
/**
 * Device groups to send policy to afterwards. Panorama only.
 */
push: Array<string>, };

export type Committed = { 
/**
 * `None` when there was nothing to commit.
 */
commit: JobStatus | null, push: JobStatus | null, };

export type CompareFacts = { before: string, 
/**
 * Another one that was kept, or the device as it is now.
 */
after?: string, };

export type CompareRequest = { before: On, after: On, 
/**
 * Every device group or virtual system, not just the one that is open.
 */
everywhere: boolean, 
/**
 * Every change with every name in it, for a file that others work with.
 */
whole?: boolean, };

export type Compared = { before: Snapshot, after: Snapshot, 
/**
 * What the two were read from.
 */
beforeName: string, afterName: string, changes: Array<ConfigChange>, 
/**
 * Changes beyond those listed.
 */
more: number, policies: Array<PolicyChange>, also: Array<AlsoChanged>, lists: Array<ListChange>, 
/**
 * Guardrails that hold no longer or again, and those that are broken.
 */
guards: Array<GuardResult>, 
/**
 * Places that exist on one side only.
 */
gone: Array<string>, new: Array<string>, };

export type ComparedFacts = { before: Keepsake, after: Keepsake, differences: Array<Difference>, };

export type CompleteQuery = { on: On, field: CompletedField, text: string, };

/** What a field of a form takes. */
export type CompletedField = "zone" | "address" | "application" | "service" | "user" | "tag" | "profileGroup" | "logForwarding";

/** A name that could be meant, and what it stands for. */
export type Completion = { value: string, note: string, };

export type ConcludeRequest = { runbook: string, results: Array<StepResult>, };

export type Conclusion = { 
/**
 * The most likely first.
 */
suspects: Array<Suspect>, 
/**
 * Causes the evidence speaks against.
 */
unlikely: Array<Cause>, 
/**
 * Causes nothing was found about, in either direction.
 */
open: Array<Cause>, };

/**
 * One thing that has to be true. A metric or state ending in `:*` stands for
 * every interface, peer or tunnel that has one, each judged separately.
 */
export type Condition = { "is": "above", metric: string, value: number, } | { "is": "below", metric: string, value: number, } | { "is": "rising", metric: string, perHour: number, minutes: number, } | { "is": "steady", metric: string, percent: number, minutes: number, } | { "is": "share", metric: string, of: string, percent: number, } | { "is": "unusual", metric: string, deviations: number, percent: number, } | { "is": "together", metric: string, with: string, minutes: number, correlation: number, } | { "is": "state", of: string, equals: Array<string>, } | { "is": "notState", of: string, equals: Array<string>, } | { "is": "unstable", of: string, times: number, minutes: number, };

/** One difference in the text of a configuration. */
export type ConfigChange = { edit: Edit, 
/**
 * Policy, objects, network and so on.
 */
area: string, 
/**
 * The rule, object or other named thing it belongs to.
 */
owner: string, 
/**
 * The part of it that changed. Empty when all of it did.
 */
field: string, before: string | null, after: string | null, 
/**
 * Members a list gained and lost.
 */
added: Array<string>, removed: Array<string>, lineBefore: number | null, lineAfter: number | null, };

export type ConfirmRequest = { device: string, trace: Trace, };

export type Confirmation = { device: string, checks: Array<Checked>, };

/** A saved connection to one management interface. Secrets are in the vault. */
export type Connection = { id: string, name: string, address: string, trust: TrustChoice, access: Access, 
/**
 * The administrator the key belongs to, if it was made here.
 */
user: string, panorama: boolean, 
/**
 * Simulated devices are never mixed up with real ones.
 */
lab: boolean, 
/**
 * What the device said about itself last.
 */
info: SystemInfo, 
/**
 * Firewalls Panorama manages.
 */
devices: Array<ManagedDevice>, checkedAt: number, };

export type ConnectionChange = { id: string, name?: string, access?: Access, trust?: TrustChoice, };

/** How to reach the console of a device. The password is in the vault. */
export type ConsoleLogin = { user: string, port: number, 
/**
 * The host key somebody has accepted.
 */
known: string | null, 
/**
 * Also use algorithms only old devices still need.
 */
oldAlgorithms: boolean, };

export type ConsoleSettings = { source: string, user: string, port: number, 
/**
 * Kept as it is when empty.
 */
password: string, known: string | null, oldAlgorithms: boolean, };

export type Conversation = { id: number, protocol: string, client: Side, server: Side, 
/**
 * Where the answers go to or come from, if that is another address.
 */
translated: string | null, 
/**
 * Microseconds since 1970.
 */
first: number, last: number, 
/**
 * Time from the first SYN to its answer.
 */
handshake: number | null, 
/**
 * Time from the first request to the first answer.
 */
response: number | null, 
/**
 * `Refused`, `No answer`, `Closed`, `Reset by the server`...
 */
outcome: string, weight: Weight, 
/**
 * Name in a TLS hello, HTTP request line or DNS question.
 */
about: string, };

export type Core = { processor: string, id: number, 
/**
 * Percent, newest first.
 */
load: Array<number>, };

export type Counter = { name: string, value: number, rate: number, severity: string, category: string, aspect: string, description: string, };

/** What a counter means and what to do when it moves. */
export type CounterInfo = { name: string, meaning: string, advice: string, };

export type DataPlane = { cores: Array<Core>, 
/**
 * Percent, newest first. The busiest processor counts.
 */
sessions: Array<number>, buffers: Array<number>, descriptors: Array<number>, };

/** Traffic that one rule decides. */
export type Decided = { 
/**
 * `None` when nothing matches, which only happens without default rules.
 */
rule: RuleLink | null, position: number | null, action: Action | null, inspected: boolean, logged: boolean, regions: Array<Region>, 
/**
 * Regions beyond those listed.
 */
more: number, };

/** One file that a device sent here or fetched from here. */
export type Delivery = { 
/**
 * Later ones have higher numbers.
 */
id: number, file: string, 
/**
 * Where it is on this computer once it is complete.
 */
path: string, 
/**
 * The address of the device.
 */
from: string, 
/**
 * The device fetched it from here.
 */
fetched: boolean, 
/**
 * When it began, in milliseconds since 1970.
 */
at: number, done: number, 
/**
 * 0 as long as nobody has said it.
 */
size: number, state: DeliveryState, 
/**
 * Why it failed.
 */
problem: string | null, };

export type DeliveryState = "running" | "complete" | "failed";

/** One device, examined. */
export type DeviceCheck = { source: string, name: string, facts: Facts | null, health: Array<Health>, 
/**
 * How long this PAN-OS release is looked after.
 */
release: Release | null, problem: string | null, };

export type DeviceHits = { device: string, vsys: string, hits: number, last: number | null, first: number | null, };

/** A firewall in the configuration. */
export type DeviceInfo = { serial: string, name: string, template: string | null, 
/**
 * Virtual system and the scope with its rules.
 */
systems: Array<[string, string]>, zones: Array<string>, };

export type Difference = { area: string, severity: AlertSeverity, title: string, before: string, after: string, details: Array<string>, };

export type Digest = "none" | "md5" | "sha1" | "sha256" | "sha384" | "sha512";

export type DnsAnswer = { server: string, question: string, kind: string, 
/**
 * `No Error`, `Non-Existent Domain` and so on.
 */
status: string, success: boolean, authoritative: boolean, recursion: boolean, 
/**
 * The answer did not fit and was asked for again over TCP.
 */
repeated: boolean, milliseconds: number, size: number, answers: Array<DnsRecord>, authorities: Array<DnsRecord>, additionals: Array<DnsRecord>, };

export type DnsOutcome = { server: string, answer: DnsAnswer | null, problem: string | null, };

export type DnsQuestion = { 
/**
 * A name, or an address to find its name.
 */
name: string, 
/**
 * `A`, `MX` and so on. Empty asks for what fits the name.
 */
kind: string, 
/**
 * Empty uses the first server of this machine.
 */
server: string, transport: Transport, };

export type DnsRecord = { name: string, kind: string, ttl: number, value: string, };

export type Document = { title: string, subtitle: string, 
/**
 * When and from what it was made.
 */
made: string, 
/**
 * At the foot of every page.
 */
note: string, 
/**
 * It is about devices that do not exist, and has to say so.
 */
simulated: boolean, blocks: Array<Block>, };

/** A place devices can send files to and fetch files from. */
export type DropboxInfo = { address: string, user: string, password: string, fingerprint: string, folder: string, 
/**
 * Commands for a firewall to send its files here.
 */
commands: Array<string>, };

export type DropboxStart = { folder: string, 
/**
 * The address of this computer that devices can reach.
 */
address: string, port: number, };

export type Edit = "added" | "removed" | "changed" | "moved";

/** How two outcomes for the same session differ, most serious first. */
export type EffectChange = "opened" | "closed" | "inspection" | "blockStyle" | "handling" | "logging";

export type EstateKind = "firewall" | "panorama";

/** Why an alert was raised. */
export type Evidence = { 
/**
 * The metric or state that was looked at.
 */
subject: string, 
/**
 * What was seen of it, to stand behind its name and a colon.
 */
text: string, };

export type EvidenceRequest = { device: string, packet: Packet, };

/** A finding somebody has accepted, and why. */
export type Exception = { id: string, source: string, check: string, 
/**
 * What it is about, in words that stay the same between snapshots.
 */
subject: string, reason: string, by: string, at: number, 
/**
 * The last day it holds, as `2027-03-31`. Forever when absent.
 */
until: string | null, };

/** What a time span has to do with the time before it. */
export type Explanation = { shifts: Array<MetricShift>, 
/**
 * States that changed during it: name, when, and the new value.
 */
changes: Array<[string, number, string]>, };

/** Something reachable from outside: all that one rule lets through to it. */
export type Exposed = { rule: RuleLink | null, 
/**
 * The NAT rule that publishes it, when it is translated.
 */
nat: RuleLink | null, 
/**
 * The traffic, with addresses as seen from outside.
 */
regions: Array<Region>, 
/**
 * Where translated traffic ends up.
 */
server: Array<string>, serverPort: number | null, 
/**
 * What answers there, when it is the firewall itself.
 */
service: string | null, 
/**
 * Which firewalls do, in a configuration for several.
 */
firewalls: Array<string>, 
/**
 * Whoever gets in there can change the firewall.
 */
management: boolean, 
/**
 * Whether anybody may send it, or only those with certain addresses.
 */
anyone: boolean, inspected: boolean, logged: boolean, };

export type Exposure = { 
/**
 * All zones there are, to say which of them lead outside.
 */
zones: Array<string>, 
/**
 * Those that do. Without any, nothing can be said.
 */
external: Array<string>, exposed: Array<Exposed>, complete: boolean, };

/** An existing rule that needs one more value to do the same. */
export type Extension = { rule: RuleLink, field: string, values: Array<string>, operations: Array<Operation>, undo: Array<Operation>, effect: PolicyChange, 
/**
 * What speaks against it.
 */
advice: Array<Advice>, 
/**
 * Finds sessions in a traffic log that this may concern.
 */
log: string, };

/** Answers, as far as they were asked for and given. */
export type Facts = { 
/**
 * Milliseconds since 1970.
 */
at: number, info: SystemInfo | null, time: TimeSync | null, pair: HaState | null, sessions: SessionStats | null, dataPlane: DataPlane | null, management: ManagementPlane | null, partitions: Array<Partition> | null, sensors: Array<Sensor> | null, licenses: Array<License> | null, jobs: Array<JobStatus> | null, pending: boolean | null, panorama: Array<PanoramaLink> | null, drops: Array<Counter> | null, interfaces: Array<InterfaceState> | null, traffic: Array<InterfaceCounters> | null, arp: Array<ArpEntry> | null, routes: Array<RouteState> | null, bgp: Array<BgpPeerState> | null, ospf: Array<OspfNeighbour> | null, tunnels: Array<TunnelState> | null, remoteUsers: number | null, knownUsers: number | null, agents: Array<UserAgent> | null, 
/**
 * What could not be read, and why.
 */
missing: { [key in string]: string }, };

export type FactsRequest = { source: string, 
/**
 * Everything when absent.
 */
parts?: Array<Part>, };

export type Fault = { kind: FaultKind, message: string, 
/**
 * What to compare before trusting it.
 */
fingerprint: string | null, certificate: Certificate | null, };

export type FaultKind = "input" | "missing" | "locked" | "untrusted" | "changed" | "credentials" | "unreachable" | "readOnly" | "unconfirmed" | "outdated" | "refused" | "cancelled" | "internal";

/** A configuration read from a device, and whether it was already known. */
export type Fetched = { snapshot: Snapshot, new: boolean, };

/** A field for completion lists. */
export type FieldHelp = { name: string, aliases: Array<string>, about: string, };

/** A file, by its place on this computer or with its contents. */
export type FileIn = { "type": "path", path: string, } | { "type": "data", name: string, data: string, };

/** Where a result should go: a place on this computer, or back to the window. */
export type FileOut = { name: string, 
/**
 * Where it was written.
 */
path: string | null, 
/**
 * Base64, when it was not written.
 */
data: string | null, size: number, };

export type FileRequest = { id: string, step: FileStep, };

/** Something to do with files on the other side. */
export type FileStep = { "type": "list", folder: string, } | { "type": "fetch", path: string, to: string, } | { "type": "send", file: FileIn, path: string, } | { "type": "remove", path: string, folder: boolean, } | { "type": "rename", from: string, to: string, } | { "type": "makeFolder", path: string, };

export type FilesNow = { 
/**
 * What is in the folder that the step was about.
 */
files: Array<RemoteFile>, 
/**
 * Where a fetched file is on this computer.
 */
saved: string | null, };

export type Finding = { subject: FindingSubject, severity: Severity, detail: string, 
/**
 * Configuration commands that fix it, where that is mechanical.
 */
commands: Array<string>, 
/**
 * It is about something a firewall has from Panorama, where alone it can be
 * changed.
 */
pushed: boolean, };

export type FindingSubject = { "type": "rule", rule: RuleLink, } | { "type": "object", object: ObjectLink, } | { "type": "setting", path: string, line: number | null, 
/**
 * The firewall that has it, in a configuration for several.
 */
firewall: string | null, } | { "type": "policy" };

export type Format = "html" | "pdf" | "xlsx" | "docx" | "markdown" | "csv" | "json";

/** A line that matched a search. */
export type Found = { path: string, line: number, text: string, };

/** What a search came upon. */
export type FoundLines = { lines: Array<Found>, 
/**
 * Lines that match as well, but are not listed.
 */
more: number, };

/** Where such a rule is written. */
export type FoundRule = { 
/**
 * The policy of this firewall.
 */
on: On, rule: RuleLink, };

export type Grade = "good" | "unknown" | "attention" | "bad";

/** A statement about traffic that has to stay true. */
export type Guard = { 
/**
 * Empty for a new one.
 */
id: string, name: string, 
/**
 * Why it matters.
 */
reason: string, must: Must, question: TrafficQuestion, 
/**
 * Device groups or virtual systems it is meant for, with everything
 * below them. Everywhere when empty.
 */
places: Array<string>, 
/**
 * Also hold it against traffic within a zone that only the default rule
 * allows. That counts anyway where the statement is about a single zone.
 */
sameZone: boolean, changedAt: number, };

export type GuardCheck = { on: On, 
/**
 * Every device group or virtual system, not just the one that is open.
 */
everywhere: boolean, 
/**
 * Instead of those that are saved.
 */
guards?: Array<Guard>, 
/**
 * All traffic that goes against a statement, with every name in it.
 */
whole?: boolean, };

/** A statement, held against one policy. */
export type GuardResult = { guard: Guard, 
/**
 * The statement in one line.
 */
statement: string, place: string, target: TargetRef, state: GuardState, 
/**
 * How it was before, where two configurations are compared.
 */
before: GuardState | null, 
/**
 * Why it cannot be said, or is of no concern here.
 */
note: string, 
/**
 * The rules that go against it, with the traffic.
 */
against: Array<Decided>, };

export type GuardState = "elsewhere" | "holds" | "unclear" | "broken";

export type HaState = { enabled: boolean, mode: string, state: string, peerState: string | null, peerAddress: string | null, peerConnected: boolean, 
/**
 * `synchronized`, or what is wrong with it.
 */
sync: string | null, priority: number | null, preemptive: boolean, secondsInState: number, lastReason: string | null, 
/**
 * Control and data links towards the peer.
 */
links: Array<LinkState>, 
/**
 * Interfaces and paths that decide about failover.
 */
monitored: Array<LinkState>, };

export type Health = { id: string, area: string, title: string, grade: Grade, summary: string, 
/**
 * The things concerned, one per line.
 */
details: Array<string>, 
/**
 * What to do. Empty when nothing has to be done.
 */
advice: string, 
/**
 * A guided procedure for it.
 */
runbook: string | null, };

/** A clue that was found. */
export type Hit = { says: string, points: Array<string>, against: Array<string>, weight: number, };

/** When matches were read, and firewalls that did not answer. */
export type HitsRead = { at: number, missing: Array<string>, };

/** Whose matches to count. */
export type HitsWanted = { 
/**
 * On every firewall that has one of the rules, also those of other places.
 * Only that tells whether a rule is of any use.
 */
everywhere?: boolean, source: string, 
/**
 * The newest one if absent.
 */
snapshot?: number, 
/**
 * The first place with rules if absent.
 */
target?: TargetRef, };

export type Holder = { object: ObjectLink, label: string, value: string, 
/**
 * How many addresses it covers. The narrower, the more it says.
 */
size: number, uses: number, };

/** One router on the way. */
export type Hop = { number: number, address: string | null, name: string | null, 
/**
 * One per try. `null` where nothing came back.
 */
milliseconds: Array<number | null>, target: boolean, };

export type Imported = { added: number, total: number, 
/**
 * Lines that could not be read.
 */
skipped: Array<string>, };

/** Something the procedure needs to know first, such as an address. */
export type Input = { id: string, label: string, example: string, optional: boolean, };

export type InterfaceCounters = { name: string, received: number, sent: number, packetsReceived: number, packetsSent: number, errors: number, drops: number, };

export type InterfaceState = { name: string, 
/**
 * `None` for logical interfaces, which have no link of their own.
 */
up: boolean | null, speed: number | null, duplex: string | null, mac: string | null, zone: string | null, address: string | null, router: string | null, vlan: number | null, };

/** How a job of Panorama went on one of the firewalls it was for. */
export type JobShare = { serial: string, name: string, 
/**
 * `OK`, `FAIL` or `PEND`.
 */
result: string, details: Array<string>, };

export type JobStatus = { id: number, kind: string, user: string, queued: string, finished: string | null, 
/**
 * It has ended, on every firewall it was for.
 */
done: boolean, 
/**
 * It has ended and went well, on every firewall it was for.
 */
ok: boolean, 
/**
 * `OK`, `FAIL` or `PEND`, as the device says it of the job as a whole.
 * That a firewall refused what Panorama sent does not always show here.
 */
result: string, progress: number, details: Array<string>, 
/**
 * The firewalls Panorama sent something to.
 */
devices: Array<JobShare>, };

export type KeepRequest = { source: string, label: string, };

/** Facts somebody kept, for example before maintenance. */
export type Keepsake = { id: string, source: string, name: string, label: string, at: number, facts: Facts, };

/** A rule that looked removable on its own but is needed once others go. */
export type Kept = { rule: RuleLink, why: string, };

/** A copy of a file that is kept with a case, such as a capture. */
export type KeptFile = { name: string, bytes: number, 
/**
 * SHA-256 of the contents, which are checked against it at every use.
 */
sha256: string, };

export type Keys = { id: string, text: string, };

export type Kind = "text" | "number" | "code";

/** A network and everything known about it. */
export type KnownNetwork = { network: string, size: number, 
/**
 * How deep it lies inside other networks of the list.
 */
depth: number, names: Array<string>, 
/**
 * Interfaces in it, as `firewall interface (zone)`.
 */
interfaces: Array<string>, 
/**
 * Static routes to it, as `firewall via next hop`.
 */
routes: Array<string>, 
/**
 * Address objects that mean exactly this network.
 */
objects: Array<string>, 
/**
 * Whether the imported list has it.
 */
planned: boolean, remarks: Array<string>, };

export type LabDevice = { name: string, model: string, serial: string, api: string, console: string, };

export type LabStatus = { running: boolean, devices: Array<LabDevice>, troubles: Array<LabTrouble>, user: string, password: string, };

export type LabTrouble = { trouble: Trouble, title: string, about: string, device: string, 
/**
 * For how long it has been going on, if it is.
 */
minutes: number | null, };

/** A header or payload, and which bytes it is made of. */
export type Layer = { name: string, start: number, end: number, fields: Array<[string, string]>, };

export type License = { feature: string, description: string, expires: string | null, expired: boolean, 
/**
 * Negative once it has run out; empty for perpetual licences.
 */
daysLeft: number | null, };

/** A metric with a ceiling, and when it gets there. */
export type Limit = { metric: string, outlook: Outlook, };

export type LinkKind = "interface" | "tunnel" | "bgp" | "default";

export type LinkState = { name: string, up: boolean, };

/** An external list or dynamic group with other members than before. */
export type ListChange = { name: string, added: Array<string>, removed: Array<string>, };

/** Fields of one log record, in the device's own names. */
export type LogEntry = Array<[string, string]>;

export type LogKind = "traffic" | "threat" | "url" | "wildfire" | "decryption" | "globalProtect" | "userId" | "system" | "config";

export type LogPage = { entries: Array<LogEntry>, 
/**
 * Columns worth showing first.
 */
columns: Array<string>, 
/**
 * Whether there are probably older ones.
 */
more: boolean, };

export type LogQuery = { kind: LogKind, 
/**
 * The device's filter language, such as `( addr.src in 10.1.1.1 )`.
 */
filter: string, 
/**
 * Records wanted, newest first. A device returns at most 5000 at a time.
 */
limit: number, 
/**
 * Newest records to pass over.
 */
skip: number, };

export type LogRequest = { source: string, query: LogQuery, };

/** How to sign in. The secret never leaves the core again. */
export type Login = { "type": "password", user: string, password: string, remember: boolean, } | { "type": "key", key: string, };

export type ManagedDevice = { serial: string, hostname: string, address: string, model: string, version: string, connected: boolean, uptime: string, haState: string | null, haPeer: string | null, applications: string | null, threats: string | null, templateStatus: string | null, systems: Array<ManagedVsys>, };

export type ManagedVsys = { name: string, deviceGroup: string | null, policy: string | null, };

export type ManagementPlane = { cpu: number, memory: number, swap: number, load: number, memoryTotalMb: number, };

/** The current value of a metric and where it usually is. */
export type MetricNow = { name: string, value: number, at: number, 
/**
 * How far it is from normal, in usual deviations, once this hour was
 * watched in an earlier week.
 */
deviation: number | null, 
/**
 * The last quarter of an hour, for a small chart.
 */
recent: Array<number>, };

export type MetricSeries = { metric: string, points: Array<Bucket>, };

export type MetricShift = { metric: string, shift: Shift, };

export type Must = "block" | "allow";

/** A rule as a log entry or a session of a firewall names it. */
export type NamedRule = { 
/**
 * The firewall that says so.
 */
source: string, 
/**
 * Its virtual system, if that is known.
 */
vsys?: string, 
/**
 * A security rule if absent.
 */
kind?: PolicyKind, name: string, };

/** The beginning of a list, and how long it really is. */
export type Names = { first: Array<string>, count: number, };

export type Narrowed = { 
/**
 * The rule field, as PAN-OS names it.
 */
field: string, now: Array<string>, proposed: Array<Seen>, 
/**
 * What speaks against it, although it fits what was seen.
 */
caution: string | null, 
/**
 * Those that change this field alone.
 */
commands: Array<string>, };

/** A rule nearby in terms of what it matches. */
export type Near = { rule: RuleLink | null, name: string, position: number, overlap: Overlap, 
/**
 * What the rule that was asked about does differently from this one where
 * both match, so `opened` if only the former allows.
 */
differs: EffectChange | null, };

/** A rule that would have applied but for one field. */
export type NearMiss = { rule: RuleLink, action: Action, field: string, wanted: string, got: string, };

export type NetworkInfo = { 
/**
 * The address as it was given.
 */
address: string, cidr: string, netmask: string, wildcard: string, firstHost: string, lastHost: string, broadcast: string | null, addresses: number, usable: number, scope: string, reverseZone: string, parent: string | null, previous: string | null, next: string | null, };

export type NewConnection = { name: string, address: string, trust: TrustChoice, login: Login, access: Access, };

export type NewException = { source: string, check: string, subjects: Array<string>, reason: string, until?: string, };

/** A change in what is wrong. */
export type News = { "kind": "raised", "alert": Alert } | { "kind": "cleared", "alert": Alert };

export type NodeKind = "firewall" | "network" | "outside";

/** A request that needs nothing. */
export type Nothing = Record<symbol, never>;

export type ObjectDetail = { object: ObjectLink, label: string, scopeName: string, value: string, tags: Array<string>, description: string | null, unfolded: Unfolded, 
/**
 * Addresses, ports, applications or sites it stands for in the end.
 */
covers: Array<string>, 
/**
 * How many addresses or applications these are for certain.
 */
coverSize: number | null, 
/**
 * It may stand for more, which only the firewall knows.
 */
coverMore: boolean, 
/**
 * What it held when it was read from the firewall.
 */
liveMembers: Array<string> | null, usedBy: Array<UsedBy>, 
/**
 * Objects that mean exactly the same.
 */
twins: Array<ObjectLink>, 
/**
 * Another definition that takes its place in the open device group.
 */
hiddenBy: ObjectLink | null, written: AsWritten, };

/** An object a finding points at. */
export type ObjectLink = { kind: string, scope: ScopeId, name: string, };

export type ObjectPage = { total: number, matched: number, rows: Array<ObjectRow>, 
/**
 * How many there are of each kind.
 */
kinds: Array<[string, number]>, };

export type ObjectQuery = { on: On, 
/**
 * Kinds as in `ObjectLink`. All when empty.
 */
kinds: Array<string>, 
/**
 * Words that occur in the name, the value, a tag or the description, or
 * an address the object has to contain.
 */
text?: string, 
/**
 * Only those nothing refers to.
 */
unused: boolean, 
/**
 * Every device group instead of what the open one can see.
 */
everywhere: boolean, 
/**
 * Every member of a group or list instead of the first few, for a file.
 */
whole?: boolean, offset: number, limit: number, };

export type ObjectQuestion = { on: On, object: ObjectLink, };

export type ObjectReview = { broken: Array<BrokenName>, twins: Array<Twins>, unused: number, total: number, };

export type ObjectRow = { object: ObjectLink, label: string, scopeName: string, value: string, tags: Array<string>, description: string | null, uses: number, 
/**
 * Whether something that is itself in use needs it.
 */
live: boolean, };

export type Observed = { tightening: Tightening | null, sessions: number, oldest: string | null, newest: string | null, 
/**
 * Firewalls whose logs were read.
 */
firewalls: Array<string>, 
/**
 * Those whose logs could not be read, and why.
 */
missing: Array<string>, };

/** Which configuration a question is about. */
export type On = { source: string, 
/**
 * The newest one if absent.
 */
snapshot?: number, 
/**
 * The first place with rules if absent.
 */
target?: TargetRef, };

/** Which configuration a question is about, and how much is told. */
export type OnInFull = { 
/**
 * Every member of every list, for a file that others work with. Otherwise
 * the first ones and how many more there are.
 */
whole?: boolean, source: string, 
/**
 * The newest one if absent.
 */
snapshot?: number, 
/**
 * The first place with rules if absent.
 */
target?: TargetRef, };

export type OnePacket = { id: string, number: number, };

export type OpenCapture = { id: string, name: string, 
/**
 * It was made by a simulated device.
 */
lab: boolean, summary: CaptureSummary, };

export type OpenPort = { address: string, port: number, service: string, milliseconds: number, 
/**
 * What the service says on its own, such as its version.
 */
greeting: string | null, };

export type OpenTerminal = { place: TerminalPlace, columns: number, rows: number, };

export type OpenedFiles = { id: string, home: string, };

export type OpenedTerminal = { id: string, title: string, };

/** How much traffic a pair of zones may exchange. */
export type Openness = "closed" | "narrow" | "broad" | "open";

/** One step of a change, as the device's API takes it. */
export type Operation = { 
/**
 * `set`, `edit`, `delete` or `move`.
 */
action: string, xpath: string, element: string | null, 
/**
 * For a move: `before`, `after`, `top` or `bottom`, and next to which rule.
 */
place: string | null, other: string | null, 
/**
 * The same as a command for the console.
 */
command: string, };

export type OspfLsa = { router: string, area: string, kind: string, linkId: string, advertisedBy: string, age: number, sequence: string, };

export type OspfNeighbour = { router: string, address: string, routerId: string, area: string, state: string, priority: number, deadIn: number, };

/** Such a rule with everything it names. */
export type OtherDetail = { row: OtherRow, from: Array<string>, to: Array<string>, source: Array<Unfolded>, destination: Array<Unfolded>, applications: Array<Unfolded>, services: Array<Unfolded>, categories: Array<Unfolded>, users: Array<string>, 
/**
 * Addresses it puts in the place of others, or sends traffic to.
 */
becomes: Array<Unfolded>, hitsByDevice: Array<DeviceHits>, 
/**
 * Firewalls that have it and were not counted.
 */
uncounted: Array<string>, written: AsWritten, };

export type OtherPage = { total: number, matched: number, rows: Array<OtherRow>, };

export type OtherQuery = { on: On, kind: PolicyKind, text?: string, 
/**
 * Lists with everything in them instead of the beginning, for a file.
 */
whole?: boolean, offset: number, limit: number, };

export type OtherQuestion = { on: On, kind: PolicyKind, at: RuleRef, };

/** A rule of any other kind of policy, such as NAT. */
export type OtherRow = { position: number, rule: RuleLink, scope: string, section: Section, disabled: boolean, from: Names, to: Names, source: Names, negateSource: boolean, destination: Names, negateDestination: boolean, applications: Names, services: Names, users: Names, categories: Names, 
/**
 * What else limits it, such as a schedule.
 */
onlyIf: Array<string>, 
/**
 * What it does, one thing per line.
 */
does: Array<string>, tags: Array<string>, description: string | null, hits: number | null, };

export type Outcome = "allowed" | "blocked" | "dropped" | "unclear";

/** What a configuration contains, at a glance. */
export type Outline = { snapshot: Snapshot, kind: EstateKind, hostname: string | null, version: string | null, scopes: Array<ScopeInfo>, devices: Array<DeviceInfo>, 
/**
 * Where to look first.
 */
first: TargetRef, 
/**
 * Places with a policy of their own to look at, one after the other:
 * those with firewalls, and those with nothing below them.
 */
places: Array<[string, TargetRef]>, 
/**
 * Parts that could not be understood.
 */
notes: Array<string>, 
/**
 * Where application definitions come from.
 */
applications: string | null, applicationCount: number, lines: number, };

/** Where a metric is heading. */
export type Outlook = { now: number, perHour: number, limit: number, 
/**
 * When the limit is reached if the trend holds.
 */
at: number, 
/**
 * The range eight out of ten pairs of measurements agree on.
 */
earliest: number, latest: number | null, };

/** What a command printed. */
export type Output = { command: string, text: string, 
/**
 * Why there is no text.
 */
error: string | null, 
/**
 * The command exists only at the console and has to be run there.
 */
console: boolean, };

/** How two rules' sessions relate. */
export type Overlap = "equal" | "inside" | "contains" | "partial";

export type Packet = { source: string, destination: string, protocol: number, 
/**
 * Zero for protocols without ports.
 */
port: number, application: string | null, user: string | null, category: string | null, 
/**
 * Worked out from routing when absent.
 */
from: string | null, to: string | null, };

export type PacketDetail = { number: number, 
/**
 * Microseconds since 1970.
 */
at: number, length: number, captured: number, summary: string, layers: Array<Layer>, 
/**
 * Hexadecimal, two digits per byte.
 */
bytes: string, };

export type PacketLine = { number: number, 
/**
 * Seconds since the first packet.
 */
time: number, source: string, target: string, protocol: string, length: number, summary: string, conversation: number, repeated: boolean, weight: Weight | null, };

export type PacketPage = { total: number, lines: Array<PacketLine>, };

export type PacketQuery = { id: string, filter: string, offset: number, limit: number, };

export type PanoramaLink = { server: string, connected: boolean, };

/** One thing that can be asked. */
export type Part = "info" | "time" | "pair" | "sessions" | "dataPlane" | "management" | "partitions" | "sensors" | "licenses" | "jobs" | "pending" | "panorama" | "drops" | "interfaces" | "traffic" | "arp" | "routes" | "bgp" | "ospf" | "tunnels" | "remoteUsers" | "knownUsers" | "agents";

export type Partition = { mount: string, size: string, used: string, percent: number, };

/** An alert that was raised at some time. */
export type PastAlert = { source: string, name: string, alert: Alert, 
/**
 * `None` while it still holds.
 */
cleared: number | null, };

export type Path = { hops: Array<PathHop>, 
/**
 * How the walk ended.
 */
ending: string, outcome: Outcome, };

export type PathHop = { device: string, serial: string, 
/**
 * The virtual system it arrives in.
 */
vsys: string, trace: Trace, 
/**
 * What lies before this firewall and is not known here, such as a
 * provider's router.
 */
gap: string | null, 
/**
 * Whether its routes came from the firewall itself.
 */
liveRoutes: boolean, };

export type PathRequest = { on: On, packet: Packet, 
/**
 * Ask every firewall on the way for the routes it has now.
 */
liveRoutes: boolean, };

/** What a commit on a device would put into effect. */
export type Pending = { 
/**
 * Whether the candidate configuration differs from the running one.
 */
any: boolean, 
/**
 * Who changed what, as far as the device tells.
 */
changes: Array<Uncommitted>, };

export type PingRequest = { host: string, 
/**
 * With a port, connections are timed instead of echo requests.
 */
port?: number, count: number, };

export type Plan = { shares: Array<Share>, free: Array<string>, };

export type PlanRequest = { network: string, 
/**
 * Names and how many hosts each needs.
 */
wanted: Array<[string, number]>, };

/** What a change means for the traffic of one place. */
export type PolicyChange = { name: string, target: TargetRef, 
/**
 * The security rules treat every session as before. Proven, not sampled.
 */
equivalent: boolean, complete: boolean, touchedBefore: number, touchedAfter: number, rows: Array<TrafficRow>, };

export type PolicyKind = "security" | "nat" | "pbf" | "decryption" | "authentication" | "qos" | "dos" | "appOverride" | "tunnelInspect" | "packetBroker" | "sdwan";

/** Preferences of the window, which the core does not need to understand. */
export type Preference = { name: string, 
/**
 * JSON text. Empty when nothing was stored.
 */
value: string, };

/** What a device printed. */
export type Printout = { source: string, name: string, outputs: Array<Output>, problem: string | null, };

export type Privacy = "none" | "des" | "aes128" | "aes192" | "aes256";

/** How to prove who one is. */
export type Proof = { "type": "password", password: string, } | { "type": "key", text: string, passphrase: string | null, };

export type Proposal = { state: WishState, 
/**
 * What happens to this traffic today.
 */
today: Answer, 
/**
 * The device group or virtual system the rule goes into.
 */
scope: string, section: Section, 
/**
 * The rule it has to come before, if its place matters.
 */
before: RuleLink | null, operations: Array<Operation>, undo: Array<Operation>, 
/**
 * What the new rule changes, exactly.
 */
effect: PolicyChange, extend: Array<Extension>, advice: Array<Advice>, 
/**
 * Finds sessions in a traffic log that the rule may concern.
 */
log: string, };

export type RawReply = { xml: string, milliseconds: number, };

export type RawRequest = { source: string, 
/**
 * Names and values as the API takes them, without the key.
 */
form: Array<[string, string]>, 
/**
 * Somebody has agreed that it may change something.
 */
agreed: boolean, };

export type ReachQuestion = { on: On, host: string, zone?: string, };

export type Reachability = { address: string, sent: number, received: number, loss: number, fastest: number | null, median: number | null, slowest: number | null, 
/**
 * Mean difference between one answer and the next.
 */
jitter: number | null, };

/** A control in a published framework that a check relates to. */
export type Reference = { framework: string, control: string, };

/** A readable cube. `any` stands for a whole dimension. */
export type Region = { from: Array<string>, to: Array<string>, source: Array<string>, destination: Array<string>, applications: Array<string>, services: Array<string>, users: Array<string>, categories: Array<string>, 
/**
 * Side conditions, such as "schedule X is active".
 */
conditions: Array<string>, 
/**
 * Lists and groups that take in all of this traffic, unless the question
 * names them itself.
 */
onlyIn: Array<string>, 
/**
 * Lists and groups that leave some of what the question names out of it.
 */
notIn: Array<string>, 
/**
 * Filters that must select an application the question names, and those
 * that must not. Which ones they select, only the firewall knows.
 */
ifSelected: Array<string>, unlessSelected: Array<string>, 
/**
 * Whether anything the question names is in those it has to be in, and so
 * whether there is such traffic at all, only the firewall knows.
 */
unsure: boolean, 
/**
 * Both ends are behind the same router or tunnel, so this traffic does not
 * come through here.
 */
passesBy: boolean, };

/** How long a PAN-OS release is maintained. */
export type Release = { release: string, published: string, standardUntil: string, extendedUntil: string | null, };

export type Remark = { weight: Weight, text: string, };

export type RemoteCapture = { source: string, name: string, };

export type RemoteFile = { name: string, folder: boolean, link: boolean, size: number, 
/**
 * Seconds since 1970.
 */
modified: number, 
/**
 * `rwxr-x---`
 */
rights: string, };

export type RemoteUser = { user: string, domain: string | null, computer: string, client: string, version: string | null, address: string, publicAddress: string, region: string | null, tunnel: string, 
/**
 * Seconds since 1970.
 */
since: number | null, };

export type Replay = { sessions: number, 
/**
 * Sessions the change treats exactly as before, and the rules that do.
 */
same: number, kept: Array<Replayed>, 
/**
 * Sessions between zones that only the log knows. They are not judged.
 */
strange: number, 
/**
 * Sessions whose rule depends on something not known here.
 */
unsure: number, 
/**
 * Sessions where the rule in the log is the one worked out here.
 */
agrees: number, different: Array<Replayed>, 
/**
 * Sessions a new or changed rule may decide otherwise. The log does not
 * tell, for example because the application was never found out.
 */
perhaps: Array<Replayed>, oldest: string | null, newest: string | null, searched: Searched, 
/**
 * The time of the oldest entry in the log, if all of it was searched.
 */
since: string | null, };

export type ReplayRequest = { trial: Trial, 
/**
 * The firewall whose logs to use.
 */
device: string, filter: string, sessions: number, };

/** Logged sessions that would now be decided by another rule. */
export type Replayed = { beforeName: string, beforeAction: Action | null, afterName: string, afterAction: Action | null, sessions: number, 
/**
 * How many addresses and users they are from, and how many addresses they
 * go to.
 */
sources: number, users: number, destinations: number, 
/**
 * Sessions of this kind, in words, the most frequent first.
 */
examples: Array<[string, number]>, };

export type Reply = { number: number, from: string, 
/**
 * `None` when nothing came back.
 */
milliseconds: number | null, note: string, };

export type ReportRequest = { what: ReportSubject, format: Format, 
/**
 * Sent back to the window if absent.
 */
path?: string, 
/**
 * At the foot of every page, such as how confidential it is.
 */
note?: string, };

/** What to write about. */
export type ReportSubject = { "type": "audit", on: On, 
/**
 * Every place of the configuration, not just the one that is open.
 */
everywhere: boolean, } | { "type": "rules", on: On, everywhere: boolean, filter: string | null, } | { "type": "exposure", on: On, everywhere: boolean, } | { "type": "ask", request: AskPolicy, } | { "type": "reachable", request: ReachQuestion, } | { "type": "cleanup", request: CleanupRequest, } | { "type": "guards", request: GuardCheck, } | { "type": "comparison", request: CompareRequest, } | { "type": "trace", request: TraceRequest, } | { "type": "path", request: PathRequest, } | { "type": "fleet", sources: Array<string>, } | { "type": "facts", request: CompareFacts, } | { "type": "case", id: string, } | { "type": "syslog", search: string, kind: string, } | { "type": "given", document: Document, };

export type Resize = { id: string, columns: number, rows: number, };

export type RouteState = { router: string, destination: string, nextHop: string, interface: string | null, metric: number, 
/**
 * `connected`, `static`, `ospf`, `bgp`, `rip` or `other`.
 */
source: string, active: boolean, age: number | null, };

export type RuleDetail = { row: RuleRow, uuid: string | null, schedule: string | null, groupTag: string | null, 
/**
 * Firewalls it is limited to, or kept from.
 */
limitedTo: Array<string>, limitInverted: boolean, 
/**
 * Nowhere for a rule that decides last without being written.
 */
line: number | null, source: Array<Unfolded>, destination: Array<Unfolded>, applications: Array<Unfolded>, services: Array<Unfolded>, categories: Array<Unfolded>, users: Array<string>, from: Array<string>, to: Array<string>, sourceHip: Array<string>, destinationHip: Array<string>, 
/**
 * What else limits it, such as a mobile subscriber.
 */
limits: Array<string>, 
/**
 * What else it sets, such as marking.
 */
options: Array<string>, 
/**
 * Addresses it covers in the end, joined and sorted, then by name what only
 * the firewall can resolve.
 */
sourceAddresses: Array<string>, destinationAddresses: Array<string>, 
/**
 * Why it is needed or not, in a sentence.
 */
explanation: string, others: Array<Near>, 
/**
 * Others that are not listed.
 */
moreOthers: number, 
/**
 * On each firewall that has the rule, also those of other places.
 */
hitsByDevice: Array<DeviceHits>, 
/**
 * Firewalls that have it and were not counted.
 */
uncounted: Array<string>, written: AsWritten, };

/** A rule a result points at. */
export type RuleLink = { policy: PolicyKind, at: RuleRef, name: string, };

/** A window into the policy. */
export type RulePage = { total: number, matched: number, rows: Array<RuleRow>, 
/**
 * Whether verdicts are known already.
 */
assessed: boolean, 
/**
 * When matches were counted, if they were.
 */
counted: number | null, 
/**
 * Firewalls that were not. A rule that matched nothing elsewhere may be in
 * use there.
 */
uncounted: Array<string>, };

export type RuleQuery = { on: On, filter?: string, offset: number, limit: number, 
/**
 * Every name in every field, instead of the first ones.
 */
whole?: boolean, };

export type RuleQuestion = { on: On, at: RuleRef, };

/** Identifies one rule in an estate. */
export type RuleRef = { scope: ScopeId, section: Section, index: number, };

export type RuleRow = { 
/**
 * Counted from zero, in the order of evaluation.
 */
position: number, 
/**
 * `None` for the rules PAN-OS adds at the end.
 */
rule: RuleLink | null, name: string, scope: string, section: Section, disabled: boolean, action: Action, from: Names, to: Names, zones: ZoneScope, source: Names, negateSource: boolean, destination: Names, negateDestination: boolean, users: Names, applications: Names, services: Names, categories: Names, 
/**
 * What else has to be so, such as an active schedule.
 */
onlyIf: Array<string>, 
/**
 * Security profiles or their group.
 */
inspection: Array<string>, grouped: boolean, logStart: boolean, logEnd: boolean, logForwarding: string | null, tags: Array<string>, description: string | null, verdict: Verdict | null, hits: number | null, lastHit: number | null, };

export type RunRequest = { sources: Array<string>, commands: Array<string>, };

export type Runbook = { id: string, area: string, title: string, symptoms: Array<string>, inputs: Array<Input>, causes: Array<Cause>, steps: Array<RunbookStep>, };

export type RunbookStep = { title: string, why: string, health: Array<string>, 
/**
 * Commands, with inputs in braces.
 */
commands: Array<string>, clues: Array<Clue>, 
/**
 * How to read the result.
 */
then: string, };

export type SarifRequest = { on: On, 
/**
 * Every place of the configuration, not just the one that is open.
 */
everywhere: boolean, path?: string, };

export type SaveKeptFile = { file: KeptFile, 
/**
 * Sent back to the window if absent.
 */
path?: string, };

export type ScanRequest = { 
/**
 * Names, addresses, networks and ranges.
 */
hosts: string, 
/**
 * `22, 80, 8000-8100`. Empty checks the common ones.
 */
ports: string, timeoutMs: number, };

export type ScanSummary = { hosts: number, probes: number, open: Array<OpenPort>, 
/**
 * Refused, which proves that the host is there.
 */
closed: number, 
/**
 * Nothing came back, as when a firewall drops the packets.
 */
silent: number, seconds: number, };

export type ScopeId = number;

/** A device group, `shared` or a virtual system. */
export type ScopeInfo = { name: string, 
/**
 * The name people know it by, if there is another one.
 */
label: string | null, kind: ScopeKind, parent: string | null, description: string | null, 
/**
 * Rules written here, for each kind of policy.
 */
rules: Array<[PolicyKind, number]>, objects: number, 
/**
 * Firewalls it applies to, those of its children included.
 */
devices: number, target: TargetRef, };

export type ScopeKind = "shared" | "deviceGroup" | "vsys";

/** An audit at one time, to see where things are going. */
export type Score = { at: number, snapshot: number, target: string, score: number | null, findings: number, };

export type SearchFor = { text: string, 
/**
 * The configuration that is open.
 */
on?: On, };

/** How far a search in a log got. */
export type Searched = "enough" | "all" | "cut";

/** Where in the evaluation order a rulebase sits. */
export type Section = "pre" | "local" | "post" | "default";

/** One value a rule has been seen to need. */
export type Seen = { value: string, sessions: number, 
/**
 * Why it is proposed although it was not seen itself.
 */
note: string | null, };

export type Sensor = { 
/**
 * `thermal`, `fan`, `power` or `power-supply`.
 */
kind: string, name: string, value: number | null, unit: string, alarm: boolean, };

export type SerialPort = { name: string, 
/**
 * What the adapter calls itself.
 */
description: string, };

export type SeriesRequest = { source: string, metrics: Array<string>, from: number, to: number, points: number, };

/** Real sessions like the one that was traced. */
export type SessionEvidence = { sessions: Array<SessionState>, 
/**
 * The latest first.
 */
logs: Array<LogEntry>, 
/**
 * There are older entries as well.
 */
older: boolean, filter: string, problems: Array<string>, };

export type SessionRequest = { source: string, 
/**
 * Name and value of each condition, such as `source` and an address.
 */
filter: Array<[string, string]>, };

export type SessionState = { id: number, source: string, destination: string, sourcePort: number, destinationPort: number, protocol: number, application: string, from: string, to: string, rule: string, state: string, bytes: number, 
/**
 * Addresses after translation, when they differ.
 */
translatedSource: string | null, translatedDestination: string | null, ingress: string, egress: string, started: string, };

export type SessionStats = { active: number, maximum: number, tcp: number, udp: number, icmp: number, perSecond: number, packetsPerSecond: number, kilobitsPerSecond: number, };

/** Two lists of addresses compared, each with as few networks as possible. */
export type SetInfo = { first: Array<string>, firstSize: number, second: Array<string>, secondSize: number, both: Array<string>, onlyFirst: Array<string>, onlySecond: Array<string>, either: Array<string>, };

export type SetRequest = { first: string, second: string, };

/** Settings of the application itself. */
export type Settings = { 
/**
 * Seconds between two readings of a watched device.
 */
everySeconds: number, keepHistoryDays: number, keepSnapshotsDays: number, 
/**
 * Read the configuration whenever somebody has committed.
 */
followCommits: boolean, 
/**
 * Lock the vault after this many minutes without use, or never with 0.
 */
lockAfterMinutes: number, };

export type Severity = "info" | "low" | "medium" | "high" | "critical";

/** A part of the plan for a network. */
export type Share = { name: string, hosts: number, network: string, usable: number, };

/** How a metric during some time differs from the time before. */
export type Shift = { before: number, during: number, 
/**
 * The difference measured against the usual movement from one measurement
 * to the next.
 */
strength: number, };

/** One side of a conversation. */
export type Side = { address: string, port: number, packets: number, bytes: number, 
/**
 * Without headers.
 */
payload: number, repeated: number, resets: number, 
/**
 * Times this side said that it cannot take any more.
 */
full: number, };

export type Signature = { id: string, title: string, severity: AlertSeverity, 
/**
 * All of these have to hold.
 */
when: Array<Condition>, 
/**
 * For how long, before anybody is told.
 */
holdSeconds: number, meaning: string, advice: Array<string>, 
/**
 * Commands that show more.
 */
commands: Array<string>, 
/**
 * A guided procedure that starts from here.
 */
runbook: string | null, };

export type Snapshot = { id: number, source: string, takenAt: number, 
/**
 * When the device was last seen with exactly this configuration.
 */
seenAt: number, 
/**
 * BLAKE3 of the contents.
 */
hash: string, size: number, reason: string, note: string, 
/**
 * Kept when old snapshots are cleared.
 */
pinned: boolean, };

export type SnapshotExport = { id: number, 
/**
 * Where to write it. Without it, the contents come back.
 */
path?: string, };

export type SnapshotNote = { id: number, note: string, pinned: boolean, };

export type SnmpInterface = { index: number, name: string, description: string, enabled: boolean, up: boolean, megabits: number, mtu: number, bytesIn: string, bytesOut: string, errors: string, discards: string, };

export type SnmpOverview = { name: string, description: string, location: string, contact: string, uptime: string, 
/**
 * What a Palo Alto Networks firewall says about itself.
 */
firewall: Array<[string, string]>, interfaces: Array<SnmpInterface>, };

/** How to ask a device. An empty user means version 2c with a community. */
export type SnmpTarget = { host: string, 
/**
 * 0 is 161.
 */
port: number, 
/**
 * Only for old devices that do not know version 2c.
 */
version1: boolean, community: string, user: string, digest: Digest, password: string, privacy: Privacy, privacyPassword: string, };

export type SnmpValue = { oid: string, 
/**
 * A name for what is commonly known.
 */
name: string, kind: string, value: string, };

export type SnmpWalk = { values: Array<SnmpValue>, 
/**
 * There was more than could be listed.
 */
cut: boolean, };

/** Anything with a configuration to look at. */
export type Source = { id: string, name: string, kind: SourceKind, 
/**
 * The Panorama that manages it.
 */
parent: string | null, lab: boolean, access: Access, address: string, model: string, version: string, serial: string, 
/**
 * `active` or `passive`, and the other half of the pair.
 */
role: string | null, peer: string | null, groups: Array<string>, 
/**
 * Whether settings from Panorama have arrived, such as `In Sync`.
 */
templateStatus: string | null, 
/**
 * Whether policy from Panorama has arrived.
 */
policyStatus: string | null, applications: string | null, state: SourceState, watched: boolean, 
/**
 * The newest configuration that is stored.
 */
snapshot: Snapshot | null, 
/**
 * It is a tech-support file, which has more to read than a configuration.
 */
support: boolean, 
/**
 * A change from here that is on the device but not committed.
 */
waiting: Waiting | null, };

export type SourceKind = "firewall" | "panorama" | "file";

/** Whether a device answers. */
export type SourceState = { reachable: boolean | null, problem: string, at: number, };

export type SpanRequest = { source: string, from: number, to: number, };

export type SplitRequest = { network: string, length: number, };

/** Packets of one flow, towards the server and back. */
export type StageCount = { there: number, back: number, };

export type StageFile = { stage: CaptureStage, id: string, };

export type StageFlow = { protocol: string, client: string, server: string, 
/**
 * The same flow after address translation, when it differs.
 */
translated: string | null, receive: StageCount, firewall: StageCount, transmit: StageCount, drop: StageCount, weight: Weight, verdict: string, 
/**
 * What to look at next.
 */
advice: string, };

export type StageReport = { stages: Array<CaptureStage>, flows: Array<StageFlow>, notes: Array<string>, };

/** A state such as that of a peer or a tunnel. */
export type StateNow = { name: string, value: string, since: number, 
/**
 * How often it changed since watching began.
 */
changes: number, };

export type StepRequest = { 
/**
 * One name for the whole run, so that nothing is asked twice.
 */
run: string, source: string, runbook: string, step: number, inputs: { [key in string]: string }, };

export type StepResult = { step: number, outputs: Array<Output>, health: Array<Health>, hits: Array<Hit>, };

export type StepStatus = "skipped" | "passed" | "changed" | "stopped" | "unclear";

/** Something the text in the search field could mean. */
export type Suggestion = { "type": "flow", packet: Packet, text: string, } | { "type": "address", text: string, } | { "type": "rule", rule: RuleLink, position: number, note: string, } | { "type": "object", kind: string, scope: ScopeId, scopeName: string, name: string, value: string, } | { "type": "device", source: string, name: string, note: string, } | { "type": "command", command: string, text: string, } | { "type": "runbook", id: string, title: string, area: string, } | { "type": "document", kind: string, id: string, title: string, excerpt: string, };

/** A possible cause with everything that speaks for it. */
export type Suspect = { cause: Cause, score: number, evidence: Array<string>, };

export type SyslogMessage = { number: number, 
/**
 * Milliseconds since 1970, by this computer's clock.
 */
at: number, from: string, 
/**
 * 0 is an emergency, 7 is for debugging.
 */
severity: number, facility: number, host: string, 
/**
 * `traffic`, `threat` and so on. Empty for what no firewall sent.
 */
kind: string, text: string, 
/**
 * The same names as in the log viewer.
 */
fields: LogEntry, };

export type SyslogQuery = { search: string, kind: string, limit: number, };

export type SyslogStart = { 
/**
 * Where to listen, such as `0.0.0.0:514`.
 */
address: string, 
/**
 * Messages to keep.
 */
keep: number, };

export type SyslogStatus = { address: string, received: number, kept: number, senders: Array<[string, number]>, kinds: Array<[string, number]>, };

export type SystemInfo = { hostname: string, model: string, family: string, serial: string, version: string, address: string, uptime: string, uptimeSeconds: number, applications: string | null, 
/**
 * When that release was published, as `2026-12-18`.
 */
applicationsFrom: string | null, threats: string | null, antivirus: string | null, wildfire: string | null, urlFiltering: string | null, isPanorama: boolean, multiVsys: boolean, advancedRouting: boolean, mode: string, certificate: string | null, 
/**
 * It belongs to the lab of VERTEX. No real device says that.
 */
simulated: boolean, };

export type Table = { title: string, columns: Array<Column>, rows: Array<Array<Cell>>, };

/** Whose policy to look at. */
export type TargetRef = { "type": "scope", name: string, } | { "type": "device", serial: string, vsys: string, };

/** Where a terminal leads. */
export type TerminalPlace = { "type": "device", source: string, } | { "type": "host", host: string, port: number, user: string, proof: Proof, known: string | null, oldAlgorithms: boolean, } | { "type": "serial", port: string, speed: number, };

/** What a clue looks at. */
export type Test = { health: string, is: Array<Grade>, } | { counter: string, above: number, } | { find: string, above: number | null, below: number | null, absent: boolean, };

export type TextPart = { lines: Array<string>, total: number, };

export type TightenRequest = { on: On, at: RuleRef, 
/**
 * Sessions to look at, newest first, for each firewall.
 */
sessions: number, };

export type Tightening = { rule: RuleLink, sessions: number, fields: Array<Narrowed>, 
/**
 * Fields left alone, and why.
 */
untouched: Array<string>, 
/**
 * Observed sessions the rule would still allow with every field narrowed.
 */
stillAllowed: number, };

/** A figure to be read at a glance. */
export type Tile = { label: string, value: string, note: string, tone: Tone, };

export type TimeServer = { name: string, status: string, reachable: boolean, };

export type TimeSync = { 
/**
 * The server the clock follows, if any.
 */
source: string | null, servers: Array<TimeServer>, };

export type TlsReport = { address: string, name: string, milliseconds: number, version: string, cipher: string, keyExchange: string, 
/**
 * As sent by the server.
 */
chain: Array<CertificateInfo>, chainPem: string, trusted: boolean, 
/**
 * Why this computer does not trust it.
 */
distrust: string, versions: Array<VersionInfo>, remarks: Array<Remark>, };

export type TlsRequest = { host: string, port: number, 
/**
 * The name to ask for, when it is not the host.
 */
name: string, 
/**
 * Try every version and cipher, which takes longer.
 */
versions: boolean, };

export type Tone = "plain" | "good" | "note" | "warning" | "bad";

export type Topology = { nodes: Array<TopologyNode>, links: Array<TopologyLink>, };

export type TopologyLink = { from: string, to: string, kind: LinkKind, label: string, interface: string | null, zone: string | null, };

export type TopologyNode = { id: string, kind: NodeKind, name: string, detail: string, 
/**
 * The firewalls behind it, as sources. Two for a pair.
 */
sources: Array<string>, };

export type Trace = { 
/**
 * The session with everything that was worked out filled in.
 */
packet: Packet, outcome: Outcome, summary: string, 
/**
 * Things that could change the outcome.
 */
caveats: Array<string>, steps: Array<TraceStep>, nearMisses: Array<NearMiss>, rule: RuleLink | null, ingress: string | null, egress: string | null, gateway: string | null, 
/**
 * The zone the session would leave by before NAT, which NAT rules look at.
 */
natZone: string | null, 
/**
 * Addresses after NAT.
 */
sentSource: string, sentDestination: string, sentPort: number, 
/**
 * A route that a protocol has learned could lead elsewhere. Only the
 * firewall knows those.
 */
routesMissing: boolean, };

export type TraceRequest = { on: On, packet: Packet, 
/**
 * Use the routing table the firewall has now, not the one its
 * configuration describes.
 */
liveRoutes: boolean, };

export type TraceStage = "application" | "ingress" | "policyForwarding" | "route" | "nat" | "routeAfterNat" | "security" | "decryption";

export type TraceStep = { stage: TraceStage, status: StepStatus, title: string, details: Array<string>, rule: RuleLink | null, };

export type Traced = { trace: Trace, 
/**
 * The firewall it was followed through, as a source.
 */
device: string | null, 
/**
 * Whether routes came from the firewall itself.
 */
liveRoutes: boolean, };

/** A question about traffic, in the terms of a rule. Empty lists mean any. */
export type TrafficQuestion = { from: Array<string>, to: Array<string>, 
/**
 * Addresses, networks, ranges or object names.
 */
source: Array<string>, destination: Array<string>, 
/**
 * Sources and destinations this is not about.
 */
sourceExcept: Array<string>, destinationExcept: Array<string>, applications: Array<string>, services: Array<string>, users: Array<string>, 
/**
 * Only addresses count that live behind the zone they come from or go to,
 * as far as interfaces and routes tell. A forged source is not found this
 * way. Where a side names both, it is taken as it is written, and so are
 * the addresses a guardrail names.
 */
resident: boolean, };

/** Traffic that is treated differently, by the rules responsible. */
export type TrafficRow = { kind: EffectChange, before: RuleLink | null, beforeName: string, beforeAction: Action | null, after: RuleLink | null, afterName: string, afterAction: Action | null, regions: Array<Region>, more: number, };

export type Transport = "udp" | "tcp" | "tls";

/** What logged sessions are held against. */
export type Trial = { "type": "between", before: On, after: On, } | { "type": "wish", wish: Wish, extend: RuleRef | null, };

/** Something going wrong, for as long as it is switched on. */
export type Trouble = "flood" | "bufferLeak" | "memoryLeak" | "badLink" | "unstablePeer" | "tunnelDown" | "outOfSync" | "agentDown" | "cutOff";

export type TroubleSwitch = { trouble: Trouble, on: boolean, minutesAgo: number, };

/** Which certificates of a device to accept. */
export type TrustChoice = { "type": "system" } | { "type": "pinned", fingerprint: string, } | { "type": "authority", pem: string, };

export type TunnelState = { name: string, gateway: string, interface: string | null, peer: string, 
/**
 * `active`, `init` or `inactive`.
 */
state: string, monitored: boolean | null, encryption: string | null, hash: string | null, 
/**
 * Seconds until the keys are renewed.
 */
lifetime: number | null, };

/** Objects that mean the same. */
export type Twins = { label: string, value: string, objects: Array<ObjectLink>, };

/** Something that was changed but is not committed yet. */
export type Uncommitted = { 
/**
 * The administrator who did it.
 */
owner: string, 
/**
 * Such as `SET`, `EDIT` or `DELETE`.
 */
action: string, 
/**
 * Where, in the words of the command line.
 */
place: string, };

/** How a name in a rule unfolds. */
export type Unfolded = { name: string, 
/**
 * Its definition. Nothing for what stands there as such.
 */
object: ObjectLink | null, value: string | null, problem: string | null, children: Array<Unfolded>, };

/** Something that refers to an object. */
export type UsedBy = { "type": "rule", rule: RuleLink, scopeName: string, field: string, disabled: boolean, } | { "type": "object", object: ObjectLink, scopeName: string, field: string, } | { "type": "setting", path: string, field: string, };

export type UserAgent = { name: string, host: string, state: string, version: string | null, };

export type UserMapping = { address: string, user: string, source: string, expires: number, vsys: string, };

export type UserRule = { rule: RuleLink, users: Array<string>, from: Array<string>, hits: number | null, disabled: boolean, };

/** Whether rules that name users can work at all. */
export type UserRules = { 
/**
 * Rules that name users or groups, with their matches if counted.
 */
rules: Array<UserRule>, counted: boolean, 
/**
 * Firewalls that were not counted, where rules may match nonetheless.
 */
uncounted: Array<string>, mapped: number, 
/**
 * Zones where users are not looked up although rules expect them there.
 */
blindZones: Array<string>, };

export type VaultState = "new" | "locked" | "open";

export type VaultStatus = { state: VaultState, hasPassword: boolean, 
/**
 * Opens with the user's sign-in to this computer.
 */
hasSystem: boolean, items: number, };

export type VaultStep = { "type": "unlock", password: string, } | { "type": "unlockWithSystem" } | { "type": "lock" } | { "type": "setPassword", password: string, } | { "type": "removePassword" } | { "type": "useSystem" } | { "type": "stopUsingSystem" };

/** Whether a rule does anything, in the words of a table. */
export type Verdict = "needed" | "shadowed" | "redundant" | "disabled" | "dead" | "undecided";

/** A protocol version, and the ciphers accepted with it in the server's order. */
export type VersionInfo = { name: string, accepted: boolean, ciphers: Array<CipherInfo>, };

/** A change in the candidate configuration that was put there from here. */
export type Waiting = { title: string, at: number, 
/**
 * It may not be all of it: VERTEX ended while it was being put there, or
 * it failed and could not be put back.
 */
partial: boolean, };

export type WakeRequest = { mac: string, broadcast: string, };

export type WalkRequest = { target: SnmpTarget, root: string, };

/** Everything being watched, in a line each. */
export type WatchLine = { source: string, name: string, since: number, 
/**
 * When it answered last since then. Before that, no alert means nothing.
 */
heard: number | null, 
/**
 * Why it cannot even be asked, such as a locked vault.
 */
held: Fault | null, 
/**
 * How many questions it does not answer.
 */
missing: number, alerts: Array<Alert>, };

export type WatchSwitch = { sources: Array<string>, on: boolean, };

export type Watching = { source: string, name: string, since: number, 
/**
 * When it answered last since then.
 */
heard: number | null, 
/**
 * Why it cannot even be asked, such as a locked vault.
 */
held: Fault | null, 
/**
 * What it did not tell although it answers, and why.
 */
missing: { [key in string]: string }, metrics: Array<MetricNow>, states: Array<StateNow>, alerts: Array<Alert>, limits: Array<Limit>, };

export type Weight = "note" | "warning" | "problem";

export type WhereIs = { on: On, 
/**
 * An address, a network or a range.
 */
address: string, };

export type WhereQuestion = { on: On, 
/**
 * Addresses, networks, ranges or object names.
 */
source: Array<string>, destination: Array<string>, };

export type Whereabouts = { address: string, 
/**
 * It is more than one address, so something can concern a part of it.
 */
several: boolean, 
/**
 * Where each firewall sends it, or parts of it. Default routes are only
 * named where nothing else leads to it.
 */
places: Array<AddressPlace>, morePlaces: number, 
/**
 * Objects that contain all of it, the narrowest first.
 */
objects: Array<Holder>, 
/**
 * Wider ones that are not listed.
 */
moreObjects: number, 
/**
 * Objects with a part of it.
 */
parts: Array<Holder>, moreParts: number, 
/**
 * Rules that name it, or something that contains it, as source.
 */
asSource: Array<RuleLink>, asDestination: Array<RuleLink>, 
/**
 * Rules that name only a part of it.
 */
inPart: Array<RuleLink>, 
/**
 * Rules that match it only because they match every address.
 */
byAny: number, };

/** Traffic somebody wants to be allowed or blocked. */
export type Wish = { on: On, question: TrafficQuestion, action: Action, name: string, description?: string, tags: Array<string>, profileGroup?: string, logForwarding?: string, };

export type WishState = "already" | "partly" | "missing";

export type ZoneMatrix = { zones: Array<string>, external: Array<string>, 
/**
 * Row by row: every source zone against every destination zone.
 */
pairs: Array<ZonePair>, };

export type ZonePair = { from: string, to: string, openness: Openness, 
/**
 * Rules that allow something between them, by position.
 */
rules: Array<number>, 
/**
 * Something is allowed without inspection.
 */
uninspected: boolean, complete: boolean, };

export type ZoneScope = "universal" | "intrazone" | "interzone";

export type ZoneSide = { zone: string, 
/**
 * Whether it leads outside. Left out, the configuration tells.
 */
outside?: boolean, };

export type ZoneSides = { source: string, zones: Array<ZoneSide>, };

/** Zones that addresses belong to. Empty when that is not known. */
export type ZonesBehind = { from: Array<string>, to: Array<string>, };
