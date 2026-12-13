// Maquettes du 13/12/2026 (1.0.3) : valeurs reliées montrées en clair (plus de code « {{ … }} »
// dans les réglages), « Do not optimize » par fichier et par image.
// Usage : node tools/maquettes/lot-103b.mjs [dark|light] [noms,séparés]
// Pont : copie de MATV sur 8199 ; interface sur 8170.
import { createRequire } from 'node:module';
import fs from 'node:fs';
const { chromium } = createRequire('/home/claude/revel/tools/')('playwright');
const OUT = '/home/claude/revel/docs/maquettes/2026-12-13';
fs.mkdirSync(OUT, { recursive: true });
const theme = process.argv[2] || 'dark';
const only = process.argv[3] ? process.argv[3].split(',') : null;
const mock = fs.readFileSync('/home/claude/revel/apps/revel-ui/dev/mock-tauri.js', 'utf8');
const SITE = 'http://127.0.0.1:8199';
const ui = (d, s = 16) => `<svg class="icon" viewBox="0 0 16 16" width="${s}" height="${s}" aria-hidden="true" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">${d}</svg>`;
const I = {
  db: ui('<ellipse cx="8" cy="4" rx="5" ry="2"/><path d="M3 4v8c0 1.1 2.2 2 5 2s5-.9 5-2V4M3 8c0 1.1 2.2 2 5 2s5-.9 5-2"/>', 12),
  link: ui('<path d="M6.5 9.5a3 3 0 0 0 4.2 0l2-2a3 3 0 0 0-4.2-4.2l-.8.8M9.5 6.5a3 3 0 0 0-4.2 0l-2 2a3 3 0 0 0 4.2 4.2l.8-.8"/>'),
  more: ui('<circle cx="3.5" cy="8" r=".9" fill="currentColor"/><circle cx="8" cy="8" r=".9" fill="currentColor"/><circle cx="12.5" cy="8" r=".9" fill="currentColor"/>'),
  chev: ui('<path d="m4.5 6.5 3.5 3.5 3.5-3.5"/>', 12),
  globe: ui('<circle cx="8" cy="8" r="5.5"/><path d="M2.5 8h11M8 2.5c1.6 1.7 2.4 3.5 2.4 5.5S9.6 11.8 8 13.5C6.4 11.8 5.6 10 5.6 8S6.4 4.2 8 2.5z"/>', 12),
  key: ui('<circle cx="5.5" cy="10.5" r="2.5"/><path d="m7.3 8.7 5.2-5.2M10.5 5.5l1.5 1.5"/>', 12),
  search: ui('<circle cx="7" cy="7" r="4"/><path d="m10 10 3 3"/>'),
  open: ui('<path d="M6.5 3.5h-3v9h9v-3M9 3h4v4M13 3 7.5 8.5"/>'),
  unlink: ui('<path d="M6.5 9.5a3 3 0 0 0 4.2 0l2-2a3 3 0 0 0-4.2-4.2M3 3l10 10"/>'),
};
const CSS = `
.mq-pill{display:inline-flex;align-items:center;gap:4px;height:22px;padding:0 8px 0 6px;border-radius:11px;background:var(--comp-bg);color:var(--comp);font-size:var(--text-xs);font-weight:var(--weight-medium);white-space:nowrap;max-width:100%;overflow:hidden;text-overflow:ellipsis}
.mq-pill svg.icon{flex:none}
.mq-pill--sm{height:18px;padding:0 6px 0 5px;border-radius:9px;vertical-align:middle;align-self:flex-start}
.mq-bind{color:var(--comp)!important;background:color-mix(in srgb,var(--comp) 18%,transparent)!important}
.mq-tile-name{display:flex;flex-direction:column;gap:3px;min-width:0;flex:1}
.mq-tile-name b{font-weight:var(--weight-medium);font-size:var(--text-sm);overflow:hidden;text-overflow:ellipsis;white-space:nowrap}
.mq-fieldbtn{display:inline-flex;align-items:center;gap:4px}
.mq-chips{display:flex;flex-wrap:wrap;align-items:center;gap:2px;min-height:28px;padding:3px 6px;border:1px solid var(--line-strong);border-radius:var(--radius-md);background:var(--bg);font-family:var(--font-mono);font-size:var(--text-xs);color:var(--text-muted)}
.mq-res{font-family:var(--font-mono);font-size:var(--text-xs);color:var(--text-faint);overflow:hidden;text-overflow:ellipsis;white-space:nowrap}
.mq-linkbox{display:flex;align-items:center;gap:6px;min-height:28px;padding:0 4px 0 6px;border:1px solid var(--line-strong);border-radius:var(--radius-md);background:var(--bg)}
.mq-linkbox .mq-res{flex:1}
.mq-menu{position:fixed;z-index:9999;min-width:230px;padding:4px;border-radius:var(--radius-lg);background:var(--surface-raised);box-shadow:var(--shadow-dialog)}
.mq-menu .mi{display:flex;align-items:center;gap:8px;height:28px;padding:0 8px;border-radius:var(--radius-sm);font-size:var(--text-md);color:var(--text)}
.mq-menu .mi svg.icon{color:var(--text-muted)}
.mq-menu .mi.is-hot{background:var(--surface-hover)}
.mq-menu .mi .note{margin-left:auto;font-size:var(--text-xs);color:var(--text-muted)}
.mq-menu hr{border:0;border-top:1px solid var(--line);margin:4px 0}
.mq-menu .mt{padding:6px 8px 2px 32px;font-size:var(--text-xs);font-weight:var(--weight-medium);color:var(--text-faint)}
.mq-native{display:inline-flex;align-items:center;height:18px;padding:0 6px;border-radius:4px;background:var(--surface-active);color:var(--text-muted);font-size:10px;font-weight:var(--weight-medium);margin-left:6px}
.mq-hl{box-shadow:0 0 0 1px var(--set-text);border-radius:var(--radius-md)}
`;
const browser = await chromium.launch();
const shot = async (page, name, clip) => { await page.waitForTimeout(400); await page.screenshot({ path: `${OUT}/${name}-${theme}.png`, clip }); console.log('ok', name); };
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
const frame = (page) => page.frames().find((f) => f.url().includes('rv='));
const right = (page) => page.evaluate(() => { const r = document.querySelector('.dock-col--right').getBoundingClientRect(); return { x: Math.round(r.x), y: Math.round(r.y), width: Math.round(r.width), height: Math.round(r.height) }; });
// Clic dans le canevas sur la première image dont l'adresse correspond.
const clickImg = async (page, re) => {
  const f = frame(page);
  await f.evaluate((src) => { const i = [...document.querySelectorAll('img')].find((x) => new RegExp(src).test(x.getAttribute('src') || '')); i.scrollIntoView({ block: 'center' }); }, re);
  await page.waitForTimeout(500);
  const pt = await f.evaluate((src) => { const i = [...document.querySelectorAll('img')].find((x) => new RegExp(src).test(x.getAttribute('src') || '')); const r = i.getBoundingClientRect(); return [r.x + r.width / 2, r.y + r.height / 2]; }, re);
  const box = await page.locator('iframe.canvas-frame').boundingBox();
  const sc = await page.evaluate(() => { const fr = document.querySelector('iframe.canvas-frame'); const m = /scale\(([\d.]+)\)/.exec(fr.style.transform || ''); return m ? +m[1] : 1; });
  await page.mouse.click(box.x + pt[0] * sc, box.y + pt[1] * sc); await page.waitForTimeout(1000);
};

// ------------------------------------------------------------------ 1. Image reliée à un champ
// Plus de « Image (address) » en code : la vignette du média réel (celui de la fiche montrée dans
// le canevas), son nom, ses dimensions, et la pastille violette du champ.
const boundImage = (page, menu) => page.evaluate(({ I, SITE, menu }) => {
  const f = [...document.querySelectorAll('[data-panel="styles"] .field')].find((x) => /Image \(address\)/.test(x.textContent));
  const tile = document.createElement('div'); tile.className = 'field image-tile-field';
  tile.innerHTML = `<span class="label">Image</span><div class="image-tile-row"><button class="image-tile" type="button"><img src="${SITE}/media/apps/cleis-dark.png" alt=""></button>
    <span class="mq-tile-name"><b>cleis-dark.png</b><span class="mq-pill mq-pill--sm" title="Image of the Apps entry shown here (Cleis): changed in the CMS">${I.db}<span>Icon (dark)</span></span></span>
    <button class="icon-btn icon-btn--small mq-bind" title="Linked to the field “Icon (dark)” of the entry">${I.link}</button>
    <button class="icon-btn icon-btn--small ${menu ? 'mq-btn-on' : ''}" title="More">${I.more}</button></div>`;
  f.replaceWith(tile);
  // Outil « CMS field » : forme « Image » et champ nommé (plus de « Text » par défaut).
  const t = document.querySelector('[data-panel="styles"] .cms-field-tool');
  if (t) {
    t.querySelectorAll('[data-as]').forEach((b) => b.classList.toggle('is-on', b.dataset.as === 'image'));
    const fs = [...t.querySelectorAll('label.field')].find((x) => /^Field/.test(x.textContent.trim()));
    const sel = fs && fs.querySelector('select'); if (sel) { sel.innerHTML = '<option>Icon (dark)</option>'; }
  }
  if (menu) {
    const b = tile.querySelector('.mq-btn-on').getBoundingClientRect();
    const m = document.createElement('div'); m.className = 'mq-menu';
    m.innerHTML = `<div class="mt">Field</div>`
      + `<div class="mi">${I.db}<span>Icon</span><span class="note">cleis.png</span></div>`
      + `<div class="mi is-hot">${I.db}<span>Icon (dark)</span><span class="note">✓</span></div>`
      + `<hr><div class="mi">${I.search}<span>Show in Media</span></div>`
      + `<div class="mi">${I.open}<span>Open the entry in CMS</span></div>`
      + `<hr><div class="mi">${I.unlink}<span>Unlink, keep this image</span></div>`;
    document.body.appendChild(m);
    m.style.left = Math.round(b.right - m.offsetWidth) + 'px'; m.style.top = Math.round(b.bottom + 4) + 'px';
  }
}, { I, SITE, menu });
await run('valeurs-1', async (page) => { await clickImg(page, 'cleis'); await boundImage(page, false); await shot(page, 'valeurs-1', await right(page)); });
await run('valeurs-2', async (page) => { await clickImg(page, 'cleis'); await boundImage(page, true); await shot(page, 'valeurs-2', await right(page)); });

// ------------------------------------------------------------------ 3. Lien et attribut reliés
// Lien : pastille du champ et adresse obtenue (en clair, discrète). Attribut composé : pastilles
// des valeurs au milieu du texte écrit.
await run('valeurs-3', async (page) => {
  await clickImg(page, 'cleis');
  await boundImage(page, false);
  await page.evaluate(({ I }) => {
    const st = document.querySelector('[data-panel="styles"] .styles');
    st.querySelectorAll('.cms-field-tool, .hover-media, .crop-field').forEach((x) => x.remove());
    const first = st.querySelector('details.style-section');
    const row = (label, tip, control) => `<div class="style-row"><span class="style-label" title="${tip}"><span class="style-label-text">${label}</span></span><div class="style-control">${control}</div></div>`;
    const d = document.createElement('details'); d.className = 'style-section'; d.open = true;
    d.innerHTML = `<summary><span>Link</span><i class="dot is-on"></i></summary><div class="style-section-body">`
      + `<div class="field"><span class="label" title="Page of the entry shown here">Address</span><div class="mq-linkbox"><span class="mq-pill mq-pill--sm">${I.db}<span>Entry page</span></span><span class="mq-res">/cleis/</span><button class="icon-btn icon-btn--small" title="Choose another value">${I.chev}</button></div></div>`
      + row('New tab', '', '<label class="switch"><input type="checkbox"><span class="switch-track"></span></label>')
      + `</div>`;
    first.parentNode.insertBefore(d, first);
    const a = document.createElement('details'); a.className = 'style-section'; a.open = true;
    a.innerHTML = `<summary><span>Attributes</span><i class="dot is-on"></i></summary><div class="style-section-body">`
      + `<div class="field"><span class="label">data-index</span><div class="mq-chips">/media/manual/<span class="mq-pill mq-pill--sm">${I.key}<span>App key</span></span>/search-<span class="mq-pill mq-pill--sm">${I.globe}<span>Language</span></span>.json</div><span class="mq-res">/media/manual/cleis/search-en.json</span></div>`
      + `</div>`;
    first.parentNode.insertBefore(a, first);
    (st.closest('.panel-pad') || st.parentElement).scrollTop = 0;
  }, { I });
  await shot(page, 'valeurs-3', await right(page));
});

// ------------------------------------------------------------------ 4-5. « Do not optimize »
// Par fichier (fiche du média) : publié tel quel partout où il sert. Par image (réglages) : la même
// option, reprise du fichier, réglable ici ; repère « Native » sur la vignette.
await run('optim-1', async (page) => {
  await page.click('.dock-tab[data-panel="assets"]'); await page.waitForTimeout(800);
  await page.locator('.media .asset').first().dblclick(); await page.waitForTimeout(900);
  await page.evaluate(() => {
    const body = document.querySelector('.media-details .page-settings-body');
    const alt = body.querySelector('label.field');
    const r = document.createElement('label'); r.className = 'view-line mq-hl';
    r.title = 'Published as it is, at its native quality: no smaller sizes, no AVIF or WebP. Every page using this file follows.';
    r.innerHTML = '<span>Do not optimize</span><span class="switch"><input type="checkbox" checked><span class="switch-track"></span></span>';
    r.style.padding = '4px 6px'; r.style.margin = '8px 0 0';
    alt.after(r);
    const facts = body.querySelector('.media-facts');
    facts.insertAdjacentHTML('beforeend', '<dt>Published</dt><dd>As it is · 31 KB</dd>');
  });
  const b = await page.evaluate(() => { const r = document.querySelector('.media-details').getBoundingClientRect(); return { x: Math.round(r.x), y: Math.round(r.y), width: Math.round(r.width), height: Math.round(Math.min(r.height, 520)) }; });
  await shot(page, 'optim-1', b);
});
await run('optim-2', async (page) => {
  await clickImg(page, 'background');
  await page.evaluate(() => {
    const c = document.querySelector('[data-panel="styles"] .content-settings');
    const meta = c.querySelector('.image-tile-meta'); if (meta) meta.insertAdjacentHTML('beforeend', '<span class="mq-native" title="Published as it is (Do not optimize)">Native</span>');
    const alt = [...c.querySelectorAll('label.field')].find((x) => /Alternative/.test(x.textContent));
    const r = document.createElement('label'); r.className = 'view-line mq-hl';
    r.title = 'Published as it is, at its native quality, for this image only. Off: the file\'s setting.';
    r.innerHTML = '<span>Do not optimize</span><span class="switch"><input type="checkbox" checked><span class="switch-track"></span></span>';
    r.style.padding = '4px 6px';
    alt.after(r);
  });
  await shot(page, 'optim-2', await right(page));
});
await browser.close();
