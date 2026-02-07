# 05 — Implementation Plan

This document sequences the work to deliver every remaining VERTEX service and goal. It is ordered
by **leverage** (impact ÷ effort) and by **dependency** — earlier phases unblock later ones.

Phases 1–3 are the highest priority: they convert the large amount of authored-but-disconnected
code into working product. Phases 4–7 round out the Ghost Suite, monitoring, platform integration,
and hardening.

Each task lists: **what**, **why**, **files**, **status**.

> **Status legend:** ☐ not started · ◐ in progress · ☑ done

---

## Phase 1 — Unbreak CNTRL (Routing Adapter)  *[HIGHEST PRIORITY]*

**Problem:** ~19 of 21 CNTRL frontends call `apiClient.get('/api/pa/...')`. `apiClient.get()`
forwards the string verbatim to Tauri `invoke()`, but no `/api/pa/...` command is registered and
there is no HTTP server. Every such page throws `command not found`.

**Approach:** Add a **routing adapter layer** in the frontend API client that maps the REST-style
path vocabulary the CNTRL pages already use onto the real `cntrl_*` Tauri commands. This is far
cheaper than rewriting 19 pages (~40,000 LOC of UI), and it centralizes the mapping so future
frontend code can keep using a familiar path shape.

### Tasks

1. ☑ **Design the path→command mapping table.** Enumerate every `/api/pa/*` and `/api/policy/*`
   path used across `src/routes/cntrl/**/+page.svelte` and map each to the existing `cntrl_*`
   command(s). Output: `docs/cntrl-routing-map.md`.
   - Files: `src/routes/cntrl/**/+page.svelte`, `src/lib/api/{client,cntrl,overlap-analysis-api}.ts`
2. ☑ **Implement an adapter in `src/lib/api/client.ts`.** When `get/post/put/delete` receive a
   string starting with `/api/`, route through a `resolvePath()` table → `invoke('<cntrl_cmd>', mappedArgs)`.
   Otherwise behave as today (pass-through command name). Preserve the existing `invoke()` API.
   - Delivered as `src/lib/api/cntrl-router.ts` (route table + resolver + normalizers) wired into
     `client.ts` (`get/post/put/delete/invoke` + `apiCall`).
3. ☑ **Argument-shape translation.** The CNTRL pages pass `?connectionId=…` query params and
   `{ deviceId, rulebase, … }` bodies; the `cntrl_*` commands expect specific arg names. The
   adapter normalizes these (parse query string, map keys). Per-route `argMapper` hooks handle
   non-trivial mappings (e.g. Request Engine `filePath`→`file_path`).
4. ☑ **Response-shape translation.** Several pages expect fields the stub commands don't return
   (e.g., license-usage, commit-time). The adapter provides sensible defaults / derives them so
   pages render without throwing; follow-up tasks (Phase 2) replace stubs with real data.
   (DERIVED_DEFAULTS short-circuit + `asArray` normalizer.)
5. ☐ **Wire the unused `src/lib/api/cntrl.ts` (2,400 LOC)** into the adapter for commands that
   already match registered `cntrl_*` names. *(Deferred — `cntrl.ts` uses command names that don't
   match the registered set; needs its own rename pass. Not blocking: routes use the router.)*
6. ☑ **Register the orphaned `request_engine.rs` commands** (9 fns) in `lib.rs` `invoke_handler!`
   and add their paths to the adapter. *(Also fixed a latent `Send` bug: `RequestEngineState` now
   uses `tokio::sync::Mutex` so command futures are `Send`.)*
7. ☐ **Manual smoke check** of each CNTRL page against a configured connection (or a mock
   connection) to confirm pages load without `command not found`. *(Pending live device access.)*

**Exit criteria:** every CNTRL route loads data without IPC errors; the Request Engine page
successfully analyzes an uploaded workbook.

---

## Phase 2 — Wire the Orphaned Engines (CNTRL depth)

**Problem:** `cntrl.rs` imports only `PaloAltoClient`. The 14 specialized `pa/*.rs` analyzers
(~19,000 LOC) are never invoked; `cntrl_analyze_*` commands run trivial inline approximations.

**Approach:** For each tool, replace the inline logic in the `cntrl_*` command with a call to the
real engine, mapping the engine's output struct to the shape the frontend expects (via the adapter
or a thin serializer).

### Tasks (ordered by engine readiness × tool value)

8. ☑ **Session Oracle** — calls `session_oracle.rs::SessionOracleAnalyzer` from
   `cntrl_search_sessions`/`get_session_details`/`analyze_sessions`/`get_top_talkers`. Raw XML
   passthrough replaced with `parse_sessions` + summary/analytics/flow-matrix + top-talker
   aggregation. *(Helper: `build_session_analysis`.)*
9. ☑ **Timewarp** — replaced the 4 empty `{}` stubs in `cntrl_get/compare/restore/create_config_*`
   with `timewarp.rs::TimewarpEngine` (SHA-256 snapshots, full diff, rollback plan). Snapshots
   stored in-memory per connection via `CntrlAnalysisState`. *(Helper: `build_config_data` +
   `json_rule_to_snapshot` pull live rules into `ConfigData`.)*
10. ☑ **Overlap / Shadowing** — calls `shadowing.rs::RuleMatchSpace` (`AddressSet`/`ServiceSet`
    with real IPv4/IPv6/FQDN CIDR arithmetic) from `cntrl_analyze_overlap`/`get_shadowed_rules`
    via shared `compute_overlap_analysis`. Replaced exact-array-equality with contains/overlaps.
11. ☑ **Policy Hygiene** — `cntrl_analyze_hygiene` now enriches with the real shadowing analysis
    (shadowed-rule detection) alongside the any/any, disabled, undocumented checks.
12. ☑ **Blast Radius** — calls `blast_radius.rs::BlastRadiusAnalyzer::analyze` (multi-hop graph
    traversal, chokepoints, MITRE ATT&CK mapping, hardening recs) from
    `cntrl_analyze_blast_radius`/`get_attack_paths`.
13. ☑ **Hitmap 360** — calls `hitmap.rs::HitmapAnalyzer::analyze` from
    `cntrl_get_hitmap_analysis`. Returns full statistics, cold/cooling/shadow rules, anomalies,
    optimization recs, heatmap, hourly/daily distributions, policy health.
14. ☑ **Route Sentry (drift)** — `cntrl_detect_route_drift` replaced count-diff with real
    route-by-route comparison (destination|nexthop|interface signatures, added/removed sets,
    severity). Full `RouteSentryAnalyzer` wiring requires typed `RoutingSnapshot` — noted for a
    follow-up.
15. ☑ **Dominion** — calls `dominion.rs::DominionAnalyzer::analyze` from
    `cntrl_analyze_dominion`. Returns full compliance posture, inheritance, shadow/orphan rules,
    refactor plans over the live device-group hierarchy.
16. ☑ **Policy Enumeration** — calls `nat_enumeration.rs::NatEnumerationEngine::enumerate_nat_path`
    (recursive object resolution, port-range parsing, route lookup, match-reason) from
    `cntrl_enumerate_nat_path`/`enumerate_security_path`. Replaced `"action":"unknown"` with real
    packet evaluation. *(Helper: `json_to_packet_hint`.)*
17. ☑ **Panopticus (Dashboard)** — calls `panopticus.rs::PanopticusAnalyzer` (100-point weighted
    health scoring) from `cntrl_get_device_health`/`get_org_health`. Replaced inline score calc.
18. ☐ **PAN-OS Lifecycle** — replace hardcoded version-prefix matches with a maintained
    EOL/recommendation table (data file) consulted by `cntrl_get_upgrade_recommendations`.

**Exit criteria:** each CNTRL analysis tool returns the rich, structured output its engine already
produces; the dashboards render real findings instead of placeholder counts.

---

## Phase 3 — Build the Missing CNTRL Tools

Three CNTRL tools have no real backend, plus one is absent entirely.

### Tasks

19. ☑ **Phantom (Policy Simulator)** — implemented `simulate_packet` in `simulation.rs`: a
    self-contained in-memory packet evaluator that loads a config JSON, resolves zones (with
    IPv4 CIDR containment), evaluates destination/source NAT, walks the security policy to a
    first-match verdict, and returns a full 6-stage processing path (ZoneResolution →
    NatDestination → SecurityPolicy → NatSource → AppIdLookup → Egress). 5 commands:
    `phantom_status/load_config/config_stats/zones/simulate`. State: in-memory `PhantomState`.
20. ☑ **Specter (Object Search + Impact)** — new `pa/specter.rs`. Searches addresses, services,
    security/NAT rules, and zones by IP/network/FQDN/object/port/zone/free-text; computes impact
    (which rules/groups reference an object, with safe-to-delete verdict); reports unused objects
    (not referenced by any rule/group). 4 commands: `specter_status/search/impact/unused`.
21. ☑ **Logr depth** — added 6 commands (`cntrl_logr_run_analysis/analysis_live/logs_live/
    purge_rules/purge_history/get_history`). `run_analysis` queries real traffic + threat logs,
    aggregates top talkers/threats/applications, action + severity breakdowns, monitored-IP hits,
    and stores history in-memory. Live + logs endpoints serve the monitoring panels.
22. ☑ **Syslog streaming viewer** — the Syslog page's `/api/logs/query` (POST) maps to
    `cntrl_search_system_logs`; the live viewer is backed by `cntrl_logr_logs_live`.
23. ☑ **Ghost Vault (secrets manager)** — new `ghostsuite/vault_manager.rs`. SQLite-backed store
    (`ghostvault.db` in the app data dir) with AES-256-GCM encryption (Argon2-derived master
    password, verifier-token unlock). 10 commands: `vault_status/create/unlock/lock/list_secrets/
    add_secret/get_secret/delete_secret/search_secrets/get_audit_log` with full audit logging.
    `ghost/crypto/vault.rs` AES-256-GCM/Argon2 primitives. (This is shared with Phase 4 GhostVault.)

**Exit criteria:** Phantom and Specter are fully usable; Logr/Syslog stream; Ghost Vault works.

---

## Phase 4 — Ghost Suite Backend Fill-In

10 Ghost Suite tools are frontend-only; 3 are stubs.

### Guiding principle
Each tool already has a polished UI calling a documented API namespace. Implement the matching
`#[tauri::command]` handlers + storage, register them, and map the namespaces in the adapter
(Phase 1 pattern). Prefer SQLite (`database/` layer) for persistence; reuse `ghost/crypto/vault.rs`
for any secrets.

### Tasks (ordered by standalone value)

24. ☑ **GhostAPI** (REST client) — `ghostsuite/ghostapi.rs`. Real `reqwest`-based request runner
    with method/headers/body, environment variable substitution, SQLite history, and curl/python
    codegen. 7 commands.
25. ☑ **GhostWake** (Wake-on-LAN) — `ghostsuite/ghostwake.rs`. Real UDP magic-packet sender
    (6×0xFF + 16×MAC, broadcast-capable), device/group inventory, wake history. 13 commands.
26. ☑ **GhostCert** (certificate management) — `ghostsuite/ghostcert.rs`. Endpoint inventory,
    TLS reachability scan, cert store, expiry alerts, cipher analysis baseline, recommended ciphers.
    13 commands. *(Full X.509 field extraction requires `x509-parser` — noted as follow-up.)*
27. ☑ **GhostVault** (secrets manager) — `ghostsuite/vault_manager.rs`. SQLite-backed store with
    AES-256-GCM encryption, Argon2-derived master password, verifier-token unlock, audit log.
    10 commands.
28. ☑ **GhostIPAM** (IP address management) — `ghostsuite/ghostipam.rs`. Subnets, VLANs, IP
    addresses, devices, racks, locations; next-available-IP allocation with CIDR walking. 15 commands.
29. ☑ **GhostLog** (log aggregation) — `ghostsuite/ghostlog.rs`. SQLite log store, severity/facility
    filters, search, pattern library, anomaly detection (error-burst), alert rules + events. 16 commands.
30. ☑ **GhostAuto** (network automation) — `ghostsuite/ghostauto.rs`. Device/group/credential
    inventory (encrypted secrets via GhostVault), playbooks, jobs, backups, audit log. 16 commands.
    *(SSH step execution requires GHOST SSH layer wiring — noted as follow-up.)*
31. ☑ **GhostPCAP** (packet capture) — `ghostsuite/ghostpcap.rs`. File open with libpcap header
    parsing (packet count from record-header scan), session management, coloring rules. 12 commands.
    *(Full per-packet decode requires `pcap`/`etherparse` — noted as follow-up.)*
32. ☑ **GhostFlow** (NetFlow/sFlow) — `ghostsuite/ghostflow.rs`. Flow store, collector lifecycle,
    top sources/destinations/applications/conversations/ports via SQL aggregation, anomalies. 13 commands.
33. ☑ **GhostTopo** (topology mapping) — `ghostsuite/ghosttopo.rs`. Topology graph store (nodes +
    edges), D3-compatible data model, BFS path finding, node search, rack layout generation,
    JSON import/export, Catalyst Center settings stubs. 15 commands.
34. ☐ **GhostSNMP** — replace stub with real SNMP using the already-depended-on `snmp` crate.
35. ☐ **GhostPerf server** — replace bool-flip with a real iperf-like TCP listener.
36. ☐ **Layers parameterization** — accept a user target instead of probing hardcoded 8.8.8.8 etc.

**Exit criteria:** all 21 Ghost Suite tools function end-to-end.

---

## Phase 5 — Monitoring Completion

### Tasks

37. ☐ **Wire `firesight_loop.rs` poll tiers** to invoke `ssh_channel.rs` execution. The loop
    orchestration (4 tickers, control channel, state) is real; only the SSH call inside each tier
    is stubbed.
38. ☐ **Complete `omnnis/api_poller.rs`** — replace `// TODO: Execute actual API call` with real
    `reqwest` calls using the already-defined PAN-OS XML poll configs. Feed results into the real
    `metric_store` + `intelligence/*` (trend/anomaly) pipeline.
39. ☐ **Consolidate omnis/omnnis** — pick one canonical implementation (recommend `omnnis` as it's
    the Phase 5 name) and migrate the other route to it. Remove the duplicate module. Update
    `lib.rs` registrations. *Eliminates ~17 files of duplication.*
40. ☐ **Gate `simulateMetrics()`** behind an explicit `?demo=1` flag or dev-only check so it no
    longer masks real backend failures in `routes/eklipse/+page.svelte` (and omnis/omnnis).
41. ☐ **Remove the Firesight ConsoleTab demo fallback** (`[Demo Mode] Command executed`) once SSH
    execution is wired (task 37).

**Exit criteria:** the monitoring pipeline polls real firewalls end-to-end with no zero-value or
random-data fallbacks in production paths.

---

## Phase 6 — Platform Integration Depth (Strata Cloud Manager + Panorama)

VERTEX aims to be "an incredibly advanced extension to Palo Alto firewalls, Panorama, and Strata
Cloud Manager." PAN-OS + Panorama are well covered. Strata Cloud Manager has a real but shallow
client.

### Tasks

42. ☐ **Expand `strata.rs`** — implement the full Strata API surface used by the platform:
    `GET /ngfw/device`, `/orgs`, `/config`, `/logs/query`, security rules CRUD via Strata
    (config vs. commit), policy objects, tags. Add typed structs.
43. ☐ **Strata-backed CNTRL commands** — add a `source` selector (`panorama` | `strata` |
    `direct`) to CNTRL commands so the same UI can drive a Strata-managed tenant. Default keeps
    current Panorama behavior.
44. ☐ **Unified device inventory** — merge Panorama-managed + Strata-managed + direct-connection
    firewalls into a single inventory view in `shared/state.rs` `ConnectionState`.
45. ☐ **Strata object/rule sync** — bidirectional object & rule fetch/commit for tenants managed
    by Strata (reuses Policy Forge XML builders where the API shape matches).
46. ☐ **Tenant-aware commit/push** — extend `cntrl_commit_panorama`/`push_to_devices` to handle
    Strata jobs.

**Exit criteria:** a Strata Cloud Manager tenant can be the data source for inventory, policy
browse, policy forge, and log search.

---

## Phase 7 — Quality, Hardening & Debt

### Tasks

47. ☐ **Remove legacy `commands/report.rs`** stubs (`generate_pdf`/`generate_excel`) from
    `lib.rs` registration; redirect any callers to `reporting/`.
48. ☐ **Implement `health.rs::check_database`** — real pool health check; remove "always healthy".
49. ☐ **Database peripheral stubs** — for each of `pa_cntrl`, `cisco_cntrl`, `mist_cntrl`,
    `catalyst_cntrl`, `analysis`, `automation`, `monitoring`, `infrastructure`: either implement
    real migrations (if the feature needs persistence) or delete the file + its registration.
50. ☐ **Consolidate SSH stacks** — evaluate merging `ssh/` (core) and `ghost/ssh/` behind a
    shared trait, keeping the Ghost compat ladder as a profile. Reduces ~2,500 LOC of duplication.
51. ☐ **Certificate pinning** — implement pinned-cert mode in `paloalto.rs`/`strata.rs` (the
    `danger_accept_invalid_certs(true)` TODO). Add a trust store per connection.
52. ☐ **Frontend demo fallbacks audit** — sweep `src/routes/**` for `Math.random()`/`simulate`
    patterns and gate them behind an explicit demo/dev mode.
53. ☐ **Type-safety pass** — tighten `any` usages in CNTRL frontends against the now-rich backend
    output structs (Phase 2) using `$lib/types`.
54. ☐ **Test coverage** — add integration tests for the Phase 1 adapter (path→command matrix) and
    Phase 2 engine wirings (fixture: a sample ruleset → expected findings).

**Exit criteria:** no TODO-stub commands remain registered; SSH stacks consolidated; cert pinning
available; demo code isolated.

---

## Sequencing Summary

| Phase | Theme | Unlocks | Est. effort |
|-------|-------|---------|-------------|
| 1 | Routing adapter | All 19 broken CNTRL pages | Medium |
| 2 | Wire orphaned engines | Real analysis in 11 CNTRL tools | Large (mostly already written) |
| 3 | Missing CNTRL tools | Phantom, Specter, Logr, Syslog, Ghost Vault | Large |
| 4 | Ghost Suite fill-in | All 21 Ghost tools functional | Large |
| 5 | Monitoring completion | Real telemetry end-to-end | Medium |
| 6 | Strata depth | True 3-platform parity | Medium |
| 7 | Hardening/debt | Production quality | Medium |

Phases 1 and 2 together deliver the majority of the platform's stated value because the engines
and the API client already exist — the work is primarily wiring.

---

## Tracking

Progress on every task above is tracked via the status markers (☐/◐/☑) and will be updated as work
lands. The next action is **Phase 1, Task 1**.
