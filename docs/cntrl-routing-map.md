# CNTRL Routing Map

Reference for the frontend routing adapter (Phase 1, Task 1 of the
[Implementation Plan](./05-implementation-plan.md)). This is the mapping from the REST-style
`/api/...` path vocabulary the CNTRL pages already use to the registered Tauri commands
(`cntrl_*`) in `src-tauri/src/commands/cntrl.rs`.

## Background

The CNTRL frontends were authored against a web-server REST API that does not exist in this
Tauri-only app. Every call goes through `apiClient.get(path)` which forwards the path verbatim to
Tauri `invoke(path)` — so `/api/pa/system-info` becomes `invoke('/api/pa/system-info')`, which is
not registered. The adapter (in `src/lib/api/client.ts`) intercepts paths beginning with `/api/`,
resolves them to a `cntrl_*` command, and normalizes the args/response.

All `cntrl_*` commands take a single arg: `connection_id: Option<String>` (plus Tauri-injected
`State`). The adapter extracts `connectionId` from query strings / bodies.

## General mapping conventions

| Frontend path pattern | Backend command family |
|-----------------------|------------------------|
| `/api/pa/system-info` | `cntrl_get_panorama_info` |
| `/api/pa/resources` | `cntrl_get_device_health` (system resources) |
| `/api/pa/devices` | `cntrl_get_managed_firewalls` |
| `/api/pa/managed-devices` | `cntrl_get_managed_firewalls` |
| `/api/pa/device-groups` | `cntrl_get_device_groups` |
| `/api/pa/templates` | `cntrl_get_templates` |
| `/api/pa/firewall-health` | `cntrl_get_device_health` |
| `/api/pa/health/overview` | `cntrl_get_org_health` |
| `/api/pa/health/device/:id` | `cntrl_get_device_health` |
| `/api/pa/addresses[?location=...]` | `cntrl_get_address_objects` |
| `/api/pa/address-groups[?...]` | `cntrl_get_address_groups` |
| `/api/pa/services[?...]` | `cntrl_get_service_objects` |
| `/api/pa/service-groups[?...]` | `cntrl_get_service_groups` |
| `/api/pa/zones[?...]` | `cntrl_get_zones` |
| `/api/pa/applications[?...]` | `cntrl_get_applications` |
| `/api/pa/application-groups[?...]` | `cntrl_get_application_groups` |
| `/api/pa/url-categories` | `cntrl_get_url_filtering_profiles` (closest existing) |
| `/api/pa/policies/security` | `cntrl_get_security_rules` |
| `/api/pa/policies/security/hit-counts` | `cntrl_get_hitmap_analysis` |
| `/api/pa/policies/nat` | `cntrl_get_nat_rules` |
| `/api/pa/nat-rules` | `cntrl_get_nat_rules` |
| `/api/pa/dominion` | `cntrl_analyze_dominion` |
| `/api/pa/hitmap-360` | `cntrl_get_hitmap_analysis` |
| `/api/pa/hitmap-360/rule/:id` | `cntrl_get_rule_hit_history` |
| `/api/policy/rule-hit-counts` | `cntrl_get_hitmap_analysis` |
| `/api/policy/rules-with-groups` | `cntrl_get_security_rules` (enriched w/ groups) |
| `/api/policy/density` | `cntrl_get_policy_density` |
| `/api/pa/route-sentry/analysis` | `cntrl_get_routing_analysis` |
| `/api/pa/session-oracle/search` | `cntrl_search_sessions` |
| `/api/pa/session-oracle/filters` | `cntrl_analyze_sessions` (filter facet) |
| `/api/pa/session-oracle/drifts/:id` | `cntrl_detect_route_drift` (ack stub) |
| `/api/pa/timewarp/snapshots` | `cntrl_get_config_snapshots` |
| `/api/pa/timewarp/snapshots/create` | `cntrl_create_config_snapshot` |
| `/api/pa/timewarp/compare/:id` | `cntrl_compare_configs` |
| `/api/pa/timewarp/rollback/:id` | `cntrl_restore_config` |
| `/api/pa/timewarp/rollback/plan` | `cntrl_compare_configs` (diff output) |
| `/api/pa/timewarp/drift/:id` | `cntrl_compare_configs` |
| `/api/pa/timewarp/health-trend` | `cntrl_get_health_metrics` |
| `/api/pa/timewarp/schedules` | `cntrl_get_config_snapshots` (no schedule cmd yet) |
| `/api/pa/timewarp/replay` | `cntrl_restore_config` |
| `/api/pa/license-usage` | (derived default — see note) |
| `/api/pa/commit-time` | (derived default — see note) |
| `/api/pa/pending-changes` | (derived default — see note) |
| `/api/pa/policy-forge/transformation-sets*` | (no backend yet — Phase 3) |
| `/api/pa/phantom/*` | (no backend yet — Phase 3) |
| `/api/pa/specter/*` | (no backend yet — Phase 3) |
| `/api/pa/request-engine/*` | `request_engine_*` (Phase 1 Task 6: register) |
| `/api/logr/*` | `cntrl_search_*_logs` (Phase 3 depth) |
| `/api/logs/query` | `cntrl_search_traffic_logs` |
| `/api/pa/zones-from-rules` | `cntrl_get_zones` (derived) |
| `/api/pa/custom-url-categories` | `cntrl_get_url_filtering_profiles` (derived) |
| `/api/pa/users-from-rules` / `/api/pa/users` | (no direct cmd — derived) |
| `/api/pa/user-id/entries` | (no direct cmd — derived) |

> **Derived-default note:** `/api/pa/license-usage`, `/api/pa/commit-time`,
> `/api/pa/pending-changes` are dashboard enrichment fields the pages already `.catch()` to a
> default. The adapter returns those defaults directly (no round-trip) until a real command exists.
> This lets the dashboard render without errors.

## Tool-by-tool usage (verified from source)

| Tool | Paths used | Maps to |
|------|-----------|---------|
| panorama-dashboard | system-info, resources, devices, device-groups, templates, license-usage, commit-time, pending-changes | panorama_info, device_health, managed_firewalls, device_groups, templates + 3 derived defaults |
| panorama-inventory | firewall-health | device_health |
| health-monitor | health/overview, health/device/:id | org_health, device_health |
| policy-browser | device-groups, rules-with-groups | device_groups, security_rules |
| policy-forge | device-groups, rules-with-groups, policy-forge/transformation-sets* | device_groups, security_rules + (Phase 3 transformation-sets) |
| policy-hygiene | (uses hygieneService store) | analyze_hygiene |
| policy-density | policy/density | get_policy_density |
| policy-enumeration | device-groups, managed-devices, nat-rules | device_groups, managed_firewalls, nat_rules |
| blast-radius | (ISE baseline service — mismatched) | analyze_blast_radius (Phase 2 frontend fix) |
| hitmap-360 | hitmap-360, hitmap-360/rule/:id, policy/rule-hit-counts | get_hitmap_analysis, get_rule_hit_history |
| overlap-analysis | addresses, address-groups, services, service-groups, zones, applications, application-groups, url-categories, users, policies/security, policies/security/hit-counts, device-groups | all object/security-rule commands |
| route-sentry | managed-devices, route-sentry/analysis | managed_firewalls, get_routing_analysis |
| session-oracle | session-oracle/search, filters, drifts/:id | search_sessions, analyze_sessions |
| panorama-timewarp | timewarp/snapshots*, compare, drift, rollback, replay, schedules, health-trend, device-groups, health/overview, rules-with-groups | config snapshot commands (Phase 2 wires timewarp engine) |
| panos-lifecycle | (lifecycle paths) | get_lifecycle_info, get_upgrade_recommendations |
| dominion | pa/dominion | analyze_dominion |
| request-engine | request-engine/init, analyze-upload, process, zone-lookup, resolve-host | request_engine_* (register in Phase 1 Task 6) |
| phantom | phantom/status, load-config, simulate, zones, config-stats | (Phase 3 — implement simulation.rs) |
| specter | specter/status, search, impact, unused | (Phase 3 — implement specter.rs) |
| logr | logr/analysis/history, rules, flows, live, run, purge, logs/live | search_*_logs (Phase 3 depth) |
| syslog | device-groups, logs/query | device_groups, search_system_logs |
