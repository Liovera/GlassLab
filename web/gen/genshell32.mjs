// node web/gen/genshell32.mjs <folder>: packs a folder of extracted Windows resources (<folder>/shell32.dll/16.ico ...)
// into src/shell32.bin, each file deflated and same ones stored once, and src/shell32_index.rs, where each is in it.
// The icons that aren't Windows' own are folders beside those, as <folder>/communication/discord2.ico.
// x.dll.mun is packed as x.dll: Windows keeps x.dll's own resources there
import fs from 'fs'; import path from 'path';
import { fileURLToPath } from 'url'; import { pack } from './pack.mjs';
const src = fileURLToPath(new URL('../../src', import.meta.url)), from = process.argv[2];
// Windows 10's flat ones, left out: they don't go with Aero
const out = new Set(['mmres.dll/3052.ico', ...[1400, 1401, 1402, 1403, 1404, 1405, 5402, 5403, 5404, 5405, 5406, 5407, 5408, 5409, 5411, 5412,
  8224, 8240].map(n => `imageres.dll/${n}.ico`)]);
const files = new Map();
for (const d of fs.readdirSync(from).sort()) for (const f of fs.readdirSync(path.join(from, d))) {
  const name = `${d.replace(/\.mun$/, '')}/${f}`, b = fs.readFileSync(path.join(from, d, f));
  if (out.has(name)) continue;
  if (files.has(name) && !files.get(name).equals(b)) throw new Error(`${name}: two different files`);
  files.set(name, b);
}
pack(files, path.join(src, 'shell32'), path.join(src, 'shell32_index.rs'), 'genshell32.mjs');
