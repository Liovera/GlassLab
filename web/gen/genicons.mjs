// node web/gen/genicons.mjs: AeroXP's icons and green Play orb (lab/ref/aeroxp) embedded in web/aero.css (its AeroXP
// section, replaced on each run)
import fs from 'fs'; import path from 'path';
import { fileURLToPath } from 'url';
const root = fileURLToPath(new URL('../..', import.meta.url));  // GlassLab
const cssFile = path.join(root, 'web/aero.css');
// name: [AeroXP image it was, VODKA 0.8.1 icon(s) it replaces, by the start of a path's d]
const icons = {
  clock: ['217', ['M8 5v3.2l2 1.3']], tick: ['218', ['m3.5 8.4 3 3 6-6.4']], shield: ['319', ['M8 2 13 4v4c0']],
  refresh: ['172', ['M13 8a5 5 0 1 1-1.3-3.4L13 6']], down: ['168', ['M8 2.5v7.8M5 7.5']], up: ['167', ['M8 10.5V2.7']],
  remove: ['313', ['M2.5 4.5h11M6 4.5V2.8']], rename: ['315', ['m3 10.5-.5 3 3-.5']], revert: ['345', ['M4 5.5H10a3.5']],
  options: ['321', ['M2.5 4.2h11M2.5 8h11']], mods: ['344', ['M3 5.5h2.2a1.4']], copy: ['314', ['M10.5 5.5V3.7']],
  prepare: ['224', ['M8 2.2 13.5 5.4v5.2']], palette: ['329', ['M8 2.2a5.8 5.8 0 0 1 0 11.6V2.2Z']],
  orb: ['181', []], play: ['173', []], more: ['182', []],
};
let vars = '', rules = '';
for (const [name, [n, ds]] of Object.entries(icons)) {
  const png = fs.readFileSync(path.join(root, 'lab/ref/aeroxp', name + '.png'));
  vars += ` --ax-${name}:url(data:image/png;base64,${png.toString('base64')});\n`;
  if (ds.length) rules += ds.map(d => `.app-frame svg:has(>path[d^="${d}"])`).join(',') + `{--ax:var(--ax-${name})}\n`;
}
const css = `/* ==== AeroXP's icons and green Play orb (github.com/Sennanon87/AeroXP, its CSS's embedded images, in
   lab/ref/aeroxp). Each replaces a VODKA 0.8.1 line icon, found by its path ==== */
:root{\n${vars}}
${rules}.app-frame svg:is(${Object.values(icons).flatMap(([, d]) => d).map(d => `:has(>path[d^="${d}"])`).join(',')}){
 background:var(--ax) center/contain no-repeat;stroke:none!important;fill:none!important;color:transparent!important;min-width:16px;min-height:16px}
.app-frame svg:is(${Object.values(icons).flatMap(([, d]) => d).map(d => `:has(>path[d^="${d}"])`).join(',')})>*{display:none}
/* Play: AeroXP's green orb (normal, hover, pressed down its sprite) with a white play glyph, and the label beside it;
   only the orb takes clicks: the label and the space round it let them through */
.launch-group{gap:6px!important;align-items:center}
.btn.primary.btn-launch,.btn.primary.btn-launch:hover:not(:disabled),.btn.primary.btn-launch:active:not(:disabled),.btn.primary.btn-launch:disabled{
 height:48px!important;min-width:0;padding:0 14px 0 2px!important;gap:10px!important;border:0!important;border-radius:24px!important;
 background:transparent!important;box-shadow:none!important;color:#fff!important;opacity:1!important;
 font:300 20px/1 "Segoe UI",system-ui,sans-serif!important;text-transform:none!important;letter-spacing:0!important;text-shadow:0 0 8px #8fe04a80,0 1px 1px #000}
.btn.primary.btn-launch svg{width:44px!important;height:44px!important;flex:none;padding:0!important;border-radius:50%;
 background:var(--ax-play) 56% 50%/22px no-repeat,var(--ax-orb) 0 0/44px 132px no-repeat;stroke:none;fill:none!important;color:transparent!important;
 box-shadow:0 0 10px #7fd23a70;transition:box-shadow .3s}
.btn.primary.btn-launch{pointer-events:none!important}
.btn.primary.btn-launch svg{pointer-events:auto!important;cursor:pointer}
.btn.primary.btn-launch:disabled svg{cursor:default}
.btn.primary.btn-launch svg>*{display:none}
.btn.primary.btn-launch:hover:not(:disabled) svg{background-position:56% 50%,0 -44px;box-shadow:0 0 16px #9cf04ab0;transition-duration:.15s}
.btn.primary.btn-launch:hover:not(:disabled){text-shadow:0 0 10px #b4ff6a,0 1px 1px #000}
.btn.primary.btn-launch:active:not(:disabled) svg{background-position:56% 50%,0 -88px}
/* running: the orb turns red with a stop square; unavailable: grey */
.btn.primary.btn-launch.is-running svg{background:linear-gradient(#fff,#d8d8d8) center/14px 14px no-repeat,var(--ax-orb) 0 0/44px 132px no-repeat;filter:hue-rotate(-95deg) saturate(1.4);box-shadow:0 0 12px #ff5a3c90}
.btn.primary.btn-launch:disabled svg{filter:grayscale(1) brightness(.75);box-shadow:none}
.btn.primary.btn-launch:disabled{color:#8a9bb5!important;text-shadow:0 1px 1px #000}
/* more launch options: AeroXP's small dark arrow orb */
#launch-more,#launch-more:hover:not(:disabled),#launch-more:active:not(:disabled){width:19px!important;height:20px!important;min-width:0!important;padding:0!important;border:0!important;
 border-radius:50%!important;background:var(--ax-more) 0 0/19px 60px no-repeat!important;box-shadow:none!important}
#launch-more:hover:not(:disabled){background-position:0 -40px!important}
#launch-more:active:not(:disabled){background-position:0 -20px!important}
#launch-more:disabled{opacity:.4!important}
#launch-more svg{display:none}
/* ==== end AeroXP ==== */
`;
const old = fs.readFileSync(cssFile, 'utf8').replace(/\r\n/g, '\n');
const end = '/* ==== end AeroXP ==== */\n';
const a = old.indexOf("/* ==== AeroXP's icons"), b = old.indexOf(end);
if (a < 0 || b < a) throw new Error('section not found');
fs.writeFileSync(cssFile, old.slice(0, a) + css + old.slice(b + end.length));
console.log('ok', (css.length / 1024).toFixed(1) + ' KiB');
