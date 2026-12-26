import { describe, expect, it } from 'vitest';
import {
  ago,
  bitrate,
  bytes,
  date,
  dayStart,
  duration,
  firstOf,
  kindOf,
  limitsOf,
  plural,
  ruleAt,
  ruleKey,
  today,
} from './format';
import { href } from './router.svelte';

describe('numbers and times as people read them', () => {
  it('counts', () => {
    expect([plural(1, 'rule'), plural(0, 'rule'), plural(12_900, 'match', 'matches')]).toEqual([
      '1 rule',
      '0 rules',
      '12,900 matches',
    ]);
  });
  it('says how many more there are', () => {
    expect(firstOf(['a', 'b'], 2)).toBe('a, b');
    expect(firstOf(['a', 'b', 'c', 'd'], 2)).toBe('a, b, and 2 more');
    expect(firstOf(['One.', 'Two.', 'Three.'], 1, ' ')).toBe('One. and 2 more');
  });
  it('marks a rule as limited only if it is', () => {
    const all = { first: ['any'], count: 1 };
    const none = { first: [], count: 0 };
    expect(limitsOf({ users: all, categories: none, onlyIf: [] })).toBe('');
    const users = { first: ['staff', 'guests'], count: 5 };
    expect(limitsOf({ users, categories: all, onlyIf: ['schedule Night is active'] })).toBe(
      'users staff, guests, +3; schedule Night is active',
    );
  });
  it('chooses units that fit', () => {
    expect([bytes(999), bytes(1500), bytes(2_500_000_000)]).toEqual(['999 B', '1.5 kB', '2.5 GB']);
    expect([bitrate(640), bitrate(12_300), bitrate(2_340_000)]).toEqual([
      '640 kbit/s',
      '12.3 Mbit/s',
      '2.34 Gbit/s',
    ]);
    expect([duration(59), duration(3661), duration(90_000)]).toEqual(['59 s', '1 h 1 min', '1 day 1 h']);
  });
  it('takes a day as the day it is, wherever this computer stands', () => {
    expect(date(dayStart('2027-05-03'))).toBe('3 May 2027');
    expect(dayStart(today())).toBe(new Date().setHours(0, 0, 0, 0));
    expect(today()).toMatch(/^\d{4}-\d\d-\d\d$/);
  });
  it('says how long ago something was', () => {
    const at = (s: number) => ago(0, s * 1000);
    expect([at(10), at(120), at(7200), at(300_000)]).toEqual([
      'just now',
      '2 min ago',
      '2 h ago',
      '3 days ago',
    ]);
  });
});

describe('addresses of views', () => {
  it('leave out what is not set', () => {
    expect(href('policy', { q: 'src:10.0.0.1', rule: '', live: true, none: null, off: false })).toBe(
      '#/policy?q=src%3A10.0.0.1&live=1',
    );
  });
});

it('names the place of a rule so that it can be found again', () => {
  const at = { scope: 3, section: 'post', index: 12 } as const;
  expect(ruleAt(ruleKey(at))).toEqual(at);
  expect([ruleAt(undefined), ruleAt(''), ruleAt('3.post')]).toEqual([null, null, null]);
});

it('names the kind of an object', () => {
  expect(kindOf({ kind: 'custom-url-category' })).toBe('custom URL category');
  expect(kindOf({ kind: 'address-group' })).toBe('address group');
});
