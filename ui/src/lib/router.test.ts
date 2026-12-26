import { expect, test } from 'vitest';
import { router } from './router.svelte';

/** Pages that are loaded only when somebody says so. */
const loading = new Map<string, () => void>();
const shown: string[] = [];
const prepare = (place: string) =>
  new Promise<() => void>((done) => {
    loading.set(place, () => done(() => shown.push(`${place} ${router.values.source ?? ''}`)));
  });
const passed = () => new Promise((done) => setTimeout(done, 5));
const load = async (place: string) => {
  loading.get(place)?.();
  await passed();
};

test('a page appears together with its values', async () => {
  location.hash = '#/trace?source=10.1.1.1&port=22';
  router.start(() => undefined, prepare);
  // Nothing is there yet that could mistake them for its own.
  expect(router.place).toBe('trace');
  await load('trace');
  expect(shown).toEqual(['trace 10.1.1.1']);

  router.go('change/request', { source: '10.9.9.9', services: 'tcp/22' });
  await passed();
  expect([router.place, router.values.source, router.values.port]).toEqual(['trace', '10.1.1.1', '22']);
  // What the old page still asks for does not lead back to it.
  router.set({ live: 'yes' });
  expect(location.hash).toContain('change/request');
  await load('change');
  expect([router.place, router.part, router.values]).toEqual([
    'change',
    'request',
    { source: '10.9.9.9', services: 'tcp/22' },
  ]);
  expect(shown).toEqual(['trace 10.1.1.1', 'change 10.9.9.9']);

  // Another part of the same page is there at once.
  router.go('change/guards');
  await passed();
  expect([router.part, shown.length]).toEqual(['guards', 2]);
});

test('whoever turns back before a page has loaded does not get it', async () => {
  router.go('policy', { q: 'app:ssl' });
  await passed();
  router.go('change/compare');
  await passed();
  expect([router.place, router.part]).toEqual(['change', 'compare']);
  await load('policy');
  expect([router.place, router.values.q, shown.length]).toEqual(['change', undefined, 2]);
  // And values are taken again.
  router.set({ one: 'yes' });
  expect(router.values.one).toBe('yes');
});
