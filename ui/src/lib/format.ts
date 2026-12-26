// Numbers, times and names as people read them.

import type {
  Action,
  AlertSeverity,
  EffectChange,
  Grade,
  GuardState,
  JobShare,
  Names,
  Outcome,
  Packet,
  PolicyKind,
  RuleRef,
  RuleRow,
  Section,
  Severity,
  TargetRef,
  Verdict,
} from './contract';

export type Tone = 'plain' | 'good' | 'note' | 'warn' | 'bad';

const whole = new Intl.NumberFormat('en', { maximumFractionDigits: 0 });
const short = new Intl.NumberFormat('en', { notation: 'compact', maximumFractionDigits: 1 });

export const count = (n: number) => whole.format(n);

/** 12,900 as `12.9K`. */
export const compact = (n: number) => (Math.abs(n) < 10_000 ? whole.format(n) : short.format(n));

export function decimal(n: number, digits = 1): string {
  return n.toLocaleString('en', { maximumFractionDigits: digits });
}

export const plural = (n: number, one: string, many = `${one}s`) => `${count(n)} ${n === 1 ? one : many}`;

/** The first of several texts in a line, and how many more there are. */
export const firstOf = (all: string[], most: number, between = ', ') =>
  all.slice(0, most).join(between) +
  (all.length > most ? `${between}and ${count(all.length - most)} more` : '');

export function bytes(n: number): string {
  if (n < 1000) return `${count(n)} B`;
  const units = ['kB', 'MB', 'GB', 'TB'];
  let i = -1;
  let v = n;
  while (v >= 1000 && i < units.length - 1) {
    v /= 1000;
    i++;
  }
  return `${v < 10 ? v.toFixed(1) : Math.round(v)} ${units[i]}`;
}

/** Kilobits per second in a unit that fits. */
export function bitrate(kilobits: number): string {
  if (kilobits < 1000) return `${Math.round(kilobits)} kbit/s`;
  if (kilobits < 1_000_000) return `${decimal(kilobits / 1000)} Mbit/s`;
  return `${decimal(kilobits / 1_000_000, 2)} Gbit/s`;
}

export function duration(seconds: number): string {
  const s = Math.max(0, Math.round(seconds));
  if (s < 60) return `${s} s`;
  if (s < 3600) return `${Math.floor(s / 60)} min`;
  if (s < 86_400) {
    const m = Math.floor((s % 3600) / 60);
    return `${Math.floor(s / 3600)} h${m ? ` ${m} min` : ''}`;
  }
  const h = Math.floor((s % 86_400) / 3600);
  const d = Math.floor(s / 86_400);
  return `${plural(d, 'day')}${d < 10 && h ? ` ${h} h` : ''}`;
}

const time = new Intl.DateTimeFormat('en-GB', { hour: '2-digit', minute: '2-digit', second: '2-digit' });
const minute = new Intl.DateTimeFormat('en-GB', { hour: '2-digit', minute: '2-digit' });
const day = new Intl.DateTimeFormat('en-GB', { day: 'numeric', month: 'short', year: 'numeric' });
const shortDay = new Intl.DateTimeFormat('en-GB', { day: 'numeric', month: 'short' });

export const clock = (at: number) => time.format(at);

/** Marks on a line of time, as fine as the steps between them. */
export function ticks(all: number[]): string[] {
  const step = (all[1] ?? 0) - (all[0] ?? 0);
  if (step >= 86_400_000) return all.map((t) => shortDay.format(t));
  const form = step && step < 60_000 ? time : minute;
  // The day stands where a new one begins.
  return all.map((t, i) => {
    const fresh = i > 0 && new Date(t).getDate() !== new Date(all[i - 1] ?? t).getDate();
    return fresh ? shortDay.format(t) : form.format(t);
  });
}
export const date = (at: number) => day.format(at);
/** When a day such as 2027-05-03 begins here. Without a time it would be the day in Greenwich. */
export const dayStart = (text: string) => new Date(`${text}T00:00`).getTime();
/** Today, as 2027-05-03. */
export const today = () => new Date().toLocaleDateString('sv');
export const moment = (at: number) => `${day.format(at)}, ${minute.format(at)}`;
/** To the second and in an order that sorts, for files: 2027-05-03 14:02:09. */
export const stamp = (at: number) => new Date(at).toLocaleString('sv');

/** The time for today, the day for everything older. */
export function when(at: number): string {
  const now = new Date();
  const then = new Date(at);
  if (now.toDateString() === then.toDateString()) return minute.format(at);
  if (now.getFullYear() === then.getFullYear()) return `${shortDay.format(at)}, ${minute.format(at)}`;
  return day.format(at);
}

/** `5 min ago` */
export function ago(at: number, now = Date.now()): string {
  const s = (now - at) / 1000;
  if (s < 45) return 'just now';
  // Counted in full ones, as a duration next to it is.
  if (s < 5400) return `${Math.max(1, Math.floor(s / 60))} min ago`;
  if (s < 129_600) return `${Math.floor(s / 3600)} h ago`;
  return `${plural(Math.floor(s / 86_400), 'day')} ago`;
}

/** The first of a list, and how many more there are. */
export function names(n: Names, none = 'any'): string {
  if (n.count === 0) return none;
  const rest = n.count - n.first.length;
  return n.first.join(', ') + (rest > 0 ? `, +${rest}` : '');
}

/** Whether a list takes in everything. */
export const isAny = (n: Names) => n.count === 0 || (n.count === 1 && n.first[0] === 'any');

/** What a rule is limited to besides zones, addresses, applications and ports.
 *  These columns are usually hidden, so it would look as if it were for all. */
export const limitsOf = (r: Pick<RuleRow, 'users' | 'categories' | 'onlyIf'>) =>
  [
    isAny(r.users) ? '' : `users ${names(r.users)}`,
    isAny(r.categories) ? '' : `URL categories ${names(r.categories)}`,
    ...r.onlyIf,
  ]
    .filter(Boolean)
    .join('; ');

/** Where a rule is, as an address of this program names it. */
export const ruleKey = (at: RuleRef) => `${at.scope}.${at.section}.${at.index}`;

export function ruleAt(key: string | undefined): RuleRef | null {
  const [scope, section, index] = (key ?? '').split('.');
  if (!section || index === undefined) return null;
  return { scope: Number(scope), section: section as Section, index: Number(index) };
}

export const isAllow = (a: Action | null | undefined) => a === 'allow';

export const actionName: Record<Action, string> = {
  allow: 'Allow',
  deny: 'Deny',
  drop: 'Drop',
  'reset-client': 'Reset client',
  'reset-server': 'Reset server',
  'reset-both': 'Reset both',
};

export const verdictName: Record<Verdict, string> = {
  needed: 'Needed',
  shadowed: 'Shadowed',
  redundant: 'Redundant',
  disabled: 'Disabled',
  dead: 'Never matches',
  undecided: 'Undecided',
};

export const verdictTone: Record<Verdict, Tone> = {
  needed: 'plain',
  shadowed: 'bad',
  redundant: 'warn',
  disabled: 'plain',
  dead: 'bad',
  undecided: 'note',
};

export const verdictAbout: Record<Verdict, string> = {
  needed: 'Without it, some session would be treated differently.',
  shadowed: 'Rules above it decide every session it could match.',
  redundant: 'Without it, every session is still treated the same.',
  disabled: 'It is switched off.',
  dead: 'No session can match it, for example because a zone is empty.',
  undecided: 'It depends on something only the firewall knows, such as an external list.',
};

export const severityTone: Record<Severity, Tone> = {
  critical: 'bad',
  high: 'bad',
  medium: 'warn',
  low: 'note',
  info: 'plain',
};

const bySeverity: Severity[] = ['info', 'low', 'medium', 'high', 'critical'];

/** How serious one severity is, to sort by. */
export const severityRank = (s: Severity) => bySeverity.indexOf(s);

/** The most serious of several findings. */
export const worstOf = (findings: { severity: Severity }[]): Severity | undefined =>
  bySeverity[Math.max(...findings.map((f) => severityRank(f.severity)), -1)];

export const alertTone: Record<AlertSeverity, Tone> = { critical: 'bad', warning: 'warn', notice: 'note' };

export const gradeTone: Record<Grade, Tone> = {
  good: 'good',
  attention: 'warn',
  bad: 'bad',
  unknown: 'plain',
};

export const guardTone: Record<GuardState, Tone> = {
  holds: 'good',
  broken: 'bad',
  unclear: 'warn',
  elsewhere: 'plain',
};

export const guardName: Record<GuardState, string> = {
  holds: 'Holds',
  broken: 'Broken',
  unclear: 'Unclear',
  elsewhere: 'Not here',
};

/** What a change does to a session. */
export const effectName: Record<EffectChange, string> = {
  opened: 'Opened',
  closed: 'Closed',
  inspection: 'Inspected differently',
  blockStyle: 'Blocked differently',
  handling: 'Marked or handled differently',
  logging: 'Logged differently',
};

export const effectTone: Record<EffectChange, Tone> = {
  opened: 'warn',
  closed: 'note',
  inspection: 'note',
  blockStyle: 'plain',
  handling: 'plain',
  logging: 'plain',
};

export const outcomeTone: Record<Outcome, Tone> = {
  allowed: 'good',
  blocked: 'bad',
  dropped: 'bad',
  unclear: 'warn',
};

export const sectionName: Record<Section, string> = {
  pre: 'Pre-rules',
  local: 'Local rules',
  post: 'Post-rules',
  default: 'Default rules',
};

export const policyName: Record<PolicyKind, string> = {
  security: 'Security',
  nat: 'NAT',
  pbf: 'Forwarding',
  decryption: 'Decryption',
  authentication: 'Authentication',
  qos: 'QoS',
  dos: 'DoS protection',
  appOverride: 'Application override',
  tunnelInspect: 'Tunnel inspection',
  packetBroker: 'Packet broker',
  sdwan: 'SD-WAN',
};

const protocols: Record<number, string> = {
  1: 'icmp',
  6: 'tcp',
  17: 'udp',
  47: 'gre',
  50: 'esp',
  51: 'ah',
  58: 'icmp6',
  89: 'ospf',
  132: 'sctp',
};

export const protocol = (n: number) => protocols[n] ?? `protocol ${n}`;

/** A session in one line, in the form the search field understands. */
export function flow(p: Packet): string {
  const colon = p.destination.includes(':');
  const target = p.port
    ? colon
      ? `[${p.destination}]:${p.port}`
      : `${p.destination}:${p.port}`
    : p.destination;
  const how =
    p.protocol === 6 && p.port ? '' : p.port ? `/${protocol(p.protocol)}` : ` ${protocol(p.protocol)}`;
  return `${p.source} -> ${target}${how}${p.application ? ` ${p.application}` : ''}`;
}

export const targetKey = (t: TargetRef) => (t.type === 'scope' ? t.name : `${t.serial} ${t.vsys}`);

export const sentence = (s: string) => s.charAt(0).toUpperCase() + s.slice(1);

/** `custom-url-category` as `custom URL category`. */
export const kindOf = (o: { kind: string }) => o.kind.replaceAll('-', ' ').replace('url', 'URL');

/** A topic as a heading. */
export const topic = (s: string) => (/^(vpn|nat|dns|bgp|ospf|ha)$/i.test(s) ? s.toUpperCase() : sentence(s));

/** `sessionsPerSecond` as `Sessions per second`. */
export const words = (s: string) =>
  sentence(
    s
      .replace(/([a-z])([A-Z])/g, '$1 $2')
      .replace(/[-_]/g, ' ')
      .toLowerCase(),
  );

/** Numbers inside of names count as numbers: `ethernet1/2` comes before `ethernet1/10`. */
const natural = new Intl.Collator('en', { numeric: true, sensitivity: 'base' });
export const compare = (a: unknown, b: unknown): number => {
  if (a === b) return 0;
  if (a === null || a === undefined || a === '') return 1;
  if (b === null || b === undefined || b === '') return -1;
  if (typeof a === 'number' && typeof b === 'number') return a - b;
  if (typeof a === 'boolean' && typeof b === 'boolean') return Number(b) - Number(a);
  return natural.compare(String(a), String(b));
};

const did: Record<string, string> = {
  'app.backup': 'Wrote a backup',
  'app.restore': 'Restored the backup',
  'case.attach': 'Kept a file in the case',
  'case.remove': 'Deleted the case',
  'change.apply': 'Changed the candidate configuration of',
  'change.commit': 'Committed on',
  'change.discard': 'Took back the changes on',
  'change.push': 'Sent policy to firewalls from',
  'change.start': 'Started a job on',
  'command.run': 'Ran commands on',
  'connection.add': 'Connected',
  'connection.change': 'Changed the connection',
  'connection.remove': 'Removed',
  'dropbox.give': 'Handed a file to',
  'dropbox.receive': 'Received a file from',
  'dropbox.start': 'Opened the drop box at',
  'files.change': 'Changed files at',
  'guard.broken': 'A commit broke a guardrail on',
  'guard.remove': 'Deleted the guardrail',
  'guard.save': 'Saved the guardrail',
  'snapshot.export': 'Saved a configuration of',
  'snapshot.remove': 'Deleted a stored configuration of',
  'support.fetch': 'Fetched a tech-support file from',
  'terminal.open': 'Opened a console on',
  'tool.scan': 'Looked for open ports on',
  'vault.lock': 'Locked the vault',
  'vault.password': 'Changed the password of the vault',
  'vault.system': 'Changed how the vault opens',
  'vault.unlock': 'Opened the vault',
};

/** How something Panorama sent out went on one firewall. */
export const shareTold = (d: JobShare): string =>
  `${d.name}: ${d.result === 'PEND' ? 'no result yet' : d.details.join(' ') || d.result || 'no result'}`;

/** What an entry of the activity log says, without its target. */
export const activityName = (action: string) => did[action] ?? sentence(words(action.replaceAll('.', ' ')));
