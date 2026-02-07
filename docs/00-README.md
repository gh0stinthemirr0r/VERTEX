# VERTEX Documentation

> **VERTEX — Enterprise Network Analysis Suite**
> Comprehensive diagnostics, monitoring, and management for Palo Alto Networks infrastructure.

This directory contains the engineering documentation for VERTEX, a Tauri 2 / SvelteKit 5 / Rust
desktop application. The documents below were produced from a full-codebase discovery and describe
what exists today, what is stubbed, and the plan to finish the platform.

---

## Reading Order

| # | Document | Audience | Purpose |
|---|----------|----------|---------|
| 00 | **[README.md](./00-README.md)** | Everyone | This index. |
| 01 | **[Architecture Overview](./01-architecture-overview.md)** | All engineers | High-level architecture, tech stack, module map, data flow. Start here. |
| 02 | **[Implementation Status](./02-implementation-status.md)** | PMs, leads, contributors | Per-module / per-tool implementation verdict (FULL / PARTIAL / STUB) with evidence. The single source of truth for "what actually works." |
| 03 | **[Frontend Design System](./03-frontend-design-system.md)** | Frontend engineers | Themes, color system, animations, component organization, state model, IPC patterns. |
| 04 | **[Backend Modules Reference](./04-backend-modules-reference.md)** | Backend engineers | Per-module reference for the Rust backend: purpose, key types, status, file map. |
| 05 | **[Implementation Plan](./05-implementation-plan.md)** | Everyone | The phased roadmap to deliver every remaining service and goal, with concrete tasks. |

---

## Quick Facts

| Metric | Value |
|--------|-------|
| **Stack** | Tauri 2.2 · SvelteKit 5 (Svelte 5 runes) · TypeScript · Rust (2021 edition) |
| **Rust LOC** | ~160,000 (247 files) |
| **Frontend LOC** | ~183,000 Svelte + TypeScript (206 files) |
| **Registered Tauri commands** | ~470 (`invoke_handler!` in `src-tauri/src/lib.rs`) |
| **Themes** | 20 (across dark / vibrant / elegant / nature / retro) |
| **Platforms targeted** | Windows, macOS |

---

## TL;DR — State of the Platform

VERTEX is a **large, genuinely-implemented** application. The Rust backend contains real, working
PAN-OS XML API and Strata Cloud Manager integration, real SSH (russh), real statistical anomaly
detection (Welford's algorithm, linear regression, z-score, IQR), and a complete encrypted
credential vault (AES-256-GCM + Argon2). The frontend has a vivid, polished design system with
glassmorphism, neon racing animations, and 20 themes.

**However**, a discovery audit identified three systemic gaps that prevent large portions of the UI
from functioning against the backend:

1. **Routing disconnect in CNTRL.** ~19 of 21 CNTRL tool frontends call `apiClient.get('/api/pa/...')`
   style paths. The `apiClient` forwards these verbatim as Tauri command names, but no such commands
   exist (and no embedded HTTP server exists). These pages throw "command not found" at runtime.
2. **~19,000 lines of specialized analyzers are dead code.** Sophisticated engines (`blast_radius.rs`,
   `hitmap.rs`, `dominion.rs`, `route_sentry.rs`, `session_oracle.rs`, `timewarp.rs`, etc.) were
   authored but never wired into the `cntrl.rs` command handlers, which instead run trivial inline
   approximations.
3. **10 of 21 Ghost Suite tools are frontend-only.** GhostVault, GhostTopo, GhostFlow, GhostPCAP,
   GhostLog, GhostAuto, GhostIPAM, GhostCert, GhostWake, GhostAPI have full UIs but no registered
   backend commands (the `ghostsuite.ts` API layer even self-documents this).

The [Implementation Plan](./05-implementation-plan.md) sequences the work to close these gaps and
deliver the platform's stated goals.
