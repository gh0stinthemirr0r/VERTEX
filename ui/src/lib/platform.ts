// The two places this interface runs in: the desktop program, and a browser
// that talks to `vertex serve`. Nothing else knows the difference.

import type { AppEvent, Fault, FileIn, FileOut } from './contract';

export const isDesktop = '__TAURI_INTERNALS__' in globalThis;

export const isMac = navigator.userAgent.includes('Mac');

/** A request that failed, with what is needed to act on it. */
export class RpcFault extends Error implements Fault {
  readonly kind: Fault['kind'];
  readonly fingerprint: string | null;
  readonly certificate: Fault['certificate'];

  constructor(f: Fault) {
    super(f.message);
    this.kind = f.kind;
    this.fingerprint = f.fingerprint;
    this.certificate = f.certificate;
  }

  static from(e: unknown): RpcFault {
    if (e instanceof RpcFault) return e;
    if (typeof e === 'object' && e && 'kind' in e && 'message' in e) return new RpcFault(e as Fault);
    const message = e instanceof Error ? e.message : String(e);
    return new RpcFault({ kind: 'internal', message, fingerprint: null, certificate: null });
  }
}

// ---------------------------------------------------------------- requests ---

let token = '';

function readToken() {
  const given = new URLSearchParams(location.hash.slice(1)).get('token');
  if (given) {
    // Out of the address, so that it is not copied along with a link.
    history.replaceState(null, '', `${location.pathname}#/`);
    sessionStorage.setItem('vertex-token', given);
  }
  token = given ?? sessionStorage.getItem('vertex-token') ?? '';
}

if (!isDesktop) readToken();

const gone = () =>
  new RpcFault({
    kind: 'unreachable',
    message: 'VERTEX does not answer. Start it again and open the address it prints.',
    fingerprint: null,
    certificate: null,
  });

export async function send(method: string, params: unknown, id: string): Promise<unknown> {
  if (isDesktop) {
    const { invoke } = await import('@tauri-apps/api/core');
    try {
      return await invoke('rpc', { method, params, id });
    } catch (e) {
      throw RpcFault.from(e);
    }
  }
  let answer: Response;
  try {
    answer = await fetch(`/rpc/${method}`, {
      method: 'POST',
      headers: { authorization: `Bearer ${token}`, 'x-call': id },
      body: JSON.stringify(params),
    });
  } catch {
    throw gone();
  }
  const body: unknown = await answer.json().catch(() => null);
  if (answer.ok) return body;
  throw body ? RpcFault.from(body) : gone();
}

/** Calls `heard` for everything the application says. `lost` is called when something may have been missed. */
export async function listen(heard: (e: AppEvent) => void, lost: () => void): Promise<void> {
  if (isDesktop) {
    const { Channel, invoke } = await import('@tauri-apps/api/core');
    // Several at a time, or nothing when some were missed.
    const channel = new Channel<AppEvent[] | null>((all) => {
      if (all) all.forEach(heard);
      else lost();
    });
    await invoke('listen', { channel });
    return;
  }
  const once = async () => {
    const answer = await fetch('/events', { headers: { authorization: `Bearer ${token}` } });
    if (!answer.ok || !answer.body) throw gone();
    const reader = answer.body.pipeThrough(new TextDecoderStream()).getReader();
    let rest = '';
    for (;;) {
      const { done, value } = await reader.read();
      if (done) return;
      const parts = (rest + value).split('\n\n');
      rest = parts.pop() ?? '';
      for (const part of parts) {
        if (part.startsWith('event: lost')) lost();
        else if (part.startsWith('data: ')) heard(JSON.parse(part.slice(6)) as AppEvent);
      }
    }
  };
  void (async () => {
    for (let pause = 500; ; pause = Math.min(pause * 2, 10_000)) {
      const start = Date.now();
      await once().catch(() => undefined);
      if (Date.now() - start > 5000) pause = 500;
      await new Promise((r) => setTimeout(r, pause));
      lost();
    }
  })();
}

// ------------------------------------------------------------------- files ---

export interface FileKind {
  name: string;
  extensions: string[];
}

function toBase64(bytes: Uint8Array): string {
  let text = '';
  for (let i = 0; i < bytes.length; i += 0x8000) {
    text += String.fromCharCode(...bytes.subarray(i, i + 0x8000));
  }
  return btoa(text);
}

export function fromBase64(data: string): Uint8Array<ArrayBuffer> {
  const text = atob(data);
  const bytes = new Uint8Array(text.length);
  for (let i = 0; i < text.length; i++) bytes[i] = text.charCodeAt(i);
  return bytes;
}

async function read(file: File): Promise<FileIn> {
  return { type: 'data', name: file.name, data: toBase64(new Uint8Array(await file.arrayBuffer())) };
}

export function fileName(f: FileIn): string {
  return f.type === 'data' ? f.name : (f.path.split(/[\\/]/).pop() ?? f.path);
}

/** The text of a file somebody chooses. */
export function pickText(accept: string): Promise<string | null> {
  return new Promise((resolve) => {
    const input = document.createElement('input');
    input.type = 'file';
    input.accept = accept;
    input.addEventListener('change', () => resolve(input.files?.[0]?.text() ?? null));
    input.addEventListener('cancel', () => resolve(null));
    input.click();
  });
}

/** Lets somebody choose files. Empty when they changed their mind. */
export async function pickFiles(kinds: FileKind[], multiple = false): Promise<FileIn[]> {
  if (isDesktop) {
    const { open } = await import('@tauri-apps/plugin-dialog');
    const found = await open({ multiple, filters: [...kinds, { name: 'All files', extensions: ['*'] }] });
    return (Array.isArray(found) ? found : found ? [found] : []).map((path) => ({ type: 'path', path }));
  }
  return new Promise((resolve) => {
    const input = document.createElement('input');
    input.type = 'file';
    input.multiple = multiple;
    input.addEventListener('change', () => resolve(Promise.all([...(input.files ?? [])].map(read))));
    input.addEventListener('cancel', () => resolve([]));
    input.click();
  });
}

/** Asks where a new file should go. `null` when somebody changed their mind. Only on the desktop. */
export async function pickNewFile(name: string): Promise<string | null> {
  const { save } = await import('@tauri-apps/plugin-dialog');
  return save({ defaultPath: name });
}

/** Lets somebody choose a folder. `undefined` where only typing its name is possible. */
export async function pickFolder(): Promise<string | null | undefined> {
  if (!isDesktop) return undefined;
  const { open } = await import('@tauri-apps/plugin-dialog');
  return open({ directory: true });
}

/**
 * Asks where a file should go, has it written there, and returns where that
 * was. In a browser it becomes a download. `null` when somebody changed their mind.
 */
export async function saveFile(
  name: string,
  write: (path?: string) => Promise<FileOut>,
): Promise<string | null> {
  if (isDesktop) {
    const path = await pickNewFile(name);
    if (!path) return null;
    return (await write(path)).path ?? path;
  }
  const out = await write();
  if (out.data !== null) download(out.name || name, fromBase64(out.data));
  return out.name || name;
}

/** Saves text that only the window has. `null` when somebody changed their mind. */
export async function saveText(name: string, text: string): Promise<string | null> {
  if (isDesktop) {
    const { invoke } = await import('@tauri-apps/api/core');
    try {
      return await invoke<string | null>('save_text', { name, text });
    } catch (e) {
      throw RpcFault.from(e);
    }
  }
  download(name, new TextEncoder().encode(text));
  return name;
}

function download(name: string, bytes: Uint8Array<ArrayBuffer>) {
  const link = document.createElement('a');
  link.href = URL.createObjectURL(new Blob([bytes]));
  link.download = name;
  link.click();
  setTimeout(() => URL.revokeObjectURL(link.href), 10_000);
}

/** Tells about files that are dragged over the window and dropped on it. */
export function onDrop(over: (is: boolean) => void, dropped: (files: FileIn[]) => void): () => void {
  if (isDesktop) {
    let stop = () => {};
    let ended = false;
    void import('@tauri-apps/api/webview').then(async ({ getCurrentWebview }) => {
      stop = await getCurrentWebview().onDragDropEvent(({ payload }) => {
        over(payload.type === 'enter' || payload.type === 'over');
        if (payload.type === 'drop') dropped(payload.paths.map((path) => ({ type: 'path', path })));
      });
      if (ended) stop();
    });
    return () => {
      ended = true;
      stop();
    };
  }
  const hasFiles = (e: DragEvent) => e.dataTransfer?.types.includes('Files') ?? false;
  const enter = (e: DragEvent) => {
    if (!hasFiles(e)) return;
    e.preventDefault();
    over(true);
  };
  const leave = (e: DragEvent) => {
    if (!e.relatedTarget) over(false);
  };
  const drop = (e: DragEvent) => {
    if (!hasFiles(e)) return;
    e.preventDefault();
    over(false);
    void Promise.all([...(e.dataTransfer?.files ?? [])].map(read)).then(dropped);
  };
  addEventListener('dragover', enter);
  addEventListener('dragleave', leave);
  addEventListener('drop', drop);
  return () => {
    removeEventListener('dragover', enter);
    removeEventListener('dragleave', leave);
    removeEventListener('drop', drop);
  };
}

// ------------------------------------------------------------------ window ---

export type WindowStep = 'minimize' | 'toggleMaximize' | 'close';

export async function windowStep(step: WindowStep): Promise<void> {
  const { getCurrentWindow } = await import('@tauri-apps/api/window');
  await getCurrentWindow()[step]();
}

/** Asks before the window closes, whoever closes it. */
export function onClosing(may: () => Promise<boolean>): () => void {
  let stop = () => {};
  let ended = false;
  void import('@tauri-apps/api/window').then(async ({ getCurrentWindow }) => {
    stop = await getCurrentWindow().onCloseRequested(async (e) => {
      if (!(await may())) e.preventDefault();
    });
    if (ended) stop();
  });
  return () => {
    ended = true;
    stop();
  };
}

/** Tells whether the window fills the screen, now and whenever that changes. */
export function onMaximized(fn: (is: boolean) => void): () => void {
  let stop = () => {};
  let ended = false;
  void import('@tauri-apps/api/window').then(async ({ getCurrentWindow }) => {
    const here = getCurrentWindow();
    const look = async () => fn(await here.isMaximized());
    void look();
    stop = await here.onResized(() => void look());
    if (ended) stop();
  });
  return () => {
    ended = true;
    stop();
  };
}

/** Closes the program and opens it again. Only on the desktop. */
export async function restart(): Promise<void> {
  const { invoke } = await import('@tauri-apps/api/core');
  await invoke('restart');
}

/** Shows a file in the file manager. Only the desktop program can. */
export async function reveal(path: string): Promise<void> {
  const { invoke } = await import('@tauri-apps/api/core');
  await invoke('reveal', { path });
}
