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
  function intro() {
    if (matchMedia('(prefers-reduced-motion: reduce)').matches) return;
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
    const c = document.createElement('canvas'), mark = document.createElement('div');
    el.append(style, c, mark);
    const put = () => document.documentElement ? document.documentElement.appendChild(el) : requestAnimationFrame(put);
    put();
    const x = c.getContext('2d');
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
      // full size: thin strands break up into dots at half size, and it only runs for seconds
      const w = innerWidth, h = innerHeight;
      if (c.width !== w || c.height !== h) { c.width = w; c.height = h; }
      const glide = ease(ramp(t, T.glide)), reveal = ease(ramp(t, T.reveal)), hand = ease(ramp(t, T.hand));
      // where the ribbons live: the page area (the whole window until the page has one)
      const host = document.querySelector('.app-frame .canvas');
      const r = host ? host.getBoundingClientRect() : { left: 0, top: 0, width: w, height: h };
      x.globalCompositeOperation = 'source-over';
      x.clearRect(0, 0, w, h);
      // the backdrop: black, with Aero blue glowing down from the top and a paler light up from the bottom; dissolves
      x.globalAlpha = 1 - reveal;
      x.fillStyle = '#000'; x.fillRect(0, 0, w, h);
      const sky = ease(ramp(t, T.sky));
      if (sky) {
        x.globalAlpha = sky * (1 - reveal);
        let g = x.createRadialGradient(w * 0.5, -h * 0.25, 0, w * 0.5, -h * 0.25, h * 1.1);
        g.addColorStop(0, '#3a7fd0'); g.addColorStop(0.55, '#123d78'); g.addColorStop(1, '#061833');
        x.fillStyle = g; x.fillRect(0, 0, w, h);
        g = x.createRadialGradient(w * 0.5, h * 1.35, 0, w * 0.5, h * 1.35, h * 0.95);
        g.addColorStop(0, '#7fa9d6aa'); g.addColorStop(1, '#7fa9d600');
        x.fillStyle = g; x.fillRect(0, 0, w, h);
      }
      x.globalAlpha = 1;
      const wave = ease(ramp(t, T.wave)) * (0.75 + 0.25 * sky);
      x.globalCompositeOperation = 'lighter';
      // the frame the strands draw in closes from the window to the page area, where the ribbons are clipped
      x.save();
      x.beginPath();
      x.rect(mix(0, r.left, glide), mix(0, r.top, glide), mix(w, r.width, glide), mix(h, r.height, glide));
      x.clip();
      // a soft haze under the wave, gone as it parts into the ribbons
      if (glide < 1) {
        x.filter = 'blur(' + Math.round(h * 0.03) + 'px)';
        x.strokeStyle = `rgba(190,215,240,${0.10 * wave * (1 - glide)})`; x.lineWidth = h * 0.05;
        x.beginPath();
        for (let i = 0; i <= 48; i++) { const u = i / 48; i ? x.lineTo(u * w, base(u, t) * h) : x.moveTo(0, base(u, t) * h); }
        x.stroke();
      }
      // as they hand over, the threads soften and widen into the ribbons' blurred bands, so the two look alike
      x.filter = 'blur(' + (mix(0.4, 1.2, glide) + 5 * hand) + 'px)';
      for (let k = 0; k < STRANDS; k++) {
        // each strand its own swing, width of swing and speed, so they cross over each other (the bundle thicker at left)
        const ph = k * 0.71, amp = 0.010 + 0.035 * ((k * 37) % 11) / 10, freq = 2.2 + 0.23 * ((k * 5) % 9);
        // its place in the page: ribbon k % 5, somewhere across it
        const R = ribbon(k % RIBBONS.length, rt), curve = ribbonCurve(R, R.half * 0.75 * Math.sin(k * 1.9));
        // its light along it: brighter to the right on the wave; the ribbon's own (dark at both ends, as #aero-rays
        // fills it) once there, its colour going from white to the ribbon's blue
        const a = (0.10 + 0.10 * ((k * 53) % 7) / 6) * wave, f = R.fade * 0.55;
        const x0 = mix(0, r.left - 0.1 * r.width, glide), x1 = mix(w, r.left + 1.1 * r.width, glide);
        const along = x.createLinearGradient(x0, 0, x1, 0);
        const col = (m, v) => `rgba(${Math.round(mix(235, 130 + 40 * m, glide))},${Math.round(mix(242, 195 + 25 * m, glide))},255,${v * (1 - hand)})`;
        along.addColorStop(0, col(0, mix(a * 0.6, 0, glide)));
        along.addColorStop(0.35, col(0, mix(a * 0.8, f, glide)));
        along.addColorStop(0.75, col(1, mix(a * 1.1, f * 0.8, glide)));
        along.addColorStop(1, col(1, mix(a * (1 + sky), 0, glide)));
        x.strokeStyle = along; x.lineWidth = mix(1.3, 1.6, glide) + 7 * hand;
        x.beginPath();
        for (let i = 0; i <= N; i++) {
          const u = i / N, wy = (base(u, t) + amp * (1.15 - 0.4 * u) * Math.sin(u * freq + ph + t * (0.25 + k * 0.03))) * h;
          const [fx, fy] = bezier(curve, u);
          const px = mix(u * w, r.left + fx * r.width, glide), py = mix(wy, r.top + fy * r.height, glide);
          i ? x.lineTo(px, py) : x.moveTo(px, py);
        }
        x.stroke();
      }
      x.restore();
      x.filter = 'none';
      mark.style.opacity = ease(ramp(t, T.logoIn)) * (1 - ease(ramp(t, T.logoOut)));
      raysIn = skipAt ? Math.max(hand, Math.min(1, (now - skipAt) / 250)) : hand;   // skipped: they fade in as it fades out
      requestAnimationFrame(draw);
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
    const c = document.createElement('canvas');
    c.id = 'aero-rays';
    const x = c.getContext('2d');
    let last = 0, top = 0;
    const still = matchMedia('(prefers-reduced-motion: reduce)');
    const draw = now => {
      requestAnimationFrame(draw);
      if (document.hidden || window.aeroPaused) return;
      // the page area scrolls, the ribbons stay
      const s = c.parentElement?.scrollTop ?? 0;
      if (s !== top) { top = s; c.style.transform = 'translateY(' + s + 'px)'; }
      // every frame while the intro hands over (it's drawing the same ribbons over them), else 30 a second
      if (raysIn === 1 && now - last < 33) return;
      last = now;
      const host = document.querySelector('.app-frame .canvas');
      if (!host) return;
      if (c.parentElement !== host) host.prepend(c);   // the page may rebuild it
      const w = Math.ceil(host.clientWidth / 2), h = Math.ceil(host.clientHeight / 2);
      if (!w || !h) return;
      if (c.width !== w || c.height !== h) { c.width = w; c.height = h; }
      const t = still.matches ? 0 : now / 1000;
      c.style.opacity = raysIn;
      x.clearRect(0, 0, w, h);
      x.globalCompositeOperation = 'lighter';
      for (let r = 0; r < RIBBONS.length; r++) {
        const R = ribbon(r, t), fade = R.fade, half = R.half * h;
        // `off` across it in px
        const curve = (off, back) => {
          const p = ribbonCurve(R, off / h).map(([px, py]) => [px * w, py * h]);
          if (back) { p.reverse(); x.lineTo(...p[0]); } else x.moveTo(...p[0]);
          x.bezierCurveTo(...p[1], ...p[2], ...p[3]);
        };
        const along = x.createLinearGradient(0, 0, w, 0);
        along.addColorStop(0, 'rgba(120,190,255,0)');
        along.addColorStop(0.35, `rgba(120,190,255,${fade})`);
        along.addColorStop(0.75, `rgba(170,220,255,${fade * 0.8})`);
        along.addColorStop(1, 'rgba(170,220,255,0)');
        x.filter = 'blur(' + Math.max(2, half * 0.5) + 'px)';
        x.fillStyle = along;
        x.beginPath(); curve(-half, false); curve(half, true); x.closePath(); x.fill();
        x.filter = 'blur(0.6px)';
        x.strokeStyle = along; x.lineWidth = 1; x.globalAlpha = 0.9;
        x.beginPath(); curve(-half * 0.2, false); x.stroke();
        x.globalAlpha = 1;
      }
    };
    requestAnimationFrame(draw);
  }
})();
