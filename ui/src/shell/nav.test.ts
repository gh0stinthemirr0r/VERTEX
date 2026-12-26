import { readdirSync, readFileSync } from 'node:fs';
import { expect, it } from 'vitest';
import { places } from './nav';

/** Files with texts that somebody may read. */
function texts(folder: string, kind: RegExp) {
  return readdirSync(folder, { recursive: true, encoding: 'utf8' })
    .filter((f) => kind.test(f) && !f.endsWith('.test.ts'))
    .map((f) => ({ file: `${folder}/${f}`, text: readFileSync(`${folder}/${f}`, 'utf8') }));
}

const divided = places.filter((p) => p.parts);
const names = divided.map((p) => p.name).join('|');
const parts = (place: string) =>
  (divided.find((p) => p.name === place)?.parts ?? []).map((p) => p.name.toLowerCase());

/** Pages a text names that are not where it says. */
function lost(text: string) {
  const wrong: string[] = [];
  // Under Observe, Logs ...
  for (const [all, place = '', rest = ''] of text.matchAll(
    new RegExp(`[Uu]nder (${names}), ([A-Z][\\w -]*)`, 'g'),
  ))
    if (!parts(place).some((p) => rest.toLowerCase().startsWith(p))) wrong.push(all);
  // Clean up, under Change ...
  for (const [all, before = '', place = ''] of text.matchAll(
    new RegExp(`([A-Z][\\w -]*), under (${names})\\b`, 'g'),
  ))
    if (!parts(place).some((p) => before.toLowerCase().endsWith(p))) wrong.push(all);
  // Change › Clean up
  for (const [all, place = '', page = ''] of text.matchAll(
    new RegExp(`\\b(${names}) › ([A-Z][\\w -]*)`, 'g'),
  ))
    if (!parts(place).some((p) => page.toLowerCase().startsWith(p))) wrong.push(all);
  return wrong;
}

it('notices a page that is not there', () => {
  expect(lost('Sort them under Observe, Sessions. Clean up, under Change, lists them.')).toEqual([]);
  expect(lost('Under Observe, Users it is listed.')).toEqual(['Under Observe, Users it is listed']);
  expect(lost('Cleanup, under Policy, lists them.')).toEqual(['Cleanup, under Policy']);
  expect(lost('See **Change › Kept states**.')).toEqual(['Change › Kept states']);
});

it('names pages as they are called, and where they are', () => {
  const all = [
    ...texts('src', /\.(svelte|ts)$/),
    ...texts('../crates', /\.(rs|json|txt)$/),
    ...texts('../docs', /\.md$/),
  ];
  expect(all.length).toBeGreaterThan(200);
  expect(all.flatMap(({ file, text }) => lost(text).map((w) => `${file}: ${w}`))).toEqual([]);
});
