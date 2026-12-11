// Maquettes du 11/12/2026 (1.0.1, D-221) : miniatures et lecture des vidéos dans Médias, capture du
// site à chaque publication ou synchronisation, comportement d'un média au clic (agrandir…).
// Interface réelle retouchée dans la page avant capture.
// Usage : node tools/maquettes/lot-d221.mjs [dark|light] [noms,séparés]
// Pont : copie de MATV sur 8191 ; interface sur 8170 ; images des vidéos tirées par ffmpeg dans
// /home/claude/work/v101/frames (Chromium de Playwright ne lit pas le H.264).
import { createRequire } from 'node:module';
import fs from 'node:fs';
const { chromium } = createRequire('/home/claude/revel/tools/')('playwright');
const OUT = '/home/claude/revel/docs/maquettes/2026-12-11';
fs.mkdirSync(OUT, { recursive: true });
const theme = process.argv[2] || 'dark';
const only = process.argv[3] ? process.argv[3].split(',') : null;
const mock = fs.readFileSync('/home/claude/revel/apps/revel-ui/dev/mock-tauri.js', 'utf8');
const SITE = 'http://127.0.0.1:8191';
const FR = '/home/claude/work/v101/frames';
const jpg = (n) => 'data:image/jpeg;base64,' + fs.readFileSync(`${FR}/${n}.jpg`).toString('base64');
const POSTER = { 'film.mp4': jpg('blazed-film'), 'film-2.mp4': jpg('blazed-film-2') };

const svg = (d, s = 16) => `<svg class="icon" viewBox="0 0 16 16" width="${s}" height="${s}" aria-hidden="true" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">${d}</svg>`;
const I = {
  play: svg('<path d="M5 3.5v9l7.5-4.5z" fill="currentColor"/>'),
  pause: svg('<path d="M5.5 3.5v9M10.5 3.5v9"/>'),
  sound: svg('<path d="M3 6.5h2.5L9 3.5v9l-3.5-3H3z"/><path d="M11.5 6a3 3 0 0 1 0 4"/>'),
  full: svg('<path d="M3 6V3h3M10 3h3v3M13 10v3h-3M6 13H3v-3"/>'),
  loop: svg('<path d="M3 7a4 4 0 0 1 4-4h5M10 1.5 12 3l-2 1.5M13 9a4 4 0 0 1-4 4H4M6 14.5 4 13l2-1.5"/>'),
  camera: svg('<path d="M2.5 5.5h2l1.2-1.8h4.6l1.2 1.8h2v7h-11z"/><circle cx="8" cy="8.8" r="2.2"/>'),
  image: svg('<rect x="2" y="3" width="12" height="10" rx="1.5"/><circle cx="6" cy="6.5" r="1.2"/><path d="m2.5 12 4-3.5 3 2.5 2-1.5 2 2"/>'),
  zoom: svg('<path d="M3 6V3h3M13 6V3h-3M3 10v3h3M13 10v3h-3"/>'),
  close: svg('<path d="m4 4 8 8M12 4l-8 8"/>', 20),
  left: svg('<path d="M10 3.5 5.5 8l4.5 4.5"/>', 20),
  right: svg('<path d="m6 3.5 4.5 4.5L6 12.5"/>', 20),
  click: svg('<path d="M6 2.5v2M2.5 6h2M3.5 3.5l1.4 1.4M7.5 7.5l5.5 2-2.3 1 2.3 2.3-1.2 1.2-2.3-2.3-1 2.3z"/>'),
};
const CSS = `
.mq-vthumb{position:relative;overflow:hidden}
.mq-vthumb img{width:100%;height:100%;object-fit:cover;display:block}
.mq-dur{position:absolute;right:3px;bottom:3px;padding:0 4px;border-radius:3px;background:rgba(0,0,0,.72);color:#fff;font-size:10px;line-height:15px;font-variant-numeric:tabular-nums;font-weight:var(--weight-medium)}
.mq-vplay{position:absolute;inset:0;display:grid;place-items:center;opacity:0;transition:opacity var(--fast)}
.mq-vplay span{display:grid;place-items:center;width:26px;height:26px;border-radius:50%;background:rgba(0,0,0,.6);color:#fff}
.mq-vthumb.is-hover .mq-vplay{opacity:1}
.mq-vthumb.is-playing .mq-prog{position:absolute;left:0;right:0;bottom:0;height:2px;background:rgba(255,255,255,.25)}
.mq-vthumb.is-playing .mq-prog::after{content:"";position:absolute;left:0;top:0;bottom:0;width:38%;background:#fff}
.mq-player{display:flex;flex-direction:column;gap:6px}
.mq-screen{position:relative;border-radius:var(--radius-md);overflow:hidden;background:#000;aspect-ratio:16/9}
.mq-screen img{width:100%;height:100%;object-fit:contain;display:block}
.mq-bar{display:flex;align-items:center;gap:4px}
.mq-bar .icon-btn{flex:none}
.mq-time{font-size:var(--text-xs);color:var(--text-muted);font-variant-numeric:tabular-nums;white-space:nowrap;padding:0 2px}
.mq-scrub{position:relative;flex:1;height:4px;border-radius:2px;background:var(--line-strong)}
.mq-scrub i{position:absolute;left:0;top:0;bottom:0;width:41%;border-radius:2px;background:var(--text)}
.mq-scrub b{position:absolute;left:41%;top:50%;width:10px;height:10px;margin:-5px 0 0 -5px;border-radius:50%;background:var(--text);box-shadow:0 0 0 2px var(--surface)}
.mq-on{background:var(--surface-active)!important;color:var(--text)!important}
.mq-thumbrow{display:flex;gap:12px;align-items:flex-start}
.mq-thumb{width:192px;aspect-ratio:16/10;border-radius:var(--radius-md);overflow:hidden;border:1px solid var(--line);flex:none}
.mq-thumb img{width:100%;height:100%;object-fit:cover;object-position:top;display:block}
.mq-thumbside{display:flex;flex-direction:column;gap:6px;align-items:flex-start}
.mq-meta{font-size:var(--text-xs);color:var(--text-faint)}
.mq-swatch{display:inline-flex;align-items:center;gap:6px}
.mq-swatch i{width:16px;height:16px;border-radius:4px;background:#0b0b0c;box-shadow:inset 0 0 0 1px var(--line-strong)}
.mq-sub{padding-left:10px;border-left:1px solid var(--line);margin-left:2px}
.mq-mark{display:inline-grid;place-items:center;color:var(--text-faint)}
`;
// Visionneuse dans la page publiée (feuille propre au site, neutre).
const SITE_CSS = `
.rv-lightbox{position:fixed;inset:0;z-index:2147483000;display:grid;grid-template-rows:56px 1fr 64px;background:rgba(11,11,12,.94);color:#fff;font:14px/1.4 system-ui,sans-serif}
.rv-lightbox__top{display:flex;align-items:center;justify-content:space-between;padding:0 16px}
.rv-lightbox__count{opacity:.7;font-variant-numeric:tabular-nums}
.rv-lightbox__btn{display:grid;place-items:center;width:40px;height:40px;border:0;border-radius:50%;background:rgba(255,255,255,.08);color:#fff}
.rv-lightbox *{box-sizing:border-box}
.rv-lightbox__stage{position:relative;display:flex;align-items:center;justify-content:center;padding:0 80px;min-height:0;height:100%}
.rv-lightbox__stage img{display:block!important;width:auto!important;height:auto!important;max-width:100%!important;max-height:100%!important;object-fit:contain;border-radius:6px;box-shadow:0 30px 80px rgba(0,0,0,.5)}
.rv-lightbox__prev,.rv-lightbox__next{position:absolute;top:50%;margin-top:-20px}
.rv-lightbox__prev{left:16px}.rv-lightbox__next{right:16px}
.rv-lightbox__cap{display:flex;align-items:center;justify-content:center;opacity:.8}
`;
const browser = await chromium.launch();
const shot = async (page, name, clip) => { await page.waitForTimeout(500); await page.screenshot({ path: `${OUT}/${name}-${theme}.png`, clip }); console.log('ok', name); };
const open = async () => {
  const page = await browser.newPage({ viewport: { width: 1440, height: 900 }, deviceScaleFactor: 1 });
  page.on('pageerror', (e) => console.log('pageerror', e.message.slice(0, 200)));
  await page.addInitScript(mock);
  await page.goto(`http://127.0.0.1:8170/#lang=en&theme=${theme}&simple=1&bridge=${encodeURIComponent(SITE)}`);
  await page.click('.site-open'); await page.waitForSelector('iframe.canvas-frame'); await page.waitForTimeout(4000);
  const later = page.locator('.dialog .btn', { hasText: /^Not now$/ }); if (await later.count()) { await later.first().click(); await page.waitForTimeout(300); }
  await page.addStyleTag({ content: CSS });
  return page;
};
const run = async (name, fn) => {
  if (only && !only.includes(name)) return;
  const page = await open();
  try { await fn(page); } catch (e) { console.log('ECHEC', name, e.message.split('\n')[0]); await page.screenshot({ path: `${OUT}/echec-${name}.png` }); }
  await page.close();
};
const tab = async (page, id) => { await page.click(`.dock-tab[data-panel="${id}"]`); await page.waitForTimeout(400); };
const frame = (page) => page.frames().find((f) => f.url().includes('rv='));
// Médias d'un projet en tête de la grille (la recherche ne porte que sur les noms).
const media = async (page, q) => {
  await tab(page, 'assets');
  await page.waitForSelector('.media .asset');
  // Groupe des ressources agrandi (poignée entre les deux groupes de la colonne).
  await page.evaluate(() => { const g = document.querySelector('.dock-col--left .dock-group'); if (g) { g.style.flex = '0 0 520px'; } });
  await page.evaluate((q) => {
    const g = document.querySelector('.asset-grid');
    const mine = [...g.querySelectorAll('.asset')].filter((a) => (a.dataset.url || '').includes('/' + q + '/'));
    mine.sort((a, b) => (a.dataset.url.endsWith('.mp4') ? -1 : 0) - (b.dataset.url.endsWith('.mp4') ? -1 : 0));
    mine.reverse().forEach((a) => g.prepend(a));
    g.parentElement.scrollTop = 0;
  }, q);
  await page.waitForTimeout(500);
};
// Tuiles des vidéos : image tirée du film, durée ; `hover` : bouton de lecture ; `playing` : lue sur place.
const videoTiles = (page, o = {}) => page.evaluate(({ P, I, o }) => {
  const dur = { 'film.mp4': '0:09', 'film-2.mp4': '0:34' };
  for (const a of document.querySelectorAll('.media .asset')) {
    const name = a.getAttribute('aria-label');
    if (!P[name] || !(a.dataset.url || '').includes('/blazed/')) continue;
    const t = a.querySelector('.asset-thumb');
    t.className = 'asset-thumb mq-vthumb';
    t.innerHTML = `<img src="${P[name]}" alt=""><span class="mq-dur">${dur[name]}</span><span class="mq-vplay"><span>${I.play}</span></span><span class="mq-prog"></span>`;
    if (o.hover === name) t.classList.add('is-hover');
    if (o.playing === name) { t.classList.add('is-playing'); t.querySelector('.mq-vplay span').innerHTML = I.pause; t.classList.add('is-hover'); }
    a.title = a.title.split('\n')[0] + `\n1920 × 1080 · ${dur[name]} · ` + (name === 'film.mp4' ? '3.1 MB' : '2.2 MB');
  }
}, { P: POSTER, I, o });

// ------------------------------------------------------------------ 1. Médias : vidéos en miniature
await run('video-1', async (page) => {
  await media(page, 'blazed');
  // Miniatures plus grandes (réglage du panneau), comme pour un dossier de projet.
  await page.evaluate(() => { const g = document.querySelector('.asset-grid'); if (g) g.style.setProperty('--thumb', '88px'); });
  await videoTiles(page, { hover: 'film-2.mp4' });
  await shot(page, 'video-1', { x: 0, y: 80, width: 330, height: 520 });
});

// ------------------------------------------------------------------ 2. Détails d'une vidéo : lecteur
await run('video-2', async (page) => {
  await media(page, 'blazed');
  await videoTiles(page);
  await page.locator('.media .asset[data-url="/media/projects/blazed/film.mp4"]').dblclick(); await page.waitForTimeout(900);
  await page.evaluate(({ P, I }) => {
    const pv = document.querySelector('.media-details .media-preview');
    const ib = (ico, tip, cls = '') => `<button class="icon-btn icon-btn--small ${cls}" title="${tip}" aria-label="${tip}">${ico}</button>`;
    pv.outerHTML = `<div class="mq-player">
      <div class="mq-screen"><img src="${P['film.mp4']}" alt=""></div>
      <div class="mq-bar">${ib(I.pause, 'Pause (Space)')}<span class="mq-time">0:03 / 0:09</span>
        <span class="mq-scrub" title="0:03.7"><i></i><b></b></span>
        ${ib(I.loop, 'Loop', 'mq-on')}${ib(I.sound, 'Sound')}${ib(I.full, 'Full screen')}</div></div>`;
    const dl = document.querySelector('.media-details .media-facts');
    dl.insertAdjacentHTML('beforeend', '<dt>Duration</dt><dd>0:09</dd><dt>Dimensions</dt><dd>1920 × 1080</dd><dt>Format</dt><dd>MP4 · H.264 · AAC</dd>');
    const size = [...dl.querySelectorAll('dd')].find((d) => /MB/.test(d.textContent)); if (size) size.firstChild.textContent = '3.1 MB';
    const t = document.querySelector('.media-details .page-settings-title'); if (t) t.textContent = 'film.mp4';
    const path = dl.querySelector('dd.path'); if (path) path.firstChild.textContent = '/media/projects/blazed/film.mp4';
  }, { P: POSTER, I });
  await shot(page, 'video-2');
});

// ------------------------------------------------------------------ 3. Réglages du site : capture
await run('capture-3', async (page) => {
  await page.locator('.view-tab', { hasText: /^Settings$/ }).first().click(); await page.waitForTimeout(1200);
  const thumb = 'data:image/jpeg;base64,' + fs.readFileSync('/home/claude/work/v101/thumb.jpg').toString('base64');
  await page.evaluate(({ I, thumb }) => {
    // Rangée « Dossier » de l'identité : la vignette vient juste avant.
    const lab = [...document.querySelectorAll('.label, span, dt')].find((e) => e.children.length === 0 && e.textContent.trim() === 'Folder');
    if (!lab) return;
    const val = lab.nextElementSibling;
    const smooth = [...document.querySelectorAll('.label, span')].find((e) => e.children.length === 0 && e.textContent.trim() === 'Smooth scrolling');
    const sw = smooth.nextElementSibling.cloneNode(true);
    sw.querySelector('input').checked = true;
    const l1 = lab.cloneNode(true); l1.textContent = 'Home thumbnail'; l1.title = 'Picture of the site in the Revel home page'; l1.style.alignSelf = 'start'; l1.style.paddingTop = '4px';
    const v1 = document.createElement('div');
    v1.innerHTML = `<div class="mq-thumbrow"><div class="mq-thumb"><img src="${thumb}" alt=""></div><div class="mq-thumbside">
      <button class="btn btn--small" title="Capture the top of the home page now">${I.camera}Capture now</button>
      <button class="btn btn--small" title="Use an image of the site's media instead of a capture">${I.image}Choose an image</button>
      <span class="mq-meta" title="Last capture">Captured on publish · 11/12/2026 14:02</span></div></div>`;
    const l2 = lab.cloneNode(true); l2.textContent = 'Capture on publish and sync'; l2.title = 'A new capture of the home page after each publication or synchronisation (off: the thumbnail stays as it is)';
    val.after(l1, v1, l2, sw);
    l1.scrollIntoView({ block: 'center' });
  }, { I, thumb });
  await shot(page, 'capture-3');
});

// ------------------------------------------------------------------ 4. Image : au clic, agrandir
const openProject = async (page) => {
  await tab(page, 'pages');
  await page.evaluate(() => { const r = document.querySelector('.collection-row'); (r?.querySelector('.list-chevron') || r)?.click(); });
  await page.waitForTimeout(700);
  await page.locator('.page-row[data-url="/projects/blazed/"]').first().click(); await page.waitForTimeout(4500);
};
await run('click-4', async (page) => {
  await openProject(page);
  const f = frame(page);
  await f.$eval('.gallery-image-8', (e) => e.scrollIntoView({ block: 'center' }));
  await page.waitForTimeout(500);
  await f.click('.gallery-image-8', { force: true }); await page.waitForTimeout(900);
  await tab(page, 'styles');
  await page.evaluate(({ I }) => {
    const p = document.querySelector('.dock-panel[data-panel="styles"]');
    // Section « Au clic » faite comme les autres (pli ouvert), juste avant Mise en page.
    const layout = [...p.querySelectorAll('details.style-section')].find((d) => d.querySelector('summary span')?.textContent.trim() === 'Layout');
    const row = (label, control, tip = '') => `<div class="style-row"><span class="style-label" title="${tip}"><span class="style-label-text">${label}</span></span><div class="style-control">${control}</div></div>`;
    const seg = (opts, on) => `<div class="seg seg--small" role="radiogroup">${opts.map((x, i) => `<button role="radio" class="${i === on ? 'is-on' : ''}" title="${x.tip || ''}"><span>${x.label}</span></button>`).join('')}</div>`;
    const sw = (on) => `<label class="switch"><input type="checkbox" ${on ? 'checked' : ''}><span class="switch-track"></span></label>`;
    const sec = layout.cloneNode(false);
    sec.open = true;
    sec.innerHTML = `<summary><span>On click</span><i class="dot is-on" aria-hidden="true"></i></summary><div class="style-section-body">
      ${row('Action', `<div class="select"><select class="input" title="Nothing · Enlarge · Open the file · Link"><option>Enlarge</option></select></div>`, 'What a click on this media does on the published site')}
      ${row('Opening', seg([{ label: 'Zoom', tip: 'Grows from its place in the page' }, { label: 'Fade' }, { label: 'None' }], 0))}
      ${row('Backdrop', `<span class="mq-swatch"><i></i><span>92 %</span></span>`, 'Colour and opacity over the page')}
      ${row('Browse', seg([{ label: 'This one', tip: 'Only this media' }, { label: 'Gallery', tip: 'Arrows and swipe go through the enlarged media of the same list or section (9 here)' }], 1))}
      ${row('Caption', sw(true), 'Alternative text shown under the media')}
      ${row('Counter', sw(true), '“3 / 9” above the media')}
      </div>`;
    layout.before(sec);
    p.scrollTop = 0;
  }, { I });
  // Calque : marque « au clic » sur l'image (comme un outil).
  await tab(page, 'layers');
  await page.evaluate(({ I }) => {
    const sel = document.querySelector('.layers-tree .layer.is-selected .layer-marks');
    if (sel) sel.insertAdjacentHTML('afterbegin', `<span class="layer-mark mq-mark" title="On click: enlarge">${I.zoom}</span>`);
  }, { I });
  await shot(page, 'click-4');
});

// ------------------------------------------------------------------ 5. Ce que voit le visiteur
await run('click-5', async (page) => {
  await openProject(page);
  await page.click('.preview-split .split-main').catch(() => {}); await page.waitForTimeout(2500);
  const pf = page.frames().filter((x) => x.url().includes('/projects/blazed/')).pop();
  await pf.evaluate(({ css, I }) => {
    document.head.insertAdjacentHTML('beforeend', `<style>${css}</style>`);
    const imgs = [...document.querySelectorAll('.gallery-image-8')];
    const big = imgs[0] ? (imgs[0].currentSrc || imgs[0].src) : '';
    const src = big.replace(/-480\.(webp|jpeg)$/, '-1200.$1');
    document.body.insertAdjacentHTML('beforeend', `<div class="rv-lightbox" role="dialog" aria-modal="true">
      <div class="rv-lightbox__top"><span class="rv-lightbox__count">3 / 9</span><button class="rv-lightbox__btn" aria-label="Close">${I.close}</button></div>
      <div class="rv-lightbox__stage"><button class="rv-lightbox__btn rv-lightbox__prev" aria-label="Previous">${I.left}</button>
        <img src="${src}" onerror="this.src='${big}'" alt=""><button class="rv-lightbox__btn rv-lightbox__next" aria-label="Next">${I.right}</button></div>
      <div class="rv-lightbox__cap">Blazed — The freelancer’s dream</div></div>`);
  }, { css: SITE_CSS, I });
  await page.waitForTimeout(1500);
  await shot(page, 'click-5');
});

await browser.close();
