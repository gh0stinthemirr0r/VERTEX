// Files somebody opens or drops, sent to where they belong.

import type { FileIn } from './contract';
import { fileName, pickFiles, type FileKind } from './platform';
import { attempt } from './query.svelte';
import { router } from './router.svelte';
import { toast } from './toasts.svelte';
import { workspace } from './workspace.svelte';

export const configurations: FileKind[] = [
  { name: 'Configurations and tech-support files', extensions: ['xml', 'tgz', 'gz', 'tar', 'txt'] },
];

class Pending {
  /** A view that wants what is dropped on the window for itself, and what for. */
  taker = $state.raw<{ text: string; take: (files: FileIn[]) => void }>();
  /** Files that a view has to pick up. */
  captures = $state.raw<FileIn[]>([]);
  certificates = $state.raw<FileIn | null>(null);
}

export const pending = new Pending();

/** Opens a configuration or tech-support file and shows it. */
export async function importFile(file: FileIn): Promise<void> {
  const source = await attempt('files.import', file);
  if (!source) return;
  await workspace.reload();
  // Somebody who reads support files wants to go on reading.
  const reading = router.path.join('/') === 'diagnose/bundles' && source.support;
  if (source.snapshot && !reading) {
    await workspace.open(source.id);
    toast.good(`Opened ${source.name}`);
    if (router.place !== 'policy') router.go('overview');
    return;
  }
  if (!source.snapshot) toast.note(`${source.name} has no configuration. Its other contents can be read.`);
  router.go('diagnose/bundles', { source: source.id });
}

export async function openFiles(files: FileIn[]): Promise<void> {
  const ends = (f: FileIn, ...all: string[]) => all.some((e) => fileName(f).toLowerCase().endsWith(e));
  const captures = files.filter((f) => ends(f, '.pcap', '.pcapng', '.cap'));
  if (captures.length) {
    pending.captures = captures;
    router.go('diagnose/captures');
  }
  const certificate = files.find((f) => ends(f, '.pem', '.crt', '.cer', '.der', '.p7b'));
  if (certificate) {
    pending.certificates = certificate;
    router.go('toolkit/certificates');
  }
  for (const f of files) {
    if (captures.includes(f) || f === certificate) continue;
    await importFile(f);
  }
}

/** Lets somebody choose configurations to open. */
export async function chooseConfigurations(): Promise<void> {
  await openFiles(await pickFiles(configurations, true));
}
