// node web/gen/genframe.mjs: AeroXP's AeroBasic window frame (opaque, no glass; lab/ref/aeroxp/frame) for :root.aero-basic,
// embedded in web/aero.css (its section, replaced on each run)
import fs from 'fs'; import path from 'path';
import { fileURLToPath } from 'url';
const root = fileURLToPath(new URL('../..', import.meta.url));  // GlassLab
const cssFile = path.join(root, 'web/aero.css');
const parts = ['border-top-left', 'border-top-right', 'border-bottom-left', 'border-bottom-right', 'window-border', 'window-top-left',
  'window-top-right', 'window-top-base', 'window-bottom-left', 'window-bottom-right', 'window-bottom-base', 'window-bottom-cradle-left',
  'window-bottom-cradle-right', 'window-bottom-cradle-base', 'window-manager-atlas'];
let vars = '';
for (const p of parts) {
  const png = fs.readFileSync(path.join(root, 'lab/ref/aeroxp/frame', p + '.png'));
  vars += ` --axf-${p}:url(data:image/png;base64,${png.toString('base64')});\n`;
}
const B = ':root.aero-basic';
const css = `/* ==== AeroXP's Basic frame (the root's aero-basic class, which aeroFrame sets): AeroBasic's opaque WMP 11 frame, as AeroXP lays it out
   for Steam: 8 px borders, a 25 px title strip, a bottom bar with its cradle (69 px, fitted to VODKA's action bar), and its caption buttons' sprite (normal,
   hover, pressed rows). No glass under it. From lab/ref/aeroxp/frame ==== */
:root{\n${vars}}
${B}{background:#000!important}
${B} #aero-glass{display:none}
${B} body{background:var(--axf-border-top-left) 0 0 no-repeat,var(--axf-border-top-right) 100% 0 no-repeat,
 var(--axf-border-bottom-left) 0 100% no-repeat,var(--axf-border-bottom-right) 100% 100% no-repeat,
 var(--axf-window-top-left) 8px 0 no-repeat,var(--axf-window-top-right) calc(100% - 8px) 0 no-repeat,
 var(--axf-window-top-base) 8px 0/calc(100% - 16px) 25px no-repeat,
 var(--axf-window-border) 0 26px/8px calc(100% - 95px) no-repeat,var(--axf-window-border) 100% 26px/8px calc(100% - 95px) no-repeat,#000!important}
${B} .top{margin-left:8px!important;margin-right:8px!important}
${B} .canvas{margin-left:8px!important;margin-right:8px!important}
/* the status text starts past the cradle's left curve, which ends 255px left of the bar's middle (the bar is the window
   less 16px; the text otherwise starts 181px into it) */
${B} .foot-status{margin-inline-start:max(0px,calc(50vw - 424px))!important}
${B} .actionbar{margin:0 8px!important;border:0!important;border-radius:0!important;box-shadow:none!important;
 background:var(--axf-window-bottom-cradle-left) calc(50% - 300px) 100%/auto 100% no-repeat,var(--axf-window-bottom-cradle-right) calc(50% + 300px) 100%/auto 100% no-repeat,
  var(--axf-window-bottom-cradle-base) 50% 100%/512px 100% no-repeat,var(--axf-window-bottom-left) 0 100%/auto 100% no-repeat,
  var(--axf-window-bottom-right) 100% 100%/auto 100% no-repeat,var(--axf-window-bottom-base) 0 100%/100% 100% no-repeat!important}
/* caption buttons from AeroXP's sprite, side by side, in place of GlassLab's */
${B} .win-controls{padding:0!important;margin-inline-end:8px;border-radius:0;background:none!important}
${B} .win-controls::before,${B} .win-controls::after,${B} .win-btn::before,${B} .win-btn::after{display:none}
${B} .win-btn,${B} .win-btn:hover,${B} .win-btn:active{height:20px!important;margin:0!important;border-radius:0!important;box-shadow:none!important;
 background:var(--axf-window-manager-atlas) 0 0 no-repeat!important}
${B} .win-btn svg{visibility:hidden}
${B} .win-btn[data-action=win-min]{width:26px!important;background-position:0 0!important}
${B} .win-btn[data-action=win-min]:hover{background-position:0 -20px!important}
${B} .win-btn[data-action=win-min]:active{background-position:0 -40px!important}
${B} .win-btn[data-action=win-max]{width:25px!important;background-position:-51px 0!important}
${B} .win-btn[data-action=win-max]:hover{background-position:-51px -20px!important}
${B} .win-btn[data-action=win-max]:active{background-position:-51px -40px!important}
${B} .win-btn.close{width:44px!important;background-position:-76px 0!important}
${B} .win-btn.close:hover{background-position:-76px -20px!important}
${B} .win-btn.close:active{background-position:-76px -40px!important}
/* ==== end AeroXP Basic ==== */
`;
const old = fs.readFileSync(cssFile, 'utf8').replace(/\r\n/g, '\n');
const end = '/* ==== end AeroXP Basic ==== */\n';
const a = old.indexOf("/* ==== AeroXP's Basic frame"), b = old.indexOf(end);
if (a < 0 || b < a) throw new Error('section not found');
fs.writeFileSync(cssFile, old.slice(0, a) + css + old.slice(b + end.length));
console.log('ok', (css.length / 1024).toFixed(1) + ' KiB');
