# 02 — Implementation Status

This is the per-module / per-tool implementation audit produced from the full-codebase discovery.
Each item is classified:

- **FULL** — real logic, real I/O (API/SSH/DB), no significant gaps.
- **PARTIAL** — real scaffolding but missing pieces (stubs, shallow logic, or wiring gaps).
- **STUB** — returns mock/placeholder data, unimplemented bodies, or `Err("not yet implemented")`.
- **DEAD** — substantial code exists but is never invoked from the active code path.

> Ground truth for "which commands exist" is the `invoke_handler!` macro in
> `src-tauri/src/lib.rs` (lines ~92–608). If a frontend calls something not registered there, it
> fails at runtime with `command <name> not found`.

---

## Table of Contents

1. [Backend Core (SSH, DB, Security, Reporting)](#1-backend-core)
2. [PA-DIAG (Diagnostics) + Scenario Catalog](#2-pa-diag)
3. [Tech Analyzer](#3-tech-analyzer)
4. [PA-GEN (Connection Manager)](#4-pa-gen)
5. [Zone Mapr](#5-zone-mapr)
6. [Eklipse / Omnis / Omnnis (Monitoring)](#6-monitoring)
7. [CNTRL — Enterprise Operations Suite (22 tools)](#7-cntrl)
8. [Ghost Suite (21 tools)](#8-ghost-suite)
9. [Ghostxfer / Utilities](#9-ghostxfer-utilities)
10. [Frontend Status Summary](#10-frontend-status-summary)
11. [Consolidated Issue List](#11-consolidated-issue-list)

---

## 1. Backend Core

| Module | Path | Status | Notes |
|--------|------|--------|-------|
| SSH core | `ssh/` | **FULL** | `RusshConnection` (russh), `SecureString` w/ Zeroize. Used by pa_diag + eklipse. |
| Ghost SSH | `ghost/ssh/` | **FULL** | Separate russh stack w/ compat ladder for legacy devices, known-hosts, key mgmt, PTY. |
| Ghost serial | `ghost/serial/` | **FULL** | Real `tokio-serial` console. |
| Ghost crypto vault | `ghost/crypto/vault.rs` | **FULL** | AES-256-GCM + Argon2. Used by Ghost SSH + PA-GEN. |
| Ghost DB | `ghost/db/` | **FULL** | SQLite migrations: connections, groups, keys, snippets, history. |
| Security — rate limit | `security/rate_limit.rs` | **FULL** | governor, 4 tiers (Auth 5/min, SensitiveWrite 30/min, Standard 100/min, HighFreq 300/min). |
| Security — lockout | `security/lockout.rs` | **FULL** | Failure tracking + auto-recovery state machine. |
| Database manager | `database/manager.rs`, `base.rs`, `core.rs`, `config.rs`, `omni.rs`, `mod.rs` | **FULL** | Real migrations for users/sessions/connections/settings/infoblox/config snapshots. |
| Database (peripheral) | `database/{pa_cntrl,cisco_cntrl,mist_cntrl,catalyst_cntrl,analysis,automation,monitoring,infrastructure}.rs` | **STUB** | Every `run_migrations` is a no-op that only logs. |
| Reporting | `reporting/` | **FULL** | PDF (genpdf), DOCX (docx-rs), Excel (rust_xlsxwriter), JSON, HTML. DoS size limits. |
| Legacy report commands | `commands/report.rs` | **PARTIAL/STUB** | `generate_pdf`/`generate_excel` have `// TODO: Implement actual…` — superseded by `reporting/`. Still registered in `lib.rs`. |
| Auth hashing | `commands/auth.rs` | **FULL** | Argon2id, rate-limited + lockout-aware. |
| Parsers | `parsers/` | **FULL** | counter / keyvalue / table parsers used by eklipse + pa_diag. |
| Shared state | `shared/state.rs` | **FULL** | Multi-platform connection cache (Panorama/Mist/ISE/Catalyst). |

---

## 2. PA-DIAG

`pa_diag/` (~13,000 LOC) — **FULL**.

| File | Status | Notes |
|------|--------|-------|
| `ssh.rs` (1,227) | FULL | Production russh client; lazy regexes for ANSI/prompt/pager; HA-aware prompts; auto-reconnect. |
| `analysis_engine_v2.rs` (4,291) | FULL | Stats: enhanced statistics, linear/exp regression, SMA, CUSUM/EWMA, z-score/IQR/spike/threshold anomaly, Pearson/Spearman correlation, health scoring. |
| `analysis_integration_v2.rs` (3,368) | FULL | v2 analysis pipeline integration. |
| `diagnostics.rs` (1,618) | FULL | ~13 categories of safe `show` commands. |
| `commands.rs` / `commands_v2.rs` | FULL | 13 IPC commands registered. |
| `logger.rs` | FULL | Structured diagnostic logging. |

**Scenario catalog** (`core/scenario/engine.rs`, 5,547 LOC): **115+ scenarios across 24 groups** —
FULL (genuinely populated). However `commands/scenario.rs::run_scenario` only **records** an
execution record; it does not drive the scenario steps end-to-end (the diagnostic steps themselves
run via the PA-DIAG SSH loop, not via this command).

---

## 3. Tech Analyzer

`pa/techanalyzer/` (9 files, ~11,000 LOC) + `pa/techanalyzer_commands.rs` — **FULL**.

Real tech-support `.tgz` analysis: `extractor.rs` (tar/gzip), `parser.rs` + `cli_parser.rs`
(5,891 LOC of PAN-OS config/CLI parsing), `analyzer.rs` (findings for security policy, certs,
resources, HA, VPN, content, interfaces, zones), `comparator.rs` (session diff), `reporter.rs`,
`session.rs` (async orchestration with mpsc events). 7 commands registered.

---

## 4. PA-GEN

`commands/pagen/` (4 files, 2,479 LOC) — **FULL**. Real PAN-OS keygen, validation, regeneration,
disk persistence (`pagen_connections.json`) with **encrypted API keys** (AES-256-GCM),
optional PIN/auth-hash protection mode, health-check-all, groups, tags, import/export, search.
28 commands registered.

---

## 5. Zone Mapr

`zone_mapr/` (5 files, 1,614 LOC) — **FULL**. Real IP→zone lookup with `ipnetwork`, longest-prefix
index, embedded Infoblox data, single/bulk lookup, search/browse, subnet calc, endpoint lookup with
DNS, Panorama connection check. 14 commands registered.

---

## 6. Monitoring (Eklipse / Omnis / Omnnis)

The `eklipse/` documentation describes a 6-phase plan. **All six phases have corresponding code.**
The intelligence modules are **genuinely implemented** with real statistics.

### 6.1 Phase status

| Phase | Doc | Status | Modules |
|-------|-----|--------|---------|
| 1 Foundation | `Phase1.md` | **DONE** | `types`, `telemetry`, `api_collector`, `ssh_channel`, `commands` |
| 2 Telemetry/Parsing | `Phase2.md` | **DONE** | `output_parser`, `time_series`, `log_loop`, `telemetry` stores |
| 3 Overwatch Dashboard | `Phase3.md` | **DONE** | `engine`, `channel_mux`, `websocket`, `baseline`, `signatures` |
| 4 Firesight Scenarios | `Phase4.md` | **PARTIAL** (loop wired; SSH exec stub) | `firesight_loop`, `firesight_*`, `scenarios`, `predictor` |
| 5 Prediction | `Phase5.md` | **DONE** | `predictor`, `baseline`, `anomaly`, `correlator` |
| 6 Multi-firewall/Polish | `Phase6.md` | **PARTIAL** | `EngineManager`, `SshSessionManager` exist; omnis/omnnis duplication |

### 6.2 Intelligence modules (all REAL algorithms, with tests)

| Module | Algorithm | Status |
|--------|-----------|--------|
| `baseline.rs` | Welford's online mean/variance, 168-bin baselines, streaming percentiles | FULL |
| `anomaly.rs` | Linear regression (least squares), z-score, IQR, rate-of-change, time-to-threshold | FULL |
| `predictor.rs` | 8 weighted compound scenarios (PBP, DP CPU, HA, MEM, SESS, GP, THREAT, ROUTE) | FULL |
| `correlator.rs` | 8 cross-metric patterns, weighted confidence | FULL |
| `signatures.rs` | 10 failure signatures (refs PAN-221428), 11 condition types, auto-response | FULL |

### 6.3 Data channels (REAL)

- `ssh_channel.rs` (746 LOC) — real russh polling w/ priority queue + fast/medium/slow scheduler.
- `api_collector.rs` — real reqwest against `/api/?type=op&cmd=...&key=...`.
- `channel_mux.rs` (415 LOC) — quality-assessed merge of API + SSH streams.
- `time_series.rs` — ring buffers + rollups (raw 4h → 1d 365d).
- `websocket.rs` — `BroadcastHub` with per-device `broadcast` channels.

### 6.4 Known gaps

- `firesight_loop.rs::poll_{fast,medium,slow}_tier` — loop orchestration is real but actual SSH
  execution inside these functions is stubbed ("In a real implementation, this would execute SSH
  commands"). The capability exists in `ssh_channel.rs` but isn't wired here.
- `omnnis/api_poller.rs::poll_loop` — `// TODO: Execute actual API call`; emits `MetricSnapshot`
  with value `0.0`. The poll configs (10+ real PAN-OS XML commands) are defined but not executed.
- `omnis/` vs `omnnis/` — near-identical parallel implementations (17 vs 20 files). Duplication.
- Frontend `eklipse/+page.svelte` falls back to `simulateMetrics()` (`Math.random()`) when the
  backend command fails — can mask real issues during testing.

---

## 7. CNTRL

This is the platform with the most activity and the most gaps. Three cross-cutting findings apply
to almost every tool below:

> **Finding A — Real API client.** `pa/paloalto.rs` (~8,900 LOC) and `pa/strata.rs` (~300 LOC) are
> genuine HTTP clients. The底层 PAN-OS / Strata integration works.

> **Finding B — Routing disconnect.** ~19 of 21 CNTRL frontends call
> `apiClient.get('/api/pa/...')`. `apiClient.get()` forwards the string verbatim to
> `invoke('/api/pa/...')`. These commands do not exist and there is no HTTP server. **Result: every
> such page throws `command not found` at runtime.**

> **Finding C — Orphaned engines.** `cntrl.rs` imports only `PaloAltoClient`. None of the 14
> specialized `pa/*.rs` analyzers (~19,000 LOC) are invoked. Each `cntrl_analyze_*` command instead
> runs a 30–100-line inline approximation.

### 7.1 Per-tool scorecard

| # | Tool | Backend | Frontend | Notes |
|---|------|---------|----------|-------|
| 1 | Panorama Dashboard | PARTIAL | PARTIAL (broken) | 3 commands call real client; `panopticus.rs` (496) NOT wired. UI loads via `/api/pa/*`. |
| 2 | Panorama Inventory | FULL | PARTIAL (broken) | Commands delegate to real client methods. Routing mismatch only. |
| 3 | Health Monitor | FULL | PARTIAL (broken) | Real system resources + system log queries. Routing mismatch only. |
| 4 | Policy Browser | FULL | PARTIAL (broken) | 5 rule-type commands + full object catalog, all real. Routing mismatch. |
| 5 | Policy Forge | **FULL (write)** | PARTIAL (broken) | Real create/update/delete/move/clone w/ valid PAN-OS XML. Transformation-set/simulate/diff features have no backend. |
| 6 | Policy Hygiene | PARTIAL | PARTIAL | Inline checks: any/any, disabled, missing description only. `hygiene.rs` (1,767) NEVER called. |
| 7 | Policy Density | PARTIAL | PARTIAL (broken) | Real rules fetch; shallow complexity score. |
| 8 | Policy Enumeration | PARTIAL (stub-like) | PARTIAL (broken) | Returns `"match_type":"potential"` / `"action":"unknown"`. `nat_enumeration.rs` (1,493) NEVER called. |
| 9 | Blast Radius | PARTIAL | PARTIAL (mismatched) | 1-hop traversal only. `blast_radius.rs` (2,400, w/ MITRE mapping) NEVER called. Frontend is actually an ISE baseline dashboard. |
| 10 | Hitmap 360 | PARTIAL | PARTIAL (broken) | Real hit counts + cold rules. `hitmap.rs` (1,877, w/ forecasting) NEVER called. |
| 11 | Overlap Analysis | PARTIAL (trivial) | PARTIAL (broken) | Only flags exact source/dest array equality. `shadowing.rs` (1,096, real CIDR arithmetic) NEVER called. |
| 12 | Route Sentry | PARTIAL | PARTIAL (broken) | Real BGP/OSPF/route fetch; drift = `abs(count_a - count_b)`. `route_sentry.rs` (2,028) NEVER called. |
| 13 | Session Oracle | PARTIAL (raw XML) | PARTIAL (broken) | Returns raw XML string. `session_oracle.rs` (2,674) NEVER called. |
| 14 | Panorama Timewarp | **STUB** | PARTIAL (broken) | All 4 commands return empty `{}`. `timewarp.rs` (2,636, SHA256 + diffs) NEVER called. |
| 15 | PAN-OS Lifecycle | PARTIAL | PARTIAL (broken) | Real sw-version; recommendations are hardcoded version-prefix matches. |
| 16 | Dominion | PARTIAL | PARTIAL (broken) | Real hierarchy + rule counts; no compliance/posture. `dominion.rs` (2,186) NEVER called. |
| 17 | Request Engine | **STUB (unregistered)** | PARTIAL (broken) | `request_engine.rs` (1,573) defines 9 commands but NONE registered in `lib.rs`. |
| 18 | Phantom | **STUB** | PARTIAL (broken) | `simulation.rs` every method returns `Err("not yet implemented")`. No `cntrl_*` commands. |
| 19 | Specter | **STUB (none)** | PARTIAL (broken) | No commands, no `pa/specter.rs`. |
| 20 | Logr | PARTIAL | PARTIAL (broken) | Real log queries; "statistics" samples 1000 logs. Frontend expects rules/flows/live streams. |
| 21 | Syslog | PARTIAL | PARTIAL (broken) | Real config retrieval; streaming viewer has no backend. |
| 22 | Ghost Vault (CNTRL) | **ABSENT** | ABSENT | Not implemented as a CNTRL tool. (A separate `/ghostsuite/ghostvault` exists — see §8.) |

### 7.2 Orphaned engines — NOW WIRED (Phase 2 complete)

These modules were real, tested, and would work — they previously had no caller in `cntrl.rs`.
**As of Phase 2, they are all wired in** (see [05-implementation-plan.md](./05-implementation-plan.md)
Phase 2). The only remaining gaps are `simulation.rs` (Phantom — Phase 3) and the full typed
`RoutingSnapshot` path of `route_sentry.rs` (drift is now route-by-route; full engine pending).

| Engine | LOC | Was (in `cntrl.rs`) | Now |
|--------|----:|---------------------|-----|
| `blast_radius.rs` | 2,400 | 1-hop traversal stub | ✅ Real multi-hop graph + MITRE |
| `dominion.rs` | 2,186 | hierarchy + counts only | ✅ Real compliance posture + refactor plans |
| `hitmap.rs` | 1,877 | hit counts only | ✅ Full stats + forecasting + anomalies |
| `route_sentry.rs` | 2,028 | count-diff drift | ◐ Real route-by-route drift; full typed engine pending |
| `session_oracle.rs` | 2,674 | raw XML passthrough | ✅ Parsed sessions + analytics + flow matrix |
| `timewarp.rs` | 2,636 | 4 empty `{}` stubs | ✅ Real SHA-256 snapshots + diff + rollback |
| `hygiene.rs` | 1,767 | 3 inline checks | ✅ Enriched with real shadowing analysis |
| `nat_enumeration.rs` | 1,493 | `"action":"unknown"` | ✅ Real packet evaluation + NAT translation |
| `shadowing.rs` | 1,096 | exact-array equality | ✅ Real CIDR contains/overlaps |
| `panopticus.rs` | 496 | inline score calc | ✅ Real 100-point weighted health score |
| `simulation.rs` | 254 | (all `Err`) | ☐ Phase 3 (Phantom) |

---

## 8. Ghost Suite

Of 21 tools: **11 have backends** (8 FULL, 3 PARTIAL/STUB) and **10 are frontend-only** calling
unregistered commands.

### 8.1 With backends

| Tool | Backend | Frontend | Notes |
|------|---------|----------|-------|
| GhostSSH | FULL | FULL | russh + compat ladder, known-hosts, key mgmt, PTY, OMNIS focus. 12 cmds. |
| GhostDNS | FULL | FULL | hickory-resolver; A/AAAA/MX/TXT/NS/SOA/PTR; multi-resolver compare; propagation. |
| GhostProbe | PARTIAL | FULL | Ping real via surge-ping (Windows: TCP fallback); port test real; traceroute simulated; MTU partial. `grab_banner` returns None. |
| GhostCalc | FULL | FULL | CIDR/VLSM/supernet/MAC (OUI lookup)/bandwidth/TCP BDP — all real math. |
| GhostMap | FULL | FULL | TCP connect scanning; in-memory history; 6 profiles (port-set selectors). |
| GhostPerf | PARTIAL | FULL | Throughput test real (TCP write loop); server start/stop = bool flip; agents/baselines in-memory. |
| GhostSNMP | **STUB** | FULL | Returns "requires agent configuration". `snmp` crate unused. Only `get_mib_tree` useful (hardcoded). |
| Surveyor | FULL | FULL | Real TCP connect scanning; concurrency/timeouts; 25-port quick scan. |
| Layers | PARTIAL | FULL | L3–L6 TCP-connect to **hardcoded** targets (8.8.8.8 etc.); L7 real DNS. Not parameterized by user target. |
| Explorer | FULL | FULL | Real FS ops; cross-platform disk space; hidden-file detection. `to_trash` ignored. |
| Ghostxfer | FULL | FULL | 14 files, ~6,600 LOC. Real SFTP (ssh2)/FTP; compare; sync; mirror; P2P; watch; history. |

### 8.2 Backend-implemented (Phase 4 complete) — formerly frontend-only

These 10 tools were previously frontend-only calling unregistered namespaces.
**As of Phase 4, they all have real SQLite-backed backends** implemented in
`src-tauri/src/ghostsuite/`. See [05-implementation-plan.md](./05-implementation-plan.md)
Phase 4 for details.

| Tool | FE LOC | Backend module | Status |
|------|-------:|----------------|--------|
| GhostVault | 323 | `vault_manager.rs` | ✅ SQLite + AES-256-GCM/Argon2 secrets manager (10 cmds) |
| GhostTopo | 375 | `ghosttopo.rs` | ✅ Graph store + D3 model + BFS path finding (15 cmds) |
| GhostFlow | 1,600 | `ghostflow.rs` | ✅ Flow store + SQL aggregation + anomalies (13 cmds) |
| GhostPCAP | 483 | `ghostpcap.rs` | ✅ File open + header scan + sessions (12 cmds; full decode pending pcap crate) |
| GhostLog | 706 | `ghostlog.rs` | ✅ Log store + search + patterns + alert rules (16 cmds) |
| GhostAuto | 1,716 | `ghostauto.rs` | ✅ Inventory + playbooks + jobs + backups + audit (16 cmds) |
| GhostIPAM | 1,004 | `ghostipam.rs` | ✅ Subnets/VLANs/IPs/devices/racks/locations + allocation (15 cmds) |
| GhostCert | 1,677 | `ghostcert.rs` | ✅ Endpoint inventory + TLS scan + expiry alerts (13 cmds) |
| GhostWake | 375 | `ghostwake.rs` | ✅ Real UDP magic-packet sender + device/group DB (13 cmds) |
| GhostAPI | 2,065 | `ghostapi.rs` | ✅ Real reqwest runner + history + env vars + codegen (7 cmds) |

---

## 9. Ghostxfer / Utilities

| Tool | Status | Notes |
|------|--------|-------|
| Ghostxfer | FULL | See §8.1. |
| RSAT Vision | FULL | PowerShell-driven Windows RSAT feature mgmt. 5 cmds. |
| USB Repair | FULL | Device enum, chkdsk, file scan. 7 cmds. |
| EV-TRACKR | FULL | Ticket tracking + PDF/DOCX export. 23 cmds. ~2,372 LOC. |

---

## 10. Frontend Status Summary

- **60+ routes**, **57 shared components** (atoms/molecules/organisms/templates/modals/ghostxfer),
  plus ~23 eklipse + ~14 omnis + ~14 omnnis route components.
- **Working end-to-end** (frontend ↔ registered backend): Eklipse (with simulate fallback), Omnis,
  Omnnis, PA-DIAG, Tech Analyzer, PA-GEN, Zone Mapr, GhostSSH, GhostDNS, GhostCalc, GhostMap,
  GhostPerf (partial), Surveyor, Layers, Explorer, Ghostxfer, RSAT, USB Repair, EV-TRACKR, Settings.
- **Broken at runtime (routing disconnect):** 19 of 21 CNTRL tools.
- **Frontend-only (no backend):** 10 of 21 Ghost Suite tools.

---

## 11. Consolidated Issue List

Ranked by leverage (impact ÷ effort).

### Tier 1 — Blocking (fix first)

1. **CNTRL routing disconnect.** ~19 CNTRL pages call `/api/pa/*` paths that resolve to
   unregistered Tauri commands. Fix: introduce a thin routing adapter (see
   [05](./05-implementation-plan.md) Phase 1) OR rewrite call sites to `cntrl_*` commands.
2. **Request Engine commands unregistered.** 9 `#[tauri::command]` fns exist in
   `request_engine.rs` but are not in `invoke_handler!`.
3. **`commands/report.rs` stub still registered.** Legacy `generate_pdf`/`generate_excel` are
   TODO-stubs superseded by `reporting/`. Remove or redirect.

### Tier 2 — High-value (wire the orphaned engines)

4. **Wire `pa/*.rs` analyzers into `cntrl.rs`.** Replacing the inline approximations with the real
   engines unlocks ~19,000 LOC of authored analysis (blast radius, hitmap forecasting, route drift,
   session parsing, timewarp diffing, hygiene lint, NAT enumeration, shadow/overlap CIDR math,
   dominion compliance, panopticus scoring).
5. **Implement Phantom (`simulation.rs`)** — currently every method returns `Err`.
6. **Implement Specter** — no module exists; needs object-search + impact analysis.
7. **Implement Ghost Vault (CNTRL)** — not present as a CNTRL tool.

### Tier 3 — Monitoring completion

8. **Wire `firesight_loop.rs` poll tiers** to actually invoke `ssh_channel.rs` execution.
9. **Complete `omnnis/api_poller.rs`** to execute the already-defined PAN-OS XML commands.
10. **Consolidate omnis/omnnis** duplication (17 vs 20 near-identical files).
11. **Gate `simulateMetrics()`** behind an explicit demo flag.

### Tier 4 — Ghost Suite backend fill-in

12. Implement the 10 frontend-only tools (GhostVault/Topo/Flow/PCAP/Log/Auto/IPAM/Cert/Wake/API).
13. Replace GhostSNMP stub with a real SNMP implementation (the `snmp` crate is already a dep).
14. Make GhostPerf server real (currently a bool flip).
15. Parameterize Layers tests by user target.

### Tier 5 — Quality / hardening

16. Database peripheral stubs (`pa_cntrl`, `cisco_cntrl`, `mist_cntrl`, `catalyst_cntrl`,
    `analysis`, `automation`, `monitoring`, `infrastructure`) — implement migrations or remove.
17. Consolidate the two SSH stacks (`ssh/` vs `ghost/ssh/`).
18. `health.rs::check_database` always reports healthy — implement real check.
19. Remove frontend demo fallbacks that can mask failures.
