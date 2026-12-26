import { expect, it } from 'vitest';
import type { Block, Printout } from '$lib/contract';
import { toRead, toSift } from './printouts';

const output = (command: string, text: string, more = {}) => ({
  command,
  text,
  error: null,
  console: false,
  ...more,
});
const answers: Printout[] = [
  {
    source: 'c1',
    name: 'hq',
    outputs: [
      output('show clock', 'Fri\n\nDec\n'),
      output('show nothing', ''),
      output('debug x', '', { console: true }),
      output('show wrong', '', { error: 'Invalid syntax' }),
    ],
    problem: null,
  },
  { source: 'c2', name: 'edge', outputs: [], problem: 'No answer' },
];
const name = (p: Printout) => `${p.name} (LAB)`;
const text = (b: Block) => ('text' in b ? b.text : '');

it('says for each command what came of it', () => {
  expect(toRead(answers, name).map(text)).toEqual([
    'hq (LAB)',
    'show clock',
    'Fri\n\nDec\n',
    'show nothing',
    '',
    'debug x',
    'This command exists only at the console.',
    'show wrong',
    'Invalid syntax',
    'edge (LAB)',
    'No answer',
  ]);
});

it('makes one list of all lines, with every device and command in it', () => {
  const [block] = toSift(answers, name);
  const rows = block?.type === 'table' ? block.table.rows.map((r) => r.map((c) => c.text)) : [];
  expect(rows).toEqual([
    ['hq (LAB)', 'show clock', '1', 'Fri', ''],
    ['hq (LAB)', 'show clock', '2', '', ''],
    ['hq (LAB)', 'show clock', '3', 'Dec', ''],
    ['hq (LAB)', 'show nothing', '1', '', ''],
    ['hq (LAB)', 'debug x', '', '', 'This command exists only at the console.'],
    ['hq (LAB)', 'show wrong', '', '', 'Invalid syntax'],
    ['edge (LAB)', '', '', '', 'No answer'],
  ]);
});
