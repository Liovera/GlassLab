// GlassLab's glass for a web page (web/aero.css), run in it before its own scripts (see src/web.rs):
//   #aero-glass   a canvas under the page, drawn by aeroGlass(width, height, x, y, step, base64 RGBA): a backdrop from
//                 web::draw_js, in physical px from the page's top left; false while the page has no canvas yet
//   --phx         one physical pixel in CSS px, for what aero.css draws pixel for pixel (the caption buttons)
//   aeroFrame     aeroFrame(basic, color): AeroXP's opaque Basic frame, or the glass tinted "#rrggbb"
//   aeroPaused    set by the app while the window is hidden or minimized, which the page can't always tell: stops #aero-rays
//   web fonts  the page's own are dropped, for Windows 7's Segoe UI (aero.css)
//   data-aero-tag on VODKA's .row-tag tags: "green" for DLSS ones
//   #aero-intro   a startup intro over the page as it loads, paced like a console's boot (traced frame by frame from a
//                 recording): black, a wave of silk-like strands of light emerging, the logo (--aero-intro-logo) and word
//                 (--aero-intro-word) fading in on the wave, Aero blue rising behind, the logo going; then the strands
//                 glide into #aero-rays' ribbons as the page shows through, and hand over to them; ~6.5 s, a click or
//                 key skips it
//   #aero-rays    Vista / Media Center light: soft curved ribbons drifting across the page's .canvas, under its content
(() => {
  const root = () => document.documentElement;
  const phx = () => {
    root().style.setProperty('--phx', 1 / devicePixelRatio + 'px');
    matchMedia('(resolution:' + devicePixelRatio + 'dppx)').addEventListener('change', phx, { once: true });
  };
  // The light ribbons (#aero-rays), shared with the intro, which ends by gliding its strands into them. Each:
  // y where it starts and ends (share of the page area's height), bend, width, sway and fade period (s), phase, peak alpha
  const RIBBONS = [
    [1.05, 0.10, -0.55, 0.16, 23, 0.0, 0.55],
    [0.95, 0.30, -0.40, 0.09, 31, 1.7, 0.45],
    [1.15, -0.05, -0.70, 0.22, 37, 3.1, 0.35],
    [0.80, 0.45, -0.30, 0.06, 19, 4.4, 0.50],
    [1.25, 0.20, -0.85, 0.12, 29, 5.6, 0.30],
  ];
  // ribbon r at time t (s, from performance.now): its brightness, half width, ends and bend, in shares of the area's height
  const ribbon = (r, t) => {
    const [y0, y1, bend, width, period, phase, peak] = RIBBONS[r], k = (t / period) * 2 * Math.PI + phase, sway = 0.06 * Math.sin(k);
    return { fade: peak * (0.55 + 0.45 * Math.sin(k * 0.7)), half: width / 2, ya: y0 + sway, yb: y1 - sway, bend: bend * (1 + 0.15 * Math.cos(k * 1.3)) };
  };
  // its curve's control points, `off` across it: x in shares of the area's width, y of its height
  const ribbonCurve = (R, off) => [[-0.1, R.ya + off], [0.3, R.ya + R.bend + off * 1.4], [0.65, R.yb + R.bend * 0.35 + off * 0.7], [1.1, R.yb + off * 0.4]];
  const bezier = (p, s) => {
    const a = (1 - s) ** 3, b = 3 * s * (1 - s) ** 2, c = 3 * s * s * (1 - s), d = s ** 3;
    return [a * p[0][0] + b * p[1][0] + c * p[2][0] + d * p[3][0], a * p[0][1] + b * p[1][1] + c * p[2][1] + d * p[3][1]];
  };
  let raysIn = 1;   // how far the ribbons show: the intro holds them back until it hands over
  intro();
  // the page has no root yet when this runs
  const ready = () => {
    phx();
    if (document.getElementById('aero-glass')) return;
    const d = document.createElement('div');
    d.id = 'aero-glass';
    d.appendChild(document.createElement('canvas'));
    document.body.appendChild(d);
  };
  document.body ? ready() : document.addEventListener('DOMContentLoaded', ready);
  rays();
  // the page's own web fonts go, so the names it gives them fall to aero.css's Segoe UI faces (or the next font it
  // lists); only faces loaded from files are dropped, aero.css's local() ones stay
  const unfont = () => {
    for (const sheet of document.styleSheets) {
      let rules;
      try { rules = sheet.cssRules; } catch { continue; }
      for (let i = rules.length - 1; i >= 0; i--)
        if (rules[i] instanceof CSSFontFaceRule && /url\(/.test(rules[i].style.getPropertyValue('src'))) sheet.deleteRule(i);
    }
  };
  document.addEventListener('DOMContentLoaded', unfont);
  addEventListener('load', unfont);
  // tags by what they say: data-aero-tag="green" on DLSS ones; marked as VODKA adds them, before they're drawn
  new MutationObserver(() => {
    for (const t of document.querySelectorAll('.row-tag:not([data-aero-tag])')) t.dataset.aeroTag = /dlss/i.test(t.textContent) ? 'green' : '';
  }).observe(document, { childList: true, subtree: true });
  window.aeroGlass = (pw, ph, x, y, step, b) => {
    const c = document.querySelector('#aero-glass canvas');
    if (!c) return false;
    const r = devicePixelRatio;
    if (c.width !== pw || c.height !== ph) { c.width = pw; c.height = ph; }
    const s = atob(b), d = new Uint8ClampedArray(s.length);
    for (let i = 0; i < s.length; i++) d[i] = s.charCodeAt(i);
    c.getContext('2d').putImageData(new ImageData(d, pw, ph), 0, 0);
    Object.assign(c.style, { left: x / r + 'px', top: y / r + 'px', width: pw * step / r + 'px', height: ph * step / r + 'px' });
    // the bands stay in place on screen, as Glass's in ui/aero.slint
    const tile = innerWidth + innerHeight * 0.3057, at = (screenX + screenY * 0.3057) % tile;
    c.parentElement.style.setProperty('--aero-bands', -(at + tile) % tile + 'px');
    return true;
  };
  window.aeroFrame = (basic, color) => {
    root().classList.toggle('aero-basic', !!basic);
    if (/^#[0-9a-f]{6}$/i.test(color || '')) root().style.setProperty('--aero-tint', color);
  };

  // The startup intro, paced on a console boot traced frame by frame (its times scaled by 0.85): black to 0.85 s; the
  // wave's strands fade in over it to 2.1 s; the logo fades in on the wave, right of centre, 2.3-3.1 s; the colour
  // rises behind 2.5-4.3 s; the logo fades out 3.8-4.5 s. Then, instead of a cut, the hand-over to the page: 4.2-5.8 s
  // each strand glides into its place across one of the page's ribbons (the ribbon's own curve, colour and light at
  // that moment) while the wave's frame closes from the window to the page area; 4.9-6.0 s the backdrop dissolves to
  // the page; 5.6-6.5 s the real ribbons fade in under the strands as they fade out. Its style comes with it: the
  // page's sheets (aero.css included) arrive later.
  // The GPU draws all of it in one WebGL canvas: the backdrop, and the strands and the haze under them as strips whose
  // shader softens them. As 2D canvas strokes, each with a blur filter, it ran at 6 to 20 fps.
  function intro() {
    if (matchMedia('(prefers-reduced-motion: reduce)').matches) return;
    const c = document.createElement('canvas'), gl = c.getContext('webgl', { antialias: false });
    if (!gl) return;
    const T = { wave: [0.85, 2.1], logoIn: [2.3, 3.1], sky: [2.5, 4.3], logoOut: [3.8, 4.5], glide: [4.2, 5.8], reveal: [4.9, 6.0], hand: [5.6, 6.5] };
    raysIn = 0;
    const css = `#aero-intro{position:fixed;inset:0;z-index:2147483000;cursor:default;user-select:none}
#aero-intro canvas{position:absolute;inset:0;width:100%;height:100%}
#aero-intro div{position:absolute;left:58%;top:57%;display:flex;align-items:center;gap:16px;transform:translateY(-50%);opacity:0}
#aero-intro div::before{content:"";width:74px;height:57px;background:var(--aero-intro-logo) center/contain no-repeat;filter:drop-shadow(0 1px 2px #000a)}
#aero-intro div::after{content:var(--aero-intro-word,"");font:300 34px/1 "Segoe UI",system-ui,sans-serif;letter-spacing:.06em;color:#fff;text-shadow:0 1px 2px #0008}`;
    const el = document.createElement('div');
    el.id = 'aero-intro';
    const style = document.createElement('style');
    style.textContent = css;
    const mark = document.createElement('div');
    el.append(style, c, mark);
    const put = () => document.documentElement ? document.documentElement.appendChild(el) : requestAnimationFrame(put);
    put();
    const program = (vert, frag) => {
      const p = gl.createProgram();
      [[gl.VERTEX_SHADER, vert], [gl.FRAGMENT_SHADER, 'precision highp float;' + frag]]
        .forEach(([type, src]) => { const sh = gl.createShader(type); gl.shaderSource(sh, src); gl.compileShader(sh); gl.attachShader(p, sh); });
      gl.bindAttribLocation(p, 0, 'p'); gl.bindAttribLocation(p, 1, 'c');
      gl.linkProgram(p);
      return p;
    };
    // the backdrop: black, with Aero blue glowing down from the top and a paler light up from the bottom, as strong as
    // `k.x`, both as solid as `k.y`: one over the other they hide the page a little longer
    const sheet = program('attribute vec3 p; void main() { gl_Position = vec4(p.xy, 0, 1); }', `uniform vec2 size, k;
void main() { vec2 at = vec2(gl_FragCoord.x - size.x * .5, size.y - gl_FragCoord.y) / size.y;
  float d = length(at + vec2(0, .25)) / 1.1, up = max(0., 1. - length(at - vec2(0, 1.35)) / .95) * .667;
  vec3 mid = vec3(18, 61, 120), blue = d < .55 ? mix(vec3(58, 127, 208), mid, d / .55) : mix(mid, vec3(6, 24, 51), min(1., (d - .55) / .45));
  float glow = k.x * k.y; gl_FragColor = vec4(mix(blue, vec3(127, 169, 214), up) / 255. * glow, 1. - (1. - k.y) * (1. - glow)); }`);
    // a line's light at `d` px from its middle: its width w blurred by a gaussian of sigma s (and by the pixel's own size)
    const lines = program(`attribute vec3 p; attribute vec3 c; uniform vec2 size; varying float d; varying vec3 col;
void main() { d = p.z; col = c; gl_Position = vec4(p.xy / size * vec2(2, -2) + vec2(-1, 1), 0, 1); }`, `varying float d; varying vec3 col; uniform vec2 ws;
float erf(float x) { float a = abs(x), t = 1. + a * (.278393 + a * (.230389 + a * (.000972 + a * .078108))); t *= t; return sign(x) * (1. - 1. / (t * t)); }
void main() { float s = 1.41421 * sqrt(ws.y * ws.y + .083), h = ws.x * .5; gl_FragColor = vec4(col * .5 * (erf((h + d) / s) + erf((h - d) / s)), 0); }`);
    gl.bindBuffer(gl.ARRAY_BUFFER, gl.createBuffer());
    for (const i of [0, 1]) { gl.enableVertexAttribArray(i); gl.vertexAttribPointer(i, 3, gl.FLOAT, false, 24, 12 * i); }
    const uniform = (p, n) => gl.getUniformLocation(p, n), uWs = uniform(lines, 'ws'), uK = uniform(sheet, 'k'), sizes = [sheet, lines].map(p => [p, uniform(p, 'size')]);
    const corners = new Float32Array([-1, -1, 1, -1, -1, 1, 1, 1].flatMap((v, i) => i % 2 ? [v, 0, 0, 0, 0] : v));
    gl.enable(gl.BLEND); gl.blendFunc(gl.ONE, gl.ONE); gl.enable(gl.SCISSOR_TEST);   // light adds up; with alpha 0, over the backdrop too
    // a line through `pts` ([x, y] in px), `width` px wide and blurred by `soft`; light(x): its colour there times its alpha
    const line = (pts, width, soft, light) => {
      const v = new Float32Array(pts.length * 12), reach = width / 2 + 3 * soft + 1;
      pts.forEach(([px, py], i) => {
        const [ax, ay] = pts[Math.max(0, i - 1)], [bx, by] = pts[Math.min(pts.length - 1, i + 1)], l = Math.hypot(bx - ax, by - ay) || 1;
        const nx = (ay - by) / l * reach, ny = (bx - ax) / l * reach, col = light(px);
        v.set([px + nx, py + ny, reach, ...col, px - nx, py - ny, -reach, ...col], i * 12);
      });
      gl.uniform2f(uWs, width, soft);
      gl.bufferData(gl.ARRAY_BUFFER, v, gl.STREAM_DRAW);
      gl.drawArrays(gl.TRIANGLE_STRIP, 0, pts.length * 2);
    };
    const ramp = (t, [a, b]) => Math.min(1, Math.max(0, (t - a) / (b - a)));
    const ease = k => k * k * (3 - 2 * k);
    const mix = (a, b, m) => a + (b - a) * m;
    // the wave: thin strands around one gently sloping curve, each swinging across it on its own phase so the bundle
    // twists like silk; the curve's height (share of the screen) at u (0 left, 1 right) and time t
    const base = (u, t) => 0.53 + 0.05 * u + 0.035 * Math.sin(u * 5.2 - t * 0.35) + 0.015 * Math.sin(u * 11 + t * 0.5);
    const STRANDS = 16, N = 64;
    const start = performance.now();
    let gone = false, skipAt = 0;
    const end = () => { if (!gone) { gone = true; raysIn = 1; el.remove(); removeEventListener('keydown', skip, true); } };
    const draw = now => {
      if (gone) return;
      const t = (now - start) / 1000, rt = now / 1000;   // the intro's time, and the ribbons' (as #aero-rays draws them)
      if (t > T.hand[1]) return end();
      const w = innerWidth, h = innerHeight;
      if (c.width !== w || c.height !== h) { c.width = w; c.height = h; gl.viewport(0, 0, w, h); for (const [p, u] of sizes) { gl.useProgram(p); gl.uniform2f(u, w, h); } }
      const glide = ease(ramp(t, T.glide)), reveal = ease(ramp(t, T.reveal)), hand = ease(ramp(t, T.hand));
      // where the ribbons live: the page area (the whole window until the page has one)
      const host = document.querySelector('.app-frame .canvas');
      const r = host ? host.getBoundingClientRect() : { left: 0, top: 0, width: w, height: h };
      raysIn = skipAt ? Math.max(hand, Math.min(1, (now - skipAt) / 250)) : hand;   // skipped: they fade in as it fades out
      requestAnimationFrame(draw);
      const sky = ease(ramp(t, T.sky));
      const wave = ease(ramp(t, T.wave)) * (0.75 + 0.25 * sky);
      // the frame the strands draw in closes from the window to the page area, where the ribbons are clipped
      const bottom = mix(h, r.top + r.height, glide), left = mix(0, r.left, glide);
      gl.scissor(0, 0, w, h);
      gl.clear(gl.COLOR_BUFFER_BIT);
      if (reveal < 1) {   // it dissolves to the page
        gl.useProgram(sheet);
        gl.uniform2f(uK, sky, 1 - reveal);
        gl.bufferData(gl.ARRAY_BUFFER, corners, gl.STREAM_DRAW);
        gl.drawArrays(gl.TRIANGLE_STRIP, 0, 4);
      }
      gl.useProgram(lines);
      gl.scissor(left, h - bottom, mix(w, r.left + r.width, glide) - left, bottom - mix(0, r.top, glide));
      // a soft haze under the wave, gone as it parts into the ribbons
      if (glide < 1) {
        const a = 0.10 * wave * (1 - glide), col = [0.75 * a, 0.84 * a, 0.94 * a];
        line(Array.from({ length: 49 }, (_, i) => [i / 48 * w, base(i / 48, t) * h]), h * 0.05, h * 0.03, () => col);
      }
      for (let k = 0; k < STRANDS; k++) {
        // each strand its own swing, width of swing and speed, so they cross over each other (the bundle thicker at left)
        const ph = k * 0.71, amp = 0.010 + 0.035 * ((k * 37) % 11) / 10, freq = 2.2 + 0.23 * ((k * 5) % 9);
        // its place in the page: ribbon k % 5, somewhere across it
        const R = ribbon(k % RIBBONS.length, rt), curve = ribbonCurve(R, R.half * 0.75 * Math.sin(k * 1.9));
        // its light along it: brighter to the right on the wave; the ribbon's own (dark at both ends, as #aero-rays
        // fills it) once there, its colour going from white to the ribbon's blue
        const a = (0.10 + 0.10 * ((k * 53) % 7) / 6) * wave, f = R.fade * 0.55;
        const x0 = mix(0, r.left - 0.1 * r.width, glide), x1 = mix(w, r.left + 1.1 * r.width, glide);
        const stops = [[0, 0, mix(a * 0.6, 0, glide)], [0.35, 0, mix(a * 0.8, f, glide)], [0.75, 1, mix(a * 1.1, f * 0.8, glide)], [1, 1, mix(a * (1 + sky), 0, glide)]];
        const light = px => {
          const u = Math.min(1, Math.max(0, (px - x0) / (x1 - x0))), i = u < 0.35 ? 0 : u < 0.75 ? 1 : 2;
          const [p, m0, v0] = stops[i], [q, m1, v1] = stops[i + 1], n = (u - p) / (q - p), m = mix(m0, m1, n), v = mix(v0, v1, n) * (1 - hand);   // out over the real ribbons
          return [mix(235, 130 + 40 * m, glide) / 255 * v, mix(242, 195 + 25 * m, glide) / 255 * v, v];
        };
        // as they hand over, the threads soften and widen into the ribbons' blurred bands, so the two look alike
        line(Array.from({ length: N + 1 }, (_, i) => {
          const u = i / N, wy = (base(u, t) + amp * (1.15 - 0.4 * u) * Math.sin(u * freq + ph + t * (0.25 + k * 0.03))) * h;
          const [fx, fy] = bezier(curve, u);
          return [mix(u * w, r.left + fx * r.width, glide), mix(wy, r.top + fy * r.height, glide)];
        }), mix(1.3, 1.6, glide) + 7 * hand, mix(0.4, 1.2, glide) + 5 * hand, light);
      }
      mark.style.opacity = ease(ramp(t, T.logoIn)) * (1 - ease(ramp(t, T.logoOut)));
    };
    requestAnimationFrame(draw);
    // the key that skips it does nothing else: the page has shortcuts of its own
    function skip(e) {
      if (e.type === 'keydown') { e.preventDefault(); e.stopImmediatePropagation(); }
      if (skipAt) return;
      skipAt = performance.now(); el.style.transition = 'opacity .25s'; el.style.opacity = 0; setTimeout(end, 260);
    }
    el.addEventListener('mousedown', skip);
    addEventListener('keydown', skip, true);
  }

  // The light ribbons: each a band between two cubic curves sweeping up from the bottom left, filled with light that
  // fades out towards its ends and edges, with a bright thread along it; the curves sway and each band fades in and
  // out on its own slow cycle (as in Media Center's background), the bands adding up where they cross. Drawn at half
  // size and stretched, which softens them, at 30 frames a second, and not while the page is hidden.
  function rays() {
    // #aero-rays takes no room and sticks to the page area's top (aero.css), so the browser itself holds the ribbons
    // still as the page scrolls: moved from here by scrollTop, they trailed a frame behind and shook in Firefox
    const pin = document.createElement('div'), c = document.createElement('canvas');
    pin.id = 'aero-rays';
    pin.append(c);
    const x = c.getContext('2d');
    // the bands are drawn at a quarter of c's size and the threads together, so that blurring them costs little
    const [soft, thin] = [0, 0].map(() => document.createElement('canvas').getContext('2d')), Q = 4;
    let last = 0;
    const still = matchMedia('(prefers-reduced-motion: reduce)');
    const draw = now => {
      requestAnimationFrame(draw);
      if (document.hidden || window.aeroPaused) return;
      c.style.opacity = raysIn;
      // 30 a second, and none behind the intro but the first, which has everything ready for the hand-over
      if (last && (!raysIn || now - last < 33)) return;
      const host = document.querySelector('.app-frame .canvas');
      if (!host) return;
      last = now;
      if (pin.parentElement !== host) host.prepend(pin);   // the page may rebuild it
      const w = Math.ceil(host.clientWidth / 2), h = Math.ceil(host.clientHeight / 2);
      if (!w || !h) return;
      if (c.width !== w || c.height !== h) {
        c.width = thin.canvas.width = w; c.height = thin.canvas.height = h;
        soft.canvas.width = Math.ceil(w / Q); soft.canvas.height = Math.ceil(h / Q);
        const p = getComputedStyle(host);   // the pin sits inside the page area's padding, the ribbons cover it too
        Object.assign(c.style, { left: '-' + p.paddingLeft, top: '-' + p.paddingTop, width: host.clientWidth + 'px', height: host.clientHeight + 'px' });
      }
      const t = still.matches ? 0 : now / 1000;
      for (const g of [x, soft, thin]) { g.setTransform(1, 0, 0, 1, 0, 0); g.clearRect(0, 0, w, h); g.globalCompositeOperation = 'lighter'; }
      soft.scale(soft.canvas.width / w, soft.canvas.height / h);
      for (let r = 0; r < RIBBONS.length; r++) {
        const R = ribbon(r, t), fade = R.fade, half = R.half * h;
        // `off` across it in px
        const curve = (g, off, back) => {
          const p = ribbonCurve(R, off / h).map(([px, py]) => [px * w, py * h]);
          if (back) { p.reverse(); g.lineTo(...p[0]); } else g.moveTo(...p[0]);
          g.bezierCurveTo(...p[1], ...p[2], ...p[3]);
        };
        const along = x.createLinearGradient(0, 0, w, 0);
        along.addColorStop(0, 'rgba(120,190,255,0)');
        along.addColorStop(0.35, `rgba(120,190,255,${fade})`);
        along.addColorStop(0.75, `rgba(170,220,255,${fade * 0.8})`);
        along.addColorStop(1, 'rgba(170,220,255,0)');
        soft.filter = 'blur(' + Math.max(2, half * 0.5) / Q + 'px)';
        soft.fillStyle = along;
        soft.beginPath(); curve(soft, -half, false); curve(soft, half, true); soft.closePath(); soft.fill();
        thin.strokeStyle = along; thin.lineWidth = 1; thin.globalAlpha = 0.9;
        thin.beginPath(); curve(thin, -half * 0.2, false); thin.stroke();
      }
      x.filter = 'none';
      x.drawImage(soft.canvas, 0, 0, w, h);
      x.filter = 'blur(0.6px)';
      x.drawImage(thin.canvas, 0, 0);
    };
    requestAnimationFrame(draw);
  }
})();
