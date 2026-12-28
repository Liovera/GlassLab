// node web/gen/genicons-sets.mjs <folder>: packs each folder in it (<folder>/vista/shell32_16.ico ...) into
// src/icons/<set>.bin and <set>.rs. A set new here also needs its line in src/icons.rs.
import fs from 'fs'; import path from 'path'; import { fileURLToPath } from 'url'; import { pack } from './pack.mjs';
const to = fileURLToPath(new URL('../../src/icons/', import.meta.url)), from = process.argv[2];
for (const set of fs.readdirSync(from).sort()) {
  const files = new Map();
  for (const f of fs.readdirSync(path.join(from, set), { recursive: true })) {
    const file = path.join(from, set, f), name = f.replaceAll('\\', '/');
    if (!fs.statSync(file).isFile()) continue;
    if (/[\ud800-\udfff]/.test(name)) throw new Error(`${set}/${name}: Rust would sort this name otherwise`);
    files.set(name, fs.readFileSync(file));
  }
  pack(files, to + set, `${to}${set}.rs`, 'genicons-sets.mjs');
}
