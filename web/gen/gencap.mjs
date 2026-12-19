// node web/gen/gencap.mjs: ui/aero.slint's CaptionButton(s) as CSS, spliced into web/aero.css's caption section
import fs from 'fs'; import path from 'path';
import { fileURLToPath } from 'url';
const root = fileURLToPath(new URL('../..', import.meta.url));  // GlassLab
const slint = path.join(root, 'ui/aero.slint'), cssFile = path.join(root, 'web/aero.css');
const s = fs.readFileSync(slint, 'utf8');
const grads = part => { const out = []; const re = /@(linear|radial)-gradient\(/g; let m;
  while ((m = re.exec(part))) { let d = 0, i = m.index + 1; for (; i < part.length; i++) { if (part[i] == '(') d++; if (part[i] == ')' && !--d) break; }
    out.push(part.slice(m.index + 1, i + 1).replace(/\s+/g, ' ')); } return out; };
const B = grads(s.slice(s.indexOf('component CaptionButton inherits'), s.indexOf('component CaptionGlow')));
const G = grads(s.slice(s.indexOf('component CaptionButtons inherits'), s.indexOf('component CaptionButtons inherits') + 9000).split('min := CaptionButton')[0] + s.slice(s.indexOf('min := CaptionButton')).split('max := CaptionButton')[1].split('close := CaptionButton')[0]);
const Gdiv = grads(s.slice(s.indexOf('min := CaptionButton'), s.indexOf('close := CaptionButton')));
if (B.length != 29 || G.length < 2 || Gdiv.length != 4) throw new Error(`gradients: ${B.length} ${G.length} ${Gdiv.length}`);
const paths = [...s.slice(s.indexOf('component CaptionButton inherits')).matchAll(/commands: "([^"]+)"/g)].slice(0, 6).map(m => m[1]);
// a slint gradient's stops as SVG <stop>s
const stops = g => g.replace(/^linear-gradient\(180deg, /, '').slice(0, -1).split(', ').map(t => { const [c, o] = t.split(' '); return `<stop offset="${o}" stop-color="${c}"/>`; }).join('');
const svg = (w, h, body, grad) => 'url("data:image/svg+xml,' + encodeURIComponent(`<svg xmlns="http://www.w3.org/2000/svg" width="${w}" height="${h}" viewBox="0 0 ${w} ${h}" shape-rendering="crispEdges"><defs><linearGradient id="g" x1="0" y1="0" x2="0" y2="1">${stops(grad)}</linearGradient></defs>${body}</svg>`) + '")';
const O = '#55565e';
const glyphs = small => {
  const h = small ? 18 : 23;
  const [mx, my, mw] = small ? [8, 9, 12] : [11, 12, 13];
  const min = svg(small ? 27 : 34, h, `<rect x="${mx}" y="${my}" width="${mw}" height="5" fill="${O}"/><rect x="${mx + 1}" y="${my + 1}" width="${mw - 2}" height="3" fill="url(#g)"/>`, B[25]);
  const [xx, xy, xw, xh, b] = small ? [7, 4, 12, 10, 2] : [9, 5, 14, 12, 3];
  const ring = (x, y, w, h, t) => `M${x} ${y}h${w}v${h}h${-w}zM${x + t} ${y + t}v${h - 2 * t}h${w - 2 * t}v${-(h - 2 * t)}z`;
  const max = svg(small ? 26 : 32, h, `<path d="${ring(xx, xy, xw, xh, 1)}" fill="${O}"/><path d="${ring(xx + 1, xy + 1, xw - 2, xh - 2, b)}" fill="url(#g)"/><path d="${ring(xx + 1 + b, xy + 1 + b, 6, 4, 1)}" fill="${O}"/>`, B[26]);
  const [cx, cy, p] = small ? [18, 4, 0] : [23, 5, 3];
  const close = svg(small ? 46 : 58, h, `<g transform="translate(${cx} ${cy})"><path d="${paths[p]}" fill="${O}80"/><path d="${paths[p + 1]}" fill="${O}"/><path d="${paths[p + 2]}" fill="url(#g)"/></g>`, B[small ? 27 : 28]);
  return { min, max, close };
};
const set = small => { const i = small ? 0 : 1, g = glyphs(small);
  return `--cb-h:${small ? 18 : 23};--cb-wmin:${small ? 27 : 34};--cb-wmax:${small ? 26 : 32};--cb-wclose:${small ? 46 : 58};--cb-r:${small ? 3 : 4};--cb-ri:${small ? 2 : 3};--cb-rl:${small ? 4 : 5};
 --cb-bg-close:${B[0 + i]};--cb-bg-max:${B[2 + i]};--cb-bg-min:${B[4 + i]};
 --cb-lc-close:${B[7 + i]};--cb-lc-max:${B[9 + i]};--cb-lc-min:${B[11 + i]};--cb-rc-close:${B[13 + i]};--cb-rc-max:${B[15 + i]};--cb-rc-min:${B[17 + i]};
 --cb-div:${Gdiv[0 + i]};--cb-div-close:${Gdiv[2 + i]};
 --cb-g-min:${g.min};--cb-g-max:${g.max};--cb-g-close:${g.close}`; };
const px = n => `calc(${n}*var(--phx,1px))`;
const css = `/* ---- caption buttons: GlassLab's CaptionButtons, generated from ui/aero.slint (web/gen/gencap.mjs): Windows 7's 96 dpi set
   below 125 %, its 120 dpi set from 125 %, in physical pixels (--phx, set from devicePixelRatio) ---- */
@media (max-resolution:1.235dppx){:root{${set(true)}}}
@media (min-resolution:1.24dppx){:root{${set(false)}}}
.titlebar{align-items:flex-start;height:26px!important;overflow:visible!important}
.win-controls{position:relative;display:flex!important;gap:0!important;margin-inline-end:7px;padding:${px(1)}!important;overflow:visible!important;
 height:auto!important;border-radius:0 0 ${px('var(--cb-r)')} ${px('var(--cb-r)')};
 background:var(--cb-div) ${px('(1 + var(--cb-wmin))')} ${px(1)}/${px(1)} ${px('var(--cb-h)')} no-repeat,
  var(--cb-div-close) ${px('(2 + var(--cb-wmin) + var(--cb-wmax))')} ${px(1)}/${px(1)} ${px('var(--cb-h)')} no-repeat!important}
/* the dark outline (reddish round close) and the light line round it */
.win-controls::before,.win-controls::after{content:"";position:absolute;pointer-events:none;border-radius:inherit}
.win-controls::before{inset:0;padding:${px(1)};
 background:${G[1]} right/${px('(var(--cb-wclose) + 2)')} 100% no-repeat,${G[0]};
 -webkit-mask:linear-gradient(#000 0 0) content-box exclude,linear-gradient(#000 0 0);mask:linear-gradient(#000 0 0) content-box exclude,linear-gradient(#000 0 0)}
.win-controls::after{inset:${px(-2)} ${px(-1)} ${px(-1)};border:${px(1)} solid #d1cecd;border-top:0;border-radius:0 0 ${px('var(--cb-rl)')} ${px('var(--cb-rl)')}}
.win-btn,.win-btn:hover,.win-btn:active{position:relative;z-index:1;flex:none!important;padding:0!important;margin:0 ${px(1)} 0 0!important;border:0!important;border-radius:0!important;
 overflow:hidden;opacity:1!important;filter:none!important;transform:none!important;height:${px('var(--cb-h)')}!important;min-height:0!important;transition:box-shadow .3s!important}
.win-btn[data-action=win-min]{width:${px('var(--cb-wmin)')}!important;
 background:var(--cb-lc-min) left/${px(1)} 100% no-repeat,var(--cb-rc-min) right/${px(1)} 100% no-repeat,var(--cb-bg-min)!important;border-bottom-left-radius:${px('var(--cb-ri)')}!important}
.win-btn[data-action=win-max]{width:${px('var(--cb-wmax)')}!important;
 background:var(--cb-lc-max) left/${px(1)} 100% no-repeat,var(--cb-rc-max) right/${px(1)} 100% no-repeat,var(--cb-bg-max)!important}
.win-btn.close{width:${px('var(--cb-wclose)')}!important;margin:0!important;border-bottom-right-radius:${px('var(--cb-ri)')}!important;
 background:var(--cb-lc-close) left/${px(1)} 100% no-repeat,var(--cb-rc-close) right/${px(1)} 100% no-repeat,${B[6]},var(--cb-bg-close)!important}
/* hover: brighter, a glow rising from the bottom edge, and one round the button over the frame; pressed: darker */
.win-btn::before,.win-btn::after{content:"";position:absolute;inset:0;opacity:0;transition:opacity .3s;pointer-events:none}
.win-btn::before{background:${B[22]} 0 ${px('(.3 * var(--cb-h))')}/100% 140% no-repeat,${B[20]}}
.win-btn.close::before{background:${B[21]} 0 ${px('(.3 * var(--cb-h))')}/100% 140% no-repeat,${B[19]}}
.win-btn::after{background:${B[24]}}
.win-btn.close::after{background:${B[23]}}
.win-btn:hover::before,.win-btn:active::after{opacity:1;transition-duration:.15s}
.win-btn:hover{box-shadow:0 ${px(2)} 9px ${px(1)} #4cc8ffe6!important;transition-duration:.15s!important}
.win-btn.close:hover{box-shadow:0 ${px(2)} 9px ${px(1)} #ff7a50!important}
.win-btn svg{position:absolute;inset:0;z-index:1;width:100%!important;height:100%!important;filter:none!important;background:0 0/100% 100% no-repeat}
.win-btn svg>*{display:none}
.win-btn:disabled svg{opacity:.35}
.win-btn[data-action=win-min] svg{background-image:var(--cb-g-min)}
.win-btn[data-action=win-max] svg{background-image:var(--cb-g-max)}
.win-btn.close svg{background-image:var(--cb-g-close)}
`;
const old = fs.readFileSync(cssFile, 'utf8').replace(/\r\n/g, '\n');
const a = old.indexOf('/* ---- caption buttons'), b = old.indexOf('/* ---- VODKA\'s top bar');
if (a < 0 || b < 0) throw new Error('section not found');
fs.writeFileSync(cssFile, old.slice(0, a) + css + '\n' + old.slice(b));
console.log('ok', css.length);
