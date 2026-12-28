// Packs files (a Map of name to bytes) into <to>.bin, each deflated and same ones stored once, and `index`, where each is in it
import fs from 'fs'; import zlib from 'zlib';
export function pack(files, to, index, by) {
  const parts = [], seen = new Map(); let at = 0, rows = '';
  for (const name of [...files.keys()].sort()) {  // by code unit, as Rust compares names without surrogates: it looks them up by halves
    const key = files.get(name).toString('latin1');
    if (!seen.has(key)) {
      const z = zlib.deflateRawSync(files.get(name), { level: 9 });
      seen.set(key, [at, z.length]); parts.push(z); at += z.length;
    }
    rows += `    (${JSON.stringify(name)}, ${seen.get(key).join(', ')}),\n`;
  }
  fs.writeFileSync(`${to}.bin`, Buffer.concat(parts));
  fs.writeFileSync(index, `// made by web/gen/${by}: name, where it starts in ${to.split(/[\\/]/).pop()}.bin, its length there\n&[\n${rows}]\n`);
  console.log(to.split(/[\\/]/).pop(), files.size, 'files,', at, 'bytes');
}
