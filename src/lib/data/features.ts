// Feature registry for all CNTRL features organized by platform
import type { Platform } from '$lib/types/platform';
import { PLATFORM_PA_CNTRL, PLATFORM_ISE_CNTRL, PLATFORM_CATALYST_CNTRL, PLATFORM_MIST_CNTRL, PLATFORM_CNTRL_OMNI, PLATFORM_AARON_CNTRL } from '$lib/types/platform';
import {
  LayoutDashboard, Database, ShieldCheck, FileText, BarChart3, Zap, AlertTriangle, Globe,
  Activity, Map, GitBranch, Layers, Shield, LifeBuoy, Network, TrendingUp, Users, RefreshCw, Package, Building2, Search
} from 'lucide-svelte';

export interface Feature {
  id: string;
  label: string;
  description: string;
  href: string;
  platform: Platform;
  icon: any; // Lucide icon component
}

// PA-CNTRL Features
export const PA_CNTRL_FEATURES: Feature[] = [
  {
    id: 'panorama-dashboard',
    label: 'Panorama Dashboard',
    description: 'Panorama device dashboard',
    href: '/inventory',
    platform: PLATFORM_PA_CNTRL,
    icon: Database
  },
  {
    id: 'panorama-inventory',
    label: 'Panorama Inventory',
    description: 'Panorama device inventory',
    href: '/panorama-inventory',
    platform: PLATFORM_PA_CNTRL,
    icon: Database
  },
  {
    id: 'policy-hygiene',
    label: 'Policy Hygiene',
    description: 'Policy analysis & cleanup',
    href: '/hygiene',
    platform: PLATFORM_PA_CNTRL,
    icon: ShieldCheck
  },
  {
    id: 'policy-browser',
    label: 'Policy Browser',
    description: 'Browse security rules',
    href: '/policy-browser',
    platform: PLATFORM_PA_CNTRL,
    icon: FileText
  },
  {
    id: 'policy-density',
    label: 'Policy Density',
    description: 'Policy density analysis',
    href: '/policy-density',
    platform: PLATFORM_PA_CNTRL,
    icon: BarChart3
  },
  {
    id: 'policy-forge',
    label: 'Policy Forge',
    description: 'Policy creation tool',
    href: '/policy-forge',
    platform: PLATFORM_PA_CNTRL,
    icon: Zap
  },
  {
    id: 'blastradius',
    label: 'Blast Radius',
    description: 'Impact analysis',
    href: '/blastradius',
    platform: PLATFORM_PA_CNTRL,
    icon: AlertTriangle
  },
  {
    id: 'dominion',
    label: 'Dominion',
    description: 'Policy domain analysis',
    href: '/dominion',
    platform: PLATFORM_PA_CNTRL,
    icon: Globe
  },
  {
    id: 'health-monitor',
    label: 'Health Monitor',
    description: 'Device health monitoring',
    href: '/health-monitor',
    platform: PLATFORM_PA_CNTRL,
    icon: Activity
  },
  {
    id: 'hitmap-360',
    label: 'Hitmap 360',
    description: 'Policy hit analysis',
    href: '/hitmap-360',
    platform: PLATFORM_PA_CNTRL,
    icon: Map
  },
  {
    id: 'panorama-timewarp',
    label: 'Panorama Timewarp',
    description: 'Configuration history',
    href: '/panorama-timewarp',
    platform: PLATFORM_PA_CNTRL,
    icon: GitBranch
  },
  {
    id: 'panos-lifecycle-manager',
    label: 'PAN-OS Lifecycle',
    description: 'Lifecycle management',
    href: '/panos-lifecycle-manager',
    platform: PLATFORM_PA_CNTRL,
    icon: Layers
  },
  {
    id: 'route-sentry',
    label: 'Route Sentry',
    description: 'Route security analysis',
    href: '/route-sentry',
    platform: PLATFORM_PA_CNTRL,
    icon: Shield
  },
  {
    id: 'session-oracle',
    label: 'Session Oracle',
    description: 'Session analysis',
    href: '/session-oracle',
    platform: PLATFORM_PA_CNTRL,
    icon: Activity
  },
  {
    id: 'syslog',
    label: 'Syslog',
    description: 'Log viewer',
    href: '/syslog',
    platform: PLATFORM_PA_CNTRL,
    icon: FileText
  },
  {
    id: 'logr',
    label: 'Logr',
    description: 'Traffic analysis and rule optimization',
    href: '/logr',
    platform: PLATFORM_PA_CNTRL,
    icon: Activity
  },
  {
    id: 'troubleshoot',
    label: 'Policy Enumeration',
    description: 'Policy enumeration tools',
    href: '/troubleshoot',
    platform: PLATFORM_PA_CNTRL,
    icon: LifeBuoy
  },
  {
    id: 'request-engine',
    label: 'Request Engine',
    description: 'Firewall request processor',
    href: '/request-engine',
    platform: PLATFORM_PA_CNTRL,
    icon: Zap
  }
];

// ISE-CNTRL Features
export const CISCO_CNTRL_FEATURES: Feature[] = [
  {
    id: 'topology',
    label: 'Topology',
    description: 'Network topology graph',
    href: '/topology',
    platform: PLATFORM_ISE_CNTRL,
    icon: Network
  },
  {
    id: 'sentinel',
    label: 'Sentinel',
    description: 'Real-time endpoint state',
    href: '/sentinel',
    platform: PLATFORM_ISE_CNTRL,
    icon: Shield
  },
  {
    id: 'trust',
    label: 'Trust Index',
    description: 'Identity trust scoring',
    href: '/trust',
    platform: PLATFORM_ISE_CNTRL,
    icon: ShieldCheck
  },
  {
    id: 'baseline',
    label: 'Baseline',
    description: 'Behavior baseline analysis',
    href: '/baseline',
    platform: PLATFORM_ISE_CNTRL,
    icon: Database
  },
  {
    id: 'drift',
    label: 'Drift Analyzer',
    description: 'Policy drift detection',
    href: '/drift',
    platform: PLATFORM_ISE_CNTRL,
    icon: TrendingUp
  },
  {
    id: 'iseguard',
    label: 'ISE Guard',
    description: 'ISE security monitoring',
    href: '/iseguard',
    platform: PLATFORM_ISE_CNTRL,
    icon: Shield
  },
  {
    id: 'certsentinel',
    label: 'Cert Sentinel',
    description: 'Certificate monitoring',
    href: '/certsentinel',
    platform: PLATFORM_ISE_CNTRL,
    icon: ShieldCheck
  },
  {
    id: 'threatsignal',
    label: 'Threat Signal',
    description: 'Threat detection',
    href: '/threatsignal',
    platform: PLATFORM_ISE_CNTRL,
    icon: AlertTriangle
  },
  {
    id: 'profiler',
    label: 'Profiler',
    description: 'Endpoint profiling',
    href: '/profiler',
    platform: PLATFORM_ISE_CNTRL,
    icon: Users
  },
  {
    id: 'metrics',
    label: 'Metrics Hub',
    description: 'Performance metrics',
    href: '/metrics',
    platform: PLATFORM_ISE_CNTRL,
    icon: BarChart3
  },
  {
    id: 'simulator',
    label: 'Simulator',
    description: 'Policy simulation',
    href: '/simulator',
    platform: PLATFORM_ISE_CNTRL,
    icon: Zap
  },
  {
    id: 'timeline',
    label: 'Timeline',
    description: 'Auth flow timeline',
    href: '/timeline',
    platform: PLATFORM_ISE_CNTRL,
    icon: Activity
  },
  {
    id: 'trustsec',
    label: 'TrustSec',
    description: 'TrustSec analysis',
    href: '/trustsec',
    platform: PLATFORM_ISE_CNTRL,
    icon: Shield
  },
  {
    id: 'consolidator',
    label: 'Consolidator',
    description: 'Analyze and consolidate ISE authorization policies, especially for wired MAB groups',
    href: '/consolidator',
    platform: PLATFORM_ISE_CNTRL,
    icon: Layers
  }
];

// Mist-CNTRL Features
export const MIST_CNTRL_FEATURES: Feature[] = [
  {
    id: 'ap-atlas',
    label: 'AP Atlas',
    description: 'Access Point inventory & lifecycle',
    href: '/ap-atlas',
    platform: PLATFORM_MIST_CNTRL,
    icon: Database
  },
  {
    id: 'ap-overwatch',
    label: 'AP Overwatch',
    description: 'AP monitoring & health',
    href: '/ap-overwatch',
    platform: PLATFORM_MIST_CNTRL,
    icon: Activity
  },
  {
    id: 'ap-rescue',
    label: 'AP Rescue',
    description: 'AP troubleshooting',
    href: '/ap-rescue',
    platform: PLATFORM_MIST_CNTRL,
    icon: LifeBuoy
  },
  {
    id: 'auth-lense',
    label: 'Auth Lense',
    description: 'Authentication analysis',
    href: '/auth-lense',
    platform: PLATFORM_MIST_CNTRL,
    icon: Shield
  },
  {
    id: 'client-fingerprinter',
    label: 'Client Fingerprinter',
    description: 'Client identification',
    href: '/client-fingerprinter',
    platform: PLATFORM_MIST_CNTRL,
    icon: Users
  },
  {
    id: 'client-ghost',
    label: 'Client Ghost',
    description: 'Client tracking',
    href: '/client-ghost',
    platform: PLATFORM_MIST_CNTRL,
    icon: Zap
  },
  {
    id: 'firmware-vault',
    label: 'Firmware Vault',
    description: 'Firmware management',
    href: '/firmware-vault',
    platform: PLATFORM_MIST_CNTRL,
    icon: FileText
  },
  {
    id: 'flowwatch',
    label: 'Flowwatch',
    description: 'Traffic flow monitoring',
    href: '/flowwatch',
    platform: PLATFORM_MIST_CNTRL,
    icon: Activity
  },
  {
    id: 'mapr-mist',
    label: 'Mapr Mist',
    description: 'Site mapping',
    href: '/mapr-mist',
    platform: PLATFORM_MIST_CNTRL,
    icon: Map
  },
  {
    id: 'mist-replay',
    label: 'Mist Replay',
    description: 'Event replay',
    href: '/mist-replay',
    platform: PLATFORM_MIST_CNTRL,
    icon: RefreshCw
  },
  {
    id: 'packet-oracle',
    label: 'Packet Oracle',
    description: 'Packet analysis',
    href: '/packet-oracle',
    platform: PLATFORM_MIST_CNTRL,
    icon: Network
  },
  {
    id: 'pathfinder',
    label: 'Pathfinder',
    description: 'Path analysis',
    href: '/pathfinder',
    platform: PLATFORM_MIST_CNTRL,
    icon: GitBranch
  },
  {
    id: 'policy-rover',
    label: 'Policy Rover',
    description: 'Policy exploration',
    href: '/policy-rover',
    platform: PLATFORM_MIST_CNTRL,
    icon: ShieldCheck
  },
  {
    id: 'rf-pulse',
    label: 'RF Pulse',
    description: 'RF monitoring',
    href: '/rf-pulse',
    platform: PLATFORM_MIST_CNTRL,
    icon: Activity
  },
  {
    id: 'roamtrace',
    label: 'Roamtrace',
    description: 'Roaming analysis',
    href: '/roamtrace',
    platform: PLATFORM_MIST_CNTRL,
    icon: TrendingUp
  },
  {
    id: 'sentry-insight',
    label: 'Sentry Insight',
    description: 'Security insights',
    href: '/sentry-insight',
    platform: PLATFORM_MIST_CNTRL,
    icon: Shield
  },
  {
    id: 'site-forge',
    label: 'Site Forge',
    description: 'Site management',
    href: '/site-forge',
    platform: PLATFORM_MIST_CNTRL,
    icon: Globe
  },
  {
    id: 'threat-perimeter',
    label: 'Threat Perimeter',
    description: 'Threat detection',
    href: '/threat-perimeter',
    platform: PLATFORM_MIST_CNTRL,
    icon: AlertTriangle
  },
  {
    id: 'vistax',
    label: 'Vistax',
    description: 'Visual analytics',
    href: '/vistax',
    platform: PLATFORM_MIST_CNTRL,
    icon: BarChart3
  },
  {
    id: 'wxlan-diver',
    label: 'WxLAN Diver',
    description: 'WLAN analysis',
    href: '/wxlan-diver',
    platform: PLATFORM_MIST_CNTRL,
    icon: Network
  }
];

// CNTRL-OMNI Features
export const CNTRL_OMNI_FEATURES: Feature[] = [
  {
    id: 'healthboard',
    label: 'Healthboard',
    description: 'Unified health dashboard',
    href: '/healthboard',
    platform: PLATFORM_CNTRL_OMNI,
    icon: Activity
  },
  {
    id: 'identity',
    label: 'Identity',
    description: 'Cross-platform identity lookup',
    href: '/identity',
    platform: PLATFORM_CNTRL_OMNI,
    icon: Users
  },
  {
    id: 'omni-topology',
    label: 'Topology',
    description: 'Unified network topology',
    href: '/topology',
    platform: PLATFORM_CNTRL_OMNI,
    icon: Network
  },
  {
    id: 'path',
    label: 'Path',
    description: 'Path analysis',
    href: '/path',
    platform: PLATFORM_CNTRL_OMNI,
    icon: GitBranch
  },
  {
    id: 'posture',
    label: 'Posture',
    description: 'Endpoint posture assessment',
    href: '/posture',
    platform: PLATFORM_CNTRL_OMNI,
    icon: ShieldCheck
  },
  {
    id: 'compliance',
    label: 'Compliance',
    description: 'Compliance reporting',
    href: '/compliance',
    platform: PLATFORM_CNTRL_OMNI,
    icon: Shield
  },
  {
    id: 'incidents',
    label: 'Incidents',
    description: 'Security incident management',
    href: '/incidents',
    platform: PLATFORM_CNTRL_OMNI,
    icon: AlertTriangle
  },
  {
    id: 'quarantine',
    label: 'Quarantine',
    description: 'Endpoint quarantine management',
    href: '/quarantine',
    platform: PLATFORM_CNTRL_OMNI,
    icon: Shield
  },
  {
    id: 'access-auditor',
    label: 'Access Auditor',
    description: 'Cross-platform access auditing',
    href: '/access-auditor',
    platform: PLATFORM_CNTRL_OMNI,
    icon: ShieldCheck
  },
  {
    id: 'change-replay',
    label: 'Change Replay',
    description: 'Configuration change analysis',
    href: '/change-replay',
    platform: PLATFORM_CNTRL_OMNI,
    icon: RefreshCw
  },
  {
    id: 'zone-mapr',
    label: 'Zone Mapr',
    description: 'IP address to zone/VLAN/datacenter lookup',
    href: '/zone-mapr',
    platform: PLATFORM_CNTRL_OMNI,
    icon: Map
  }
];

// Catalyst-CNTRL features
export const CATALYST_CNTRL_FEATURES: Feature[] = [
  {
    id: 'fabric-atlas',
    label: 'FABRIC-ATLAS',
    description: 'Global topology + health of Catalyst fabric',
    href: '/fabric-atlas',
    platform: PLATFORM_CATALYST_CNTRL,
    icon: Network
  },
  {
    id: 'pathscope',
    label: 'PATHSCOPE',
    description: 'Deep path tracing with historical replay & richer visualization',
    href: '/pathscope',
    platform: PLATFORM_CATALYST_CNTRL,
    icon: GitBranch
  },
  {
    id: 'issue-oracle',
    label: 'ISSUE-ORACLE',
    description: 'Smart aggregator for Catalyst Center Issues & Assurance events',
    href: '/issue-oracle',
    platform: PLATFORM_CATALYST_CNTRL,
    icon: AlertTriangle
  },
  {
    id: 'swim-constellation',
    label: 'SWIM-CONSTELLATION',
    description: 'Image compliance + upgrade orchestrator for Catalyst Center SWIM',
    href: '/swim-constellation',
    platform: PLATFORM_CATALYST_CNTRL,
    icon: Package
  },
  {
    id: 'site-foundry',
    label: 'Site Foundry',
    description: 'Blueprint-driven site creation and device onboarding',
    href: '/site-foundry',
    platform: PLATFORM_CATALYST_CNTRL,
    icon: Building2
  },
  {
    id: 'client-pulse',
    label: 'CLIENT-PULSE',
    description: 'Client experience analytics across wired and wireless',
    href: '/client-pulse',
    platform: PLATFORM_CATALYST_CNTRL,
    icon: Activity
  },
  {
    id: 'auto-remediate',
    label: 'Auto Remediate',
    description: 'Event-triggered automations driven by Catalyst Center notifications',
    href: '/auto-remediate',
    platform: PLATFORM_CATALYST_CNTRL,
    icon: Zap
  },
  {
    id: 'exception-report',
    label: 'Exception Report',
    description: 'Analyze Catalyst Center infrastructure for configuration exceptions',
    href: '/exceptions',
    platform: PLATFORM_CATALYST_CNTRL,
    icon: FileText
  },
  {
    id: 'config-analysis',
    label: 'Config Analysis',
    description: 'SSH-based configuration checking for Catalyst switches',
    href: '/config-analysis',
    platform: PLATFORM_CATALYST_CNTRL,
    icon: Search
  },
  {
    id: 'port-analysis',
    label: 'Port Analysis',
    description: 'Comprehensive switch port analysis via SSH - identify unused ports, trunks, L3 interfaces, and more',
    href: '/port-analysis',
    platform: PLATFORM_CATALYST_CNTRL,
    icon: Network
  }
];

// Aaron-CNTRL Features
export const AARON_CNTRL_FEATURES: Feature[] = [
  {
    id: 'healthwatch',
    label: 'Healthwatch',
    description: 'Firewall traffic analysis and rule optimization',
    href: '/healthwatch',
    platform: PLATFORM_AARON_CNTRL,
    icon: Activity
  }
];

// All features organized by platform
export const ALL_FEATURES: Record<Platform, Feature[]> = {
  [PLATFORM_PA_CNTRL]: PA_CNTRL_FEATURES,
  [PLATFORM_ISE_CNTRL]: CISCO_CNTRL_FEATURES,
  [PLATFORM_CATALYST_CNTRL]: CATALYST_CNTRL_FEATURES,
  [PLATFORM_MIST_CNTRL]: MIST_CNTRL_FEATURES,
  [PLATFORM_CNTRL_OMNI]: CNTRL_OMNI_FEATURES,
  [PLATFORM_AARON_CNTRL]: AARON_CNTRL_FEATURES
};

// Get all features as a flat array
export function getAllFeatures(): Feature[] {
  return Object.values(ALL_FEATURES).flat();
}

// Get features by platform
export function getFeaturesByPlatform(platform: Platform): Feature[] {
  return ALL_FEATURES[platform] || [];
}

// Find feature by ID
export function findFeatureById(featureId: string): Feature | undefined {
  return getAllFeatures().find(f => f.id === featureId);
}

