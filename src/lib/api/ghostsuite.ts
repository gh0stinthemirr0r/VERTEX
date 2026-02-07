/**
 * =============================================================================
 * GHOSTSUITE API Module
 * =============================================================================
 *
 * Compatibility layer for GHOSTSUITE tools migrated from GHOSTSHELL-TOOLBOX.
 * Each module wraps Tauri commands for the desktop app.
 *
 * Note: Backend Tauri commands need to be implemented to connect these APIs.
 */

import { apiClient } from './client';

// =============================================================================
// Type Definitions
// =============================================================================

// DNS Types
export type RecordType = 'A' | 'AAAA' | 'CNAME' | 'MX' | 'TXT' | 'NS' | 'SOA' | 'PTR' | 'SRV' | 'CAA';

export interface DnsRecord {
  record_type: string;
  ttl: number;
  data: {
    address?: string;
    target?: string;
    preference?: number;
    exchange?: string;
    text?: string[];
    nameserver?: string;
    rdata?: string;
  };
}

export interface ResolverResult {
  resolver: { name: string; address: string };
  response_code: string;
  response_time_ms: number;
  records: DnsRecord[];
  error?: string;
}

// SNMP Types
export type SnmpVersion = 'V1' | 'V2c' | 'V3';

export interface SnmpTarget {
  id: string;
  name: string;
  address: string;
  port: number;
  version: SnmpVersion;
  credentials: { type: string; community?: string };
  timeout_ms: number;
  retries: number;
}

export interface VarBind {
  oid: { 0: number[] };
  name?: string;
  value: { type: string; value: any };
}

export interface SnmpQueryResult {
  bindings: VarBind[];
  request_time_ms: number;
}

export interface InterfaceStats {
  index: number;
  description: string;
  oper_status: string;
  speed: number;
  mtu: number;
  phys_address: string;
  in_octets: number;
  out_octets: number;
  in_errors: number;
  out_errors: number;
}

// Probe Types
export type MtuMethod = 'binary_search' | 'linear_down' | 'linear_up';

export interface QuickPingResponse {
  target: string;
  resolved_ip: string;
  reachable: boolean;
  latency?: { min: number; avg: number; max: number; jitter: number };
  loss?: { sent: number; received: number; lost: number; loss_percent: number };
  responses: { seq: number; status: string; rtt_ms?: number; ttl?: number }[];
}

export interface TracerouteConfig {
  target: string;
  max_hops: number;
  queries_per_hop: number;
  timeout_ms: number;
  interval_ms: number;
  packet_size: number;
  continuous: boolean;
}

export interface HopResult {
  ttl: number;
  ip?: string;
  is_target: boolean;
  latency: { min?: number; avg?: number; max?: number; samples: number[] };
  loss: { loss_percent: number };
}

export interface TracerouteResult {
  target: { original: string; resolved_ip: string };
  hops: HopResult[];
}

export interface MtuConfig {
  target: string;
  min_mtu: number;
  max_mtu: number;
  timeout_ms: number;
  method: MtuMethod;
}

export interface MtuResult {
  target: { original: string; resolved_ip: string };
  discovered_mtu?: number;
  probes: { size: number; success: boolean }[];
}

export interface PortTestConfig {
  target: string;
  ports: number[];
  tcp: boolean;
  udp: boolean;
  timeout_ms: number;
  banner_grab: boolean;
}

export interface PortTestResult {
  target: { original: string };
  probes: {
    port: number;
    protocol: string;
    status: string;
    service?: string;
    rtt_ms?: number;
    banner?: string;
  }[];
}

// Map Types
export interface ScanProfile {
  id: string;
  name: string;
  description: string;
  category: string;
  command_template: string;
}

export interface HostResult {
  ip: string;
  status: { state: string };
  ports: MapPortResult[];
}

export interface MapPortResult {
  port: number;
  protocol: string;
  state: string;
  service?: { name?: string };
  reason: string;
}

export interface ScanResult {
  id: string;
  command_line: string;
  stats: {
    hosts_total: number;
    hosts_up: number;
    ports_open: number;
    elapsed_seconds: number;
  };
  hosts: HostResult[];
}

export interface ScanSummary {
  id: string;
  started_at: string;
  command_line: string;
  status: string;
  hosts_up: number;
  hosts_total: number;
  ports_open: number;
  elapsed_seconds: number;
}

// Layers Types
export interface LayerInfo {
  number: number;
  name: string;
  description: string;
}

export type LayersTestStatus = 'passed' | 'failed' | 'warning' | 'skipped';

export interface LayersTestResult {
  layer: number;
  name: string;
  status: LayersTestStatus;
  message: string;
  metrics: {
    duration_ms: number;
    latency_ms: number;
    packet_loss_pct: number;
    response_time_ms: number;
  };
  diagnostics?: Record<string, any>;
}

export interface LayersTestSummary {
  passed: number;
  failed: number;
  warnings: number;
  skipped: number;
  duration_ms: number;
}

// Surveyor Types
export interface SurveyorScanConfig {
  targets: string[];
  port_start: number;
  port_end: number;
  scan_udp: boolean;
  udp_port_start: number;
  udp_port_end: number;
  timeout_ms: number;
  concurrent_scans: number;
  service_detection: boolean;
  banner_grab: boolean;
  os_detection: boolean;
  excluded_ports: number[];
}

export interface SurveyorOpenPort {
  port: number;
  service: string;
  version?: string;
  response_time_ms: number;
}

export interface SurveyorScanResult {
  target: string;
  ip_address?: string;
  is_online: boolean;
  open_ports: SurveyorOpenPort[];
  os_hint?: string;
  ping_ms?: number;
  duration_ms: number;
  error?: string;
}

export interface SurveyorScanSummary {
  hosts_scanned: number;
  hosts_online: number;
  open_tcp_ports: number;
  duration_ms: number;
  scan_rate: number;
  services_detected: string[];
}

export interface SurveyorQuickScanResult {
  target: string;
  is_online: boolean;
  open_ports: SurveyorOpenPort[];
  scan_time_ms: number;
}

// Perf Types
export type GhostPerfProtocol = 'Tcp' | 'Udp';
export type GhostPerfTestType = 'Throughput' | 'Latency' | 'Jitter' | 'PacketLoss' | 'QoS' | 'Comprehensive';
export type GhostPerfDirection = 'Upload' | 'Download' | 'Bidirectional';

export interface GhostPerfTestConfig {
  name: string;
  target: { type: string; address: string; port: number };
  protocol: GhostPerfProtocol;
  test_type: GhostPerfTestType;
  direction: GhostPerfDirection;
  duration_secs: number;
  streams: number;
  buffer_size: number;
  udp_packet_size?: number;
  tos: number;
}

export interface GhostPerfTestInterval {
  start_secs: number;
  end_secs: number;
  bits_per_second: number;
  bytes_transferred: number;
  jitter_ms?: number;
  packets_lost?: number;
}

export interface GhostPerfTestSummary {
  bits_per_second_send: number;
  bytes_sent: number;
  jitter_ms?: number;
  loss_percent?: number;
  retransmits?: number;
}

export interface GhostPerfTestResult {
  id: string;
  config: GhostPerfTestConfig;
  status: string;
  started_at: string;
  duration_secs: number;
  summary: GhostPerfTestSummary;
  intervals: GhostPerfTestInterval[];
}

export interface GhostPerfServerConfig {
  bind_address: string;
  port: number;
  max_streams: number;
  idle_timeout_secs: number;
}

export interface GhostPerfServerStatus {
  running: boolean;
  protocol?: string;
}

export interface GhostPerfAgent {
  id: string;
  name: string;
  address: string;
  port: number;
  location?: string;
  status: string;
  last_seen: string;
}

export interface GhostPerfBaseline {
  id: string;
  name: string;
  source: string;
  destination: string;
  protocol: string;
  throughput_avg_mbps: number;
  throughput_min_mbps: number;
  throughput_max_mbps: number;
  throughput_stddev: number;
  latency_avg_ms?: number;
  jitter_avg_ms?: number;
  samples: number;
}

export interface GhostPerfQoSProfile {
  name: string;
  dscp: number;
  expected_min_bandwidth_mbps?: number;
  expected_max_latency_ms?: number;
  expected_max_jitter_ms?: number;
  expected_max_loss_percent?: number;
}

// =============================================================================
// API Module Implementations
// =============================================================================

/**
 * GhostDNS API - DNS Query and Analysis
 */
export const ghostdns = {
  async compareResolvers(domain: string, recordType: RecordType) {
    return apiClient.invoke<ResolverResult[]>('ghostdns_compare_resolvers', { domain, recordType });
  },
  async quickLookup(domain: string, recordType: RecordType) {
    return apiClient.invoke<DnsRecord[]>('ghostdns_quick_lookup', { domain, recordType });
  },
  async reverseLookup(address: string) {
    return apiClient.invoke<{ address: string; ptr_name: string; hostnames: string[]; error: string | null }>('ghostdns_reverse_lookup', { address });
  },
  async checkPropagation(domain: string, recordType: string) {
    return apiClient.invoke<{ domain: string; record_type: string; propagation_percent: number; fully_propagated: boolean; checks: any[] }>('ghostdns_check_propagation', { domain, recordType });
  },
  async getResolvers() {
    return apiClient.invoke<any[]>('ghostdns_get_resolvers', {});
  }
};

/**
 * GhostSNMP API - SNMP Query and Monitoring
 */
export const ghostsnmp = {
  async get(target: SnmpTarget, oids: string[]) {
    return apiClient.invoke<SnmpQueryResult>('ghostsnmp_get', { target, oids });
  },
  async walk(target: SnmpTarget, rootOid: string, maxObjects?: number) {
    return apiClient.invoke<VarBind[]>('ghostsnmp_walk', { target, rootOid, maxObjects });
  },
  async getSystemInfo(target: SnmpTarget) {
    return apiClient.invoke<SnmpQueryResult>('ghostsnmp_system_info', { target });
  },
  async pollInterfaces(target: SnmpTarget) {
    return apiClient.invoke<InterfaceStats[]>('ghostsnmp_poll_interfaces', { target });
  },
  async getMibTree() {
    return apiClient.invoke<any>('ghostsnmp_get_mib_tree', {});
  },
  async getWellKnownOids() {
    return apiClient.invoke<[string, string][]>('ghostsnmp_get_well_known_oids', {});
  }
};

/**
 * GhostProbe API - Network Probing and Diagnostics
 */
export const ghostprobe = {
  async ping(target: string, count?: number, timeoutMs?: number) {
    return apiClient.invoke<QuickPingResponse>('ghostprobe_ping', { target, count, timeoutMs });
  },
  async traceroute(target: string, maxHops?: number, timeoutMs?: number) {
    return apiClient.invoke<TracerouteResult>('ghostprobe_traceroute', { target, maxHops, timeoutMs });
  },
  async mtuDiscovery(target: string, minMtu?: number, maxMtu?: number) {
    return apiClient.invoke<MtuResult>('ghostprobe_mtu_discovery', { target, minMtu, maxMtu });
  },
  async portTest(target: string, ports: number[], timeoutMs?: number, bannerGrab?: boolean) {
    return apiClient.invoke<PortTestResult>('ghostprobe_port_test', { target, ports, timeoutMs, bannerGrab });
  },
  async quickScan(target: string) {
    return apiClient.invoke<PortTestResult>('ghostprobe_quick_scan', { target });
  }
};

/**
 * GhostMap API - Network Scanning
 */
export const ghostmap = {
  async getProfiles() {
    return apiClient.invoke<ScanProfile[]>('ghostmap_get_profiles', {});
  },
  async getHistory(limit: number) {
    return apiClient.invoke<ScanSummary[]>('ghostmap_get_history', { limit });
  },
  async quickScan(target: string, profile: string) {
    return apiClient.invoke<ScanResult>('ghostmap_quick_scan', { target, profile });
  },
  async getResult(scanId: string) {
    return apiClient.invoke<ScanResult>('ghostmap_get_result', { scanId });
  },
  async deleteScan(scanId: string) {
    return apiClient.invoke<void>('ghostmap_delete_scan', { scanId });
  }
};

/**
 * Layers API - OSI Layer Diagnostics
 */
export const layers = {
  async getLayersInfo() {
    return apiClient.invoke<LayerInfo[]>('layers_get_info', {});
  },
  async runTests(config: { layers: number[] }) {
    return apiClient.invoke<{ results: LayersTestResult[]; summary: LayersTestSummary }>('layers_run_tests', { config });
  },
  async runSingleLayer(layer: number) {
    return apiClient.invoke<{ results: LayersTestResult[]; summary: LayersTestSummary }>('layers_run_single', { layer });
  }
};

/**
 * Surveyor API - Port Scanning & Service Detection
 */
export const surveyor = {
  async getConfig() {
    return apiClient.invoke<SurveyorScanConfig>('surveyor_get_config', {});
  },
  async saveConfig(config: SurveyorScanConfig) {
    return apiClient.invoke<void>('surveyor_save_config', { config });
  },
  async scan(params: { targets: string[]; config: SurveyorScanConfig }) {
    return apiClient.invoke<SurveyorScanResult[]>('surveyor_scan', params);
  },
  async quickScan(params: { target: string; timeout_ms: number }) {
    return apiClient.invoke<SurveyorQuickScanResult>('surveyor_quick_scan', params);
  },
  async getResults() {
    return apiClient.invoke<SurveyorScanResult[]>('surveyor_get_results', {});
  },
  async getSummary() {
    return apiClient.invoke<SurveyorScanSummary>('surveyor_get_summary', {});
  },
  async getStatus() {
    return apiClient.invoke<{ is_scanning: boolean }>('surveyor_get_status', {});
  },
  async clearResults() {
    return apiClient.invoke<void>('surveyor_clear_results', {});
  }
};

/**
 * GhostPerf API - Bandwidth & Performance Testing
 */
export const ghostperf = {
  async getDefaultConfig() {
    return apiClient.invoke<GhostPerfTestConfig>('ghostperf_get_default_config', {});
  },
  async getDefaultServerConfig() {
    return apiClient.invoke<GhostPerfServerConfig>('ghostperf_get_default_server_config', {});
  },
  async runTest(config: GhostPerfTestConfig) {
    return apiClient.invoke<GhostPerfTestResult>('ghostperf_run_test', { config });
  },
  async getServerStatus() {
    return apiClient.invoke<GhostPerfServerStatus>('ghostperf_get_server_status', {});
  },
  async startServer(config: GhostPerfServerConfig, protocol: GhostPerfProtocol) {
    return apiClient.invoke<void>('ghostperf_start_server', { config, protocol });
  },
  async stopServer() {
    return apiClient.invoke<void>('ghostperf_stop_server', {});
  },
  async getResults(limit: number) {
    return apiClient.invoke<GhostPerfTestResult[]>('ghostperf_get_results', { limit });
  },
  async deleteResult(id: string) {
    return apiClient.invoke<void>('ghostperf_delete_result', { id });
  },
  async getAgents() {
    return apiClient.invoke<GhostPerfAgent[]>('ghostperf_get_agents', {});
  },
  async addAgent(name: string, address: string, port: number, location?: string) {
    return apiClient.invoke<void>('ghostperf_add_agent', { name, address, port, location });
  },
  async deleteAgent(id: string) {
    return apiClient.invoke<void>('ghostperf_delete_agent', { id });
  },
  async pingAgent(id: string) {
    return apiClient.invoke<boolean>('ghostperf_ping_agent', { id });
  },
  async getBaselines() {
    return apiClient.invoke<GhostPerfBaseline[]>('ghostperf_get_baselines', {});
  },
  async deleteBaseline(id: string) {
    return apiClient.invoke<void>('ghostperf_delete_baseline', { id });
  },
  async getQoSProfiles() {
    return apiClient.invoke<GhostPerfQoSProfile[]>('ghostperf_get_qos_profiles', {});
  }
};

// =============================================================================
// Additional Type Definitions for Missing APIs
// =============================================================================

// GhostLog Types
export interface GhostLogServerStatus {
  running: boolean;
  inputs: GhostLogInputConfig[];
  uptime_seconds: number;
  messages_received: number;
}

export interface GhostLogInputConfig {
  id: string;
  name: string;
  input_type: 'Syslog' | 'File' | 'Api';
  bind_address: string;
  port: number;
  protocol: 'Udp' | 'Tcp';
  tags: string[];
  enabled: boolean;
}

export interface GhostLogMessage {
  id: string;
  timestamp: string;
  facility: string;
  severity: string;
  hostname: string;
  source: string;
  source_port: number;
  app_name: string;
  message: string;
  raw: string;
  tags: string[];
}

export interface GhostLogSearchQuery {
  query: string;
  sources: string[];
  facilities: string[];
  severities: string[];
  hostnames: string[];
  app_names: string[];
  tags: string[];
  limit: number;
  offset: number;
  sort_order: 'Ascending' | 'Descending';
}

export interface GhostLogSearchResult {
  messages: GhostLogMessage[];
  total: number;
  total_count: number;
  took_ms: number;
  query_time_ms: number;
}

export interface GhostLogStats {
  total_messages: number;
  messages_today: number;
  messages_per_second: number;
  storage_bytes: number;
  storage_size_bytes: number;
  by_severity: Record<string, number>;
  by_source: [string, number][];
  by_hostname: [string, number][];
}

export interface GhostLogAlertRule {
  id: string;
  name: string;
  description: string | null;
  condition: any;
  throttle_minutes: number;
  enabled: boolean;
  created_at: string;
  last_triggered: string | null;
  trigger_count: number;
}

export interface GhostLogAlertEvent {
  id: string;
  rule_id: string;
  rule_name: string;
  triggered_at: string;
  message: string;
  acknowledged: boolean;
}

export interface GhostLogPattern {
  id: string;
  template: string;
  pattern: string;
  count: number;
  first_seen: string;
  last_seen: string;
}

export interface GhostLogAnomaly {
  id: string;
  anomaly_type: string;
  type: string;
  severity: string;
  score: number;
  baseline: number;
  observed: number;
  detected_at: string;
  description: string;
}

export interface GhostLogSeverityInfo {
  value: string;
  label: string;
  name: string;
  level: number;
  count: number;
}

export interface GhostLogFacilityInfo {
  value: string;
  label: string;
  name: string;
  code: number;
  count: number;
}

// GhostAuto Types
export type GhostAutoDeviceType = 'Router' | 'Switch' | 'Firewall' | 'LoadBalancer' | 'WirelessController' | 'AccessPoint' | 'Server' | 'Generic';
export type GhostAutoVendor = 'Cisco' | 'CiscoNexus' | 'CiscoASA' | 'Juniper' | 'Arista' | 'PaloAlto' | 'Fortinet' | 'HPE' | 'Dell' | 'Ubiquiti' | 'MikroTik' | 'Linux' | 'Generic';

export interface GhostAutoDevice {
  id: string;
  name: string;
  hostname: string;
  ip_address: string;
  device_type: GhostAutoDeviceType;
  vendor: GhostAutoVendor;
  platform: string;
  os_version: string;
  credential_id: string;
  tags: string[];
}

export interface GhostAutoDeviceGroup {
  id: string;
  name: string;
  description: string;
  device_ids: string[];
}

export interface GhostAutoCredential {
  id: string;
  name: string;
  username: string;
  port: number;
}

export interface GhostAutoPlaybook {
  id: string;
  name: string;
  description: string;
  steps: any[];
}

export interface GhostAutoJob {
  id: string;
  playbook_id: string;
  status: string;
  started_at: string;
  completed_at: string | null;
}

export interface GhostAutoConfigBackup {
  id: string;
  device_id: string;
  timestamp: string;
  size_bytes: number;
}

export interface GhostAutoAuditEntry {
  id: string;
  timestamp: string;
  action: string;
  user: string;
  details: string;
}

export interface GhostAutoStats {
  total_devices: number;
  total_jobs: number;
  total_backups: number;
  devices_online: number;
}

// GhostIPAM Types
export type IpamSubnetStatus = 'Active' | 'Reserved' | 'Deprecated' | 'Container';
export type IpamSubnetRole = 'Production' | 'Development' | 'Management' | 'DMZ' | 'Lab' | 'Guest';
export type IpamVlanStatus = 'Active' | 'Reserved' | 'Deprecated';
export type IpamIpStatus = 'Active' | 'Reserved' | 'Deprecated' | 'DHCP' | 'SLAAC';
export type IpamDeviceType = 'Server' | 'Router' | 'Switch' | 'Firewall' | 'VirtualMachine' | 'Container' | 'Other';
export type IpamDeviceRole = 'Compute' | 'Storage' | 'Network' | 'Security' | 'Management' | 'Other';
export type IpamDeviceStatus = 'Active' | 'Planned' | 'Staged' | 'Failed' | 'Decommissioned';
export type IpamRackStatus = 'Active' | 'Reserved' | 'Deprecated';
export type IpamLocationType = 'Region' | 'Site' | 'Building' | 'Floor' | 'Room';

export interface IpamStats {
  total_subnets: number;
  total_vlans: number;
  total_ips: number;
  allocated_ips: number;
  available_ips: number;
  utilization_percent: number;
  total_devices: number;
  total_racks: number;
  total_locations: number;
}

export interface IpamSubnet {
  id: string;
  network: string;
  name: string;
  description: string;
  gateway: string;
  status: IpamSubnetStatus;
  role: IpamSubnetRole;
}

export interface IpamVlan {
  id: string;
  vid: number;
  name: string;
  description: string;
  status: IpamVlanStatus;
}

export interface IpamIpAddress {
  id: string;
  address: string;
  subnet_id: string;
  status: IpamIpStatus;
  dns_name: string;
  description: string;
  owner: string;
}

export interface IpamDevice {
  id: string;
  name: string;
  hostname: string;
  device_type: IpamDeviceType;
  role: IpamDeviceRole;
  manufacturer: string;
  model: string;
  serial_number: string;
  status: IpamDeviceStatus;
  primary_ip4: string;
  description: string;
}

export interface IpamRack {
  id: string;
  name: string;
  location_id: string;
  height: number;
  status: IpamRackStatus;
  role: string;
  description: string;
}

export interface IpamLocation {
  id: string;
  name: string;
  code: string;
  location_type: IpamLocationType;
  description: string;
}

export interface SubnetTreeNode {
  subnet: IpamSubnet;
  children: SubnetTreeNode[];
}

export interface SubnetUtilization {
  subnet_id: string;
  total: number;
  used: number;
  available: number;
  percent_used: number;
}

// GhostCalc Types
export interface SubnetInfo {
  network: string;
  broadcast: string;
  netmask: string;
  wildcard: string;
  first_host: string;
  last_host: string;
  total_hosts: number;
  usable_hosts: number;
  cidr: number;
  binary_network: string;
  binary_netmask: string;
  ip_class: string;
  is_private: boolean;
}

// GhostCert Types
export interface CertEndpoint {
  id: string;
  hostname: string;
  port: number;
  name: string;
  description: string;
  last_scan: string | null;
  last_grade: string | null;
}

export interface Certificate {
  id: string;
  subject: any;
  subject_cn: string;
  issuer: any;
  issuer_cn: string;
  serial_number: string;
  not_before: string;
  not_after: string;
  fingerprint_sha256: string;
  is_valid: boolean;
  is_self_signed: boolean;
  days_until_expiry: number;
  key_algorithm: string;
  key_size: number;
  signature_algorithm: string;
  san_dns_names: string[];
}

export interface CertificateAlert {
  id: string;
  certificate_id: string;
  type: string;
  severity: string;
  message: string;
  acknowledged: boolean;
  created_at: string;
}

export interface CertStats {
  total_endpoints: number;
  total_certificates: number;
  expiring_soon: number;
  expired: number;
  self_signed: number;
  weak_key: number;
  alerts_count: number;
  unacknowledged_alerts: number;
}

export interface QuickScanResult {
  hostname: string;
  port: number;
  connected: boolean;
  chain_valid: boolean;
  certificate: Certificate | null;
  chain: Certificate[];
  chain_issues: { severity: string; message: string }[];
  error: string | null;
}

export interface CipherSuiteInfo {
  name: string;
  protocol: string;
  key_exchange: string;
  authentication: string;
  encryption: string;
  encryption_bits: number;
  mac: string;
  strength: string;
  is_secure: boolean;
  weaknesses: string[];
}

// GhostWake Types
export interface WolDevice {
  id: string;
  name: string;
  hostname: string | null;
  mac_address: string;
  ip_address: string | null;
  broadcast_address: string | null;
  port: number;
  secure_on_password: string | null;
  group_id: string | null;
  location: string | null;
  description: string | null;
  tags: string[];
  last_wake_attempt: string | null;
  last_online: string | null;
  enabled: boolean;
  created_at: string;
  updated_at: string;
}

export interface DeviceGroup {
  id: string;
  name: string;
  description: string | null;
  wake_order: 'Parallel' | 'Sequential';
  delay_between_ms: number;
  created_at: string;
}

export interface WakeResult {
  success: boolean;
  device_id: string;
  mac_address: string;
  error: string | null;
}

export interface WakeHistoryEntry {
  id: string;
  device_id: string;
  timestamp: string;
  success: boolean;
  error: string | null;
}

export interface DeviceOnlineStatus {
  device_id: string;
  is_online: boolean;
  latency_ms: number | null;
}

// GhostVault Types
export type VaultSecretType = 'password' | 'login' | 'ssh_key' | 'api_token' | 'note' | 'certificate';

export interface VaultSession {
  status: 'locked' | 'unlocked' | 'not_created' | 'not_found';
  last_activity: number;
}

export interface VaultSecretMetadata {
  id: string;
  name: string;
  secret_type: VaultSecretType;
  url: string | null;
  username: string | null;
  favorite: boolean;
  created_at: number;
  updated_at: number;
}

export interface VaultSecretEntry {
  id: string;
  name: string;
  secret_type: VaultSecretType;
  url: string | null;
  username: string | null;
  notes: string | null;
  favorite: boolean;
  created_at: number;
  modified_at: number;
  updated_at: number;
  access_count: number;
  accessed_at: number | null;
}

export interface VaultSecretResponse {
  entry: VaultSecretEntry;
  value: string;
}

export interface VaultAuditEntry {
  id: string;
  timestamp: number;
  action: string;
  secret_id: string | null;
  details: string | null;
}

// GhostAPI Types
export type GhostApiHttpMethod = 'Get' | 'Post' | 'Put' | 'Patch' | 'Delete' | 'Head' | 'Options';
export type GhostApiCodeLanguage = 'Curl' | 'PythonRequests' | 'JavaScript' | 'Rust' | 'PowerShell' | 'Go';

export interface GhostApiRequest {
  id: string;
  name: string;
  method: GhostApiHttpMethod;
  url: string;
  params: { key: string; value: string; enabled: boolean }[];
  query_params: { key: string; value: string; enabled: boolean }[];
  headers: { key: string; value: string; enabled: boolean }[];
  body: { type: string; content?: string } | null;
  auth: { type: string; [key: string]: any } | null;
}

export interface GhostApiResponse {
  status: number;
  status_text: string;
  headers: Record<string, string>;
  body: string;
  time_ms: number;
  size_bytes: number;
}

export interface GhostApiTestResult {
  name: string;
  passed: boolean;
  message: string;
}

export interface GhostApiEnvironment {
  id: string;
  name: string;
  variables: Record<string, string>;
  is_active: boolean;
}

export interface GhostApiHistoryEntry {
  id: string;
  request: GhostApiRequest;
  response: GhostApiResponse;
  test_results: GhostApiTestResult[];
  timestamp: string;
}

// =============================================================================
// Additional API Implementations (Stubs)
// =============================================================================

/**
 * GhostLog API - Log Aggregation and Analysis
 */
export const ghostlog = {
  async getStatus(): Promise<GhostLogServerStatus> {
    return apiClient.invoke<GhostLogServerStatus>('ghostlog_get_status', {}).catch(() => ({
      running: false,
      inputs: [],
      uptime_seconds: 0,
      messages_received: 0
    }));
  },
  async getStats(): Promise<GhostLogStats> {
    return apiClient.invoke<GhostLogStats>('ghostlog_get_stats', {}).catch(() => ({
      total_messages: 0,
      messages_today: 0,
      messages_per_second: 0,
      storage_bytes: 0,
      storage_size_bytes: 0,
      by_severity: {},
      by_source: [],
      by_hostname: []
    }));
  },
  async getSeverities(): Promise<GhostLogSeverityInfo[]> {
    return apiClient.invoke<GhostLogSeverityInfo[]>('ghostlog_get_severities', {}).catch(() => []);
  },
  async getFacilities(): Promise<GhostLogFacilityInfo[]> {
    return apiClient.invoke<GhostLogFacilityInfo[]>('ghostlog_get_facilities', {}).catch(() => []);
  },
  async search(query: GhostLogSearchQuery): Promise<GhostLogSearchResult> {
    return apiClient.invoke<GhostLogSearchResult>('ghostlog_search', { query }).catch(() => ({
      messages: [],
      total: 0,
      total_count: 0,
      took_ms: 0,
      query_time_ms: 0
    }));
  },
  async startInputs(): Promise<void> {
    return apiClient.invoke<void>('ghostlog_start_inputs', {});
  },
  async stopInputs(): Promise<void> {
    return apiClient.invoke<void>('ghostlog_stop_inputs', {});
  },
  async addInput(input: GhostLogInputConfig): Promise<void> {
    return apiClient.invoke<void>('ghostlog_add_input', {
      name: input.name,
      inputType: input.input_type ?? 'Syslog',
      address: input.bind_address ?? null,
      port: input.port ?? null
    });
  },
  async removeInput(id: string): Promise<void> {
    return apiClient.invoke<void>('ghostlog_remove_input', { id });
  },
  async getAlertRules(): Promise<GhostLogAlertRule[]> {
    return apiClient.invoke<GhostLogAlertRule[]>('ghostlog_get_alert_rules', {}).catch(() => []);
  },
  async getAlertEvents(_limit?: number): Promise<GhostLogAlertEvent[]> {
    return apiClient.invoke<GhostLogAlertEvent[]>('ghostlog_get_alert_events', {}).catch(() => []);
  },
  async addAlertRule(rule: GhostLogAlertRule): Promise<void> {
    const cond = rule.condition;
    const pattern =
      typeof cond === 'string'
        ? cond
        : typeof cond?.pattern === 'string'
          ? cond.pattern
          : JSON.stringify(cond ?? {});
    const severity =
      typeof (rule as { severity?: unknown }).severity === 'string'
        ? (rule as { severity?: string }).severity
        : 'warning';
    return apiClient.invoke<void>('ghostlog_add_alert_rule', {
      name: rule.name,
      pattern,
      severity
    });
  },
  async removeAlertRule(id: string): Promise<void> {
    return apiClient.invoke<void>('ghostlog_remove_alert_rule', { id });
  },
  async setAlertEnabled(id: string, enabled: boolean): Promise<void> {
    return apiClient.invoke<void>('ghostlog_set_alert_enabled', { id, enabled });
  },
  async getPatterns(_limit?: number): Promise<GhostLogPattern[]> {
    return apiClient.invoke<GhostLogPattern[]>('ghostlog_get_patterns', {}).catch(() => []);
  },
  async getAnomalies(): Promise<GhostLogAnomaly[]> {
    return apiClient.invoke<GhostLogAnomaly[]>('ghostlog_get_anomalies', {}).catch(() => []);
  }
};

/**
 * GhostAuto API - Network Automation
 */
export const ghostauto = {
  async getStats(): Promise<GhostAutoStats> {
    return apiClient.invoke<GhostAutoStats>('ghostauto_get_stats', {}).catch(() => ({
      total_devices: 0,
      total_jobs: 0,
      total_backups: 0,
      devices_online: 0
    }));
  },
  async listDevices(): Promise<GhostAutoDevice[]> {
    return apiClient.invoke<GhostAutoDevice[]>('ghostauto_list_devices', {}).catch(() => []);
  },
  async listGroups(): Promise<GhostAutoDeviceGroup[]> {
    return apiClient.invoke<GhostAutoDeviceGroup[]>('ghostauto_list_groups', {}).catch(() => []);
  },
  async listCredentials(): Promise<GhostAutoCredential[]> {
    return apiClient.invoke<GhostAutoCredential[]>('ghostauto_list_credentials', {}).catch(() => []);
  },
  async listPlaybooks(): Promise<GhostAutoPlaybook[]> {
    return apiClient.invoke<GhostAutoPlaybook[]>('ghostauto_list_playbooks', {}).catch(() => []);
  },
  async listJobs(params: { limit: number }): Promise<GhostAutoJob[]> {
    return apiClient.invoke<GhostAutoJob[]>('ghostauto_list_jobs', params).catch(() => []);
  },
  async listBackups(params: { limit: number }): Promise<GhostAutoConfigBackup[]> {
    return apiClient.invoke<GhostAutoConfigBackup[]>('ghostauto_list_backups', params).catch(() => []);
  },
  async listAuditEntries(params: { limit: number }): Promise<GhostAutoAuditEntry[]> {
    return apiClient.invoke<GhostAutoAuditEntry[]>('ghostauto_list_audit_entries', params).catch(() => []);
  },
  async testDeviceConnection(deviceId: string): Promise<{ success: boolean; message: string; latency_ms: number }> {
    // Backed by a real TCP reachability probe against the device's management
    // port. Note it verifies the port accepts connections, not that the stored
    // credential authenticates.
    return apiClient.invoke<{ success: boolean; message: string; latency_ms: number }>('ghostauto_test_device_connection', { deviceId }).catch((err) => ({
      success: false,
      message: err instanceof Error ? err.message : String(err),
      latency_ms: 0
    }));
  }
};

/**
 * GhostIPAM API - IP Address Management
 */
export const ghostipam = {
  async getStats(): Promise<IpamStats> {
    return apiClient.invoke<IpamStats>('ghostipam_get_stats', {}).catch(() => ({
      total_subnets: 0,
      total_vlans: 0,
      total_ips: 0,
      allocated_ips: 0,
      available_ips: 0,
      utilization_percent: 0,
      total_devices: 0,
      total_racks: 0,
      total_locations: 0
    }));
  },
  async listSubnets(): Promise<IpamSubnet[]> {
    return apiClient.invoke<IpamSubnet[]>('ghostipam_list_subnets', {}).catch(() => []);
  },
  async getSubnetTree(): Promise<SubnetTreeNode[]> {
    return apiClient.invoke<SubnetTreeNode[]>('ghostipam_get_subnet_tree', {}).catch(() => []);
  },
  async listVlans(): Promise<IpamVlan[]> {
    return apiClient.invoke<IpamVlan[]>('ghostipam_list_vlans', {}).catch(() => []);
  },
  async listIpAddresses(): Promise<IpamIpAddress[]> {
    return apiClient.invoke<IpamIpAddress[]>('ghostipam_list_ips', {}).catch(() => []);
  },
  async listDevices(): Promise<IpamDevice[]> {
    return apiClient.invoke<IpamDevice[]>('ghostipam_list_devices', {}).catch(() => []);
  },
  async listRacks(): Promise<IpamRack[]> {
    return apiClient.invoke<IpamRack[]>('ghostipam_list_racks', {}).catch(() => []);
  },
  async listLocations(): Promise<IpamLocation[]> {
    return apiClient.invoke<IpamLocation[]>('ghostipam_list_locations', {}).catch(() => []);
  },
  async createSubnet(subnet: Partial<IpamSubnet>): Promise<void> {
    const raw = subnet as Record<string, unknown>;
    return apiClient.invoke<void>('ghostipam_create_subnet', {
      name: subnet.name ?? subnet.network ?? '',
      cidr: subnet.network ?? (raw['cidr'] as string | undefined) ?? '',
      vlanId: (raw['vlan_id'] as string | undefined) ?? null,
      locationId: (raw['location_id'] as string | undefined) ?? null,
      description: subnet.description ?? null
    });
  },
  async deleteSubnet(id: string): Promise<void> {
    return apiClient.invoke<void>('ghostipam_delete_subnet', { id });
  },
  async createVlan(vlan: Partial<IpamVlan>): Promise<void> {
    const raw = vlan as Record<string, unknown>;
    return apiClient.invoke<void>('ghostipam_create_vlan', {
      vlanId: vlan.vid ?? (raw['vlan_id'] as number | undefined) ?? 1,
      name: vlan.name ?? '',
      description: vlan.description ?? null,
      locationId: (raw['location_id'] as string | undefined) ?? null
    });
  },
  async deleteVlan(id: string): Promise<void> {
    return apiClient.invoke<void>('ghostipam_delete_vlan', { id });
  },
  async createIpAddress(ip: Partial<IpamIpAddress>): Promise<void> {
    // The command takes flattened columns, not a nested record.
    return apiClient.invoke<void>('ghostipam_create_ip_address', {
      address: ip.address,
      subnetId: ip.subnet_id,
      hostname: ip.dns_name,
      status: ip.status,
      description: ip.description
    });
  },
  async deleteIpAddress(id: string): Promise<void> {
    return apiClient.invoke<void>('ghostipam_delete_ip_address', { id });
  },
  async findNextAvailableIp(subnetId: string): Promise<{ next_ip: string }> {
    return apiClient.invoke<{ next_ip: string }>('ghostipam_find_next_available_ip', { subnetId }).catch(() => ({ next_ip: '' }));
  },
  async createDevice(device: Partial<IpamDevice>): Promise<void> {
    const raw = device as Record<string, unknown>;
    return apiClient.invoke<void>('ghostipam_create_device', {
      name: device.name ?? '',
      hostname: device.hostname ?? null,
      deviceType: device.device_type ?? null,
      ipAddress: device.primary_ip4 ?? null,
      locationId: (raw['location_id'] as string | undefined) ?? null,
      rackId: (raw['rack_id'] as string | undefined) ?? null,
      description: device.description ?? null
    });
  },
  async deleteDevice(id: string): Promise<void> {
    return apiClient.invoke<void>('ghostipam_delete_device', { id });
  },
  async createRack(rack: Partial<IpamRack>): Promise<void> {
    const raw = rack as Record<string, unknown>;
    return apiClient.invoke<void>('ghostipam_create_rack', {
      name: rack.name ?? '',
      locationId: rack.location_id ?? null,
      units: rack.height ?? (raw['units'] as number | undefined) ?? null,
      description: rack.description ?? null
    });
  },
  async deleteRack(id: string): Promise<void> {
    return apiClient.invoke<void>('ghostipam_delete_rack', { id });
  },
  async createLocation(location: Partial<IpamLocation>): Promise<void> {
    const raw = location as Record<string, unknown>;
    return apiClient.invoke<void>('ghostipam_create_location', {
      name: location.name ?? '',
      parentId: (raw['parent_id'] as string | undefined) ?? null,
      address: (raw['address'] as string | undefined) ?? null,
      description: location.description ?? null
    });
  },
  async deleteLocation(id: string): Promise<void> {
    return apiClient.invoke<void>('ghostipam_delete_location', { id });
  }
};

/**
 * GhostCalc API - Network Calculator
 */
export const ghostcalc = {
  async calculateSubnet(ip: string, cidr: number): Promise<SubnetInfo> {
    // `ghostcalc_subnet` takes a single CIDR string, not a split ip/prefix pair.
    return apiClient.invoke<SubnetInfo>('ghostcalc_subnet', { network: `${ip}/${cidr}` }).catch(() => ({
      network: ip,
      broadcast: '',
      netmask: '',
      wildcard: '',
      first_host: '',
      last_host: '',
      total_hosts: 0,
      usable_hosts: 0,
      cidr: cidr,
      binary_network: '',
      binary_netmask: '',
      ip_class: 'Unknown',
      is_private: false
    }));
  }
};

/**
 * GhostCert API - Certificate Management
 */
export const ghostcert = {
  async getStats(): Promise<CertStats> {
    return apiClient.invoke<CertStats>('ghostcert_get_stats', {}).catch(() => ({
      total_endpoints: 0,
      total_certificates: 0,
      expiring_soon: 0,
      expired: 0,
      self_signed: 0,
      weak_key: 0,
      alerts_count: 0,
      unacknowledged_alerts: 0
    }));
  },
  async getAlerts(): Promise<CertificateAlert[]> {
    return apiClient.invoke<CertificateAlert[]>('ghostcert_get_alerts', {}).catch(() => []);
  },
  async getExpiringCertificates(days: number): Promise<Certificate[]> {
    return apiClient.invoke<Certificate[]>('ghostcert_get_expiring_certificates', { days }).catch(() => []);
  },
  async getEndpoints(): Promise<CertEndpoint[]> {
    return apiClient.invoke<CertEndpoint[]>('ghostcert_get_endpoints', {}).catch(() => []);
  },
  async addEndpoint(endpoint: { hostname: string; port: number; name?: string; description?: string }): Promise<void> {
    return apiClient.invoke<void>('ghostcert_add_endpoint', endpoint);
  },
  async deleteEndpoint(id: string): Promise<void> {
    return apiClient.invoke<void>('ghostcert_delete_endpoint', { id });
  },
  async getCertificates(): Promise<Certificate[]> {
    return apiClient.invoke<Certificate[]>('ghostcert_get_certificates', {}).catch(() => []);
  },
  async quickScan(hostname: string, port: number): Promise<QuickScanResult> {
    return apiClient.invoke<QuickScanResult>('ghostcert_quick_scan', { hostname, port }).catch(() => ({
      hostname,
      port,
      connected: false,
      chain_valid: false,
      certificate: null,
      chain: [],
      chain_issues: [],
      error: 'Backend not implemented'
    }));
  },
  async parseCertificate(pem: string): Promise<Certificate> {
    return apiClient.invoke<Certificate>('ghostcert_parse_certificate', { pemData: pem });
  },
  async importCertificate(pem: string, hostname?: string): Promise<void> {
    return apiClient.invoke<void>('ghostcert_import_certificate', {
      hostname: hostname ?? 'imported',
      pemData: pem
    });
  },
  async analyzeCipher(name: string): Promise<CipherSuiteInfo> {
    return apiClient.invoke<CipherSuiteInfo>('ghostcert_analyze_cipher', { hostname: name }).catch(() => ({
      name,
      protocol: 'Unknown',
      key_exchange: 'Unknown',
      authentication: 'Unknown',
      encryption: 'Unknown',
      encryption_bits: 0,
      mac: 'Unknown',
      strength: 'Unknown',
      is_secure: false,
      weaknesses: ['Analysis not available']
    }));
  },
  async getRecommendedCiphers(): Promise<CipherSuiteInfo[]> {
    return apiClient.invoke<CipherSuiteInfo[]>('ghostcert_get_recommended_ciphers', {}).catch(() => []);
  },
  async acknowledgeAlert(id: string): Promise<void> {
    return apiClient.invoke<void>('ghostcert_acknowledge_alert', { id });
  },
  async scanHost(hostname: string, port: number): Promise<QuickScanResult> {
    return apiClient.invoke<QuickScanResult>('ghostcert_quick_scan', { hostname, port });
  }
};

/**
 * GhostWake API - Wake-on-LAN
 */
export const ghostwake = {
  async getDevices(): Promise<WolDevice[]> {
    return apiClient.invoke<WolDevice[]>('ghostwake_get_devices', {}).catch(() => []);
  },
  async getGroups(): Promise<DeviceGroup[]> {
    return apiClient.invoke<DeviceGroup[]>('ghostwake_get_groups', {}).catch(() => []);
  },
  async getHistory(_limit?: number): Promise<WakeHistoryEntry[]> {
    return apiClient.invoke<WakeHistoryEntry[]>('ghostwake_get_history', {}).catch(() => []);
  },
  async checkAllStatus(): Promise<DeviceOnlineStatus[]> {
    return apiClient.invoke<DeviceOnlineStatus[]>('ghostwake_check_all_status', {}).catch(() => []);
  },
  async addDevice(device: WolDevice): Promise<void> {
    return apiClient.invoke<void>('ghostwake_add_device', {
      name: device.name,
      mac: device.mac_address,
      ip: device.broadcast_address ?? device.ip_address ?? null,
      port: device.port ?? null,
      groupId: device.group_id ?? null
    });
  },
  async updateDevice(id: string, device: WolDevice): Promise<void> {
    return apiClient.invoke<void>('ghostwake_update_device', {
      id,
      name: device.name,
      mac: device.mac_address,
      ip: device.broadcast_address ?? device.ip_address ?? null,
      port: device.port ?? null,
      groupId: device.group_id ?? null
    });
  },
  async deleteDevice(id: string): Promise<void> {
    return apiClient.invoke<void>('ghostwake_delete_device', { id });
  },
  async addGroup(group: DeviceGroup): Promise<void> {
    return apiClient.invoke<void>('ghostwake_add_group', {
      name: group.name,
      description: group.description ?? null
    });
  },
  async deleteGroup(id: string): Promise<void> {
    return apiClient.invoke<void>('ghostwake_delete_group', { id });
  },
  async wakeDevice(deviceId: string): Promise<WakeResult> {
    return apiClient.invoke<WakeResult>('ghostwake_wake_device', { id: deviceId });
  },
  async wakeGroup(groupId: string): Promise<WakeResult[]> {
    return apiClient.invoke<WakeResult[]>('ghostwake_wake_group', { groupId });
  },
  async wakeMac(mac: string, options: { broadcastAddress?: string; port?: number; password?: string }): Promise<WakeResult> {
    return apiClient.invoke<WakeResult>('ghostwake_wake_mac', { mac, ...options });
  },
  async clearHistory(): Promise<void> {
    return apiClient.invoke<void>('ghostwake_clear_history', {});
  }
};

/**
 * GhostVault API - Secrets Management
 */
export const vault = {
  async status(): Promise<VaultSession> {
    return apiClient.invoke<VaultSession>('vault_status', {}).catch(() => ({
      status: 'not_created' as const,
      last_activity: 0
    }));
  },
  async create(password: string): Promise<void> {
    return apiClient.invoke<void>('vault_create', { password });
  },
  async unlock(password: string): Promise<VaultSession> {
    return apiClient.invoke<VaultSession>('vault_unlock', { password });
  },
  async lock(): Promise<void> {
    return apiClient.invoke<void>('vault_lock', {});
  },
  async listSecrets(): Promise<VaultSecretMetadata[]> {
    return apiClient.invoke<VaultSecretMetadata[]>('vault_list_secrets', {}).catch(() => []);
  },
  async getSecret(id: string): Promise<VaultSecretResponse> {
    return apiClient.invoke<VaultSecretResponse>('vault_get_secret', { id });
  },
  async addSecret(secret: Omit<VaultSecretResponse, 'id' | 'created_at' | 'updated_at'>): Promise<void> {
    const raw = secret as unknown as Record<string, unknown>;
    const entry = (raw['entry'] ?? raw) as Partial<VaultSecretEntry>;
    return apiClient.invoke<void>('vault_add_secret', {
      name: entry.name ?? '',
      secretType: entry.secret_type ?? 'password',
      value: secret.value ?? '',
      url: entry.url ?? null,
      username: entry.username ?? null,
      notes: entry.notes ?? null
    });
  },
  async deleteSecret(id: string): Promise<void> {
    return apiClient.invoke<void>('vault_delete_secret', { id });
  },
  async searchSecrets(query: string): Promise<VaultSecretMetadata[]> {
    return apiClient.invoke<VaultSecretMetadata[]>('vault_search_secrets', { query }).catch(() => []);
  },
  async getAuditLog(): Promise<VaultAuditEntry[]> {
    return apiClient.invoke<VaultAuditEntry[]>('vault_get_audit_log', {}).catch(() => []);
  }
};

/**
 * GhostAPI API - API Testing Tool
 */
/**
 * Fold a request's enabled query params into its URL. The backend takes a single
 * fully-formed URL rather than a separate param list.
 */
function buildRequestUrl(request: GhostApiRequest): string {
  const enabled = (request.query_params ?? []).filter((p) => p.enabled && p.key);
  if (enabled.length === 0) return request.url;
  const qs = enabled
    .map((p) => `${encodeURIComponent(p.key)}=${encodeURIComponent(p.value)}`)
    .join('&');
  return request.url.includes('?') ? `${request.url}&${qs}` : `${request.url}?${qs}`;
}

export const ghostapi = {
  async getDefaultRequest(): Promise<GhostApiRequest> {
    return apiClient.invoke<GhostApiRequest>('ghostapi_get_default_request', {}).catch(() => ({
      id: crypto.randomUUID(),
      name: 'New Request',
      method: 'Get' as GhostApiHttpMethod,
      url: '',
      params: [],
      query_params: [],
      headers: [],
      body: null,
      auth: null
    }));
  },
  async sendRequest(request: GhostApiRequest): Promise<GhostApiResponse> {
    const { response } = await ghostapi.executeRequest(request);
    return response;
  },
  async executeRequest(request: GhostApiRequest): Promise<{ response: GhostApiResponse; test_results: GhostApiTestResult[] }> {
    // `ghostapi_execute_request` takes flattened {method, url, headers, body} —
    // not the whole request record. Enabled query params are folded into the URL
    // and disabled headers are dropped, matching the request-builder semantics.
    const url = buildRequestUrl(request);
    const headers = Object.fromEntries(
      (request.headers ?? []).filter((h) => h.enabled && h.key).map((h) => [h.key, h.value])
    );
    return apiClient
      .invoke<{ response: GhostApiResponse; test_results: GhostApiTestResult[] }>(
        'ghostapi_execute_request',
        {
          method: String(request.method ?? 'Get').toUpperCase(),
          url,
          headers,
          body: request.body?.content ?? null
        }
      )
      .catch((err) => ({
        response: {
          status: 0,
          status_text: 'Error',
          headers: {},
          body: err instanceof Error ? err.message : String(err),
          time_ms: 0,
          size_bytes: 0
        },
        test_results: []
      }));
  },
  async getEnvironments(): Promise<GhostApiEnvironment[]> {
    return apiClient.invoke<GhostApiEnvironment[]>('ghostapi_get_environments', {}).catch(() => []);
  },
  async setActiveEnvironment(envId: string | null): Promise<void> {
    return apiClient.invoke<void>('ghostapi_set_active_environment', { environmentId: envId });
  },
  async getHistory(_limit?: number): Promise<GhostApiHistoryEntry[]> {
    return apiClient.invoke<GhostApiHistoryEntry[]>('ghostapi_get_history', {}).catch(() => []);
  },
  async clearHistory(): Promise<void> {
    return apiClient.invoke<void>('ghostapi_clear_history', {});
  },
  async generateCode(request: GhostApiRequest, language: GhostApiCodeLanguage): Promise<string> {
    const res = await apiClient
      .invoke<string | { code?: string }>('ghostapi_generate_code', {
        method: String(request.method ?? 'Get').toUpperCase(),
        url: buildRequestUrl(request),
        headers: (request.headers ?? []).filter((h) => h.enabled && h.key),
        body: request.body?.content ?? null,
        language
      })
      .catch(() => '');
    return typeof res === 'string' ? res : (res?.code ?? '');
  }
};

// =============================================================================
// Combined API Export (for compatibility with GHOSTSHELL-TOOLBOX imports)
// =============================================================================

export const api = {
  ghostdns,
  ghostsnmp,
  ghostprobe,
  ghostmap,
  layers,
  surveyor,
  ghostperf,
  ghostlog,
  ghostauto,
  ghostipam,
  ghostcalc,
  ghostcert,
  ghostwake,
  vault,
  ghostapi
};

export default api;
