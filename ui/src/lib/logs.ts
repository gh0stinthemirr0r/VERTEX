// Logs of a firewall: what their fields are called, and its filter language.

import type { LogEntry, LogKind } from './contract';

export const logKinds: Record<LogKind, string> = {
  traffic: 'Traffic',
  threat: 'Threats',
  url: 'Web addresses',
  wildfire: 'WildFire files',
  decryption: 'Decryption',
  globalProtect: 'GlobalProtect',
  userId: 'User-ID',
  system: 'System',
  config: 'Configuration',
};

const fields: Record<string, string> = {
  receive_time: 'Time',
  time_generated: 'Made at',
  action: 'Action',
  src: 'Source',
  dst: 'Destination',
  sport: 'Source port',
  dport: 'Port',
  natsrc: 'Translated source',
  natdst: 'Translated destination',
  natsport: 'Translated source port',
  natdport: 'Translated port',
  proto: 'Protocol',
  app: 'Application',
  from: 'From zone',
  to: 'To zone',
  rule: 'Rule',
  srcuser: 'User',
  dstuser: 'Destination user',
  bytes: 'Bytes',
  bytes_sent: 'Bytes sent',
  bytes_received: 'Bytes received',
  packets: 'Packets',
  elapsed: 'Seconds',
  session_end_reason: 'Ended by',
  sessionid: 'Session',
  inbound_if: 'In through',
  outbound_if: 'Out through',
  category: 'Category',
  misc: 'Address or file',
  threatid: 'Threat',
  severity: 'Severity',
  direction: 'Direction',
  subtype: 'Kind',
  eventid: 'Event',
  opaque: 'Message',
  admin: 'Administrator',
  client: 'Client',
  cmd: 'Command',
  result: 'Result',
  path: 'Path',
  user: 'User',
  ip: 'Address',
  datasource: 'Learned from',
  public_ip: 'Public address',
  srcregion: 'Region',
  status: 'Status',
  error: 'Error',
  filetype: 'File type',
  sni: 'Server name',
  tls_version: 'TLS version',
  policy_name: 'Decryption rule',
  host: 'Host',
  serial: 'Serial',
  device_name: 'Device',
  vsys: 'Virtual system',
  type: 'Log',
  seqno: 'Entry',
  start: 'Started',
  repeatcnt: 'Repeated',
};
export const logField = (name: string) => fields[name] ?? name.replaceAll('_', ' ');

/** Names in the filter language, where they are not those of the record. */
const terms: Record<string, [name: string, by: string]> = {
  src: ['addr.src', 'in'],
  dst: ['addr.dst', 'in'],
  ip: ['ip', 'in'],
  sport: ['port.src', 'eq'],
  dport: ['port.dst', 'eq'],
  from: ['zone.src', 'eq'],
  to: ['zone.dst', 'eq'],
  srcuser: ['user.src', 'eq'],
  dstuser: ['user.dst', 'eq'],
};

/** One condition, or its opposite, such as `( addr.src in 10.1.1.1 )`. */
export function condition(field: string, value: string, not = false): string {
  const [name, by] = terms[field] ?? [field, 'eq'];
  const plain = /^[\w.:/-]+$/.test(value) ? value : `'${value.replaceAll("'", '')}'`;
  if (by === 'in') return `( ${name} ${not ? 'notin' : 'in'} ${plain} )`;
  return `( ${name} ${not ? 'neq' : 'eq'} ${plain} )`;
}

export const both = (filter: string, more: string) => (filter.trim() ? `${filter.trim()} and ${more}` : more);

export const field = (e: LogEntry, name: string) => e.find(([k]) => k === name)?.[1] ?? '';

/** Fields that make a useful condition. */
export const useful = [
  'src',
  'dst',
  'dport',
  'app',
  'rule',
  'action',
  'srcuser',
  'from',
  'to',
  'threatid',
  'severity',
  'subtype',
  'eventid',
  'admin',
  'session_end_reason',
];

/** What an entry says, in one line. Empty when its fields do not tell. */
export function inShort(kind: string, e: LogEntry): string {
  const f = (name: string) => field(e, name);
  const port = f('dport') && f('dport') !== '0' ? `:${f('dport')}` : '';
  const flow = f('src') && f('dst') ? `${f('src')} → ${f('dst')}${port} ${f('app')}`.trim() : '';
  const list = (...parts: string[]) => parts.filter(Boolean).join(', ');
  switch (kind.toLowerCase()) {
    case 'traffic':
      return list(
        flow,
        `${f('action')}${f('rule') ? ` by ${f('rule')}` : ''}`,
        f('session_end_reason') && `ended by ${f('session_end_reason')}`,
      );
    case 'threat':
    case 'url':
    case 'wildfire':
      return list(f('misc') || f('threatid'), flow, f('action'));
    case 'decryption':
      return list(f('sni'), flow, f('error'));
    case 'system':
      return f('opaque') || f('eventid');
    case 'config':
      return list(`${f('admin')} ${f('cmd')}`.trim(), f('path'), f('result'));
    case 'userid':
    case 'user-id':
      return list(`${f('user')} at ${f('ip')}`, f('datasource'));
    case 'globalprotect':
      return list(f('srcuser'), f('eventid'), f('public_ip'), f('status'));
    default:
      return '';
  }
}
