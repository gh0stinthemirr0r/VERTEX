// Just enough arithmetic on addresses to search lists that are on the screen.
// Everything that matters is worked out by the application.

export interface Net {
  bits: 32 | 128;
  value: bigint;
  length: number;
}

function four(text: string): bigint | null {
  const parts = text.split('.');
  if (parts.length !== 4) return null;
  let value = 0n;
  for (const p of parts) {
    if (!/^\d{1,3}$/.test(p) || Number(p) > 255) return null;
    value = value * 256n + BigInt(p);
  }
  return value;
}

function six(text: string): bigint | null {
  if (!/^[0-9a-f:]+$/i.test(text)) return null;
  const halves = text.split('::');
  if (halves.length > 2) return null;
  const [head = [], tail = []] = halves.map((h) => (h ? h.split(':') : []));
  const gap = 8 - head.length - tail.length;
  if (halves.length === 2 ? gap < 1 : gap !== 0) return null;
  let value = 0n;
  for (const g of [...head, ...Array.from({ length: gap }, () => '0'), ...tail]) {
    if (!/^[0-9a-f]{1,4}$/i.test(g)) return null;
    value = value * 65_536n + BigInt(`0x${g}`);
  }
  return value;
}

/** Reads `10.0.0.0/8` or an address, which is a network of one. */
export function parseNet(text: string): Net | null {
  const [address = '', mask, ...rest] = text.trim().split('/');
  if (rest.length) return null;
  const v4 = four(address);
  const value = v4 ?? six(address);
  if (value === null) return null;
  const bits = v4 === null ? 128 : 32;
  const length = mask === undefined ? bits : Number(mask);
  if (!Number.isInteger(length) || length < 0 || length > bits || mask === '') return null;
  return { bits, value, length };
}

/** Whether every address of `inner` lies in `outer`. */
export function contains(outer: Net, inner: Net): boolean {
  if (outer.bits !== inner.bits || inner.length < outer.length) return false;
  const shift = BigInt(outer.bits - outer.length);
  return outer.value >> shift === inner.value >> shift;
}

/** Whether they have an address in common. */
export const overlap = (a: Net, b: Net) => contains(a, b) || contains(b, a);

/**
 * A test for texts that may hold networks: an address or network finds what
 * overlaps it, anything else what contains the words.
 */
export function finder(typed: string): (text: string, nets: string[]) => boolean {
  const wanted = parseNet(typed);
  const words = typed.toLowerCase().split(/\s+/).filter(Boolean);
  return (text, nets) => {
    if (!words.length) return true;
    if (wanted)
      return nets.some((n) => {
        const net = parseNet(n);
        return !!net && overlap(net, wanted);
      });
    const low = text.toLowerCase();
    return words.every((w) => low.includes(w));
  };
}
