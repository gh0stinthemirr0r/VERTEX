import { flushSync } from 'svelte';
import { expect, it } from 'vitest';
import { core, fault } from '../testing/core';
import { action, query } from './query.svelte';
import { toast } from './toasts.svelte';

const settled = () => new Promise((done) => setTimeout(done, 5));

/** Answers that the test gives when it likes. */
function slow() {
  const open = new Map<string, (answer: unknown) => void>();
  core.answer({ 'cases.get': (id: string) => new Promise((done) => open.set(id, done)) });
  return open;
}

it('never shows the answer to an older question', async () => {
  const open = slow();
  let id = $state('a');
  let q!: ReturnType<typeof query<'cases.get'>>;
  const stop = $effect.root(() => {
    q = query('cases.get', () => id);
  });
  flushSync();
  id = 'b';
  flushSync();
  open.get('b')?.({ id: 'b' });
  await settled();
  open.get('a')?.({ id: 'a' });
  await settled();
  expect(q.data?.id).toBe('b');
  expect(q.loading).toBe(false);
  stop();
});

it('shows what is remembered while it asks again', async () => {
  const open = slow();
  let id = $state<string | null>('c');
  let q!: ReturnType<typeof query<'cases.get'>>;
  const stop = $effect.root(() => {
    q = query('cases.get', () => id);
  });
  flushSync();
  open.get('c')?.({ id: 'c', title: 'old' });
  await settled();
  id = null;
  flushSync();
  expect(q.data).toBeUndefined();
  id = 'c';
  flushSync();
  expect([q.data?.title, q.loading]).toEqual(['old', true]);
  open.get('c')?.({ id: 'c', title: 'new' });
  await settled();
  expect([q.data?.title, q.loading]).toEqual(['new', false]);
  stop();
});

it('says what failed, unless the view shows it itself', async () => {
  core.answer({
    'change.discard': () => {
      throw fault('Somebody else holds the lock');
    },
  });
  const quiet = action('change.discard', { quiet: true });
  expect(await quiet.run('c1')).toBeUndefined();
  expect(quiet.error?.message).toBe('Somebody else holds the lock');
  expect(toast.all).toEqual([]);
  await action('change.discard').run('c1');
  expect(toast.all[0]?.text).toContain('Somebody else holds the lock');
});
