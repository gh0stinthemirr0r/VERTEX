// What the application tells by itself: alerts of watched devices, and
// guardrails that a commit has broken.

import type { AppEvent } from './contract';
import { inspector } from './inspector.svelte';
import { isDesktop } from './platform';
import { callOver } from './program';
import { router } from './router.svelte';
import { onEvent } from './rpc';
import { toast } from './toasts.svelte';
import { workspace } from './workspace.svelte';

type News<T> = Extract<AppEvent, { type: T }>;

/** Shows news in a corner of the window until the returned function is called. */
export function tellNews(): () => void {
  const stops = [onEvent('alerts', (e) => void tellAlerts(e)), onEvent('guards', (e) => void tellGuards(e))];
  return () => stops.forEach((stop) => stop());
}

// Both may arrive before the list of devices does, or be about a new device.
const nameKnown = (source: string) => workspace.has(source).catch(() => false);

async function tellAlerts({ source, news }: News<'alerts'>) {
  if (!news.length) return;
  await nameKnown(source);
  const name = workspace.sourceName(source);
  for (const { kind, alert } of news) {
    const text = `${name}: ${alert.title}`;
    if (kind === 'cleared') {
      toast.good(`Over, ${text}`);
      continue;
    }
    const show = () => inspector.show({ kind: 'alert', source, name, alert }, true);
    toast.show(alert.severity === 'critical' ? 'bad' : 'warn', text, { action: { name: 'Show', run: show } });
    if (isDesktop) void callOver();
  }
}

async function tellGuards(e: News<'guards'>) {
  const [first, ...others] = e.broken;
  if (!first) return;
  await nameKnown(e.source);
  const more = others.length ? ` and ${others.length} more` : '';
  const text = `a commit by ${e.by || 'somebody'} broke ‘${first[0]}’ in ${first[1]}${more}`;
  toast.bad(`${workspace.called(e)}: ${text}`, {
    action: { name: 'Show', run: () => router.go('change/guards') },
  });
  if (isDesktop) void callOver();
}
