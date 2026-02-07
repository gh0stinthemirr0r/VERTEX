# 07 — Unified PA Suite: Consolidation Design

Design for reworking the full Palo Alto feature set from CNTRL into a single coherent suite under
the VERTEX visual system.

**Decisions taken** (2026-07-31):

- **Consolidate** into fewer, deeper workspaces rather than preserving ~31 separate tools.
- **Palo Alto exclusive.** Cisco ISE, Catalyst, Meraki and Juniper Mist surfaces are out of scope.
  Where a CNTRL tool was cross-vendor, only its PA behaviour is rebuilt.
- **Healthwatch is excluded** by request.
- **TacENG is not re-imported** — VERTEX's existing implementation supersedes CNTRL's.
- **Generalised for public release.** No customer, site, or organisation identifiers anywhere.
- Route Sentry and Policy Hygiene engine wiring proceeds **in parallel** with the UI rework.

---

## 1. Source inventory

Measured from `CNTRL_LATEST` (the newest CNTRL solution), not from prose:

| | Count |
|---|---:|
| Route directories with a page | 85 |
| Registered in `src/lib/data/features.ts` | 73 |
| Present but unregistered (never wired into nav) | 12 |

The 73 registered features break down by platform:

| Platform | Features | In scope |
|---|---:|---|
| `PA_CNTRL` | 18 | ✅ all |
| `CNTRL_OMNI` (cross-vendor) | 11 | ◐ PA behaviour only |
| `CISCO_CNTRL` (ISE) | 14 | ✗ |
| `MIST_CNTRL` | 20 | ✗ |
| `CATALYST_CNTRL` | 10 | ✗ |
| `AARON_CNTRL` (Healthwatch) | 1 | ✗ excluded by request |

Unregistered routes that are PA-relevant: **Overlap Analysis** (3,330 LOC) and **Tech Analyzer**
(6,177 LOC). Both are real, substantial, and were never reachable from CNTRL's navigation.

### 1.1 The PA-applicable set — 31 features

**Core PA (18)** — Panorama Dashboard · Panorama Inventory · Policy Browser · Policy Density ·
Policy Hygiene · Policy Forge · Blast Radius · Dominion · Health Monitor · Hitmap 360 ·
Panorama Timewarp · PAN-OS Lifecycle · Route Sentry · Session Oracle · Syslog · Logr ·
Policy Enumeration · Request Engine

**PA, unregistered in CNTRL (2)** — Overlap Analysis · Tech Analyzer

**VERTEX-only, no CNTRL equivalent (2)** — Phantom (policy simulator) · Specter (object search)

**Omni, rebuilt PA-only (9)** — Healthboard · Identity · Topology · Path · Posture · Compliance ·
Incidents · Quarantine · Access Auditor · Change Replay · Zone Mapr

> The Omni tools are majority non-PA in CNTRL — `path` has 17 PA references against 41
> Cisco/Mist ones, `compliance` 4 against 13. Porting them wholesale would drag in vendor
> integrations VERTEX does not have. Each is therefore **rebuilt as its PA-native equivalent**,
> not ported.

---

## 2. Why consolidate

The 31 features overlap heavily because they were built incrementally against the same few PAN-OS
objects. Six separate tools all read the security rulebase and present a different projection of
it; three separately fetch device health. Every one carries its own connection handling, loading
state, error surface, export path, and filter bar.

Consolidating by **the object under examination** collapses that duplication, and — more
importantly — lets an operator pivot between questions without losing context. Today, going from
"this rule is never hit" (Hitmap) to "is it shadowed?" (Overlap) to "what breaks if I delete it?"
(Blast Radius) means three navigations and three re-fetches of the same rulebase.

---

## 3. Target architecture — 9 workspaces

Each workspace owns one PAN-OS domain, loads its data **once**, and offers multiple *lenses* over
it. A lens is a tab within the workspace, not a separate route.

### W1 · Fleet
*Devices, health, and lifecycle.*

| Lens | Absorbs |
|---|---|
| Overview | Panorama Dashboard, Healthboard |
| Inventory | Panorama Inventory |
| Health | Health Monitor, Posture |
| Lifecycle | PAN-OS Lifecycle |
| HA | (HA lifecycle actions — A3.4) |

Engines: `panopticus.rs` (100-point weighted health scoring).

### W2 · Policy Intelligence
*One rulebase, six lenses. The largest consolidation.*

| Lens | Absorbs |
|---|---|
| Browse | Policy Browser |
| Density | Policy Density |
| Hygiene | Policy Hygiene |
| Hit Analysis | Hitmap 360 |
| Shadowing & Overlap | Overlap Analysis |
| Governance | Dominion, Compliance |

Engines: `hygiene.rs` (1,767 LOC — **now wired** via `cntrl_hygiene_analysis`), `shadowing.rs`,
`hitmap.rs`, `dominion.rs`.

The hygiene engine needs three inputs the old inline check never supplied: `SecurityRule` values
converted from raw PAN-OS config JSON, a `CachedResolver` populated with the device group's
address/service/application catalogues (without which overlap analysis degrades to name
comparison), and hit counts for cold-rule detection. Hit counts are best-effort — a Panorama with
no log collectors returns none, and the UI says so explicitly rather than reporting zero unused
rules.

### W3 · Policy Forge
*Authoring, simulation, and change workflow.*

| Lens | Absorbs |
|---|---|
| Author | Policy Forge |
| Simulate | Phantom |
| Transformation Sets | Policy Forge transformation-sets (docs/06 A4.1 — no backend yet) |
| Requests | Request Engine |
| Quarantine | Quarantine → PA dynamic address-group tagging |

Engines: `simulation.rs`, `request_engine.rs`, `request_engine_zone_mapper.rs`.

### W4 · Impact & Exposure
*What can reach what, and what breaks if this changes.*

| Lens | Absorbs |
|---|---|
| Blast Radius | Blast Radius |
| Object Search | Specter |
| Access Audit | Access Auditor (PA-only) |

Engines: `blast_radius.rs` (2,401 LOC, MITRE ATT&CK mapping).

### W5 · Routing
*Priority workspace — the target environment runs routing on the firewalls.*

| Lens | Absorbs |
|---|---|
| Routing Tables | Route Sentry |
| Peers | Route Sentry (BGP/OSPF) |
| Drift | Route Sentry drift detection |
| Topology | Topology → PA zone/interface/VR graph |

Engines: `route_sentry.rs` (2,028 LOC — **now wired**, see §7 for the full command surface).

### W6 · Sessions & Flows
*Live traffic and policy matching.*

| Lens | Absorbs |
|---|---|
| Sessions | Session Oracle |
| Flow Matrix | Session Oracle analytics |
| Policy Match | Policy Enumeration |
| Path Trace | Path (PA-only) |

Engines: `session_oracle.rs` (2,673 LOC), `nat_enumeration.rs`.

### W7 · Logs — ☑ built
*Unified log explorer.*

| Lens | Absorbs |
|---|---|
| Explorer | Syslog — search across traffic/threat/system |
| Analysis | Logr — aggregate run + history |
| Live Tail | Logr live stream |
| Forwarding | Syslog servers + log forwarding profiles |

The log **type** is a workspace-level control rather than a per-tool assumption. The old Syslog
page had a type selector that silently did nothing, because its route was hardwired to traffic
logs (docs/06 A1.1). Incidents is deferred — it needs a PA-native design, not a port of the
cross-vendor original.

### W8 · Config History
*Snapshots, diffs, rollback.*

| Lens | Absorbs |
|---|---|
| Snapshots | Panorama Timewarp |
| Compare | Timewarp diff |
| Drift | Timewarp drift |
| Rollback | Timewarp rollback plans |
| Change Timeline | Change Replay (PA-only) |

Engines: `timewarp.rs` (2,650 LOC, SHA-256 snapshots).

### W9 · Identity — ☑ built
*User-ID. Had no backend at all before this work (docs/06 A4.5).*

| Lens | Backed by |
|---|---|
| User Mappings | `cntrl_userid_mappings` — IP→user, broken down by source and domain |
| Agents | `cntrl_userid_agents` — configured agents and connection state |
| Group Mapping | `cntrl_userid_groups` — directory groups |
| Dependent Rules | `cntrl_userid_dependent_rules` — rules carrying a non-`any` `source-user` |

The organising question is **"are user-based rules actually matching?"** A disconnected agent or a
stale mapping table makes rules with `source-user` silently stop matching, and traffic falls
through to whatever rule sits below. Agent health is therefore shown as a banner on *every* lens,
and the Dependent Rules lens names precisely which rules are exposed.

Most of the capability already existed on `PaloAltoClient` (`get_user_id_entries`,
`get_user_id_users`, `get_active_user_count`) — it was simply never reachable. A4 was largely
command exposure, not new API work.

### Standalone (not consolidated)

**Tech Analyzer** and **Zone Mapr** already exist in VERTEX as top-level tools with their own
workflows and no meaningful overlap. They stay as-is, restyled for consistency.

**Net effect:** 31 features → **9 workspaces + 2 standalone tools**.

---

## 4. Visual system

All workspaces use the existing VERTEX design language (`docs/03-frontend-design-system.md`,
`src/app.css`) — no new visual vocabulary.

**Tokens** — the neon core (`--neon-cyan-pure` `#00f5ff`, `--neon-violet-pure` `#bf00ff`,
`--neon-magenta`, `--neon-electric`), glassmorphism (`--glass-bg`, `--glass-border`,
`--glass-blur`), glow scale (`--glow-soft` → `--glow-extreme`), and motion easings
(`--ease-racing`, `--ease-luxury`, `--ease-neon-pulse`).

**Existing components to reuse rather than reinvent:**

- Atoms — `NeonButton`, `GlowText`, `StatusBadge`, `ProgressBar`, `Skeleton`, `ErrorBoundary`
- Molecules — `StatCard`, `HealthGauge`, `FilterBar`, `ConfirmDialog`
- Organisms — `HealthRadar`, `LiveFindingsFeed`, `FirewallConstellation`, `DiagnosticGrid`

**New shared shell** — one `WorkspaceShell` providing the header, lens tabs, connection selector,
refresh/export actions, and consistent loading / empty / error states. Every workspace renders
inside it. This is what makes 9 workspaces feel like one product rather than nine.

**Accessibility** — honour `prefers-reduced-motion` (already established in `app.css`); ensure
neon-on-dark combinations meet contrast on text, since several current pages use low-contrast
glow text for data.

---

## 5. Sanitisation policy

Every import must be free of organisation-identifying data before it lands.

Three instances were found in already-imported VERTEX code and generalised to
"VERTEX Enterprise Network Analysis Suite":

- `src/lib/components/organisms/PaDiagApp.svelte` — about panel
- `src-tauri/src/pa_diag/logger.rs` — report footer
- `src-tauri/src/pa_diag/analysis_integration_v2.rs` — analysis report footer

`scripts/check-no-private-data.py` now enforces this as part of `npm run validate`. It flags
organisation names, routable public IPv4 literals, internal hostnames (`.local` `.lan` `.corp`
`.internal`), and non-placeholder email addresses — while allowing SNMP OIDs, RFC5737
documentation ranges, well-known public resolvers, and SSH algorithm identifiers. Verified against
planted violations of all three classes.

**When importing from a new internal source, add its organisation name to `DENY_ORGS` first.**

---

## 6. Build order

Two tracks in parallel, per decision.

### Track A — engines (backend, no UI dependency)

| Step | Work |
|---|---|
| A1 | ☑ Wire `route_sentry.rs` + deep `commands/routing.rs` — 10 commands |
| A2 | ☑ Wire `hygiene.rs` via `cntrl_hygiene_analysis` — full engine, all 6 analysis types |
| A3 | Policy Forge transformation-set backend (docs/06 A4.1) |
| A4 | ☑ User-ID backend — `commands/identity.rs`, 6 commands |
| A5 | Scenario execution loop (docs/06 A2.4) |

### Track B — UI consolidation

| Step | Work |
|---|---|
| B1 | ☑ `WorkspaceShell` + lens-tab primitive (`src/lib/components/templates/`) |
| B2 | ☑ **W5 Routing** (`src/routes/cntrl/routing/`) — 8 lenses on the shell |
| B3 | ☑ **W2 Policy Intelligence** (`src/routes/cntrl/policy/`) — 6 lenses, A2 underneath |
| B4 | ☑ W1 Fleet (`cntrl/fleet/`) · ☑ W7 Logs (`cntrl/logs/`) |
| B5 | ☑ W6 Sessions & Flows (`cntrl/sessions/`) · ☑ W8 Config History (`cntrl/config-history/`) |
| B6 | ☑ W3 Policy Forge (`cntrl/forge/`) · ☑ W4 Impact & Exposure (`cntrl/impact/`) |
| B7 | ☑ W9 Identity (`cntrl/identity/`) — 4 lenses |

Sequencing rationale: W5 and W2 are the two the operator named as critical, and each has a real
engine waiting to be connected. Delivering those two first proves the consolidation pattern on the
highest-value surfaces before it is applied nine times.

---

## 7. W5 Routing — depth specification

**Decided: full depth.** The target environment runs routing on the firewalls, so this workspace
is treated as a routing product, not a status page.

### Delivered (backend)

| Command | Covers |
|---|---|
| `cntrl_route_sentry_analysis` | Fleet analysis — per-device snapshots, health scores, issues, drift, topology, summary rollups. Survives per-device collection failure |
| `cntrl_route_sentry_snapshot` | Typed single-device snapshot (routes + BGP + OSPF + virtual routers + score) |
| `cntrl_route_sentry_topology` | Routing topology graph across stored snapshots |
| `cntrl_route_sentry_flaps` | Route flap detection across retained history |
| `routing_bgp_detail` | Per-peer detail, peer-groups, adjacency rollup incl. flap counts |
| `routing_bgp_rib` | RIB-in / RIB-out / loc-rib — received vs advertised NLRI |
| `routing_ospf_detail` | Interfaces, areas, adjacency counts |
| `routing_ospf_lsdb` | Link-state database, grouped by LSA type |
| `routing_policy` | Route maps: redistribution profiles, BGP import/export rules, filter lists, aggregation |
| `routing_capacity` | FIB/RIB resource utilisation and the programmed forwarding table |

Flap detection is inherently temporal, so `CntrlAnalysisState` retains a rolling
`routing_history` (bounded at 200 snapshots) — a single collection cannot show a route
appearing and disappearing.

### Lens layout

| Lens | Backed by |
|---|---|
| Overview | `cntrl_route_sentry_analysis` — health, per-device scores, issues |
| Routing Table | `cntrl_route_sentry_snapshot`, `routing_capacity` |
| BGP | `routing_bgp_detail`, `routing_bgp_rib` |
| OSPF | `routing_ospf_detail`, `routing_ospf_lsdb` |
| Adjacency | Peer/neighbour state and transitions across both protocols |
| Route Policy | `routing_policy` |
| Flaps & Drift | `cntrl_route_sentry_flaps`, engine drift detection |
| Topology | `cntrl_route_sentry_topology` |

**Design note.** `routing_policy` is the lens that closes most investigations. A healthy adjacency
with a missing prefix is nearly always a redistribution profile or an import/export rule, not a
protocol fault — so route maps are first-class here rather than buried in a config viewer.

## 8. Remaining open questions

1. **Compliance frameworks.** Is the Governance lens checking against a named standard (PCI-DSS,
   CIS, NIST) or against site-defined policy rules?
2. **Incidents.** Should this integrate with an external ticketing system, or remain
   self-contained?
