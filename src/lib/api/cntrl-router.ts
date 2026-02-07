/**
 * =============================================================================
 * CNTRL Routing Adapter
 * =============================================================================
 *
 * The CNTRL platform frontends (`src/routes/cntrl/**`) were authored against a
 * web-server REST API (`/api/pa/...`, `/api/policy/...`, ...). VERTEX is a
 * Tauri-only desktop app with no HTTP server, and `apiClient.get(path)` forwards
 * `path` verbatim to Tauri `invoke(path)`. The result was that every `/api/...`
 * call threw `command /api/... not found` at runtime.
 *
 * This adapter intercepts those REST-style paths and resolves them to the real
 * `cntrl_*` / `forge_*` / `phantom_*` / `specter_*` / `request_engine_*` /
 * `pagen_*` Tauri commands registered in `src-tauri/src/lib.rs`.
 *
 * IMPORTANT: Tauri 2 defaults to `rename_all = "camelCase"` for command
 * parameter names on the IPC wire. Every outgoing arg key produced by this
 * module MUST use `camelCase` to match Rust command signatures.
 * =============================================================================
 */

import { invoke } from '@tauri-apps/api/core';

// =============================================================================
// Types
// =============================================================================

/** Result of resolving a REST-style path to a Tauri command call. */
interface ResolvedCall {
  /** The registered Tauri command name to invoke. */
  command: string;
  /** Args to pass to the command (camelCase keys for Tauri 2). */
  args: Record<string, unknown>;
  /** Optional response normalizer (works for both EXACT_ROUTES and ID_ROUTES). */
  normalizer?: Normalizer;
}

/**
 * Sentinel returned for paths that have no backing command or are derived
 * defaults. Returning a benign default lets pages render without throwing.
 */
interface UnavailableDefault {
  __unavailable: true;
  path: string;
  reason: string;
  default: unknown;
}

/** A normalizer transforms a command's raw response into the page-expected shape. */
type Normalizer = (raw: unknown, ctx: RouteContext) => unknown;

/** Context captured while parsing the caller's request. */
interface RouteContext {
  /** The connectionId the caller supplied (query / body / arg bag), if any. */
  connectionId?: string;
  /** The full original path (with query stripped). */
  path: string;
  /** Raw query params parsed from the path string. */
  query: Record<string, string>;
  /** The HTTP verb the caller used (get/post/put/delete). */
  verb: 'get' | 'post' | 'put' | 'delete';
}

// =============================================================================
// Path parsing & fetch-style arg unwrapping
// =============================================================================

/** Parse `/api/pa/foo?connectionId=abc&deviceGroup=shared` into path + query map. */
function parsePath(rawPath: string): { path: string; query: Record<string, string> } {
  const qIdx = rawPath.indexOf('?');
  const pathOnly = qIdx >= 0 ? rawPath.slice(0, qIdx) : rawPath;
  const qs = qIdx >= 0 ? rawPath.slice(qIdx + 1) : '';
  const query: Record<string, string> = {};
  if (qs) {
    for (const pair of qs.split('&')) {
      const eqIdx = pair.indexOf('=');
      const k = decodeURIComponent(eqIdx >= 0 ? pair.slice(0, eqIdx) : pair);
      const v = eqIdx >= 0 ? decodeURIComponent(pair.slice(eqIdx + 1)) : '';
      if (k) query[k] = v;
    }
  }
  return { path: pathOnly, query };
}

/**
 * Unwrap `fetch`-style option bags that legacy pages pass to `apiCall` /
 * `apiClient.post`, e.g.:
 *   `{ method: 'PUT', body: JSON.stringify({ locked: true }), headers: {...} }`
 */
function unwrapCallerArgs(
  defaultVerb: RouteContext['verb'],
  rawArgs?: Record<string, unknown>
): { verb: RouteContext['verb']; callerArgs?: Record<string, unknown> } {
  if (!rawArgs) return { verb: defaultVerb, callerArgs: undefined };

  let effectiveVerb = defaultVerb;
  if (typeof rawArgs['method'] === 'string' && defaultVerb === 'get') {
    const m = rawArgs['method'].toLowerCase();
    if (m === 'get' || m === 'post' || m === 'put' || m === 'delete') {
      effectiveVerb = m;
    }
  }

  const looksLikeFetchOpts =
    'headers' in rawArgs ||
    'responseType' in rawArgs ||
    typeof rawArgs['method'] === 'string' ||
    typeof rawArgs['body'] === 'string';

  if (!looksLikeFetchOpts) {
    return { verb: effectiveVerb, callerArgs: rawArgs };
  }

  let bodyObj: Record<string, unknown> = {};
  const body = rawArgs['body'];
  if (typeof body === 'string') {
    try {
      const parsed = JSON.parse(body);
      if (parsed && typeof parsed === 'object' && !Array.isArray(parsed)) {
        bodyObj = parsed as Record<string, unknown>;
      }
    } catch {
      bodyObj = { rawBody: body };
    }
  } else if (body && typeof body === 'object' && !Array.isArray(body)) {
    bodyObj = body as Record<string, unknown>;
  }

  // Keep any non-fetch top-level keys as fallbacks.
  const extras: Record<string, unknown> = {};
  for (const [k, v] of Object.entries(rawArgs)) {
    if (k !== 'method' && k !== 'body' && k !== 'headers' && k !== 'responseType') {
      extras[k] = v;
    }
  }

  return { verb: effectiveVerb, callerArgs: { ...extras, ...bodyObj } };
}

/** Extract a connection id from any of the places the pages put one. */
function extractConnectionId(
  query: Record<string, string>,
  args?: Record<string, unknown>
): string | undefined {
  if (query['connectionId']) return query['connectionId'];
  if (query['connection_id']) return query['connection_id'];
  if (args) {
    if (typeof args['connectionId'] === 'string') return args['connectionId'];
    if (typeof args['connection_id'] === 'string') return args['connection_id'];
    if (typeof args['id'] === 'string' && args['id'].length > 10) return args['id'];
  }
  return undefined;
}

/** Helper to read a string/unknown field under either camelCase or snake_case. */
function pick(obj: Record<string, unknown> | undefined, ...keys: string[]): unknown {
  if (!obj) return undefined;
  for (const k of keys) {
    if (obj[k] !== undefined && obj[k] !== null) return obj[k];
  }
  return undefined;
}

// =============================================================================
// Route table
// =============================================================================

interface RouteEntry {
  command: string;
  commandResolver?: (ctx: RouteContext, callerArgs?: Record<string, unknown>) => string;
  normalizer?: Normalizer;
  /** carry the :id segment into the args under this camelCase key */
  passIdAs?: string;
  /** Pull captured segments out of the path match into camelCase args. */
  argsFromMatch?: (match: RegExpMatchArray) => Record<string, unknown>;
  /** if true, ignore the route verb */
  anyVerb?: boolean;
  /** Map base args + caller body into the final camelCase command args. */
  argMapper?: (
    baseArgs: Record<string, unknown>,
    ctx: RouteContext,
    callerArgs?: Record<string, unknown>
  ) => Record<string, unknown>;
}

const identity: Normalizer = (raw) => raw;

const asArray: Normalizer = (raw) => {
  if (Array.isArray(raw)) return raw;
  if (raw && typeof raw === 'object') {
    const r = raw as Record<string, unknown>;
    if (Array.isArray(r['rules'])) return r['rules'];
    if (Array.isArray(r['objects'])) return r['objects'];
    if (Array.isArray(r['entries'])) return r['entries'];
    if (Array.isArray(r['firewalls'])) return r['firewalls'];
    if (Array.isArray(r['managed'])) return r['managed'];
  }
  return raw;
};

const toLogArray: Normalizer = (raw) => {
  if (Array.isArray(raw)) return raw;
  if (raw && typeof raw === 'object') {
    const r = raw as Record<string, unknown>;
    if (Array.isArray(r['logs'])) return r['logs'];
  }
  return [];
};

const wrapKey =
  (key: string): Normalizer =>
  (raw) => {
    if (raw && typeof raw === 'object' && !Array.isArray(raw)) {
      const r = raw as Record<string, unknown>;
      return key in r ? r : { [key]: raw, ...r };
    }
    return { [key]: raw };
  };

const toExportBlob: Normalizer = (raw) => {
  let content: string;
  if (raw && typeof raw === 'object' && 'content' in (raw as Record<string, unknown>)) {
    const c = (raw as Record<string, unknown>)['content'];
    content = typeof c === 'string' ? c : JSON.stringify(c, null, 2);
  } else if (typeof raw === 'string') {
    content = raw;
  } else {
    content = JSON.stringify(raw ?? {}, null, 2);
  }
  if (typeof Blob !== 'undefined') {
    return new Blob([content], { type: 'application/json' });
  }
  return content;
};

/** Arg mapper shared by the four HA lifecycle routes. */
const haArgs = (
  base: Record<string, unknown>,
  _ctx: RouteContext,
  callerArgs?: Record<string, unknown>
): Record<string, unknown> => ({
  connectionId:
    (pick(callerArgs, 'panoramaConnectionId', 'panorama_connection_id', 'connectionId', 'connection_id') as
      | string
      | undefined) ?? base['connectionId'],
  deviceSerial: pick(callerArgs, 'deviceSerial', 'device_serial', 'serial'),
});

/** Ensure `deviceGroup` defaults to `'shared'` when callers omit it. */
const withDeviceGroup = (
  base: Record<string, unknown>,
  _ctx: RouteContext,
  callerArgs?: Record<string, unknown>
): Record<string, unknown> => ({
  ...base,
  deviceGroup:
    (pick(callerArgs, 'deviceGroup', 'device_group') as string | undefined) ??
    (base['deviceGroup'] as string | undefined) ??
    'shared',
});

/** Log type (as the Syslog page names it) → the command that serves it. */
const LOG_TYPE_COMMANDS: Record<string, string> = {
  traffic: 'cntrl_search_traffic_logs',
  threat: 'cntrl_search_threat_logs',
  system: 'cntrl_search_system_logs',
};

// Exact-match routes.
const EXACT_ROUTES: Record<string, RouteEntry> = {
  // ── Panorama dashboard / inventory / health ────────────────────────────────
  '/api/pa/system-info': { command: 'cntrl_get_panorama_info' },
  '/api/pa/resources': { command: 'cntrl_get_device_health' },
  '/api/pa/devices': { command: 'cntrl_get_managed_firewalls', normalizer: asArray },
  '/api/pa/managed-devices': { command: 'cntrl_get_managed_firewalls', normalizer: asArray },
  '/api/pa/device-groups': { command: 'cntrl_get_device_groups', normalizer: asArray },
  '/api/pa/templates': { command: 'cntrl_get_templates', normalizer: asArray },
  '/api/pa/firewall-health': { command: 'cntrl_get_device_health' },
  '/api/pa/health/overview': { command: 'cntrl_get_org_health' },
  '/api/pa/dominion': { command: 'cntrl_analyze_dominion' },

  // ── Hitmap 360 ─────────────────────────────────────────────────────────────
  '/api/pa/hitmap-360': { command: 'cntrl_get_hitmap_analysis', argMapper: withDeviceGroup },
  '/api/policy/rule-hit-counts': { command: 'cntrl_get_hitmap_analysis', argMapper: withDeviceGroup },

  // ── Policy / rules ─────────────────────────────────────────────────────────
  '/api/pa/nat-rules': { command: 'cntrl_get_nat_rules', argMapper: withDeviceGroup, normalizer: asArray },
  '/api/pa/policies/security': { command: 'cntrl_get_security_rules', argMapper: withDeviceGroup, normalizer: asArray },
  '/api/pa/policies/security/hit-counts': { command: 'cntrl_get_hitmap_analysis', argMapper: withDeviceGroup },
  '/api/policy/rules-with-groups': { command: 'cntrl_get_security_rules', argMapper: withDeviceGroup, normalizer: asArray },
  '/api/policy/density': { command: 'cntrl_get_policy_density', argMapper: withDeviceGroup },

  // ── Policy objects ─────────────────────────────────────────────────────────
  '/api/pa/addresses': { command: 'cntrl_get_address_objects', argMapper: withDeviceGroup, normalizer: asArray },
  '/api/pa/address-groups': { command: 'cntrl_get_address_groups', argMapper: withDeviceGroup, normalizer: asArray },
  '/api/pa/services': { command: 'cntrl_get_service_objects', argMapper: withDeviceGroup, normalizer: asArray },
  '/api/pa/service-groups': { command: 'cntrl_get_service_groups', argMapper: withDeviceGroup, normalizer: asArray },
  '/api/pa/zones': { command: 'cntrl_get_zones', argMapper: withDeviceGroup, normalizer: asArray },
  '/api/pa/zones-from-rules': { command: 'cntrl_get_zones', argMapper: withDeviceGroup, normalizer: asArray },
  '/api/pa/applications': { command: 'cntrl_get_applications', normalizer: asArray },
  '/api/pa/application-groups': { command: 'cntrl_get_application_groups', argMapper: withDeviceGroup, normalizer: asArray },
  '/api/pa/url-categories': { command: 'cntrl_get_url_filtering_profiles', argMapper: withDeviceGroup, normalizer: asArray },
  '/api/pa/custom-url-categories': { command: 'cntrl_get_url_filtering_profiles', argMapper: withDeviceGroup, normalizer: asArray },

  // ── Routing (real RouteSentryAnalyzer engine) ──────────────────────────────
  '/api/pa/route-sentry/analysis': {
    command: 'cntrl_route_sentry_analysis',
    argMapper: (base, _ctx, callerArgs) => ({
      ...base,
      deviceSerials: pick(callerArgs, 'deviceSerials', 'device_serials'),
    }),
  },

  // ── Sessions ───────────────────────────────────────────────────────────────
  '/api/pa/session-oracle/search': {
    command: 'cntrl_search_sessions',
    anyVerb: true,
    argMapper: (base, _ctx, callerArgs) => ({
      ...base,
      deviceSerial: pick(callerArgs, 'deviceSerial', 'device_serial', 'serial'),
      query: callerArgs ?? {},
    }),
  },
  '/api/pa/session-oracle/filters': {
    command: 'cntrl_get_session_filters',
    anyVerb: true,
    commandResolver: (ctx) =>
      ctx.verb === 'get' ? 'cntrl_get_session_filters' : 'cntrl_save_session_filter',
    argMapper: (_base, ctx, callerArgs) =>
      ctx.verb === 'get' ? {} : { filter: callerArgs ?? {} },
  },

  // ── Timewarp (config snapshots) ────────────────────────────────────────────
  '/api/pa/timewarp/snapshots': { command: 'cntrl_get_config_snapshots' },
  '/api/pa/timewarp/snapshots/create': {
    command: 'cntrl_create_config_snapshot',
    anyVerb: true,
    argMapper: (base, _ctx, callerArgs) => ({
      ...base,
      name: (pick(callerArgs, 'name', 'type') as string | undefined) ?? 'manual',
      description: (pick(callerArgs, 'description') as string | undefined) ?? null,
    }),
  },
  '/api/pa/timewarp/health-trend': { command: 'cntrl_get_health_metrics' },
  '/api/pa/timewarp/schedules': { command: 'cntrl_get_config_snapshots' },
  '/api/pa/timewarp/replay': {
    command: 'cntrl_replay_config_snapshot',
    anyVerb: true,
    argMapper: (base, _ctx, callerArgs) => ({
      ...base,
      timestamp: (pick(callerArgs, 'timestamp') as string | undefined) ?? '',
    }),
  },

  // ── Policy Forge transformation sets ───────────────────────────────────────
  '/api/pa/policy-forge/transformation-sets': {
    command: 'forge_list_transformation_sets',
    anyVerb: true,
    commandResolver: (ctx) =>
      ctx.verb === 'get' ? 'forge_list_transformation_sets' : 'forge_create_transformation_set',
    argMapper: (_base, ctx, callerArgs) =>
      ctx.verb === 'get'
        ? { deviceGroup: ctx.query['deviceGroup'], status: ctx.query['status'] }
        : {
            name: callerArgs?.['name'],
            deviceGroup: pick(callerArgs, 'deviceGroup', 'device_group') ?? 'shared',
            description: callerArgs?.['description'],
            location: callerArgs?.['location'],
            requiresApproval: pick(callerArgs, 'requiresApproval', 'requires_approval') ?? false,
          },
  },
  '/api/pa/policy-forge/transformation-sets/import': {
    command: 'forge_import_transformation_set',
    anyVerb: true,
    argMapper: (_base, _ctx, callerArgs) => ({
      data:
        typeof callerArgs?.['data'] === 'string'
          ? callerArgs['data']
          : JSON.stringify(callerArgs?.['set'] ?? callerArgs ?? {}),
    }),
  },

  // ── User-ID ────────────────────────────────────────────────────────────────
  '/api/pa/users': {
    command: 'cntrl_userid_directory',
    normalizer: (raw) => {
      const r = raw as Record<string, unknown> | null;
      return Array.isArray(r?.['entries']) ? r['entries'] : [];
    },
  },
  '/api/pa/user-id/entries': {
    command: 'cntrl_userid_mappings',
    normalizer: (raw) => {
      const r = raw as Record<string, unknown> | null;
      return Array.isArray(r?.['mappings']) ? r['mappings'] : [];
    },
  },
  '/api/pa/users-from-rules': {
    command: 'cntrl_userid_dependent_rules',
    argMapper: withDeviceGroup,
    normalizer: (raw) => {
      const r = raw as Record<string, unknown> | null;
      const rules = Array.isArray(r?.['rules']) ? (r['rules'] as Array<{ source_users?: string[] }>) : [];
      return [...new Set(rules.flatMap((x) => x.source_users ?? []))];
    },
  },

  // ── Connections (PA-GEN connection manager) ────────────────────────────────
  '/api/connections': {
    command: 'pagen_list_connections',
    anyVerb: true,
    commandResolver: (ctx) =>
      ctx.verb === 'get' ? 'pagen_list_connections' : 'pagen_update_connection',
    argMapper: (_base, ctx, callerArgs) =>
      ctx.verb === 'get'
        ? {}
        : {
            id: pick(callerArgs, 'id', 'connectionId', 'connection_id') ?? '',
            name: pick(callerArgs, 'name'),
          },
  },
  '/api/user/connections': {
    command: 'pagen_list_connections',
    anyVerb: true,
    commandResolver: (ctx) =>
      ctx.verb === 'get' ? 'pagen_list_connections' : 'pagen_update_connection',
    argMapper: (_base, ctx, callerArgs) =>
      ctx.verb === 'get'
        ? {}
        : {
            id: pick(callerArgs, 'id', 'connectionId', 'connection_id') ?? '',
            name: pick(callerArgs, 'name'),
          },
  },
  '/api/connections/active': { command: 'pagen_get_default' },
  '/api/user/connections/active': { command: 'pagen_get_default' },

  // ── NAT enumeration ────────────────────────────────────────────────────────
  '/api/pa/nat-enumeration/enumerate': {
    command: 'cntrl_enumerate_nat_path',
    anyVerb: true,
    argMapper: (base, _ctx, callerArgs) => ({
      ...base,
      packetHint: callerArgs ?? {},
    }),
  },

  // ── HA lifecycle ───────────────────────────────────────────────────────────
  '/api/pa/ha/failover': { command: 'cntrl_ha_failover', anyVerb: true, argMapper: haArgs },
  '/api/pa/ha/suspend': { command: 'cntrl_ha_suspend', anyVerb: true, argMapper: haArgs },
  '/api/pa/ha/resume': { command: 'cntrl_ha_resume', anyVerb: true, argMapper: haArgs },
  '/api/pa/ha/make-active': { command: 'cntrl_ha_make_active', anyVerb: true, argMapper: haArgs },

  // ── Logs ───────────────────────────────────────────────────────────────────
  '/api/logs/query': {
    command: 'cntrl_search_traffic_logs',
    anyVerb: true,
    commandResolver: (_ctx, callerArgs) =>
      LOG_TYPE_COMMANDS[String(callerArgs?.['logType'] ?? 'traffic').toLowerCase()] ??
      'cntrl_search_traffic_logs',
    argMapper: (base, _ctx, callerArgs) => ({
      ...base,
      query: (callerArgs?.['queryFilter'] as string | null) ?? '',
      limit: callerArgs?.['limit'] ?? 100,
    }),
    normalizer: toLogArray,
  },
  '/api/logr/rules': {
    command: 'cntrl_search_threat_logs',
    normalizer: toLogArray,
  },
  '/api/logr/flows': {
    command: 'cntrl_search_traffic_logs',
    normalizer: toLogArray,
  },
  '/api/logr/analysis/history': {
    command: 'cntrl_logr_get_history',
    normalizer: (raw) => {
      const r = raw as Record<string, unknown> | null;
      return r && Array.isArray(r['history']) ? r['history'] : [];
    },
  },
  '/api/logr/analysis/run': {
    command: 'cntrl_logr_run_analysis',
    anyVerb: true,
    argMapper: (base, _ctx, callerArgs) => ({ ...base, config: callerArgs ?? {} }),
  },
  '/api/logr/analysis/live': { command: 'cntrl_logr_analysis_live' },
  '/api/logr/logs/live': { command: 'cntrl_logr_logs_live', normalizer: toLogArray },
  '/api/logr/rules/purge': {
    command: 'cntrl_logr_purge_rules',
    anyVerb: true,
  },
  '/api/logr/analysis/history/purge': {
    command: 'cntrl_logr_purge_history',
    anyVerb: true,
  },

  // ── Phantom (policy simulator) ────────────────────────────────────────────
  '/api/pa/phantom/status': { command: 'phantom_status' },
  '/api/pa/phantom/config-stats': { command: 'phantom_config_stats' },
  '/api/pa/phantom/zones': { command: 'phantom_zones' },
  '/api/pa/phantom/load-config': {
    command: 'phantom_load_config',
    anyVerb: true,
    argMapper: (base, _ctx, callerArgs) => ({ ...base, config: callerArgs ?? {} }),
  },
  '/api/pa/phantom/simulate': {
    command: 'phantom_simulate',
    anyVerb: true,
    argMapper: (base, _ctx, callerArgs) => {
      const f = callerArgs ?? {};
      return {
        ...base,
        flow: {
          source_ip: f['source_ip'],
          destination_ip: f['destination_ip'],
          source_port: f['source_port'],
          destination_port: f['destination_port'],
          protocol: f['protocol'],
          source_zone: f['source_zone'],
          destination_zone: f['destination_zone'],
          application: f['application'],
          source_user: f['source_user'],
          url: f['url'],
        },
      };
    },
  },

  // ── Specter (object search + impact analysis) ─────────────────────────────
  '/api/pa/specter/status': { command: 'specter_status' },
  '/api/pa/specter/unused': { command: 'specter_unused' },
  '/api/pa/specter/search': {
    command: 'specter_search',
    anyVerb: true,
    argMapper: (base, _ctx, callerArgs) => {
      const a = callerArgs ?? {};
      return {
        ...base,
        searchType: pick(a, 'type', 'searchType', 'search_type') ?? 'object',
        value: pick(a, 'value', 'query'),
        partialMatch: pick(a, 'partialMatch', 'partial_match'),
        recursive: a['recursive'],
        includeDisabled: pick(a, 'includeDisabled', 'include_disabled'),
        protocol: a['protocol'],
        port: typeof a['port'] === 'number' ? a['port'] : undefined,
      };
    },
  },
  '/api/pa/specter/impact': {
    command: 'specter_impact',
    anyVerb: true,
    argMapper: (base, _ctx, callerArgs) => ({
      ...base,
      objectName: pick(callerArgs, 'objectName', 'object_name') ?? '',
    }),
  },

  // ── Request Engine ─────────────────────────────────────────────────────────
  '/api/pa/request-engine/init': { command: 'request_engine_init' },
  '/api/pa/request-engine/analyze-upload': {
    command: 'request_engine_analyze',
    anyVerb: true,
    argMapper: (_base, _ctx, callerArgs) => ({
      filePath: (pick(callerArgs, 'filePath', 'file_path') as string) ?? '',
    }),
  },
  '/api/pa/request-engine/process': {
    command: 'request_engine_process',
    anyVerb: true,
    argMapper: (_base, _ctx, callerArgs) => ({
      filePath: (pick(callerArgs, 'filePath', 'file_path') as string) ?? '',
      outputDir: (pick(callerArgs, 'outputDir', 'output_dir') as string) ?? './request_engine_output',
      ticketNumber: (pick(callerArgs, 'ticketNumber', 'ticket_number') as string) ?? '',
      request: pick(callerArgs, 'request') as string | undefined,
    }),
  },
  '/api/pa/request-engine/zone-lookup': {
    command: 'request_engine_resolve_host',
    argMapper: (_base, ctx) => ({ value: ctx.query['ip'] ?? ctx.query['value'] ?? '' }),
  },
  '/api/pa/request-engine/resolve-host': {
    command: 'request_engine_resolve_host',
    argMapper: (_base, ctx) => ({ value: ctx.query['value'] ?? ctx.query['ip'] ?? '' }),
  },
};

// Routes matched by pattern (most-specific-first).
const ID_ROUTES: { pattern: RegExp; entry: RouteEntry }[] = [
  // ── Policy Forge transformation sets ─────────────────────────────────────
  {
    pattern: /^\/api\/pa\/policy-forge\/transformation-sets\/([^/]+)\/transformations\/([^/]+)$/,
    entry: {
      command: 'forge_remove_transformation',
      anyVerb: true,
      argsFromMatch: (m) => ({ setId: m[1], transformationId: m[2] }),
    },
  },
  {
    pattern: /^\/api\/pa\/policy-forge\/transformation-sets\/([^/]+)\/transformations$/,
    entry: {
      command: 'forge_add_transformation',
      anyVerb: true,
      argsFromMatch: (m) => ({ setId: m[1] }),
      argMapper: (base, _ctx, a) => ({
        ...base,
        kind: pick(a, 'type', 'kind'),
        payload: a?.['payload'] ?? a ?? {},
        ruleName: pick(a, 'ruleName', 'rule_name'),
        description: a?.['description'],
        priority: a?.['priority'],
        dependencies: a?.['dependencies'],
      }),
    },
  },
  {
    pattern: /^\/api\/pa\/policy-forge\/transformation-sets\/([^/]+)\/validate$/,
    entry: { command: 'forge_validate_transformation_set', anyVerb: true, argsFromMatch: (m) => ({ id: m[1] }) },
  },
  {
    pattern: /^\/api\/pa\/policy-forge\/transformation-sets\/([^/]+)\/simulate$/,
    entry: { command: 'forge_simulate_transformation_set', anyVerb: true, argsFromMatch: (m) => ({ id: m[1] }) },
  },
  {
    pattern: /^\/api\/pa\/policy-forge\/transformation-sets\/([^/]+)\/diff$/,
    entry: { command: 'forge_diff_transformation_set', argsFromMatch: (m) => ({ id: m[1] }) },
  },
  {
    pattern: /^\/api\/pa\/policy-forge\/transformation-sets\/([^/]+)\/execute$/,
    entry: { command: 'forge_execute_transformation_set', anyVerb: true, argsFromMatch: (m) => ({ id: m[1] }) },
  },
  {
    pattern: /^\/api\/pa\/policy-forge\/transformation-sets\/([^/]+)\/rollback$/,
    entry: { command: 'forge_rollback_transformation_set', anyVerb: true, argsFromMatch: (m) => ({ id: m[1] }) },
  },
  {
    pattern: /^\/api\/pa\/policy-forge\/transformation-sets\/([^/]+)\/export$/,
    entry: {
      command: 'forge_export_transformation_set',
      argsFromMatch: (m) => ({ id: m[1] }),
      argMapper: (base, ctx) => ({ ...base, format: ctx.query['format'] ?? 'json' }),
    },
  },
  {
    pattern: /^\/api\/pa\/policy-forge\/transformation-sets\/([^/]+)\/merge$/,
    entry: {
      command: 'forge_merge_transformation_sets',
      anyVerb: true,
      argsFromMatch: (m) => ({ id: m[1] }),
      argMapper: (base, _ctx, a) => ({
        ...base,
        sourceId: pick(a, 'sourceId', 'source_id', 'setId'),
      }),
    },
  },
  {
    pattern: /^\/api\/pa\/policy-forge\/transformation-sets\/([^/]+)\/split$/,
    entry: {
      command: 'forge_split_transformation_set',
      anyVerb: true,
      argsFromMatch: (m) => ({ id: m[1] }),
      argMapper: (base, _ctx, a) => ({
        ...base,
        transformationIds: pick(a, 'transformationIds', 'transformation_ids') ?? [],
        name: a?.['name'],
      }),
    },
  },
  {
    pattern: /^\/api\/pa\/policy-forge\/transformation-sets\/([^/]+)\/approval$/,
    entry: {
      command: 'forge_set_approval',
      anyVerb: true,
      argsFromMatch: (m) => ({ id: m[1] }),
      argMapper: (base, _ctx, a) => ({
        ...base,
        approved: a?.['approved'] ?? false,
        reason: a?.['reason'],
      }),
    },
  },
  {
    pattern: /^\/api\/pa\/policy-forge\/transformation-sets\/([^/]+)$/,
    entry: {
      command: 'forge_get_transformation_set',
      anyVerb: true,
      argsFromMatch: (m) => ({ id: m[1] }),
      commandResolver: (ctx) =>
        ctx.verb === 'delete' ? 'forge_delete_transformation_set' : 'forge_get_transformation_set',
    },
  },

  // ── Connections ──────────────────────────────────────────────────────────
  {
    pattern: /^\/api\/(?:user\/)?connections\/([^/]+)\/test$/,
    entry: {
      command: 'pagen_validate_connection',
      anyVerb: true,
      argsFromMatch: (m) => ({ id: m[1] }),
    },
  },
  {
    pattern: /^\/api\/(?:user\/)?connections\/([^/]+)\/active$/,
    entry: {
      command: 'pagen_set_default',
      anyVerb: true,
      argsFromMatch: (m) => ({ id: m[1] }),
    },
  },
  {
    pattern: /^\/api\/(?:user\/)?connections\/([^/]+)$/,
    entry: {
      command: 'pagen_get_connection',
      anyVerb: true,
      argsFromMatch: (m) => ({ id: m[1] }),
      commandResolver: (ctx) => {
        if (ctx.verb === 'delete') return 'pagen_delete_connection';
        if (ctx.verb === 'put' || ctx.verb === 'post') return 'pagen_update_connection';
        return 'pagen_get_connection';
      },
      argMapper: (base, ctx, callerArgs) =>
        ctx.verb === 'put' || ctx.verb === 'post'
          ? { id: base['id'], name: pick(callerArgs, 'name') }
          : { id: base['id'] },
    },
  },

  {
    pattern: /^\/api\/pa\/health\/device\/([^/]+)$/,
    entry: { command: 'cntrl_get_device_health', passIdAs: 'deviceSerial' },
  },
  {
    pattern: /^\/api\/pa\/hitmap-360\/rule\/([^/]+)$/,
    entry: {
      command: 'cntrl_get_rule_hit_history',
      passIdAs: 'ruleUuid',
      argMapper: withDeviceGroup,
    },
  },

  // ── Session Oracle ───────────────────────────────────────────────────────
  {
    pattern: /^\/api\/pa\/session-oracle\/drifts\/([^/]+)\/acknowledge$/,
    entry: {
      command: 'cntrl_acknowledge_drift',
      anyVerb: true,
      argsFromMatch: (m) => ({ driftId: m[1] }),
    },
  },
  {
    pattern: /^\/api\/pa\/session-oracle\/filters\/([^/]+)$/,
    entry: {
      command: 'cntrl_delete_session_filter',
      anyVerb: true,
      argsFromMatch: (m) => ({ id: m[1] }),
    },
  },

  // ── Timewarp ─────────────────────────────────────────────────────────────
  {
    pattern: /^\/api\/pa\/timewarp\/compare\/([^/]+)\/([^/]+)$/,
    entry: {
      command: 'cntrl_compare_configs',
      argsFromMatch: (m) => ({ version1: m[1], version2: m[2] }),
      normalizer: wrapKey('diff'),
    },
  },
  {
    pattern: /^\/api\/pa\/timewarp\/drift\/([^/]+)$/,
    entry: {
      command: 'cntrl_detect_config_drift',
      argsFromMatch: (m) => ({ id: m[1] }),
      normalizer: wrapKey('drift'),
    },
  },
  {
    pattern: /^\/api\/pa\/timewarp\/rollback\/plan\/?$/,
    entry: {
      command: 'cntrl_generate_rollback_plan',
      anyVerb: true,
      argMapper: (base, _ctx, callerArgs) => ({
        ...base,
        targetId: pick(callerArgs, 'targetSnapshotId', 'target_snapshot_id', 'targetId', 'target_id', 'snapshot_id'),
        currentId: pick(callerArgs, 'currentSnapshotId', 'current_snapshot_id', 'currentId', 'current_id') ?? null,
        strategy: callerArgs?.['strategy'] ?? 'full',
      }),
      normalizer: wrapKey('plan'),
    },
  },
  {
    pattern: /^\/api\/pa\/timewarp\/rollback\/([^/]+)\/execute$/,
    entry: {
      command: 'cntrl_restore_config',
      anyVerb: true,
      argsFromMatch: (m) => ({ planId: m[1], version: m[1] }),
    },
  },
  {
    pattern: /^\/api\/pa\/timewarp\/rollback\/([^/]+)\/status$/,
    entry: {
      command: 'cntrl_get_rollback_status',
      argsFromMatch: (m) => ({ planId: m[1] }),
      normalizer: wrapKey('plan'),
    },
  },
  {
    pattern: /^\/api\/pa\/timewarp\/rollback\/([^/]+)$/,
    entry: {
      command: 'cntrl_get_rollback_status',
      argsFromMatch: (m) => ({ planId: m[1] }),
      normalizer: wrapKey('plan'),
    },
  },
  {
    pattern: /^\/api\/pa\/timewarp\/snapshots\/([^/]+)\/annotations$/,
    entry: {
      command: 'cntrl_annotate_config_snapshot',
      anyVerb: true,
      argsFromMatch: (m) => ({ id: m[1] }),
      argMapper: (base, _ctx, callerArgs) => ({
        ...base,
        annotation: pick(callerArgs, 'annotation', 'content', 'text') ?? '',
      }),
    },
  },
  {
    pattern: /^\/api\/pa\/timewarp\/snapshots\/([^/]+)\/export$/,
    entry: {
      command: 'cntrl_export_config_snapshot',
      argsFromMatch: (m) => ({ id: m[1] }),
      normalizer: toExportBlob,
    },
  },
  {
    pattern: /^\/api\/pa\/timewarp\/snapshots\/([^/]+)\/lock$/,
    entry: {
      command: 'cntrl_lock_config_snapshot',
      anyVerb: true,
      argsFromMatch: (m) => ({ id: m[1] }),
      argMapper: (base, _ctx, callerArgs) => ({
        ...base,
        locked: callerArgs?.['locked'] ?? true,
        reason: callerArgs?.['reason'] ?? null,
      }),
    },
  },
  {
    pattern: /^\/api\/pa\/timewarp\/snapshots\/([^/]+)\/set-baseline$/,
    entry: {
      command: 'cntrl_set_baseline_snapshot',
      anyVerb: true,
      argsFromMatch: (m) => ({ id: m[1] }),
    },
  },
  {
    pattern: /^\/api\/pa\/timewarp\/snapshots\/([^/]+)$/,
    entry: {
      command: 'cntrl_get_config_snapshot',
      anyVerb: true,
      argsFromMatch: (m) => ({ id: m[1] }),
      commandResolver: (ctx) =>
        ctx.verb === 'delete' ? 'cntrl_delete_config_snapshot' : 'cntrl_get_config_snapshot',
    },
  },
];

// =============================================================================
// Derived defaults (no command round-trip needed)
// =============================================================================

const DERIVED_DEFAULTS: Record<string, unknown> = {
  '/api/pa/license-usage': { used: 0, capacity: 0 },
  '/api/pa/commit-time': { commit_time: null },
  '/api/pa/pending-changes': { has_pending: false },
  '/api/a-account/credential': null,
};

const DERIVED_PATTERNS: { pattern: RegExp; defaultValue: unknown }[] = [
  { pattern: /^\/api\/a-account\/credential\/[^/]+\/validate$/, defaultValue: { valid: false } },
];

// =============================================================================
// Resolver
// =============================================================================

export function isRestPath(command: string): boolean {
  return typeof command === 'string' && command.startsWith('/api/');
}

function resolve(
  rawPath: string,
  rawVerb: RouteContext['verb'],
  rawArgs?: Record<string, unknown>
): ResolvedCall | UnavailableDefault | null {
  const { path, query } = parsePath(rawPath);
  const { verb, callerArgs } = unwrapCallerArgs(rawVerb, rawArgs);
  const connectionId = extractConnectionId(query, callerArgs);
  const ctx: RouteContext = { connectionId, path, query, verb };

  const baseArgs: Record<string, unknown> = {};
  if (connectionId) baseArgs['connectionId'] = connectionId;
  if (query['deviceGroup']) baseArgs['deviceGroup'] = query['deviceGroup'];
  if (query['rulebase']) baseArgs['rulebase'] = query['rulebase'];
  if (query['location']) baseArgs['location'] = query['location'];
  if (query['limit']) baseArgs['limit'] = Number(query['limit']);
  if (query['log_type']) baseArgs['logType'] = query['log_type'];
  if (query['logType']) baseArgs['logType'] = query['logType'];

  // 1. Derived defaults short-circuit.
  if (path in DERIVED_DEFAULTS) {
    return {
      __unavailable: true,
      path,
      reason: 'derived-default',
      default: DERIVED_DEFAULTS[path],
    };
  }
  for (const dp of DERIVED_PATTERNS) {
    if (dp.pattern.test(path)) {
      return {
        __unavailable: true,
        path,
        reason: 'derived-default',
        default: dp.defaultValue,
      };
    }
  }

  // 2. Exact match.
  const exact = EXACT_ROUTES[path];
  if (exact) {
    const finalArgs = exact.argMapper ? exact.argMapper(baseArgs, ctx, callerArgs) : baseArgs;
    const command = exact.commandResolver ? exact.commandResolver(ctx, callerArgs) : exact.command;
    return { command, args: finalArgs, normalizer: exact.normalizer };
  }

  // 3. Pattern routes (most-specific-first).
  for (const { pattern, entry } of ID_ROUTES) {
    const m = path.match(pattern);
    if (!m) continue;

    let callArgs: Record<string, unknown> = { ...baseArgs };
    if (entry.argsFromMatch) {
      callArgs = { ...callArgs, ...entry.argsFromMatch(m) };
    } else if (entry.passIdAs || m.length > 1) {
      const idSeg = m[1] ?? path.split('/').pop();
      if (idSeg) callArgs[entry.passIdAs ?? 'id'] = idSeg;
    }
    const finalArgs = entry.argMapper ? entry.argMapper(callArgs, ctx, callerArgs) : callArgs;
    const command = entry.commandResolver ? entry.commandResolver(ctx, callerArgs) : entry.command;
    return { command, args: finalArgs, normalizer: entry.normalizer };
  }

  // 4. No backing command yet — degrade gracefully.
  return null;
}

export async function executeRestCall<T>(
  rawPath: string,
  verb: RouteContext['verb'],
  args?: Record<string, unknown>
): Promise<T> {
  const resolved = resolve(rawPath, verb, args);

  if (resolved && '__unavailable' in resolved) {
    return resolved.default as T;
  }

  if (resolved === null) {
    if (typeof console !== 'undefined') {
      console.warn(`[cntrl-router] no command mapped for ${verb.toUpperCase()} ${rawPath}`);
    }
    return null as T;
  }

  const raw = await invoke<unknown>(resolved.command, resolved.args);

  const { path, query } = parsePath(rawPath);
  const normalizer = resolved.normalizer ?? identity;
  const connIdRaw = resolved.args['connectionId'];
  return normalizer(raw, {
    connectionId: typeof connIdRaw === 'string' ? connIdRaw : undefined,
    path,
    query,
    verb,
  }) as T;
}

// =============================================================================
// Diagnostics
// =============================================================================

export function listKnownRestPaths(): string[] {
  return [
    ...Object.keys(EXACT_ROUTES),
    ...Object.keys(DERIVED_DEFAULTS),
    ...ID_ROUTES.map((r) => r.pattern.source),
  ].sort();
}
