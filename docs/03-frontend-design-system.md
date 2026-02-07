# 03 — Frontend Design System

VERTEX has a deliberately vivid, dynamic interface: a "racing neon" aesthetic with glassmorphism
panels, pulsing cyber-glow, and 20 selectable themes. This document catalogs the design system so
contributors can build UIs that match.

---

## 1. Design Language

The global stylesheet header (`src/app.css`) states the intent explicitly:

> *A sleek, futuristic design system featuring:*
> - *Racing neon light trails*
> - *Glassmorphism luxury panels*
> - *Pulsing cyber-glow effects*
> - *Forward-thinking aesthetics*

Three pillars:

1. **Neon core palette** — cyan (`#00f5ff`), violet (`#bf00ff`), magenta (`#ff00aa`),
   electric green (`#00ffaa`).
2. **Glassmorphism** — translucent dark backgrounds (`rgba(10,15,30,0.65)`) with
   `backdrop-filter: blur(20px)` and hairline neon borders.
3. **Motion** — ambient pulses, racing light sweeps, glow throbs, with `prefers-reduced-motion`
   honored.

---

## 2. Stylesheet Architecture

```
src/app.css                     # Global design system (~1,070 lines)
  ├─ @import '$lib/styles/theme.css'        # Design tokens + Nerd Font declarations
  ├─ @import '$lib/styles/animations.css'   # Keyframes & animation utilities
  ├─ @tailwind base/components/utilities    # preflight DISABLED — app.css owns the reset
  ├─ :root { …custom properties… }          # Extended neon palette (see §3)
  ├─ Reset & base element styles
  ├─ Glass / neon / luxury utility classes
  └─ Reduced-motion guards

src/lib/styles/theme.css        # Token definitions, Nerd Font @font-face
src/lib/styles/animations.css   # Keyframes
tailwind.config.js              # Tailwind theme extension (surface / ghost / neon palettes)
```

`preflight: false` in `tailwind.config.js` — the custom reset in `app.css` is authoritative.

---

## 3. CSS Custom Properties (the token layer)

Defined on `:root` in `app.css`. These are the primitive tokens — themes (§4) layer semantic
colors on top.

### Neon core
```css
--neon-cyan-pure:   #00f5ff;
--neon-cyan-bright: #00d4ff;
--neon-violet-pure: #bf00ff;
--neon-violet-bright: #9d00ff;
--neon-magenta:     #ff00aa;
--neon-electric:    #00ffaa;
```

### Glow intensities (box-shadow magnitudes)
```css
--glow-soft:    0 0 4px;
--glow-medium:  0 0 8px;
--glow-intense: 0 0 12px;
--glow-extreme: 0 0 18px;
```

### Glassmorphism
```css
--glass-bg:            rgba(10, 15, 30, 0.65);
--glass-bg-light:      rgba(20, 30, 50, 0.55);
--glass-border:        rgba(0, 245, 255, 0.15);
--glass-border-hover:  rgba(0, 245, 255, 0.35);
--glass-blur:          20px;
--glass-blur-heavy:    40px;
```

### Luxury accents
```css
--gold-shimmer: linear-gradient(135deg, #ffd700 0%, #ffaa00 50%, #ffd700 100%);
--chrome-shine: linear-gradient(135deg, #e8e8e8 0%, #ffffff 50%, #c0c0c0 100%);
```

### Racing gradients
```css
--gradient-neon-sweep:     linear-gradient(90deg, transparent, cyan 20%, violet 80%, transparent);
--gradient-cyber-radial:   radial-gradient(ellipse, cyan 0%, violet 50%, transparent 70%);
--gradient-racing-diagonal:linear-gradient(135deg, cyan, violet 50%, magenta);
```

### Easing curves
```css
--ease-neon-pulse: cubic-bezier(0.4, 0, 0.2, 1);
--ease-racing:     cubic-bezier(0.25, 0.46, 0.45, 0.94);
--ease-luxury:     cubic-bezier(0.19, 1, 0.22, 1);
--ease-snap:       cubic-bezier(0.68, -0.55, 0.265, 1.55);
```

---

## 4. Themes

`src/lib/themes/themes.ts` defines **20 themes**, each a `Theme` object with ~30 color fields.
The default theme is **Ghost** (cyan + violet).

| Theme | Category | Character |
|-------|----------|-----------|
| Ghost *(default)* | dark | Cyan + violet on near-black |
| Midnight Aurora | dark | Deep blue with aurora green |
| Cyber Sunset | vibrant | Orange/magenta sunset |
| Neon Matrix | vibrant | Classic green matrix |
| Arctic Frost | dark | Icy cyan/white |
| Blood Moon | dark | Crimson on black |
| Electric Dream | vibrant | Pink/purple electric |
| Golden Hour | elegant | Warm gold |
| Ocean Abyss | dark | Deep teal |
| Toxic Waste | vibrant | Acid green/yellow |
| Rose Gold | elegant | Soft rose |
| Ultraviolet | vibrant | Purple-forward |
| Synthwave | retro | 80s pink/cyan |
| Forest Glow | nature | Deep green |
| Crimson Night | dark | Red on black |
| Azure Storm | dark | Blue storm |
| Sakura | nature | Pink blossom |
| Carbon Fiber | dark | Industrial graphite |
| Solar Flare | vibrant | Orange/red sun |
| Deep Space | dark | Cosmic indigo |

### Theme fields (per theme)
`primary` · `secondary` · `accent` · `primaryGlow` · `secondaryGlow` · `bgPrimary` · `bgSecondary`
· `bgTertiary` · `bgElevated` · `glassBg` · `glassBorder` · `glassBorderHover` · `textPrimary` ·
`textSecondary` · `textTertiary` · `border*` · semantic (`success`/`warning`/`error`/`info`) ·
`racingPrimary` · `racingSecondary` · `titleStart` · `titleEnd` (for the VERTEX title gradient) ·
`sectionStream` · `scrollbarThumb` · `scrollbarTrack`.

Themes are applied by injecting their values as CSS custom properties (the runtime swaps the
`:root` token values). Components reference tokens, never raw hex.

---

## 5. Animations

Defined in `src/lib/styles/animations.css` and `app.css`. Highlights:

| Animation | Effect |
|-----------|--------|
| `ambientPulse` | `body::before` radial gradient pulses opacity over 8s |
| `racingLight` / `racingLightVertical` | Neon trail sweeps across `.neon-trail` elements (3s, offset 1.5s) |
| `statusPulse` | Status badge dot pulses with an expanding box-shadow ring |
| `progressShimmer` | Shimmer sweeps across progress bars |
| `racingLoader` | Loading bar with neon gradient |
| `pulseGlow` | box-shadow throbs between medium and extreme |
| `float` | translateY float |
| `spin` | Spinner rotation |

Tailwind extensions: `pulse-slow` (3s), `glow` (2s alternate).

**Accessibility:** all ambient/looping animations respect `@media (prefers-reduced-motion: reduce)`
and a manual `.reduce-motion` class.

---

## 6. Visual Effect Recipes

| Effect | How it's built |
|--------|----------------|
| **Glass panel** | `background: var(--glass-bg); backdrop-filter: blur(var(--glass-blur)); border: 1px solid var(--glass-border);` |
| **Neon top-edge accent** | `.card::before` with `var(--gradient-neon-sweep)` |
| **Corner accent glow on hover** | `.card::after` radial gradient |
| **Scanlines** | `.scanlines` repeating-linear-gradient (retro CRT) |
| **Luxury border** | Gradient border on hover |
| **Glow text** | 3-layer `text-shadow` (10px / 20px / 40px `currentColor`) |
| **Neon scrollbar** | Gradient thumb (cyan→violet) |

---

## 7. Tailwind Configuration

`tailwind.config.js` extends three palettes:

- **`surface`** — 50–950 slate scale (neutral backgrounds).
- **`ghost`** — `background`, `bg`, `surface`, `card`, `border`, `muted`, `text` (semantic).
- **`neon`** — `cyan`, `violet`, `magenta`, `electric`, `gold`.

`preflight: false` — the app's own reset in `app.css` is authoritative (so Tailwind's base reset
doesn't clobber the custom foundation).

---

## 8. Typography

Nerd Fonts are bundled in `src-tauri/fonts/` and declared in `theme.css`:
- **Mono:** JetBrains Mono Nerd Font, Fira Code Nerd Font, Ubuntu Sans Mono Nerd Font
- **Display/UI:** Hasklug Nerd Font, Meslo Nerd Font, Envy Code R Nerd Font, DejaVu Sans M Nerd Font

Each family ships Regular/Italic/Bold variants in Mono, Propo, and default widths. The terminal
components (GhostSSH, Live Console) use the mono variant for aligned CLI output.

---

## 9. Component Organization

`src/lib/components/` follows **atomic design** plus domain folders:

```
components/
├── atoms/            # NeonButton, Skeleton, ErrorBoundary, ToastContainer,
│                     #   VertexIcon, StatusBadge, ProgressBar, GlowText
├── molecules/        # LockScreen, ConfirmDialog, KeyboardShortcutsHelp,
│                     #   StatCard, HealthGauge, FilterBar
├── organisms/        # FirewallConstellation, PaDiagApp, ExecutionSidebar,
│                     #   HealthRadar, LiveFindingsFeed, DiagnosticGrid
├── templates/        # DashboardLayout, GlassPanel
├── modals/           # StartSessionModal, BucketDetailModal, ExportModal
├── ui/               # Generic UI primitives
├── ghostxfer/        # 23 files — full file-transfer UI
│                     #   (P2PView, SyncView, MirrorView, CompareView, BrowserView,
│                     #    DualPaneBrowser, FileBrowser, FileDiffViewer, TransferQueue,
│                     #    SessionManager, HistoryView, WatchModePanel, …)
└── FirewallCard.svelte, DeviceGroupTreeNode.svelte,
    AnalyticsDashboard.svelte, HealthSummary.svelte
```

Route-specific components live alongside their routes (e.g. `routes/eklipse/components/`,
`routes/omnis/components/views/`, `routes/omnnis/components/views/`,
`routes/eklipse/firesight/components/{charts,layout,modals,tabs}/`).

**~57 shared components** + ~50 route-local components.

---

## 10. State Management

Two coexisting patterns:

### Modern — Svelte 5 runes (`src/lib/state/*.svelte.ts`)
```typescript
// pagen.svelte.ts
class PagenState {
  connections = $state<Connection[]>([]);
  connectionRoles = $state<Roles>({...});
  // $derived values, methods…
}
export const pagenState = new PagenState();
```
Files: `pagen`, `panorama`, `navigation`, `settings`, `execution`, `health`, `findings`,
`diagnostics`, `session`.

### Legacy — Svelte 4 writable stores (`src/lib/stores/*.ts`)
`connections`, `firesight`, `toasts`, `ghost/sessions`, `ghost/connections`, `user`.

**Guidance for new code:** use runes (`.svelte.ts`). Don't add new writable stores. When touching a
legacy store, consider migrating it.

---

## 11. IPC Pattern (frontend → backend)

All backend access is via Tauri `invoke()`:

```typescript
// src/lib/api/client.ts
import { invoke } from '@tauri-apps/api/core';
class ApiClient {
  async invoke<T>(command: string, args?) { return invoke<T>(command, args); }
  async get<T>(command: string, args?)    { return this.invoke<T>(command, args); }
  async post<T>(command: string, args?)   { return this.invoke<T>(command, args); }
  async put<T>(command: string, args?)    { return this.invoke<T>(command, args); }
  async delete<T>(command: string, args?) { return this.invoke<T>(command, args); }
}
export const apiClient = new ApiClient();
```

Helpers also exported: `apiCall`, `apiCallSafe`, `apiCallWithRetry` (exponential backoff + jitter),
`apiCallWithCircuitBreaker` (per-command-prefix breaker), `isTauri()`, `isBrowser()`.

### ⚠️ Correct vs broken usage

```typescript
// ✅ Correct — command name is a registered Tauri command
await apiClient.get('cntrl_get_security_rules', { connectionId });

// ❌ Broken — forwards '/api/pa/...' as the command name; nothing is registered
await apiClient.get('/api/pa/system-info');
```

`get/post/put/delete` are semantic aliases only — they do **not** perform HTTP. See
[02-implementation-status.md §7](./02-implementation-status.md#7-cntrl) for the CNTRL routing
disconnect this caused, and [05-implementation-plan.md Phase 1](./05-implementation-plan.md) for
the fix.

---

## 12. Building a New Page (cheat sheet)

1. Create `src/routes/<feature>/+page.svelte`.
2. Use Svelte 5 runes (`$state`, `$derived`, `$effect`). Use `$lib/state/*` for shared state.
3. Call the backend via `apiClient.invoke('<command_name>', { args })` — never HTTP paths.
4. Compose with atoms/molecules/organisms from `$lib/components`. Wrap content in `GlassPanel`.
5. Reference CSS custom properties / theme fields, not raw colors.
6. Respect reduced motion for any animation you add.
7. If the feature needs a new backend command, register it in `src-tauri/src/lib.rs`
   `invoke_handler!`.
