// Starts the core with its lab for work on the interface: nothing is kept, and
// the token is a fixed one that only ever opens this throwaway instance.

import { spawn } from 'node:child_process';
import { copyFileSync, existsSync, mkdirSync, statSync } from 'node:fs';
import { fileURLToPath } from 'node:url';

const root = fileURLToPath(new URL('../..', import.meta.url));
const end = process.platform === 'win32' ? '.exe' : '';
const built = ['release', 'debug'].map((p) => `${root}target/${p}/vertex${end}`).filter(existsSync);
const newest = built.sort((a, b) => statSync(b).mtimeMs - statSync(a).mtimeMs)[0];
if (!newest) {
  console.error('Build the core first: cargo build -p vertex-cli');
  process.exit(1);
}
// A copy runs, so that the next build can replace the program meanwhile.
const program = `${root}target/serve/vertex${end}`;
mkdirSync(`${root}target/serve`, { recursive: true });
copyFileSync(newest, program);

const token = process.env.VERTEX_TOKEN ?? 'only-for-the-lab-on-this-computer';
// Vite serves the interface, so this only needs a folder to exist.
const args = [
  'serve',
  '--temporary',
  '--lab',
  '--port',
  '8791',
  '--ui',
  `${root}ui/public`,
  ...process.argv.slice(2),
];
const core = spawn(program, args, { stdio: 'inherit', env: { ...process.env, VERTEX_TOKEN: token } });
core.on('exit', (code) => process.exit(code ?? 1));
for (const signal of ['SIGINT', 'SIGTERM']) process.on(signal, () => core.kill());
console.log(`Interface: http://127.0.0.1:5199/#token=${token}`);
