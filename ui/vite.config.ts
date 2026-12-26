import { mkdirSync, writeFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { svelte } from '@sveltejs/vite-plugin-svelte';
import tailwind from '@tailwindcss/vite';
import type { Plugin } from 'vite';
import { defineConfig } from 'vitest/config';

// `vertex serve --port 8791` answers requests while the interface is worked on.
const core = process.env.VERTEX_CORE ?? 'http://127.0.0.1:8791';
const proxy = { target: core, changeOrigin: true };

/** Writes down which packages went into the interface, for `scripts/parts.mjs`. */
const parts: Plugin = {
  name: 'parts',
  apply: 'build',
  generateBundle(_, bundle) {
    const used = Object.values(bundle).flatMap((b) =>
      b.type === 'chunk' ? Object.keys(b.modules) : b.originalFileNames,
    );
    const names = used.flatMap((f) => /.*node_modules[\\/]((?:@[^\\/]+[\\/])?[^\\/]+)/.exec(f)?.[1] ?? []);
    const folder = fileURLToPath(new URL('../target/parts/', import.meta.url));
    mkdirSync(folder, { recursive: true });
    const all = [...new Set(names.map((n) => n.replace('\\', '/')))].sort();
    writeFileSync(`${folder}interface.json`, JSON.stringify(all));
  },
};

export default defineConfig({
  plugins: [svelte(), tailwind(), parts],
  resolve: {
    alias: { $lib: fileURLToPath(new URL('./src/lib', import.meta.url)) },
    ...(process.env.VITEST ? { conditions: ['browser'] } : {}),
  },
  // Icons are single files. Bundling them while working reloads the page for each new one.
  optimizeDeps: { exclude: ['@lucide/svelte'] },
  server: { port: 5199, strictPort: true, proxy: { '/rpc': proxy, '/events': proxy } },
  build: {
    target: ['chrome120', 'safari17', 'firefox128'],
    // Nothing is fetched over a network, so sizes matter less than for a site.
    chunkSizeWarningLimit: 900,
  },
  test: {
    environment: 'happy-dom',
    include: ['src/**/*.test.ts'],
    setupFiles: ['src/testing/setup.ts'],
  },
});
