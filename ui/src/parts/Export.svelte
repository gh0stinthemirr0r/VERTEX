<script lang="ts">
  // Saves what is on the screen as a file.
  import Download from '@lucide/svelte/icons/download';
  import type { Format, ReportSubject } from '$lib/contract';
  import { isDesktop, reveal, RpcFault, saveFile } from '$lib/platform';
  import { call } from '$lib/rpc';
  import { toast } from '$lib/toasts.svelte';
  import { workspace } from '$lib/workspace.svelte';
  import Button from '../ui/Button.svelte';
  import Menu, { type Entry } from '../ui/Menu.svelte';

  interface Props {
    /**
     * What to write about, worked out only when somebody asks. `data` for a file that
     * other programs go on with. Everything in it has to be complete and exact.
     */
    subject: (data: boolean) => ReportSubject | Promise<ReportSubject | null> | null;
    /** Name of the file, without its end. */
    name: string;
    small?: boolean;
    word?: string;
    /** The same for every place of the configuration, not just the open one. */
    whole?: { name: string; subject: () => ReportSubject | null };
    extra?: Entry[];
    /** Whether all of it is from the lab, where the subject alone does not tell. */
    lab?: boolean;
  }
  let { subject, name, small = false, word = 'Export', whole, extra = [], lab = false }: Props = $props();
  let busy = $state(false);

  const formats: [Format, string, string][] = [
    ['pdf', 'PDF', 'pdf'],
    ['docx', 'Word', 'docx'],
    ['xlsx', 'Excel', 'xlsx'],
    ['html', 'Web page', 'html'],
    ['markdown', 'Markdown', 'md'],
    ['csv', 'CSV', 'csv'],
    ['json', 'JSON', 'json'],
  ];
  /** Those for every place at once. Nobody reads that much on one page. */
  const wide = formats.filter(([f]) => f !== 'html' && f !== 'markdown');

  /** Whether it comes from the lab, which the name of the file says too. */
  function simulated(what: ReportSubject): boolean {
    switch (what.type) {
      case 'given':
        return what.document.simulated;
      case 'audit':
      case 'rules':
      case 'exposure':
        return workspace.fromLab(what.on.source);
      case 'ask':
      case 'reachable':
      case 'cleanup':
      case 'guards':
      case 'trace':
      case 'path':
        return workspace.fromLab(what.request.on.source);
      case 'comparison':
        return workspace.fromLab(what.request.before.source, what.request.after.source);
      case 'fleet':
        return workspace.fromLab(...what.sources);
      case 'case':
      case 'facts':
        return lab;
      case 'syslog':
        return false;
    }
  }

  async function write(format: Format, end: string, of: Props['subject'], title: string) {
    busy = true;
    try {
      const what = await of(format === 'xlsx' || format === 'csv' || format === 'json');
      if (!what) return;
      const plain = title
        .replaceAll(' (LAB)', '')
        .replace(/[^\w.-]+/g, '-')
        .toLowerCase();
      const file = `${plain}${simulated(what) ? '-lab' : ''}.${end}`;
      const where = await saveFile(file, (path) =>
        call('reports.write', { what, format, ...(path ? { path } : {}) }),
      );
      if (where) {
        toast.good(
          `Saved ${where.split(/[\\/]/).pop()}`,
          isDesktop ? { action: { name: 'Show', run: () => void reveal(where) } } : {},
        );
      }
    } catch (e) {
      toast.fault(RpcFault.from(e));
    } finally {
      busy = false;
    }
  }

  const several = $derived((workspace.outline?.places.length ?? 0) > 1);
  const entries = $derived<Entry[]>([
    ...formats.map(([f, title, end]) => ({
      name: title,
      hint: `.${end}`,
      run: () => void write(f, end, subject, name),
    })),
    ...(whole && several ? wide : []).map(([f, title, end], i) => ({
      name: `${title}, every place`,
      hint: `.${end}`,
      apart: !i,
      run: () => void write(f, end, whole!.subject, whole!.name),
    })),
    ...extra.map((e, i) => (i ? e : { ...e, apart: true })),
  ]);
</script>

<Menu {entries} label="Save as">
  {#snippet trigger({ toggle })}
    <Button {small} icon={Download} {busy} onclick={toggle}>{word}</Button>
  {/snippet}
</Menu>
