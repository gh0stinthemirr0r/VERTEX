// What measurements and states are called, and how they are written.

import type { Evidence } from './contract';
import { bitrate, count, decimal, sentence, words, type Tone } from './format';

const known: Record<string, string> = {
  sessions: 'Sessions',
  'sessions.new': 'New sessions each second',
  'sessions.percent': 'Session table in use',
  packets: 'Packets each second',
  traffic: 'Throughput',
  'cpu.data': 'Data plane',
  'cpu.data.max': 'Busiest core',
  'cpu.data.min': 'Idlest core',
  'cpu.management': 'Management plane',
  buffers: 'Packet buffers',
  descriptors: 'Packet descriptors',
  memory: 'Management memory',
  swap: 'Swap',
  'users.remote': 'Remote users',
  'users.known': 'Known users',
  'ha.state': 'Role in the pair',
  'ha.peer': 'Role of the other half',
  'ha.sync': 'Configuration of the pair',
  version: 'PAN-OS release',
  reachable: 'Answers',
};
const kinds: Record<string, (of: string) => string> = {
  drops: (of) => `Dropped, ${of}`,
  'interface.in': (of) => `Received on ${of}`,
  'interface.out': (of) => `Sent on ${of}`,
  'interface.errors': (of) => `Errors on ${of}`,
  'interface.drops': (of) => `Dropped on ${of}`,
  'bgp.routes': (of) => `Routes from ${of}`,
  logdisk: (of) => `Log disk ${of}`,
  disk: (of) => `Disk ${of}`,
  interface: (of) => `Interface ${of}`,
  'ha.link': (of) => `Pair link ${of}`,
  bgp: (of) => `BGP with ${of}`,
  ospf: (of) => `OSPF with ${of}`,
  tunnel: (of) => `Tunnel ${of}`,
  agent: (of) => `User-ID agent ${of}`,
  panorama: (of) => `Panorama ${of}`,
  alarm: (of) => `Hardware ${of}`,
};

/** `interface.in:ethernet1/1` as `Received on ethernet1/1`. */
export function metricName(id: string): string {
  const at = id.indexOf(':');
  if (at < 0) return known[id] ?? sentence(words(id.replaceAll('.', ' ')));
  const of = id.slice(at + 1);
  return kinds[id.slice(0, at)]?.(of) ?? of;
}

/** Why an alert was raised, such as `Errors on ethernet1/2: 38/s, above 1/s`. */
export const seen = (e: Evidence): string => `${metricName(e.subject)}: ${e.text}`;

/** Writes a value of a metric with its unit. */
export function metricSay(id: string): (v: number) => string {
  const kind = id.split(':')[0] ?? '';
  if (kind === 'traffic' || kind === 'interface.in' || kind === 'interface.out')
    return (v) => bitrate(v / 1000);
  if (/^(cpu|buffers|descriptors|memory|swap|sessions\.percent|disk|logdisk)/.test(kind))
    return (v) => `${decimal(v, v < 10 ? 1 : 0)}%`;
  if (/^(drops|interface\.(errors|drops))$/.test(kind)) return (v) => `${decimal(v, v < 10 ? 1 : 0)}/s`;
  return (v) => (v < 10 && !Number.isInteger(v) ? decimal(v) : count(v));
}

const fine =
  /^(up|yes|connected|established|full|2way|active|passive|active-primary|active-secondary|synchronized|ok|complete)$/i;
const broken =
  /^no$|down|gone|not |alarm|init|idle|suspended|non-functional|tentative|not-|unknown|inactive/i;

/** Whether a state is as it should be. */
export const stateTone = (value: string): Tone =>
  fine.test(value) ? 'good' : broken.test(value) ? 'bad' : 'plain';
