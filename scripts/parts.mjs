// Collects what VERTEX is made of: every component in the programs, with its
// licence for people (licences.txt) and as a list for scanners (vertex.cdx.json,
// CycloneDX). Needs the interface to be built first.
//
//   node scripts/parts.mjs [folder]

import { execFileSync } from "node:child_process";
import { createHash, randomUUID } from "node:crypto";
import {
  existsSync,
  mkdirSync,
  readdirSync,
  readFileSync,
  statSync,
  writeFileSync,
} from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const root = resolve(dirname(fileURLToPath(import.meta.url)), "..");
const out = resolve(process.argv[2] ?? join(root, "target/parts"));
const json = (path) => JSON.parse(readFileSync(path, "utf8"));
const run = (...line) =>
  execFileSync(line[0], line.slice(1), {
    cwd: root,
    encoding: "utf8",
    maxBuffer: 1 << 28,
  });

/** @typedef {{ name: string, version: string, licence: string, from: string, folder: string,
 *   purl: string, sha256?: string, needs: string[], ours?: boolean }} Part */

/** The crates that are linked into the programs, not those that only build them. */
function crates() {
  const host = /host: (\S+)/.exec(run("rustc", "-vV"))[1];
  const meta = JSON.parse(
    run(
      "cargo",
      "metadata",
      "--locked",
      "--format-version",
      "1",
      "--filter-platform",
      host,
    ),
  );
  const sums = new Map(
    [
      ...readFileSync(join(root, "Cargo.lock"), "utf8").matchAll(
        /name = "(.+)"\nversion = "(.+)"\n(?:source = .+\n)?checksum = "(.+)"/g,
      ),
    ].map((m) => [`${m[1]} ${m[2]}`, m[3]]),
  );
  const packages = new Map(meta.packages.map((p) => [p.id, p]));
  const nodes = new Map(meta.resolve.nodes.map((n) => [n.id, n]));
  const next = meta.packages
    .filter((p) => ["vertex-desktop", "vertex-cli"].includes(p.name))
    .map((p) => p.id);
  const seen = new Map();
  while (next.length) {
    const id = next.pop();
    if (seen.has(id)) continue;
    const p = packages.get(id);
    // A macro runs while the program is built and is not part of it.
    if (p.targets.some((t) => t.kind.includes("proc-macro"))) continue;
    const needs = nodes
      .get(id)
      .deps.filter((d) => d.dep_kinds.some((k) => k.kind === null))
      .map((d) => d.pkg);
    next.push(...needs);
    seen.set(id, {
      name: p.name,
      version: p.version,
      licence: (p.license ?? "see the text").replaceAll("/", " OR "),
      from: p.repository ?? `https://crates.io/crates/${p.name}`,
      folder: dirname(p.manifest_path),
      purl: `pkg:cargo/${p.name}@${p.version}`,
      sha256: sums.get(`${p.name} ${p.version}`),
      needs,
      ours: p.source === null,
    });
  }
  const purl = (id) => seen.get(id)?.purl;
  return [...seen.values()].map((p) => ({
    ...p,
    needs: p.needs.map(purl).filter(Boolean),
  }));
}

/** The packages the build of the interface took something from. */
function packages() {
  const list = join(root, "target/parts/interface.json");
  if (!existsSync(list))
    throw new Error("Build the interface first: npm run build");
  // Its style sheet starts with the one of this.
  const names = new Set([...json(list), "tailwindcss"]);
  return [...names].map((name) => {
    const folder = join(root, "ui/node_modules", name);
    const p = json(join(folder, "package.json"));
    const from =
      typeof p.repository === "string"
        ? p.repository
        : (p.repository?.url ?? p.homepage ?? "");
    return {
      name,
      version: p.version,
      licence: p.license,
      from: from.replace(/^git\+|\.git$/g, ""),
      folder,
      purl: `pkg:npm/${name.replace("@", "%40")}@${p.version}`,
      needs: Object.keys(p.dependencies ?? {})
        .filter((n) => names.has(n))
        .map(
          (n) =>
            `pkg:npm/${n.replace("@", "%40")}@${json(join(root, "ui/node_modules", n, "package.json")).version}`,
        ),
    };
  });
}

/** The licence texts in a folder. Of several to choose from, the shortest one that is offered. */
function texts(part) {
  const named = /^(licen[cs]e|copying|copyright|notice|unlicense)/i;
  const inside = (folder) =>
    readdirSync(folder)
      .filter((f) => named.test(f) && statSync(join(folder, f)).isFile())
      .map((f) => join(folder, f));
  let files = inside(part.folder);
  // Bundled libraries keep theirs one folder further down.
  for (const f of part.name.endsWith("-sys") ? readdirSync(part.folder) : []) {
    const folder = join(part.folder, f);
    if (statSync(folder).isDirectory()) files.push(...inside(folder));
  }
  if (/\bOR\b/.test(part.licence) && /\bMIT\b/.test(part.licence)) {
    const mit = files.filter((f) => /mit/i.test(f.slice(part.folder.length)));
    if (mit.length) files = mit;
  }
  return files
    .map((f) => readFileSync(f, "utf8").replaceAll("\r\n", "\n").trim())
    .filter(Boolean);
}

const all = [...crates(), ...packages()].sort(
  (a, b) => a.name.localeCompare(b.name) || a.version.localeCompare(b.version),
);
const others = all.filter((p) => !p.ours);

const byText = new Map();
const without = [];
for (const p of others) {
  const found = texts(p);
  if (!found.length) without.push(p);
  for (const t of found) {
    // The same text is often only broken into lines differently.
    const key = createHash("sha256")
      .update(t.replaceAll(/\s+/g, " "))
      .digest("hex");
    const entry = byText.get(key) ?? { text: t, parts: [] };
    entry.parts.push(p);
    byText.set(key, entry);
  }
}
const own = json(join(root, "ui/package.json")).version;
const line = "=".repeat(78);
const one = (p) => `  ${p.name} ${p.version}  (${p.licence})  ${p.from}`;
const lines = [
  `VERTEX ${own}`,
  "",
  readFileSync(join(root, "LICENSE"), "utf8").trim(),
  "",
  line,
  `VERTEX contains ${others.length} components of others. Thank you to everybody who made them.`,
  line,
  ...others.map(one),
];
for (const { text, parts } of [...byText.values()].sort(
  (a, b) => b.parts.length - a.parts.length,
)) {
  lines.push(
    "",
    line,
    "This applies to:",
    "",
    ...parts.map((p) => `  ${p.name} ${p.version}`),
    line,
    "",
    text,
  );
}
if (without.length) {
  lines.push(
    "",
    line,
    "These come without a text of their own. Their authors name the licence:",
    line,
    "",
    ...without.map(one),
  );
}

const component = (p, type) => ({
  type,
  "bom-ref": p.purl,
  name: p.name,
  version: p.version,
  purl: p.purl,
  ...(p.licence ? { licenses: [{ expression: p.licence }] } : {}),
  ...(p.sha256 ? { hashes: [{ alg: "SHA-256", content: p.sha256 }] } : {}),
  ...(/^https:/.test(p.from)
    ? { externalReferences: [{ type: "vcs", url: p.from }] }
    : {}),
});
const roots = all
  .filter((p) => ["vertex-desktop", "vertex-cli"].includes(p.name))
  .map((p) => p.purl);
const program = `pkg:github/gh0stinthemirr0r/VERTEX@${own}`;
const bom = {
  bomFormat: "CycloneDX",
  specVersion: "1.6",
  serialNumber: `urn:uuid:${randomUUID()}`,
  version: 1,
  metadata: {
    timestamp: new Date().toISOString(),
    component: {
      type: "application",
      "bom-ref": program,
      name: "VERTEX",
      version: own,
      purl: program,
      licenses: [{ expression: "MIT" }],
    },
  },
  components: all.map((p) => component(p, "library")),
  dependencies: [
    {
      ref: program,
      dependsOn: [
        ...roots,
        ...all.filter((p) => p.purl.startsWith("pkg:npm/")).map((p) => p.purl),
      ],
    },
    ...all.map((p) => ({ ref: p.purl, dependsOn: [...new Set(p.needs)] })),
  ],
};

mkdirSync(out, { recursive: true });
writeFileSync(join(out, "licences.txt"), lines.join("\n") + "\n");
writeFileSync(
  join(out, "vertex.cdx.json"),
  JSON.stringify(bom, null, 1) + "\n",
);
console.log(
  `${others.length} components of others, ${byText.size} licence texts, ${without.length} without one, in ${out}`,
);
