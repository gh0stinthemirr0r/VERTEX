// Builds everything that is given to others and puts it into target/package:
// the installers of this system, the command line program, the list of what
// they are made of, and checksums.
//
//   node scripts/package.mjs

import { execFileSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import { copyFileSync, mkdirSync, readFileSync, readdirSync, rmSync, writeFileSync } from 'node:fs';
import { basename, dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

const root = resolve(dirname(fileURLToPath(import.meta.url)), '..');
const target = join(root, 'target');
const out = join(target, 'package');
const licences = join(target, 'parts/licences.txt');
const { version } = JSON.parse(readFileSync(join(root, 'ui/package.json'), 'utf8'));
const system = { win32: 'windows', darwin: 'macos' }[process.platform] ?? process.platform;

const node = (cwd, ...line) => run(cwd, process.execPath, ...line);
function run(cwd, program, ...line) {
  console.log(`\n> ${basename(program)} ${line.join(' ')}`);
  execFileSync(program, line, {
    cwd: join(root, cwd),
    stdio: 'inherit',
    env: { ...process.env, VERTEX_LICENCES: licences },
  });
}

node('ui', 'node_modules/vite/bin/vite.js', 'build');
node('.', 'scripts/parts.mjs');
run('.', 'cargo', 'build', '--release', '--locked', '-p', 'vertex-cli');
rmSync(join(target, 'release/bundle'), { recursive: true, force: true });
node('desktop', '../ui/node_modules/@tauri-apps/cli/tauri.js', 'build');

rmSync(out, { recursive: true, force: true });
mkdirSync(out, { recursive: true });
const bundles = join(target, 'release/bundle');
const wanted = /\.(exe|msi|dmg|deb|rpm|AppImage)$/;
for (const kind of readdirSync(bundles)) {
  for (const f of readdirSync(join(bundles, kind))) {
    if (wanted.test(f)) copyFileSync(join(bundles, kind, f), join(out, f.replaceAll(' ', '-')));
  }
}
const name = `vertex-${version}-${system}-${process.arch}`;
if (system === 'windows') {
  copyFileSync(join(target, 'release/vertex.exe'), join(out, `${name}.exe`));
} else {
  // Packed, because a plain file loses that it can be run when it is fetched.
  run('.', 'tar', '-czf', join(out, `${name}.tar.gz`), '-C', join(target, 'release'), 'vertex');
}
copyFileSync(licences, join(out, `${name}-licences.txt`));
copyFileSync(join(target, 'parts/vertex.cdx.json'), join(out, `${name}.cdx.json`));

const sums = readdirSync(out)
  .sort()
  .map((f) => `${createHash('sha256').update(readFileSync(join(out, f))).digest('hex')}  ${f}`);
writeFileSync(join(out, `SHA256SUMS-${system}-${process.arch}.txt`), sums.join('\n') + '\n');
console.log(`\n${sums.join('\n')}\n\nin ${out}`);
