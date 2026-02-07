# 01 — Architecture Overview

This document describes VERTEX at the system level: the process model, the tech stack, the module
map, the request/data flow, and the security posture. For per-module status, see
[02-implementation-status.md](./02-implementation-status.md).

---

## 1. Process Model

VERTEX is a **single-process Tauri 2 desktop application**. There is no separate backend server.

```
┌────────────────────────────────────────────────────────────────────┐
│                       VERTEX (native process)                       │
│                                                                     │
│  ┌─────────────────────────┐      IPC (invoke)    ┌──────────────┐  │
│  │   WebView (SvelteKit 5) │  ─────────────────▶  │  Rust core   │  │
│  │   TypeScript / Tailwind │  ◀─────────────────  │  (tokio RT)  │  │
│  │   (system WebView)      │   serialized JSON    │              │  │
│  └─────────────────────────┘                      │  ┌──────────┐│  │
│         │                                          │  │ reqwest  │──▶ PAN-OS XML API
│         │ DOM events / runes                       │  └──────────┘│   (firewall /
│         ▼                                          │  ┌──────────┐│    Panorama)
│    User UI                                         │  │  russh   │──▶ SSH (CLI)
│                                                    │  └──────────┘│
│                                                    │  ┌──────────┐│──▶ Strata Cloud
│                                                    │  │ reqwest  ││    Manager API
│                                                    │  └──────────┘│
│                                                    │  ┌──────────┐│
│                                                    │  │ SQLite   ││  local DBs
│                                                    │  └──────────┘│
│                                                    └──────────────┘
└────────────────────────────────────────────────────────────────────┘
```

- **Frontend** runs in the OS webview (WebView2 on Windows, WKWebView on macOS). It is built by
  SvelteKit's static adapter into `build/` and loaded by Tauri.
- **Backend** is a single Rust binary (`VERTEX`) on a multi-threaded `tokio` runtime. All
  backend access from the frontend is via Tauri's `invoke()` IPC, which is serialized JSON over
  the webview bridge.
- **There is no embedded HTTP server.** This is the single most important architectural fact for
  understanding the CNTRL routing disconnect documented in [02](./02-implementation-status.md).

---

## 2. Tech Stack

| Layer | Technology | Notes |
|-------|-----------|-------|
| Desktop runtime | **Tauri 2.2** | Plugins: shell, dialog, fs, updater |
| Frontend framework | **SvelteKit 5** (Svelte 5 runes) | Static adapter; `$state` / `$derived` |
| Frontend language | **TypeScript 5** | Zod for validation |
| Styyling | **Tailwind CSS 3.4** | Custom `neon` / `ghost` / `surface` palettes |
| Icons | **lucide-svelte** | |
| Visualization | **d3** (force, drag, zoom) | |
| Backend language | **Rust (2021 edition)** | |
| Async runtime | **tokio** (full) | |
| SSH | **russh 0.46** (pure Rust) | Two independent SSH stacks (see §5) |
| HTTP client | **reqwest 0.12** (rustls-tls) | PAN-OS XML API + Strata OAuth2 |
| Database | **SQLx 0.8** (SQLite) + **rusqlite 0.32** | 11 logical DBs coordinated by `DatabaseManager` |
| Crypto | **AES-256-GCM**, **Argon2**, **SHA-256** | Credential vault + auth |
| Report generation | **genpdf**, **rust_xlsxwriter**, **docx-rs**, **printpdf**, **quick-xml** | PDF / Excel / DOCX / JSON / HTML |
| Clippy/security lints | `mem_forget = deny`, `unwrap_used = warn`, `unsafe_code = warn` | |
| Release hardening | LTO, 1 codegen unit, `panic = abort`, symbol strip, overflow checks | |

---

## 3. Repository Layout

```
VERTEX/
├── src/                       # SvelteKit 5 frontend
│   ├── routes/                # 60+ pages organized by platform
│   │   ├── +page.svelte       # Dashboard (landing)
│   │   ├── eklipse/           # Firewall Intelligence Monitor
│   │   ├── omnis/ omnnis/     # Predictive Monitoring (parallel impls)
│   │   ├── diagnostics/ scenarios/ findings/   # PA-DIAG
│   │   ├── tech-analyzer/     # Tech support bundle analysis
│   │   ├── pa-gen/            # Connection Manager (API key gen)
│   │   ├── zone-mapr/         # Zone intelligence
│   │   ├── cntrl/             # Enterprise Operations Suite (22 tools)
│   │   ├── ghostsuite/        # 21 Ghost Suite tools
│   │   ├── ghost/             # GhostSSH terminal manager
│   │   ├── ghostxfer/ utilities/ghostxfer/   # Secure file transfer
│   │   ├── utilities/         # RSAT, USB repair, EV-TRACKR
│   │   ├── settings/          # App settings
│   │   └── ...
│   ├── lib/
│   │   ├── api/               # Tauri invoke wrapper + per-domain API modules
│   │   ├── components/        # atoms / molecules / organisms / templates / modals / ghostxfer
│   │   ├── state/             # Svelte 5 runes state (.svelte.ts)
│   │   ├── stores/            # Legacy Svelte 4 writable stores
│   │   ├── services/          # Frontend service layer
│   │   ├── types/             # TypeScript type definitions
│   │   ├── themes/            # 20-theme catalog (themes.ts)
│   │   ├── styles/            # Design tokens (theme.css)
│   │   ├── data/ utils/       # Static data, utilities
│   ├── app.css                # Global design system (~1,070 lines)
│   └── app.html
├── src-tauri/                 # Rust backend
│   ├── src/
│   │   ├── main.rs            # Entry point
│   │   ├── lib.rs             # App wiring + invoke_handler! (ground truth for commands)
│   │   ├── commands/          # IPC command handlers (session, diagnostic, cntrl, pagen, …)
│   │   ├── pa/                # Palo Alto integration (paloalto.rs ~8.9k LOC + 14 analyzers)
│   │   ├── pa_diag/           # Diagnostic engine + v2 analysis (statistical)
│   │   ├── core/              # Findings, scenario catalog (115+), scoring, session
│   │   ├── analysis/          # Command analyzer, correlator, insights
│   │   ├── eklipse/           # Telemetry & monitoring (6 phases) + omnis/ + omnnis/
│   │   ├── reporting/         # PDF / DOCX / Excel / JSON / HTML generators
│   │   ├── ssh/               # Core RusshConnection used by pa_diag + eklipse
│   │   ├── ghost/             # GhostSSH terminal manager (separate russh stack)
│   │   ├── ghostsuite/        # Ghost DNS/Probe/SNMP/Calc/Map/Perf/Surveyor/Explorer/Layers
│   │   ├── zone_mapr/         # IP→zone lookup engine
│   │   ├── utilities/         # rsat, usb_repair, ev_trackr, ghostxfer
│   │   ├── security/          # Rate limiting (governor) + account lockout
│   │   ├── database/          # SQLx SQLite layer (11 logical DBs)
│   │   ├── shared/            # Cross-platform connection state, models, credentials
│   │   ├── parsers/           # counter / keyvalue / table output parsers
│   │   ├── error/ config/ events/ core/   # supporting modules
│   ├── capabilities/          # Tauri permission scoping (default.json)
│   ├── fonts/                 # Bundled Nerd Fonts (mono/UI)
│   ├── Cargo.toml             # Rust dependencies + lints + release profile
│   └── tauri.conf.json        # Tauri config (CSP, window, bundle, updater)
├── eklipse/                   # Design docs (Phase 1–6) for the monitoring subsystem
├── clicommands/               # PAN-OS CLI command reference (data)
├── import/                    # Reference/imported analysis sources
├── docs/                      # ← this documentation
├── static/                    # Icons, fonts
└── package.json, vite.config.ts, svelte.config.js, tailwind.config.js, tsconfig.json
```

---

## 4. Platforms (Feature Modules)

VERTEX is organized into user-facing "platforms," each a top-level route group:

| Platform | Route | Purpose |
|----------|-------|---------|
| **Dashboard** | `/` | Landing / overview |
| **Eklipse** | `/eklipse` | Real-time firewall telemetry & monitoring (quad/horizontal/vertical/focus layouts) |
| **Omnis / Omnnis** | `/omnis`, `/omnnis` | Predictive monitoring with early-warning system (two parallel implementations) |
| **PA-DIAG** | `/diagnostics`, `/scenarios`, `/findings` | Automated diagnostics: 46 buckets, 8 tiers, 115+ scenarios |
| **Tech Analyzer** | `/tech-analyzer` | Deep analysis from tech support bundles (`.tgz`) |
| **PA-GEN** | `/pa-gen` | Connection Manager — API key generation, encrypted vault, groups, health |
| **Zone Mapr** | `/zone-mapr` | IP→zone lookup, bulk lookup, subnet calc, Infoblox browse |
| **CNTRL** | `/cntrl/*` | Enterprise Operations Suite — 22 tools (see below) |
| **Ghost Suite** | `/ghostsuite/*` | 21 network admin tools |
| **GhostSSH** | `/ghost` | SSH terminal manager w/ PAN-OS command library |
| **Ghostxfer** | `/ghostxfer`, `/utilities/ghostxfer` | Secure file transfer (SFTP/FTP/local), sync, mirror, P2P |
| **Utilities** | `/utilities/*` | RSAT Vision, USB Repair, EV-TRACKR |
| **Settings** | `/settings` | App + connection settings |

### CNTRL — 22 tools

Panorama Dashboard · Panorama Inventory · Health Monitor · Policy Browser · Policy Forge ·
Policy Hygiene · Policy Density · Policy Enumeration · Blast Radius · Hitmap 360 · Overlap Analysis ·
Route Sentry · Session Oracle · Panorama Timewarp · PAN-OS Lifecycle · Dominion (compliance) ·
Request Engine · Phantom (policy simulator) · Specter (object search) · Logr (log analysis) ·
Syslog · Ghost Vault.

### Ghost Suite — 21 tools

GhostSSH · GhostVault · GhostDNS · GhostProbe · GhostSNMP · GhostMap · GhostPerf · GhostTopo ·
GhostFlow · GhostPCAP · GhostLog · GhostAuto · GhostIPAM · GhostCert · GhostWake · GhostCalc ·
GhostAPI · Layers · Surveyor · Explorer · Ghostxfer.

---

## 5. Backend Architecture

### 5.1 Two SSH implementations (intentional but duplicative)

| Stack | Location | Used by | Characteristics |
|-------|----------|---------|-----------------|
| **Core SSH** | `ssh/` | `pa_diag`, `eklipse` | `RusshConnection` trait impl; HA-aware prompts; auto-reconnect; secrecy-wrapped creds |
| **Ghost SSH** | `ghost/ssh/` | Ghost terminal manager | russh + compatibility ladder for legacy PAN-OS/Cisco; known-hosts; key mgmt; PTY |

Both compile against `russh 0.46`. Consolidation is a future opportunity (see plan).

### 5.2 Palo Alto API surface (REAL)

`pa/paloalto.rs` (~8,900 LOC) is a genuine `reqwest` client for the PAN-OS XML API:
- Auth: `/api/?type=keygen` → extracts `<key>`, used as `X-PAN-KEY` header.
- Config: `type=config` with XPath (show / set / edit / delete / move / clone / rename).
- Operational: `type=op` with `<show>...` XML command bodies.
- Report/log: `type=report`, `type=log` with time-range and filter queries.
- 90+ public async methods: system info, managed devices, security/NAT/QoS/decryption/auth rules,
  address/service objects, zones, routing, BGP/OSPF, sessions, rule hit counts, syslog, log
  forwarding profiles, certificate management, HA, content versions, commit, push, job status.

`pa/strata.rs` (~300 LOC) is a genuine Strata Cloud Manager client: OAuth2 client-credentials flow
against `https://api.strata.paloaltonetworks.com/oauth2/access_token`, then Bearer calls to
`/ngfw/device`, `/orgs`, `/logs/query`.

### 5.3 Specialized analyzers (authored; wiring gap)

`pa/` contains 14 deep-analysis modules totaling ~19,000 LOC:

`blast_radius.rs` · `dominion.rs` · `hitmap.rs` · `hygiene.rs` · `nat_enumeration.rs` ·
`panopticus.rs` · `request_engine.rs` · `request_engine_zone_mapper.rs` · `route_sentry.rs` ·
`session_oracle.rs` · `shadowing.rs` · `simulation.rs` (stub) · `strata.rs` · `timewarp.rs`.

These are **real algorithms** (graph traversal, CIDR arithmetic, Welford/linear-regression
statistics, MITRE ATT&CK mapping, etc.) **but are not invoked by the `cntrl.rs` command handlers**,
which run trivial inline approximations instead. Wiring these engines in is the highest-leverage
backend task. See [02](./02-implementation-status.md) §CNTRL and [05](./05-implementation-plan.md).

### 5.4 Monitoring / telemetry (Eklipse family)

The `eklipse/` module is a 6-phase telemetry platform (design docs in `/eklipse/*.md`):

- **Channels:** real SSH polling (`ssh_channel.rs`, russh) + real XML API collection
  (`api_collector.rs`, reqwest), merged by `channel_mux.rs`.
- **Storage:** `MetricStore` / `LogStore` / `AlertStore` with `broadcast` subscriptions;
  `time_series.rs` ring buffers with rollups (raw 4h → 1m 24h → 5m 7d → 1h 90d → 1d 365d).
- **Intelligence (all REAL):** `predictor.rs` (8 scenarios w/ time-to-impact),
  `baseline.rs` (Welford's online mean/variance, 168-bin baselines), `anomaly.rs`
  (linear regression + z-score + IQR + rate-of-change), `correlator.rs` (8 cross-metric patterns),
  `signatures.rs` (10 failure signatures, e.g. PAN-221428).
- **Duplicate subsystems:** `eklipse/omnis/` and `eklipse/omnnis/` are near-identical parallel
  implementations (phased evolution, never consolidated). Both have a real `api_poller.rs`
  **structure** but the poll loop emits placeholder zeros (`// TODO: Execute actual API call`).

### 5.5 Database layer

`database/` coordinates 11 logical SQLite DBs via `DatabaseManager`. `core.rs`, `config.rs`,
`omni.rs`, `base.rs`, `manager.rs`, `mod.rs` have **real migrations**. The peripheral DBs
(`pa_cntrl.rs`, `cisco_cntrl.rs`, `mist_cntrl.rs`, `catalyst_cntrl.rs`, `analysis.rs`,
`automation.rs`, `monitoring.rs`, `infrastructure.rs`) are **stubs** — every `run_migrations`
is a no-op.

### 5.6 Security

- **CSP** enforced per-window (`tauri.conf.json`); `freezePrototype` enabled.
- **Scoped FS** access; `.ssh`, `.gnupg`, `.aws` denied (`capabilities/default.json`).
- **Credential vault:** AES-256-GCM + Argon2 key derivation (`ghost/crypto/vault.rs`,
  `commands/pagen/vault.rs`). Machine-key or master-password modes.
- **Auth hashing:** Argon2id (64 MiB / 3 iterations / 4 lanes), NIST SP 800-63B compliant
  (`commands/auth.rs`).
- **Rate limiting** (governor, 4 tiers) + **account lockout** (`security/`).
- **Release hardening:** LTO, single codegen unit, `panic = abort`, symbol strip, overflow checks.
- **TLS:** rustls everywhere (no native TLS).

---

## 6. Frontend Architecture

### 6.1 IPC pattern

The frontend talks to the backend exclusively via Tauri `invoke()`:

```typescript
// src/lib/api/client.ts
import { invoke } from '@tauri-apps/api/core';
class ApiClient {
  async invoke<T>(command: string, args?) { return invoke<T>(command, args); }
  async get<T>(command: string, args?)  { return this.invoke<T>(command, args); } // ← forwards verbatim
  async post<T>(command: string, args?) { return this.invoke<T>(command, args); }
}
```

`get/post/put/delete` are semantic conveniences; **all four delegate to `invoke(command)`**, passing
the first argument verbatim as the command name. The correct usage is
`apiClient.get('cntrl_get_security_rules', { ... })`.

### 6.2 The routing disconnect (critical)

Many CNTRL pages instead call `apiClient.get('/api/pa/system-info')`. Because `get()` forwards the
string verbatim, this becomes `invoke('/api/pa/system-info')` — a command name containing slashes
that is **not registered** in `lib.rs`'s `invoke_handler!`. There is no HTTP server to satisfy it,
so every such call throws `command /api/pa/... not found` at runtime. This affects ~19 of 21 CNTRL
tools and is the subject of Phase 1 of the implementation plan.

### 6.3 State model

- **Modern:** `src/lib/state/*.svelte.ts` — Svelte 5 runes (`$state`, `$derived`). E.g.
  `pagen.svelte.ts` (connection management), `panorama.svelte.ts`, `settings.svelte.ts`.
- **Legacy:** `src/lib/stores/*.ts` — Svelte 4 writable stores (`connections.ts`, `firesight.ts`,
  `toasts.ts`, `ghost/`). Coexists with runes.

### 6.4 Design system

A vivid, dynamic UI built on:

- **CSS custom properties** on `:root` in `app.css` — neon core palette (cyan/violet/magenta),
  glow intensities, glassmorphism tokens, racing gradients, 4 custom easing curves.
- **20 themes** in `lib/themes/themes.ts` across dark / vibrant / elegant / nature / retro.
- **Animations:** `ambientPulse`, `racingLight`, `statusPulse`, `progressShimmer`, `pulseGlow`.
- **Effects:** glassmorphism panels, neon top-edge accents, scanlines, glow text-shadows,
  neon scrollbars. `prefers-reduced-motion` respected.

See [03-frontend-design-system.md](./03-frontend-design-system.md) for full detail.

---

## 7. Build & Run

| Command | Description |
|---------|-------------|
| `npm install` | Install frontend deps |
| `npm run tauri:dev` | Run desktop app with hot-reload (Vite + Tauri) |
| `npm run tauri:build` | Produce a native installer in `src-tauri/target/release/bundle/` |
| `npm run dev` | Vite dev server only (frontend) — backend IPC unavailable |
| `npm run check` | `svelte-check` type checking |
| `npm run lint` / `lint:fix` | ESLint (zero warnings threshold) |
| `npm run test` | Vitest |
| `npm run validate` | check + lint + test |

**Prerequisites:** Node 18+, Rust (stable), Tauri CLI, Windows MSVC build tools / macOS Xcode CLT.

---

## 8. Where to look next

- **"What works and what doesn't?"** → [02-implementation-status.md](./02-implementation-status.md)
- **"How is the UI built?"** → [03-frontend-design-system.md](./03-frontend-design-system.md)
- **"What does module X do?"** → [04-backend-modules-reference.md](./04-backend-modules-reference.md)
- **"What's the plan to finish it?"** → [05-implementation-plan.md](./05-implementation-plan.md)
