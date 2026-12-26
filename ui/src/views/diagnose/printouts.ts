// What commands answered on several devices, as a report.

import type { Block, Cell, Output, Printout } from '$lib/contract';

const consoleOnly = 'This command exists only at the console.';
const problem = (o: Output) => (o.console ? consoleOnly : o.error);

/** To read: device by device, with the answers as they came. */
export const toRead = (all: Printout[], name: (p: Printout) => string): Block[] =>
  all.flatMap((p): Block[] => [
    { type: 'heading', level: 1, text: name(p) },
    ...(p.problem ? [{ type: 'text', text: p.problem } as const] : []),
    ...p.outputs.flatMap((o): Block[] => {
      const wrong = problem(o);
      return [
        { type: 'heading', level: 2, text: o.command },
        wrong ? { type: 'text', text: wrong } : { type: 'code', text: o.text },
      ];
    }),
  ]);

/** To go on with: one list with a row for each line, which can be filtered and sorted. */
export function toSift(all: Printout[], name: (p: Printout) => string): Block[] {
  const row = (...cells: string[]): Cell[] => cells.map((text) => ({ text, tone: 'plain' }));
  const rows = all.flatMap((p) => [
    ...(p.problem ? [row(name(p), '', '', '', p.problem)] : []),
    ...p.outputs.flatMap((o) => {
      const wrong = problem(o);
      if (wrong) return [row(name(p), o.command, '', '', wrong)];
      const lines = o.text.replace(/\s+$/, '').split(/\r?\n/);
      return lines.map((line, i) => row(name(p), o.command, `${i + 1}`, line, ''));
    }),
  ]);
  const columns = [
    { name: 'Device', kind: 'text' },
    { name: 'Command', kind: 'code' },
    { name: 'Line', kind: 'number' },
    { name: 'Answer', kind: 'code' },
    { name: 'Problem', kind: 'text' },
  ] as const;
  return [{ type: 'table', table: { title: '', columns: [...columns], rows } }];
}
