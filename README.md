<p align="center">
  <img src="static/icon.png" alt="VERTEX" width="128" height="128" />
</p>

<h1 align="center">VERTEX</h1>

<p align="center">
  <strong>Enterprise Network Analysis Suite</strong><br>
  Native desktop diagnostics, real-time telemetry, policy intelligence, and Panorama operations for Palo Alto Networks infrastructure
</p>

<p align="center">
  <a href="https://github.com/gh0stinthemirr0r/VERTEX/releases"><img alt="Release" src="https://img.shields.io/badge/release-v1.0.0-00e5ff?style=flat-square" /></a>
  <img alt="Platforms" src="https://img.shields.io/badge/platform-Windows%20%7C%20macOS%20%7C%20Linux-7c3aed?style=flat-square" />
  <img alt="Tauri" src="https://img.shields.io/badge/Tauri-2.2-24C8D8?style=flat-square&logo=tauri&logoColor=white" />
  <img alt="SvelteKit" src="https://img.shields.io/badge/Svelte-5-FF3E00?style=flat-square&logo=svelte&logoColor=white" />
  <img alt="Rust" src="https://img.shields.io/badge/Rust-2021-DEA584?style=flat-square&logo=rust&logoColor=white" />
  <img alt="License" src="https://img.shields.io/badge/license-MIT-00ffaa?style=flat-square" />
</p>

<p align="center">
  <a href="#screenshots">Screenshots</a> •
  <a href="#core-platforms">Core Platforms</a> •
  <a href="#architecture">Architecture</a> •
  <a href="#installation">Installation</a> •
  <a href="#testing--verification">Testing</a> •
  <a href="#security">Security</a>
</p>

---

## Overview

**VERTEX** is a native desktop engineering suite built for network and security engineers operating Palo Alto Networks firewalls and Panorama at enterprise scale. It consolidates automated diagnostics, dual-channel live monitoring, fleet-wide policy analysis, encrypted credential management, pure-Rust SSH/SNMP/PCAP engines, and structured reporting into a single Tauri 2 application with zero browser dependency.

### Key Highlights

- **Single Native Binary:** Built on **Tauri 2.2** (Rust 2021) + **SvelteKit 5** (TypeScript, Svelte 5 runes) — no Electron bloat, no background web server required.
- **Verified IPC Contract:** **709 registered Tauri IPC commands** audited automatically via `scripts/check-ipc-contract.py` (zero broken invokes, zero broken routes, zero parameter mismatches).
- **Pure-Rust Networking & Analysis Engines:**
  - SSH client (`russh`) with interactive command execution and tiered diagnostic loops
  - Real SNMPv2c UDP `GET`, `WALK`, system info, and IF-MIB interface polling (`snmp`)
  - Pure-Rust libpcap decoder (LE/BE, Ethernet/SLL/Raw-IP, IPv4/IPv6/ARP/TCP/UDP/ICMP) for packet, flow, endpoint, and IO-graph inspection
  - Real TCP/UDP throughput test client & cancellable sink server (`GhostPerf`)
  - Native PDF, Excel (`.xlsx`), DOCX, and JSON report generation
  - SQLite persistence with schema migrations and encrypted credential vault (`AES-256-GCM` + `Argon2`)
- **Security Hardened by Default:** Strict CSP, prototype freezing, scoped filesystem permissions denying `~/.ssh`, `~/.gnupg`, and `~/.aws`, `rustls` TLS, and hardened release profile (`lto`, `codegen-units = 1`, `panic = "abort"`, symbol stripping, overflow checks).

---

## Screenshots

<p align="center">
  <img src="docs/screenshots/dashboard.png" alt="VERTEX Command Center Dashboard" width="100%" />
  <br><em>VERTEX Command Center — unified launchpad, Panorama status, and quick access across all platforms</em>
</p>

<table>
  <tr>
    <td width="50%" align="center">
      <img src="docs/screenshots/taceng.png" alt="Tactical Engineer (PA-DIAG)" width="100%" />
      <br><strong>TacEng / PA-DIAG</strong> — 8-tier health radar & live findings
    </td>
    <td width="50%" align="center">
      <img src="docs/screenshots/eklipse-firesight.png" alt="Eklipse Firesight Monitor" width="100%" />
      <br><strong>Eklipse Firesight</strong> — live firewall telemetry & alerts
    </td>
  </tr>
  <tr>
    <td width="50%" align="center">
      <img src="docs/screenshots/omnis.png" alt="Omnis Predictive Intelligence" width="100%" />
      <br><strong>Omnis</strong> — dual-channel predictive firewall monitoring
    </td>
    <td width="50%" align="center">
      <img src="docs/screenshots/cntrl-hub.png" alt="CNTRL Operations Suite" width="100%" />
      <br><strong>CNTRL Platform</strong> — fleet, policy & governance hub
    </td>
  </tr>
  <tr>
    <td width="50%" align="center">
      <img src="docs/screenshots/ghost-suite.png" alt="Ghost Suite Toolkit" width="100%" />
      <br><strong>Ghost Suite</strong> — integrated network administration tools
    </td>
    <td width="50%" align="center">
      <img src="docs/screenshots/zone-mapr.png" alt="Zone Mapr" width="100%" />
      <br><strong>Zone Mapr</strong> — IP-to-security-zone intelligence engine
    </td>
  </tr>
  <tr>
    <td width="50%" align="center">
      <img src="docs/screenshots/pa-gen.png" alt="Connection Matrix (PA-GEN)" width="100%" />
      <br><strong>Connection Matrix (PA-GEN)</strong> — API key generator & vault
    </td>
    <td width="50%" align="center">
      <img src="docs/screenshots/utilities.png" alt="Utilities Hub" width="100%" />
      <br><strong>Utilities</strong> — RSAT Vision, USB Repair, EV Trackr & Ghostxfer
    </td>
  </tr>
</table>

---

## Core Platforms

### Eklipse — Real-Time Firewall Intelligence Monitor
Dual-channel (PAN-OS XML API + SSH) telemetry and monitoring with multi-device support:
- CPU, memory, session table, packet buffer, interface, HA, GlobalProtect, VPN, and threat monitoring
- Scenario presets: General Health, HA Failover Watch, Session Exhaustion, CPU Stress, Threat Investigation
- Fast / slow / identity polling loops with attachable `SshChannel` execution and live log stream
- Threshold-based alerting (`info`, `warning`, `critical`, `emergency`) and predictive trend warnings

### Omnis — Predictive Firewall Intelligence
Always-on predictive analytics surface combining SSH command execution and live `reqwest` PAN-OS XML API polling:
- Baseline deviation detection and early warning indicators
- Managed firewall selection via Panorama fleet integration or GhostSSH sessions

### TacEng / PA-DIAG — Automated Diagnostics
46 diagnostic buckets across 8 tiers paired with 115+ automated troubleshooting scenarios:
- Automated health scoring (`Grade A–F`) across all 8 diagnostic tiers
- Real-time execution streaming (`BucketStarted`, `BucketCompleted`, `FindingDetected`, `HealthScoreUpdated`)
- Cancellation-safe scenario runner with `Static`, `Parameterized`, and `Dynamic` command modes
- Exportable **PDF**, **Excel (`.xlsx`)**, **DOCX**, and **JSON** reports via the native Rust `ReportEngine`

### CNTRL — Enterprise Firewall Operations Suite
Centralized Panorama and PAN-OS command-and-control platform organized across 7 operational categories (with 21+ integrated workflows and deep sub-views):

| Category | Modules |
|----------|---------|
| **Fleet & Discovery** | Fleet Overview, Panorama Dashboard, Panorama Inventory, Health Monitor |
| **Policy Management** | Policy Browser, Policy Forge, Policy Hygiene, Policy Density, Policy Enumeration |
| **Impact & Analysis** | Blast Radius, Hitmap 360, Overlap Analysis, Route Sentry, Session Oracle |
| **Operations & Versioning** | Panorama Timewarp (config snapshots, diff, replay, rollback), PAN-OS Lifecycle |
| **Governance & Changes** | Dominion (compliance posture), Request Engine (Excel-backed change workflows) |
| **Simulation & Search** | Phantom (policy simulator), Specter (object search & impact analysis) |
| **Logging & Telemetry** | Logr (traffic/threat/system log analysis), Syslog collector, Config History, Identity, Routing |

### Ghost Suite — Network Administration Toolkit
19 integrated tools in the hub alongside Explorer and Ghostxfer (21 total operations tools):

| Tool | Description |
|------|-------------|
| **GhostDNS** | DNS lookups, reverse resolution, propagation checks, and DNSSEC validation |
| **GhostSNMP** | Real SNMPv2c UDP `GET`, `WALK`, `system_info`, and IF-MIB `poll_interfaces` |
| **GhostProbe** | Connectivity probing, banner grabbing, OS traceroute, and ping with TCP fallback |
| **GhostMap** | Network scanning and host discovery |
| **GhostPerf** | TCP/UDP bandwidth testing client with cancellable sink server |
| **Layers** | Parameterized OSI layer diagnostics and targeted checks |
| **Surveyor** | Port scanning and service detection |
| **GhostSSH** | Pure-Rust SSH terminal manager with Panorama device integration & PAN-OS command library |
| **GhostVault** | `AES-256-GCM` + `Argon2` encrypted credential and secrets store |
| **GhostTopo** | Interactive D3 force-directed network topology mapping |
| **GhostFlow** | NetFlow/sFlow traffic analysis |
| **GhostPCAP** | Pure-Rust libpcap decoder (packets, hex dumps, flows, endpoints, protocol stats, IO graphs) |
| **GhostLog** | Log aggregation, filtering, and inspection |
| **GhostAuto** | Network automation engine |
| **GhostIPAM** | IP address management and subnet tracking |
| **GhostCert** | Certificate import, expiry tracking, and TLS cipher suite analysis |
| **GhostWake** | Wake-on-LAN remote power management |
| **GhostCalc** | Subnetting, VLSM, and bandwidth calculator |
| **GhostAPI** | API request testing and inspection tool |
| **Explorer** | Local file browser and manager |
| **Ghostxfer** | SFTP, SCP, FTP (`suppaftp`), and local secure file transfer |

### Zone Mapr, Tech Analyzer, PA-GEN & Utilities
- **Zone Mapr:** IP-to-security-zone lookup engine, bulk lookup, zone browser, analytics, and subnet calculator
- **Tech Analyzer:** Deep parsing and cross-session comparison of PAN-OS tech support bundles (`.tgz`)
- **Connection Matrix (PA-GEN):** Firewall & Panorama API key generator, TOFU/Strict/Insecure TLS modes, and encrypted connection vault
- **Utilities:** **RSAT Vision** (Remote Server Administration dashboard), **Ghost USB Repair**, **EV Trackr** (support ticket tracking), and **Ghostxfer**

---

## Architecture

```text
VERTEX/
├── src/                        # SvelteKit 5 Frontend (TypeScript + Tailwind CSS 3.4)
│   ├── routes/                 # Page routes for Dashboard, Eklipse, Omnis, TacEng, CNTRL, Ghost Suite, etc.
│   ├── lib/
│   │   ├── api/                # Typed Tauri IPC clients & CNTRL camelCase router
│   │   ├── components/         # Atomic design components (atoms / molecules / organisms / templates)
│   │   ├── state/              # Svelte 5 rune state modules ($state, $derived)
│   │   ├── services/           # Frontend services (config validation via Zod v4, keyboard shortcuts)
│   │   ├── stores/             # Shared reactive stores
│   │   ├── types/              # TypeScript domain types
│   │   └── utils/              # Shared utilities
│   └── tests/                  # Vitest unit & IPC-router contract tests
├── src-tauri/                  # Tauri 2.2 Backend (Rust 2021)
│   ├── src/
│   │   ├── commands/           # Tauri IPC handlers (cntrl, health, identity, report, routing, scenario, session)
│   │   ├── pa/                 # PAN-OS / Panorama API, Timewarp, Specter, Phantom, Blast Radius, Request Engine
│   │   ├── pa_diag/            # Diagnostic engine, 46 buckets, SSH executor, analyzer v2
│   │   ├── eklipse/            # Firesight loop, Omnnis poller, baseline engine, syntax highlighter
│   │   ├── ghost/              # GhostSSH, serial, crypto, SQLite history & snippets
│   │   ├── ghostsuite/         # DNS, SNMP, PCAP, Perf, Probe, Cert, IPAM, Log, Wake, API, Vault, Layers
│   │   ├── zone_mapr/          # Security zone lookup & mapping engine
│   │   ├── database/           # SQLite migrations & domain repositories
│   │   ├── analysis/           # Finding correlation & insight engine
│   │   ├── reporting/          # PDF, Excel (.xlsx), DOCX, JSON generators
│   │   ├── security/           # Rate limiting & lockout protection
│   │   └── utilities/          # RSAT Vision, USB Repair, EV Trackr, Ghostxfer (SFTP/SCP/FTP)
│   ├── capabilities/           # Scoped Tauri 2 permission manifests
│   ├── tests/                  # End-to-end Rust remediation & integration test suite
│   ├── tauri.conf.json         # App configuration, windowing & CSP policy
│   └── Cargo.toml              # Rust dependencies & hardened release profile
├── scripts/
│   ├── check-ipc-contract.py   # Static verifier for frontend invoke ↔ Rust command signatures
│   └── check-no-private-data.py# Privacy & org-identifier scanner
├── docs/
│   └── screenshots/            # Real rendered UI screenshots
├── eklipse/                    # Eklipse architecture & design specifications
└── clicommands/                # PAN-OS CLI reference documentation
```

---

## Tech Stack

| Layer | Technology |
|-------|-----------|
| **Desktop Runtime** | Tauri 2.2 |
| **Frontend** | SvelteKit 5, Svelte 5 Runes, TypeScript, Tailwind CSS 3.4 |
| **Backend** | Rust (2021 edition), Tokio async runtime |
| **Visualization & Icons** | D3.js (`force`, `drag`, `zoom`), Lucide |
| **SSH / Networking** | `russh`, `reqwest` (`rustls-tls`), `hickory-resolver`, `snmp`, `surge-ping`, `suppaftp` |
| **Persistence** | SQLx (`sqlite`, `runtime-tokio-rustls`) |
| **Cryptography** | AES-256-GCM, Argon2, SHA-256, `zeroize`, `secrecy` |
| **Reporting & Office** | `genpdf`, `rust_xlsxwriter`, `calamine`, `umya-spreadsheet`, `zip` |
| **Validation** | Zod 4 (frontend), `serde` / `serde_json` (backend) |

---

## Installation

### Option 1: Download Pre-Built Release

Download the latest compiled Windows binary or installer from [**GitHub Releases**](https://github.com/gh0stinthemirr0r/VERTEX/releases):

- **`.msi`** — Windows Installer package
- **`-setup.exe`** — NSIS Windows setup executable
- **`VERTEX-1.0.0-windows-x64-portable.zip`** — Standalone portable executable (`VERTEX.exe`)
- **`SHA256SUMS.txt`** — Checksums to verify download integrity

### Option 2: Build From Source

#### Prerequisites

- **Node.js** 18+ and `npm`
- **Rust** stable toolchain via [rustup](https://rustup.rs/)
- **Windows:** Visual Studio C++ Build Tools (Desktop development with C++) & WebView2 runtime
- **macOS:** Xcode Command Line Tools (`xcode-select --install`)
- **Linux (Debian/Ubuntu):**
  ```bash
  sudo apt-get update
  sudo apt-get install -y libgtk-3-dev libwebkit2gtk-4.1-dev libayatana-appindicator3-dev librsvg2-dev libudev-dev
  ```

#### Clone, Run & Build

```bash
git clone https://github.com/gh0stinthemirr0r/VERTEX.git
cd VERTEX
npm install

# Run full desktop app in development mode (hot-reload)
npm run tauri:dev

# Compile optimized production binary & native installers
npm run tauri:build
```

Compiled installers are output to `src-tauri/target/release/bundle/`.

---

## Testing & Verification

| Check | Command | Coverage |
|-------|---------|----------|
| **Rust Unit & Integration Tests** | `cargo test --manifest-path src-tauri/Cargo.toml --no-fail-fast` | 211 tests (lib + integration suite including real UDP SNMPv2c responder, TCP/UDP throughput server, libpcap decoder, PDF/XLSX generators, SQLite migrations) |
| **Frontend Unit & Router Tests** | `npm run test` | 102 Vitest tests across 8 files (IPC router, Ghost Suite bindings, health, client, Zod config) |
| **IPC Contract Audit** | `python scripts/check-ipc-contract.py` | Verifies all 709 registered commands & `camelCase` parameter contracts |
| **Private Data Scanner** | `python scripts/check-no-private-data.py` | Scans `src/`, `src-tauri/src/`, `docs/`, and `eklipse/` for org identifiers, private hosts, personal emails, and non-RFC5737 public IPs |
| **Frontend Production Build** | `npm run build` | Static SvelteKit production bundle into `build/` |
| **Full Validation Pipeline** | `npm run validate` | Runs IPC check, privacy scan, type check, lint, and Vitest |

---

## Security

VERTEX is designed for sensitive network infrastructure environments:

- **Strict Content Security Policy (CSP)** enforced across windows with `freezePrototype: true`
- **Scoped Tauri 2 Capabilities** — filesystem access restricted to `$APPDATA`, `$APPCONFIG`, `$APPLOCALDATA`, `$RESOURCE`, and `$TEMP`
- **Explicit Credential Denylists** — reads to `$HOME/.ssh/**`, `$HOME/.gnupg/**`, and `$HOME/.aws/**` are denied at the runtime boundary
- **Local Encrypted Vault** — GhostVault stores credentials with `AES-256-GCM` authenticated encryption and `Argon2` key derivation
- **TLS Everywhere** — `reqwest` uses pure-Rust `rustls` (no OpenSSL dependency)
- **Authentication Hardening** — built-in rate limiting (`governor`) and lockout protection
- **Zero Shipped Internal Data** — automated privacy scanner runs in CI and local validation; no pre-seeded production databases are bundled into installers
- **Hardened Release Profile** — LTO, single codegen unit, `panic = "abort"`, symbol stripping, and `overflow-checks = true`

---

## Contributing

1. Fork the repository
2. Create a feature branch (`git checkout -b feature/my-feature`)
3. Run verification checks before opening a PR:
   - `python scripts/check-ipc-contract.py`
   - `python scripts/check-no-private-data.py`
   - `npm run test`
   - `cargo test --manifest-path src-tauri/Cargo.toml --no-fail-fast`
4. Open a Pull Request describing your changes and test coverage

---

## License

Licensed under the [MIT License](LICENSE). Copyright (c) 2026 Aaron Stovall.

---

<p align="center">
  <strong>Author:</strong> <a href="https://github.com/gh0stinthemirr0r">Aaron Stovall</a> • Built with Tauri 2 + SvelteKit 5 + Rust
</p>
