import { flushSync } from 'svelte';
import { expect, it } from 'vitest';
import { core } from '../testing/core';
import type { Document } from './contract';
import { asDocument, narrowed, windowed, type Column } from './rows.svelte';

const traffic: Column<number>[] = [
  { id: 'name', name: '', width: 10, text: (n) => `session ${n}` },
  {
    id: 'bytes',
    name: 'Bytes',
    width: 10,
    end: true,
    text: (n) => `${n / 1000} kB`,
    exact: { name: 'Size in bytes', text: (n) => n },
    sort: (n) => n,
  },
];
/** Headings and rows of the table in it. */
function table(d: Document): string[][] {
  const t = d.blocks.flatMap((b) => (b.type === 'table' ? [b.table] : []))[0]!;
  return [t.columns.map((c) => c.name), ...t.rows.map((r) => r.map((c) => c.text))];
}

it('rounds only in files that are read', () => {
  const rows = [1500, 2700];
  expect(table(asDocument('Sessions', 'hq', false, traffic, rows))).toEqual([
    ['Name', 'Bytes'],
    ['session 1500', '1.5 kB'],
    ['session 2700', '2.7 kB'],
  ]);
  expect(table(asDocument('Sessions', 'hq', false, traffic, rows, { data: true }))).toEqual([
    ['Name', 'Size in bytes'],
    ['session 1500', '1500'],
    ['session 2700', '2700'],
  ]);
});

it('keeps the order of the page and says when rows are missing', () => {
  const sort = { id: 'bytes', down: true };
  const missing = 'These are the newest two.';
  const d = asDocument('Sessions', 'hq', false, traffic, [1, 3, 2], { sort, missing });
  expect(table(d).slice(1)).toEqual([3, 2, 1].map((n) => [`session ${n}`, `${n / 1000} kB`]));
  // Before the table, where somebody who reads it sees it first.
  expect(d.blocks[0]).toMatchObject({ type: 'callout', tone: 'warning', text: missing });
  expect(asDocument('Sessions', 'hq', false, traffic, []).blocks).toHaveLength(1);
});

it('names what a list was narrowed to', () => {
  expect(narrowed('hq', '')).toBe('hq');
  expect(narrowed('hq', ' 10.1 ', 'only static', false, undefined)).toBe('hq, only static, with ‘10.1’');
});

it('asks for every row again when nothing in them should be shortened', async () => {
  const all = Array.from({ length: 450 }, (_, i) => i);
  core.answer({
    'objects.list': (q: { offset: number; limit: number; whole?: boolean }) => ({
      matched: all.length,
      rows: all.slice(q.offset, q.offset + q.limit).map((i) => `${i}${q.whole ? ' whole' : ''}`),
    }),
  });
  const on = { source: 'c1' };
  let list!: ReturnType<typeof windowed<'objects.list', string>>;
  const end = $effect.root(() => {
    list = windowed(
      'objects.list',
      () => ({ on, kinds: [], unused: false, everywhere: false }),
      (p) => ({ total: p.matched, rows: p.rows as unknown as string[] }),
    );
  });
  flushSync();
  await expect.poll(() => list.length).toBe(450);
  expect((await list.all()).at(-1)).toBe('449');
  const whole = await list.all({ whole: true });
  expect(whole).toHaveLength(450);
  expect([whole[0], whole.at(-1)]).toEqual(['0 whole', '449 whole']);
  end();
});
