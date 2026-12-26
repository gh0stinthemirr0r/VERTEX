import { fireEvent, render, screen, waitFor } from '@testing-library/svelte';
import { expect, it } from 'vitest';
import type { Activity, ActivityQuery, ReportSubject } from '$lib/contract';
import { core } from '../../testing/core';
import Log from './Log.svelte';

const entry = (id: number): Activity => ({
  id,
  at: new Date(2026, 0, 2, 3, 4, 5).getTime(),
  actor: 'somebody',
  action: 'config.commit',
  target: `edge ${id}`,
  detail: '',
  outcome: 'ok',
});

it('writes every entry that fits into the file, not only those on the page', async () => {
  const all = Array.from({ length: 5003 }, (_, i) => entry(5003 - i));
  core.answer({
    'activity.list': (q: ActivityQuery) =>
      all.filter((a) => q.before === null || a.id < q.before).slice(0, q.limit),
    'reports.write': { name: 'log.csv', path: null, data: null },
  });
  render(Log);
  await screen.findByText('edge 5003');
  await screen.findByText(/^500 entries so far/);
  await fireEvent.click(screen.getByRole('button', { name: 'Export' }));
  await fireEvent.click(screen.getByRole('menuitem', { name: /CSV/ }));
  await waitFor(() => expect(core.of('reports.write')).toHaveLength(1), { timeout: 5000 });
  const { what } = core.of('reports.write')[0] as { what: ReportSubject };
  const block = what.type === 'given' ? what.document.blocks[0] : undefined;
  const rows = block?.type === 'table' ? block.table.rows : [];
  expect(rows).toHaveLength(5003);
  expect(rows[0]!.slice(0, 2).map((c) => c.text)).toEqual(['2026-01-02 03:04:05', 'somebody']);
  expect(rows.at(-1)!.map((c) => c.text)).toContain('edge 1');
});
