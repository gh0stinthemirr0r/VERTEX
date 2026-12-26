// The workspaces, in the order of a day's work: understand, change, run.

import type { Component } from 'svelte';
import Activity from '@lucide/svelte/icons/activity';
import Briefcase from '@lucide/svelte/icons/briefcase';
import GitCompare from '@lucide/svelte/icons/git-compare';
import LayoutDashboard from '@lucide/svelte/icons/layout-dashboard';
import Network from '@lucide/svelte/icons/network';
import Plug from '@lucide/svelte/icons/plug';
import Route from '@lucide/svelte/icons/route';
import ScrollText from '@lucide/svelte/icons/scroll-text';
import Server from '@lucide/svelte/icons/server';
import Settings from '@lucide/svelte/icons/settings';
import ShieldCheck from '@lucide/svelte/icons/shield-check';
import SquareTerminal from '@lucide/svelte/icons/square-terminal';
import Stethoscope from '@lucide/svelte/icons/stethoscope';
import Wrench from '@lucide/svelte/icons/wrench';

export interface Place {
  id: string;
  name: string;
  about: string;
  icon: Component<{ size?: number | string }>;
  parts?: { id: string; name: string; about?: string }[];
}

export interface Group {
  name: string;
  places: Place[];
}

export const groups: Group[] = [
  {
    name: '',
    places: [{ id: 'overview', name: 'Overview', about: 'What needs attention', icon: LayoutDashboard }],
  },
  {
    name: 'Policy',
    places: [
      {
        id: 'policy',
        name: 'Policy',
        about: 'Rules, objects and what they mean',
        icon: ScrollText,
        parts: [
          { id: '', name: 'Rules' },
          { id: 'other', name: 'NAT and other rules' },
          { id: 'objects', name: 'Objects' },
          { id: 'zones', name: 'Zones', about: 'What may pass between zones' },
          { id: 'exposure', name: 'Exposure', about: 'What can be reached from outside' },
          { id: 'ask', name: 'Who reaches what', about: 'Ask about any traffic' },
        ],
      },
      { id: 'trace', name: 'Trace', about: 'Follow a session', icon: Route },
      { id: 'audit', name: 'Audit', about: 'Good practice', icon: ShieldCheck },
      {
        id: 'change',
        name: 'Change',
        about: 'Compare, request, clean up',
        icon: GitCompare,
        parts: [
          { id: '', name: 'Compare', about: 'Two configurations, and what the difference means' },
          { id: 'request', name: 'Request access', about: 'Work out the rule somebody needs' },
          { id: 'cleanup', name: 'Clean up', about: 'Rules and objects that can go' },
          { id: 'guards', name: 'Guardrails', about: 'Statements that must stay true' },
          { id: 'kept', name: 'Before and after', about: 'The state of devices around maintenance' },
        ],
      },
    ],
  },
  {
    name: 'Operation',
    places: [
      { id: 'fleet', name: 'Fleet', about: 'Every device and its health', icon: Server },
      {
        id: 'network',
        name: 'Network',
        about: 'Routing, tunnels, addresses and users',
        icon: Network,
        parts: [
          { id: '', name: 'Map' },
          { id: 'routes', name: 'Routes' },
          { id: 'bgp', name: 'BGP' },
          { id: 'ospf', name: 'OSPF' },
          { id: 'tunnels', name: 'Tunnels' },
          { id: 'addresses', name: 'Addresses' },
          { id: 'users', name: 'Users' },
        ],
      },
      {
        id: 'observe',
        name: 'Observe',
        about: 'Live measurements, alerts and logs',
        icon: Activity,
        parts: [
          { id: '', name: 'Live' },
          { id: 'alerts', name: 'Alerts' },
          { id: 'logs', name: 'Logs' },
          { id: 'sessions', name: 'Sessions' },
          { id: 'syslog', name: 'Syslog' },
        ],
      },
      {
        id: 'diagnose',
        name: 'Diagnose',
        about: 'Find out what is wrong',
        icon: Stethoscope,
        parts: [
          { id: '', name: 'Procedures' },
          { id: 'commands', name: 'Commands' },
          { id: 'bundles', name: 'Tech-support files' },
          { id: 'captures', name: 'Captures' },
          { id: 'counters', name: 'Counters' },
        ],
      },
    ],
  },
  {
    name: 'Work',
    places: [
      {
        id: 'terminal',
        name: 'Terminal',
        about: 'Consoles and files',
        icon: SquareTerminal,
        parts: [
          { id: '', name: 'Consoles' },
          { id: 'files', name: 'Files' },
          { id: 'dropbox', name: 'Drop box' },
        ],
      },
      {
        id: 'toolkit',
        name: 'Toolkit',
        about: 'Addresses, DNS, certificates and more',
        icon: Wrench,
        parts: [
          { id: '', name: 'Networks' },
          { id: 'dns', name: 'DNS' },
          { id: 'reach', name: 'Reachability' },
          { id: 'certificates', name: 'Certificates' },
          { id: 'snmp', name: 'SNMP' },
          { id: 'encode', name: 'Encoding' },
          { id: 'api', name: 'API' },
        ],
      },
      { id: 'cases', name: 'Cases', about: 'Investigations worth keeping', icon: Briefcase },
    ],
  },
];

export const last: Place[] = [
  { id: 'connections', name: 'Connections', about: 'Devices, files and the lab', icon: Plug },
  {
    id: 'settings',
    name: 'Settings',
    about: 'Window, security and data',
    icon: Settings,
    parts: [
      { id: '', name: 'Window' },
      { id: 'monitoring', name: 'Monitoring' },
      { id: 'security', name: 'Security', about: 'Vault and known hosts' },
      { id: 'log', name: 'Activity log', about: 'What was done with VERTEX' },
      { id: 'data', name: 'Data and version' },
    ],
  },
];

export const places = [...groups.flatMap((g) => g.places), ...last];
