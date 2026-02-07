<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";
  import { listen } from "@tauri-apps/api/event";
  import { onMount, onDestroy } from "svelte";
  import { fade, fly, scale, slide } from "svelte/transition";
  import { cubicOut, elasticOut, backOut } from "svelte/easing";

  // Types
  interface ConnectionCredentials {
    host: string;
    port: number;
    username: string;
    password: string;
  }

  interface ConnectionStatus {
    connected: boolean;
    hostname: string | null;
    firewall_hostname: string | null;
    error: string | null;
  }

  interface CommandResult {
    name: string;
    command: string;
    category: string;
    output: string;
    duration_ms: number;
    success: boolean;
    error: string | null;
    timestamp: string;
  }

  interface ProgressUpdate {
    phase: string;
    current: number;
    total: number;
    iteration: number | null;
    command_name: string;
    status: string;
  }

  interface DiagnosticSummary {
    session_id: string;
    firewall_host: string;
    firewall_hostname: string | null;
    username: string;
    session_start: string;
    session_end: string | null;
    total_commands: number;
    successful_commands: number;
    failed_commands: number;
    total_iterations: number;
    baseline_results: CommandResult[];
    loop_results: CommandResult[][];
  }

  // Theme System
  interface ThemeColors {
    name: string;
    neonCyan: string;
    neonMagenta: string;
    neonOrange: string;
    neonGreen: string;
    neonYellow: string;
    neonRed: string;
    bgVoid: string;
    bgDeep: string;
    bgPrimary: string;
    bgSecondary: string;
    bgElevated: string;
    textPrimary: string;
    textSecondary: string;
    textMuted: string;
    statusSuccess: string;
    statusWarning: string;
    statusError: string;
  }

  const THEMES: ThemeColors[] = [
    // 1. Default - Cyber Ember (current theme)
    { name: "Cyber Ember", neonCyan: "#00f5ff", neonMagenta: "#ff00ff", neonOrange: "#ff6b35", neonGreen: "#00ff88", neonYellow: "#ffd700", neonRed: "#ff3366", bgVoid: "#05080f", bgDeep: "#0a0f1a", bgPrimary: "#0d1320", bgSecondary: "#111827", bgElevated: "#1a2332", textPrimary: "#f0f6fc", textSecondary: "#9ca3af", textMuted: "#6b7280", statusSuccess: "#00ff88", statusWarning: "#ffd700", statusError: "#ff3366" },
    // 2. Midnight Ocean
    { name: "Midnight Ocean", neonCyan: "#00d4ff", neonMagenta: "#7b68ee", neonOrange: "#ff7f50", neonGreen: "#20b2aa", neonYellow: "#f0e68c", neonRed: "#ff6b6b", bgVoid: "#0a1628", bgDeep: "#0d1f35", bgPrimary: "#102a43", bgSecondary: "#1a365d", bgElevated: "#234e78", textPrimary: "#e2e8f0", textSecondary: "#94a3b8", textMuted: "#64748b", statusSuccess: "#20b2aa", statusWarning: "#f0e68c", statusError: "#ff6b6b" },
    // 3. Neon Noir
    { name: "Neon Noir", neonCyan: "#39ff14", neonMagenta: "#ff1493", neonOrange: "#ff4500", neonGreen: "#39ff14", neonYellow: "#ffff00", neonRed: "#ff0000", bgVoid: "#000000", bgDeep: "#0a0a0a", bgPrimary: "#121212", bgSecondary: "#1a1a1a", bgElevated: "#242424", textPrimary: "#ffffff", textSecondary: "#b3b3b3", textMuted: "#666666", statusSuccess: "#39ff14", statusWarning: "#ffff00", statusError: "#ff0000" },
    // 4. Arctic Aurora
    { name: "Arctic Aurora", neonCyan: "#88ffff", neonMagenta: "#da70d6", neonOrange: "#ffa07a", neonGreen: "#98fb98", neonYellow: "#fffacd", neonRed: "#ff7f7f", bgVoid: "#1a1a2e", bgDeep: "#16213e", bgPrimary: "#1f2b4a", bgSecondary: "#2a3a5c", bgElevated: "#3a4a6e", textPrimary: "#e8f4f8", textSecondary: "#a8c8d8", textMuted: "#7898a8", statusSuccess: "#98fb98", statusWarning: "#fffacd", statusError: "#ff7f7f" },
    // 5. Sunset Blaze
    { name: "Sunset Blaze", neonCyan: "#ffd89b", neonMagenta: "#ff6b95", neonOrange: "#ff8c00", neonGreen: "#98d8aa", neonYellow: "#fff176", neonRed: "#ff5252", bgVoid: "#1a0f0f", bgDeep: "#2d1515", bgPrimary: "#3d1e1e", bgSecondary: "#4d2828", bgElevated: "#5d3232", textPrimary: "#fff5f0", textSecondary: "#e8c4b8", textMuted: "#c49080", statusSuccess: "#98d8aa", statusWarning: "#fff176", statusError: "#ff5252" },
    // 6. Matrix Green
    { name: "Matrix Green", neonCyan: "#00ff41", neonMagenta: "#00cc33", neonOrange: "#33ff77", neonGreen: "#00ff41", neonYellow: "#99ff33", neonRed: "#ff3333", bgVoid: "#000800", bgDeep: "#001200", bgPrimary: "#001a00", bgSecondary: "#002200", bgElevated: "#003300", textPrimary: "#00ff41", textSecondary: "#00cc33", textMuted: "#008020", statusSuccess: "#00ff41", statusWarning: "#99ff33", statusError: "#ff3333" },
    // 7. Royal Purple
    { name: "Royal Purple", neonCyan: "#b19cd9", neonMagenta: "#9370db", neonOrange: "#dda0dd", neonGreen: "#90ee90", neonYellow: "#f0e68c", neonRed: "#ff69b4", bgVoid: "#0f0a1a", bgDeep: "#1a1025", bgPrimary: "#251830", bgSecondary: "#30203d", bgElevated: "#40304d", textPrimary: "#f0e6ff", textSecondary: "#c9b8e0", textMuted: "#9080a0", statusSuccess: "#90ee90", statusWarning: "#f0e68c", statusError: "#ff69b4" },
    // 8. Crimson Night
    { name: "Crimson Night", neonCyan: "#ff6b6b", neonMagenta: "#c44569", neonOrange: "#ff7675", neonGreen: "#55efc4", neonYellow: "#ffeaa7", neonRed: "#d63031", bgVoid: "#1a0505", bgDeep: "#2d0a0a", bgPrimary: "#3d1010", bgSecondary: "#501818", bgElevated: "#632020", textPrimary: "#ffe8e8", textSecondary: "#d4a5a5", textMuted: "#a07070", statusSuccess: "#55efc4", statusWarning: "#ffeaa7", statusError: "#d63031" },
    // 9. Deep Space
    { name: "Deep Space", neonCyan: "#a8e6cf", neonMagenta: "#dcedc1", neonOrange: "#ffd3b6", neonGreen: "#a8e6cf", neonYellow: "#ffaaa5", neonRed: "#ff8b94", bgVoid: "#0d0d1a", bgDeep: "#141428", bgPrimary: "#1a1a35", bgSecondary: "#212142", bgElevated: "#2a2a50", textPrimary: "#e8e8ff", textSecondary: "#b8b8d8", textMuted: "#8080a0", statusSuccess: "#a8e6cf", statusWarning: "#ffd3b6", statusError: "#ff8b94" },
    // 10. Copper Tone
    { name: "Copper Tone", neonCyan: "#b87333", neonMagenta: "#cd7f32", neonOrange: "#da8a67", neonGreen: "#8fbc8f", neonYellow: "#daa520", neonRed: "#cd5c5c", bgVoid: "#1a150f", bgDeep: "#2a2018", bgPrimary: "#352a20", bgSecondary: "#453828", bgElevated: "#554430", textPrimary: "#f5e6d3", textSecondary: "#d4c4a8", textMuted: "#a89880", statusSuccess: "#8fbc8f", statusWarning: "#daa520", statusError: "#cd5c5c" },
    // 11. Electric Blue
    { name: "Electric Blue", neonCyan: "#00bfff", neonMagenta: "#1e90ff", neonOrange: "#87ceeb", neonGreen: "#00fa9a", neonYellow: "#f0f8ff", neonRed: "#ff4757", bgVoid: "#000814", bgDeep: "#001d3d", bgPrimary: "#003566", bgSecondary: "#004080", bgElevated: "#0055a5", textPrimary: "#f0f8ff", textSecondary: "#b0d4f1", textMuted: "#6ba3d1", statusSuccess: "#00fa9a", statusWarning: "#f0f8ff", statusError: "#ff4757" },
    // 12. Forest Mist
    { name: "Forest Mist", neonCyan: "#8bc34a", neonMagenta: "#689f38", neonOrange: "#aed581", neonGreen: "#4caf50", neonYellow: "#cddc39", neonRed: "#ff5722", bgVoid: "#0a120a", bgDeep: "#142014", bgPrimary: "#1e2e1e", bgSecondary: "#284028", bgElevated: "#325032", textPrimary: "#e8f5e9", textSecondary: "#a5d6a7", textMuted: "#66bb6a", statusSuccess: "#4caf50", statusWarning: "#cddc39", statusError: "#ff5722" },
    // 13. Lavender Dreams
    { name: "Lavender Dreams", neonCyan: "#e6e6fa", neonMagenta: "#dda0dd", neonOrange: "#ffb6c1", neonGreen: "#98fb98", neonYellow: "#fffacd", neonRed: "#ff69b4", bgVoid: "#1a1420", bgDeep: "#251e30", bgPrimary: "#302840", bgSecondary: "#3d3450", bgElevated: "#4a4060", textPrimary: "#f8f0ff", textSecondary: "#d4c4e8", textMuted: "#a090b8", statusSuccess: "#98fb98", statusWarning: "#fffacd", statusError: "#ff69b4" },
    // 14. Slate Storm
    { name: "Slate Storm", neonCyan: "#64b5f6", neonMagenta: "#7986cb", neonOrange: "#90a4ae", neonGreen: "#81c784", neonYellow: "#fff59d", neonRed: "#e57373", bgVoid: "#1c1c1e", bgDeep: "#2c2c30", bgPrimary: "#3a3a40", bgSecondary: "#48484f", bgElevated: "#58585f", textPrimary: "#fafafc", textSecondary: "#c8c8d0", textMuted: "#8888a0", statusSuccess: "#81c784", statusWarning: "#fff59d", statusError: "#e57373" },
    // 15. Sakura Pink
    { name: "Sakura Pink", neonCyan: "#ffb7c5", neonMagenta: "#ff69b4", neonOrange: "#ffc0cb", neonGreen: "#98fb98", neonYellow: "#fffacd", neonRed: "#ff1493", bgVoid: "#1a0f14", bgDeep: "#2a1820", bgPrimary: "#3a202c", bgSecondary: "#4a2838", bgElevated: "#5a3044", textPrimary: "#fff0f5", textSecondary: "#e8c0d0", textMuted: "#c08898", statusSuccess: "#98fb98", statusWarning: "#fffacd", statusError: "#ff1493" },
    // 16. Obsidian Gold
    { name: "Obsidian Gold", neonCyan: "#ffd700", neonMagenta: "#daa520", neonOrange: "#ffb347", neonGreen: "#9acd32", neonYellow: "#ffd700", neonRed: "#dc143c", bgVoid: "#0a0a0a", bgDeep: "#141414", bgPrimary: "#1e1e1e", bgSecondary: "#282828", bgElevated: "#323232", textPrimary: "#fafafa", textSecondary: "#d4af37", textMuted: "#8b7355", statusSuccess: "#9acd32", statusWarning: "#ffd700", statusError: "#dc143c" },
    // 17. Toxic Waste
    { name: "Toxic Waste", neonCyan: "#adff2f", neonMagenta: "#7fff00", neonOrange: "#ffa500", neonGreen: "#00ff00", neonYellow: "#ffff00", neonRed: "#ff4500", bgVoid: "#0a0f00", bgDeep: "#141f00", bgPrimary: "#1e2f00", bgSecondary: "#284000", bgElevated: "#325000", textPrimary: "#f0fff0", textSecondary: "#adff2f", textMuted: "#6b8e23", statusSuccess: "#00ff00", statusWarning: "#ffff00", statusError: "#ff4500" },
    // 18. Vintage Sepia
    { name: "Vintage Sepia", neonCyan: "#d2b48c", neonMagenta: "#bc8f8f", neonOrange: "#f4a460", neonGreen: "#8fbc8f", neonYellow: "#f5deb3", neonRed: "#cd5c5c", bgVoid: "#1a1610", bgDeep: "#2a2418", bgPrimary: "#3a3220", bgSecondary: "#4a4028", bgElevated: "#5a5030", textPrimary: "#faf0e6", textSecondary: "#d2c4a8", textMuted: "#a09080", statusSuccess: "#8fbc8f", statusWarning: "#f5deb3", statusError: "#cd5c5c" },
    // 19. Ice Crystal
    { name: "Ice Crystal", neonCyan: "#e0ffff", neonMagenta: "#b0e0e6", neonOrange: "#afeeee", neonGreen: "#98fb98", neonYellow: "#fffafa", neonRed: "#ff6b6b", bgVoid: "#0f1a1a", bgDeep: "#1a2828", bgPrimary: "#253535", bgSecondary: "#304545", bgElevated: "#3d5555", textPrimary: "#f0ffff", textSecondary: "#b0d4d4", textMuted: "#70a0a0", statusSuccess: "#98fb98", statusWarning: "#fffafa", statusError: "#ff6b6b" },
    // 20. Neon Vegas
    { name: "Neon Vegas", neonCyan: "#ff00ff", neonMagenta: "#ff1493", neonOrange: "#ff4500", neonGreen: "#00ff00", neonYellow: "#ffff00", neonRed: "#ff0000", bgVoid: "#0a0014", bgDeep: "#140028", bgPrimary: "#1e003c", bgSecondary: "#280050", bgElevated: "#320064", textPrimary: "#ffffff", textSecondary: "#e0b0ff", textMuted: "#a060c0", statusSuccess: "#00ff00", statusWarning: "#ffff00", statusError: "#ff0000" },
    // 21. Earthen Clay
    { name: "Earthen Clay", neonCyan: "#a0522d", neonMagenta: "#8b4513", neonOrange: "#cd853f", neonGreen: "#6b8e23", neonYellow: "#bdb76b", neonRed: "#b22222", bgVoid: "#1a1008", bgDeep: "#2a1810", bgPrimary: "#3a2418", bgSecondary: "#4a3020", bgElevated: "#5a3c28", textPrimary: "#f5e8dc", textSecondary: "#d4c0a8", textMuted: "#a08870", statusSuccess: "#6b8e23", statusWarning: "#bdb76b", statusError: "#b22222" },
    // 22. Phantom Gray
    { name: "Phantom Gray", neonCyan: "#778899", neonMagenta: "#708090", neonOrange: "#a9a9a9", neonGreen: "#90ee90", neonYellow: "#f5f5dc", neonRed: "#dc143c", bgVoid: "#101014", bgDeep: "#18181c", bgPrimary: "#202028", bgSecondary: "#2a2a34", bgElevated: "#343440", textPrimary: "#e8e8f0", textSecondary: "#a8a8b8", textMuted: "#686880", statusSuccess: "#90ee90", statusWarning: "#f5f5dc", statusError: "#dc143c" },
    // 23. Solar Flare
    { name: "Solar Flare", neonCyan: "#ff8c00", neonMagenta: "#ff6347", neonOrange: "#ffa07a", neonGreen: "#32cd32", neonYellow: "#ffd700", neonRed: "#ff4500", bgVoid: "#140a00", bgDeep: "#281400", bgPrimary: "#3c1e00", bgSecondary: "#502800", bgElevated: "#643200", textPrimary: "#fff8e7", textSecondary: "#ffd4a3", textMuted: "#cc8844", statusSuccess: "#32cd32", statusWarning: "#ffd700", statusError: "#ff4500" },
    // 24. Moonlit Silver
    { name: "Moonlit Silver", neonCyan: "#c0c0c0", neonMagenta: "#b8b8d0", neonOrange: "#d8d8e8", neonGreen: "#98fb98", neonYellow: "#fffacd", neonRed: "#ff6b6b", bgVoid: "#12121a", bgDeep: "#1a1a24", bgPrimary: "#24242e", bgSecondary: "#2e2e3a", bgElevated: "#3a3a48", textPrimary: "#f4f4f8", textSecondary: "#c0c0d0", textMuted: "#8080a0", statusSuccess: "#98fb98", statusWarning: "#fffacd", statusError: "#ff6b6b" },
    // 25. Hacker Terminal
    { name: "Hacker Terminal", neonCyan: "#00ff00", neonMagenta: "#00cc00", neonOrange: "#33ff33", neonGreen: "#00ff00", neonYellow: "#ffff00", neonRed: "#ff3333", bgVoid: "#000000", bgDeep: "#050505", bgPrimary: "#0a0a0a", bgSecondary: "#101010", bgElevated: "#181818", textPrimary: "#00ff00", textSecondary: "#00cc00", textMuted: "#009900", statusSuccess: "#00ff00", statusWarning: "#ffff00", statusError: "#ff3333" },
  ];

  // Settings state
  let showSettings = false;
  let currentTheme = THEMES[0]; // Default: Cyber Ember
  let settingsTab: 'themes' | 'about' = 'themes';

  // Load saved theme on mount
  function loadTheme() {
    try {
      const saved = localStorage.getItem("pa-diag-theme");
      if (saved) {
        const theme = THEMES.find(t => t.name === saved);
        if (theme) {
          currentTheme = theme;
          applyTheme(theme);
        }
      }
    } catch (e) {
      console.error("Failed to load theme:", e);
    }
  }

  // Save theme
  function saveTheme(theme: ThemeColors) {
    try {
      localStorage.setItem("pa-diag-theme", theme.name);
    } catch (e) {
      console.error("Failed to save theme:", e);
    }
  }

  // Apply theme to CSS variables
  function applyTheme(theme: ThemeColors) {
    const root = document.documentElement;
    root.style.setProperty('--neon-cyan', theme.neonCyan);
    root.style.setProperty('--neon-magenta', theme.neonMagenta);
    root.style.setProperty('--neon-orange', theme.neonOrange);
    root.style.setProperty('--neon-green', theme.neonGreen);
    root.style.setProperty('--neon-yellow', theme.neonYellow);
    root.style.setProperty('--neon-red', theme.neonRed);
    root.style.setProperty('--bg-void', theme.bgVoid);
    root.style.setProperty('--bg-deep', theme.bgDeep);
    root.style.setProperty('--bg-primary', theme.bgPrimary);
    root.style.setProperty('--bg-secondary', theme.bgSecondary);
    root.style.setProperty('--bg-elevated', theme.bgElevated);
    root.style.setProperty('--bg-glass', `${theme.bgPrimary}d9`);
    root.style.setProperty('--bg-glass-light', `${theme.bgElevated}99`);
    root.style.setProperty('--text-primary', theme.textPrimary);
    root.style.setProperty('--text-secondary', theme.textSecondary);
    root.style.setProperty('--text-muted', theme.textMuted);
    root.style.setProperty('--status-success', theme.statusSuccess);
    root.style.setProperty('--status-warning', theme.statusWarning);
    root.style.setProperty('--status-error', theme.statusError);
    // Update gradient with theme colors
    root.style.setProperty('--gradient-primary', `linear-gradient(135deg, ${theme.neonOrange} 0%, ${theme.neonRed} 50%, ${theme.neonMagenta} 100%)`);
    root.style.setProperty('--gradient-secondary', `linear-gradient(135deg, ${theme.neonCyan} 0%, ${theme.neonMagenta} 100%)`);
    currentTheme = theme;
    saveTheme(theme);
  }

  function selectTheme(theme: ThemeColors) {
    applyTheme(theme);
  }

  // Connection History
  interface SavedHost {
    host: string;
    port: number;
    username: string;
    pinned: boolean;
    lastConnected: number; // timestamp
  }
  let savedHosts: SavedHost[] = [];
  let showConnectionHistory = false;

  function loadSavedHosts() {
    try {
      const saved = localStorage.getItem("pa-diag-saved-hosts");
      if (saved) {
        const parsed = JSON.parse(saved);
        // Migrate old format if needed
        savedHosts = parsed.map((h: any) => ({
          ...h,
          pinned: h.pinned ?? false,
          lastConnected: h.lastConnected ?? Date.now()
        }));
      }
    } catch (e) {
      console.error("Failed to load saved hosts:", e);
    }
  }

  function saveSavedHosts() {
    try {
      localStorage.setItem("pa-diag-saved-hosts", JSON.stringify(savedHosts));
    } catch (e) {
      console.error("Failed to save hosts:", e);
    }
  }

  function saveCurrentHost() {
    if (!host) return;
    // Check if already exists
    const existingIndex = savedHosts.findIndex(h => h.host === host && h.port === port && h.username === username);
    if (existingIndex >= 0) {
      // Update lastConnected time
      savedHosts[existingIndex].lastConnected = Date.now();
      savedHosts = [...savedHosts];
    } else {
      savedHosts = [...savedHosts, {
        host,
        port,
        username: username || "admin",
        pinned: false,
        lastConnected: Date.now()
      }];
    }
    saveSavedHosts();
  }

  function deleteSavedHost(index: number) {
    savedHosts = savedHosts.filter((_, i) => i !== index);
    saveSavedHosts();
  }

  function togglePinHost(index: number) {
    savedHosts[index].pinned = !savedHosts[index].pinned;
    savedHosts = [...savedHosts];
    saveSavedHosts();
  }

  function clearConnectionHistory() {
    // Keep only pinned entries
    savedHosts = savedHosts.filter(h => h.pinned);
    saveSavedHosts();
  }

  function clearAllConnectionHistory() {
    savedHosts = [];
    saveSavedHosts();
    showConnectionHistory = false;
  }

  function selectSavedHost(savedHost: SavedHost) {
    host = savedHost.host;
    port = savedHost.port;
    username = savedHost.username;
    showConnectionHistory = false;
  }

  // Sort: pinned first, then by most recent
  $: sortedHosts = [...savedHosts].sort((a, b) => {
    if (a.pinned && !b.pinned) return -1;
    if (!a.pinned && b.pinned) return 1;
    return b.lastConnected - a.lastConnected;
  });

  function formatLastConnected(timestamp: number): string {
    const now = Date.now();
    const diff = now - timestamp;
    const minutes = Math.floor(diff / 60000);
    const hours = Math.floor(diff / 3600000);
    const days = Math.floor(diff / 86400000);

    if (minutes < 1) return "Just now";
    if (minutes < 60) return `${minutes}m ago`;
    if (hours < 24) return `${hours}h ago`;
    if (days < 7) return `${days}d ago`;
    return new Date(timestamp).toLocaleDateString();
  }

  // State
  let host = "";
  let port = 22;
  let username = "";
  let password = "";

  let connectionStatus: ConnectionStatus = {
    connected: false,
    hostname: null,
    firewall_hostname: null,
    error: null,
  };

  let isConnecting = false;
  let isRunningDiagnostics = false;
  let currentPhase: "idle" | "baseline" | "loop" = "idle";
  let currentIteration = 0;
  let maxIterations = 10;
  let concurrentConnections = 5; // Default: 5 concurrent SSH connections for baseline
  let progress = { current: 0, total: 0 };

  let baselineResults: CommandResult[] = [];
  let loopResults: CommandResult[][] = [];
  let selectedResult: CommandResult | null = null;

  let logPath = "";
  let sessionStartTime = "";

  // Export Modal State
  let showExportModal = false;
  let exportFormat = "html";
  let isExporting = false;
  let lastExportPath = "";
  let exportSuccess = false;

  interface ExportResult {
    success: boolean;
    path: string;
    format: string;
    error: string | null;
  }

  // ═══════════════════════════════════════════════════════════════════════════════════════
  // V2 ENTERPRISE ANALYSIS TYPES
  // ═══════════════════════════════════════════════════════════════════════════════════════

  interface EnhancedStatisticsV2 {
    count: number;
    min: number;
    max: number;
    sum: number;
    mean: number;
    median: number;
    mode: number | null;
    range: number;
    variance: number;
    std_dev: number;
    std_error: number;
    coefficient_of_variation: number;
    mean_absolute_deviation: number;
    percentiles: {
      p1: number;
      p5: number;
      p10: number;
      p25: number;
      p50: number;
      p75: number;
      p90: number;
      p95: number;
      p99: number;
    };
    iqr: number;
    skewness: number;
    kurtosis: number;
    excess_kurtosis: number;
    ci_95_lower: number;
    ci_95_upper: number;
    ci_99_lower: number;
    ci_99_upper: number;
    trimmed_mean_10: number;
    winsorized_mean_10: number;
    median_absolute_deviation: number;
    total_delta: number;
    growth_rate_percent: number;
    compound_growth_rate: number;
    velocity: number;
    acceleration: number;
    last_value: number;
  }

  interface LinearRegressionV2 {
    slope: number;
    intercept: number;
    r_squared: number;
    std_error: number;
    p_value: number;
    is_significant: boolean;
  }

  interface TrendAnalysisV2 {
    linear: LinearRegressionV2;
    exponential: any | null;
    sma_5: number[];
    sma_10: number[];
    trend_direction: string;
    trend_strength: string;
    trend_consistency: number;
    seasonality: any | null;
    predictions: any[];
    is_monotonic_increasing: boolean;
    is_monotonic_decreasing: boolean;
    longest_increasing_run: number;
    longest_decreasing_run: number;
  }

  interface DetectedAnomalyV2 {
    iteration: number;
    value: number;
    timestamp: string | null;
    anomaly_type: string;
    severity: string;
    confidence: number;
    detection_method: string;
    context: any;
  }

  interface AnomalyDetectionResultV2 {
    anomalies: DetectedAnomalyV2[];
    anomaly_score: number;
    methods_used: string[];
    clusters: any[];
    is_anomalous_sequence: boolean;
  }

  interface DiffEntryV2 {
    iteration: number;
    timestamp: string | null;
    value: number;
    previous_value: number;
    delta: number;
    percent_change: number;
    significance_level: string;
    is_significant: boolean;
  }

  interface DiffAnalysisV2 {
    diffs: DiffEntryV2[];
    significant_diffs: DiffEntryV2[];
    total_change: number;
    average_change: number;
    max_single_change: number;
    volatility_score: number;
  }

  interface RiskFactorV2 {
    factor: string;
    severity: string;
    description: string;
    mitigation: string;
  }

  interface HealthRecommendationV2 {
    priority: number;
    action: string;
    rationale: string;
    expected_impact: string;
  }

  interface MetricHealthScoreV2 {
    overall_score: number;
    status: string;
    component_scores: {
      stability_score: number;
      trend_score: number;
      threshold_score: number;
      anomaly_score: number;
      volatility_score: number;
    };
    risk_factors: RiskFactorV2[];
    recommendations: HealthRecommendationV2[];
  }

  // Enhanced display information for customer-friendly metric presentation
  interface MetricDisplayInfoV2 {
    friendly_name: string;
    short_description: string;
    why_it_matters: string;
    what_to_watch: string;
    category_label: string;
    icon: string;
    detailed_description: string;
  }

  interface ComprehensiveMetricAnalysisV2 {
    metric_name: string;
    display_name: string;
    category: string;
    unit: string;
    enhanced_info: MetricDisplayInfoV2;
    data_points: number;
    timestamps: string[];
    raw_values: number[];
    statistics: EnhancedStatisticsV2;
    trend_analysis: TrendAnalysisV2;
    cusum_analysis: any;
    ewma_analysis: any;
    anomaly_detection: AnomalyDetectionResultV2;
    diff_analysis: DiffAnalysisV2;
    health_score: MetricHealthScoreV2;
    sparkline: number[];
    dashboard_summary: {
      current_value: number;
      trend_indicator: string;
      trend_description: string;
      health_indicator: string;
      health_score: number;
      alert_level: string;
      key_insight: string;
    };
  }

  interface SignificantRelationshipV2 {
    metrics: [string, string];
    description: string;
    strength: number;
    implications: string[];
  }

  interface CorrelationAnalysisV2 {
    correlations: any[];
    correlation_matrix: Record<string, Record<string, number>>;
    significant_relationships: SignificantRelationshipV2[];
    causal_hypotheses: any[];
  }

  // Top concern with full details
  interface TopConcernV2 {
    severity: string;  // "Critical" | "High" | "Medium" | "Low"
    title: string;
    description: string;
    affected_metrics: string[];
    recommended_action: string;
    indicator: string;  // Emoji indicator
  }

  interface SystemHealthSummaryV2 {
    overall_score: number;
    status: string;
    critical_metrics: string[];
    warning_metrics: string[];
    healthy_metrics: string[];
    top_concerns: TopConcernV2[];
  }

  interface ExecutiveSummaryV2 {
    headline: string;
    key_findings: string[];
    immediate_actions: string[];
    monitoring_recommendations: string[];
    trend_summary: string;
    risk_assessment: string;
  }

  interface TacReadinessV2 {
    escalation_recommended: boolean;
    urgency: string;
    relevant_metrics: string[];
    supporting_evidence: string[];
    recommended_data_collection: string[];
  }

  // System story - narrative analysis
  interface SystemStoryV2 {
    narrative: string;
    primary_observation: string;
    supporting_observations: string[];
    data_quality_note: string;
    confidence_level: string;  // "High" | "Moderate" | "Low" | "Insufficient"
  }

  interface SystemAnalysisResultV2 {
    analysis_timestamp: string;
    total_iterations: number;
    metrics: Record<string, ComprehensiveMetricAnalysisV2>;
    correlations: CorrelationAnalysisV2;
    system_health: SystemHealthSummaryV2;
    executive_summary: ExecutiveSummaryV2;
    tac_readiness: TacReadinessV2;
    system_story: SystemStoryV2;
  }

  interface AnalysisResultV2Response {
    success: boolean;
    analysis: SystemAnalysisResultV2 | null;
    error: string | null;
    execution_time_ms: number;
  }

  interface AnalysisSummaryV2Response {
    overall_health_score: number;
    health_status: string;
    total_metrics: number;
    critical_metrics: number;
    warning_metrics: number;
    healthy_metrics: number;
    total_anomalies: number;
    critical_anomalies: number;
    key_findings: string[];
    immediate_actions: string[];
    tac_escalation_recommended: boolean;
    tac_urgency: string;
  }

  interface ExportResultV2Response {
    success: boolean;
    path: string;
    format: string;
    file_size_bytes: number;
    error: string | null;
  }

  // V2 Enterprise Analysis State
  let analysisResultV2: SystemAnalysisResultV2 | null = null;
  let isAnalyzingV2 = false;
  let showAnalysisDashboardV2 = false;
  let selectedMetricV2: ComprehensiveMetricAnalysisV2 | null = null;
  let analysisExportFormatV2 = "html";

  // App Mode State - switches between Operation and Analysis Engine views
  type AppMode = 'operation' | 'analysis';
  let appMode: AppMode = 'operation';

  // Sidebar Panel Collapse State
  let panelConnectionCollapsed = false;
  let panelDiagnosticsCollapsed = false;
  let panelExportCollapsed = true;  // Start collapsed
  let panelAnalysisCollapsed = false;

  // UI Animation State
  let mounted = false;

  // Auto-scroll reference
  let resultsListElement: HTMLDivElement;
  let baselineSectionElement: HTMLDivElement;

  function scrollResultsToBottom() {
    if (resultsListElement) {
      setTimeout(() => {
        // If we're in baseline phase and have baseline results, scroll to show the baseline section
        if (currentPhase === "baseline" && baselineSectionElement) {
          // Scroll the baseline section into view, then scroll to show the latest item
          const lastItem = baselineSectionElement.querySelector('.command-list .command-item:last-child');
          if (lastItem) {
            lastItem.scrollIntoView({ behavior: 'smooth', block: 'nearest' });
          } else {
            baselineSectionElement.scrollIntoView({ behavior: 'smooth', block: 'start' });
          }
        } else {
          // For loop phase, scroll to bottom as usual
          resultsListElement.scrollTop = resultsListElement.scrollHeight;
        }
      }, 50);
    }
  }

  // Event listeners
  let unlistenProgress: (() => void) | null = null;
  let unlistenResult: (() => void) | null = null;
  let unlistenIterationStart: (() => void) | null = null;
  let unlistenIterationComplete: (() => void) | null = null;

  onMount(async () => {
    mounted = true;
    loadSavedHosts();
    loadTheme(); // Load saved theme on startup
    logPath = await invoke<string>("get_log_path");

    unlistenProgress = await listen<ProgressUpdate>(
      "diagnostic-progress",
      (event) => {
        const data = event.payload;
        progress = { current: data.current, total: data.total };
        if (data.iteration) {
          currentIteration = data.iteration;
        }
      }
    );

    unlistenResult = await listen<CommandResult>("command-result", (event) => {
      const result = event.payload;
      if (currentPhase === "baseline") {
        baselineResults = [...baselineResults, result];
      } else if (currentPhase === "loop") {
        // Ensure we have enough iterations in the array (fix: use <= instead of <)
        while (loopResults.length < currentIteration) {
          loopResults = [...loopResults, []];
        }
        // Ensure the current iteration index exists (fix: handle 0-based vs 1-based indexing)
        const index = currentIteration - 1;
        if (index >= 0 && index < loopResults.length) {
          loopResults[index] = [
            ...(loopResults[index] || []),
            result,
          ];
          loopResults = loopResults;
        }
      }
      // Auto-scroll to show latest result
      scrollResultsToBottom();
    });

    unlistenIterationStart = await listen("iteration-start", (event: any) => {
      currentIteration = event.payload.iteration;
      // Auto-scroll when new iteration starts
      scrollResultsToBottom();
    });

    unlistenIterationComplete = await listen("iteration-complete", () => {});
  });

  onDestroy(() => {
    unlistenProgress?.();
    unlistenResult?.();
    unlistenIterationStart?.();
    unlistenIterationComplete?.();
  });

  async function connect() {
    if (!host || !username || !password) {
      connectionStatus.error = "Please fill in all fields";
      return;
    }

    isConnecting = true;
    connectionStatus.error = null;

    try {
      const credentials: ConnectionCredentials = { host, port, username, password };
      connectionStatus = await invoke<ConnectionStatus>("connect_firewall", { credentials });
      // Save host on successful connection
      if (connectionStatus.connected) {
        saveCurrentHost();
      }
    } catch (e) {
      connectionStatus.error = String(e);
    } finally {
      isConnecting = false;
    }
  }

  async function disconnect() {
    try {
      await invoke("disconnect_firewall");
      connectionStatus = { connected: false, hostname: null, firewall_hostname: null, error: null };
      resetResults();
    } catch (e) {
      console.error("Disconnect error:", e);
    }
  }

  function resetResults() {
    baselineResults = [];
    loopResults = [];
    selectedResult = null;
    currentPhase = "idle";
    currentIteration = 0;
    progress = { current: 0, total: 0 };
  }

  async function runBaseline() {
    // Only reset baseline results, preserve loop results
    baselineResults = [];
    selectedResult = null;
    isRunningDiagnostics = true;
    currentPhase = "baseline";
    sessionStartTime = new Date().toISOString();

    try {
      await invoke<CommandResult[]>("run_baseline_diagnostics", { concurrency: concurrentConnections });
    } catch (e) {
      console.error("Baseline error:", e);
    }

    currentPhase = "idle";
    isRunningDiagnostics = false;
  }

  async function runLoop() {
    isRunningDiagnostics = true;
    currentPhase = "loop";
    currentIteration = 0;
    loopResults = [];

    try {
      // Capture the return value which contains ALL iterations
      const allIterations = await invoke<CommandResult[][]>("run_loop_diagnostics", { maxIterations, concurrency: concurrentConnections });
      
      // Use the return value as the source of truth - this ensures all iterations are captured
      if (allIterations && allIterations.length > 0) {
        loopResults = allIterations;
        console.log(`Captured ${allIterations.length} iterations with ${allIterations.reduce((sum, iter) => sum + iter.length, 0)} total commands`);
      }
    } catch (e) {
      console.error("Loop error:", e);
    }

    currentPhase = "idle";
    isRunningDiagnostics = false;
  }

  async function runFullDiagnostics() {
    // Reset everything at the start of a full diagnostic run
    resetResults();
    sessionStartTime = new Date().toISOString();

    // Run loops first (time-sensitive), then baseline
    if (connectionStatus.connected) {
      await runLoop();
    }
    await runBaseline();
    await exportLogs();
  }

  async function stopDiagnostics() {
    try {
      await invoke("stop_diagnostics");
    } catch (e) {
      console.error("Stop error:", e);
    }
  }

  function openExportModal() {
    showExportModal = true;
    exportSuccess = false;
    lastExportPath = "";
  }

  function closeExportModal() {
    showExportModal = false;
  }

  function buildSummary(): DiagnosticSummary {
    return {
      session_id: crypto.randomUUID(),
      firewall_host: host,
      firewall_hostname: connectionStatus.firewall_hostname,
      username: username,
      session_start: sessionStartTime || new Date().toISOString(),
      session_end: new Date().toISOString(),
      total_commands: baselineResults.length + loopResults.reduce((sum, iter) => sum + iter.length, 0),
      successful_commands: baselineResults.filter((r) => r.success).length + loopResults.reduce((sum, iter) => sum + iter.filter((r) => r.success).length, 0),
      failed_commands: baselineResults.filter((r) => !r.success).length + loopResults.reduce((sum, iter) => sum + iter.filter((r) => !r.success).length, 0),
      total_iterations: loopResults.length,
      baseline_results: baselineResults,
      loop_results: loopResults,
    };
  }

  async function exportLogs() {
    const summary = buildSummary();
    isExporting = true;
    exportSuccess = false;

    try {
      const result = await invoke<ExportResult>("export_logs", { summary, format: exportFormat });
      if (result.success) {
        lastExportPath = result.path;
        exportSuccess = true;
      } else {
        alert(`Export failed: ${result.error}`);
      }
    } catch (e) {
      console.error("Export error:", e);
      alert(`Export error: ${e}`);
    } finally {
      isExporting = false;
    }
  }

  async function openExportedFile() {
    if (lastExportPath) {
      try {
        await invoke("open_file", { path: lastExportPath });
      } catch (e) {
        console.error("Failed to open file:", e);
      }
    }
  }

  async function openExportFolder() {
    if (lastExportPath) {
      try {
        await invoke("open_folder", { path: lastExportPath });
      } catch (e) {
        console.error("Failed to open folder:", e);
      }
    }
  }

  async function quickExportAll() {
    const summary = buildSummary();
    try {
      const result = await invoke<ExportResult>("export_logs", { summary, format: "all" });
      if (result.success) {
        lastExportPath = result.path;
        await invoke("open_folder", { path: result.path });
      }
    } catch (e) {
      console.error("Export error:", e);
    }
  }

  function selectResult(result: CommandResult) {
    selectedResult = result;
  }

  // Output Analysis & Enrichment System
  interface LineAnalysis {
    line: string;
    type: 'normal' | 'error' | 'warning' | 'info' | 'metric' | 'critical';
    annotation?: string;
  }

  interface OutputAnalysis {
    lines: LineAnalysis[];
    summary?: string;
    insights: string[];
  }

  // Pattern definitions for output analysis
  const analysisPatterns = {
    critical: [
      { pattern: /pkt_inconsist/i, annotation: 'Packet inconsistency - indicates packet buffer issues' },
      { pattern: /hardware.*error/i, annotation: 'Hardware error detected' },
      { pattern: /memory.*exhausted/i, annotation: 'Memory exhaustion - critical resource issue' },
      { pattern: /kernel.*panic/i, annotation: 'Kernel panic detected' },
      { pattern: /fatal/i, annotation: 'Fatal error condition' },
      { pattern: /out of memory/i, annotation: 'OOM condition detected' },
    ],
    error: [
      { pattern: /error|failed|failure|denied|rejected/i, annotation: null },
      { pattern: /timeout|timed out/i, annotation: 'Timeout condition' },
      { pattern: /drop|dropped/i, annotation: 'Packet drops detected' },
      { pattern: /discard|discarded/i, annotation: 'Discarded packets/sessions' },
      { pattern: /invalid|corrupt/i, annotation: 'Data integrity issue' },
      { pattern: /overflow/i, annotation: 'Buffer overflow condition' },
      { pattern: /exhausted/i, annotation: 'Resource exhaustion' },
    ],
    warning: [
      { pattern: /warning|warn/i, annotation: null },
      { pattern: /congestion|backlog/i, annotation: 'Network congestion indicator' },
      { pattern: /high.*utilization|utilization.*high/i, annotation: 'High resource utilization' },
      { pattern: /threshold|limit/i, annotation: 'Approaching or at limit' },
      { pattern: /pbp|packet buffer protection/i, annotation: 'Packet Buffer Protection active' },
      { pattern: /aging|aged out/i, annotation: 'Sessions being aged out' },
      { pattern: /queue.*full/i, annotation: 'Queue saturation' },
      { pattern: /retrans|retransmit/i, annotation: 'Retransmission activity' },
      { pattern: /latency/i, annotation: 'Latency measurement' },
    ],
    info: [
      { pattern: /active|enabled|running|up\s*$/i, annotation: null },
      { pattern: /session.*count|active.*sessions/i, annotation: 'Session metrics' },
      { pattern: /throughput|bandwidth|rate/i, annotation: 'Performance metric' },
      { pattern: /cpu|memory|resource/i, annotation: 'Resource utilization' },
      { pattern: /interface|ethernet|ae\d/i, annotation: 'Interface status' },
      { pattern: /version|model|serial/i, annotation: 'System identification' },
    ],
    metric: [
      { pattern: /\d+\s*(bytes|packets|sessions|connections|kbps|mbps|gbps)/i, annotation: null },
      { pattern: /\d+(\.\d+)?%/i, annotation: 'Percentage metric' },
      { pattern: /\d+\s*(ms|seconds|minutes)/i, annotation: 'Time measurement' },
    ],
  };

  function analyzeOutput(result: CommandResult): OutputAnalysis {
    const lines: LineAnalysis[] = [];
    const insights: string[] = [];
    const seenAnnotations = new Set<string>();

    for (const line of result.output.split('\n')) {
      let lineType: LineAnalysis['type'] = 'normal';
      let annotation: string | undefined;

      // Check patterns in order of severity
      outer: for (const [type, patterns] of Object.entries(analysisPatterns)) {
        for (const { pattern, annotation: ann } of patterns) {
          if (pattern.test(line)) {
            lineType = type as LineAnalysis['type'];
            if (ann && !seenAnnotations.has(ann)) {
              annotation = ann;
              seenAnnotations.add(ann);
              insights.push(ann);
            }
            break outer;
          }
        }
      }

      lines.push({ line, type: lineType, annotation });
    }

    // Generate command-specific summary
    let summary: string | undefined;
    const cmdLower = result.command.toLowerCase();

    if (cmdLower.includes('counter global')) {
      const nonZeroLines = lines.filter(l => /[1-9]\d*/.test(l.line) && l.type !== 'normal');
      if (nonZeroLines.length > 0) {
        summary = `${nonZeroLines.length} non-zero counter(s) detected requiring attention`;
      }
    } else if (cmdLower.includes('resource-monitor')) {
      const highUtil = lines.filter(l => {
        const match = l.line.match(/(\d+)%/);
        return match && parseInt(match[1]) > 70;
      });
      if (highUtil.length > 0) {
        summary = `${highUtil.length} resource(s) showing >70% utilization`;
      }
    } else if (cmdLower.includes('session info')) {
      summary = 'Session table statistics and state information';
    } else if (cmdLower.includes('interface')) {
      const downInterfaces = lines.filter(l => /down|disabled/i.test(l.line));
      if (downInterfaces.length > 0) {
        summary = `${downInterfaces.length} interface(s) in down/disabled state`;
      }
    } else if (cmdLower.includes('high-availability') || cmdLower.includes('ha ')) {
      const haState = lines.find(l => /active|passive|initial|suspended/i.test(l.line));
      if (haState) {
        summary = 'HA state and synchronization status';
      }
    }

    return { lines, summary, insights: insights.slice(0, 5) };
  }

  // Reactive analysis for selected result
  $: outputAnalysis = selectedResult ? analyzeOutput(selectedResult) : null;

  // V2 Enterprise Analysis Functions
  async function runAnalysisV2() {
    if (baselineResults.length === 0 && loopResults.length === 0) {
      alert("No diagnostic data to analyze. Run diagnostics first.");
      return;
    }

    isAnalyzingV2 = true;
    try {
      const summary = buildSummary();
      const result = await invoke<AnalysisResultV2Response>("run_analysis_v2", { summary });
      if (result.success && result.analysis) {
        analysisResultV2 = result.analysis;
        // Switch to Analysis Engine mode instead of showing modal
        appMode = 'analysis';
        showAnalysisDashboardV2 = true;
      } else {
        alert(`Analysis failed: ${result.error}`);
      }
    } catch (e) {
      console.error("V2 Analysis error:", e);
      alert(`V2 Analysis failed: ${e}`);
    } finally {
      isAnalyzingV2 = false;
    }
  }

  async function exportAnalysisReportV2(format: string) {
    const summary = buildSummary();
    isExporting = true;
    try {
      const result = await invoke<ExportResultV2Response>("export_analysis_v2", { summary, format });
      if (result.success) {
        lastExportPath = result.path;
        exportSuccess = true;
        await invoke("open_file", { path: result.path });
      } else {
        alert(`Export failed: ${result.error}`);
      }
    } catch (e) {
      console.error("V2 Analysis export error:", e);
      alert(`Export error: ${e}`);
    } finally {
      isExporting = false;
    }
  }

  async function exportAllAnalysisReportsV2() {
    const summary = buildSummary();
    isExporting = true;
    try {
      const results = await invoke<ExportResultV2Response[]>("export_all_analysis_v2", { summary });
      const successful = results.filter(r => r.success);
      if (successful.length > 0) {
        lastExportPath = successful[0].path;
        await invoke("open_folder", { path: successful[0].path });
      }
    } catch (e) {
      console.error("V2 Analysis export all error:", e);
      alert(`Export error: ${e}`);
    } finally {
      isExporting = false;
    }
  }

  function closeAnalysisDashboardV2() {
    // Switch back to Operation mode
    appMode = 'operation';
    showAnalysisDashboardV2 = false;
    selectedMetricV2 = null;
  }

  // Mode switching function
  function switchAppMode(mode: AppMode) {
    appMode = mode;
    // When switching to analysis mode, ensure we have data
    if (mode === 'analysis' && !analysisResultV2) {
      // If no analysis data, stay in operation mode or prompt to run analysis
      if (baselineResults.length === 0 && loopResults.length === 0) {
        appMode = 'operation';
        alert("Run diagnostics first, then run analysis to view the Analysis Engine.");
        return;
      }
    }
  }

  function selectMetricForDetailsV2(metricName: string) {
    if (analysisResultV2) {
      selectedMetricV2 = analysisResultV2.metrics[metricName] || null;
    }
  }

  function getHealthStatusColorV2(status: string): string {
    switch (status) {
      case 'Excellent': return 'var(--status-success)';
      case 'Good': return '#22c55e';
      case 'Fair': return 'var(--status-warning)';
      case 'Poor': return '#ff6b35';
      case 'Critical': return 'var(--status-error)';
      default: return 'var(--text-muted)';
    }
  }

  function getRiskSeverityColorV2(severity: string): string {
    switch (severity) {
      case 'Critical': return 'var(--status-error)';
      case 'High': return '#ff6b35';
      case 'Medium': return 'var(--status-warning)';
      case 'Low': return '#22c55e';
      default: return 'var(--text-muted)';
    }
  }

  function getHealthColor(score: number): string {
    if (score >= 80) return 'var(--status-success)';
    if (score >= 50) return 'var(--status-warning)';
    return 'var(--status-error)';
  }

  function getSeverityColor(severity: string): string {
    switch (severity) {
      case 'Critical': return 'var(--status-error)';
      case 'High': return '#ff6b35';
      case 'Medium': return 'var(--status-warning)';
      default: return 'var(--text-muted)';
    }
  }

  function getTrendIcon(direction: string): string {
    switch (direction) {
      case 'Increasing': return '↑';
      case 'Decreasing': return '↓';
      case 'Volatile': return '↕';
      default: return '→';
    }
  }

  // Svelte action to scroll element into view when mounted
  function scrollIntoViewOnMount(node: HTMLElement) {
    setTimeout(() => {
      node.scrollIntoView({ behavior: 'smooth', block: 'start' });
    }, 100);
  }

  $: progressPercent = progress.total > 0 ? (progress.current / progress.total) * 100 : 0;
  $: successCount = baselineResults.filter((r) => r.success).length;
  $: failedCount = baselineResults.filter((r) => !r.success).length;
</script>

<main class="app-container">
  <!-- Animated Background Grid -->
  <div class="bg-grid"></div>
  
  <!-- Floating Orbs -->
  <div class="orb orb-1"></div>
  <div class="orb orb-2"></div>
  <div class="orb orb-3"></div>

  <!-- Animated Particles -->
  <div class="particles" aria-hidden="true">
    {#each Array(15) as _, i}
      <div class="particle" style="--delay: {i * 0.7}s; --x: {5 + Math.random() * 90}%; --duration: {18 + Math.random() * 15}s; --size: {2 + Math.random() * 2}px"></div>
    {/each}
  </div>

  <!-- Header -->
  <header class="app-header" in:fly={{ y: -20, duration: 400, delay: 100 }}>
    <div class="header-brand">
      <div class="logo-container">
        <div class="logo-glow"></div>
        <svg class="logo" width="42" height="42" viewBox="0 0 48 48" fill="none">
          <defs>
            <linearGradient id="logoGradient" x1="0%" y1="0%" x2="100%" y2="100%">
              <stop offset="0%" style="stop-color:#ff6b35"/>
              <stop offset="50%" style="stop-color:#ff3366"/>
              <stop offset="100%" style="stop-color:#ff00ff"/>
            </linearGradient>
            <filter id="logoShadow" x="-20%" y="-20%" width="140%" height="140%">
              <feDropShadow dx="0" dy="2" stdDeviation="3" flood-color="#ff6b35" flood-opacity="0.4"/>
            </filter>
          </defs>
          <rect width="48" height="48" rx="12" fill="url(#logoGradient)" filter="url(#logoShadow)"/>
          <path d="M12 16h24M12 24h18M12 32h21" stroke="white" stroke-width="2.5" stroke-linecap="round"/>
          <circle cx="38" cy="16" r="2.5" fill="white" class="logo-dot"/>
        </svg>
      </div>
      <div class="brand-text">
        <h1 class="app-title">
          <span class="title-gradient">PA-DIAG</span>
        </h1>
        <span class="app-subtitle">Palo Alto Diagnostic & Analysis Suite</span>
      </div>
    </div>
    
    <div class="header-status">
      {#if connectionStatus.connected}
        <div class="status-badge connected" in:scale={{ duration: 300 }}>
          <span class="status-dot"></span>
          <span class="status-text">Linked</span>
          <span class="status-target">{connectionStatus.firewall_hostname || host}</span>
        </div>
        <button class="btn-settings" on:click={() => showSettings = true} title="Settings">
          <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
            <circle cx="12" cy="12" r="3"/>
            <path d="M19.4 15a1.65 1.65 0 0 0 .33 1.82l.06.06a2 2 0 0 1 0 2.83 2 2 0 0 1-2.83 0l-.06-.06a1.65 1.65 0 0 0-1.82-.33 1.65 1.65 0 0 0-1 1.51V21a2 2 0 0 1-2 2 2 2 0 0 1-2-2v-.09A1.65 1.65 0 0 0 9 19.4a1.65 1.65 0 0 0-1.82.33l-.06.06a2 2 0 0 1-2.83 0 2 2 0 0 1 0-2.83l.06-.06a1.65 1.65 0 0 0 .33-1.82 1.65 1.65 0 0 0-1.51-1H3a2 2 0 0 1-2-2 2 2 0 0 1 2-2h.09A1.65 1.65 0 0 0 4.6 9a1.65 1.65 0 0 0-.33-1.82l-.06-.06a2 2 0 0 1 0-2.83 2 2 0 0 1 2.83 0l.06.06a1.65 1.65 0 0 0 1.82.33H9a1.65 1.65 0 0 0 1-1.51V3a2 2 0 0 1 2-2 2 2 0 0 1 2 2v.09a1.65 1.65 0 0 0 1 1.51 1.65 1.65 0 0 0 1.82-.33l.06-.06a2 2 0 0 1 2.83 0 2 2 0 0 1 0 2.83l-.06.06a1.65 1.65 0 0 0-.33 1.82V9a1.65 1.65 0 0 0 1.51 1H21a2 2 0 0 1 2 2 2 2 0 0 1-2 2h-.09a1.65 1.65 0 0 0-1.51 1z"/>
          </svg>
        </button>
        <button class="btn-disconnect" on:click={disconnect} title="Disconnect">
          <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
            <path d="M9 21H5a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h4"/>
            <polyline points="16 17 21 12 16 7"/>
            <line x1="21" y1="12" x2="9" y2="12"/>
          </svg>
        </button>
      {:else}
        <div class="status-badge offline">
          <span class="status-dot"></span>
          <span class="status-text">Offline</span>
        </div>
        <button class="btn-settings" on:click={() => showSettings = true} title="Settings">
          <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
            <circle cx="12" cy="12" r="3"/>
            <path d="M19.4 15a1.65 1.65 0 0 0 .33 1.82l.06.06a2 2 0 0 1 0 2.83 2 2 0 0 1-2.83 0l-.06-.06a1.65 1.65 0 0 0-1.82-.33 1.65 1.65 0 0 0-1 1.51V21a2 2 0 0 1-2 2 2 2 0 0 1-2-2v-.09A1.65 1.65 0 0 0 9 19.4a1.65 1.65 0 0 0-1.82.33l-.06.06a2 2 0 0 1-2.83 0 2 2 0 0 1 0-2.83l.06-.06a1.65 1.65 0 0 0 .33-1.82 1.65 1.65 0 0 0-1.51-1H3a2 2 0 0 1-2-2 2 2 0 0 1 2-2h.09A1.65 1.65 0 0 0 4.6 9a1.65 1.65 0 0 0-.33-1.82l-.06-.06a2 2 0 0 1 0-2.83 2 2 0 0 1 2.83 0l.06.06a1.65 1.65 0 0 0 1.82.33H9a1.65 1.65 0 0 0 1-1.51V3a2 2 0 0 1 2-2 2 2 0 0 1 2 2v.09a1.65 1.65 0 0 0 1 1.51 1.65 1.65 0 0 0 1.82-.33l.06-.06a2 2 0 0 1 2.83 0 2 2 0 0 1 0 2.83l-.06.06a1.65 1.65 0 0 0-.33 1.82V9a1.65 1.65 0 0 0 1.51 1H21a2 2 0 0 1 2 2 2 2 0 0 1-2 2h-.09a1.65 1.65 0 0 0-1.51 1z"/>
          </svg>
        </button>
      {/if}
    </div>
  </header>

  <!-- Main Layout -->
  <div class="app-body">
    <!-- Sidebar -->
    <aside class="sidebar" in:fly={{ x: -30, duration: 500, delay: 200, easing: cubicOut }}>
      <div class="sidebar-scroll">
      <!-- Mode Switcher Bar -->
      <div class="mode-switcher">
        <button
          type="button"
          class="mode-btn"
          class:active={appMode === 'operation'}
          on:click={() => switchAppMode('operation')}
        >
          <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
            <rect x="3" y="3" width="7" height="7"/>
            <rect x="14" y="3" width="7" height="7"/>
            <rect x="3" y="14" width="7" height="7"/>
            <rect x="14" y="14" width="7" height="7"/>
          </svg>
          <span>Operation</span>
        </button>
        <button
          type="button"
          class="mode-btn"
          class:active={appMode === 'analysis'}
          class:has-data={analysisResultV2 !== null}
          on:click={() => switchAppMode('analysis')}
          disabled={!analysisResultV2}
          title={!analysisResultV2 ? 'Run Analysis Engine first' : 'Switch to Analysis Engine'}
        >
          <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
            <path d="M21 21H4.6c-.6 0-1.1-.4-1.1-1V3"/>
            <path d="m7 14 4-4 4 4 5-5"/>
          </svg>
          <span>Analysis Engine</span>
          {#if analysisResultV2}
            <span class="mode-data-indicator"></span>
          {/if}
        </button>
      </div>

      <!-- Connection Panel -->
      <div class="panel collapsible" class:connected={connectionStatus.connected} class:collapsed={panelConnectionCollapsed}>
        <button class="panel-header" on:click={() => panelConnectionCollapsed = !panelConnectionCollapsed}>
          <div class="panel-icon">
            <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
              <path d="M12 22s8-4 8-10V5l-8-3-8 3v7c0 6 8 10 8 10z"/>
            </svg>
          </div>
          <h3>Connection</h3>
          {#if connectionStatus.connected}
            <span class="panel-status success">Active</span>
          {/if}
          <svg class="collapse-chevron" width="12" height="12" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
            <polyline points="6 9 12 15 18 9"/>
          </svg>
        </button>

        {#if !panelConnectionCollapsed}
          <div class="panel-content scrollable" transition:slide={{ duration: 200 }}>
            {#if !connectionStatus.connected}
              <form class="connection-form" on:submit|preventDefault={connect}>
                <div class="form-group host-field-group">
                  <label for="host">Target Host</label>
                  <div class="input-wrapper host-input-wrapper">
                    <input
                      type="text"
                      id="host"
                      bind:value={host}
                      placeholder="192.168.1.1"
                      disabled={isConnecting}
                      autocomplete="off"
                      on:focus={() => showConnectionHistory = true}
                      on:blur={() => setTimeout(() => showConnectionHistory = false, 150)}
                    />
                    {#if savedHosts.length > 0}
                      <button
                        type="button"
                        class="history-toggle"
                        on:click={() => showConnectionHistory = !showConnectionHistory}
                        disabled={isConnecting}
                        title="Connection history"
                      >
                        <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
                          <circle cx="12" cy="12" r="10"/>
                          <polyline points="12 6 12 12 16 14"/>
                        </svg>
                        <span class="history-count">{savedHosts.length}</span>
                      </button>
                    {/if}
                  </div>
                  {#if showConnectionHistory && savedHosts.length > 0}
                    <div class="connection-history-dropdown" transition:slide={{ duration: 150 }}>
                      <div class="history-header">
                        <span class="history-title">
                          <svg width="12" height="12" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
                            <circle cx="12" cy="12" r="10"/>
                            <polyline points="12 6 12 12 16 14"/>
                          </svg>
                          Connection History
                        </span>
                        <div class="history-actions">
                          <button
                            type="button"
                            class="history-clear-btn"
                            on:mousedown|preventDefault={() => clearConnectionHistory()}
                            title="Clear unpinned entries"
                          >
                            Clear
                          </button>
                          <button
                            type="button"
                            class="history-clear-all-btn"
                            on:mousedown|preventDefault={() => clearAllConnectionHistory()}
                            title="Clear all entries"
                          >
                            Clear All
                          </button>
                        </div>
                      </div>
                      <div class="history-list">
                        {#each sortedHosts as savedHost, index (savedHost.host + savedHost.port + savedHost.username)}
                          <div class="history-item" class:pinned={savedHost.pinned}>
                            <button
                              type="button"
                              class="history-pin-btn"
                              on:mousedown|preventDefault={() => togglePinHost(savedHosts.indexOf(savedHost))}
                              title={savedHost.pinned ? "Unpin" : "Pin"}
                            >
                              <svg width="12" height="12" viewBox="0 0 24 24" fill={savedHost.pinned ? "currentColor" : "none"} stroke="currentColor" stroke-width="2">
                                <path d="M12 2L15.09 8.26L22 9.27L17 14.14L18.18 21.02L12 17.77L5.82 21.02L7 14.14L2 9.27L8.91 8.26L12 2Z"/>
                              </svg>
                            </button>
                            <button
                              type="button"
                              class="history-select-btn"
                              on:mousedown|preventDefault={() => selectSavedHost(savedHost)}
                            >
                              <span class="history-host-info">
                                <span class="history-host-name">{savedHost.host}</span>
                                <span class="history-host-meta">
                                  <span class="history-user">{savedHost.username}@:{savedHost.port}</span>
                                  <span class="history-time">{formatLastConnected(savedHost.lastConnected)}</span>
                                </span>
                              </span>
                            </button>
                            <button
                              type="button"
                              class="history-delete-btn"
                              on:mousedown|preventDefault={() => deleteSavedHost(savedHosts.indexOf(savedHost))}
                              title="Remove"
                            >
                              <svg width="12" height="12" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
                                <line x1="18" y1="6" x2="6" y2="18"/>
                                <line x1="6" y1="6" x2="18" y2="18"/>
                              </svg>
                            </button>
                          </div>
                        {/each}
                      </div>
                    </div>
                  {/if}
                  {#if savedHosts.length === 0 && showConnectionHistory}
                    <div class="connection-history-dropdown empty-history" transition:slide={{ duration: 150 }}>
                      <div class="empty-history-message">
                        <svg width="20" height="20" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5">
                          <circle cx="12" cy="12" r="10"/>
                          <polyline points="12 6 12 12 16 14"/>
                        </svg>
                        <span>No connection history yet</span>
                        <span class="empty-hint">Connect to a firewall to save it here</span>
                      </div>
                    </div>
                  {/if}
                </div>

                <div class="form-row">
                  <div class="form-group flex-1">
                    <label for="port">Port</label>
                    <div class="input-wrapper">
                      <input type="number" id="port" bind:value={port} disabled={isConnecting} />
                    </div>
                  </div>
                </div>

                <div class="form-group">
                  <label for="username">Identity</label>
                  <div class="input-wrapper">
                    <input type="text" id="username" bind:value={username} placeholder="admin" disabled={isConnecting} autocomplete="off" />
                  </div>
                </div>

                <div class="form-group">
                  <label for="password">Credentials</label>
                  <div class="input-wrapper">
                    <input type="password" id="password" bind:value={password} placeholder="••••••••" disabled={isConnecting} autocomplete="off" />
                  </div>
                </div>

                {#if connectionStatus.error}
                  <div class="error-alert" in:slide={{ duration: 200 }}>
                    <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
                      <circle cx="12" cy="12" r="10"/>
                      <line x1="12" y1="8" x2="12" y2="12"/>
                      <line x1="12" y1="16" x2="12.01" y2="16"/>
                    </svg>
                    <span>{connectionStatus.error}</span>
                  </div>
                {/if}

                <button type="submit" class="btn-primary" disabled={isConnecting}>
                  {#if isConnecting}
                    <div class="spinner"></div>
                    <span>Linking...</span>
                  {:else}
                    <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
                      <path d="M5 12h14M12 5l7 7-7 7"/>
                    </svg>
                    <span>Initialize Link</span>
                  {/if}
                </button>
              </form>
            {:else}
              <div class="connection-info">
                <div class="info-grid">
                  <div class="info-item">
                    <span class="info-label">Target</span>
                    <span class="info-value">{host}</span>
                  </div>
                  <div class="info-item">
                    <span class="info-label">Hostname</span>
                    <span class="info-value">{connectionStatus.firewall_hostname || "N/A"}</span>
                  </div>
                  <div class="info-item">
                    <span class="info-label">User</span>
                    <span class="info-value">{username}</span>
                  </div>
                  <div class="info-item">
                    <span class="info-label">Status</span>
                    <span class="info-value success">Authenticated</span>
                  </div>
                </div>
              </div>
            {/if}
          </div>
        {/if}
      </div>

      <!-- Diagnostics Panel -->
      {#if connectionStatus.connected}
        <div class="panel collapsible" class:collapsed={panelDiagnosticsCollapsed} in:fly={{ y: 20, duration: 400, delay: 100 }}>
          <button class="panel-header" on:click={() => panelDiagnosticsCollapsed = !panelDiagnosticsCollapsed}>
            <div class="panel-icon pulse">
              <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
                <path d="M22 12h-4l-3 9L9 3l-3 9H2"/>
              </svg>
            </div>
            <h3>Diagnostics</h3>
            {#if isRunningDiagnostics}
              <span class="panel-status warning">Running</span>
            {/if}
            <svg class="collapse-chevron" width="12" height="12" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
              <polyline points="6 9 12 15 18 9"/>
            </svg>
          </button>

          {#if !panelDiagnosticsCollapsed}
            <div class="panel-content scrollable" transition:slide={{ duration: 200 }}>
              <div class="controls-section">
                <div class="iteration-control">
                  <label for="iterations">Loop Cycles</label>
                  <div class="iteration-input">
                    <button class="iter-btn" on:click|stopPropagation={() => maxIterations = Math.max(1, maxIterations - 1)} disabled={isRunningDiagnostics}>−</button>
                    <input type="number" id="iterations" bind:value={maxIterations} min="1" max="100" disabled={isRunningDiagnostics} />
                    <button class="iter-btn" on:click|stopPropagation={() => maxIterations = Math.min(100, maxIterations + 1)} disabled={isRunningDiagnostics}>+</button>
                  </div>
                </div>

                <div class="iteration-control">
                  <label for="concurrency">Parallel SSH</label>
                  <div class="iteration-input">
                    <button class="iter-btn" on:click|stopPropagation={() => concurrentConnections = Math.max(1, concurrentConnections - 1)} disabled={isRunningDiagnostics}>−</button>
                    <input type="number" id="concurrency" bind:value={concurrentConnections} min="1" max="10" disabled={isRunningDiagnostics} title="Number of concurrent SSH connections for baseline collection (1-10)" />
                    <button class="iter-btn" on:click|stopPropagation={() => concurrentConnections = Math.min(10, concurrentConnections + 1)} disabled={isRunningDiagnostics}>+</button>
                  </div>
                </div>

                <div class="button-stack">
                  <button class="btn-primary btn-glow" on:click|stopPropagation={runFullDiagnostics} disabled={isRunningDiagnostics}>
                    {#if isRunningDiagnostics}
                      <div class="spinner"></div>
                      <span>Running...</span>
                    {:else}
                      <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
                        <polygon points="5 3 19 12 5 21 5 3"/>
                      </svg>
                      <span>Full Scan</span>
                    {/if}
                  </button>

                  <div class="button-row">
                    <button class="btn-secondary" on:click|stopPropagation={runBaseline} disabled={isRunningDiagnostics}>
                      <span>Baseline</span>
                    </button>
                    <button class="btn-secondary" on:click|stopPropagation={runLoop} disabled={isRunningDiagnostics || baselineResults.length === 0}>
                      <span>Loop</span>
                    </button>
                  </div>

                  {#if isRunningDiagnostics}
                    <button class="btn-danger" on:click|stopPropagation={stopDiagnostics} in:slide={{ duration: 200 }}>
                      <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
                        <rect x="6" y="6" width="12" height="12" rx="2"/>
                      </svg>
                      <span>Abort</span>
                    </button>
                  {/if}
                </div>

                {#if isRunningDiagnostics}
                  <div class="progress-section" in:slide={{ duration: 300 }}>
                    <div class="progress-header">
                      <span class="phase-badge">
                        {currentPhase === "baseline" ? "BASELINE" : `LOOP ${currentIteration}/${maxIterations}`}
                      </span>
                      <span class="progress-stats">{progress.current}/{progress.total}</span>
                    </div>
                    <div class="progress-bar">
                      <div class="progress-fill" style="width: {progressPercent}%">
                        <div class="progress-glow"></div>
                      </div>
                    </div>
                  </div>
                {/if}
              </div>
            </div>
          {/if}
        </div>

        <!-- Export Panel -->
        {#if baselineResults.length > 0 || loopResults.length > 0}
          <div class="panel compact collapsible" class:collapsed={panelExportCollapsed} in:fly={{ y: 20, duration: 400, delay: 200 }}>
            <button class="panel-header" on:click={() => panelExportCollapsed = !panelExportCollapsed}>
              <div class="panel-icon">
                <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
                  <path d="M21 15v4a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-4"/>
                  <polyline points="7 10 12 15 17 10"/>
                  <line x1="12" y1="15" x2="12" y2="3"/>
                </svg>
              </div>
              <h3>Export</h3>
              <svg class="collapse-chevron" width="12" height="12" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
                <polyline points="6 9 12 15 18 9"/>
              </svg>
            </button>
            {#if !panelExportCollapsed}
              <div class="panel-content" transition:slide={{ duration: 200 }}>
                <div class="export-grid">
                  <button class="btn-export html" on:click|stopPropagation={() => { exportFormat = 'html'; openExportModal(); }} disabled={isRunningDiagnostics}>
                    <span>HTML</span>
                  </button>
                  <button class="btn-export pdf" on:click|stopPropagation={() => { exportFormat = 'pdf'; openExportModal(); }} disabled={isRunningDiagnostics}>
                    <span>PDF</span>
                  </button>
                  <button class="btn-export log" on:click|stopPropagation={() => { exportFormat = 'log'; openExportModal(); }} disabled={isRunningDiagnostics}>
                    <span>LOG</span>
                  </button>
                  <button class="btn-export json" on:click|stopPropagation={() => { exportFormat = 'json'; openExportModal(); }} disabled={isRunningDiagnostics}>
                    <span>JSON</span>
                  </button>
                  <button class="btn-export csv" on:click|stopPropagation={() => { exportFormat = 'csv'; openExportModal(); }} disabled={isRunningDiagnostics}>
                    <span>CSV</span>
                  </button>
                </div>
                <button class="btn-success compact" on:click|stopPropagation={quickExportAll} disabled={isRunningDiagnostics}>
                  <svg width="12" height="12" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
                    <rect x="3" y="3" width="18" height="18" rx="2"/>
                    <path d="M3 9h18"/>
                  </svg>
                  <span>Export All</span>
                </button>
              </div>
            {/if}
          </div>

          <!-- Analysis Panel -->
          <div class="panel compact collapsible" class:collapsed={panelAnalysisCollapsed} in:fly={{ y: 20, duration: 400, delay: 300 }}>
            <button class="panel-header" on:click={() => panelAnalysisCollapsed = !panelAnalysisCollapsed}>
              <div class="panel-icon">
                <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
                  <path d="M21 21H4.6c-.6 0-1.1-.4-1.1-1V3"/>
                  <path d="m7 14 4-4 4 4 5-5"/>
                </svg>
              </div>
              <h3>Analysis Engine</h3>
              {#if analysisResultV2}
                <span class="panel-status success">Ready</span>
              {/if}
              <svg class="collapse-chevron" width="12" height="12" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
                <polyline points="6 9 12 15 18 9"/>
              </svg>
            </button>

            {#if !panelAnalysisCollapsed}
              <div class="panel-content" transition:slide={{ duration: 200 }}>
                <button class="btn-analysis" on:click|stopPropagation={runAnalysisV2} disabled={isRunningDiagnostics || isAnalyzingV2}>
                  {#if isAnalyzingV2}
                    <div class="spinner"></div>
                    <span>Analyzing...</span>
                  {:else}
                    <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
                      <circle cx="11" cy="11" r="8"/>
                      <path d="m21 21-4.35-4.35"/>
                    </svg>
                    <span>Run Analysis</span>
                  {/if}
                </button>

                <!-- Analysis Preview -->
                {#if analysisResultV2}
                  <div class="analysis-preview" in:fade={{ duration: 300 }}>
                    <div class="preview-score" style="--score-color: {getHealthColor(analysisResultV2.system_health.overall_score)}">
                      <span class="score-ring">
                        <svg viewBox="0 0 36 36">
                          <path class="ring-bg" d="M18 2.0845 a 15.9155 15.9155 0 0 1 0 31.831 a 15.9155 15.9155 0 0 1 0 -31.831"/>
                          <path class="ring-fill" stroke-dasharray="{analysisResultV2.system_health.overall_score}, 100" d="M18 2.0845 a 15.9155 15.9155 0 0 1 0 31.831 a 15.9155 15.9155 0 0 1 0 -31.831"/>
                        </svg>
                        <span class="score-value">{analysisResultV2.system_health.overall_score.toFixed(0)}</span>
                      </span>
                      <span class="score-label">Health</span>
                    </div>
                    <div class="preview-stats">
                      <div class="preview-stat">
                        <span class="stat-num">{Object.keys(analysisResultV2.metrics).length}</span>
                        <span class="stat-label">Metrics</span>
                      </div>
                      <div class="preview-stat">
                        <span class="stat-num">{analysisResultV2.system_health.critical_metrics.length}</span>
                        <span class="stat-label">Critical</span>
                      </div>
                    </div>
                    {#if analysisResultV2.tac_readiness.escalation_recommended}
                      <div class="tac-alert">
                        <svg width="12" height="12" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
                          <path d="M10.29 3.86L1.82 18a2 2 0 0 0 1.71 3h16.94a2 2 0 0 0 1.71-3L13.71 3.86a2 2 0 0 0-3.42 0z"/>
                          <line x1="12" y1="9" x2="12" y2="13"/>
                          <line x1="12" y1="17" x2="12.01" y2="17"/>
                        </svg>
                        <span>TAC Escalation Recommended</span>
                      </div>
                    {/if}
                  </div>
                  <button class="btn-secondary compact" on:click|stopPropagation={() => switchAppMode('analysis')}>
                    <svg width="12" height="12" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
                      <rect x="3" y="3" width="18" height="18" rx="2"/>
                      <path d="M3 9h18M9 21V9"/>
                    </svg>
                    <span>View Dashboard</span>
                  </button>
                {/if}
              </div>
            {/if}
          </div>
        {/if}
      {/if}
      </div>
    </aside>

    <!-- Main Content Area -->
    <section class="main-content" class:analysis-mode={appMode === 'analysis'}>
      {#if appMode === 'analysis' && analysisResultV2}
        <!-- Analysis Engine Full View -->
        <div class="analysis-engine-view" in:fade={{ duration: 300 }}>
          <div class="analysis-engine-header">
            <div class="analysis-header-left">
              <h2>
                <svg width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
                  <path d="M21 21H4.6c-.6 0-1.1-.4-1.1-1V3"/>
                  <path d="m7 14 4-4 4 4 5-5"/>
                </svg>
                Analysis Engine
              </h2>
              <div class="health-overview" style="--health-color: {getHealthStatusColorV2(analysisResultV2.system_health.status)}">
                <span class="health-score">{analysisResultV2.system_health.overall_score.toFixed(0)}</span>
                <span class="health-divider">/</span>
                <span class="health-max">100</span>
                <span class="health-badge status-{analysisResultV2.system_health.status.toLowerCase()}">{analysisResultV2.system_health.status}</span>
              </div>
            </div>
            <div class="analysis-header-actions">
              <button class="btn-export-action" on:click={() => exportAnalysisReportV2('html')} disabled={isExporting}>
                <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
                  <path d="M21 15v4a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-4"/>
                  <polyline points="7 10 12 15 17 10"/>
                  <line x1="12" y1="15" x2="12" y2="3"/>
                </svg>
                Export HTML
              </button>
              <button class="btn-export-action secondary" on:click={exportAllAnalysisReportsV2} disabled={isExporting}>
                <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
                  <rect x="3" y="3" width="18" height="18" rx="2"/>
                  <path d="M3 9h18"/>
                </svg>
                Export All
              </button>
            </div>
          </div>

          <div class="analysis-engine-body">
            <!-- System Story / Narrative -->
            {#if analysisResultV2.system_story}
              <div class="analysis-section system-story">
                <h3>
                  <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
                    <path d="M2 3h6a4 4 0 0 1 4 4v14a3 3 0 0 0-3-3H2z"/>
                    <path d="M22 3h-6a4 4 0 0 0-4 4v14a3 3 0 0 1 3-3h7z"/>
                  </svg>
                  System Story
                </h3>
                <div class="story-content">
                  <p class="story-narrative">{analysisResultV2.system_story.narrative}</p>
                  {#if analysisResultV2.system_story.primary_observation}
                    <div class="story-observation">
                      <strong>Primary Observation:</strong> {analysisResultV2.system_story.primary_observation}
                    </div>
                  {/if}
                  {#if analysisResultV2.system_story.data_quality_note}
                    <div class="story-quality">
                      <span class="quality-badge confidence-{analysisResultV2.system_story.confidence_level?.toLowerCase() || 'moderate'}">
                        {analysisResultV2.system_story.confidence_level || 'Moderate'} Confidence
                      </span>
                      <span class="quality-note">{analysisResultV2.system_story.data_quality_note}</span>
                    </div>
                  {/if}
                </div>
              </div>
            {/if}

            <!-- TAC Escalation Alert -->
            {#if analysisResultV2.tac_readiness.escalation_recommended}
              <div class="analysis-section tac-escalation" in:fly={{ x: -10, duration: 200 }}>
                <h3>
                  <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
                    <path d="M10.29 3.86L1.82 18a2 2 0 0 0 1.71 3h16.94a2 2 0 0 0 1.71-3L13.71 3.86a2 2 0 0 0-3.42 0z"/>
                    <line x1="12" y1="9" x2="12" y2="13"/>
                    <line x1="12" y1="17" x2="12.01" y2="17"/>
                  </svg>
                  TAC Escalation Recommended
                  <span class="tac-urgency urgency-{analysisResultV2.tac_readiness.urgency.toLowerCase().split(' ')[0]}">{analysisResultV2.tac_readiness.urgency}</span>
                </h3>
                <div class="tac-details-grid">
                  <div class="tac-section">
                    <h4>Relevant Metrics</h4>
                    <div class="tac-metrics">
                      {#each analysisResultV2.tac_readiness.relevant_metrics as metric}
                        <span class="tac-metric-tag">{metric}</span>
                      {/each}
                    </div>
                  </div>
                  <div class="tac-section">
                    <h4>Supporting Evidence</h4>
                    <ul>
                      {#each analysisResultV2.tac_readiness.supporting_evidence as evidence}
                        <li>{evidence}</li>
                      {/each}
                    </ul>
                  </div>
                  <div class="tac-section">
                    <h4>Recommended Data Collection</h4>
                    <ul class="data-collection-list">
                      {#each analysisResultV2.tac_readiness.recommended_data_collection as item}
                        <li><code>{item}</code></li>
                      {/each}
                    </ul>
                  </div>
                </div>
              </div>
            {/if}

            <!-- Executive Summary -->
            <div class="analysis-section executive-summary">
              <h3>
                <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
                  <path d="M14 2H6a2 2 0 0 0-2 2v16a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V8z"/>
                  <polyline points="14 2 14 8 20 8"/>
                </svg>
                Executive Summary
              </h3>
              <div class="summary-grid">
                <div class="summary-section findings">
                  <h4>Key Findings</h4>
                  <ul class="summary-list">
                    {#each analysisResultV2.executive_summary.key_findings as finding, i}
                      <li class:critical={finding.toLowerCase().includes('critical')} class:warning={finding.toLowerCase().includes('warning')} in:fly={{ x: -10, duration: 200, delay: i * 50 }}>
                        {finding}
                      </li>
                    {/each}
                  </ul>
                </div>
                {#if analysisResultV2.executive_summary.immediate_actions.length > 0}
                  <div class="summary-section actions">
                    <h4>Immediate Actions Required</h4>
                    <ol class="actions-list">
                      {#each analysisResultV2.executive_summary.immediate_actions as action, i}
                        <li in:fly={{ x: -10, duration: 200, delay: i * 50 }}>{action}</li>
                      {/each}
                    </ol>
                  </div>
                {/if}
              </div>
              {#if analysisResultV2.executive_summary.risk_assessment}
                <div class="risk-assessment-bar">
                  <span class="risk-label">Risk Assessment:</span>
                  <span class="risk-text">{analysisResultV2.executive_summary.risk_assessment}</span>
                </div>
              {/if}
            </div>

            <!-- System Health Overview -->
            <div class="analysis-section health-overview-section">
              <h3>
                <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
                  <path d="M22 12h-4l-3 9L9 3l-3 9H2"/>
                </svg>
                System Health Overview
              </h3>
              <div class="health-stats-grid">
                <div class="health-stat critical">
                  <span class="stat-value">{analysisResultV2.system_health.critical_metrics.length}</span>
                  <span class="stat-label">Critical</span>
                  <span class="stat-detail">{analysisResultV2.system_health.critical_metrics.length > 0 ? analysisResultV2.system_health.critical_metrics.slice(0, 3).join(', ') : 'None'}</span>
                </div>
                <div class="health-stat warning">
                  <span class="stat-value">{analysisResultV2.system_health.warning_metrics.length}</span>
                  <span class="stat-label">Warning</span>
                  <span class="stat-detail">{analysisResultV2.system_health.warning_metrics.length > 0 ? analysisResultV2.system_health.warning_metrics.slice(0, 3).join(', ') : 'None'}</span>
                </div>
                <div class="health-stat healthy">
                  <span class="stat-value">{analysisResultV2.system_health.healthy_metrics.length}</span>
                  <span class="stat-label">Healthy</span>
                  <span class="stat-detail">{analysisResultV2.system_health.healthy_metrics.length > 0 ? `${Math.round((analysisResultV2.system_health.healthy_metrics.length / Object.keys(analysisResultV2.metrics).length) * 100)}% of metrics` : 'None'}</span>
                </div>
              </div>
              
              <!-- Health Score Breakdown -->
              <div class="health-breakdown">
                <h4>Health Score Breakdown</h4>
                <div class="health-score-bar">
                  <div class="score-bar-fill" style="width: {analysisResultV2.system_health.overall_score}%; background: {getHealthStatusColorV2(analysisResultV2.system_health.status)}"></div>
                  <span class="score-bar-text">{analysisResultV2.system_health.overall_score.toFixed(1)}/100</span>
                </div>
                <div class="health-metrics-breakdown">
                  {#if Object.keys(analysisResultV2.metrics).length > 0}
                    {@const totalMetrics = Object.keys(analysisResultV2.metrics).length}
                    {@const criticalPct = (analysisResultV2.system_health.critical_metrics.length / totalMetrics * 100)}
                    {@const warningPct = (analysisResultV2.system_health.warning_metrics.length / totalMetrics * 100)}
                    {@const healthyPct = (analysisResultV2.system_health.healthy_metrics.length / totalMetrics * 100)}
                    
                    <div class="breakdown-item">
                      <span class="breakdown-label">Critical Metrics:</span>
                      <span class="breakdown-value">{analysisResultV2.system_health.critical_metrics.length} ({criticalPct.toFixed(1)}%)</span>
                      <div class="breakdown-bar">
                        <div class="breakdown-bar-fill critical" style="width: {criticalPct}%"></div>
                      </div>
                    </div>
                    <div class="breakdown-item">
                      <span class="breakdown-label">Warning Metrics:</span>
                      <span class="breakdown-value">{analysisResultV2.system_health.warning_metrics.length} ({warningPct.toFixed(1)}%)</span>
                      <div class="breakdown-bar">
                        <div class="breakdown-bar-fill warning" style="width: {warningPct}%"></div>
                      </div>
                    </div>
                    <div class="breakdown-item">
                      <span class="breakdown-label">Healthy Metrics:</span>
                      <span class="breakdown-value">{analysisResultV2.system_health.healthy_metrics.length} ({healthyPct.toFixed(1)}%)</span>
                      <div class="breakdown-bar">
                        <div class="breakdown-bar-fill healthy" style="width: {healthyPct}%"></div>
                      </div>
                    </div>
                  {/if}
                </div>
              </div>

              {#if analysisResultV2.system_health.top_concerns.length > 0}
                <div class="top-concerns-list">
                  <h4>Top Concerns</h4>
                  <div class="concerns-grid">
                    {#each analysisResultV2.system_health.top_concerns.slice(0, 5) as concern}
                      <div class="concern-card" class:critical={concern.severity === 'Critical'} class:high={concern.severity === 'High'}>
                        <div class="concern-header">
                          <span class="concern-indicator">{concern.indicator || '⚠️'}</span>
                          <span class="concern-severity">{concern.severity}</span>
                        </div>
                        <div class="concern-title">{concern.title || concern}</div>
                        <div class="concern-description">{concern.description || concern}</div>
                        {#if concern.affected_metrics && concern.affected_metrics.length > 0}
                          <div class="concern-metrics">
                            <span class="concern-metrics-label">Affected:</span>
                            {#each concern.affected_metrics.slice(0, 3) as metric}
                              <span class="concern-metric-tag">{metric}</span>
                            {/each}
                          </div>
                        {/if}
                        {#if concern.recommended_action}
                          <div class="concern-action">
                            <strong>Action:</strong> {concern.recommended_action}
                          </div>
                        {/if}
                      </div>
                    {/each}
                  </div>
                </div>
              {/if}
            </div>

            <!-- Metric Correlations -->
            {#if analysisResultV2.correlations.significant_relationships.length > 0}
              <div class="analysis-section correlations-section">
                <h3>
                  <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
                    <circle cx="5" cy="5" r="3"/>
                    <circle cx="19" cy="19" r="3"/>
                    <line x1="7.5" y1="7.5" x2="16.5" y2="16.5"/>
                  </svg>
                  Metric Correlations
                  <span class="corr-count">{analysisResultV2.correlations.significant_relationships.length}</span>
                </h3>
                <div class="correlations-grid">
                  {#each analysisResultV2.correlations.significant_relationships.slice(0, 6) as rel, i}
                    <div class="correlation-item" in:fly={{ x: -10, duration: 200, delay: i * 30 }}>
                      <div class="corr-metrics">
                        <span class="corr-metric">{rel.metrics[0]}</span>
                        <span class="corr-arrow">↔</span>
                        <span class="corr-metric">{rel.metrics[1]}</span>
                      </div>
                      <div class="corr-strength" style="--strength: {Math.abs(rel.strength) * 100}%">
                        <span class="strength-bar"></span>
                        <span class="strength-value">{(rel.strength * 100).toFixed(0)}%</span>
                      </div>
                      <p class="corr-desc">{rel.description}</p>
                    </div>
                  {/each}
                </div>
              </div>
            {/if}

            <!-- Metrics Analysis -->
            <div class="analysis-section metrics-section">
              <h3>
                <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
                  <rect x="3" y="3" width="7" height="9"/>
                  <rect x="14" y="3" width="7" height="5"/>
                  <rect x="14" y="12" width="7" height="9"/>
                  <rect x="3" y="16" width="7" height="5"/>
                </svg>
                Metrics Analysis
                <span class="metric-count">{Object.keys(analysisResultV2.metrics).length} tracked</span>
              </h3>
              <div class="metrics-analysis-grid">
                {#each Object.entries(analysisResultV2.metrics) as [name, metric], i}
                  {@const healthStatus = metric.health_score.status}
                  {@const isCritical = healthStatus === 'Critical'}
                  {@const isWarning = healthStatus === 'Poor' || healthStatus === 'Fair'}
                  {@const hasData = metric.raw_values && metric.raw_values.length > 0}
                  <div
                    class="metric-analysis-card"
                    class:selected={selectedMetricV2?.metric_name === name}
                    class:critical={isCritical}
                    class:warning={isWarning}
                    class:healthy={!isCritical && !isWarning}
                    on:click={() => selectMetricForDetailsV2(name)}
                    in:fly={{ y: 10, duration: 200, delay: i * 30 }}
                  >
                    <div class="metric-card-header">
                      <div class="metric-name-group">
                        <span class="metric-friendly-name">{metric.enhanced_info?.friendly_name || metric.display_name || name} <span class="metric-technical-name">({name})</span></span>
                        {#if metric.enhanced_info?.short_description}
                          <span class="metric-context-hint" title={metric.enhanced_info.short_description}>ℹ️</span>
                        {/if}
                      </div>
                      <span class="metric-health-status" class:excellent={metric.health_score.status === 'Excellent'} class:good={metric.health_score.status === 'Good'} class:fair={metric.health_score.status === 'Fair'} class:poor={metric.health_score.status === 'Poor'} class:critical={metric.health_score.status === 'Critical'}>
                        {metric.health_score.status}
                      </span>
                    </div>
                    <div class="metric-card-stats">
                      {#if metric.unit === 'count'}
                        <!-- For counters, show velocity (rate of change) -->
                        <span class="metric-value">{metric.statistics.velocity >= 0 ? '+' : ''}{metric.statistics.velocity.toFixed(1)}</span>
                        <span class="metric-unit">/iter</span>
                      {:else}
                        <!-- For gauges (%, etc), show the latest value -->
                        <span class="metric-value">{metric.statistics.last_value.toFixed(1)}</span>
                        <span class="metric-unit">{metric.unit}</span>
                      {/if}
                      <span class="metric-trend-indicator" class:up={metric.trend_analysis.trend_direction === 'Increasing'} class:down={metric.trend_analysis.trend_direction === 'Decreasing'} class:volatile={metric.trend_analysis.trend_direction === 'Volatile'}>
                        {#if metric.trend_analysis.trend_direction === 'Increasing'}📈{:else if metric.trend_analysis.trend_direction === 'Decreasing'}📉{:else if metric.trend_analysis.trend_direction === 'Volatile'}〰️{:else}➡️{/if}
                      </span>
                    </div>
                    
                    <!-- Rich Data Mini Stats -->
                    <div class="metric-mini-stats">
                      <div class="mini-stat">
                        <span class="mini-label">Samples</span>
                        <span class="mini-value">{metric.data_points || metric.raw_values?.length || 0}</span>
                      </div>
                      <div class="mini-stat">
                        <span class="mini-label">Range</span>
                        <span class="mini-value">{metric.statistics.min.toFixed(1)} - {metric.statistics.max.toFixed(1)}</span>
                      </div>
                      <div class="mini-stat">
                        <span class="mini-label">Mean</span>
                        <span class="mini-value">{metric.statistics.mean.toFixed(1)}</span>
                      </div>
                      <div class="mini-stat">
                        <span class="mini-label">CV%</span>
                        <span class="mini-value">{metric.statistics.coefficient_of_variation.toFixed(1)}%</span>
                      </div>
                    </div>
                    
                    {#if metric.dashboard_summary?.key_insight || metric.enhanced_info?.short_description}
                      <div class="metric-insight">
                        {metric.dashboard_summary?.key_insight || metric.enhanced_info?.short_description}
                      </div>
                    {/if}
                    {#if metric.anomaly_detection.anomalies.length > 0}
                      <span class="anomaly-badge" class:critical-anomaly={metric.anomaly_detection.anomalies.some(a => a.severity === 'Critical')}>
                        {metric.anomaly_detection.anomalies.length} anomalies
                      </span>
                    {/if}
                    <div class="sparkline">
                      <svg viewBox="0 0 100 30" preserveAspectRatio="none">
                        <polyline
                          fill="none"
                          stroke={isCritical ? 'var(--neon-red)' : isWarning ? 'var(--neon-orange)' : 'var(--neon-cyan)'}
                          stroke-width="1.5"
                          points={metric.sparkline.map((v, idx) => {
                            const x = (idx / Math.max(metric.sparkline.length - 1, 1)) * 100;
                            const min = Math.min(...metric.sparkline);
                            const max = Math.max(...metric.sparkline);
                            const range = max - min || 1;
                            const y = 28 - ((v - min) / range) * 26;
                            return `${x},${y}`;
                          }).join(' ')}
                        />
                      </svg>
                    </div>
                  </div>
                {/each}
              </div>
            </div>

            <!-- Variance Analysis Section -->
            {#if Object.keys(analysisResultV2.metrics).length > 0}
              {@const tempKeyMetrics = Object.entries(analysisResultV2.metrics)
                .filter(([_, m]) => m.raw_values && m.raw_values.length > 0)
                .slice(0, 10)}
              {#if tempKeyMetrics.length > 0}
                {@const keyMetrics = tempKeyMetrics}
                {@const maxIterations = Math.max(...keyMetrics.map(([_, m]) => m.raw_values?.length || 0), analysisResultV2.total_iterations)}
                {@const varianceMetrics = Object.entries(analysisResultV2.metrics).filter(([_, m]) => m.raw_values && m.raw_values.length > 0).map(([name, m]) => ({ name, metric: m, variance: m.statistics.variance, cv: m.statistics.coefficient_of_variation })).sort((a, b) => b.variance - a.variance).slice(0, 5)}
                
                <div class="analysis-section variance-section">
                  <h3>
                    <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
                      <path d="M3 3v18h18"/>
                      <path d="M7 12h10"/>
                      <path d="M7 8h14"/>
                      <path d="M7 16h6"/>
                    </svg>
                    Variance Analysis — <span class="neon-text">Iteration-by-Iteration Changes</span>
                    <span class="section-subtitle">What changed, when it changed, and by how much</span>
                  </h3>

                  <!-- Variance Summary Cards -->
                  {#if varianceMetrics.length > 0}
                    <div class="variance-summary-grid">
                      <div class="variance-summary-card">
                        <div class="variance-card-header">
                          <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
                            <path d="M12 2L2 7l10 5 10-5-10-5z"/>
                            <path d="M2 17l10 5 10-5"/>
                            <path d="M2 12l10 5 10-5"/>
                          </svg>
                          <span class="variance-card-title">Top Variance Metrics</span>
                        </div>
                        <div class="variance-card-content">
                          {#each varianceMetrics as { name, metric, variance, cv }}
                            <div class="variance-metric-item">
                              <div class="variance-metric-name">{metric.enhanced_info?.friendly_name || metric.display_name || name}</div>
                              <div class="variance-metric-stats">
                                <span class="variance-stat">
                                  <span class="variance-stat-label">Var:</span>
                                  <span class="variance-stat-value">{variance.toFixed(2)}</span>
                                </span>
                                <span class="variance-stat">
                                  <span class="variance-stat-label">CV:</span>
                                  <span class="variance-stat-value">{cv.toFixed(1)}%</span>
                                </span>
                              </div>
                            </div>
                          {/each}
                        </div>
                      </div>

                      <div class="variance-summary-card">
                        <div class="variance-card-header">
                          <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
                            <circle cx="12" cy="12" r="10"/>
                            <path d="M12 6v6l4 2"/>
                          </svg>
                          <span class="variance-card-title">Variance Statistics</span>
                        </div>
                        <div class="variance-card-content">
                          {#if analysisResultV2.metrics}
                            {@const allVariances = Object.values(analysisResultV2.metrics)
                              .filter(m => m.raw_values && m.raw_values.length > 0)
                              .map(m => m.statistics.variance)}
                            {@const avgVariance = allVariances.length > 0 ? allVariances.reduce((a, b) => a + b, 0) / allVariances.length : 0}
                            {@const maxVariance = allVariances.length > 0 ? Math.max(...allVariances) : 0}
                            {@const minVariance = allVariances.length > 0 ? Math.min(...allVariances) : 0}
                            {@const totalMetrics = allVariances.length}

                            <div class="variance-stat-row">
                              <span class="variance-stat-label">Total Metrics:</span>
                              <span class="variance-stat-value-large">{totalMetrics}</span>
                            </div>
                            <div class="variance-stat-row">
                              <span class="variance-stat-label">Avg Variance:</span>
                              <span class="variance-stat-value-large">{avgVariance.toFixed(2)}</span>
                            </div>
                            <div class="variance-stat-row">
                              <span class="variance-stat-label">Max Variance:</span>
                              <span class="variance-stat-value-large highlight">{maxVariance.toFixed(2)}</span>
                            </div>
                            <div class="variance-stat-row">
                              <span class="variance-stat-label">Min Variance:</span>
                              <span class="variance-stat-value-large">{minVariance.toFixed(2)}</span>
                            </div>
                          {/if}
                        </div>
                      </div>
                    </div>
                  {/if}
                  
                  <!-- Key Metrics Variance Table -->
                  <div class="variance-table-container" style="--iter-count: {maxIterations}">
                    <div class="variance-table-header">
                      <div class="vt-col-metric">Metric</div>
                      <div class="vt-col-stats">Stats</div>
                      {#each Array(maxIterations) as _, iter}
                        <div class="vt-col-iter">Iter {iter + 1}</div>
                      {/each}
                      <div class="vt-col-change">Total Δ</div>
                      <div class="vt-col-trend">Trend</div>
                    </div>
                    
                    {#each keyMetrics as [name, metric]}
                      {@const values = metric.raw_values || []}
                      {@const deltas = values.map((v, i) => i > 0 ? v - values[i-1] : 0)}
                      {@const totalDelta = values.length > 0 ? values[values.length - 1] - values[0] : 0}
                      {@const avgDelta = deltas.length > 0 ? deltas.reduce((a, b) => a + b, 0) / deltas.length : 0}
                      
                      <div class="variance-table-row" class:critical={metric.health_score.status === 'Critical'} class:warning={metric.health_score.status === 'Poor' || metric.health_score.status === 'Fair'}>
                        <div class="vt-col-metric">
                          <div class="vt-metric-name">{metric.enhanced_info?.friendly_name || metric.display_name || name}</div>
                          <div class="vt-metric-unit">{metric.unit}</div>
                        </div>
                        <div class="vt-col-stats">
                          <div class="vt-stat-item">
                            <span class="vt-stat-label">Min:</span>
                            <span class="vt-stat-value">{metric.statistics.min.toFixed(1)}</span>
                          </div>
                          <div class="vt-stat-item">
                            <span class="vt-stat-label">Max:</span>
                            <span class="vt-stat-value">{metric.statistics.max.toFixed(1)}</span>
                          </div>
                          <div class="vt-stat-item">
                            <span class="vt-stat-label">Mean:</span>
                            <span class="vt-stat-value">{metric.statistics.mean.toFixed(1)}</span>
                          </div>
                          <div class="vt-stat-item">
                            <span class="vt-stat-label">StdDev:</span>
                            <span class="vt-stat-value">{metric.statistics.std_dev.toFixed(1)}</span>
                          </div>
                        </div>
                        {#each Array(maxIterations) as _, iter}
                          {@const value = values[iter] !== undefined ? values[iter] : null}
                          {@const delta = iter > 0 && values[iter] !== undefined && values[iter-1] !== undefined ? values[iter] - values[iter-1] : null}
                          <div class="vt-col-iter">
                            {#if value !== null}
                              <div class="vt-value">{value.toFixed(metric.unit === 'count' ? 0 : 1)}</div>
                              {#if delta !== null && delta !== 0}
                                <div class="vt-delta" class:positive={delta > 0} class:negative={delta < 0}>
                                  {delta > 0 ? '+' : ''}{delta.toFixed(1)}
                                </div>
                              {/if}
                            {:else}
                              <div class="vt-value empty">—</div>
                            {/if}
                          </div>
                        {/each}
                        <div class="vt-col-change">
                          <div class="vt-total-delta" class:positive={totalDelta > 0} class:negative={totalDelta < 0}>
                            {totalDelta > 0 ? '+' : ''}{totalDelta.toFixed(1)}
                          </div>
                          <div class="vt-avg-delta">Avg: {avgDelta > 0 ? '+' : ''}{avgDelta.toFixed(1)}/iter</div>
                        </div>
                        <div class="vt-col-trend">
                          <div class="vt-trend-indicator" class:up={metric.trend_analysis.trend_direction === 'Increasing'} class:down={metric.trend_analysis.trend_direction === 'Decreasing'} class:volatile={metric.trend_analysis.trend_direction === 'Volatile'}>
                            {#if metric.trend_analysis.trend_direction === 'Increasing'}📈{:else if metric.trend_analysis.trend_direction === 'Decreasing'}📉{:else if metric.trend_analysis.trend_direction === 'Volatile'}〰️{:else}➡️{/if}
                          </div>
                          <div class="vt-trend-strength">{metric.trend_analysis.trend_strength}</div>
                          <div class="vt-r-squared">R²: {metric.trend_analysis.linear.r_squared.toFixed(3)}</div>
                        </div>
                      </div>
                    {/each}
                  </div>
                </div>
              {/if}
            {/if}

            <!-- Selected Metric Details -->
            {#if selectedMetricV2}
              <div class="analysis-section metric-detail-section" in:slide={{ duration: 300 }} use:scrollIntoViewOnMount>
                <div class="metric-detail-header">
                  <h3>
                    <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
                      <circle cx="12" cy="12" r="10"/>
                      <path d="M12 16v-4"/>
                      <path d="M12 8h.01"/>
                    </svg>
                    <div class="detail-title-group">
                      <span class="detail-friendly-name">{selectedMetricV2.enhanced_info?.friendly_name || selectedMetricV2.display_name || selectedMetricV2.metric_name} <span class="detail-technical-name">({selectedMetricV2.metric_name})</span></span>
                    </div>
                  </h3>
                  <button class="close-detail-btn" on:click={() => selectedMetricV2 = null}>
                    <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
                      <line x1="18" y1="6" x2="6" y2="18"/>
                      <line x1="6" y1="6" x2="18" y2="18"/>
                    </svg>
                  </button>
                </div>

                <!-- Context Sections -->
                {#if selectedMetricV2.enhanced_info}
                  <div class="detail-context-grid">
                    <div class="context-box what-this-means">
                      <h4>📖 What This Means</h4>
                      <p>{selectedMetricV2.enhanced_info.detailed_description || selectedMetricV2.enhanced_info.short_description}</p>
                    </div>
                    <div class="context-box why-it-matters">
                      <h4>⚡ Why It Matters</h4>
                      <p>{selectedMetricV2.enhanced_info.why_it_matters}</p>
                    </div>
                    <div class="context-box what-to-watch">
                      <h4>👁️ What to Watch</h4>
                      <p>{selectedMetricV2.enhanced_info.what_to_watch}</p>
                    </div>
                  </div>
                {/if}

                <!-- Current Assessment -->
                <div class="detail-assessment">
                  <h4>📊 Current Assessment</h4>
                  <div class="assessment-grid">
                    <div class="assessment-item">
                      <span class="assessment-label">{selectedMetricV2.unit === 'count' ? 'Rate of Change' : 'Current Value'}</span>
                      {#if selectedMetricV2.unit === 'count'}
                        <span class="assessment-value">{selectedMetricV2.statistics.velocity >= 0 ? '+' : ''}{selectedMetricV2.statistics.velocity.toFixed(1)} <small>/iter</small></span>
                      {:else}
                        <span class="assessment-value">{selectedMetricV2.statistics.last_value.toFixed(1)} <small>{selectedMetricV2.unit}</small></span>
                      {/if}
                    </div>
                    <div class="assessment-item">
                      <span class="assessment-label">Health Score</span>
                      <span class="assessment-value" style="color: {getHealthColor(selectedMetricV2.health_score.overall_score)}">{selectedMetricV2.health_score.overall_score.toFixed(0)}/100</span>
                    </div>
                    <div class="assessment-item">
                      <span class="assessment-label">Status</span>
                      <span class="assessment-badge" class:critical={selectedMetricV2.health_score.status === 'Critical'} class:warning={selectedMetricV2.health_score.status === 'Poor' || selectedMetricV2.health_score.status === 'Fair'} class:healthy={selectedMetricV2.health_score.status === 'Good' || selectedMetricV2.health_score.status === 'Excellent'}>
                        {selectedMetricV2.health_score.status}
                      </span>
                    </div>
                    <div class="assessment-item">
                      <span class="assessment-label">Trend</span>
                      <span class="assessment-value">
                        {#if selectedMetricV2.trend_analysis.trend_direction === 'Increasing'}📈{:else if selectedMetricV2.trend_analysis.trend_direction === 'Decreasing'}📉{:else if selectedMetricV2.trend_analysis.trend_direction === 'Volatile'}〰️{:else}➡️{/if}
                        {selectedMetricV2.trend_analysis.trend_direction}
                      </span>
                    </div>
                  </div>
                </div>

                <!-- Large Trend Chart -->
                {#if selectedMetricV2.raw_values && selectedMetricV2.raw_values.length > 0}
                  {@const values = selectedMetricV2.raw_values}
                  {@const min = Math.min(...values)}
                  {@const max = Math.max(...values)}
                  {@const range = max - min || 1}
                  {@const width = 800}
                  {@const height = 200}
                  {@const padding = 20}
                  {@const chartWidth = width - padding * 2}
                  {@const chartHeight = height - padding * 2}
                  
                  <div class="detail-trend-chart">
                    <h4>📈 Trend Visualization</h4>
                    <div class="trend-chart-container">
                      <svg class="trend-chart" viewBox="0 0 800 200" preserveAspectRatio="none">
                        
                        <!-- Grid lines -->
                        {#each Array(5) as _, i}
                          {@const y = padding + (chartHeight / 4) * i}
                          <line x1={padding} y1={y} x2={width - padding} y2={y} stroke="rgba(255,255,255,0.05)" stroke-width="1" />
                        {/each}
                        
                        <!-- Mean line -->
                        <line x1={padding} y1={padding + chartHeight - ((selectedMetricV2.statistics.mean - min) / range) * chartHeight} 
                              x2={width - padding} y2={padding + chartHeight - ((selectedMetricV2.statistics.mean - min) / range) * chartHeight}
                              stroke="rgba(0,245,255,0.3)" stroke-width="1" stroke-dasharray="4,4" />
                        
                        <!-- Data line -->
                        <polyline
                          fill="none"
                          stroke={selectedMetricV2.health_score.status === 'Critical' ? 'var(--neon-red)' : selectedMetricV2.health_score.status === 'Poor' || selectedMetricV2.health_score.status === 'Fair' ? 'var(--neon-orange)' : 'var(--neon-cyan)'}
                          stroke-width="2.5"
                          points={values.map((v, idx) => {
                            const x = padding + (idx / Math.max(values.length - 1, 1)) * chartWidth;
                            const y = padding + chartHeight - ((v - min) / range) * chartHeight;
                            return `${x},${y}`;
                          }).join(' ')}
                        />
                        
                        <!-- Data points -->
                        {#each values as value, idx}
                          {@const x = padding + (idx / Math.max(values.length - 1, 1)) * chartWidth}
                          {@const y = padding + chartHeight - ((value - min) / range) * chartHeight}
                          {@const isAnomaly = selectedMetricV2.anomaly_detection.anomalies.some(a => a.iteration === idx + 1)}
                          <circle cx={x} cy={y} r={isAnomaly ? "4" : "3"} 
                                  fill={isAnomaly ? 'var(--neon-red)' : selectedMetricV2.health_score.status === 'Critical' ? 'var(--neon-red)' : selectedMetricV2.health_score.status === 'Poor' || selectedMetricV2.health_score.status === 'Fair' ? 'var(--neon-orange)' : 'var(--neon-cyan)'} 
                                  stroke="rgba(0,0,0,0.3)" stroke-width="1" />
                        {/each}
                        
                        <!-- Trend line (linear regression) -->
                        {#if selectedMetricV2.trend_analysis.linear.r_squared > 0.3}
                          {@const slope = selectedMetricV2.trend_analysis.linear.slope}
                          {@const intercept = selectedMetricV2.trend_analysis.linear.intercept}
                          {@const firstY = padding + chartHeight - ((intercept - min) / range) * chartHeight}
                          {@const lastY = padding + chartHeight - (((intercept + slope * (values.length - 1)) - min) / range) * chartHeight}
                          <line x1={padding} y1={firstY} x2={width - padding} y2={lastY}
                                stroke="rgba(255,255,255,0.4)" stroke-width="1.5" stroke-dasharray="6,3" opacity="0.6" />
                        {/if}
                      </svg>
                      <div class="chart-legend">
                        <div class="legend-item">
                          <span class="legend-color" style="background: {selectedMetricV2.health_score.status === 'Critical' ? 'var(--neon-red)' : selectedMetricV2.health_score.status === 'Poor' || selectedMetricV2.health_score.status === 'Fair' ? 'var(--neon-orange)' : 'var(--neon-cyan)'}"></span>
                          <span>Data Values</span>
                        </div>
                        <div class="legend-item">
                          <span class="legend-color" style="background: rgba(0,245,255,0.3); border: 1px dashed rgba(0,245,255,0.5);"></span>
                          <span>Mean: {selectedMetricV2.statistics.mean.toFixed(2)}</span>
                        </div>
                        {#if selectedMetricV2.trend_analysis.linear.r_squared > 0.3}
                          <div class="legend-item">
                            <span class="legend-color" style="background: rgba(255,255,255,0.4); border: 1px dashed rgba(255,255,255,0.6);"></span>
                            <span>Trend Line (R²: {selectedMetricV2.trend_analysis.linear.r_squared.toFixed(3)})</span>
                          </div>
                        {/if}
                        {#if selectedMetricV2.anomaly_detection.anomalies.length > 0}
                          <div class="legend-item">
                            <span class="legend-color" style="background: var(--neon-red);"></span>
                            <span>Anomalies ({selectedMetricV2.anomaly_detection.anomalies.length})</span>
                          </div>
                        {/if}
                      </div>
                      <div class="chart-axis-labels">
                        <div class="axis-label-left">Max: {max.toFixed(2)}</div>
                        <div class="axis-label-left">Mean: {selectedMetricV2.statistics.mean.toFixed(2)}</div>
                        <div class="axis-label-left">Min: {min.toFixed(2)}</div>
                      </div>
                    </div>
                  </div>
                {/if}

                <!-- Related Metrics -->
                {#if selectedMetricV2 && analysisResultV2?.correlations?.significant_relationships?.length > 0}
                  {@const currentMetricName = selectedMetricV2.metric_name}
                  {@const relatedMetrics = analysisResultV2.correlations.significant_relationships.filter(r => r.metrics[0] === currentMetricName || r.metrics[1] === currentMetricName)}
                  {#if relatedMetrics.length > 0}
                    <div class="detail-related">
                      <h4>🔗 Related Metrics</h4>
                      <div class="related-metrics-list">
                        {#each relatedMetrics.slice(0, 3) as rel}
                          {@const otherMetric = rel.metrics[0] === currentMetricName ? rel.metrics[1] : rel.metrics[0]}
                          <div class="related-metric-item">
                            <span class="related-metric-name">{otherMetric}</span>
                            <span class="related-metric-strength">Correlation: {(rel.strength * 100).toFixed(0)}%</span>
                            <p class="related-metric-desc">{rel.description}</p>
                          </div>
                        {/each}
                      </div>
                    </div>
                  {/if}
                {/if}

                <!-- Risk Factors -->
                {#if selectedMetricV2.health_score.risk_factors.length > 0}
                  <div class="detail-risks">
                    <h4>⚠️ Risk Assessment</h4>
                    <div class="risk-factors-list">
                      {#each selectedMetricV2.health_score.risk_factors as factor}
                        <div class="risk-factor-item" style="border-color: {getRiskSeverityColorV2(factor.severity)}">
                          <span class="rf-severity" style="color: {getRiskSeverityColorV2(factor.severity)}">{factor.severity}</span>
                          <span class="rf-factor">{factor.factor}</span>
                          <p class="rf-desc">{factor.description}</p>
                          <p class="rf-mitigation">💡 {factor.mitigation}</p>
                        </div>
                      {/each}
                    </div>
                  </div>
                {/if}

                <!-- Iteration-by-Iteration Values Table -->
                {#if selectedMetricV2.raw_values && selectedMetricV2.raw_values.length > 0}
                  <div class="detail-iterations">
                    <h4>📊 Iteration-by-Iteration Values</h4>
                    <div class="iterations-table">
                      <div class="iter-table-header">
                        <div class="iter-col">Iter</div>
                        <div class="iter-col">Value</div>
                        <div class="iter-col">Change</div>
                        <div class="iter-col">% Change</div>
                        <div class="iter-col">Timestamp</div>
                        <div class="iter-col">Chart</div>
                      </div>
                      {#each selectedMetricV2.raw_values as value, idx}
                        {@const prevValue = idx > 0 ? selectedMetricV2.raw_values[idx - 1] : null}
                        {@const delta = prevValue !== null ? value - prevValue : null}
                        {@const pctChange = prevValue !== null && prevValue !== 0 && delta !== null ? ((delta / prevValue) * 100) : null}
                        {@const timestamp = selectedMetricV2.timestamps && selectedMetricV2.timestamps[idx] ? selectedMetricV2.timestamps[idx] : ''}
                        {@const isAnomaly = selectedMetricV2.anomaly_detection.anomalies.some(a => a.iteration === idx + 1)}
                        {@const chartMin = Math.min(...selectedMetricV2.raw_values)}
                        {@const chartMax = Math.max(...selectedMetricV2.raw_values)}
                        {@const chartRange = chartMax - chartMin || 1}
                        {@const chartY = 18 - ((value - chartMin) / chartRange) * 16}
                        <div class="iter-table-row" class:anomaly={isAnomaly}>
                          <div class="iter-col">{idx + 1}</div>
                          <div class="iter-col">
                            <span class="iter-value">{value.toFixed(selectedMetricV2.unit === 'count' ? 0 : 2)}</span>
                            <span class="iter-unit">{selectedMetricV2.unit}</span>
                          </div>
                          <div class="iter-col">
                            {#if delta !== null}
                              <span class="iter-delta" class:positive={delta > 0} class:negative={delta < 0}>
                                {delta > 0 ? '+' : ''}{delta.toFixed(selectedMetricV2.unit === 'count' ? 0 : 2)}
                              </span>
                            {:else}
                              <span class="iter-delta empty">—</span>
                            {/if}
                          </div>
                          <div class="iter-col">
                            {#if pctChange !== null}
                              <span class="iter-pct" class:positive={pctChange > 0} class:negative={pctChange < 0}>
                                {pctChange > 0 ? '+' : ''}{pctChange.toFixed(1)}%
                              </span>
                            {:else}
                              <span class="iter-pct empty">—</span>
                            {/if}
                          </div>
                          <div class="iter-col">
                            <span class="iter-timestamp">{timestamp || 'N/A'}</span>
                          </div>
                          <div class="iter-col">
                            <div class="iter-mini-chart">
                              <svg viewBox="0 0 100 20" preserveAspectRatio="none">
                                <circle cx="50" cy={chartY} r="2" fill={isAnomaly ? 'var(--neon-red)' : 'var(--neon-cyan)'} />
                                {#if idx > 0}
                                  {@const prevY = 18 - ((selectedMetricV2.raw_values[idx - 1] - chartMin) / chartRange) * 16}
                                  <line x1="50" y1={prevY} x2="50" y2={chartY} stroke={isAnomaly ? 'var(--neon-red)' : 'var(--neon-cyan)'} stroke-width="1" opacity="0.5" />
                                {/if}
                              </svg>
                            </div>
                          </div>
                        </div>
                      {/each}
                    </div>
                  </div>
                {/if}

                <!-- Rich Statistical Breakdown -->
                <div class="detail-stats-rich">
                  <h4>📈 Comprehensive Statistics</h4>
                  <div class="stats-rich-grid">
                    <div class="stats-rich-section">
                      <h5>Basic Statistics</h5>
                      <div class="stats-rich-table">
                        <div class="stat-rich-row">
                          <span class="stat-rich-label">Sample Count</span>
                          <span class="stat-rich-value">{selectedMetricV2.statistics.count}</span>
                          <span class="stat-rich-context">Total data points collected</span>
                        </div>
                        <div class="stat-rich-row">
                          <span class="stat-rich-label">Minimum</span>
                          <span class="stat-rich-value">{selectedMetricV2.statistics.min.toFixed(2)}</span>
                          <span class="stat-rich-context">Lowest observed value</span>
                        </div>
                        <div class="stat-rich-row">
                          <span class="stat-rich-label">Maximum</span>
                          <span class="stat-rich-value">{selectedMetricV2.statistics.max.toFixed(2)}</span>
                          <span class="stat-rich-context">Highest observed value</span>
                        </div>
                        <div class="stat-rich-row">
                          <span class="stat-rich-label">Range</span>
                          <span class="stat-rich-value">{selectedMetricV2.statistics.range.toFixed(2)}</span>
                          <span class="stat-rich-context">Max - Min spread</span>
                        </div>
                        <div class="stat-rich-row">
                          <span class="stat-rich-label">Mean (Average)</span>
                          <span class="stat-rich-value">{selectedMetricV2.statistics.mean.toFixed(2)}</span>
                          <span class="stat-rich-context">Arithmetic average</span>
                        </div>
                        <div class="stat-rich-row">
                          <span class="stat-rich-label">Median</span>
                          <span class="stat-rich-value">{selectedMetricV2.statistics.median.toFixed(2)}</span>
                          <span class="stat-rich-context">Middle value (50th percentile)</span>
                        </div>
                        {#if selectedMetricV2.statistics.mode !== null}
                          <div class="stat-rich-row">
                            <span class="stat-rich-label">Mode</span>
                            <span class="stat-rich-value">{selectedMetricV2.statistics.mode.toFixed(2)}</span>
                            <span class="stat-rich-context">Most frequent value</span>
                          </div>
                        {/if}
                      </div>
                    </div>
                    
                    <div class="stats-rich-section">
                      <h5>Dispersion & Variability</h5>
                      <div class="stats-rich-table">
                        <div class="stat-rich-row">
                          <span class="stat-rich-label">Standard Deviation</span>
                          <span class="stat-rich-value">{selectedMetricV2.statistics.std_dev.toFixed(2)}</span>
                          <span class="stat-rich-context">Spread around mean</span>
                        </div>
                        <div class="stat-rich-row">
                          <span class="stat-rich-label">Variance</span>
                          <span class="stat-rich-value">{selectedMetricV2.statistics.variance.toFixed(2)}</span>
                          <span class="stat-rich-context">StdDev² - measure of variability</span>
                        </div>
                        <div class="stat-rich-row">
                          <span class="stat-rich-label">Coefficient of Variation</span>
                          <span class="stat-rich-value">{selectedMetricV2.statistics.coefficient_of_variation.toFixed(1)}%</span>
                          <span class="stat-rich-context">Relative variability (CV% = StdDev/Mean × 100)</span>
                        </div>
                        <div class="stat-rich-row">
                          <span class="stat-rich-label">Mean Absolute Deviation</span>
                          <span class="stat-rich-value">{selectedMetricV2.statistics.mean_absolute_deviation.toFixed(2)}</span>
                          <span class="stat-rich-context">Average deviation from mean</span>
                        </div>
                        <div class="stat-rich-row">
                          <span class="stat-rich-label">Interquartile Range (IQR)</span>
                          <span class="stat-rich-value">{selectedMetricV2.statistics.iqr.toFixed(2)}</span>
                          <span class="stat-rich-context">Q3 - Q1 (middle 50% spread)</span>
                        </div>
                        <div class="stat-rich-row">
                          <span class="stat-rich-label">Standard Error</span>
                          <span class="stat-rich-value">{selectedMetricV2.statistics.std_error.toFixed(2)}</span>
                          <span class="stat-rich-context">StdDev / √n - sampling error estimate</span>
                        </div>
                      </div>
                    </div>
                    
                    <div class="stats-rich-section">
                      <h5>Percentiles</h5>
                      <div class="stats-rich-table">
                        <div class="stat-rich-row">
                          <span class="stat-rich-label">P1</span>
                          <span class="stat-rich-value">{selectedMetricV2.statistics.percentiles.p1.toFixed(2)}</span>
                          <span class="stat-rich-context">1st percentile</span>
                        </div>
                        <div class="stat-rich-row">
                          <span class="stat-rich-label">P5</span>
                          <span class="stat-rich-value">{selectedMetricV2.statistics.percentiles.p5.toFixed(2)}</span>
                          <span class="stat-rich-context">5th percentile</span>
                        </div>
                        <div class="stat-rich-row">
                          <span class="stat-rich-label">P25 (Q1)</span>
                          <span class="stat-rich-value">{selectedMetricV2.statistics.percentiles.p25.toFixed(2)}</span>
                          <span class="stat-rich-context">Lower quartile</span>
                        </div>
                        <div class="stat-rich-row">
                          <span class="stat-rich-label">P50 (Median)</span>
                          <span class="stat-rich-value">{selectedMetricV2.statistics.percentiles.p50.toFixed(2)}</span>
                          <span class="stat-rich-context">Median</span>
                        </div>
                        <div class="stat-rich-row">
                          <span class="stat-rich-label">P75 (Q3)</span>
                          <span class="stat-rich-value">{selectedMetricV2.statistics.percentiles.p75.toFixed(2)}</span>
                          <span class="stat-rich-context">Upper quartile</span>
                        </div>
                        <div class="stat-rich-row">
                          <span class="stat-rich-label">P95</span>
                          <span class="stat-rich-value">{selectedMetricV2.statistics.percentiles.p95.toFixed(2)}</span>
                          <span class="stat-rich-context">95th percentile</span>
                        </div>
                        <div class="stat-rich-row">
                          <span class="stat-rich-label">P99</span>
                          <span class="stat-rich-value">{selectedMetricV2.statistics.percentiles.p99.toFixed(2)}</span>
                          <span class="stat-rich-context">99th percentile</span>
                        </div>
                      </div>
                    </div>
                    
                    <div class="stats-rich-section">
                      <h5>Distribution Shape</h5>
                      <div class="stats-rich-table">
                        <div class="stat-rich-row">
                          <span class="stat-rich-label">Skewness</span>
                          <span class="stat-rich-value">{selectedMetricV2.statistics.skewness.toFixed(3)}</span>
                          <span class="stat-rich-context">{selectedMetricV2.statistics.skewness > 0.5 ? 'Right-skewed' : selectedMetricV2.statistics.skewness < -0.5 ? 'Left-skewed' : 'Symmetric'}</span>
                        </div>
                        <div class="stat-rich-row">
                          <span class="stat-rich-label">Kurtosis</span>
                          <span class="stat-rich-value">{selectedMetricV2.statistics.kurtosis.toFixed(3)}</span>
                          <span class="stat-rich-context">Peak/tail shape measure</span>
                        </div>
                        <div class="stat-rich-row">
                          <span class="stat-rich-label">Excess Kurtosis</span>
                          <span class="stat-rich-value">{selectedMetricV2.statistics.excess_kurtosis.toFixed(3)}</span>
                          <span class="stat-rich-context">{selectedMetricV2.statistics.excess_kurtosis > 0 ? 'Heavy-tailed' : 'Light-tailed'}</span>
                        </div>
                        <div class="stat-rich-row">
                          <span class="stat-rich-label">Trimmed Mean (10%)</span>
                          <span class="stat-rich-value">{selectedMetricV2.statistics.trimmed_mean_10.toFixed(2)}</span>
                          <span class="stat-rich-context">Mean excluding outliers</span>
                        </div>
                        <div class="stat-rich-row">
                          <span class="stat-rich-label">Winsorized Mean (10%)</span>
                          <span class="stat-rich-value">{selectedMetricV2.statistics.winsorized_mean_10.toFixed(2)}</span>
                          <span class="stat-rich-context">Mean with outliers capped</span>
                        </div>
                        <div class="stat-rich-row">
                          <span class="stat-rich-label">Median Absolute Dev</span>
                          <span class="stat-rich-value">{selectedMetricV2.statistics.median_absolute_deviation.toFixed(2)}</span>
                          <span class="stat-rich-context">Robust dispersion measure</span>
                        </div>
                      </div>
                    </div>
                    
                    {#if selectedMetricV2.unit === 'count'}
                      <div class="stats-rich-section">
                        <h5>Counter-Specific Metrics</h5>
                        <div class="stats-rich-table">
                          <div class="stat-rich-row">
                            <span class="stat-rich-label">Velocity</span>
                            <span class="stat-rich-value">{selectedMetricV2.statistics.velocity >= 0 ? '+' : ''}{selectedMetricV2.statistics.velocity.toFixed(2)}/iter</span>
                            <span class="stat-rich-context">Rate of change per iteration</span>
                          </div>
                          <div class="stat-rich-row">
                            <span class="stat-rich-label">Acceleration</span>
                            <span class="stat-rich-value">{selectedMetricV2.statistics.acceleration >= 0 ? '+' : ''}{selectedMetricV2.statistics.acceleration.toFixed(2)}/iter²</span>
                            <span class="stat-rich-context">Change in velocity</span>
                          </div>
                          <div class="stat-rich-row">
                            <span class="stat-rich-label">Total Delta</span>
                            <span class="stat-rich-value">{selectedMetricV2.statistics.total_delta >= 0 ? '+' : ''}{selectedMetricV2.statistics.total_delta.toFixed(0)}</span>
                            <span class="stat-rich-context">Total change across all iterations</span>
                          </div>
                          <div class="stat-rich-row">
                            <span class="stat-rich-label">Growth Rate</span>
                            <span class="stat-rich-value">{selectedMetricV2.statistics.growth_rate_percent.toFixed(2)}%</span>
                            <span class="stat-rich-context">Percentage growth rate</span>
                          </div>
                          <div class="stat-rich-row">
                            <span class="stat-rich-label">Compound Growth</span>
                            <span class="stat-rich-value">{selectedMetricV2.statistics.compound_growth_rate.toFixed(2)}%</span>
                            <span class="stat-rich-context">Compounded growth rate</span>
                          </div>
                        </div>
                      </div>
                    {/if}
                    
                    <div class="stats-rich-section">
                      <h5>Confidence Intervals</h5>
                      <div class="stats-rich-table">
                        <div class="stat-rich-row">
                          <span class="stat-rich-label">95% CI Lower</span>
                          <span class="stat-rich-value">{selectedMetricV2.statistics.ci_95_lower.toFixed(2)}</span>
                          <span class="stat-rich-context">Lower bound (95% confidence)</span>
                        </div>
                        <div class="stat-rich-row">
                          <span class="stat-rich-label">95% CI Upper</span>
                          <span class="stat-rich-value">{selectedMetricV2.statistics.ci_95_upper.toFixed(2)}</span>
                          <span class="stat-rich-context">Upper bound (95% confidence)</span>
                        </div>
                        <div class="stat-rich-row">
                          <span class="stat-rich-label">99% CI Lower</span>
                          <span class="stat-rich-value">{selectedMetricV2.statistics.ci_99_lower.toFixed(2)}</span>
                          <span class="stat-rich-context">Lower bound (99% confidence)</span>
                        </div>
                        <div class="stat-rich-row">
                          <span class="stat-rich-label">99% CI Upper</span>
                          <span class="stat-rich-value">{selectedMetricV2.statistics.ci_99_upper.toFixed(2)}</span>
                          <span class="stat-rich-context">Upper bound (99% confidence)</span>
                        </div>
                      </div>
                    </div>
                  </div>
                </div>

                <!-- Technical Statistics -->
                <details class="detail-technical">
                  <summary><h4>📈 Technical Statistics</h4></summary>
                  <div class="technical-grid">
                    <div class="tech-section">
                      <h5>Statistics</h5>
                      <div class="stats-table">
                        <div class="stat-row"><span>Samples</span><span>{selectedMetricV2.statistics.count}</span></div>
                        {#if selectedMetricV2.unit === 'count'}
                          <div class="stat-row"><span>Velocity</span><span>{selectedMetricV2.statistics.velocity >= 0 ? '+' : ''}{selectedMetricV2.statistics.velocity.toFixed(2)}/iter</span></div>
                          <div class="stat-row"><span>Total Delta</span><span>{selectedMetricV2.statistics.total_delta >= 0 ? '+' : ''}{selectedMetricV2.statistics.total_delta.toFixed(0)}</span></div>
                          <div class="stat-row"><span>Last Value</span><span>{selectedMetricV2.statistics.last_value.toLocaleString()}</span></div>
                        {:else}
                          <div class="stat-row"><span>Min / Max</span><span>{selectedMetricV2.statistics.min.toFixed(2)} / {selectedMetricV2.statistics.max.toFixed(2)}</span></div>
                          <div class="stat-row"><span>Mean</span><span>{selectedMetricV2.statistics.mean.toFixed(2)}</span></div>
                          <div class="stat-row"><span>Last Value</span><span>{selectedMetricV2.statistics.last_value.toFixed(2)}</span></div>
                        {/if}
                        <div class="stat-row"><span>Std Dev</span><span>{selectedMetricV2.statistics.std_dev.toFixed(2)}</span></div>
                        <div class="stat-row"><span>CV%</span><span>{selectedMetricV2.statistics.coefficient_of_variation.toFixed(1)}%</span></div>
                      </div>
                    </div>
                    <div class="tech-section">
                      <h5>Trend Analysis</h5>
                      <div class="stats-table">
                        <div class="stat-row"><span>Direction</span><span>{selectedMetricV2.trend_analysis.trend_direction}</span></div>
                        <div class="stat-row"><span>Strength</span><span>{selectedMetricV2.trend_analysis.trend_strength}</span></div>
                        <div class="stat-row"><span>R²</span><span>{selectedMetricV2.trend_analysis.linear.r_squared.toFixed(4)}</span></div>
                        <div class="stat-row"><span>Consistency</span><span>{selectedMetricV2.trend_analysis.trend_consistency.toFixed(1)}%</span></div>
                      </div>
                    </div>
                    <div class="tech-section">
                      <h5>Health Components</h5>
                      <div class="stats-table">
                        <div class="stat-row"><span>Overall</span><span style="color: {getHealthColor(selectedMetricV2.health_score.overall_score)}">{selectedMetricV2.health_score.overall_score.toFixed(0)}</span></div>
                        <div class="stat-row"><span>Stability</span><span>{selectedMetricV2.health_score.component_scores.stability_score.toFixed(0)}</span></div>
                        <div class="stat-row"><span>Trend</span><span>{selectedMetricV2.health_score.component_scores.trend_score.toFixed(0)}</span></div>
                        <div class="stat-row"><span>Threshold</span><span>{selectedMetricV2.health_score.component_scores.threshold_score.toFixed(0)}</span></div>
                      </div>
                    </div>
                    <div class="tech-section">
                      <h5>Change Analysis</h5>
                      <div class="stats-table">
                        <div class="stat-row"><span>Total Change</span><span>{selectedMetricV2.diff_analysis.total_change.toFixed(2)}</span></div>
                        <div class="stat-row"><span>Avg Change</span><span>{selectedMetricV2.diff_analysis.average_change.toFixed(2)}</span></div>
                        <div class="stat-row"><span>Max Single</span><span>{selectedMetricV2.diff_analysis.max_single_change.toFixed(2)}</span></div>
                        <div class="stat-row"><span>Volatility</span><span>{selectedMetricV2.diff_analysis.volatility_score.toFixed(1)}</span></div>
                      </div>
                    </div>
                  </div>
                </details>

                <!-- Anomalies -->
                {#if selectedMetricV2.anomaly_detection.anomalies.length > 0}
                  <div class="detail-anomalies">
                    <h4>Detected Anomalies ({selectedMetricV2.anomaly_detection.anomalies.length})</h4>
                    <div class="anomalies-list">
                      {#each selectedMetricV2.anomaly_detection.anomalies.slice(0, 10) as anomaly}
                        <div class="anomaly-item severity-{anomaly.severity.toLowerCase()}">
                          <span class="anom-iter">Iter {anomaly.iteration}</span>
                          <span class="anom-value">{anomaly.value.toFixed(2)}</span>
                          <span class="anom-type">{anomaly.anomaly_type}</span>
                          <span class="anom-severity">{anomaly.severity}</span>
                        </div>
                      {/each}
                    </div>
                  </div>
                {/if}
              </div>
            {/if}

            <!-- Monitoring Recommendations -->
            {#if analysisResultV2.executive_summary.monitoring_recommendations.length > 0}
              <div class="analysis-section monitoring-section">
                <h3>
                  <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
                    <polyline points="9 11 12 14 22 4"/>
                    <path d="M21 12v7a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h11"/>
                  </svg>
                  Monitoring Recommendations
                </h3>
                <ol class="recommendations-list">
                  {#each analysisResultV2.executive_summary.monitoring_recommendations as rec, i}
                    <li in:fly={{ x: -10, duration: 200, delay: i * 50 }}>{rec}</li>
                  {/each}
                </ol>
              </div>
            {/if}
          </div>
        </div>
      {:else if !connectionStatus.connected}
        <!-- Welcome State -->
        <div class="welcome-state" in:fade={{ duration: 500, delay: 300 }}>
          <div class="welcome-visual">
            <div class="hex-container">
              {#each Array(6) as _, i}
                <div class="hex" style="--i: {i}"></div>
              {/each}
            </div>
            <div class="welcome-icon">
              <svg width="64" height="64" viewBox="0 0 24 24" fill="none" stroke="url(#welcomeGradient)" stroke-width="1.5">
                <defs>
                  <linearGradient id="welcomeGradient" x1="0%" y1="0%" x2="100%" y2="100%">
                    <stop offset="0%" style="stop-color:#ff6b35"/>
                    <stop offset="100%" style="stop-color:#00f5ff"/>
                  </linearGradient>
                </defs>
                <path d="M12 22s8-4 8-10V5l-8-3-8 3v7c0 6 8 10 8 10z"/>
                <path d="M9 12l2 2 4-4"/>
              </svg>
            </div>
          </div>
          
          <h2 class="welcome-title">
            <span class="title-gradient">PA-DIAG</span>
          </h2>
          <p class="welcome-subtitle">Palo Alto Diagnostic & Analysis Suite</p>
          <p class="welcome-desc">
            Statistical analysis of 40+ firewall metrics with trend detection.<br/>
            Multi-method anomaly detection with TAC-ready export capabilities.
          </p>

          <div class="feature-cards">
            <div class="feature-card" style="--accent: #ff6b35; --delay: 0s">
              <div class="feature-icon">
                <svg width="20" height="20" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
                  <path d="M21 21H4.6c-.6 0-1.1-.4-1.1-1V3"/>
                  <path d="m7 14 4-4 4 4 5-5"/>
                </svg>
              </div>
              <span>Metric Analysis</span>
            </div>
            <div class="feature-card" style="--accent: #00f5ff; --delay: 0.1s">
              <div class="feature-icon">
                <svg width="20" height="20" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
                  <circle cx="12" cy="12" r="10"/>
                  <path d="M12 8v8"/>
                  <path d="m8 12 4 4 4-4"/>
                </svg>
              </div>
              <span>Anomaly Detection</span>
            </div>
            <div class="feature-card" style="--accent: #ff00ff; --delay: 0.2s">
              <div class="feature-icon">
                <svg width="20" height="20" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
                  <path d="M22 12h-4l-3 9L9 3l-3 9H2"/>
                </svg>
              </div>
              <span>Health Scoring</span>
            </div>
            <div class="feature-card" style="--accent: #00ff88; --delay: 0.3s">
              <div class="feature-icon">
                <svg width="20" height="20" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
                  <path d="M14 2H6a2 2 0 0 0-2 2v16a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V8z"/>
                  <polyline points="14 2 14 8 20 8"/>
                  <line x1="16" y1="13" x2="8" y2="13"/>
                  <line x1="16" y1="17" x2="8" y2="17"/>
                </svg>
              </div>
              <span>TAC Export</span>
            </div>
          </div>
        </div>
      {:else if baselineResults.length === 0 && loopResults.length === 0}
        <!-- Ready State -->
        <div class="ready-state" in:fade={{ duration: 500 }}>
          <div class="ready-visual">
            <div class="pulse-rings">
              <div class="ring"></div>
              <div class="ring"></div>
              <div class="ring"></div>
            </div>
            <div class="ready-icon">
              <svg width="48" height="48" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5">
                <polygon points="5 3 19 12 5 21 5 3"/>
              </svg>
            </div>
          </div>
          <h2>System Ready</h2>
          <p class="text-secondary">
            Connected to <span class="text-cyan mono">{connectionStatus.firewall_hostname || host}</span>
          </p>
          <p class="text-muted">Initialize Full Diagnostic Scan to begin collection</p>
        </div>
      {:else}
        <!-- Results View -->
        <div class="results-view" in:fade={{ duration: 300 }}>
          <div class="results-header">
            <div class="stats-row">
              <div class="stat-chip">
                <span class="stat-value">{baselineResults.length}</span>
                <span class="stat-label">Baseline</span>
              </div>
              <div class="stat-chip">
                <span class="stat-value">{loopResults.length}</span>
                <span class="stat-label">Iterations</span>
              </div>
              <div class="stat-chip success">
                <span class="stat-value">{successCount}</span>
                <span class="stat-label">Success</span>
              </div>
              <div class="stat-chip error">
                <span class="stat-value">{failedCount}</span>
                <span class="stat-label">Failed</span>
              </div>
            </div>
          </div>

          <div class="results-body">
            <!-- Results List -->
            <div class="results-list" bind:this={resultsListElement}>
              {#if baselineResults.length > 0}
                <div class="results-section" bind:this={baselineSectionElement}>
                  <div class="section-label">Baseline Results</div>
                  <div class="command-list">
                    {#each baselineResults as result, idx}
                      <button
                        class="command-item"
                        class:selected={selectedResult === result}
                        class:success={result.success}
                        class:error={!result.success}
                        on:click={() => selectResult(result)}
                      >
                        <span class="command-idx">{String(idx + 1).padStart(2, '0')}</span>
                        <div class="command-info">
                          <span class="command-name">{result.name}</span>
                          <span class="command-meta">{result.category}</span>
                        </div>
                        <div class="command-status">
                          {#if result.success}
                            <svg width="12" height="12" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="3">
                              <polyline points="20 6 9 17 4 12"/>
                            </svg>
                          {:else}
                            <svg width="12" height="12" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="3">
                              <line x1="18" y1="6" x2="6" y2="18"/>
                              <line x1="6" y1="6" x2="18" y2="18"/>
                            </svg>
                          {/if}
                        </div>
                      </button>
                    {/each}
                  </div>
                </div>
              {/if}

              {#if loopResults.length > 0}
                {#each loopResults as iterResults, iterIdx}
                  <div class="results-section">
                    <div class="section-label iter">Iteration {iterIdx + 1}</div>
                    <div class="command-list compact">
                      {#each iterResults as result, idx}
                        <button
                          class="command-item compact"
                          class:selected={selectedResult === result}
                          class:success={result.success}
                          class:error={!result.success}
                          on:click={() => selectResult(result)}
                        >
                          <span class="command-idx">{String(idx + 1).padStart(2, '0')}</span>
                          <span class="command-name">{result.name}</span>
                          <div class="command-status">
                            {#if result.success}
                              <svg width="10" height="10" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="3">
                                <polyline points="20 6 9 17 4 12"/>
                              </svg>
                            {:else}
                              <svg width="10" height="10" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="3">
                                <line x1="18" y1="6" x2="6" y2="18"/>
                                <line x1="6" y1="6" x2="18" y2="18"/>
                              </svg>
                            {/if}
                          </div>
                        </button>
                      {/each}
                    </div>
                  </div>
                {/each}
              {/if}
            </div>

            <!-- Output Panel -->
            <div class="output-panel">
              {#if selectedResult}
                <div class="output-header" in:fade={{ duration: 150 }}>
                  <div class="output-title">
                    <span class="output-name">{selectedResult.name}</span>
                    <span class="output-category">{selectedResult.category}</span>
                  </div>
                  <div class="output-meta">
                    <span class="meta-item" class:success={selectedResult.success} class:error={!selectedResult.success}>
                      {selectedResult.success ? '✓ Success' : '✗ Failed'}
                    </span>
                    <span class="meta-item">{selectedResult.duration_ms}ms</span>
                  </div>
                </div>
                <div class="terminal">
                  <div class="terminal-header">
                    <span class="terminal-prompt">$ {selectedResult.command}</span>
                  </div>
                  {#if outputAnalysis && (outputAnalysis.summary || outputAnalysis.insights.length > 0)}
                    <div class="output-insights">
                      {#if outputAnalysis.summary}
                        <div class="insight-summary">{outputAnalysis.summary}</div>
                      {/if}
                      {#if outputAnalysis.insights.length > 0}
                        <div class="insight-tags">
                          {#each outputAnalysis.insights as insight}
                            <span class="insight-tag">{insight}</span>
                          {/each}
                        </div>
                      {/if}
                    </div>
                  {/if}
                  <div class="terminal-body">
                    {#if selectedResult.error}
                      <div class="terminal-line error">{selectedResult.error}</div>
                    {/if}
                    {#if outputAnalysis}
                      {#each outputAnalysis.lines as lineData}
                        <div class="terminal-line"
                             class:critical={lineData.type === 'critical'}
                             class:error={lineData.type === 'error'}
                             class:warning={lineData.type === 'warning'}
                             class:info={lineData.type === 'info'}
                             class:metric={lineData.type === 'metric'}>
                          {lineData.line}
                          {#if lineData.annotation}
                            <span class="line-annotation">{lineData.annotation}</span>
                          {/if}
                        </div>
                      {/each}
                    {:else}
                      {#each selectedResult.output.split('\n') as line}
                        <div class="terminal-line">{line}</div>
                      {/each}
                    {/if}
                  </div>
                </div>
              {:else}
                <div class="no-selection">
                  <svg width="40" height="40" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1">
                    <path d="M14 2H6a2 2 0 0 0-2 2v16a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V8z"/>
                    <polyline points="14 2 14 8 20 8"/>
                  </svg>
                  <p>Select a command to view output</p>
                </div>
              {/if}
            </div>
          </div>
        </div>
      {/if}
    </section>
  </div>

  <!-- Export Modal -->
  {#if showExportModal}
    <div class="modal-overlay" on:click={closeExportModal} in:fade={{ duration: 200 }}>
      <div class="modal" on:click|stopPropagation in:scale={{ duration: 300, start: 0.95, easing: backOut }}>
        <div class="modal-header">
          <h2>
            <svg width="20" height="20" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
              <path d="M21 15v4a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-4"/>
              <polyline points="7 10 12 15 17 10"/>
              <line x1="12" y1="15" x2="12" y2="3"/>
            </svg>
            Export Report
          </h2>
          <button type="button" class="modal-close" on:click|stopPropagation={closeExportModal} aria-label="Close">
            <svg width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
              <line x1="18" y1="6" x2="6" y2="18"/>
              <line x1="6" y1="6" x2="18" y2="18"/>
            </svg>
          </button>
        </div>

        <div class="modal-body">
          {#if !exportSuccess}
            <div class="format-selector">
              <label class="format-option" class:selected={exportFormat === 'html'}>
                <input type="radio" bind:group={exportFormat} value="html" />
                <div class="format-card">
                  <div class="format-icon html">📄</div>
                  <div class="format-details">
                    <strong>HTML Report</strong>
                    <span>Interactive, browser-ready</span>
                  </div>
                  <span class="recommended-badge">Recommended</span>
                </div>
              </label>
              <label class="format-option" class:selected={exportFormat === 'pdf'}>
                <input type="radio" bind:group={exportFormat} value="pdf" />
                <div class="format-card">
                  <div class="format-icon pdf">📑</div>
                  <div class="format-details">
                    <strong>PDF-Ready HTML</strong>
                    <span>Print-optimized layout</span>
                  </div>
                </div>
              </label>
              <label class="format-option" class:selected={exportFormat === 'log'}>
                <input type="radio" bind:group={exportFormat} value="log" />
                <div class="format-card">
                  <div class="format-icon log">📋</div>
                  <div class="format-details">
                    <strong>Text Log</strong>
                    <span>TAC handover format</span>
                  </div>
                </div>
              </label>
              <label class="format-option" class:selected={exportFormat === 'json'}>
                <input type="radio" bind:group={exportFormat} value="json" />
                <div class="format-card">
                  <div class="format-icon json">{'{ }'}</div>
                  <div class="format-details">
                    <strong>JSON Data</strong>
                    <span>Machine-readable</span>
                  </div>
                </div>
              </label>
              <label class="format-option" class:selected={exportFormat === 'csv'}>
                <input type="radio" bind:group={exportFormat} value="csv" />
                <div class="format-card">
                  <div class="format-icon csv">CSV</div>
                  <div class="format-details">
                    <strong>CSV Data</strong>
                    <span>Excel/Spreadsheet</span>
                  </div>
                </div>
              </label>
            </div>

            <div class="export-summary">
              <h4>Export Summary</h4>
              <div class="summary-grid">
                <div class="summary-item">
                  <span class="summary-value">{baselineResults.length}</span>
                  <span class="summary-label">Baseline</span>
                </div>
                <div class="summary-item">
                  <span class="summary-value">{loopResults.length}</span>
                  <span class="summary-label">Iterations</span>
                </div>
                <div class="summary-item">
                  <span class="summary-value">{baselineResults.length + loopResults.reduce((sum, iter) => sum + iter.length, 0)}</span>
                  <span class="summary-label">Commands</span>
                </div>
                <div class="summary-item">
                  <span class="summary-value success">{Math.round((successCount / Math.max(baselineResults.length, 1)) * 100)}%</span>
                  <span class="summary-label">Success</span>
                </div>
              </div>
            </div>
          {:else}
            <div class="export-success" in:scale={{ duration: 400, easing: elasticOut }}>
              <div class="success-icon">
                <svg width="56" height="56" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
                  <circle cx="12" cy="12" r="10"/>
                  <polyline points="8 12 11 15 16 9"/>
                </svg>
              </div>
              <h3>Export Complete!</h3>
              <p class="export-path">{lastExportPath}</p>
              <div class="success-actions">
                <button class="btn-primary" on:click={openExportedFile}>
                  <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
                    <path d="M18 13v6a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V8a2 2 0 0 1 2-2h6"/>
                    <polyline points="15 3 21 3 21 9"/>
                    <line x1="10" y1="14" x2="21" y2="3"/>
                  </svg>
                  Open File
                </button>
                <button class="btn-secondary" on:click={openExportFolder}>
                  <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
                    <path d="M22 19a2 2 0 0 1-2 2H4a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h5l2 3h9a2 2 0 0 1 2 2z"/>
                  </svg>
                  Open Folder
                </button>
              </div>
            </div>
          {/if}
        </div>

        <div class="modal-footer">
          {#if !exportSuccess}
            <button class="btn-secondary" on:click={closeExportModal}>Cancel</button>
            <button class="btn-primary" on:click={exportLogs} disabled={isExporting}>
              {#if isExporting}
                <div class="spinner"></div>
                <span>Exporting...</span>
              {:else}
                <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
                  <path d="M21 15v4a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-4"/>
                  <polyline points="7 10 12 15 17 10"/>
                  <line x1="12" y1="15" x2="12" y2="3"/>
                </svg>
                <span>Export {exportFormat.toUpperCase()}</span>
              {/if}
            </button>
          {:else}
            <button class="btn-secondary" on:click={() => { exportSuccess = false; }}>Export Another</button>
            <button class="btn-primary" on:click={closeExportModal}>Done</button>
          {/if}
        </div>
      </div>
    </div>
  {/if}

  <!-- Settings Modal -->
  {#if showSettings}
    <div class="modal-overlay" on:click={() => showSettings = false} transition:fade={{ duration: 200 }}>
      <div class="settings-modal" on:click|stopPropagation transition:scale={{ duration: 300, start: 0.9 }}>
        <div class="settings-header">
          <h2>Settings</h2>
          <button class="modal-close" on:click={() => showSettings = false}>
            <svg width="20" height="20" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
              <line x1="18" y1="6" x2="6" y2="18"/>
              <line x1="6" y1="6" x2="18" y2="18"/>
            </svg>
          </button>
        </div>

        <div class="settings-tabs">
          <button
            class="settings-tab"
            class:active={settingsTab === 'themes'}
            on:click={() => settingsTab = 'themes'}
          >
            <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
              <circle cx="13.5" cy="6.5" r="2.5"/>
              <circle cx="19" cy="17" r="2"/>
              <circle cx="6" cy="12" r="3"/>
              <path d="M12 12a4 4 0 0 0-2.1 7.4"/>
              <path d="M15.8 9a4 4 0 0 0-5.6 5.6"/>
            </svg>
            Themes
          </button>
          <button
            class="settings-tab"
            class:active={settingsTab === 'about'}
            on:click={() => settingsTab = 'about'}
          >
            <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
              <circle cx="12" cy="12" r="10"/>
              <line x1="12" y1="16" x2="12" y2="12"/>
              <line x1="12" y1="8" x2="12.01" y2="8"/>
            </svg>
            About
          </button>
        </div>

        <div class="settings-content">
          {#if settingsTab === 'themes'}
            <div class="themes-grid">
              {#each THEMES as theme}
                <button
                  class="theme-card"
                  class:active={currentTheme.name === theme.name}
                  on:click={() => { currentTheme = theme; applyTheme(theme); }}
                >
                  <div class="theme-preview" style="
                    background: linear-gradient(135deg, {theme.bgDeep} 0%, {theme.bgPrimary} 50%, {theme.bgSecondary} 100%);
                  ">
                    <div class="theme-accent-bar" style="background: linear-gradient(90deg, {theme.neonCyan}, {theme.neonMagenta}, {theme.neonOrange});"></div>
                    <div class="theme-preview-dots">
                      <span style="background: {theme.neonCyan};"></span>
                      <span style="background: {theme.neonMagenta};"></span>
                      <span style="background: {theme.neonOrange};"></span>
                      <span style="background: {theme.neonGreen};"></span>
                    </div>
                  </div>
                  <span class="theme-name">{theme.name}</span>
                  {#if currentTheme.name === theme.name}
                    <div class="theme-check">
                      <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="3">
                        <polyline points="20 6 9 17 4 12"/>
                      </svg>
                    </div>
                  {/if}
                </button>
              {/each}
            </div>
          {:else}
            <div class="about-section">
              <div class="about-logo">
                <div class="logo-icon">
                  <svg viewBox="0 0 100 100" width="80" height="80">
                    <defs>
                      <linearGradient id="aboutLogoGrad" x1="0%" y1="0%" x2="100%" y2="100%">
                        <stop offset="0%" style="stop-color:var(--neon-orange)"/>
                        <stop offset="50%" style="stop-color:var(--neon-red)"/>
                        <stop offset="100%" style="stop-color:var(--neon-magenta)"/>
                      </linearGradient>
                    </defs>
                    <rect x="10" y="20" width="80" height="60" rx="8" fill="none" stroke="url(#aboutLogoGrad)" stroke-width="3"/>
                    <circle cx="30" cy="50" r="8" fill="url(#aboutLogoGrad)" opacity="0.8"/>
                    <line x1="45" y1="35" x2="80" y2="35" stroke="url(#aboutLogoGrad)" stroke-width="3" stroke-linecap="round"/>
                    <line x1="45" y1="50" x2="70" y2="50" stroke="url(#aboutLogoGrad)" stroke-width="3" stroke-linecap="round"/>
                    <line x1="45" y1="65" x2="75" y2="65" stroke="url(#aboutLogoGrad)" stroke-width="3" stroke-linecap="round"/>
                  </svg>
                </div>
                <h3>PA-DIAG</h3>
                <p class="about-subtitle">Palo Alto Diagnostic & Analysis Suite</p>
              </div>

              <div class="about-details">
                <div class="about-item">
                  <span class="about-label">Author</span>
                  <span class="about-value">Aaron Stovall</span>
                </div>
                <div class="about-item">
                  <span class="about-label">Year</span>
                  <span class="about-value">2026</span>
                </div>
                <div class="about-item">
                  <span class="about-label">Version</span>
                  <span class="about-value">1.0.0</span>
                </div>
              </div>

              <div class="about-footer">
                <p>Enterprise-grade firewall diagnostics for Palo Alto Networks.</p>
                <p class="about-org">VERTEX Enterprise Network Analysis Suite</p>
              </div>
            </div>
          {/if}
        </div>
      </div>
    </div>
  {/if}
</main>

<style>
  /* ═══════════════════════════════════════════════════════════════════════════════
     CSS CUSTOM PROPERTIES - REFINED DESIGN SYSTEM
     ═══════════════════════════════════════════════════════════════════════════════ */
  :root {
    --neon-cyan: #00f5ff;
    --neon-magenta: #ff00ff;
    --neon-orange: #ff6b35;
    --neon-green: #00ff88;
    --neon-yellow: #ffd700;
    --neon-red: #ff3366;
    
    --bg-void: #05080f;
    --bg-deep: #0a0f1a;
    --bg-primary: #0d1320;
    --bg-secondary: #111827;
    --bg-elevated: #1a2332;
    --bg-glass: rgba(13, 19, 32, 0.85);
    --bg-glass-light: rgba(26, 35, 50, 0.6);
    
    --text-primary: #f0f6fc;
    --text-secondary: #9ca3af;
    --text-muted: #6b7280;

    --border-subtle: rgba(255, 255, 255, 0.06);
    --border-medium: rgba(255, 255, 255, 0.12);

    --status-success: #00ff88;
    --status-warning: #ffd700;
    --status-error: #ff3366;
    
    --gradient-primary: linear-gradient(135deg, #ff6b35 0%, #ff3366 50%, #ff00ff 100%);
    --gradient-secondary: linear-gradient(135deg, #00f5ff 0%, #4d7cff 100%);
    
    --shadow-glow: 0 0 20px rgba(255, 107, 53, 0.3);
    --shadow-card: 0 4px 24px rgba(0, 0, 0, 0.4);
    
    --radius-sm: 6px;
    --radius-md: 10px;
    --radius-lg: 14px;
    --radius-xl: 20px;
    
    --font-mono: 'JetBrains Mono', 'Fira Code', monospace;
    --font-sans: 'Inter', -apple-system, BlinkMacSystemFont, sans-serif;
    
    --transition-fast: 150ms cubic-bezier(0.4, 0, 0.2, 1);
    --transition-normal: 250ms cubic-bezier(0.4, 0, 0.2, 1);
    --transition-slow: 400ms cubic-bezier(0.4, 0, 0.2, 1);

    --sidebar-width: 280px;
    --header-height: 56px;
  }

  /* ═══════════════════════════════════════════════════════════════════════════════
     APP CONTAINER & BACKGROUND
     ═══════════════════════════════════════════════════════════════════════════════ */
  .app-container {
    display: flex;
    flex-direction: column;
    height: 100vh;
    width: 100vw;
    overflow: hidden;
    position: relative;
    background: var(--bg-void);
  }

  .bg-grid {
    position: fixed;
    inset: 0;
    background-image:
      linear-gradient(rgba(255,255,255,0.015) 1px, transparent 1px),
      linear-gradient(90deg, rgba(255,255,255,0.015) 1px, transparent 1px);
    background-size: 40px 40px;
    pointer-events: none;
    z-index: 0;
  }

  .orb {
    position: fixed;
    border-radius: 50%;
    filter: blur(80px);
    pointer-events: none;
    z-index: 0;
    animation: orbFloat 20s ease-in-out infinite;
  }

  .orb-1 {
    width: 400px;
    height: 400px;
    background: radial-gradient(circle, rgba(255, 107, 53, 0.15) 0%, transparent 70%);
    top: -100px;
    left: -100px;
    animation-delay: 0s;
  }

  .orb-2 {
    width: 350px;
    height: 350px;
    background: radial-gradient(circle, rgba(0, 245, 255, 0.1) 0%, transparent 70%);
    bottom: -50px;
    right: -50px;
    animation-delay: -7s;
  }

  .orb-3 {
    width: 300px;
    height: 300px;
    background: radial-gradient(circle, rgba(255, 0, 255, 0.08) 0%, transparent 70%);
    top: 50%;
    left: 50%;
    transform: translate(-50%, -50%);
    animation-delay: -14s;
  }

  @keyframes orbFloat {
    0%, 100% { transform: translate(0, 0) scale(1); }
    25% { transform: translate(30px, -20px) scale(1.05); }
    50% { transform: translate(-20px, 30px) scale(0.95); }
    75% { transform: translate(-30px, -10px) scale(1.02); }
  }

  .particles {
    position: fixed;
    inset: 0;
    pointer-events: none;
    z-index: 0;
    overflow: hidden;
  }

  .particle {
    position: absolute;
    width: var(--size);
    height: var(--size);
    background: var(--neon-cyan);
    border-radius: 50%;
    left: var(--x);
    bottom: -10px;
    opacity: 0;
    animation: particleRise var(--duration) linear infinite;
    animation-delay: var(--delay);
    box-shadow: 0 0 6px var(--neon-cyan), 0 0 12px var(--neon-cyan);
  }

  @keyframes particleRise {
    0% { transform: translateY(0) translateX(0); opacity: 0; }
    5% { opacity: 0.6; }
    95% { opacity: 0.6; }
    100% { transform: translateY(-100vh) translateX(30px); opacity: 0; }
  }

  /* ═══════════════════════════════════════════════════════════════════════════════
     HEADER
     ═══════════════════════════════════════════════════════════════════════════════ */
  .app-header {
    display: flex;
    align-items: center;
    justify-content: space-between;
    height: var(--header-height);
    padding: 0 20px;
    background: var(--bg-glass);
    backdrop-filter: blur(20px);
    border-bottom: 1px solid var(--border-subtle);
    position: relative;
    z-index: 100;
    flex-shrink: 0;
  }

  .header-brand {
    display: flex;
    align-items: center;
    gap: 14px;
  }

  .logo-container {
    position: relative;
    display: flex;
    align-items: center;
    justify-content: center;
  }

  .logo-glow {
    position: absolute;
    inset: -8px;
    background: radial-gradient(circle, rgba(255, 107, 53, 0.4) 0%, transparent 70%);
    filter: blur(8px);
    animation: logoGlow 3s ease-in-out infinite;
  }

  @keyframes logoGlow {
    0%, 100% { opacity: 0.6; transform: scale(1); }
    50% { opacity: 1; transform: scale(1.1); }
  }

  .logo {
    position: relative;
  }

  .logo-dot {
    animation: dotPulse 2s ease-in-out infinite;
  }

  @keyframes dotPulse {
    0%, 100% { opacity: 1; r: 2.5; }
    50% { opacity: 0.6; r: 3; }
  }

  .brand-text {
    display: flex;
    flex-direction: column;
    gap: 2px;
  }

  .app-title {
    font-size: 1.5rem;
    font-weight: 700;
    letter-spacing: 0.08em;
    margin: 0;
    line-height: 1;
  }

  .title-gradient {
    background: linear-gradient(90deg, #ff6b35, #ff3366, #ff00ff, #00f5ff, #00ff88, #ffd700, #ff6b35);
    background-size: 200% auto;
    -webkit-background-clip: text;
    -webkit-text-fill-color: transparent;
    background-clip: text;
    animation: gradientShift 6s linear infinite;
  }

  @keyframes gradientShift {
    0% { background-position: 0% center; }
    100% { background-position: 200% center; }
  }

  .app-subtitle {
    font-size: 0.6rem;
    color: var(--text-muted);
    text-transform: uppercase;
    letter-spacing: 0.15em;
  }

  .header-status {
    display: flex;
    align-items: center;
    gap: 10px;
  }

  .status-badge {
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 6px 12px;
    border-radius: 20px;
    font-size: 0.75rem;
    font-weight: 500;
    background: rgba(255, 255, 255, 0.05);
    border: 1px solid rgba(255, 255, 255, 0.1);
  }

  .status-badge.connected {
    background: rgba(0, 255, 136, 0.1);
    border-color: rgba(0, 255, 136, 0.3);
  }

  .status-badge.offline {
    background: rgba(107, 114, 128, 0.1);
    border-color: rgba(107, 114, 128, 0.3);
  }

  .status-dot {
    width: 6px;
    height: 6px;
    border-radius: 50%;
    background: currentColor;
    animation: statusPulse 2s ease-in-out infinite;
  }

  .status-badge.connected .status-dot { color: var(--status-success); }
  .status-badge.offline .status-dot { color: var(--text-muted); }

  @keyframes statusPulse {
    0%, 100% { transform: scale(1); opacity: 1; }
    50% { transform: scale(1.3); opacity: 0.7; }
  }

  .status-text {
    color: var(--text-secondary);
  }

  .status-target {
    color: var(--neon-cyan);
    font-family: var(--font-mono);
    font-size: 0.7rem;
  }

  .btn-disconnect {
    display: flex;
    align-items: center;
    justify-content: center;
    width: 32px;
    height: 32px;
    border-radius: 8px;
    background: rgba(255, 51, 102, 0.1);
    border: 1px solid rgba(255, 51, 102, 0.3);
    color: var(--status-error);
    cursor: pointer;
    transition: all var(--transition-fast);
  }

  .btn-disconnect:hover {
    background: rgba(255, 51, 102, 0.2);
    transform: scale(1.05);
  }

  .btn-settings {
    display: flex;
    align-items: center;
    justify-content: center;
    width: 32px;
    height: 32px;
    border-radius: 8px;
    background: rgba(255, 107, 53, 0.1);
    border: 1px solid rgba(255, 107, 53, 0.3);
    color: var(--neon-orange);
    cursor: pointer;
    transition: all var(--transition-fast);
  }

  .btn-settings:hover {
    background: rgba(255, 107, 53, 0.2);
    transform: scale(1.05);
  }

  .btn-settings svg {
    transition: transform 0.3s ease;
  }

  .btn-settings:hover svg {
    transform: rotate(45deg);
  }

  /* ═══════════════════════════════════════════════════════════════════════════════
     SETTINGS MODAL
     ═══════════════════════════════════════════════════════════════════════════════ */
  .settings-modal {
    background: var(--bg-primary);
    border-radius: 16px;
    border: 1px solid rgba(255, 107, 53, 0.3);
    width: 90%;
    max-width: 800px;
    max-height: 85vh;
    overflow: hidden;
    display: flex;
    flex-direction: column;
    box-shadow: 0 25px 80px rgba(0, 0, 0, 0.6), 0 0 40px rgba(255, 107, 53, 0.15);
  }

  .settings-header {
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 1.25rem 1.5rem;
    border-bottom: 1px solid var(--border-subtle);
    background: var(--bg-secondary);
  }

  .settings-header h2 {
    font-size: 1.25rem;
    font-weight: 600;
    color: var(--text-primary);
    margin: 0;
  }

  .settings-tabs {
    display: flex;
    gap: 0.5rem;
    padding: 1rem 1.5rem;
    border-bottom: 1px solid var(--border-subtle);
    background: var(--bg-secondary);
  }

  .settings-tab {
    display: flex;
    align-items: center;
    gap: 0.5rem;
    padding: 0.625rem 1rem;
    border-radius: 8px;
    background: transparent;
    border: 1px solid transparent;
    color: var(--text-secondary);
    font-size: 0.875rem;
    font-weight: 500;
    cursor: pointer;
    transition: all var(--transition-fast);
  }

  .settings-tab:hover {
    background: var(--bg-elevated);
    color: var(--text-primary);
  }

  .settings-tab.active {
    background: rgba(255, 107, 53, 0.15);
    border-color: rgba(255, 107, 53, 0.4);
    color: var(--neon-orange);
  }

  .settings-content {
    flex: 1;
    padding: 1.5rem;
    overflow-y: auto;
  }

  /* Themes Grid */
  .themes-grid {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(140px, 1fr));
    gap: 1rem;
  }

  .theme-card {
    position: relative;
    display: flex;
    flex-direction: column;
    background: var(--bg-secondary);
    border: 2px solid var(--border-subtle);
    border-radius: 12px;
    padding: 0.75rem;
    cursor: pointer;
    transition: all var(--transition-fast);
    text-align: left;
  }

  .theme-card:hover {
    border-color: var(--neon-cyan);
    transform: translateY(-2px);
    box-shadow: 0 8px 24px rgba(0, 0, 0, 0.3);
  }

  .theme-card.active {
    border-color: var(--neon-orange);
    box-shadow: 0 0 20px rgba(255, 107, 53, 0.3);
  }

  .theme-preview {
    position: relative;
    width: 100%;
    height: 60px;
    border-radius: 8px;
    overflow: hidden;
  }

  .theme-accent-bar {
    position: absolute;
    bottom: 0;
    left: 0;
    right: 0;
    height: 4px;
  }

  .theme-preview-dots {
    position: absolute;
    top: 50%;
    left: 50%;
    transform: translate(-50%, -50%);
    display: flex;
    gap: 6px;
  }

  .theme-preview-dots span {
    width: 10px;
    height: 10px;
    border-radius: 50%;
    box-shadow: 0 0 8px currentColor;
  }

  .theme-name {
    margin-top: 0.625rem;
    font-size: 0.75rem;
    font-weight: 500;
    color: var(--text-primary);
    text-align: center;
  }

  .theme-check {
    position: absolute;
    top: 0.5rem;
    right: 0.5rem;
    width: 22px;
    height: 22px;
    border-radius: 50%;
    background: var(--neon-orange);
    display: flex;
    align-items: center;
    justify-content: center;
    color: #000;
  }

  /* About Section */
  .about-section {
    display: flex;
    flex-direction: column;
    align-items: center;
    text-align: center;
    padding: 2rem 1rem;
  }

  .about-logo {
    margin-bottom: 2rem;
  }

  .logo-icon {
    margin-bottom: 1rem;
  }

  .about-logo h3 {
    font-size: 1.75rem;
    font-weight: 700;
    background: var(--gradient-primary);
    -webkit-background-clip: text;
    -webkit-text-fill-color: transparent;
    background-clip: text;
    margin: 0;
  }

  .about-subtitle {
    color: var(--text-secondary);
    font-size: 0.875rem;
    margin-top: 0.25rem;
  }

  .about-details {
    display: grid;
    grid-template-columns: repeat(2, 1fr);
    gap: 1rem;
    width: 100%;
    max-width: 400px;
    margin-bottom: 2rem;
  }

  .about-item {
    display: flex;
    flex-direction: column;
    gap: 0.25rem;
    padding: 1rem;
    background: var(--bg-secondary);
    border-radius: 12px;
    border: 1px solid var(--border-subtle);
  }

  .about-label {
    font-size: 0.7rem;
    font-weight: 600;
    text-transform: uppercase;
    letter-spacing: 0.05em;
    color: var(--text-muted);
  }

  .about-value {
    font-size: 1rem;
    font-weight: 500;
    color: var(--neon-cyan);
  }

  .about-footer {
    padding-top: 1.5rem;
    border-top: 1px solid var(--border-subtle);
    max-width: 400px;
  }

  .about-footer p {
    color: var(--text-secondary);
    font-size: 0.875rem;
    margin: 0;
  }

  .about-org {
    margin-top: 0.5rem !important;
    font-weight: 600;
    color: var(--neon-orange) !important;
  }

  /* ═══════════════════════════════════════════════════════════════════════════════
     APP BODY LAYOUT
     ═══════════════════════════════════════════════════════════════════════════════ */
  .app-body {
    display: flex;
    flex: 1;
    overflow: hidden;
    position: relative;
    z-index: 1;
  }

  /* ═══════════════════════════════════════════════════════════════════════════════
     SIDEBAR
     ═══════════════════════════════════════════════════════════════════════════════ */
  .sidebar {
    width: var(--sidebar-width);
    flex-shrink: 0;
    display: flex;
    flex-direction: column;
    background: var(--bg-glass);
    border-right: 1px solid var(--border-subtle);
    overflow: hidden;
  }

  .sidebar-scroll {
    display: flex;
    flex-direction: column;
    gap: 8px;
    padding: 12px;
    overflow-y: auto;
    overflow-x: hidden;
    flex: 1;
  }

  .sidebar-scroll::-webkit-scrollbar {
    width: 4px;
  }

  .sidebar-scroll::-webkit-scrollbar-track {
    background: transparent;
  }

  .sidebar-scroll::-webkit-scrollbar-thumb {
    background: rgba(255, 255, 255, 0.1);
    border-radius: 2px;
  }

  .sidebar-scroll::-webkit-scrollbar-thumb:hover {
    background: rgba(255, 255, 255, 0.2);
  }

  .sidebar::-webkit-scrollbar {
    width: 4px;
  }

  .sidebar::-webkit-scrollbar-thumb {
    background: linear-gradient(180deg, var(--neon-orange), var(--neon-magenta));
    border-radius: 2px;
  }

  /* ═══════════════════════════════════════════════════════════════════════════════
     MODE SWITCHER BAR
     ═══════════════════════════════════════════════════════════════════════════════ */
  .mode-switcher {
    display: flex;
    gap: 4px;
    padding: 6px;
    background: var(--bg-void);
    border-radius: var(--radius-lg);
    margin-bottom: 8px;
    border: 1px solid var(--border-subtle);
  }

  .mode-btn {
    flex: 1;
    display: flex;
    align-items: center;
    justify-content: center;
    gap: 6px;
    padding: 8px 10px;
    background: transparent;
    border: none;
    border-radius: var(--radius-md);
    color: var(--text-muted);
    font-size: 11px;
    font-weight: 500;
    cursor: pointer;
    transition: all 0.2s ease;
    position: relative;
  }

  .mode-btn:hover:not(:disabled) {
    background: var(--bg-elevated);
    color: var(--text-secondary);
  }

  .mode-btn:disabled {
    opacity: 0.4;
    cursor: not-allowed;
  }

  .mode-btn.active {
    background: linear-gradient(135deg, rgba(255, 107, 53, 0.2), rgba(255, 51, 102, 0.2));
    color: var(--text-primary);
    box-shadow: 0 0 12px rgba(255, 107, 53, 0.2);
  }

  .mode-btn.active svg {
    stroke: var(--neon-orange);
  }

  .mode-btn.has-data:not(.active) {
    color: var(--text-secondary);
  }

  .mode-btn.has-data:not(.active) svg {
    stroke: var(--neon-cyan);
  }

  .mode-data-indicator {
    position: absolute;
    top: 4px;
    right: 4px;
    width: 6px;
    height: 6px;
    background: var(--neon-cyan);
    border-radius: 50%;
    animation: pulse 2s infinite;
  }

  /* ═══════════════════════════════════════════════════════════════════════════════
     PANELS
     ═══════════════════════════════════════════════════════════════════════════════ */
  .panel {
    background: var(--bg-glass);
    backdrop-filter: blur(16px);
    border: 1px solid var(--border-subtle);
    border-radius: var(--radius-lg);
    padding: 14px;
    position: relative;
    overflow: hidden;
    transition: all var(--transition-normal);
  }

  .panel::before {
    content: '';
    position: absolute;
    top: 0;
    left: 0;
    right: 0;
    height: 1px;
    background: linear-gradient(90deg, transparent, var(--neon-orange), transparent);
    opacity: 0.6;
  }

  /* Collapsible Panel Styles */
  .panel.collapsible {
    padding: 0;
  }

  .panel.collapsible .panel-header {
    width: 100%;
    background: none;
    border: none;
    cursor: pointer;
    padding: 12px 14px;
    text-align: left;
    transition: background var(--transition-fast);
  }

  .panel.collapsible .panel-header:hover {
    background: var(--bg-elevated);
  }

  .panel.collapsible .panel-content {
    padding: 0 14px 14px 14px;
  }

  /* Scrollable panel content for diagnostics and connection */
  .panel.collapsible .panel-content.scrollable {
    max-height: 380px;
    overflow-y: auto;
    overflow-x: hidden;
    scrollbar-width: thin;
    scrollbar-color: var(--neon-orange) transparent;
    padding-bottom: 20px;
  }

  .panel.collapsible .panel-content.scrollable::-webkit-scrollbar {
    width: 6px;
  }

  .panel.collapsible .panel-content.scrollable::-webkit-scrollbar-track {
    background: rgba(255, 255, 255, 0.02);
    border-radius: 3px;
  }

  .panel.collapsible .panel-content.scrollable::-webkit-scrollbar-thumb {
    background: linear-gradient(180deg, var(--neon-orange), var(--neon-magenta));
    border-radius: 3px;
  }

  .panel.collapsible .panel-content.scrollable::-webkit-scrollbar-thumb:hover {
    background: linear-gradient(180deg, var(--neon-cyan), var(--neon-magenta));
  }

  .panel.collapsible.collapsed .panel-header {
    padding: 10px 14px;
  }

  .collapse-chevron {
    margin-left: auto;
    color: var(--text-muted);
    transition: transform var(--transition-fast);
    flex-shrink: 0;
  }

  .panel.collapsed .collapse-chevron {
    transform: rotate(-90deg);
  }

  .panel-status {
    font-size: 0.6rem;
    padding: 2px 6px;
    border-radius: 4px;
    font-weight: 600;
    text-transform: uppercase;
    letter-spacing: 0.5px;
    margin-left: auto;
    margin-right: 8px;
  }

  .panel-status.success {
    background: rgba(0, 255, 136, 0.15);
    color: var(--status-success);
  }

  .panel-status.warning {
    background: rgba(255, 215, 0, 0.15);
    color: var(--status-warning);
  }

  .panel:hover {
    border-color: rgba(255, 107, 53, 0.2);
    box-shadow: 0 4px 20px rgba(0, 0, 0, 0.3);
  }

  .panel.connected::before {
    background: linear-gradient(90deg, transparent, rgba(0, 255, 136, 0.5), transparent);
  }

  .panel.compact {
    padding: 12px;
  }

  .panel-header {
    display: flex;
    align-items: center;
    gap: 8px;
    margin-bottom: 12px;
    padding-bottom: 10px;
    border-bottom: 1px solid rgba(255, 255, 255, 0.06);
  }

  .panel-icon {
    display: flex;
    align-items: center;
    justify-content: center;
    width: 26px;
    height: 26px;
    border-radius: 6px;
    background: rgba(255, 107, 53, 0.1);
    color: var(--neon-orange);
  }

  .panel-icon.pulse {
    animation: iconPulse 2s ease-in-out infinite;
  }

  @keyframes iconPulse {
    0%, 100% { box-shadow: 0 0 0 0 rgba(255, 107, 53, 0.4); }
    50% { box-shadow: 0 0 0 6px rgba(255, 107, 53, 0); }
  }

  .panel-header h3 {
    flex: 1;
    font-size: 0.75rem;
    font-weight: 600;
    text-transform: uppercase;
    letter-spacing: 0.08em;
    color: var(--text-secondary);
    margin: 0;
  }

  .panel-status {
    font-size: 0.65rem;
    font-weight: 600;
    padding: 2px 8px;
    border-radius: 10px;
    text-transform: uppercase;
    letter-spacing: 0.05em;
  }

  .panel-status.success {
    background: rgba(0, 255, 136, 0.1);
    color: var(--status-success);
  }

  /* ═══════════════════════════════════════════════════════════════════════════════
     FORM ELEMENTS
     ═══════════════════════════════════════════════════════════════════════════════ */
  .connection-form {
    display: flex;
    flex-direction: column;
    gap: 10px;
  }

  .form-group {
    display: flex;
    flex-direction: column;
    gap: 4px;
  }

  .form-group label {
    font-size: 0.65rem;
    font-weight: 500;
    text-transform: uppercase;
    letter-spacing: 0.08em;
    color: var(--text-muted);
  }

  .form-row {
    display: flex;
    gap: 10px;
  }

  .flex-1 { flex: 1; }

  .input-wrapper {
    position: relative;
  }

  .input-wrapper input {
    width: 100%;
    padding: 10px 12px;
    font-size: 0.85rem;
    font-family: var(--font-mono);
    color: var(--text-primary);
    background: var(--bg-void);
    border: 1px solid var(--border-subtle);
    border-radius: var(--radius-md);
    outline: none;
    transition: all var(--transition-fast);
  }

  .input-wrapper input::placeholder {
    color: var(--text-muted);
    opacity: 0.6;
  }

  .input-wrapper input:hover {
    border-color: var(--neon-cyan);
  }

  .input-wrapper input:focus {
    border-color: var(--neon-orange);
    background: color-mix(in srgb, var(--neon-orange) 5%, var(--bg-void));
    box-shadow: 0 0 0 2px color-mix(in srgb, var(--neon-orange) 15%, transparent);
  }

  .input-wrapper input:disabled {
    opacity: 0.5;
    cursor: not-allowed;
  }

  /* Connection History Dropdown */
  .host-field-group {
    position: relative;
  }

  .host-input-wrapper {
    display: flex;
    gap: 0;
  }

  .host-input-wrapper input {
    flex: 1;
    border-top-right-radius: 0;
    border-bottom-right-radius: 0;
  }

  .history-toggle {
    display: flex;
    align-items: center;
    justify-content: center;
    gap: 6px;
    padding: 0 12px;
    background: rgba(0, 0, 0, 0.3);
    border: 1px solid rgba(255, 255, 255, 0.08);
    border-left: none;
    border-radius: 0 var(--radius-md) var(--radius-md) 0;
    color: var(--text-secondary);
    transition: all var(--transition-fast);
  }

  .history-toggle:hover:not(:disabled) {
    background: rgba(0, 245, 255, 0.1);
    color: var(--neon-cyan);
    border-color: rgba(0, 245, 255, 0.3);
  }

  .history-toggle:disabled {
    opacity: 0.5;
    cursor: not-allowed;
  }

  .history-count {
    font-size: 0.65rem;
    font-weight: 600;
    background: rgba(0, 245, 255, 0.2);
    color: var(--neon-cyan);
    padding: 2px 6px;
    border-radius: 8px;
  }

  .connection-history-dropdown {
    position: absolute;
    top: 100%;
    left: 0;
    right: 0;
    margin-top: 4px;
    background: rgba(10, 15, 26, 0.98);
    border: 1px solid rgba(0, 245, 255, 0.2);
    border-radius: var(--radius-md);
    overflow: hidden;
    z-index: 100;
    box-shadow: 0 8px 32px rgba(0, 0, 0, 0.5);
  }

  .history-header {
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 10px 12px;
    background: linear-gradient(135deg, rgba(0, 245, 255, 0.08), rgba(139, 92, 246, 0.05));
    border-bottom: 1px solid rgba(255, 255, 255, 0.05);
  }

  .history-title {
    display: flex;
    align-items: center;
    gap: 8px;
    font-size: 0.7rem;
    font-weight: 600;
    color: var(--neon-cyan);
    text-transform: uppercase;
    letter-spacing: 0.05em;
  }

  .history-actions {
    display: flex;
    gap: 8px;
  }

  .history-clear-btn,
  .history-clear-all-btn {
    padding: 4px 8px;
    font-size: 0.6rem;
    font-weight: 500;
    text-transform: uppercase;
    letter-spacing: 0.03em;
    border: none;
    border-radius: var(--radius-sm);
    transition: all var(--transition-fast);
    cursor: pointer;
  }

  .history-clear-btn {
    background: rgba(255, 255, 255, 0.05);
    color: var(--text-muted);
  }

  .history-clear-btn:hover {
    background: rgba(255, 255, 255, 0.1);
    color: var(--text-primary);
  }

  .history-clear-all-btn {
    background: rgba(239, 68, 68, 0.1);
    color: var(--status-error);
  }

  .history-clear-all-btn:hover {
    background: rgba(239, 68, 68, 0.2);
  }

  .history-list {
    max-height: 240px;
    overflow-y: auto;
  }

  .history-item {
    display: flex;
    align-items: center;
    border-bottom: 1px solid rgba(255, 255, 255, 0.03);
    transition: background var(--transition-fast);
  }

  .history-item:last-child {
    border-bottom: none;
  }

  .history-item:hover {
    background: rgba(255, 255, 255, 0.03);
  }

  .history-item.pinned {
    background: rgba(250, 204, 21, 0.05);
  }

  .history-item.pinned:hover {
    background: rgba(250, 204, 21, 0.08);
  }

  .history-pin-btn {
    display: flex;
    align-items: center;
    justify-content: center;
    width: 36px;
    height: 44px;
    background: transparent;
    border: none;
    color: var(--text-muted);
    transition: all var(--transition-fast);
    cursor: pointer;
  }

  .history-pin-btn:hover {
    color: var(--neon-yellow);
  }

  .history-item.pinned .history-pin-btn {
    color: var(--neon-yellow);
  }

  .history-select-btn {
    flex: 1;
    display: flex;
    align-items: center;
    padding: 10px 8px;
    background: transparent;
    border: none;
    text-align: left;
    cursor: pointer;
  }

  .history-host-info {
    display: flex;
    flex-direction: column;
    gap: 2px;
  }

  .history-host-name {
    font-family: var(--font-mono);
    font-size: 0.85rem;
    font-weight: 500;
    color: var(--text-primary);
  }

  .history-host-meta {
    display: flex;
    align-items: center;
    gap: 12px;
    font-size: 0.65rem;
  }

  .history-user {
    color: var(--text-muted);
  }

  .history-time {
    color: var(--text-muted);
    opacity: 0.7;
  }

  .history-delete-btn {
    display: flex;
    align-items: center;
    justify-content: center;
    width: 36px;
    height: 44px;
    background: transparent;
    border: none;
    color: var(--text-muted);
    transition: all var(--transition-fast);
    cursor: pointer;
  }

  .history-delete-btn:hover {
    color: var(--status-error);
  }

  .empty-history {
    padding: 24px;
  }

  .empty-history-message {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 8px;
    color: var(--text-muted);
    text-align: center;
  }

  .empty-history-message svg {
    opacity: 0.5;
  }

  .empty-history-message span:first-of-type {
    font-size: 0.8rem;
    font-weight: 500;
  }

  .empty-hint {
    font-size: 0.65rem;
    opacity: 0.7;
  }

  .error-alert {
    display: flex;
    align-items: flex-start;
    gap: 8px;
    padding: 10px;
    background: rgba(255, 51, 102, 0.1);
    border: 1px solid rgba(255, 51, 102, 0.3);
    border-radius: var(--radius-md);
    color: var(--status-error);
    font-size: 0.75rem;
  }

  .error-alert svg {
    flex-shrink: 0;
    margin-top: 1px;
  }

  /* ═══════════════════════════════════════════════════════════════════════════════
     BUTTONS
     ═══════════════════════════════════════════════════════════════════════════════ */
  button {
    font-family: var(--font-sans);
    cursor: pointer;
    transition: all var(--transition-fast);
  }

  .btn-primary,
  .btn-secondary,
  .btn-danger,
  .btn-success,
  .btn-analysis {
    display: flex;
    align-items: center;
    justify-content: center;
    gap: 8px;
    width: 100%;
    padding: 10px 14px;
    font-size: 0.8rem;
    font-weight: 600;
    border-radius: var(--radius-md);
    border: none;
    transition: all var(--transition-fast);
  }

  .btn-primary {
    background: var(--gradient-primary);
    color: white;
    box-shadow: 0 2px 12px rgba(255, 107, 53, 0.3);
  }

  .btn-primary:hover:not(:disabled) {
    transform: translateY(-1px);
    box-shadow: 0 4px 20px rgba(255, 107, 53, 0.4);
  }

  .btn-primary:active:not(:disabled) {
    transform: translateY(0);
  }

  .btn-primary.btn-glow {
    animation: btnGlow 2s ease-in-out infinite;
  }

  @keyframes btnGlow {
    0%, 100% { box-shadow: 0 2px 12px rgba(255, 107, 53, 0.3); }
    50% { box-shadow: 0 2px 20px rgba(255, 107, 53, 0.5), 0 0 30px rgba(255, 107, 53, 0.2); }
  }

  .btn-secondary {
    background: var(--bg-elevated);
    border: 1px solid var(--border-subtle);
    color: var(--text-secondary);
  }

  .btn-secondary:hover:not(:disabled) {
    background: var(--bg-glass-light);
    border-color: var(--neon-cyan);
    color: var(--text-primary);
  }

  .btn-danger {
    background: color-mix(in srgb, var(--status-error) 15%, transparent);
    border: 1px solid color-mix(in srgb, var(--status-error) 30%, transparent);
    color: var(--status-error);
  }

  .btn-danger:hover:not(:disabled) {
    background: color-mix(in srgb, var(--status-error) 25%, transparent);
    border-color: var(--status-error);
  }

  .btn-success {
    background: color-mix(in srgb, var(--status-success) 10%, transparent);
    border: 1px solid color-mix(in srgb, var(--status-success) 30%, transparent);
    color: var(--status-success);
  }

  .btn-success:hover:not(:disabled) {
    background: rgba(0, 255, 136, 0.2);
  }

  .btn-analysis {
    background: linear-gradient(135deg, rgba(0, 245, 255, 0.1) 0%, rgba(255, 0, 255, 0.1) 100%);
    border: 1px solid rgba(0, 245, 255, 0.3);
    color: var(--neon-cyan);
  }

  .btn-analysis:hover:not(:disabled) {
    background: linear-gradient(135deg, rgba(0, 245, 255, 0.2) 0%, rgba(255, 0, 255, 0.2) 100%);
    box-shadow: 0 0 20px rgba(0, 245, 255, 0.2);
  }

  button:disabled {
    opacity: 0.5;
    cursor: not-allowed;
  }

  .compact {
    padding: 8px 12px;
    font-size: 0.75rem;
  }

  .button-stack {
    display: flex;
    flex-direction: column;
    gap: 8px;
  }

  .button-row {
    display: flex;
    gap: 8px;
  }

  .button-row .btn-secondary {
    flex: 1;
  }

  /* ═══════════════════════════════════════════════════════════════════════════════
     ITERATION CONTROL
     ═══════════════════════════════════════════════════════════════════════════════ */
  .controls-section {
    display: flex;
    flex-direction: column;
    gap: 12px;
  }

  .iteration-control {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 10px;
  }

  .iteration-control label {
    font-size: 0.7rem;
    color: var(--text-muted);
  }

  .iteration-input {
    display: flex;
    align-items: center;
    background: rgba(0, 0, 0, 0.3);
    border: 1px solid rgba(255, 255, 255, 0.08);
    border-radius: var(--radius-md);
    overflow: hidden;
  }

  .iter-btn {
    width: 28px;
    height: 28px;
    display: flex;
    align-items: center;
    justify-content: center;
    background: transparent;
    border: none;
    color: var(--text-secondary);
    font-size: 1rem;
    transition: all var(--transition-fast);
  }

  .iter-btn:hover:not(:disabled) {
    background: rgba(255, 255, 255, 0.1);
    color: var(--text-primary);
  }

  .iteration-input input {
    width: 40px;
    padding: 4px;
    text-align: center;
    font-size: 0.8rem;
    font-family: var(--font-mono);
    color: var(--text-primary);
    background: transparent;
    border: none;
    outline: none;
  }

  .iteration-input input::-webkit-inner-spin-button,
  .iteration-input input::-webkit-outer-spin-button {
    -webkit-appearance: none;
    margin: 0;
  }

  /* ═══════════════════════════════════════════════════════════════════════════════
     PROGRESS
     ═══════════════════════════════════════════════════════════════════════════════ */
  .progress-section {
    padding: 10px;
    background: rgba(0, 0, 0, 0.2);
    border: 1px solid rgba(255, 107, 53, 0.2);
    border-radius: var(--radius-md);
  }

  .progress-header {
    display: flex;
    justify-content: space-between;
    align-items: center;
    margin-bottom: 8px;
  }

  .phase-badge {
    font-size: 0.6rem;
    font-weight: 700;
    text-transform: uppercase;
    letter-spacing: 0.05em;
    color: var(--neon-orange);
    padding: 2px 6px;
    background: rgba(255, 107, 53, 0.1);
    border-radius: var(--radius-sm);
    animation: phasePulse 1.5s ease-in-out infinite;
  }

  @keyframes phasePulse {
    0%, 100% { opacity: 1; }
    50% { opacity: 0.7; }
  }

  .progress-stats {
    font-family: var(--font-mono);
    font-size: 0.65rem;
    color: var(--text-muted);
  }

  .progress-bar {
    height: 6px;
    background: rgba(255, 255, 255, 0.1);
    border-radius: 3px;
    overflow: hidden;
    position: relative;
  }

  .progress-fill {
    height: 100%;
    background: var(--gradient-primary);
    border-radius: 3px;
    transition: width 0.3s ease-out;
    position: relative;
  }

  .progress-glow {
    position: absolute;
    right: 0;
    top: 50%;
    transform: translateY(-50%);
    width: 20px;
    height: 100%;
    background: linear-gradient(90deg, transparent, rgba(255, 255, 255, 0.5));
    animation: progressGlow 1s ease-in-out infinite;
  }

  @keyframes progressGlow {
    0%, 100% { opacity: 0.5; }
    50% { opacity: 1; }
  }

  /* ═══════════════════════════════════════════════════════════════════════════════
     EXPORT BUTTONS
     ═══════════════════════════════════════════════════════════════════════════════ */
  .export-grid {
    display: grid;
    grid-template-columns: repeat(5, 1fr);
    gap: 6px;
    margin-bottom: 8px;
  }

  .btn-export {
    padding: 6px 8px;
    font-size: 0.65rem;
    font-weight: 600;
    border-radius: var(--radius-sm);
    border: 1px solid;
    background: transparent;
    transition: all var(--transition-fast);
  }

  .btn-export.html {
    color: #ff6b35;
    border-color: rgba(255, 107, 53, 0.3);
  }

  .btn-export.html:hover:not(:disabled) {
    background: rgba(255, 107, 53, 0.1);
  }

  .btn-export.pdf {
    color: #ff3366;
    border-color: rgba(255, 51, 102, 0.3);
  }

  .btn-export.pdf:hover:not(:disabled) {
    background: rgba(255, 51, 102, 0.1);
  }

  .btn-export.log {
    color: #00f5ff;
    border-color: rgba(0, 245, 255, 0.3);
  }

  .btn-export.log:hover:not(:disabled) {
    background: rgba(0, 245, 255, 0.1);
  }

  .btn-export.json {
    color: #ffd700;
    border-color: rgba(255, 215, 0, 0.3);
  }

  .btn-export.json:hover:not(:disabled) {
    background: rgba(255, 215, 0, 0.1);
  }

  .btn-export.csv {
    color: #22c55e;
    border-color: rgba(34, 197, 94, 0.3);
  }

  .btn-export.csv:hover:not(:disabled) {
    background: rgba(34, 197, 94, 0.1);
  }

  /* ═══════════════════════════════════════════════════════════════════════════════
     ANALYSIS PREVIEW
     ═══════════════════════════════════════════════════════════════════════════════ */
  .analysis-preview {
    display: flex;
    align-items: center;
    gap: 12px;
    padding: 10px;
    background: rgba(0, 0, 0, 0.2);
    border-radius: var(--radius-md);
    margin-bottom: 8px;
  }

  .preview-score {
    display: flex;
    flex-direction: column;
    align-items: center;
  }

  .score-ring {
    position: relative;
    width: 44px;
    height: 44px;
  }

  .score-ring svg {
    width: 100%;
    height: 100%;
    transform: rotate(-90deg);
  }

  .ring-bg {
    fill: none;
    stroke: rgba(255, 255, 255, 0.1);
    stroke-width: 3;
  }

  .ring-fill {
    fill: none;
    stroke: var(--score-color);
    stroke-width: 3;
    stroke-linecap: round;
    transition: stroke-dasharray 0.5s ease-out;
  }

  .score-value {
    position: absolute;
    inset: 0;
    display: flex;
    align-items: center;
    justify-content: center;
    font-family: var(--font-mono);
    font-size: 0.85rem;
    font-weight: 700;
    color: var(--score-color);
  }

  .score-label {
    font-size: 0.55rem;
    color: var(--text-muted);
    text-transform: uppercase;
    letter-spacing: 0.05em;
    margin-top: 2px;
  }

  .preview-stats {
    display: flex;
    gap: 14px;
  }

  .preview-stat {
    display: flex;
    flex-direction: column;
    align-items: center;
  }

  .stat-num {
    font-family: var(--font-mono);
    font-size: 1rem;
    font-weight: 600;
    color: var(--text-primary);
  }

  .stat-label {
    font-size: 0.55rem;
    color: var(--text-muted);
    text-transform: uppercase;
  }

  /* ═══════════════════════════════════════════════════════════════════════════════
     CONNECTION INFO
     ═══════════════════════════════════════════════════════════════════════════════ */
  .connection-info {
    padding: 0;
  }

  .info-grid {
    display: grid;
    grid-template-columns: repeat(2, 1fr);
    gap: 8px;
  }

  .info-item {
    display: flex;
    flex-direction: column;
    gap: 2px;
    padding: 8px;
    background: rgba(0, 0, 0, 0.2);
    border-radius: var(--radius-sm);
  }

  .info-label {
    font-size: 0.6rem;
    color: var(--text-muted);
    text-transform: uppercase;
    letter-spacing: 0.05em;
  }

  .info-value {
    font-size: 0.75rem;
    font-family: var(--font-mono);
    color: var(--text-primary);
    white-space: nowrap;
    overflow-x: auto;
    overflow-y: hidden;
    scrollbar-width: thin;
    scrollbar-color: var(--neon-cyan) transparent;
  }

  .info-value::-webkit-scrollbar {
    height: 4px;
  }

  .info-value::-webkit-scrollbar-track {
    background: transparent;
  }

  .info-value::-webkit-scrollbar-thumb {
    background: var(--neon-cyan);
    border-radius: 2px;
  }

  .info-value::-webkit-scrollbar-thumb:hover {
    background: var(--neon-magenta);
  }

  .info-value.success {
    color: var(--status-success);
  }

  /* ═══════════════════════════════════════════════════════════════════════════════
     MAIN CONTENT
     ═══════════════════════════════════════════════════════════════════════════════ */
  .main-content {
    flex: 1;
    display: flex;
    overflow: hidden;
    position: relative;
  }

  /* ═══════════════════════════════════════════════════════════════════════════════
     WELCOME STATE
     ═══════════════════════════════════════════════════════════════════════════════ */
  .welcome-state {
    flex: 1;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    padding: 40px;
    text-align: center;
  }

  .welcome-visual {
    position: relative;
    width: 140px;
    height: 140px;
    margin-bottom: 24px;
  }

  .hex-container {
    position: absolute;
    inset: 0;
    display: flex;
    align-items: center;
    justify-content: center;
  }

  .hex {
    position: absolute;
    width: 50px;
    height: 50px;
    border: 1px solid rgba(255, 107, 53, 0.2);
    transform: rotate(45deg);
    animation: hexFloat 4s ease-in-out infinite;
    animation-delay: calc(var(--i) * 0.15s);
  }

  @keyframes hexFloat {
    0%, 100% { transform: rotate(45deg) scale(0.7); opacity: 0.2; }
    50% { transform: rotate(45deg) scale(1.3); opacity: 0.5; }
  }

  .welcome-icon {
    position: absolute;
    top: 50%;
    left: 50%;
    transform: translate(-50%, -50%);
    filter: drop-shadow(0 0 20px rgba(255, 107, 53, 0.5));
    animation: iconFloat 3s ease-in-out infinite;
  }

  @keyframes iconFloat {
    0%, 100% { transform: translate(-50%, -50%) translateY(0); }
    50% { transform: translate(-50%, -50%) translateY(-8px); }
  }

  .welcome-title {
    font-size: 2.5rem;
    margin-bottom: 8px;
  }

  .welcome-subtitle {
    font-size: 0.85rem;
    color: var(--text-secondary);
    text-transform: uppercase;
    letter-spacing: 0.25em;
    margin-bottom: 16px;
  }

  .welcome-desc {
    color: var(--text-muted);
    max-width: 420px;
    line-height: 1.7;
    margin-bottom: 32px;
  }

  .feature-cards {
    display: grid;
    grid-template-columns: repeat(4, 1fr);
    gap: 12px;
    max-width: 540px;
  }

  .feature-card {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 10px;
    padding: 16px 12px;
    background: var(--bg-glass);
    border: 1px solid rgba(255, 255, 255, 0.05);
    border-radius: var(--radius-lg);
    transition: all var(--transition-normal);
    animation: cardFadeIn 0.5s ease-out backwards;
    animation-delay: var(--delay);
  }

  @keyframes cardFadeIn {
    from {
      opacity: 0;
      transform: translateY(20px);
    }
    to {
      opacity: 1;
      transform: translateY(0);
    }
  }

  .feature-card:hover {
    transform: translateY(-4px);
    border-color: var(--accent);
    box-shadow: 0 8px 30px color-mix(in srgb, var(--accent) 25%, transparent);
  }

  .feature-icon {
    width: 40px;
    height: 40px;
    display: flex;
    align-items: center;
    justify-content: center;
    background: rgba(255, 255, 255, 0.05);
    border-radius: var(--radius-md);
    color: var(--accent);
    transition: all var(--transition-normal);
  }

  .feature-card:hover .feature-icon {
    transform: scale(1.1);
    box-shadow: 0 0 20px color-mix(in srgb, var(--accent) 40%, transparent);
  }

  .feature-card span {
    font-size: 0.65rem;
    font-weight: 500;
    text-transform: uppercase;
    letter-spacing: 0.05em;
    color: var(--text-secondary);
  }

  /* ═══════════════════════════════════════════════════════════════════════════════
     READY STATE
     ═══════════════════════════════════════════════════════════════════════════════ */
  .ready-state {
    flex: 1;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    text-align: center;
  }

  .ready-visual {
    position: relative;
    width: 120px;
    height: 120px;
    margin-bottom: 24px;
  }

  .pulse-rings {
    position: absolute;
    inset: 0;
  }

  .ring {
    position: absolute;
    inset: 0;
    border: 2px solid var(--neon-cyan);
    border-radius: 50%;
    animation: ringPulse 2s ease-out infinite;
  }

  .ring:nth-child(2) { animation-delay: 0.5s; }
  .ring:nth-child(3) { animation-delay: 1s; }

  @keyframes ringPulse {
    0% { transform: scale(0.5); opacity: 1; }
    100% { transform: scale(1.5); opacity: 0; }
  }

  .ready-icon {
    position: absolute;
    top: 50%;
    left: 50%;
    transform: translate(-50%, -50%);
    width: 64px;
    height: 64px;
    display: flex;
    align-items: center;
    justify-content: center;
    background: var(--bg-glass);
    border-radius: 50%;
    color: var(--neon-cyan);
    animation: readyPulse 2s ease-in-out infinite;
  }

  @keyframes readyPulse {
    0%, 100% { box-shadow: 0 0 0 0 rgba(0, 245, 255, 0.4); }
    50% { box-shadow: 0 0 0 15px rgba(0, 245, 255, 0); }
  }

  .ready-state h2 {
    font-size: 1.5rem;
    margin-bottom: 8px;
  }

  .text-secondary { color: var(--text-secondary); }
  .text-muted { color: var(--text-muted); font-size: 0.85rem; margin-top: 4px; }
  .text-cyan { color: var(--neon-cyan); }
  .mono { font-family: var(--font-mono); }

  /* ═══════════════════════════════════════════════════════════════════════════════
     RESULTS VIEW
     ═══════════════════════════════════════════════════════════════════════════════ */
  .results-view {
    flex: 1;
    display: flex;
    flex-direction: column;
    overflow: hidden;
  }

  .results-header {
    padding: 12px 16px;
    background: rgba(13, 19, 32, 0.6);
    border-bottom: 1px solid rgba(255, 255, 255, 0.04);
    flex-shrink: 0;
  }

  .stats-row {
    display: flex;
    gap: 10px;
  }

  .stat-chip {
    flex: 1;
    display: flex;
    flex-direction: column;
    align-items: center;
    padding: 10px;
    background: var(--bg-glass);
    border: 1px solid rgba(255, 255, 255, 0.05);
    border-radius: var(--radius-md);
    transition: all var(--transition-fast);
  }

  .stat-chip:hover {
    border-color: rgba(255, 255, 255, 0.1);
    transform: translateY(-1px);
  }

  .stat-chip .stat-value {
    font-size: 1.25rem;
    font-weight: 700;
    font-family: var(--font-mono);
    color: var(--text-primary);
  }

  .stat-chip .stat-label {
    font-size: 0.6rem;
    text-transform: uppercase;
    letter-spacing: 0.08em;
    color: var(--text-muted);
    margin-top: 2px;
  }

  .stat-chip.success .stat-value { color: var(--status-success); }
  .stat-chip.error .stat-value { color: var(--status-error); }

  .results-body {
    flex: 1;
    display: flex;
    overflow: hidden;
  }

  .results-list {
    width: 280px;
    flex-shrink: 0;
    overflow-y: auto;
    background: rgba(10, 15, 26, 0.5);
    border-right: 1px solid rgba(255, 255, 255, 0.04);
  }

  .results-section {
    padding: 12px;
  }

  .section-label {
    font-size: 0.6rem;
    font-weight: 600;
    text-transform: uppercase;
    letter-spacing: 0.12em;
    color: var(--text-muted);
    margin-bottom: 8px;
    padding-left: 8px;
  }

  .section-label.iter {
    color: var(--neon-cyan);
  }

  .command-list {
    display: flex;
    flex-direction: column;
    gap: 2px;
  }

  .command-list.compact {
    gap: 1px;
  }

  .command-item {
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 8px 10px;
    background: transparent;
    border: 1px solid transparent;
    border-radius: var(--radius-sm);
    cursor: pointer;
    text-align: left;
    width: 100%;
    transition: all var(--transition-fast);
    color: var(--text-primary);
  }

  .command-item:hover {
    background: rgba(255, 255, 255, 0.04);
  }

  .command-item.selected {
    background: rgba(255, 107, 53, 0.1);
    border-color: rgba(255, 107, 53, 0.3);
  }

  .command-item.compact {
    padding: 5px 8px;
  }

  .command-idx {
    font-family: var(--font-mono);
    font-size: 0.6rem;
    color: var(--text-muted);
    width: 18px;
    flex-shrink: 0;
  }

  .command-info {
    flex: 1;
    min-width: 0;
  }

  .command-name {
    display: block;
    font-size: 0.75rem;
    font-weight: 500;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .command-meta {
    display: block;
    font-size: 0.6rem;
    color: var(--text-muted);
  }

  .command-item.compact .command-name {
    font-size: 0.7rem;
  }

  .command-status {
    flex-shrink: 0;
  }

  .command-item.success .command-status { color: var(--status-success); }
  .command-item.error .command-status { color: var(--status-error); }

  /* ═══════════════════════════════════════════════════════════════════════════════
     OUTPUT PANEL
     ═══════════════════════════════════════════════════════════════════════════════ */
  .output-panel {
    flex: 1;
    display: flex;
    flex-direction: column;
    overflow: hidden;
    padding: 16px;
  }

  .output-header {
    display: flex;
    justify-content: space-between;
    align-items: flex-start;
    margin-bottom: 12px;
    padding-bottom: 12px;
    border-bottom: 1px solid rgba(255, 255, 255, 0.06);
  }

  .output-title {
    display: flex;
    flex-direction: column;
    gap: 2px;
  }

  .output-name {
    font-size: 1rem;
    font-weight: 600;
    color: var(--text-primary);
  }

  .output-category {
    font-size: 0.7rem;
    color: var(--text-muted);
  }

  .output-meta {
    display: flex;
    gap: 12px;
  }

  .meta-item {
    font-size: 0.7rem;
    font-family: var(--font-mono);
    color: var(--text-muted);
  }

  .meta-item.success { color: var(--status-success); }
  .meta-item.error { color: var(--status-error); }

  .terminal {
    flex: 1;
    display: flex;
    flex-direction: column;
    background: rgba(0, 0, 0, 0.4);
    border: 1px solid rgba(0, 245, 255, 0.15);
    border-radius: var(--radius-md);
    overflow: hidden;
  }

  .terminal-header {
    padding: 8px 12px;
    background: rgba(0, 0, 0, 0.3);
    border-bottom: 1px solid rgba(255, 255, 255, 0.05);
  }

  .terminal-prompt {
    font-family: var(--font-mono);
    font-size: 0.7rem;
    color: var(--neon-cyan);
    opacity: 0.8;
  }

  .terminal-body {
    flex: 1;
    padding: 12px;
    overflow: auto;
    font-family: var(--font-mono);
    font-size: 0.75rem;
    line-height: 1.6;
  }

  .terminal-line {
    padding: 1px 4px;
    margin: 1px 0;
    border-radius: 2px;
    transition: background var(--transition-fast);
  }

  .terminal-line:hover {
    background: rgba(255, 255, 255, 0.03);
  }

  .terminal-line.error {
    color: var(--status-error);
  }

  .terminal-line.highlight {
    color: var(--neon-orange);
    background: rgba(255, 107, 53, 0.1);
    border-left: 2px solid var(--neon-orange);
    padding-left: 8px;
    margin-left: -2px;
  }

  /* Output Analysis Enrichment */
  .output-insights {
    background: linear-gradient(135deg, rgba(255, 215, 0, 0.08), rgba(255, 107, 53, 0.05));
    border: 1px solid rgba(255, 215, 0, 0.2);
    border-radius: var(--radius-sm);
    padding: 10px 12px;
    margin: 0 0 8px 0;
  }

  .insight-summary {
    font-size: 0.8rem;
    font-weight: 500;
    color: #ffd700;
    margin-bottom: 6px;
  }

  .insight-tags {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
  }

  .insight-tag {
    font-size: 0.65rem;
    font-family: var(--font-mono);
    padding: 2px 8px;
    background: rgba(255, 215, 0, 0.15);
    border: 1px solid rgba(255, 215, 0, 0.3);
    border-radius: 10px;
    color: #ffd700;
  }

  .terminal-line.critical {
    color: #ff4444;
    background: rgba(255, 68, 68, 0.15);
    border-left: 3px solid #ff4444;
    padding-left: 10px;
    margin-left: -3px;
    font-weight: 600;
  }

  .terminal-line.error {
    color: var(--status-error);
    background: rgba(239, 68, 68, 0.08);
    border-left: 2px solid var(--status-error);
    padding-left: 8px;
    margin-left: -2px;
  }

  .terminal-line.warning {
    color: #ffd700;
    background: rgba(255, 215, 0, 0.08);
    border-left: 2px solid #ffd700;
    padding-left: 8px;
    margin-left: -2px;
  }

  .terminal-line.info {
    color: var(--neon-cyan);
    background: rgba(0, 245, 255, 0.05);
    border-left: 2px solid rgba(0, 245, 255, 0.4);
    padding-left: 8px;
    margin-left: -2px;
  }

  .terminal-line.metric {
    color: var(--neon-magenta);
    background: rgba(255, 0, 255, 0.05);
    border-left: 2px solid rgba(255, 0, 255, 0.3);
    padding-left: 8px;
    margin-left: -2px;
  }

  .line-annotation {
    display: inline-block;
    margin-left: 12px;
    font-size: 0.7rem;
    font-style: italic;
    color: #ffd700;
    opacity: 0.9;
    background: rgba(255, 215, 0, 0.1);
    padding: 1px 6px;
    border-radius: 3px;
  }

  .no-selection {
    flex: 1;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    color: var(--text-muted);
  }

  .no-selection svg {
    opacity: 0.3;
    margin-bottom: 12px;
  }

  .no-selection p {
    font-size: 0.85rem;
  }

  /* ═══════════════════════════════════════════════════════════════════════════════
     SPINNER
     ═══════════════════════════════════════════════════════════════════════════════ */
  .spinner {
    width: 16px;
    height: 16px;
    border: 2px solid transparent;
    border-top-color: currentColor;
    border-right-color: currentColor;
    border-radius: 50%;
    animation: spin 0.7s linear infinite;
  }

  @keyframes spin {
    to { transform: rotate(360deg); }
  }

  /* ═══════════════════════════════════════════════════════════════════════════════
     MODAL
     ═══════════════════════════════════════════════════════════════════════════════ */
  .modal-overlay {
    position: fixed;
    inset: 0;
    background: rgba(5, 8, 15, 0.85);
    backdrop-filter: blur(8px);
    display: flex;
    align-items: center;
    justify-content: center;
    z-index: 1000;
    padding: 20px;
  }

  .modal {
    width: 100%;
    max-width: 520px;
    background: var(--bg-primary);
    border: 1px solid rgba(255, 255, 255, 0.1);
    border-radius: var(--radius-xl);
    box-shadow: 0 25px 80px rgba(0, 0, 0, 0.6);
    overflow: hidden;
  }

  .modal-header {
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 16px 20px;
    border-bottom: 1px solid rgba(255, 255, 255, 0.06);
  }

  .modal-header h2 {
    display: flex;
    align-items: center;
    gap: 10px;
    font-size: 1rem;
    font-weight: 600;
    margin: 0;
  }

  .modal-close {
    display: flex;
    align-items: center;
    justify-content: center;
    width: 32px;
    height: 32px;
    min-width: 32px;
    min-height: 32px;
    border-radius: 8px;
    background: transparent;
    border: none;
    color: var(--text-muted);
    cursor: pointer;
    transition: all var(--transition-fast);
    position: relative;
    z-index: 20;
    flex-shrink: 0;
  }

  .modal-close:hover {
    background: rgba(255, 255, 255, 0.1);
    color: var(--text-primary);
  }

  .modal-close:active {
    transform: scale(0.95);
  }

  .modal-body {
    padding: 20px;
  }

  .modal-footer {
    display: flex;
    justify-content: flex-end;
    gap: 10px;
    padding: 16px 20px;
    border-top: 1px solid rgba(255, 255, 255, 0.06);
    background: rgba(0, 0, 0, 0.2);
  }

  .modal-footer button {
    min-width: 100px;
  }

  /* ═══════════════════════════════════════════════════════════════════════════════
     FORMAT SELECTOR
     ═══════════════════════════════════════════════════════════════════════════════ */
  .format-selector {
    display: flex;
    flex-direction: column;
    gap: 8px;
    margin-bottom: 20px;
  }

  .format-option {
    cursor: pointer;
  }

  .format-option input {
    display: none;
  }

  .format-card {
    display: flex;
    align-items: center;
    gap: 12px;
    padding: 12px;
    background: rgba(255, 255, 255, 0.02);
    border: 1px solid rgba(255, 255, 255, 0.06);
    border-radius: var(--radius-md);
    transition: all var(--transition-fast);
  }

  .format-option:hover .format-card {
    background: rgba(255, 255, 255, 0.04);
    border-color: rgba(255, 255, 255, 0.1);
  }

  .format-option.selected .format-card {
    background: rgba(255, 107, 53, 0.1);
    border-color: rgba(255, 107, 53, 0.4);
  }

  .format-icon {
    width: 36px;
    height: 36px;
    display: flex;
    align-items: center;
    justify-content: center;
    background: rgba(255, 255, 255, 0.05);
    border-radius: var(--radius-sm);
    font-size: 1.2rem;
  }

  .format-icon.html { color: #ff6b35; }
  .format-icon.pdf { color: #ff3366; }
  .format-icon.log { color: #00f5ff; }
  .format-icon.json { color: #ffd700; }
  .format-icon.csv { color: #22c55e; }

  .format-details {
    flex: 1;
    display: flex;
    flex-direction: column;
    gap: 2px;
  }

  .format-details strong {
    font-size: 0.85rem;
    font-weight: 600;
  }

  .format-details span {
    font-size: 0.7rem;
    color: var(--text-muted);
  }

  .recommended-badge {
    font-size: 0.6rem;
    font-weight: 600;
    padding: 3px 8px;
    background: rgba(0, 255, 136, 0.1);
    color: var(--status-success);
    border-radius: 10px;
    text-transform: uppercase;
    letter-spacing: 0.05em;
  }

  /* ═══════════════════════════════════════════════════════════════════════════════
     EXPORT SUMMARY
     ═══════════════════════════════════════════════════════════════════════════════ */
  .export-summary {
    padding: 16px;
    background: rgba(0, 0, 0, 0.2);
    border-radius: var(--radius-md);
  }

  .export-summary h4 {
    font-size: 0.7rem;
    font-weight: 600;
    text-transform: uppercase;
    letter-spacing: 0.1em;
    color: var(--text-muted);
    margin: 0 0 12px;
  }

  .summary-grid {
    display: grid;
    grid-template-columns: repeat(4, 1fr);
    gap: 12px;
  }

  .summary-item {
    display: flex;
    flex-direction: column;
    align-items: center;
    text-align: center;
  }

  .summary-value {
    font-family: var(--font-mono);
    font-size: 1.25rem;
    font-weight: 700;
    color: var(--text-primary);
  }

  .summary-value.success { color: var(--status-success); }

  .summary-label {
    font-size: 0.6rem;
    color: var(--text-muted);
    text-transform: uppercase;
    margin-top: 2px;
  }

  /* ═══════════════════════════════════════════════════════════════════════════════
     EXPORT SUCCESS
     ═══════════════════════════════════════════════════════════════════════════════ */
  .export-success {
    display: flex;
    flex-direction: column;
    align-items: center;
    text-align: center;
    padding: 20px;
  }

  .success-icon {
    width: 72px;
    height: 72px;
    display: flex;
    align-items: center;
    justify-content: center;
    background: rgba(0, 255, 136, 0.1);
    border-radius: 50%;
    color: var(--status-success);
    margin-bottom: 16px;
    animation: successPop 0.5s ease-out;
  }

  @keyframes successPop {
    0% { transform: scale(0); }
    50% { transform: scale(1.2); }
    100% { transform: scale(1); }
  }

  .export-success h3 {
    font-size: 1.25rem;
    margin: 0 0 8px;
  }

  .export-path {
    font-family: var(--font-mono);
    font-size: 0.7rem;
    color: var(--text-muted);
    word-break: break-all;
    margin-bottom: 20px;
  }

  .success-actions {
    display: flex;
    gap: 10px;
  }

  .success-actions button {
    min-width: 120px;
  }

  /* ═══════════════════════════════════════════════════════════════════════════════
     ANALYSIS MODAL
     ═══════════════════════════════════════════════════════════════════════════════ */
  .analysis-modal {
    width: 100%;
    max-width: 1000px;
    max-height: 90vh;
    background: var(--bg-primary);
    border: 1px solid rgba(255, 255, 255, 0.1);
    border-radius: var(--radius-xl);
    box-shadow: 0 25px 80px rgba(0, 0, 0, 0.6);
    display: flex;
    flex-direction: column;
    overflow: hidden;
  }

  .analysis-header {
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 16px 20px;
    border-bottom: 1px solid rgba(255, 255, 255, 0.06);
    flex-shrink: 0;
  }

  .header-left {
    display: flex;
    align-items: center;
    gap: 20px;
    flex: 1;
    min-width: 0;
    overflow: hidden;
  }

  .analysis-header h2 {
    display: flex;
    align-items: center;
    gap: 10px;
    font-size: 1rem;
    font-weight: 600;
    margin: 0;
  }

  .health-overview {
    display: flex;
    align-items: baseline;
    gap: 4px;
    font-family: var(--font-mono);
  }

  .health-score {
    font-size: 1.5rem;
    font-weight: 700;
    color: var(--health-color);
  }

  .health-divider {
    font-size: 1rem;
    color: var(--text-muted);
  }

  .health-max {
    font-size: 0.85rem;
    color: var(--text-muted);
  }

  .health-badge {
    margin-left: 12px;
    font-size: 0.65rem;
    font-weight: 600;
    padding: 3px 10px;
    border-radius: 10px;
    text-transform: uppercase;
    letter-spacing: 0.05em;
  }

  .health-badge.status-excellent,
  .health-badge.status-good {
    background: rgba(0, 255, 136, 0.1);
    color: var(--status-success);
  }

  .health-badge.status-fair {
    background: rgba(255, 215, 0, 0.1);
    color: var(--status-warning);
  }

  .health-badge.status-poor {
    background: rgba(255, 107, 53, 0.1);
    color: #ff6b35;
  }

  .health-badge.status-critical {
    background: rgba(255, 51, 102, 0.1);
    color: var(--status-error);
  }

  .header-actions {
    display: flex;
    align-items: center;
    gap: 8px;
    position: relative;
    z-index: 10;
    flex-shrink: 0;
  }

  .btn-export-sm {
    display: flex;
    align-items: center;
    gap: 6px;
    padding: 6px 12px;
    font-size: 0.7rem;
    font-weight: 500;
    background: rgba(255, 255, 255, 0.05);
    border: 1px solid rgba(255, 255, 255, 0.1);
    border-radius: var(--radius-sm);
    color: var(--text-secondary);
    cursor: pointer;
    transition: all var(--transition-fast);
  }

  .btn-export-sm:hover:not(:disabled) {
    background: rgba(255, 255, 255, 0.1);
    color: var(--text-primary);
  }

  .analysis-body {
    flex: 1;
    overflow-y: auto;
    padding: 20px;
    display: flex;
    flex-direction: column;
    gap: 16px;
  }

  .analysis-card {
    background: rgba(0, 0, 0, 0.2);
    border: 1px solid rgba(255, 255, 255, 0.05);
    border-radius: var(--radius-lg);
    padding: 16px;
  }

  .analysis-card h3 {
    display: flex;
    align-items: center;
    gap: 8px;
    font-size: 0.8rem;
    font-weight: 600;
    color: var(--text-primary);
    margin: 0 0 12px;
  }

  .alert-count,
  .metric-count {
    font-size: 0.65rem;
    font-weight: 500;
    padding: 2px 8px;
    background: rgba(255, 255, 255, 0.1);
    border-radius: 10px;
    color: var(--text-muted);
    margin-left: auto;
  }

  .summary-list {
    list-style: none;
    padding: 0;
    margin: 0;
    display: flex;
    flex-direction: column;
    gap: 6px;
  }

  .summary-list li {
    padding: 8px 12px;
    background: rgba(255, 255, 255, 0.02);
    border-left: 3px solid var(--neon-cyan);
    border-radius: 0 var(--radius-sm) var(--radius-sm) 0;
    font-size: 0.8rem;
    line-height: 1.5;
  }

  .summary-list li.critical {
    border-left-color: var(--status-error);
    background: rgba(255, 51, 102, 0.08);
  }

  .summary-list li.warning {
    border-left-color: var(--status-warning);
    background: rgba(255, 215, 0, 0.08);
  }

  /* Alerts */
  .alerts-scroll {
    max-height: 250px;
    overflow-y: auto;
    display: flex;
    flex-direction: column;
    gap: 8px;
  }

  .alert-item {
    padding: 12px;
    background: rgba(255, 255, 255, 0.02);
    border-radius: var(--radius-md);
    border-left: 3px solid;
  }

  .alert-item.severity-critical {
    border-left-color: var(--status-error);
    background: rgba(255, 51, 102, 0.05);
  }

  .alert-item.severity-high {
    border-left-color: #ff6b35;
    background: rgba(255, 107, 53, 0.05);
  }

  .alert-item.severity-medium {
    border-left-color: var(--status-warning);
    background: rgba(255, 215, 0, 0.05);
  }

  .alert-item.severity-low {
    border-left-color: var(--text-muted);
  }

  .alert-top {
    display: flex;
    align-items: center;
    gap: 10px;
    margin-bottom: 6px;
  }

  .alert-priority {
    font-family: var(--font-mono);
    font-size: 0.65rem;
    font-weight: 700;
    background: rgba(255, 255, 255, 0.1);
    padding: 2px 6px;
    border-radius: var(--radius-sm);
  }

  .alert-type {
    font-size: 0.6rem;
    text-transform: uppercase;
    letter-spacing: 0.05em;
    color: var(--text-muted);
  }

  .alert-metric {
    font-weight: 600;
    font-size: 0.8rem;
  }

  .alert-severity {
    font-size: 0.6rem;
    font-weight: 600;
    text-transform: uppercase;
    margin-left: auto;
  }

  .alert-desc {
    font-size: 0.8rem;
    color: var(--text-secondary);
    margin: 0 0 4px;
  }

  .alert-rec {
    font-size: 0.7rem;
    color: var(--text-muted);
    font-style: italic;
    margin: 0;
  }

  /* Metrics Grid */
  .metrics-grid {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(180px, 1fr));
    gap: 10px;
  }

  .metric-card {
    display: flex;
    flex-direction: column;
    gap: 8px;
    padding: 12px;
    background: rgba(255, 255, 255, 0.02);
    border: 1px solid rgba(255, 255, 255, 0.05);
    border-radius: var(--radius-md);
    cursor: pointer;
    transition: all var(--transition-fast);
    text-align: left;
    color: inherit;
  }

  .metric-card:hover {
    background: rgba(255, 255, 255, 0.05);
    border-color: rgba(0, 245, 255, 0.3);
    transform: translateY(-2px);
  }

  .metric-card.selected {
    background: rgba(0, 245, 255, 0.1);
    border-color: var(--neon-cyan);
  }

  /* Enhanced priority-based metric card styling */
  .metric-card.critical {
    border-left: 4px solid var(--neon-red);
    background: linear-gradient(135deg, rgba(255, 51, 102, 0.12), rgba(255, 51, 102, 0.02));
    animation: criticalPulse 2s ease-in-out infinite;
  }

  .metric-card.warning {
    border-left: 4px solid var(--neon-orange);
    background: linear-gradient(135deg, rgba(255, 150, 50, 0.1), rgba(255, 150, 50, 0.02));
  }

  .metric-card.healthy {
    border-left: 4px solid var(--status-success);
  }

  @keyframes criticalPulse {
    0%, 100% { box-shadow: 0 0 0 0 rgba(255, 51, 102, 0); }
    50% { box-shadow: 0 0 8px 2px rgba(255, 51, 102, 0.3); }
  }

  .metric-name-group {
    display: flex;
    flex-direction: column;
    gap: 2px;
    flex: 1;
    min-width: 0;
  }

  .metric-friendly-name {
    font-weight: 600;
    font-size: 0.8rem;
    color: var(--text-primary);
    line-height: 1.3;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .metric-technical-name {
    font-size: 0.6rem;
    color: var(--text-muted);
    font-family: var(--font-mono);
    opacity: 0.7;
  }

  .metric-insight {
    font-size: 0.7rem;
    color: var(--text-secondary);
    background: rgba(255, 255, 255, 0.03);
    padding: 6px 8px;
    border-radius: var(--radius-sm);
    line-height: 1.4;
    overflow: hidden;
    text-overflow: ellipsis;
    display: -webkit-box;
    -webkit-line-clamp: 2;
    -webkit-box-orient: vertical;
  }

  .metric-trend-indicator {
    font-size: 1rem;
    margin-left: auto;
  }

  .anomaly-badge.critical-anomaly {
    background: var(--neon-red);
    animation: flash 1s ease-in-out infinite;
  }

  @keyframes flash {
    0%, 100% { opacity: 1; }
    50% { opacity: 0.7; }
  }

  .metric-top {
    display: flex;
    justify-content: space-between;
    align-items: center;
  }

  .metric-name {
    font-weight: 600;
    font-size: 0.75rem;
  }

  .metric-health {
    font-size: 0.6rem;
    font-weight: 700;
    padding: 2px 6px;
    border-radius: var(--radius-sm);
    color: white;
  }

  .metric-health-status {
    font-size: 0.55rem;
    font-weight: 600;
    padding: 3px 8px;
    border-radius: var(--radius-sm);
    text-transform: uppercase;
    letter-spacing: 0.03em;
    white-space: nowrap;
  }

  .metric-health-status.excellent {
    background: var(--status-success);
    color: #000;
  }

  .metric-health-status.good {
    background: #22c55e;
    color: #000;
  }

  .metric-health-status.fair {
    background: var(--neon-orange);
    color: #000;
  }

  .metric-health-status.poor {
    background: #f97316;
    color: #fff;
  }

  .metric-health-status.critical {
    background: var(--neon-red);
    color: #fff;
  }

  .metric-stats {
    display: flex;
    justify-content: space-between;
    gap: 8px;
  }

  .m-stat {
    display: flex;
    flex-direction: column;
    align-items: center;
  }

  .m-label {
    font-size: 0.55rem;
    color: var(--text-muted);
    text-transform: uppercase;
  }

  .m-value {
    font-family: var(--font-mono);
    font-size: 0.7rem;
    font-weight: 600;
  }

  .sparkline {
    height: 24px;
    display: flex;
    align-items: flex-end;
    gap: 1px;
  }

  .spark-bar {
    flex: 1;
    background: linear-gradient(to top, var(--neon-cyan), var(--neon-magenta));
    border-radius: 1px 1px 0 0;
    min-width: 2px;
    transition: height 0.3s ease-out;
  }

  .trend-increasing { color: var(--status-error) !important; }
  .trend-decreasing { color: var(--status-success) !important; }
  .trend-stable { color: var(--text-muted) !important; }
  .trend-volatile { color: var(--status-warning) !important; }

  /* Metric Details */
  .details-grid {
    display: grid;
    grid-template-columns: repeat(3, 1fr);
    gap: 12px;
  }

  .detail-section {
    background: rgba(255, 255, 255, 0.02);
    padding: 12px;
    border-radius: var(--radius-md);
  }

  .detail-section.full {
    grid-column: 1 / -1;
  }

  .detail-section h4 {
    font-size: 0.65rem;
    text-transform: uppercase;
    letter-spacing: 0.1em;
    color: var(--neon-cyan);
    margin: 0 0 10px;
  }

  .stats-table {
    display: flex;
    flex-direction: column;
    gap: 4px;
  }

  .stat-row {
    display: flex;
    justify-content: space-between;
    font-size: 0.75rem;
  }

  .stat-row span:first-child {
    color: var(--text-muted);
  }

  .stat-row span:last-child {
    font-family: var(--font-mono);
    color: var(--text-primary);
  }

  /* Enhanced Detail Panel Styles */
  .detail-header-title {
    display: flex;
    flex-direction: column;
    gap: 2px;
    flex: 1;
  }

  .detail-friendly-name {
    font-weight: 600;
    font-size: 0.95rem;
    color: var(--text-primary);
  }

  .detail-technical-name {
    font-size: 0.7rem;
    color: var(--text-muted);
    font-family: var(--font-mono);
  }

  /* Context Sections */
  .context-section {
    padding: 14px;
    background: rgba(255, 255, 255, 0.02);
    border-radius: var(--radius-md);
    margin-bottom: 12px;
    border-left: 3px solid var(--neon-cyan);
  }

  .context-section.why-it-matters {
    border-left-color: var(--neon-violet);
  }

  .context-section.what-to-watch {
    border-left-color: var(--neon-orange);
  }

  .context-section.current-assessment {
    border-left-color: var(--status-success);
    background: rgba(34, 197, 94, 0.05);
  }

  .context-section.related-metrics {
    border-left-color: var(--accent-blue);
  }

  .context-section h4 {
    font-size: 0.75rem;
    font-weight: 600;
    color: var(--text-primary);
    margin: 0 0 10px;
    display: flex;
    align-items: center;
    gap: 6px;
  }

  .context-description {
    font-size: 0.8rem;
    color: var(--text-secondary);
    line-height: 1.6;
    margin: 0;
  }

  /* Assessment Grid */
  .assessment-grid {
    display: grid;
    grid-template-columns: repeat(2, 1fr);
    gap: 12px;
  }

  .assessment-item {
    display: flex;
    flex-direction: column;
    gap: 4px;
    padding: 10px;
    background: rgba(255, 255, 255, 0.03);
    border-radius: var(--radius-sm);
  }

  .assessment-label {
    font-size: 0.65rem;
    text-transform: uppercase;
    letter-spacing: 0.05em;
    color: var(--text-muted);
  }

  .assessment-value {
    font-size: 0.9rem;
    font-weight: 600;
    color: var(--text-primary);
    display: flex;
    align-items: center;
    gap: 4px;
  }

  .assessment-value small {
    font-size: 0.7rem;
    color: var(--text-muted);
    font-weight: 400;
  }

  .assessment-badge {
    font-size: 0.7rem;
    font-weight: 600;
    padding: 4px 10px;
    border-radius: var(--radius-sm);
    text-transform: uppercase;
    letter-spacing: 0.03em;
  }

  .assessment-badge.critical {
    background: var(--neon-red);
    color: white;
  }

  .assessment-badge.warning {
    background: var(--neon-orange);
    color: white;
  }

  .assessment-badge.healthy {
    background: var(--status-success);
    color: white;
  }

  /* Related Metrics */
  .related-metrics-list {
    display: flex;
    flex-direction: column;
    gap: 10px;
  }

  .related-metric-item {
    padding: 10px;
    background: rgba(255, 255, 255, 0.03);
    border-radius: var(--radius-sm);
  }

  .related-metric-name {
    font-weight: 600;
    font-size: 0.8rem;
    color: var(--neon-cyan);
    display: block;
    margin-bottom: 4px;
  }

  .related-metric-strength {
    font-size: 0.65rem;
    color: var(--text-muted);
    font-family: var(--font-mono);
  }

  .related-metric-desc {
    font-size: 0.75rem;
    color: var(--text-secondary);
    margin: 6px 0 0;
    line-height: 1.5;
  }

  /* Technical Stats Section (Collapsible) */
  .technical-stats-section {
    margin-top: 16px;
    border: 1px solid rgba(255, 255, 255, 0.05);
    border-radius: var(--radius-md);
    overflow: hidden;
  }

  .technical-stats-section summary {
    padding: 12px;
    background: rgba(255, 255, 255, 0.02);
    cursor: pointer;
    display: flex;
    align-items: center;
    gap: 8px;
    user-select: none;
  }

  .technical-stats-section summary h4 {
    margin: 0;
    font-size: 0.75rem;
    font-weight: 600;
    color: var(--text-secondary);
    display: flex;
    align-items: center;
    gap: 6px;
  }

  .technical-stats-section summary:hover {
    background: rgba(255, 255, 255, 0.04);
  }

  .technical-stats-section[open] summary {
    border-bottom: 1px solid rgba(255, 255, 255, 0.05);
  }

  .technical-stats-section .detail-grid {
    padding: 12px;
  }

  .technical-stats-section .detail-section h5 {
    font-size: 0.65rem;
    text-transform: uppercase;
    letter-spacing: 0.1em;
    color: var(--text-muted);
    margin: 0 0 8px;
  }

  .rec-text {
    font-size: 0.7rem;
    color: var(--text-muted);
    font-style: italic;
    margin: 10px 0 0;
    line-height: 1.5;
  }

  .unit-badge {
    font-size: 0.6rem;
    font-weight: 500;
    padding: 2px 8px;
    background: rgba(255, 255, 255, 0.1);
    border-radius: 10px;
    color: var(--text-muted);
    margin-left: auto;
  }

  .outliers-wrap {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
  }

  .outlier-chip {
    font-size: 0.7rem;
    font-family: var(--font-mono);
    padding: 4px 8px;
    border-radius: var(--radius-sm);
    background: rgba(255, 255, 255, 0.03);
  }

  .outlier-chip.severity-extreme {
    background: rgba(255, 51, 102, 0.1);
    color: var(--status-error);
  }

  .outlier-chip.severity-moderate {
    background: rgba(255, 107, 53, 0.1);
    color: #ff6b35;
  }

  .changes-wrap {
    display: flex;
    flex-direction: column;
    gap: 6px;
  }

  .change-chip {
    display: flex;
    align-items: center;
    gap: 10px;
    font-size: 0.75rem;
    padding: 6px 10px;
    border-radius: var(--radius-sm);
    background: rgba(255, 255, 255, 0.03);
  }

  .change-iters {
    font-family: var(--font-mono);
    color: var(--text-muted);
  }

  .change-val {
    font-family: var(--font-mono);
    font-weight: 600;
  }

  .change-val.positive { color: var(--status-error); }
  .change-val.negative { color: var(--status-success); }

  .change-pct {
    font-family: var(--font-mono);
    font-size: 0.65rem;
    color: var(--text-muted);
  }

  .change-level {
    margin-left: auto;
    font-size: 0.6rem;
    text-transform: uppercase;
    color: var(--text-muted);
  }

  .sig-critical .change-level { color: var(--status-error); }
  .sig-high .change-level { color: #ff6b35; }

  /* Recommendations */
  .recs-list {
    list-style: decimal;
    padding-left: 20px;
    margin: 0;
  }

  .recs-list li {
    padding: 6px 0;
    font-size: 0.8rem;
    color: var(--text-secondary);
    line-height: 1.5;
  }

  /* ═══════════════════════════════════════════════════════════════════════════════
     FOOTER CREDIT
     ═══════════════════════════════════════════════════════════════════════════════ */
  /* ═══════════════════════════════════════════════════════════════════════════════
     RESPONSIVE
     ═══════════════════════════════════════════════════════════════════════════════ */
  @media (max-width: 1024px) {
    :root {
      --sidebar-width: 260px;
    }

    .feature-cards {
      grid-template-columns: repeat(2, 1fr);
    }

    .details-grid {
      grid-template-columns: 1fr;
    }

    .header-left {
      flex-direction: column;
      align-items: flex-start;
      gap: 8px;
    }

    .analysis-modal {
      max-width: 100%;
      max-height: 100vh;
      border-radius: 0;
    }
  }

  @media (max-width: 768px) {
    .sidebar {
      display: none;
    }

    .results-list {
      width: 200px;
    }

    .summary-grid {
      grid-template-columns: repeat(2, 1fr);
    }
  }

  /* ═══════════════════════════════════════════════════════════════════════════════
     V2 ENTERPRISE ANALYSIS STYLES
     ═══════════════════════════════════════════════════════════════════════════════ */

  .v2-badge {
    background: linear-gradient(135deg, var(--neon-cyan), var(--neon-magenta));
    color: var(--bg-void);
    font-size: 0.6rem;
    font-weight: 700;
    padding: 2px 6px;
    border-radius: 4px;
    margin-left: 6px;
    text-transform: uppercase;
    letter-spacing: 0.5px;
  }

  .v2-badge-header {
    background: linear-gradient(135deg, var(--neon-cyan), var(--neon-magenta));
    color: var(--bg-void);
    font-size: 0.7rem;
    font-weight: 700;
    padding: 3px 8px;
    border-radius: 4px;
    margin-left: 8px;
    text-transform: uppercase;
    letter-spacing: 0.5px;
  }

  .v2-toggle {
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 6px 0;
    margin-bottom: 8px;
    cursor: pointer;
    font-size: 0.75rem;
    color: var(--text-secondary);
  }

  .v2-toggle input[type="checkbox"] {
    width: 32px;
    height: 16px;
    appearance: none;
    background: var(--bg-elevated);
    border-radius: 8px;
    position: relative;
    cursor: pointer;
    transition: background var(--transition-fast);
  }

  .v2-toggle input[type="checkbox"]::before {
    content: '';
    position: absolute;
    width: 12px;
    height: 12px;
    border-radius: 50%;
    background: var(--text-muted);
    top: 2px;
    left: 2px;
    transition: all var(--transition-fast);
  }

  .v2-toggle input[type="checkbox"]:checked {
    background: linear-gradient(135deg, var(--neon-cyan), var(--neon-magenta));
  }

  .v2-toggle input[type="checkbox"]:checked::before {
    left: 18px;
    background: var(--bg-void);
  }

  .v2-modal .v2-header {
    border-bottom: 1px solid rgba(0, 245, 255, 0.2);
  }

  .tac-alert {
    display: flex;
    align-items: center;
    gap: 6px;
    background: rgba(255, 51, 102, 0.15);
    border: 1px solid var(--status-error);
    border-radius: var(--radius-sm);
    padding: 8px 12px;
    margin-top: 8px;
    font-size: 0.7rem;
    color: var(--status-error);
    animation: pulse 2s ease-in-out infinite;
  }

  @keyframes pulse {
    0%, 100% { opacity: 1; }
    50% { opacity: 0.7; }
  }

  .tac-escalation-card {
    background: rgba(255, 51, 102, 0.08) !important;
    border: 1px solid var(--status-error) !important;
  }

  .tac-escalation-card h3 {
    color: var(--status-error);
  }

  .tac-urgency {
    font-size: 0.65rem;
    padding: 2px 8px;
    border-radius: 4px;
    margin-left: auto;
    font-weight: 600;
    text-transform: uppercase;
  }

  .urgency-immediate { background: var(--status-error); color: white; }
  .urgency-urgent { background: #ff6b35; color: white; }
  .urgency-normal { background: var(--status-warning); color: var(--bg-void); }
  .urgency-none { background: var(--bg-elevated); color: var(--text-secondary); }

  .tac-details {
    display: grid;
    gap: 16px;
    margin-top: 12px;
  }

  .tac-section h4 {
    font-size: 0.75rem;
    color: var(--text-secondary);
    margin-bottom: 8px;
    text-transform: uppercase;
    letter-spacing: 0.5px;
  }

  .tac-metrics {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
  }

  .tac-metric-tag {
    background: var(--bg-elevated);
    padding: 4px 8px;
    border-radius: 4px;
    font-size: 0.7rem;
    font-family: var(--font-mono);
    color: var(--neon-cyan);
  }

  .tac-section ul {
    list-style: none;
    padding: 0;
    margin: 0;
  }

  .tac-section ul li {
    font-size: 0.75rem;
    color: var(--text-secondary);
    padding: 4px 0;
    padding-left: 12px;
    position: relative;
  }

  .tac-section ul li::before {
    content: '•';
    position: absolute;
    left: 0;
    color: var(--status-error);
  }

  .tac-section code {
    background: var(--bg-elevated);
    padding: 2px 6px;
    border-radius: 3px;
    font-size: 0.7rem;
    color: var(--neon-cyan);
  }

  .v2-summary-grid {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 16px;
  }

  .summary-section h4 {
    font-size: 0.75rem;
    color: var(--text-secondary);
    margin-bottom: 8px;
    text-transform: uppercase;
    letter-spacing: 0.5px;
  }

  .summary-section.actions {
    background: rgba(255, 51, 102, 0.05);
    padding: 12px;
    border-radius: var(--radius-sm);
    border-left: 3px solid var(--status-error);
  }

  .actions-list {
    padding-left: 20px;
    margin: 0;
  }

  .actions-list li {
    font-size: 0.75rem;
    color: var(--text-primary);
    padding: 4px 0;
  }

  .risk-assessment {
    margin-top: 12px;
    padding: 10px;
    background: var(--bg-elevated);
    border-radius: var(--radius-sm);
    display: flex;
    gap: 8px;
    align-items: flex-start;
  }

  .risk-label {
    font-size: 0.7rem;
    color: var(--text-muted);
    font-weight: 600;
    white-space: nowrap;
  }

  .risk-text {
    font-size: 0.75rem;
    color: var(--text-secondary);
  }

  .health-card .health-grid {
    display: grid;
    grid-template-columns: repeat(3, 1fr);
    gap: 12px;
    margin-top: 12px;
  }

  .health-stat {
    text-align: center;
    padding: 12px;
    background: var(--bg-elevated);
    border-radius: var(--radius-sm);
    border-left: 3px solid;
  }

  .health-stat.critical { border-color: var(--status-error); }
  .health-stat.warning { border-color: var(--status-warning); }
  .health-stat.healthy { border-color: var(--status-success); }

  .health-stat .stat-value {
    font-size: 1.5rem;
    font-weight: 700;
    display: block;
  }

  .health-stat.critical .stat-value { color: var(--status-error); }
  .health-stat.warning .stat-value { color: var(--status-warning); }
  .health-stat.healthy .stat-value { color: var(--status-success); }

  .health-stat .stat-label {
    font-size: 0.7rem;
    color: var(--text-muted);
    text-transform: uppercase;
    letter-spacing: 0.5px;
  }

  .top-concerns {
    margin-top: 16px;
  }

  .top-concerns h4 {
    font-size: 0.75rem;
    color: var(--text-secondary);
    margin-bottom: 8px;
  }

  .top-concerns ul {
    list-style: none;
    padding: 0;
    margin: 0;
  }

  .top-concerns li {
    font-size: 0.75rem;
    color: var(--text-secondary);
    padding: 6px 0;
    border-bottom: 1px solid var(--bg-elevated);
  }

  .top-concerns li:last-child {
    border-bottom: none;
  }

  .correlations-card .corr-count {
    background: var(--bg-elevated);
    padding: 2px 8px;
    border-radius: 10px;
    font-size: 0.65rem;
    color: var(--text-muted);
    margin-left: 8px;
  }

  .correlations-list {
    display: grid;
    gap: 12px;
    margin-top: 12px;
  }

  .correlation-item {
    background: var(--bg-elevated);
    padding: 12px;
    border-radius: var(--radius-sm);
    border-left: 3px solid var(--neon-cyan);
  }

  .corr-metrics {
    display: flex;
    align-items: center;
    gap: 8px;
    margin-bottom: 8px;
  }

  .corr-metric {
    font-family: var(--font-mono);
    font-size: 0.75rem;
    color: var(--neon-cyan);
    background: rgba(0, 245, 255, 0.1);
    padding: 2px 6px;
    border-radius: 3px;
  }

  .corr-arrow {
    color: var(--text-muted);
    font-size: 0.8rem;
  }

  .corr-strength {
    display: flex;
    align-items: center;
    gap: 8px;
    margin-bottom: 8px;
  }

  .strength-bar {
    flex: 1;
    height: 4px;
    background: var(--bg-secondary);
    border-radius: 2px;
    position: relative;
    overflow: hidden;
  }

  .strength-bar::after {
    content: '';
    position: absolute;
    left: 0;
    top: 0;
    height: 100%;
    width: var(--strength);
    background: linear-gradient(90deg, var(--neon-cyan), var(--neon-magenta));
    border-radius: 2px;
  }

  .strength-value {
    font-size: 0.7rem;
    font-weight: 600;
    color: var(--neon-cyan);
    min-width: 40px;
    text-align: right;
  }

  .corr-desc {
    font-size: 0.7rem;
    color: var(--text-secondary);
    margin: 0;
  }

  .anomaly-badge {
    display: inline-block;
    background: rgba(255, 51, 102, 0.15);
    color: var(--status-error);
    font-size: 0.6rem;
    padding: 2px 6px;
    border-radius: 3px;
    margin-top: 4px;
  }

  .detail-grid {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(200px, 1fr));
    gap: 16px;
    margin-top: 12px;
  }

  .detail-section {
    background: var(--bg-elevated);
    padding: 12px;
    border-radius: var(--radius-sm);
  }

  .detail-section h4 {
    font-size: 0.7rem;
    color: var(--text-muted);
    text-transform: uppercase;
    letter-spacing: 0.5px;
    margin-bottom: 10px;
    padding-bottom: 6px;
    border-bottom: 1px solid var(--bg-secondary);
  }

  .stats-table {
    display: flex;
    flex-direction: column;
    gap: 4px;
  }

  .stat-row {
    display: flex;
    justify-content: space-between;
    font-size: 0.7rem;
    padding: 3px 0;
  }

  .stat-row span:first-child {
    color: var(--text-muted);
  }

  .stat-row span:last-child {
    color: var(--text-primary);
    font-family: var(--font-mono);
  }

  .risk-factors-section,
  .anomalies-section {
    margin-top: 16px;
    padding-top: 16px;
    border-top: 1px solid var(--bg-elevated);
  }

  .risk-factors-section h4,
  .anomalies-section h4 {
    font-size: 0.75rem;
    color: var(--text-secondary);
    margin-bottom: 12px;
  }

  .risk-factors-list {
    display: grid;
    gap: 10px;
  }

  .risk-factor {
    background: var(--bg-elevated);
    padding: 10px;
    border-radius: var(--radius-sm);
    border-left: 3px solid;
  }

  .rf-severity {
    font-size: 0.6rem;
    font-weight: 700;
    text-transform: uppercase;
  }

  .rf-factor {
    font-size: 0.75rem;
    color: var(--text-primary);
    font-weight: 500;
    margin-left: 8px;
  }

  .rf-desc {
    font-size: 0.7rem;
    color: var(--text-secondary);
    margin: 6px 0 4px 0;
  }

  .rf-mitigation {
    font-size: 0.7rem;
    color: var(--neon-cyan);
    margin: 0;
    font-style: italic;
  }

  .anomalies-list {
    display: flex;
    flex-direction: column;
    gap: 6px;
  }

  .anomaly-item {
    display: flex;
    align-items: center;
    gap: 10px;
    background: var(--bg-elevated);
    padding: 8px 10px;
    border-radius: var(--radius-sm);
    font-size: 0.7rem;
    border-left: 3px solid;
  }

  .anomaly-item.severity-critical { border-color: var(--status-error); }
  .anomaly-item.severity-high { border-color: #ff6b35; }
  .anomaly-item.severity-medium { border-color: var(--status-warning); }
  .anomaly-item.severity-low { border-color: var(--status-success); }

  .anom-iter {
    color: var(--text-muted);
    font-family: var(--font-mono);
    min-width: 50px;
  }

  .anom-value {
    color: var(--text-primary);
    font-family: var(--font-mono);
    font-weight: 500;
    min-width: 80px;
  }

  .anom-type {
    color: var(--neon-cyan);
    min-width: 100px;
  }

  .anom-severity {
    font-weight: 600;
    text-transform: uppercase;
    font-size: 0.6rem;
  }

  .anomaly-item.severity-critical .anom-severity { color: var(--status-error); }
  .anomaly-item.severity-high .anom-severity { color: #ff6b35; }
  .anomaly-item.severity-medium .anom-severity { color: var(--status-warning); }
  .anomaly-item.severity-low .anom-severity { color: var(--status-success); }

  .anom-method {
    color: var(--text-muted);
    font-size: 0.65rem;
    margin-left: auto;
  }

  .close-details {
    background: none;
    border: none;
    color: var(--text-muted);
    font-size: 1.2rem;
    cursor: pointer;
    margin-left: auto;
    padding: 0 4px;
    transition: color var(--transition-fast);
  }

  .close-details:hover {
    color: var(--text-primary);
  }

  /* ═══════════════════════════════════════════════════════════════════════════════
     ANALYSIS ENGINE INLINE VIEW
     ═══════════════════════════════════════════════════════════════════════════════ */
  .main-content.analysis-mode {
    background: var(--bg-deep);
  }

  .analysis-engine-view {
    display: flex;
    flex-direction: column;
    height: 100%;
    overflow: hidden;
  }

  .analysis-engine-header {
    display: flex;
    justify-content: space-between;
    align-items: center;
    padding: 16px 24px;
    background: var(--bg-glass);
    backdrop-filter: blur(16px);
    border-bottom: 1px solid rgba(255, 255, 255, 0.06);
    flex-shrink: 0;
  }

  .analysis-header-left {
    display: flex;
    align-items: center;
    gap: 20px;
  }

  .analysis-header-left h2 {
    display: flex;
    align-items: center;
    gap: 10px;
    font-size: 1.25rem;
    font-weight: 600;
    color: var(--text-primary);
    margin: 0;
  }

  .analysis-header-left h2 svg {
    stroke: var(--neon-orange);
  }

  .analysis-header-actions {
    display: flex;
    gap: 8px;
  }

  .btn-export-action {
    display: flex;
    align-items: center;
    gap: 6px;
    padding: 8px 14px;
    background: linear-gradient(135deg, rgba(255, 107, 53, 0.15), rgba(255, 51, 102, 0.15));
    border: 1px solid rgba(255, 107, 53, 0.3);
    border-radius: var(--radius-md);
    color: var(--text-primary);
    font-size: 12px;
    font-weight: 500;
    cursor: pointer;
    transition: all 0.2s ease;
  }

  .btn-export-action:hover:not(:disabled) {
    background: linear-gradient(135deg, rgba(255, 107, 53, 0.25), rgba(255, 51, 102, 0.25));
    transform: translateY(-1px);
  }

  .btn-export-action:disabled {
    opacity: 0.5;
    cursor: not-allowed;
  }

  .btn-export-action.secondary {
    background: rgba(255, 255, 255, 0.05);
    border-color: rgba(255, 255, 255, 0.1);
  }

  .btn-export-action.secondary:hover:not(:disabled) {
    background: rgba(255, 255, 255, 0.1);
  }

  .analysis-engine-body {
    flex: 1;
    overflow-y: auto;
    padding: 24px;
    display: flex;
    flex-direction: column;
    gap: 20px;
  }

  .analysis-engine-body::-webkit-scrollbar {
    width: 8px;
  }

  .analysis-engine-body::-webkit-scrollbar-track {
    background: rgba(0, 0, 0, 0.2);
    border-radius: 4px;
  }

  .analysis-engine-body::-webkit-scrollbar-thumb {
    background: linear-gradient(180deg, var(--neon-orange), var(--neon-magenta));
    border-radius: 4px;
  }

  .analysis-section {
    background: var(--bg-glass);
    backdrop-filter: blur(16px);
    border: 1px solid rgba(255, 255, 255, 0.06);
    border-radius: var(--radius-lg);
    padding: 20px;
  }

  .analysis-section h3 {
    display: flex;
    align-items: center;
    gap: 10px;
    font-size: 1rem;
    font-weight: 600;
    color: var(--text-primary);
    margin: 0 0 16px 0;
    padding-bottom: 12px;
    border-bottom: 1px solid rgba(255, 255, 255, 0.06);
  }

  .analysis-section h3 svg {
    stroke: var(--neon-cyan);
    flex-shrink: 0;
  }

  .analysis-section h4 {
    font-size: 0.85rem;
    font-weight: 600;
    color: var(--text-secondary);
    margin: 0 0 10px 0;
  }

  /* System Story */
  .system-story .story-content {
    display: flex;
    flex-direction: column;
    gap: 12px;
  }

  .story-narrative {
    color: var(--text-primary);
    line-height: 1.6;
    font-size: 0.95rem;
  }

  .story-observation {
    padding: 12px;
    background: rgba(0, 245, 255, 0.05);
    border-left: 3px solid var(--neon-cyan);
    border-radius: 0 var(--radius-sm) var(--radius-sm) 0;
    color: var(--text-secondary);
    font-size: 0.875rem;
  }

  .story-quality {
    display: flex;
    align-items: center;
    gap: 12px;
    padding-top: 8px;
    border-top: 1px solid rgba(255, 255, 255, 0.06);
  }

  .quality-badge {
    padding: 4px 10px;
    border-radius: var(--radius-sm);
    font-size: 0.75rem;
    font-weight: 600;
    text-transform: uppercase;
  }

  .quality-badge.confidence-high { background: rgba(0, 255, 136, 0.15); color: var(--status-success); }
  .quality-badge.confidence-moderate { background: rgba(255, 215, 0, 0.15); color: var(--status-warning); }
  .quality-badge.confidence-low { background: rgba(255, 107, 53, 0.15); color: #ff6b35; }

  .quality-note {
    color: var(--text-muted);
    font-size: 0.8rem;
  }

  /* TAC Escalation */
  .tac-escalation {
    border-color: rgba(255, 51, 102, 0.3);
    background: linear-gradient(135deg, rgba(255, 51, 102, 0.08), rgba(255, 107, 53, 0.05));
  }

  .tac-escalation h3 svg {
    stroke: var(--status-error);
  }

  .tac-urgency {
    margin-left: auto;
    padding: 4px 10px;
    border-radius: var(--radius-sm);
    font-size: 0.7rem;
    font-weight: 600;
    text-transform: uppercase;
  }

  .tac-urgency.urgency-critical { background: rgba(255, 51, 102, 0.2); color: var(--status-error); }
  .tac-urgency.urgency-high { background: rgba(255, 107, 53, 0.2); color: #ff6b35; }
  .tac-urgency.urgency-routine { background: rgba(255, 215, 0, 0.2); color: var(--status-warning); }

  .tac-details-grid {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(250px, 1fr));
    gap: 16px;
  }

  .tac-section h4 {
    font-size: 0.8rem;
    margin-bottom: 8px;
  }

  .tac-metrics {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
  }

  .tac-metric-tag {
    padding: 4px 8px;
    background: rgba(255, 51, 102, 0.1);
    border: 1px solid rgba(255, 51, 102, 0.2);
    border-radius: var(--radius-sm);
    font-size: 0.75rem;
    font-family: var(--font-mono);
    color: var(--status-error);
  }

  .tac-section ul {
    margin: 0;
    padding-left: 18px;
  }

  .tac-section li {
    font-size: 0.85rem;
    color: var(--text-secondary);
    margin-bottom: 4px;
  }

  .data-collection-list code {
    background: rgba(0, 0, 0, 0.3);
    padding: 2px 6px;
    border-radius: 3px;
    font-size: 0.8rem;
  }

  /* Summary Grid */
  .summary-grid {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(300px, 1fr));
    gap: 20px;
  }

  .summary-section.findings {
    border-left: 3px solid var(--neon-cyan);
    padding-left: 16px;
  }

  .summary-section.actions {
    border-left: 3px solid var(--neon-orange);
    padding-left: 16px;
  }

  .summary-list {
    list-style: none;
    padding: 0;
    margin: 0;
    display: flex;
    flex-direction: column;
    gap: 8px;
  }

  .summary-list li {
    padding: 8px 12px;
    background: rgba(0, 0, 0, 0.2);
    border-radius: var(--radius-sm);
    font-size: 0.875rem;
    color: var(--text-secondary);
  }

  .summary-list li.critical {
    border-left: 3px solid var(--status-error);
    background: rgba(255, 51, 102, 0.08);
  }

  .summary-list li.warning {
    border-left: 3px solid var(--status-warning);
    background: rgba(255, 215, 0, 0.08);
  }

  .actions-list {
    padding-left: 20px;
    margin: 0;
  }

  .actions-list li {
    font-size: 0.875rem;
    color: var(--text-secondary);
    margin-bottom: 8px;
  }

  .risk-assessment-bar {
    margin-top: 16px;
    padding: 12px 16px;
    background: rgba(255, 107, 53, 0.08);
    border: 1px solid rgba(255, 107, 53, 0.2);
    border-radius: var(--radius-md);
    display: flex;
    gap: 8px;
  }

  .risk-label {
    font-weight: 600;
    color: var(--neon-orange);
    font-size: 0.85rem;
  }

  .risk-text {
    color: var(--text-secondary);
    font-size: 0.85rem;
  }

  /* Health Stats Grid */
  .health-stats-grid {
    display: flex;
    gap: 16px;
    margin-bottom: 16px;
  }

  .health-stat {
    flex: 1;
    display: flex;
    flex-direction: column;
    align-items: center;
    padding: 16px;
    background: rgba(0, 0, 0, 0.2);
    border-radius: var(--radius-md);
  }

  .health-stat .stat-value {
    font-size: 2rem;
    font-weight: 700;
    line-height: 1;
  }

  .health-stat .stat-label {
    font-size: 0.75rem;
    color: var(--text-muted);
    text-transform: uppercase;
    margin-top: 4px;
  }

  .health-stat .stat-detail {
    font-size: 0.7rem;
    color: var(--text-muted);
    margin-top: 6px;
    line-height: 1.3;
    max-width: 100%;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .health-stat.critical .stat-value { color: var(--status-error); }
  .health-stat.warning .stat-value { color: var(--status-warning); }
  .health-stat.healthy .stat-value { color: var(--status-success); }

  .health-breakdown {
    margin-top: 20px;
    padding-top: 20px;
    border-top: 1px solid rgba(255, 255, 255, 0.06);
  }

  .health-breakdown h4 {
    font-size: 0.9rem;
    font-weight: 600;
    color: var(--text-primary);
    margin-bottom: 12px;
  }

  .health-score-bar {
    position: relative;
    width: 100%;
    height: 32px;
    background: rgba(0, 0, 0, 0.3);
    border-radius: var(--radius-md);
    overflow: hidden;
    margin-bottom: 16px;
  }

  .score-bar-fill {
    height: 100%;
    transition: width 0.5s ease;
    border-radius: var(--radius-md);
  }

  .score-bar-text {
    position: absolute;
    top: 50%;
    left: 50%;
    transform: translate(-50%, -50%);
    font-weight: 700;
    font-size: 0.9rem;
    color: var(--text-primary);
    text-shadow: 0 1px 2px rgba(0, 0, 0, 0.5);
  }

  .health-metrics-breakdown {
    display: flex;
    flex-direction: column;
    gap: 10px;
  }

  .breakdown-item {
    display: flex;
    flex-direction: column;
    gap: 4px;
  }

  .breakdown-label {
    font-size: 0.8rem;
    color: var(--text-secondary);
  }

  .breakdown-value {
    font-size: 0.85rem;
    font-weight: 600;
    color: var(--text-primary);
    font-family: var(--font-mono);
  }

  .breakdown-bar {
    width: 100%;
    height: 6px;
    background: rgba(0, 0, 0, 0.3);
    border-radius: 3px;
    overflow: hidden;
  }

  .breakdown-bar-fill {
    height: 100%;
    transition: width 0.5s ease;
  }

  .breakdown-bar-fill.critical {
    background: var(--status-error);
  }

  .breakdown-bar-fill.warning {
    background: var(--status-warning);
  }

  .breakdown-bar-fill.healthy {
    background: var(--status-success);
  }

  .concerns-grid {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(280px, 1fr));
    gap: 12px;
    margin-top: 12px;
  }

  .concern-card {
    padding: 12px;
    background: rgba(0, 0, 0, 0.2);
    border: 1px solid rgba(255, 255, 255, 0.06);
    border-radius: var(--radius-md);
    transition: all 0.2s ease;
  }

  .concern-card:hover {
    background: rgba(0, 0, 0, 0.3);
    border-color: rgba(255, 255, 255, 0.1);
  }

  .concern-card.critical {
    border-left: 3px solid var(--status-error);
    background: rgba(255, 51, 102, 0.08);
  }

  .concern-card.high {
    border-left: 3px solid var(--status-warning);
    background: rgba(255, 215, 0, 0.08);
  }

  .concern-header {
    display: flex;
    align-items: center;
    gap: 8px;
    margin-bottom: 8px;
  }

  .concern-indicator {
    font-size: 1rem;
  }

  .concern-severity {
    font-size: 0.7rem;
    font-weight: 700;
    text-transform: uppercase;
    padding: 2px 6px;
    border-radius: var(--radius-sm);
    background: rgba(255, 255, 255, 0.1);
  }

  .concern-title {
    font-size: 0.9rem;
    font-weight: 600;
    color: var(--text-primary);
    margin-bottom: 6px;
  }

  .concern-description {
    font-size: 0.8rem;
    color: var(--text-secondary);
    line-height: 1.4;
    margin-bottom: 8px;
  }

  .concern-metrics {
    display: flex;
    flex-wrap: wrap;
    gap: 4px;
    margin-top: 8px;
    padding-top: 8px;
    border-top: 1px solid rgba(255, 255, 255, 0.06);
  }

  .concern-metrics-label {
    font-size: 0.7rem;
    color: var(--text-muted);
    margin-right: 4px;
  }

  .concern-metric-tag {
    font-size: 0.65rem;
    padding: 2px 6px;
    background: rgba(0, 245, 255, 0.1);
    border: 1px solid rgba(0, 245, 255, 0.2);
    border-radius: var(--radius-sm);
    font-family: var(--font-mono);
    color: var(--neon-cyan);
  }

  .concern-action {
    font-size: 0.75rem;
    color: var(--text-secondary);
    margin-top: 8px;
    padding-top: 8px;
    border-top: 1px solid rgba(255, 255, 255, 0.06);
  }

  .concern-action strong {
    color: var(--text-primary);
  }

  .top-concerns-list h4 {
    margin-top: 12px;
  }

  .top-concerns-list ul {
    margin: 0;
    padding-left: 18px;
  }

  .top-concerns-list li {
    font-size: 0.85rem;
    color: var(--text-secondary);
    margin-bottom: 4px;
  }

  /* Correlations */
  .corr-count {
    margin-left: auto;
    padding: 2px 8px;
    background: rgba(0, 245, 255, 0.1);
    border-radius: var(--radius-sm);
    font-size: 0.7rem;
    color: var(--neon-cyan);
  }

  .correlations-grid {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(280px, 1fr));
    gap: 12px;
  }

  .correlation-item {
    padding: 12px;
    background: rgba(0, 0, 0, 0.2);
    border-radius: var(--radius-md);
    border: 1px solid rgba(255, 255, 255, 0.04);
  }

  .corr-metrics {
    display: flex;
    align-items: center;
    gap: 8px;
    margin-bottom: 8px;
  }

  .corr-metric {
    padding: 3px 8px;
    background: rgba(0, 245, 255, 0.1);
    border-radius: var(--radius-sm);
    font-size: 0.75rem;
    font-family: var(--font-mono);
    color: var(--neon-cyan);
  }

  .corr-arrow {
    color: var(--text-muted);
    font-size: 0.8rem;
  }

  .corr-strength {
    display: flex;
    align-items: center;
    gap: 8px;
    margin-bottom: 6px;
  }

  .strength-bar {
    flex: 1;
    height: 4px;
    background: rgba(255, 255, 255, 0.1);
    border-radius: 2px;
    position: relative;
  }

  .strength-bar::after {
    content: '';
    position: absolute;
    left: 0;
    top: 0;
    height: 100%;
    width: var(--strength);
    background: linear-gradient(90deg, var(--neon-cyan), var(--neon-magenta));
    border-radius: 2px;
  }

  .strength-value {
    font-size: 0.7rem;
    color: var(--text-muted);
    min-width: 35px;
  }

  .corr-desc {
    font-size: 0.8rem;
    color: var(--text-muted);
    margin: 0;
    line-height: 1.4;
  }

  /* Metrics Analysis Grid */
  .metric-count {
    margin-left: auto;
    padding: 2px 8px;
    background: rgba(255, 107, 53, 0.1);
    border-radius: var(--radius-sm);
    font-size: 0.7rem;
    color: var(--neon-orange);
  }

  .metrics-analysis-grid {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(280px, 1fr));
    gap: 12px;
  }

  .metric-analysis-card {
    padding: 14px;
    background: rgba(0, 0, 0, 0.25);
    border-radius: var(--radius-md);
    border: 1px solid rgba(255, 255, 255, 0.06);
    cursor: pointer;
    transition: all 0.2s ease;
    position: relative;
    overflow: hidden;
  }

  .metric-analysis-card:hover {
    background: rgba(0, 0, 0, 0.35);
    border-color: rgba(255, 255, 255, 0.1);
    transform: translateY(-2px);
  }

  .metric-analysis-card.selected {
    border-color: var(--neon-cyan);
    box-shadow: 0 0 20px rgba(0, 245, 255, 0.15);
  }

  .metric-analysis-card.critical {
    border-left: 3px solid var(--status-error);
  }

  .metric-analysis-card.warning {
    border-left: 3px solid var(--status-warning);
  }

  .metric-analysis-card.healthy {
    border-left: 3px solid var(--status-success);
  }

  .metric-card-header {
    display: flex;
    justify-content: space-between;
    align-items: flex-start;
    margin-bottom: 10px;
  }

  .metric-name-group {
    display: flex;
    flex-direction: column;
    gap: 2px;
  }

  .metric-friendly-name {
    font-size: 0.9rem;
    font-weight: 600;
    color: var(--text-primary);
  }

  .metric-technical-name {
    font-size: 0.7rem;
    color: var(--text-muted);
    font-family: var(--font-mono);
  }

  .metric-health-status {
    padding: 2px 8px;
    border-radius: var(--radius-sm);
    font-size: 0.65rem;
    font-weight: 600;
    text-transform: uppercase;
  }

  .metric-health-status.excellent,
  .metric-health-status.good {
    background: rgba(0, 255, 136, 0.15);
    color: var(--status-success);
  }

  .metric-health-status.fair {
    background: rgba(255, 215, 0, 0.15);
    color: var(--status-warning);
  }

  .metric-health-status.poor {
    background: rgba(255, 107, 53, 0.15);
    color: #ff6b35;
  }

  .metric-health-status.critical {
    background: rgba(255, 51, 102, 0.15);
    color: var(--status-error);
  }

  .metric-card-stats {
    display: flex;
    align-items: baseline;
    gap: 6px;
    margin-bottom: 8px;
  }

  .metric-card-stats .metric-value {
    font-size: 1.4rem;
    font-weight: 700;
    color: var(--text-primary);
  }

  .metric-card-stats .metric-unit {
    font-size: 0.75rem;
    color: var(--text-muted);
  }

  .metric-trend-indicator {
    margin-left: auto;
    font-size: 1rem;
  }

  .metric-insight {
    font-size: 0.8rem;
    color: var(--text-muted);
    line-height: 1.4;
    margin-bottom: 8px;
  }

  .metric-context-hint {
    font-size: 0.7rem;
    opacity: 0.6;
    cursor: help;
    margin-left: 4px;
  }

  .metric-mini-stats {
    display: grid;
    grid-template-columns: repeat(4, 1fr);
    gap: 6px;
    margin: 10px 0;
    padding: 8px;
    background: rgba(0, 0, 0, 0.2);
    border-radius: var(--radius-sm);
  }

  .mini-stat {
    display: flex;
    flex-direction: column;
    gap: 2px;
  }

  .mini-label {
    font-size: 0.65rem;
    color: var(--text-muted);
    text-transform: uppercase;
    letter-spacing: 0.5px;
  }

  .mini-value {
    font-size: 0.75rem;
    font-weight: 600;
    color: var(--text-primary);
    font-family: var(--font-mono);
  }

  /* Variance Section */
  .variance-section {
    overflow: visible;
    position: relative;
  }

  .variance-section h3 {
    display: flex;
    align-items: center;
    gap: 8px;
    margin-bottom: 20px;
  }

  .neon-text {
    background: linear-gradient(90deg, var(--neon-cyan), var(--neon-magenta));
    -webkit-background-clip: text;
    background-clip: text;
    -webkit-text-fill-color: transparent;
    text-shadow: 0 0 20px rgba(0, 245, 255, 0.3);
  }

  .section-subtitle {
    margin-left: auto;
    font-size: 0.75rem;
    color: var(--text-muted);
    font-weight: 400;
    font-style: italic;
  }

  /* Variance Summary Cards */
  .variance-summary-grid {
    display: grid;
    grid-template-columns: repeat(2, 1fr);
    gap: 16px;
    margin-bottom: 24px;
  }

  .variance-summary-card {
    background: linear-gradient(135deg, rgba(255, 255, 255, 0.1), rgba(255, 255, 255, 0.05));
    border: 1px solid rgba(255, 255, 255, 0.12);
    border-radius: 16px;
    padding: 16px;
    backdrop-filter: blur(16px);
    -webkit-backdrop-filter: blur(16px);
    box-shadow: 0 8px 32px rgba(0, 0, 0, 0.3);
    position: relative;
    overflow: hidden;
  }

  .variance-summary-card::before {
    content: '';
    position: absolute;
    inset: -2px;
    background: radial-gradient(400px 200px at 0% 0%, rgba(0, 245, 255, 0.15), transparent 60%),
                radial-gradient(400px 200px at 100% 100%, rgba(255, 0, 255, 0.12), transparent 60%);
    filter: blur(12px);
    opacity: 0.6;
    z-index: 0;
    border-radius: 16px;
  }

  .variance-summary-card > * {
    position: relative;
    z-index: 1;
  }

  .variance-card-header {
    display: flex;
    align-items: center;
    gap: 8px;
    margin-bottom: 12px;
    padding-bottom: 10px;
    border-bottom: 1px solid rgba(255, 255, 255, 0.08);
  }

  .variance-card-header svg {
    color: var(--neon-cyan);
    filter: drop-shadow(0 0 4px rgba(0, 245, 255, 0.5));
  }

  .variance-card-title {
    font-size: 0.85rem;
    font-weight: 700;
    color: var(--text-primary);
    letter-spacing: 0.3px;
  }

  .variance-card-content {
    display: flex;
    flex-direction: column;
    gap: 10px;
  }

  .variance-metric-item {
    padding: 10px;
    background: rgba(0, 0, 0, 0.2);
    border-radius: 10px;
    border: 1px solid rgba(255, 255, 255, 0.06);
    transition: all 0.2s ease;
  }

  .variance-metric-item:hover {
    background: rgba(0, 0, 0, 0.3);
    border-color: rgba(0, 245, 255, 0.2);
    transform: translateX(2px);
  }

  .variance-metric-name {
    font-size: 0.8rem;
    font-weight: 600;
    color: var(--text-primary);
    margin-bottom: 6px;
  }

  .variance-metric-stats {
    display: flex;
    gap: 12px;
  }

  .variance-stat {
    display: flex;
    gap: 4px;
    align-items: center;
  }

  .variance-stat-label {
    font-size: 0.7rem;
    color: var(--text-muted);
    font-family: var(--font-mono);
  }

  .variance-stat-value {
    font-size: 0.75rem;
    font-weight: 700;
    color: var(--neon-cyan);
    font-family: var(--font-mono);
  }

  .variance-stat-row {
    display: flex;
    justify-content: space-between;
    align-items: center;
    padding: 8px 0;
    border-bottom: 1px solid rgba(255, 255, 255, 0.05);
  }

  .variance-stat-row:last-child {
    border-bottom: none;
  }

  .variance-stat-value-large {
    font-size: 0.9rem;
    font-weight: 800;
    color: var(--neon-cyan);
    font-family: var(--font-mono);
  }

  .variance-stat-value-large.highlight {
    color: var(--neon-magenta);
    text-shadow: 0 0 8px rgba(255, 0, 255, 0.4);
  }

  /* Variance Table Container */
  .variance-table-container {
    margin-top: 20px;
    overflow: auto;
    max-height: 600px;
    border: 1px solid var(--border-medium);
    border-radius: 16px;
    background: linear-gradient(135deg, rgba(255, 255, 255, 0.08), rgba(255, 255, 255, 0.04));
    backdrop-filter: blur(16px);
    -webkit-backdrop-filter: blur(16px);
    box-shadow: 0 8px 32px rgba(0, 0, 0, 0.3);
    position: relative;
    scrollbar-width: thin;
    scrollbar-color: var(--neon-cyan) transparent;
  }

  .variance-table-container::-webkit-scrollbar {
    width: 8px;
    height: 8px;
  }

  .variance-table-container::-webkit-scrollbar-track {
    background: rgba(0, 0, 0, 0.2);
    border-radius: 4px;
  }

  .variance-table-container::-webkit-scrollbar-thumb {
    background: linear-gradient(180deg, var(--neon-cyan), var(--neon-magenta));
    border-radius: 4px;
  }

  .variance-table-container::-webkit-scrollbar-corner {
    background: transparent;
  }

  .variance-table-container::before {
    content: '';
    position: absolute;
    inset: -1px;
    background: radial-gradient(600px 300px at 0% 0%, rgba(0, 245, 255, 0.1), transparent 70%),
                radial-gradient(600px 300px at 100% 100%, rgba(255, 0, 255, 0.08), transparent 70%);
    filter: blur(10px);
    opacity: 0.5;
    z-index: 0;
    border-radius: 16px;
    pointer-events: none;
  }

  .variance-table-container > * {
    position: relative;
    z-index: 1;
  }

  .variance-table-header {
    display: grid;
    grid-template-columns: 2fr 1.5fr repeat(var(--iter-count, 5), minmax(60px, 0.8fr)) 1fr 1fr;
    gap: 8px;
    padding: 14px 12px;
    background: linear-gradient(135deg, rgba(0, 0, 0, 0.4), rgba(0, 0, 0, 0.3));
    border-bottom: 1px solid rgba(255, 255, 255, 0.12);
    font-weight: 800;
    font-size: 0.7rem;
    text-transform: uppercase;
    letter-spacing: 0.8px;
    color: var(--neon-cyan);
    position: sticky;
    top: 0;
    z-index: 10;
    backdrop-filter: blur(8px);
    -webkit-backdrop-filter: blur(8px);
    box-shadow: 0 2px 8px rgba(0, 0, 0, 0.2);
  }

  .variance-table-row {
    display: grid;
    grid-template-columns: 2fr 1.5fr repeat(var(--iter-count, 5), minmax(60px, 0.8fr)) 1fr 1fr;
    gap: 8px;
    padding: 12px;
    border-bottom: 1px solid rgba(255, 255, 255, 0.06);
    transition: all 0.2s ease;
    background: rgba(0, 0, 0, 0.1);
    position: relative;
  }

  .variance-table-row::before {
    content: '';
    position: absolute;
    left: 0;
    top: 0;
    bottom: 0;
    width: 0;
    background: linear-gradient(90deg, rgba(0, 245, 255, 0.1), transparent);
    transition: width 0.3s ease;
  }

  .variance-table-row:hover {
    background: rgba(255, 255, 255, 0.05);
    transform: translateX(2px);
  }

  .variance-table-row:hover::before {
    width: 3px;
  }

  .variance-table-row.critical {
    border-left: 3px solid var(--neon-red);
    background: linear-gradient(90deg, rgba(255, 51, 102, 0.15), rgba(255, 51, 102, 0.05));
    box-shadow: inset 0 0 20px rgba(255, 51, 102, 0.1);
  }

  .variance-table-row.critical::before {
    background: linear-gradient(90deg, rgba(255, 51, 102, 0.3), transparent);
    width: 3px;
  }

  .variance-table-row.warning {
    border-left: 3px solid var(--neon-orange);
    background: linear-gradient(90deg, rgba(255, 107, 53, 0.12), rgba(255, 107, 53, 0.04));
    box-shadow: inset 0 0 15px rgba(255, 107, 53, 0.08);
  }

  .variance-table-row.warning::before {
    background: linear-gradient(90deg, rgba(255, 107, 53, 0.25), transparent);
    width: 3px;
  }

  .vt-col-metric {
    display: flex;
    flex-direction: column;
    gap: 2px;
  }

  .vt-metric-name {
    font-size: 0.85rem;
    font-weight: 700;
    color: var(--text-primary);
    letter-spacing: 0.2px;
  }

  .vt-metric-unit {
    font-size: 0.7rem;
    color: var(--text-muted);
    font-family: var(--font-mono);
    margin-top: 2px;
    opacity: 0.8;
  }

  .vt-col-stats {
    display: flex;
    flex-direction: column;
    gap: 3px;
  }

  .vt-stat-item {
    display: flex;
    justify-content: space-between;
    gap: 8px;
    font-size: 0.7rem;
  }

  .vt-stat-label {
    color: var(--text-muted);
  }

  .vt-stat-value {
    color: var(--neon-cyan);
    font-family: var(--font-mono);
    font-weight: 700;
    text-shadow: 0 0 4px rgba(0, 245, 255, 0.3);
  }

  .vt-col-iter {
    display: flex;
    flex-direction: column;
    gap: 2px;
    align-items: center;
    padding: 4px;
  }

  .vt-value {
    font-size: 0.8rem;
    font-weight: 700;
    color: var(--text-primary);
    font-family: var(--font-mono);
    padding: 4px 6px;
    background: rgba(0, 0, 0, 0.2);
    border-radius: 6px;
    border: 1px solid rgba(255, 255, 255, 0.06);
    min-width: 50px;
    text-align: center;
  }

  .vt-value.empty {
    color: var(--text-muted);
    opacity: 0.4;
  }

  .vt-delta {
    font-size: 0.7rem;
    font-family: var(--font-mono);
    font-weight: 700;
    padding: 2px 4px;
    border-radius: 4px;
    margin-top: 2px;
  }

  .vt-delta.positive {
    color: var(--neon-green);
    background: rgba(0, 255, 136, 0.1);
    border: 1px solid rgba(0, 255, 136, 0.2);
    text-shadow: 0 0 4px rgba(0, 255, 136, 0.3);
  }

  .vt-delta.negative {
    color: var(--neon-red);
    background: rgba(255, 51, 102, 0.1);
    border: 1px solid rgba(255, 51, 102, 0.2);
    text-shadow: 0 0 4px rgba(255, 51, 102, 0.3);
  }

  .vt-delta.empty {
    opacity: 0;
  }

  .vt-col-change {
    display: flex;
    flex-direction: column;
    gap: 2px;
    align-items: center;
  }

  .vt-total-delta {
    font-size: 0.9rem;
    font-weight: 800;
    font-family: var(--font-mono);
    padding: 6px 10px;
    border-radius: 8px;
    background: rgba(0, 0, 0, 0.3);
    border: 1px solid rgba(255, 255, 255, 0.1);
    text-align: center;
  }

  .vt-total-delta.positive {
    color: var(--neon-green);
    border-color: rgba(0, 255, 136, 0.3);
    background: linear-gradient(135deg, rgba(0, 255, 136, 0.15), rgba(0, 255, 136, 0.05));
    text-shadow: 0 0 6px rgba(0, 255, 136, 0.4);
    box-shadow: 0 0 8px rgba(0, 255, 136, 0.2);
  }

  .vt-total-delta.negative {
    color: var(--neon-red);
    border-color: rgba(255, 51, 102, 0.3);
    background: linear-gradient(135deg, rgba(255, 51, 102, 0.15), rgba(255, 51, 102, 0.05));
    text-shadow: 0 0 6px rgba(255, 51, 102, 0.4);
    box-shadow: 0 0 8px rgba(255, 51, 102, 0.2);
  }

  .vt-avg-delta {
    font-size: 0.65rem;
    color: var(--text-muted);
    font-family: var(--font-mono);
  }

  .vt-col-trend {
    display: flex;
    flex-direction: column;
    gap: 4px;
    align-items: center;
    padding: 6px;
    background: rgba(0, 0, 0, 0.2);
    border-radius: 8px;
    border: 1px solid rgba(255, 255, 255, 0.08);
  }

  .vt-trend-indicator {
    font-size: 1.2rem;
    filter: drop-shadow(0 0 4px rgba(0, 245, 255, 0.5));
  }

  .vt-trend-strength {
    font-size: 0.65rem;
    color: var(--text-muted);
    font-weight: 600;
    text-transform: uppercase;
    letter-spacing: 0.5px;
  }

  .vt-r-squared {
    font-size: 0.7rem;
    color: var(--neon-cyan);
    font-family: var(--font-mono);
    font-weight: 700;
    padding: 2px 6px;
    background: rgba(0, 245, 255, 0.1);
    border-radius: 4px;
    border: 1px solid rgba(0, 245, 255, 0.2);
  }

  /* Responsive Variance Section */
  @media (max-width: 980px) {
    .variance-summary-grid {
      grid-template-columns: 1fr;
    }

    .variance-metric-stats {
      flex-direction: column;
      gap: 6px;
    }

    .variance-table-container {
      overflow-x: scroll;
    }

    .variance-table-header,
    .variance-table-row {
      min-width: 800px;
    }
  }

  /* Iterations Table */
  .detail-iterations {
    margin-top: 20px;
  }

  .iterations-table {
    border: 1px solid rgba(255, 255, 255, 0.06);
    border-radius: var(--radius-md);
    background: rgba(0, 0, 0, 0.2);
    overflow-x: auto;
  }

  .iter-table-header {
    display: grid;
    grid-template-columns: 0.5fr 1fr 1fr 1fr 2fr 1fr;
    gap: 12px;
    padding: 12px;
    background: rgba(0, 0, 0, 0.3);
    border-bottom: 1px solid rgba(255, 255, 255, 0.06);
    font-weight: 700;
    font-size: 0.75rem;
    text-transform: uppercase;
    letter-spacing: 0.5px;
    color: var(--text-secondary);
  }

  .iter-table-row {
    display: grid;
    grid-template-columns: 0.5fr 1fr 1fr 1fr 2fr 1fr;
    gap: 12px;
    padding: 10px 12px;
    border-bottom: 1px solid rgba(255, 255, 255, 0.04);
    transition: background 0.2s ease;
  }

  .iter-table-row:hover {
    background: rgba(255, 255, 255, 0.03);
  }

  .iter-table-row.anomaly {
    background: rgba(255, 51, 102, 0.08);
    border-left: 3px solid var(--status-error);
  }

  .iter-col {
    display: flex;
    align-items: center;
    font-size: 0.8rem;
  }

  .iter-value {
    font-weight: 600;
    color: var(--text-primary);
    font-family: var(--font-mono);
    margin-right: 4px;
  }

  .iter-unit {
    font-size: 0.7rem;
    color: var(--text-muted);
  }

  .iter-delta {
    font-family: var(--font-mono);
    font-weight: 600;
  }

  .iter-delta.positive {
    color: var(--status-success);
  }

  .iter-delta.negative {
    color: var(--status-error);
  }

  .iter-delta.empty {
    color: var(--text-muted);
    opacity: 0.4;
  }

  .iter-pct {
    font-family: var(--font-mono);
    font-weight: 600;
  }

  .iter-pct.positive {
    color: var(--status-success);
  }

  .iter-pct.negative {
    color: var(--status-error);
  }

  .iter-pct.empty {
    color: var(--text-muted);
    opacity: 0.4;
  }

  .iter-timestamp {
    font-size: 0.75rem;
    color: var(--text-muted);
    font-family: var(--font-mono);
  }

  .iter-mini-chart {
    width: 100%;
    height: 20px;
  }

  /* Rich Stats Grid */
  .detail-stats-rich {
    margin-top: 20px;
  }

  .stats-rich-grid {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(300px, 1fr));
    gap: 16px;
    margin-top: 12px;
  }

  .stats-rich-section {
    background: rgba(0, 0, 0, 0.2);
    border: 1px solid rgba(255, 255, 255, 0.06);
    border-radius: var(--radius-md);
    padding: 14px;
  }

  .stats-rich-section h5 {
    font-size: 0.85rem;
    font-weight: 700;
    color: var(--neon-cyan);
    margin: 0 0 12px 0;
    padding-bottom: 8px;
    border-bottom: 1px solid rgba(255, 255, 255, 0.06);
  }

  .stats-rich-table {
    display: flex;
    flex-direction: column;
    gap: 8px;
  }

  .stat-rich-row {
    display: grid;
    grid-template-columns: 1fr 1fr 2fr;
    gap: 12px;
    padding: 8px;
    background: rgba(0, 0, 0, 0.2);
    border-radius: var(--radius-sm);
    transition: background 0.2s ease;
  }

  .stat-rich-row:hover {
    background: rgba(0, 0, 0, 0.3);
  }

  .stat-rich-label {
    font-size: 0.8rem;
    color: var(--text-secondary);
    font-weight: 500;
  }

  .stat-rich-value {
    font-size: 0.85rem;
    font-weight: 700;
    color: var(--text-primary);
    font-family: var(--font-mono);
    text-align: right;
  }

  .stat-rich-context {
    font-size: 0.7rem;
    color: var(--text-muted);
    font-style: italic;
    line-height: 1.3;
  }

  /* Trend Chart */
  .detail-trend-chart {
    margin-top: 20px;
  }

  .trend-chart-container {
    background: rgba(0, 0, 0, 0.3);
    border: 1px solid rgba(255, 255, 255, 0.06);
    border-radius: var(--radius-md);
    padding: 16px;
    margin-top: 12px;
  }

  .trend-chart {
    width: 100%;
    height: 200px;
    display: block;
  }

  .chart-legend {
    display: flex;
    gap: 16px;
    margin-top: 12px;
    flex-wrap: wrap;
  }

  .legend-item {
    display: flex;
    align-items: center;
    gap: 6px;
    font-size: 0.75rem;
    color: var(--text-secondary);
  }

  .legend-color {
    width: 12px;
    height: 12px;
    border-radius: 2px;
    display: inline-block;
  }

  .chart-axis-labels {
    display: flex;
    flex-direction: column;
    gap: 4px;
    margin-top: 8px;
    font-size: 0.7rem;
    color: var(--text-muted);
    font-family: var(--font-mono);
  }

  .axis-label-left {
    text-align: left;
  }

  .anomaly-badge {
    display: inline-block;
    padding: 3px 8px;
    background: rgba(255, 215, 0, 0.15);
    border-radius: var(--radius-sm);
    font-size: 0.7rem;
    color: var(--status-warning);
    margin-bottom: 8px;
  }

  .anomaly-badge.critical-anomaly {
    background: rgba(255, 51, 102, 0.15);
    color: var(--status-error);
  }

  .metric-analysis-card .sparkline {
    height: 30px;
    margin-top: 8px;
  }

  .metric-analysis-card .sparkline svg {
    width: 100%;
    height: 100%;
  }

  /* Metric Detail Section */
  .metric-detail-section {
    border-color: rgba(0, 245, 255, 0.2);
    background: linear-gradient(135deg, rgba(0, 245, 255, 0.03), transparent);
  }

  .metric-detail-header {
    display: flex;
    justify-content: space-between;
    align-items: center;
    margin-bottom: 16px;
  }

  .metric-detail-header h3 {
    display: flex;
    align-items: center;
    gap: 10px;
    margin: 0;
    padding-bottom: 0;
    border-bottom: none;
  }

  .detail-title-group {
    display: flex;
    flex-direction: column;
    gap: 2px;
  }

  .detail-friendly-name {
    font-size: 1rem;
    font-weight: 600;
    color: var(--text-primary);
  }

  .detail-technical-name {
    font-size: 0.75rem;
    color: var(--text-muted);
    font-family: var(--font-mono);
  }

  .close-detail-btn {
    background: rgba(255, 255, 255, 0.05);
    border: 1px solid rgba(255, 255, 255, 0.1);
    border-radius: var(--radius-sm);
    padding: 6px;
    cursor: pointer;
    color: var(--text-muted);
    transition: all 0.2s ease;
  }

  .close-detail-btn:hover {
    background: rgba(255, 255, 255, 0.1);
    color: var(--text-primary);
  }

  .detail-context-grid {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(250px, 1fr));
    gap: 16px;
    margin-bottom: 20px;
  }

  .context-box {
    padding: 14px;
    background: rgba(0, 0, 0, 0.2);
    border-radius: var(--radius-md);
  }

  .context-box h4 {
    margin: 0 0 8px 0;
  }

  .context-box p {
    margin: 0;
    font-size: 0.85rem;
    color: var(--text-secondary);
    line-height: 1.5;
  }

  .context-box.what-this-means {
    border-left: 3px solid var(--neon-cyan);
  }

  .context-box.why-it-matters {
    border-left: 3px solid var(--neon-orange);
  }

  .context-box.what-to-watch {
    border-left: 3px solid var(--neon-magenta);
  }

  .detail-assessment {
    margin-bottom: 20px;
  }

  .detail-assessment .assessment-grid {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(150px, 1fr));
    gap: 12px;
  }

  .detail-assessment .assessment-item {
    padding: 12px;
    background: rgba(0, 0, 0, 0.2);
    border-radius: var(--radius-md);
    display: flex;
    flex-direction: column;
    gap: 4px;
  }

  .detail-assessment .assessment-label {
    font-size: 0.75rem;
    color: var(--text-muted);
    text-transform: uppercase;
  }

  .detail-assessment .assessment-value {
    font-size: 1.1rem;
    font-weight: 600;
    color: var(--text-primary);
  }

  .detail-assessment .assessment-badge {
    padding: 4px 10px;
    border-radius: var(--radius-sm);
    font-size: 0.8rem;
    font-weight: 600;
    display: inline-block;
    width: fit-content;
  }

  .detail-assessment .assessment-badge.healthy {
    background: rgba(0, 255, 136, 0.15);
    color: var(--status-success);
  }

  .detail-assessment .assessment-badge.warning {
    background: rgba(255, 215, 0, 0.15);
    color: var(--status-warning);
  }

  .detail-assessment .assessment-badge.critical {
    background: rgba(255, 51, 102, 0.15);
    color: var(--status-error);
  }

  .detail-related {
    margin-bottom: 20px;
  }

  .related-metrics-list {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(250px, 1fr));
    gap: 12px;
  }

  .related-metric-item {
    padding: 12px;
    background: rgba(0, 0, 0, 0.2);
    border-radius: var(--radius-md);
    border: 1px solid rgba(0, 245, 255, 0.1);
  }

  .related-metric-name {
    font-family: var(--font-mono);
    font-size: 0.85rem;
    color: var(--neon-cyan);
  }

  .related-metric-strength {
    font-size: 0.75rem;
    color: var(--text-muted);
    margin-left: 8px;
  }

  .related-metric-desc {
    margin: 6px 0 0 0;
    font-size: 0.8rem;
    color: var(--text-secondary);
    line-height: 1.4;
  }

  .detail-risks {
    margin-bottom: 20px;
  }

  .detail-risks .risk-factors-list {
    display: flex;
    flex-direction: column;
    gap: 10px;
  }

  .detail-risks .risk-factor-item {
    padding: 12px;
    background: rgba(0, 0, 0, 0.2);
    border-radius: var(--radius-md);
    border-left: 3px solid;
  }

  .detail-risks .rf-severity {
    font-size: 0.7rem;
    font-weight: 700;
    text-transform: uppercase;
    margin-right: 8px;
  }

  .detail-risks .rf-factor {
    font-weight: 600;
    color: var(--text-primary);
  }

  .detail-risks .rf-desc {
    margin: 6px 0;
    font-size: 0.85rem;
    color: var(--text-secondary);
  }

  .detail-risks .rf-mitigation {
    margin: 0;
    font-size: 0.85rem;
    color: var(--status-success);
    padding-top: 6px;
    border-top: 1px solid rgba(255, 255, 255, 0.05);
  }

  .detail-technical {
    margin-bottom: 20px;
  }

  .detail-technical summary {
    cursor: pointer;
    padding: 10px;
    background: rgba(0, 0, 0, 0.2);
    border-radius: var(--radius-md);
    list-style: none;
  }

  .detail-technical summary::-webkit-details-marker {
    display: none;
  }

  .detail-technical summary h4 {
    margin: 0;
    display: inline;
  }

  .detail-technical[open] summary {
    margin-bottom: 12px;
  }

  .technical-grid {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(200px, 1fr));
    gap: 16px;
  }

  .tech-section {
    padding: 12px;
    background: rgba(0, 0, 0, 0.15);
    border-radius: var(--radius-md);
  }

  .tech-section h5 {
    margin: 0 0 10px 0;
    font-size: 0.8rem;
    color: var(--text-secondary);
    text-transform: uppercase;
  }

  .tech-section .stats-table {
    display: flex;
    flex-direction: column;
    gap: 6px;
  }

  .tech-section .stat-row {
    display: flex;
    justify-content: space-between;
    font-size: 0.8rem;
  }

  .tech-section .stat-row span:first-child {
    color: var(--text-muted);
  }

  .tech-section .stat-row span:last-child {
    color: var(--text-primary);
    font-family: var(--font-mono);
  }

  .detail-anomalies h4 {
    margin-bottom: 12px;
  }

  .detail-anomalies .anomalies-list {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
  }

  .detail-anomalies .anomaly-item {
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 6px 10px;
    background: rgba(0, 0, 0, 0.2);
    border-radius: var(--radius-sm);
    font-size: 0.75rem;
  }

  .detail-anomalies .anom-iter {
    color: var(--text-muted);
  }

  .detail-anomalies .anom-value {
    font-family: var(--font-mono);
    color: var(--text-primary);
  }

  .detail-anomalies .anom-type {
    color: var(--text-secondary);
  }

  .detail-anomalies .anom-severity {
    font-weight: 600;
    text-transform: uppercase;
    font-size: 0.65rem;
  }

  .detail-anomalies .anomaly-item.severity-critical .anom-severity { color: var(--status-error); }
  .detail-anomalies .anomaly-item.severity-high .anom-severity { color: #ff6b35; }
  .detail-anomalies .anomaly-item.severity-medium .anom-severity { color: var(--status-warning); }
  .detail-anomalies .anomaly-item.severity-low .anom-severity { color: var(--status-success); }

  /* Monitoring Recommendations */
  .monitoring-section .recommendations-list {
    padding-left: 20px;
    margin: 0;
    display: flex;
    flex-direction: column;
    gap: 8px;
  }

  .monitoring-section .recommendations-list li {
    font-size: 0.9rem;
    color: var(--text-secondary);
    line-height: 1.5;
  }
</style>
