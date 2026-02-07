# 06 — Remediation Action Items

Independent deep-dive audit of VERTEX (2026-07-30). This document supersedes the optimistic
"Phase N complete" claims in [05-implementation-plan.md](./05-implementation-plan.md) where they
conflict with observed evidence.

**Method.** Every claim below was derived mechanically, not by reading prose:

1. Extracted all 663 `#[tauri::command]` functions from `src-tauri/src/**/*.rs`.
2. Extracted the 632 entries actually inside `tauri::generate_handler![…]` in `src-tauri/src/lib.rs`.
3. Extracted all 455 command names passed to `invoke()` anywhere in `src/`.
4. Extracted all 111 REST-style `/api/...` paths used by the frontend and resolved each one through
   the routing adapter's real matching logic (`src/lib/api/cntrl-router.ts`): 62 exact routes,
   7 `:id`-segment regex patterns, and 3 derived defaults.
5. Cross-checked every command the router targets against the registered set.

**Headline numbers**

| Metric | At audit | Now |
|---|---:|---:|
| `#[tauri::command]` functions defined | 663 | 683 |
| Registered in `generate_handler!` | 632 | 669 |
| **Live frontend `invoke()` with no backing command** | **19** | **0** |
| Frontend `/api/` paths unmapped by the router | 44 | 21 |
| Dead backend — compiled but unregistered | 31* | 2 |
| Orphaned source — never compiled at all | — | 12 |

\* The original 31 conflated two very different things. 12 of them were in
`eklipse/omnis/`, a tree the crate never declares as a module, so rustc never compiled it — that
is abandoned source, not a wiring bug. See A5.3.

**Verification.** `scripts/check-ipc-contract.py` (wired into `npm run validate` as
`npm run check:ipc`) reproduces every number above from source in about a second, with no build
and no hardware. It reports `PASS` when every frontend call and every router target resolves to a
registered command — which it now does.

**Good news first.** The routing adapter is sound: all 50 commands it targets are registered. The
Phase 1 work is real. The remaining breakage is (a) argument/shape contracts, (b) command-name
drift, (c) pages that never hydrate, and (d) whole features never ported from CNTRL.

---

## Legend

☐ not started · ◐ in progress · ☑ done · ⊘ won't fix / superseded

---

## Tier 0 — Environment & build health

### ☑ A0.1 — `cargo check` fails on a missing system dependency
`serialport = "4.5"` (`src-tauri/Cargo.toml:149`) pulls `libudev-sys`, whose build script requires
`libudev.pc`. This machine has `libudev.so.1` but **not** the `-dev` package, so the build script
panics before any VERTEX code is compiled.

**Impact:** nobody can build the Rust side on a clean Linux box without an undocumented apt install.

Confirmed by a whole-filesystem search: there is **no `libudev.pc` anywhere** on this machine.
`pkg-config` is present (`/usr/bin/pkg-config`) and only the runtime library exists
(`libudev.so.1`, `libudev.so.1.7.12`) — no `libudev.so` symlink, no `/usr/include/libudev.h`.

**Fix (choose one):**
- Document the prerequisite: `sudo apt install libudev-dev pkg-config`, or
- Gate `serialport` behind a Cargo feature so Linux CI can build without it.

> **The `libudev.pc` shim used during this audit was not a build fix.** It satisfies
> `libudev-sys`'s build script, which is enough for `cargo check` (and for `cargo build --lib`,
> since an `.rlib` is an archive and never invokes the linker) — but not for producing a binary.

**RESOLVED.** `libudev-dev` was installed. Verified end to end with no shim on `PKG_CONFIG_PATH`:

```
pkg-config --modversion libudev   → 259
cargo build --bin VERTEX          → EXIT=0
file  target/debug/VERTEX         → ELF 64-bit LSB pie executable, x86-64
ldd   target/debug/VERTEX         → libudev.so.1 => /usr/lib/x86_64-linux-gnu/libudev.so.1
```

Keep `sudo apt install libudev-dev pkg-config` in the Linux setup docs — a clean box still needs it.

---

## Tier 1 — The two broken log dashboards (user-reported)

Both dashboards are broken, for **different** reasons. Both are cheap to fix.

### ☑ A1.1 — Syslog: `/api/logs/query` sends a body the command cannot accept
`src/routes/cntrl/syslog/+page.svelte:296` POSTs
`{logType, deviceGroup, timeWindowHours, limit, queryFilter}`.

The router maps `/api/logs/query → cntrl_search_traffic_logs` with **no `argMapper`**
(`cntrl-router.ts:200`), so it passes only `{connection_id}`.

But `cntrl_search_traffic_logs` (`src-tauri/src/commands/cntrl.rs:1513`) declares
`query: String` — **required, not `Option`**. Tauri fails argument deserialization and the page
lands in its `catch`, showing "Failed to load logs".

Secondary defect: even if it did resolve, the route is hardwired to *traffic* logs, so the
`logType` selector (threat / system / url / wildfire) silently does nothing.

**Fix:** add an `argMapper` that maps `queryFilter → query` (defaulting to `''`) and `limit`, and
dispatch on `logType` to `cntrl_search_traffic_logs` / `cntrl_search_threat_logs` /
`cntrl_search_system_logs`. Make `query` an `Option<String>` in all three commands.

### ☑ A1.2 — Logr: rules & flows normalizers return the wrong container type
`src/routes/cntrl/logr/+page.svelte:460-461` expects arrays (`RuleResponse[]`, `FlowResponse[]`).
The router's normalizers (`cntrl-router.ts:203,207`) return `{rules: […]}` and `{flows: […]}` —
objects. Even on success the tables bind to a non-array and render nothing.

**Fix:** return the bare array.

### ☑ A1.3 — Logr: rules & flows hit the same missing-`query` failure as A1.1
`/api/logr/rules → cntrl_search_threat_logs` and `/api/logr/flows → cntrl_search_traffic_logs`,
both passed only `{connection_id}`. Same required-`query` deserialization failure. Because
`loadData()` wraps all three calls in one `Promise.all`, the whole page drops into
`errorMessage = "Failed to load data: …"`.

**Fix:** same as A1.1 — make `query` optional and supply a default.

### ☑ A1.4 — Logr: shape mismatch between threat-log response and the rules normalizer
`cntrl_search_traffic_logs` returns a bare `Value::Array`, but `cntrl_search_threat_logs`
(`cntrl.rs:1541`) returns `{query, logs}`. The `/api/logr/rules` normalizer tests
`Array.isArray(raw)`, which is always false for the object form, so rules would be empty even
after A1.3 is fixed.

**Fix:** make the two commands return consistently (prefer the bare array), or unwrap `.logs` in
the normalizer.

### ☑ A1.5 — Logr: live log tail always reports "no new logs"
`cntrl_logr_logs_live` (`cntrl.rs:1731`) returns `{logs, count}`. The page
(`logr/+page.svelte:653`) expects `LiveLogEntry[]` and tests `newLogs.length`, which is `undefined`
on an object — so the live view never appends. There is no normalizer on that route
(`cntrl-router.ts:222`).

**Fix:** add a normalizer unwrapping `.logs`.

### ☑ A1.6 — Logr: `limit` query param is dropped
The page requests `?limit=500`; `resolve()` (`cntrl-router.ts:381-386`) only forwards
`deviceGroup`, `rulebase`, and `location`. The backend therefore always returns its default of 100.

**Fix:** forward `limit` (and `log_type`) in `baseArgs`.

---

## Tier 2 — TacENG (user-reported)

### ☑ A2.1 — The TacENG dashboard never loads any data
`src/routes/taceng/+page.svelte:25` is the entire lifecycle:

```js
onMount(() => {
    setTimeout(() => pageReady = true, 100);
});
```

It renders `sessionState`, `healthState`, `findingsState`, and `diagnosticsState` — all of which
are plain in-memory rune stores (`src/lib/state/*.svelte.ts`) containing **zero** `invoke()` calls.
Nothing populates them except `StartSessionModal`, `DiagnosticGrid`, `BucketDetailModal`, and
`/diagnostics`. Navigating straight to `/taceng` therefore always shows 0 sessions, 0 findings,
and a 0% health score.

**Fix:** hydrate on mount from the already-registered commands `list_sessions`, `get_findings`,
and `get_session`. This is a ~30-line change and is the single highest-visibility fix in this
document.

### ☐ A2.2 — TacENG's backend engine was never ported from CNTRL
CNTRL ships a complete TacENG backend that VERTEX does not have at all:

```
CNTRL_LATEST/src-tauri/src/pa/taceng/     30,661 LOC
├── commands.rs              3,827   15 diagnostic buckets
├── reporter.rs              3,936
├── analyzer.rs              1,811
├── models.rs                1,799
├── parser.rs                1,404
├── session.rs               1,274
└── scenarios/registry.rs   13,816   ← the scenario catalog
```

`find src-tauri/src -ipath "*taceng*"` in VERTEX returns nothing. VERTEX's nearest equivalent,
`core/scenario/engine.rs`, is 5,647 LOC against CNTRL's 13,816-line registry — roughly **8,000
lines of scenario coverage were not carried over**.

`CNTRL_LATEST/taceng.md` is the design doc for this module (PA-7080/PA-5000 chassis diagnostics,
GlobalProtect deep-dive, real-time anomaly correlation).

**Fix:** port `pa/taceng/` as a module and register its command surface. This is the largest
single item in this document and should be scoped as its own project.

### ◐ A2.3 — The entire `session:*` / `scenario:*` event contract is never emitted
`src/lib/api/events.ts` exports 11 listeners. Cross-checking every `emit()` / `emit_all()` call in
the Rust tree shows the backend emits only:

```
command-result   ghost-serial-disconnected   ghost-serial-output
ghost-ssh-output ghost-ssh-disconnected      system-lock   system-unlock
```

None of `session:connected`, `session:bucket_started`, `session:bucket_completed`,
`session:command_executed`, `session:finding_detected`, `session:health_score_updated`,
`session:completed`, `session:failed`, `session:cancelled`, `scenario:progress`, or
`scenario:step` is ever emitted.

**Impact:** every live/streaming update in the diagnostics and scenario UIs is dead. Progress bars,
the live findings feed, and health-score updates can only ever change via an explicit refetch.
This is why the diagnostics surfaces feel inert even when a session is genuinely running.

**Workaround applied:** A2.1 gives TacENG a 15-second poll so it stays current. The event
subscriptions are wired alongside it, so the dashboard becomes live for free once emitters land.

**Resolution (session events — done).** The plumbing already existed and was one line from working.
`core/session/manager.rs` defines a `SessionEvent` enum whose nine variants map **1:1** onto the
TypeScript contract, and `Session` already sends six of them over an mpsc channel during real
operation (`Connected`, `CommandExecuted`, `FindingDetected`, `SessionCancelled`,
`SessionCompleted`, `SessionFailed`). The consumer spawned in `commands/session.rs::connect` simply
logged each event with `tracing::debug!` and dropped it — the events never reached the webview.

Added `session_event_to_ipc()` mapping each variant to its `(event name, payload)` pair and changed
the consumer to `app.emit(...)`. `connect` now takes a `tauri::AppHandle`. Every payload also
carries `session_id` so multi-session frontends can attribute events; this is additive and the
declared TS interfaces ignore it.

The two payload-key asymmetries in the contract are preserved deliberately:
`session:health_score_updated` uses `score`, while `session:completed` uses `health_score`.

Three variants (`BucketStarted`, `BucketCompleted`, `HealthScoreUpdated`) are defined and now
forwarded, but nothing in `manager.rs` currently sends them — bucket progress and incremental
health scoring still need producers.

### ☐ A2.4 — `run_scenario` never executes anything
Scenario events cannot be emitted because there is no execution loop to emit from.
`commands/scenario.rs::run_scenario` (lines 70-92) looks up the scenario, constructs a
`ScenarioExecution`, inserts it into a map, and returns the id. **It never runs a single step.**

Consequences: `get_execution` polling reports the same zero-progress record forever, and
`scenario:progress` / `scenario:step` have no producer by construction. The 115+ scenario catalog
in `core/scenario/engine.rs` (5,647 LOC) is not reachable through this command.

**Fix:** implement the execution loop — drive `scenario.diagnostic_steps` over the session's SSH
connection, update the `ScenarioExecution` record as steps complete, and emit `scenario:step` and
`scenario:progress` per the `events.ts` contract. This is a prerequisite for the scenario half of
A2.3 and should be sized alongside A2.2.

---

## Tier 3 — Ghost Suite command-name drift

19 live `invoke()` calls have no backing command. Most are **renames**, not missing features —
`src/lib/api/ghostsuite.ts` drifted from the Rust names. Cheap, high-yield fixes.

### ☑ A3.1 — Rename-only mismatches (7)

| Frontend calls | Actual registered command |
|---|---|
| `ghostapi_send_request` | `ghostapi_execute_request` |
| `ghostcalc_calculate_subnet` | `ghostcalc_subnet` |
| `ghostcert_get_expiring` | `ghostcert_get_expiring_certificates` |
| `ghostcert_scan_host` | `ghostcert_quick_scan` |
| `ghostipam_create_ip` | `ghostipam_create_ip_address` |
| `ghostipam_delete_ip` | `ghostipam_delete_ip_address` |
| `ghostipam_find_next_ip` | `ghostipam_find_next_available_ip` |

### ☑ A3.2 — GhostIPAM has no read side (6 genuinely missing commands)
`ghostipam_list_subnets`, `_list_vlans`, `_list_ips`, `_list_devices`, `_list_racks`,
`_list_locations` are all called by the frontend and none exist. The module registers only
`create_*` / `delete_*` plus `get_stats` and `get_subnet_tree`. **GhostIPAM can write records but
cannot display them** — the page is permanently empty.

**Fix:** implement the six list commands in `src-tauri/src/ghostsuite/ghostipam.rs`.

### ☑ A3.3 — Other genuinely missing commands (2)
- `ghostlog_stop_inputs` — `ghostlog_start_inputs` exists; there is no way to stop collection.
- `ghostauto_test_device_connection` — no equivalent.

### ☑ A3.4 — HA lifecycle actions have no backend (4)
`src/lib/stores/lifecycle.ts` calls `make_firewall_active`, `suspend_ha_device`,
`resume_ha_device`, and `trigger_ha_failover`. Only `cntrl_ha_failover` exists.
The corresponding `/api/pa/ha/{failover,make-active,resume,suspend}` paths are also unmapped by
the router.

Compounding this, the store passed its arguments as `{ body: { panoramaConnectionId, serial } }` —
a nested bag no Tauri command could ever deserialize. Even the one command that existed
(`cntrl_ha_failover`, which takes `connection_id` + `device_serial`) would have failed.

**Resolution.** `PaloAltoClient` already implemented all four operations
(`pa/paloalto.rs:537-562`) — `suspend_ha_device`, `resume_ha_device`, `trigger_ha_failover`, and
`make_firewall_active`. They were simply never exposed. Added `cntrl_ha_suspend`,
`cntrl_ha_resume`, and `cntrl_ha_make_active`, registered all three, repointed the store at the
real command names with flat args, and mapped the four `/api/pa/ha/*` REST paths for the
non-Tauri fallback branch.

Worth knowing operationally: PAN-OS has no direct "become active" request. `make_firewall_active`
resolves the device's HA peer and suspends *that*, which promotes the target.

Correction found during compilation: `cntrl_ha_suspend` and `cntrl_ha_resume` **already existed**
in `cntrl.rs` (lines 2298 and 2311) — they were simply absent from `generate_handler!`, which is
why the audit classified them as missing. Only `cntrl_ha_make_active` was genuinely new. This is
the same "defined but never registered" pattern as A5.2/A5.3.

---

## Tier 4 — Router coverage gaps

49 of the 111 `/api/` paths the frontend uses are unmapped. `executeRestCall` returns `null` for
these (`cntrl-router.ts:440-445`), so pages render empty states rather than crashing — but the
features are inert.

### ☐ A4.1 — Policy Forge transformation sets (14 paths, entirely unmapped)
`/api/pa/policy-forge/transformation-sets/**` — create, diff, execute, export, merge, rollback,
simulate, split, validate, import. This is the single largest unmapped surface and has no backend
at all. Policy Forge's *write* primitives (create/update/delete/move/clone rules) are real; the
transformation-set workflow layered on top is not.

### ◐ A4.2 — Timewarp: 11 of 14 paths unmapped
Mapped: `snapshots`, `snapshots/create`, `health-trend`, `schedules`.
Unmapped: `compare/:a/:b`, `drift/:id`, `replay`, `rollback/plan`, `rollback/:id/execute`,
`snapshots/:id`, `/annotations`, `/export`, `/lock`, `/set-baseline`.
`pa/timewarp.rs` (2,636 LOC) implements SHA-256 snapshotting and diffing — most of this is a
wiring job, not new logic.

### ☑ A4.3 — Session Oracle: filter CRUD and drift acknowledgement unmapped
`filters/:id`, `drifts/:id/acknowledge`.

### ◐ A4.4 — Miscellaneous unmapped paths
`/api/pa/nat-enumeration/enumerate`, `/api/pa/hitmap-360/rule/:uuid`,
`/api/pa/health/device/:serial`, `/api/connections/**`, `/api/user/connections/**`,
`/api/a-account/credential/**`, `/api/cisco/baseline`.

### ☑ A4.5 — Three routes are silently stubbed to return `[]`
`/api/pa/users`, `/api/pa/users-from-rules`, and `/api/pa/user-id/entries` all map to
`cntrl_get_zones` with `normalizer: () => []` (`cntrl-router.ts:233-235`). They fire a pointless
zone fetch and discard it. Any User-ID feature is non-functional and *looks* functional.

**Fix:** move these to `DERIVED_DEFAULTS` (no wasted call) and track real User-ID support
separately.

---

## Tier 5 — Dead code and unregistered backends

### ☐ A5.1 — `src/lib/api/cntrl.ts` is 87 KB of dead code
Nothing imports it. It accounts for **47 of the 69** missing-command hits and makes the codebase
look far more broken than it is. All 22 CNTRL pages go through `apiClient` + the router instead.

**Fix:** delete it (or move to `docs/attic/`). This is the cheapest single cleanup available.

### ☑ A5.2 — Eklipse: 17 commands defined, never registered
All of `eklipse/commands.rs` — `eklipse_ssh_connect`, `_ssh_execute`, `_ssh_list_devices`,
`_ssh_queue_command`, `_set_scenario`, `_get_scenarios`, `_apply_scenario`, … — plus
`syntax_highlighter.rs`'s `highlight_panos_output` and `get_highlight_styles`.
The frontend only ever calls 7 `eklipse_*` commands, all of which *are* registered, so nothing is
visibly broken — but the entire Eklipse SSH and scenario surface is unreachable.

### ☑ A5.4 — `parking_lot` guards held across `.await` in the Eklipse SSH channel
Surfaced while registering A5.2: `eklipse_ssh_disconnect` would not compile as a Tauri command —
*"future returned by `eklipse_ssh_disconnect` is not `Send`"*. The cause is a real concurrency
bug, and the registration failure was only its symptom.

Two sites in `eklipse/ssh_channel.rs` wrote:

```rust
if let Some(conn) = self.connection.write().take() {
    conn.close().await?;          // guard STILL HELD here
}
```

In Rust 2021 the temporary `RwLockWriteGuard` produced by `.write()` lives for the entire `if let`
body, so the lock is held across the `.await`. `parking_lot` guards are not await-safe: the task
can be suspended and resumed on a different thread while holding the lock, which both makes the
future non-`Send` and risks deadlocking any other task contending for that lock.

Fixed at `ssh_channel.rs::disconnect` (line ~348) and `::remove_channel` (line ~700) by binding
the removed value to a local so the guard drops before the await:

```rust
let conn = self.connection.write().take();
if let Some(conn) = conn {
    conn.close().await?;
}
```

A scan of the rest of the tree found no other instances. The one superficially similar site,
`ghost/commands/serial_commands.rs:333`, uses `tokio::sync::RwLock` (`.write().await`), which *is*
await-safe and is fine.

**Worth noting as a pattern:** `parking_lot` is used widely in this codebase for its speed, and it
is the correct choice for short synchronous critical sections. But any `.await` inside a guard's
scope is a latent deadlock. This is a good candidate for a Clippy lint —
`clippy::await_holding_lock` catches exactly this and is currently not enabled.

### ☑ A5.5 — The PAN-OS syntax highlighter panicked on every call
Found by enabling Clippy (see A5.4) and reading its *pre-existing* errors, not from my changes.

`eklipse/syntax_highlighter.rs` built this at the end of `highlight_line_html`:

```rust
let number_re_safe = Regex::new(r"(?<![>\d])(\d+(?:\.\d+)?)(?![<\d/])").unwrap();
```

Rust's `regex` crate **does not support look-around**. `Regex::new` therefore returned `Err`, and
the `.unwrap()` panicked on every call that reached this line. This is not a lint nit; it is a
guaranteed crash on a code path with no fallback.

Precisely: the two early-return branches above it (separator lines, and lines classified as
headers) return before this point, so those inputs survived. Everything else — i.e. essentially all
real CLI output — panicked. Measured against the module's own test suite, **7 of 7 pre-existing
tests failed on the original code**, 5 of them with this panic.

**Why it went unnoticed:** nothing reachable called it. `highlight_line_html` is only reached via
`highlight_html`, which is only used by `eklipse_highlight_output` and `eklipse_ssh_execute` — both
of which were unregistered (A5.2). The bug was dormant behind dead code.

**This nearly shipped as a live crash.** Registering the Eklipse commands in A5.4 made both
callers reachable for the first time, which would have turned a dormant panic into a crash on
first use. Caught before that landed.

**Fix.** Replaced with `highlight_numbers_outside_markup()`, which expresses the same intent
without look-around: it walks the string, passes every `<span>…</span>` block and bare tag through
verbatim, and applies number highlighting only to the plain text between them. Three regression
tests cover the panic, non-nesting inside existing spans, and digits inside tag attributes.

**Test evidence** (`cargo test --lib eklipse::syntax_highlighter`):

| | Passed | Failed |
|---|---:|---:|
| Original code | 0 | 7 |
| After A5.5 fix | 8 | 2 |
| After A5.7 fix | 10 | 0 |

The 2 that still failed after A5.5 turned out to be an unrelated pre-existing bug — see A5.7.

### ☑ A5.7 — Over-eager header heuristic suppressed highlighting on data lines
Surfaced by the two tests still failing after A5.5, which I initially had to rule out as a
regression of my own. A baseline run of the original file (0 of 7 passing) confirmed they were
already broken, and for a different reason.

`highlight_line_html` classified a line as a header with:

```rust
if line.len() < 80
    && line.chars().filter(|c| c.is_alphabetic()).all(|c| c.is_uppercase())
    && line.contains(char::is_alphabetic)
```

`all(is_uppercase)` over *only the alphabetic characters* is true for any line whose few letters
happen to be capitals. `IP: 192.168.1.1/24` (letters `I`,`P`) and `CPU: 45.2%` (letters `C`,`P`,`U`)
both matched, returned early as headers, and therefore **never reached the IP, MAC, percentage,
interface, or number passes at all**. Any labelled data line with an uppercase key lost all its
highlighting — which in PAN-OS output is a very common shape.

**Fix.** Additionally require at least 3 letters and no ASCII digits, so genuine headers
(`SYSTEM INFORMATION`) still classify while labelled data lines fall through to the real
highlighting passes. Two tests added: one pinning the positive case, one pinning both regressions.

### ☑ A5.6 — `never_loop` in the blast-radius attack-path builder
Also pre-existing, also surfaced by Clippy. `blast_radius.rs:~1088` iterated
`edges.iter().filter(...)` and ended the body with an unconditional `break // Take first matching
edge`. The behaviour was intended and correct, but written as a loop that always exits on its
first iteration — which Clippy rejects at deny level. Rewritten as
`if let Some(edge) = edges.iter().find(...)`, which is behaviourally identical and states the
intent directly.

Both of these were blocking `cargo clippy` from exiting 0, so the lint suite could not have been
enforced in CI until they were fixed.

### ☐ A5.3 — Omnis: an entire orphaned module tree that is not even compiled
This is worse than "unregistered commands", and my earlier framing of it was wrong.
`grep -rn "mod omnis" src-tauri/src/ | grep -v omnnis` returns **nothing** — there is no
`pub mod omnis;` anywhere. The whole `src-tauri/src/eklipse/omnis/` tree (**21 `.rs` files**) is
not declared as a module, so `rustc` never compiles it. It is orphaned source sitting in the repo,
which is why its 11 commands appeared as "defined but never registered": the audit scans files on
disk, not the module graph.

Only `omnnis` (three n's, 23 files) is declared in `eklipse/mod.rs:37` and registered.

The duplication extends to the frontend, where it is *not* dead:

| | Backend | Frontend route | Commands it calls |
|---|---|---|---|
| `omnis` | 21 files, **not compiled** | `src/routes/omnis/` | `omnnis_*` |
| `omnnis` | 23 files, compiled + registered | `src/routes/omnnis/` | `omnnis_*` |

Both frontend routes are live and near-identical (their component lists differ only by the
`Omnis`/`Omnnis` filename prefix), and **both call the `omnnis_*` backend**. So there are two
user-reachable copies of the same tool backed by one implementation.

**Fix:** delete `src-tauri/src/eklipse/omnis/` outright — nothing references it and it cannot
even be built. Then pick one frontend route and delete the other. Left undone here because it is
a bulk deletion of authored code and belongs with A5.1 as your call.

**Caveat on the "31 dead backend commands" figure** elsewhere in this document: 11 of those are
these uncompiled `omnis` commands, so the count overstates dead *compiled* surface. The genuinely
compiled-but-unregistered set is the 17 Eklipse commands in A5.2 plus the two syntax-highlighter
commands.

---

## Tier 6 — Carry-over items from doc 02 (still open)

- ☐ `firesight_loop.rs::poll_{fast,medium,slow}_tier` — SSH execution still stubbed.
- ☐ `omnnis/api_poller.rs::poll_loop` — `// TODO: Execute actual API call`; emits `0.0`.
- ☐ `commands/report.rs` — `generate_pdf` / `generate_excel` are TODO stubs, still registered,
  superseded by `reporting/`.
- ☐ `health.rs::check_database` — always reports healthy.
- ☐ Database peripheral migrations (`pa_cntrl`, `cisco_cntrl`, `mist_cntrl`, `catalyst_cntrl`,
  `analysis`, `automation`, `monitoring`, `infrastructure`) — every `run_migrations` is a no-op.
- ☐ GhostSNMP — stub; the `snmp` crate is a dependency but unused.
- ☐ GhostPerf server start/stop — a boolean flip.
- ☐ Layers — L3–L6 probes hardwired to `8.8.8.8` etc., not the user's target.
- ☐ `eklipse/+page.svelte` — `simulateMetrics()` (`Math.random()`) fallback masks real backend
  failures. Gate behind an explicit demo flag.

---

### ☐ A6.1 — Two PA-CNTRL engines are still orphaned, contrary to doc 02
[02-implementation-status.md](./02-implementation-status.md) §7.2 states the orphaned `pa/*.rs`
analyzers "are all wired in" as of Phase 2. Two are not. Verified by grepping every call site in
the crate:

| Engine | LOC | Claimed in doc 02 | Actual |
|---|---:|---|---|
| `hygiene.rs` | 1,767 | ✅ "Enriched with real shadowing analysis" | **Never called.** `cntrl_analyze_hygiene` still runs the inline `// Basic hygiene analysis` block (`cntrl.rs:342`) |
| `route_sentry.rs` | 2,028 | ◐ "Real route-by-route drift" | **Never called from anywhere in the crate** |

That is ~3,800 LOC of authored analysis still unreachable. `simulation.rs` (Phantom), which doc 02
lists as not started, *is* now wired — `pa::simulation::phantom_*` is registered in `lib.rs`.

**This is the same class of error this document was written to correct:** a status table asserting
completion that the code does not support. Treat doc 02 §7.2 as unverified until each row is
checked against call sites.

## PA-CNTRL feature suite — port status

From `CNTRL_LATEST/diagrams/features-pa-cntrl.d2`, the canonical PA-CNTRL feature map. VERTEX has
ported the large majority of the engines; the gaps are in wiring and in TacENG.

| Group | Feature | VERTEX status |
|---|---|---|
| Policy | Policy Browser | ☑ ported + wired |
| Policy | Policy Forge | ◐ writes work; transformation-sets absent (A4.1) |
| Policy | Policy Density | ☑ ported |
| Policy | Policy Hygiene | ☑ ported (`hygiene.rs` wired) |
| Analysis | Blast Radius | ☑ ported (`blast_radius.rs`, 2,400 LOC) |
| Analysis | Dominion | ☑ ported |
| Analysis | Hitmap 360 | ◐ ported; per-rule drill-down unmapped (A4.4) |
| Analysis | Shadow Policy Detection | ☑ ported (`shadowing.rs`) |
| Analysis | NAT Enumeration | ◐ ported; `/enumerate` path unmapped (A4.4) |
| Monitoring | Panopticus | ☑ ported |
| Monitoring | Timewarp | ◐ engine ported; 11 of 14 paths unmapped (A4.2) |
| Monitoring | Route Sentry | ◐ ported; full typed `RoutingSnapshot` path pending |
| Monitoring | Session Oracle | ◐ ported; filter CRUD unmapped (A4.3) |
| Data | Log Retrieval | ✗ broken (A1.1–A1.6) |
| Data | Config Retrieval | ☑ ported |
| Data | Report Generation | ◐ `reporting/` is real; legacy stubs still registered |
| Data | Operational Commands | ☑ ported |
| Device | Panorama Inventory | ☑ ported |
| Device | Device Health | ☑ ported |
| Device | Device Sync | ☑ ported |
| Device | HA Status | ✗ lifecycle actions have no backend (A3.4) |
| — | **TacENG** | ✗ **not ported at all** (A2.2) |

**Beyond PA-CNTRL**, VERTEX has already added three modules CNTRL never had, all registered and
wired: `prisma_access.rs` (12 commands), `sdwan.rs` (15 commands), `specter.rs` (4 commands).

---

## Verification

- `cargo check` — **passes, exit 0, zero errors** (10,807 warnings, all pre-existing; the bulk are
  `missing_docs` on `error/types.rs`). Note this is *check*, not *build* — linking is untested and
  will fail until `libudev-dev` is installed (A0.1).
- TypeScript — `cntrl-router.ts` and `ghostsuite.ts` typecheck clean under `--strict`.
- Re-running the command audit after the fixes:

| Metric | Before | After |
|---|---:|---:|
| `#[tauri::command]` defined | 663 | 670 |
| Registered in `generate_handler!` | 632 | 639 |
| **Live frontend calls with no backing command** | **19** | **2** |

The two remaining are A3.3 (`ghostauto_test_device_connection`, `ghostlog_stop_inputs`) — genuinely
unimplemented features, not wiring faults. The other 50 "missing" hits are all inside the dead
`cntrl.ts` (A5.1).

### Build environment note

The full dependency tree cannot realistically be compiled with `target/` on the repo's exFAT
partition — cargo stalls in uninterruptible sleep (`D` state) with zero target-dir writes for
minutes at a time. exFAT handles cargo's many-small-file workload badly; the hardware is NVMe, the
filesystem is the bottleneck. Build with the target dir on ext4:

```bash
CARGO_TARGET_DIR=/home/ghost/.cache/vertex-target cargo check --manifest-path src-tauri/Cargo.toml
```

The same exFAT limitation stops `npm install` from creating `node_modules/.bin` symlinks, so
`npx tsc` / `svelte-check` fail; invoke the compiler directly via
`node node_modules/typescript/bin/tsc`.

## Changes applied in this pass

| Item | Files touched |
|---|---|
| A1.1–A1.6 | `src-tauri/src/commands/cntrl.rs`, `src/lib/api/cntrl-router.ts` |
| A2.1 | `src/routes/taceng/+page.svelte` |
| A3.1 | `src/lib/api/ghostsuite.ts` |
| A3.2 | `src-tauri/src/ghostsuite/ghostipam.rs`, `src-tauri/src/lib.rs` |
| A2.3 (session half) | `src-tauri/src/commands/session.rs` |
| A3.4 | `src-tauri/src/commands/cntrl.rs`, `src-tauri/src/lib.rs`, `src/lib/stores/lifecycle.ts`, `src/lib/api/cntrl-router.ts` |
| A4.5 | `src/lib/api/cntrl-router.ts` |

Notable details:

- The three `cntrl_search_*_logs` commands now take `query: Option<String>` and all return a bare
  array, so the router can treat them uniformly.
- `/api/logs/query` gained a `commandResolver`, a new `RouteEntry` capability that lets one path
  dispatch to several commands — here, on the Syslog page's `logType`. The log-type selector now
  actually works.
- `resolve()` forwards `limit` and `log_type` query params, so `?limit=500` is no longer silently
  capped at 100.
- GhostAPI's `executeRequest` was *also* broken (it passed a whole `{request}` record to a command
  expecting flattened `{method, url, headers, body}`) — fixed alongside the `sendRequest` rename,
  with query params folded into the URL and disabled headers dropped.
- GhostIPAM's six new list commands alias SQL columns to the TypeScript field names
  (`cidr → network`, `vlan_id → vid`, `units → height`, `type → device_type`,
  `ip_address → primary_ip4`, `hostname → dns_name`). Fields the schema does not yet model are
  returned as empty defaults so the UI binds cleanly.

## What still needs production hardware

Everything above is verified by compiler, type system, and static contract analysis. None of it
has touched a real Panorama or firewall. The following need a live device before they can be
called done, and should be the first things exercised when access is available:

| Area | What to check | Why it can't be verified statically |
|---|---|---|
| Log dashboards (A1.x) | Syslog + Logr return rows; the log-type selector switches sources | Depends on real PAN-OS log payload field names (`src`, `dst`, `app`, `action`, `severity`, `threatid`) |
| HA lifecycle (A3.4) | suspend / resume / make-active on a **lab** HA pair | These mutate device state. `make_firewall_active` suspends the *peer* — confirm on hardware you can afford to fail over |
| Timewarp (A4.2) | Snapshot → annotate → lock → set-baseline → drift → rollback plan | Snapshot capture needs a real config; diff quality depends on live data |
| Session events (A2.3) | Findings feed and progress update live during a session | Requires an SSH session against a real firewall |
| GhostAuto device test (A3.3) | TCP probe against a real device | Reachability probe only — will report failure for unreachable hosts, which is correct behaviour |
| NAT enumeration (A4.4) | `/enumerate` returns a real translation path | Needs live NAT rules |

**Recommended first session with hardware:** run Syslog and Logr against a read-only Panorama
account. Those are pure reads, they were the original reported fault, and they exercise the
argument-passing and response-shape fixes that most of the other work depends on. Save the HA
actions for a lab pair — they are the only genuinely destructive items in this list.

## Recommended order for the remaining work

1. **A2.4** — implement the scenario execution loop; unblocks the scenario half of A2.3.
2. **A5.1** — delete dead `cntrl.ts`. Removes 68% of the apparent breakage. *(Left for your call —
   it is 87 KB of your authored code and deleting it is a judgement call, not a bug fix.)*
3. **A4.2** — Timewarp wiring. Best effort-to-value ratio of the remaining router gaps.
5. **A3.3** — the two remaining missing Ghost Suite commands.
6. **A4.1** — Policy Forge transformation sets. Largest unmapped surface; needs a backend design.
7. **A2.2** — TacENG backend port. Own project.
