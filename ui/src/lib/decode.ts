// What a piece of text could be: encoded, packed or a number for a moment.

import { moment } from './format';
import type { Language } from './highlight';

export interface Reading {
  name: string;
  text: string;
  language?: Language;
  /** What is worth knowing about it. */
  note?: string;
}

const text = new TextDecoder('utf-8', { fatal: true });

/** Bytes as text, unless they are something else. */
function asText(bytes: Uint8Array): string | null {
  try {
    const s = text.decode(bytes);
    // Apart from tabs and line ends, control characters do not occur in text.
    return bytes.some((b) => b < 9 || (b > 13 && b < 32)) ? null : s;
  } catch {
    return null;
  }
}

export const toHex = (bytes: Uint8Array, between = ''): string =>
  [...bytes].map((b) => b.toString(16).padStart(2, '0')).join(between);

export function toBase64(bytes: Uint8Array): string {
  let out = '';
  for (const b of bytes) out += String.fromCharCode(b);
  return btoa(out);
}

/** Also takes the alphabet for addresses, and text without the filling at the end. */
export function base64(s: string): Uint8Array | null {
  const clean = s.replace(/\s+/g, '').replaceAll('-', '+').replaceAll('_', '/').replace(/=+$/, '');
  if (!/^[A-Za-z0-9+/]+$/.test(clean) || clean.length % 4 === 1) return null;
  try {
    return Uint8Array.from(atob(clean), (c) => c.charCodeAt(0));
  } catch {
    return null;
  }
}

function hex(s: string): Uint8Array | null {
  const clean = s.replace(/0x|[\s:.-]/gi, '');
  if (clean.length < 2 || clean.length % 2 || !/^[\da-f]+$/i.test(clean)) return null;
  return Uint8Array.from(clean.match(/../g) ?? [], (b) => parseInt(b, 16));
}

/** One element on each line. `null` when it is no XML. */
export function prettyXml(s: string): string | null {
  const t = s.trim();
  if (!/^<[\w?!:-]/.test(t) || !t.endsWith('>')) return null;
  const doc = new DOMParser().parseFromString(t, 'application/xml');
  if (doc.getElementsByTagName('parsererror').length) return null;
  const out: string[] = [];
  let depth = 0;
  // An element that only holds text stays on one line.
  for (const m of t.matchAll(/<([\w:.-]+)((?:"[^"]*"|'[^']*'|[^>"'])*)>([^<]*)<\/\1\s*>|<[^>]+>|[^<]+/g)) {
    const part = m[0].trim();
    if (!part) continue;
    const closes = part.startsWith('</');
    if (closes) depth = Math.max(0, depth - 1);
    out.push('  '.repeat(depth) + part);
    const opens = /^<[\w:]/.test(part) && !part.endsWith('/>') && m[1] === undefined;
    if (opens) depth++;
  }
  return out.join('\n');
}

export function prettyJson(s: string): string | null {
  if (!/^\s*[[{]/.test(s)) return null;
  try {
    return JSON.stringify(JSON.parse(s), null, 2);
  } catch {
    return null;
  }
}

async function inflate(bytes: Uint8Array, format: CompressionFormat): Promise<Uint8Array | null> {
  try {
    const packed = new Blob([Uint8Array.from(bytes)]).stream().pipeThrough(new DecompressionStream(format));
    return new Uint8Array(await new Response(packed).arrayBuffer());
  } catch {
    return null;
  }
}

/** The most readable form of some text. */
function shape(s: string): Pick<Reading, 'text' | 'language'> {
  const xml = prettyXml(s);
  if (xml) return { text: xml, language: 'xml' };
  const json = prettyJson(s);
  return json ? { text: json, language: 'json' } : { text: s };
}

/** `null` when it is no token. The signature is not checked. */
function token(s: string): Reading[] {
  const parts = s.replace(/^Bearer\s+/i, '').split('.');
  if (parts.length !== 3) return [];
  const [head, body] = parts.slice(0, 2).map((p) => asText(base64(p) ?? new Uint8Array([0])));
  const [a, b] = [prettyJson(head ?? ''), prettyJson(body ?? '')];
  if (!a || !b) return [];
  const claims = JSON.parse(b) as Record<string, unknown>;
  const until = typeof claims.exp === 'number' ? claims.exp * 1000 : null;
  const life =
    until === null ? 'Does not end.' : `${until < Date.now() ? 'Ended' : 'Ends'} on ${moment(until)}.`;
  return [
    { name: 'Token', text: b, language: 'json', note: `${life} The signature is not checked.` },
    { name: 'Token header', text: a, language: 'json' },
  ];
}

const assertion = /<(?:\w+:)?(?:Response|AuthnRequest|LogoutRequest|LogoutResponse)\b/;

/** What is worth knowing about a SAML message. */
function saml(xml: string): string {
  const of = (pattern: RegExp) => pattern.exec(xml)?.[1];
  const said = [
    ['Status', of(/StatusCode[^>]*Value="[^"]*:(\w+)"/)],
    ['user', of(/NameID[^>]*>([^<]+)</)],
    ['valid until', of(/NotOnOrAfter="([^"]+)"/)],
    ['for', of(/Audience>([^<]+)</)],
  ];
  const all = said.flatMap(([name, value]) => (value ? [`${name} ${value}`] : [])).join(', ');
  return all && `${all}.`;
}

function time(s: string): Reading[] {
  if (!/^\d{9,19}$/.test(s)) return [];
  const n = Number(s);
  // Seconds, milliseconds, microseconds or nanoseconds, told apart by their length.
  const at = s.length <= 11 ? n * 1000 : s.length <= 14 ? n : s.length <= 17 ? n / 1000 : n / 1e6;
  const d = new Date(at);
  if (Number.isNaN(d.getTime()) || d.getFullYear() > 2100) return [];
  return [
    { name: 'Moment', text: `${d.toISOString()}\n${d.toLocaleString()}`, note: 'In UTC and in local time.' },
  ];
}

/** Everything the text can be read as, the likeliest first. */
export async function readings(input: string): Promise<Reading[]> {
  const s = input.trim();
  if (!s) return [];
  const out: Reading[] = [...token(s), ...time(s)];

  let plain = s;
  if (/%[\da-f]{2}/i.test(s)) {
    try {
      plain = decodeURIComponent(s.replaceAll('+', ' '));
      out.push({ name: 'URL encoding', ...shape(plain) });
    } catch {
      plain = s;
    }
  }
  // Forms send base64 with a name in front.
  const value = (/(?:^|&)(?:SAMLResponse|SAMLRequest)=([^&]+)/.exec(s)?.[1] ?? '').trim();
  const packed = value ? decodeURIComponent(value) : plain;
  const bytes = packed.length >= 4 && !out.some((r) => r.name === 'Token') ? base64(packed) : null;
  if (bytes) {
    const direct = asText(bytes);
    const open =
      direct ??
      asText((await inflate(bytes, 'deflate-raw')) ?? new Uint8Array([0])) ??
      asText((await inflate(bytes, 'gzip')) ?? new Uint8Array([0]));
    if (open && assertion.test(open)) out.unshift({ name: 'SAML', ...shape(open), note: saml(open) });
    else if (open) out.push({ name: direct ? 'Base64' : 'Base64, compressed', ...shape(open) });
    else if (/[+/=]|[A-Z].*\d|\d.*[A-Z]/.test(packed) && bytes.length > 6) {
      out.push({ name: 'Base64', text: toHex(bytes, ' '), note: `${bytes.length} bytes that are no text.` });
    }
  }
  const digits = hex(s);
  const spelled = digits && asText(digits);
  if (spelled) out.push({ name: 'Hexadecimal', ...shape(spelled) });
  if (/&(?:#x?[\da-f]+|\w+);/i.test(s)) {
    const open = new DOMParser().parseFromString(s.replaceAll('<', '&lt;'), 'text/html').body.textContent;
    if (open !== s) out.push({ name: 'XML entities', ...shape(open) });
  }
  if (plain === s) {
    const seen = shape(s);
    if (seen.language) out.push({ name: seen.language === 'xml' ? 'XML' : 'JSON', ...seen });
  }
  return out;
}

const escapes: Record<string, string> = {
  '&': '&amp;',
  '<': '&lt;',
  '>': '&gt;',
  '"': '&quot;',
  "'": '&apos;',
};

/** The text in the forms that other programs ask for. */
export async function written(s: string): Promise<[string, string][]> {
  if (!s) return [];
  const bytes = new TextEncoder().encode(s);
  const digest = async (name: string) => toHex(new Uint8Array(await crypto.subtle.digest(name, bytes)));
  return [
    ['Base64', toBase64(bytes)],
    ['URL encoding', encodeURIComponent(s)],
    ['XML entities', s.replace(/[&<>"']/g, (c) => escapes[c] ?? c)],
    ['Hexadecimal', toHex(bytes)],
    ['SHA-256', await digest('SHA-256')],
    ['SHA-1', await digest('SHA-1')],
    ['SHA-512', await digest('SHA-512')],
  ];
}
