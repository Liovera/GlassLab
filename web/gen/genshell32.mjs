// node web/gen/genshell32.mjs <folder>: packs a folder of extracted Windows resources (<folder>/shell32.dll/16.ico ...)
// into src/shell32.bin, each file deflated and same ones stored once, and src/shell32_index.rs, where each is in it.
// x.dll.mun is packed as x.dll: Windows keeps x.dll's own resources there
import fs from 'fs'; import path from 'path'; import zlib from 'zlib';
import { fileURLToPath } from 'url';
const src = fileURLToPath(new URL('../../src', import.meta.url)), from = process.argv[2];
const files = new Map();
for (const d of fs.readdirSync(from).sort()) for (const f of fs.readdirSync(path.join(from, d))) {
  const name = `${d.replace(/\.mun$/, '')}/${f}`, b = fs.readFileSync(path.join(from, d, f));
  if (files.has(name) && !files.get(name).equals(b)) throw new Error(`${name}: two different files`);
  files.set(name, b);
}
const parts = [], seen = new Map(); let at = 0, rows = '';
for (const name of [...files.keys()].sort()) {  // by code unit, as Rust compares ASCII names: it looks them up by halves
  const key = files.get(name).toString('latin1');
  if (!seen.has(key)) {
    const z = zlib.deflateRawSync(files.get(name), { level: 9 });
    seen.set(key, [at, z.length]); parts.push(z); at += z.length;
  }
  rows += `    (${JSON.stringify(name)}, ${seen.get(key).join(', ')}),\n`;
}
fs.writeFileSync(path.join(src, 'shell32.bin'), Buffer.concat(parts));
fs.writeFileSync(path.join(src, 'shell32_index.rs'), `// made by web/gen/genshell32.mjs: name, where it starts in shell32.bin, its length there\n&[\n${rows}]\n`);
console.log(files.size, 'files,', at, 'bytes');
