import { describe, expect, it } from 'vitest';
import { contains, finder, overlap, parseNet } from './ip';

const net = (text: string) => {
  const n = parseNet(text);
  if (!n) throw new Error(`${text} is not a network`);
  return n;
};

describe('networks', () => {
  it('reads both kinds of addresses', () => {
    expect(net('10.0.0.1')).toEqual({ bits: 32, value: 167_772_161n, length: 32 });
    expect(net('0.0.0.0/0').length).toBe(0);
    expect(net('2001:db8::1').value).toBe(0x20010db8000000000000000000000001n);
    expect(net('::/0').bits).toBe(128);
  });

  it('refuses what is none', () => {
    for (const text of [
      '',
      '10.0.0',
      '10.0.0.256',
      '10.0.0.0/33',
      '10.0.0.0/',
      '1:2:3',
      '::1::2',
      'abc',
      '10.0.0.0/8/9',
    ])
      expect(parseNet(text), text).toBeNull();
  });

  it('compares them', () => {
    expect(contains(net('10.0.0.0/8'), net('10.20.0.0/16'))).toBe(true);
    expect(contains(net('10.20.0.0/16'), net('10.0.0.0/8'))).toBe(false);
    expect(overlap(net('10.20.0.0/16'), net('10.0.0.0/8'))).toBe(true);
    expect(contains(net('0.0.0.0/0'), net('2001:db8::1'))).toBe(false);
    expect(contains(net('2001:db8::/32'), net('2001:db8:5::1'))).toBe(true);
  });

  it('searches by address or by words', () => {
    const route = ['bgp default 10.20.0.0/16', ['10.20.0.0/16']] as const;
    expect(finder('10.20.3.4')(route[0], [...route[1]])).toBe(true);
    expect(finder('10.21.3.4')(route[0], [...route[1]])).toBe(false);
    expect(finder('bgp def')(route[0], [...route[1]])).toBe(true);
    expect(finder('')(route[0], [])).toBe(true);
  });
});
