# 04 — Backend Modules Reference

A per-module reference for the Rust backend (`src-tauri/src/`). For status verdicts and evidence,
see [02-implementation-status.md](./02-implementation-status.md); this doc is the "what does module
X do and where does it live" index.

> Entry point: `src-tauri/src/main.rs` → `lib::run()`. `lib.rs` wires the `tokio` runtime, plugins,
> managed state, and the `invoke_handler!` macro that is the **ground truth** for exposed commands.

---

## Module Map

```
src-tauri/src/
├── main.rs                 # binary entry → lib::run()
├── lib.rs                  # app wiring, state, invoke_handler!
├── system_lock.rs          # OS session-lock auto-lock (Windows)
├── error/                  # error types
├── commands/               # IPC command handlers
│   ├── mod.rs, session, diagnostic, scenario, report (legacy), health, auth
│   ├── cntrl.rs            # CNTRL command surface (~95 handlers)
│   ├── panorama.rs         # Panorama XML API client (cached)
│   └── pagen/              # PA-GEN connection manager + vault
├── pa/                     # Palo Alto integration + analyzers
│   ├── paloalto.rs         # PAN-OS XML API client (~8.9k LOC)
│   ├── strata.rs           # Strata Cloud Manager OAuth2 client
│   ├── panopticus.rs       # Health scoring analyzer
│   ├── hygiene.rs          # Policy hygiene engine (LINT/unused/overlap/lifecycle)
│   ├── shadowing.rs        # Address/Service set arithmetic, rule match space
│   ├── blast_radius.rs     # Reachability graph, attack paths, MITRE mapping
│   ├── hitmap.rs           # Rule hit-count analytics + forecasting
│   ├── dominion.rs         # Device-group hierarchy + compliance posture
│   ├── route_sentry.rs     # Routing/BGP/OSPF analyzer + drift
│   ├── session_oracle.rs   # Session-table analyzer + behavioral analysis
│   ├── nat_enumeration.rs  # NAT/security path enumeration engine
│   ├── timewarp.rs         # Config snapshot/diff/rollback engine
│   ├── request_engine.rs   # Excel workbook analyzer (change requests)
│   ├── request_engine_zone_mapper.rs  # IP→zone taxonomy
│   ├── simulation.rs       # Phantom policy simulator (STUB)
│   ├── techanalyzer/       # Tech support bundle analysis (9 files)
│   └── techanalyzer_commands.rs
├── pa_diag/                # PA-DIAG diagnostic engine + v2 analysis
├── core/                   # findings, scenario catalog, scoring, session
├── analysis/               # command analyzer, correlator, insights, syntax
├── eklipse/                # Telemetry & monitoring (6 phases) + omnis/ + omnnis/
├── reporting/              # PDF/DOCX/Excel/JSON/HTML generators
├── ssh/                    # Core SSH (RusshConnection) — shared
├── ghost/                  # Ghost SSH terminal manager (separate russh stack)
│   ├── ssh/ serial/ crypto/ db/ logging/ commands/
├── ghostsuite/             # Ghost DNS/Probe/SNMP/Calc/Map/Perf/Surveyor/Explorer/Layers
├── zone_mapr/              # IP→zone lookup engine
├── utilities/              # rsat, usb_repair, ev_trackr/, ghostxfer/
├── security/               # rate_limit (governor), lockout
├── database/               # SQLx SQLite layer (11 logical DBs)
├── shared/                 # cross-platform connection state, models, credentials
├── parsers/                # counter / keyvalue / table output parsers
├── config/ events/ reports/ # (mostly empty / reserved)
└── cisco/iseguard/         # Cisco ISE guard (reserved)
```

---

## 1. `pa/` — Palo Alto Integration

### `paloalto.rs` — PAN-OS XML API client (~8,900 LOC)  · FULL
The foundational API client. 90+ async methods. Auth via `type=keygen`; requests carry `X-PAN-KEY`.
- System: `get_system_info`, `get_system_resources`, `get_content_versions`, reboot, HA ops.
- Config: `show`/`get`/`set`/`edit`/`delete`/`move`/`clone`/`rename` via XPath.
- Operational: `execute_op_command` (`<show>…`).
- Inventory: managed devices, device groups, templates, zones, interfaces.
- Policy: security/NAT/QoS/decryption/auth rules; address/service objects & groups; applications;
  security profile groups (AV/VP/URL).
- Routing: routing table, BGP summary, OSPF neighbors.
- Sessions: `query_sessions`, `get_session_detail`.
- Logs: traffic/threat/system queries with time ranges and filters.
- Lifecycle: software download/install, content install, job status, commit, push to device groups.
- Certificates, syslog servers, log forwarding profiles.

> Note: TLS uses `danger_accept_invalid_certs(true)` to support self-managed certs (TOFU/pinned
> modes are intended but pinning is not yet implemented — see plan).

### `strata.rs` — Strata Cloud Manager client (~300 LOC)  · FULL
OAuth2 `client_credentials` flow against `api.strata.paloaltonetworks.com/oauth2/access_token`,
then Bearer calls to `/ngfw/device`, `/orgs`, `/logs/query`.

### Analyzers (see [02 §7.2](./02-implementation-status.md#72-orphaned-engines-the-19000-loc-of-dead-code) for wiring status)

| File | LOC | Purpose |
|------|----:|---------|
| `panopticus.rs` | 496 | 100-point weighted health scoring (CPU/mem/disk/session/HA/jobs/content). |
| `hygiene.rs` | 1,767 | Cached object resolver, regex lifecycle/test/temp patterns, ~15 check categories. |
| `shadowing.rs` | 1,096 | `AddressSet`/`ServiceSet`/`RuleMatchSpace` with real IPv4/IPv6/FQDN CIDR arithmetic. |
| `blast_radius.rs` | 2,400 | Zone graph, BFS reachability, attack paths, chokepoints, MITRE ATT&CK mapping, 11-phase analyze. |
| `hitmap.rs` | 1,877 | Hit-count stats, anomaly/spike/drop detection, trend forecasting, cross-rule correlation. |
| `dominion.rs` | 2,186 | Device-group hierarchy, transitive deps, shadow/orphan rules, security posture, refactor plans. |
| `route_sentry.rs` | 2,028 | BGP/OSPF state machines, ECMP, route flaps, topology clustering, drift, golden config. |
| `session_oracle.rs` | 2,674 | Session XML parser, historical profiles, threat-intel, behavioral anomaly engine. |
| `nat_enumeration.rs` | 1,493 | NAT/security path enumeration w/ port-range parsing, recursive object resolution. |
| `timewarp.rs` | 2,636 | Config snapshots (SHA-256 + gzip), integrity verify, diff, rollback plans, drift reports. |
| `request_engine.rs` | 1,573 | Excel (calamine) change-request analyzer + 9 Tauri commands (currently unregistered). |
| `request_engine_zone_mapper.rs` | 605 | ~120 enterprise zones, real CIDR lookup. |
| `simulation.rs` | 254 | Phantom — **all methods `Err("not yet implemented")`**. |

### `techanalyzer/` (9 files, ~11,000 LOC)  · FULL
`extractor.rs` (tar/gzip) · `parser.rs` + `cli_parser.rs` (5,891 LOC PAN-OS config/CLI parsing) ·
`analyzer.rs` (findings: security, certs, resources, HA, VPN, content, interfaces, zones) ·
`comparator.rs` · `reporter.rs` · `session.rs` (async mpsc orchestration).

---

## 2. `pa_diag/` — Diagnostic Engine (~13,000 LOC)  · FULL

| File | Purpose |
|------|---------|
| `ssh.rs` (1,227) | russh client; lazy regex ANSI/prompt/pager; HA-aware; auto-reconnect; secrecy creds. |
| `diagnostics.rs` (1,618) | ~13 categories of safe `show` commands. |
| `analysis_engine_v2.rs` (4,291) | Enhanced stats, linear/exp regression, SMA, CUSUM/EWMA, z-score/IQR/spike/threshold anomaly, Pearson/Spearman correlation, health scoring. |
| `analysis_integration_v2.rs` (3,368) | v2 analysis pipeline integration. |
| `commands.rs` / `commands_v2.rs` | 13 IPC commands (connect, baseline, loop, stop, export, v2 analysis…). |
| `logger.rs` | Structured diagnostic logging. |

---

## 3. `core/`  · FULL

| File | Purpose |
|------|---------|
| `scenario/engine.rs` (5,547) | **115+ scenarios across 24 groups** — symptoms, root causes, steps, commands. |
| `scenario/types.rs` | Scenario/command/parameter type system. |
| `findings/{detector,types}.rs` | `FindingDetector` trait, `PatternDetector` (regex), finding model. |
| `scoring/calculator.rs` | Weighted health-score with tier/category weights. |
| `session/{manager,state,models,commands}.rs` | `SessionManager`, state machine, `Severity`, `BucketType` (8 tiers/46 buckets), `CommandRegistry` (8,405 LOC). |

---

## 4. `analysis/`  · FULL

| File | Purpose |
|------|---------|
| `analyzer.rs` (1,212) | `CommandAnalyzer` with metric thresholds + pattern detection. |
| `correlator.rs` (984) | `CorrelationEngine` — rule-based + temporal correlation, graph. |
| `insights.rs` (1,223) | `InsightGenerator` with knowledge base. |
| `syntax.rs` | `SyntaxHighlighter` (themes, HTML escaping). |
| `mod.rs` | `AnalysisEngine` orchestrator. |

---

## 5. `eklipse/` — Monitoring (6 phases)

See [02 §6](./02-implementation-status.md#6-monitoring-eklipse--omnis--omnnis) for phase mapping
and gaps. Key files:

| File | LOC | Purpose | Status |
|------|----:|---------|--------|
| `telemetry.rs` | 707 | `MetricStore`/`LogStore`/`AlertStore`/`MonitorSession`, broadcast subs | FULL |
| `time_series.rs` | 666 | Ring buffers + rollups (raw 4h→1d 365d), `BaselineProfile` | FULL |
| `ssh_channel.rs` | 746 | Real russh polling; priority queue; fast/med/slow scheduler | FULL |
| `api_collector.rs` | — | Real reqwest `/api/?type=op&cmd=…` | FULL |
| `output_parser.rs` | 688 | Regex parsing of `show` command output → MetricPoints | FULL |
| `channel_mux.rs` | 415 | Quality-assessed merge of API + SSH | FULL |
| `engine.rs` | 724 | `OverwatchEngine` orchestrator + `EngineManager` | FULL |
| `predictor.rs` | 824 | 8 weighted scenarios, time-to-impact | FULL |
| `baseline.rs` | 627 | **Welford's** mean/variance, 168 bins, z-score, percentiles | FULL |
| `anomaly.rs` | 946 | **Linear regression** + z-score + IQR + rate-of-change | FULL |
| `correlator.rs` | 947 | 8 cross-metric patterns | FULL |
| `signatures.rs` | 932 | 10 failure signatures (PAN-221428…), 11 condition types | FULL |
| `log_loop.rs` | 736 | 7 log-source rings, filters, 10 builtin patterns | FULL |
| `scenarios.rs` | 706 | 11 builtin dashboard scenarios, layouts, polling profiles | FULL |
| `websocket.rs` | 704 | `BroadcastHub`, per-device channels, `WsMessage` (9 variants) | FULL |
| `firesight_loop.rs` | 1,095 | Loop orchestration; **SSH exec stubbed** | PARTIAL |
| `firesight_commands.rs` | — | 27 IPC commands | FULL |
| `session_logger*.rs` | — | Structured .log + HTML reports | FULL |
| `syntax_highlighter.rs` | — | 17 token types, CSS + ANSI | FULL |
| `omnnis/` | 20 files | Parallel predictive impl; `api_poller.rs` **STUB** | PARTIAL |
| `omnis/` | 17 files | Near-identical twin of omnnis | PARTIAL |

---

## 6. `reporting/`  · FULL

| File | Format |
|------|--------|
| `pdf.rs` | PDF (genpdf primitives, page sizes, margins, fonts) |
| `docx.rs` | DOCX (`DocxBuilder`, styled runs, tables) |
| `excel.rs` | Excel/CSV (rust_xlsxwriter) |
| `json.rs` | JSON + ServiceNow + Jira exporters |
| `html.rs` (~1,300) | Interactive HTML w/ syntax highlighting |
| `eklipse_export.rs`, `omnis_export.rs`, `omnnis_export.rs` | Per-platform HTML/log exporters |

DoS limits enforced (`MAX_EXPORT_FINDINGS = 10_000`, etc.).

> The legacy `commands/report.rs` (`generate_pdf`/`generate_excel`) is a TODO-stub still registered
> in `lib.rs`. Prefer `reporting/`. Removal is on the plan.

---

## 7. `ssh/` and `ghost/`

### `ssh/` (core, shared)  · FULL
- `connection.rs` — `RusshConnection` implementing `SshConnection` trait; russh connect, password/key
  auth, channel-based execution.
- `credentials.rs` — `SecureString` w/ `Zeroize` / `ZeroizeOnDrop`.
- `executor.rs`, `mod.rs`.

### `ghost/` (terminal manager, separate stack)  · FULL
- `ssh/` — russh + **compat ladder** (`compat_ladder.rs`, `compat_profiles.rs`, `algorithms.rs`)
  walking modern→legacy crypto for old PAN-OS/Cisco; known-hosts (`known_hosts.rs`); key mgmt
  (`key_manager.rs`); PTY sessions.
- `serial/` — real `tokio-serial` console.
- `crypto/vault.rs` — AES-256-GCM + Argon2.
- `db/` — SQLite migrations (connections, groups, keys, snippets, history → `ghost.db`).
- `commands/` — IPC wrappers (`ssh_commands`, `serial_commands`, `connection_commands`,
  `settings_commands`, `panorama_sync`).

---

## 8. `ghostsuite/`  · MIXED

| File | Status | Purpose |
|------|--------|---------|
| `ghostdns.rs` (488) | FULL | hickory-resolver; A/AAAA/MX/TXT/NS/SOA/PTR; multi-resolver; propagation. |
| `ghostprobe.rs` (376) | PARTIAL | surge-ping (Windows: TCP fallback); traceroute simulated; MTU partial; `grab_banner`→None. |
| `ghostsnmp.rs` (190) | **STUB** | Returns "requires agent configuration"; only `get_mib_tree` useful. |
| `ghostcalc.rs` (379) | FULL | CIDR/VLSM/supernet/MAC-OUI/bandwidth/TCP-BDP. |
| `ghostmap.rs` (283) | FULL | TCP connect scanning; in-memory history; 6 profiles. |
| `ghostperf.rs` (440) | PARTIAL | Throughput real; server start/stop = bool flip; agents/baselines in-memory. |
| `surveyor.rs` (342) | FULL | TCP connect scanning; concurrency/timeouts. |
| `layers.rs` (417) | PARTIAL | L3–L6 to hardcoded targets; L7 real DNS. Not parameterized. |
| `explorer.rs` (356) | FULL | Real FS ops; cross-platform disk space. |
| `state.rs`, `types.rs`, `mod.rs` | FULL | Shared state/types. |

---

## 9. `zone_mapr/`  · FULL
- `infoblox.rs` (745) — longest-prefix-first sorted CIDR index.
- `infoblox_data.rs` — embedded network data.
- `commands.rs`, `types.rs`, `mod.rs`.
- 14 commands: single/bulk lookup, search/browse, subnet calc, endpoint lookup, Panorama check.

---

## 10. `utilities/`

| Path | Status | Purpose |
|------|--------|---------|
| `rsat.rs` (260) | FULL | Windows RSAT feature mgmt via PowerShell. 5 cmds. |
| `usb_repair.rs` (398) | FULL | USB enum, chkdsk, file scan. 7 cmds. |
| `ev_trackr/` (~2,372) | FULL | Ticket tracking + PDF (`pdf_service.rs` 927) + DOCX (`docx_service.rs` 597). 23 cmds. |
| `ghostxfer/` (~6,632) | FULL | 14 files: SFTP (ssh2)/FTP, compare, sync (`sync_engine.rs` 979), mirror (1,025), P2P server (705), watch, history. |

---

## 11. `security/`  · FULL
- `rate_limit.rs` — governor, 4 tiers (Auth 5/min, SensitiveWrite 30/min, Standard 100/min,
  HighFrequency 300/min).
- `lockout.rs` — failure tracking + auto-recovery.

---

## 12. `database/`  · MIXED
- `manager.rs` — coordinates 11 logical DBs. FULL.
- `base.rs` — `BaseDatabase`, SQLite pool, WAL/SHM health checks. FULL.
- `core.rs` — users/sessions/connections/app_settings; seeds admin. FULL.
- `config.rs` — config_snapshots, health_trends, http_redirects. FULL.
- `omni.rs` — infoblox_records. FULL.
- `mod.rs` — backward-compat `Database` wrapper. FULL.
- `pa_cntrl.rs`, `cisco_cntrl.rs`, `mist_cntrl.rs`, `catalyst_cntrl.rs`, `analysis.rs`,
  `automation.rs`, `monitoring.rs`, `infrastructure.rs` — **STUB** (no-op migrations).

---

## 13. Supporting modules

| Module | Status | Purpose |
|--------|--------|---------|
| `shared/state.rs` | FULL | `ConnectionState` — multi-platform cache (Panorama/Mist/ISE/Catalyst). |
| `shared/models.rs` | FULL | `ConnectionProfile`, `SystemResources`, `FirewallDevice`, `HealthCheckResult`. |
| `shared/credentials.rs` | FULL | Credential types. |
| `parsers/` | FULL | `counter` / `keyvalue` / `table` parsers + traits. |
| `commands/auth.rs` | FULL | Argon2id hashing (64 MiB / 3 / 4 lanes), rate-limited. |
| `commands/health.rs` | PARTIAL | App health; `check_database` always healthy. |
| `commands/scenario.rs` | PARTIAL | Lookup/search real; `run_scenario` records but doesn't execute steps. |
| `commands/panorama.rs` | FULL | Panorama XML API client; 5-min cache. |
| `commands/diagnostic.rs` | FULL | SSH command execution + auto_parse. |
| `commands/session.rs` | FULL | Session management. |
| `commands/pagen/` | FULL | PA-GEN (see §PA-GEN). |
| `system_lock.rs` | FULL | Windows session-lock auto-lock listener. |
| `error/` | FULL | Error types. |
| `config/`, `events/`, `reports/` | — | Reserved / empty. |
| `cisco/iseguard/` | — | Cisco ISE guard (reserved). |
