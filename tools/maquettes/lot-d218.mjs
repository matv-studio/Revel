// Maquettes du 10/12/2026 (D-218) : outil « Previous / Next » (contenu voisin, nomenclature de
// Framer), import des collections avec les pages, styles de texte rangés par glisser, valeur battue
// par une règle plus forte (mode classes). Interface réelle retouchée dans la page avant capture.
// Usage : node tools/maquettes/lot-d218.mjs [dark|light] [noms,séparés]
// Pont : Eyecandy (modèle, anglais) sur 8190 ; interface sur 8170.
import { createRequire } from 'node:module';
import fs from 'node:fs';
const { chromium } = createRequire('/home/claude/revel/tools/')('playwright');
const OUT = '/home/claude/revel/docs/maquettes/2026-12-10';
fs.mkdirSync(OUT, { recursive: true });
const theme = process.argv[2] || 'dark';
const only = process.argv[3] ? process.argv[3].split(',') : null;
const mock = fs.readFileSync('/home/claude/revel/apps/revel-ui/dev/mock-tauri.js', 'utf8');
const EYE = 'http://127.0.0.1:8190';

const svg = (d, s = 16) => `<svg class="icon" viewBox="0 0 16 16" width="${s}" height="${s}" aria-hidden="true" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">${d}</svg>`;
const I = {
  grip: svg('<circle cx="6" cy="4" r=".6"/><circle cx="10" cy="4" r=".6"/><circle cx="6" cy="8" r=".6"/><circle cx="10" cy="8" r=".6"/><circle cx="6" cy="12" r=".6"/><circle cx="10" cy="12" r=".6"/>', 14),
  chev: svg('<path d="m4.5 6.5 3.5 3.5 3.5-3.5"/>'), chevR: svg('<path d="m6.5 4.5 3.5 3.5-3.5 3.5"/>'),
  link: svg('<path d="M6.5 9.5l3-3"/><path d="M7 4.5l1-1a2.5 2.5 0 0 1 3.5 3.5l-1 1"/><path d="M9 11.5l-1 1a2.5 2.5 0 0 1-3.5-3.5l1-1"/>'),
  section: svg('<rect x="1.5" y="3" width="13" height="10" rx="1.5"/><path d="M1.5 6h13"/>'),
  frame: svg('<rect x="2.5" y="2.5" width="11" height="11" rx="1.5"/>'),
  text: svg('<path d="M3 3.5h10M8 3.5v9"/>'),
  image: svg('<rect x="2" y="3" width="12" height="10" rx="1.5"/><circle cx="6" cy="6.5" r="1.2"/><path d="m2.5 12 4-3.5 3 2.5 2-1.5 2 2"/>'),
  db: svg('<ellipse cx="8" cy="4" rx="5" ry="2"/><path d="M3 4v8c0 1.1 2.2 2 5 2s5-.9 5-2V4M3 8c0 1.1 2.2 2 5 2s5-.9 5-2"/>'),
  // Précédent / suivant : deux chevrons de part et d'autre d'une fiche.
  prevnext: svg('<rect x="5" y="3" width="6" height="10" rx="1"/><path d="M3 6 1.5 8 3 10M13 6l1.5 2-1.5 2"/>'),
  alert: svg('<path d="M8 2.5 14 13H2z"/><path d="M8 6.5v3M8 11.2v.01"/>'),
  more: svg('<circle cx="4" cy="8" r=".7"/><circle cx="8" cy="8" r=".7"/><circle cx="12" cy="8" r=".7"/>'),
  arrowR: svg('<path d="M3 8h10M9 4l4 4-4 4"/>'),
};
const CSS = `
.mq-count{margin-left:auto;font-size:var(--text-xs);color:var(--text-faint);font-variant-numeric:tabular-nums}
.mq-dialog-wrap{position:fixed;inset:0;z-index:90;display:grid;place-items:center;background:var(--overlay)}
.mq-ro{display:flex;gap:4px;align-items:center}
.mq-ro .input{flex:1;border-style:dashed;background:transparent;color:var(--text-muted)}
.mq-ro button{display:grid;place-items:center;width:24px;height:24px;border:0;border-radius:4px;background:none;color:var(--text-muted)}
.mq-imp-sec{margin:10px 2px 4px;font-size:var(--text-xs);font-weight:var(--weight-medium);color:var(--text-faint)}
.mq-grip{display:grid;place-items:center;width:18px;height:24px;color:var(--text-faint);border-radius:4px;flex:none;cursor:grab}
.mq-dragging{opacity:.45}
.mq-dropline{height:2px;background:var(--focus, var(--set-text));border-radius:2px;margin:-1px 0}
.mq-warn{display:grid;place-items:center;width:24px;height:24px;padding:0;border:0;border-radius:4px;background:none;color:var(--warning-text);flex:none}
.mq-warn.is-open{background:var(--surface-hover)}
.mq-pop{position:absolute;z-index:60;width:260px;padding:10px 12px;border-radius:var(--radius-lg);background:var(--surface-raised);box-shadow:var(--shadow-dialog);font-size:var(--text-sm);color:var(--text-muted);display:flex;flex-direction:column;gap:8px}
.mq-pop b{color:var(--text);font-weight:var(--weight-medium)}
.mq-pop code{font-family:var(--font-mono);font-size:11px;color:var(--text)}
.mq-pop .mq-pop-acts{display:flex;gap:6px}
`;
const browser = await chromium.launch();
const shot = async (page, name, clip) => { await page.waitForTimeout(500); await page.screenshot({ path: `${OUT}/${name}-${theme}.png`, clip }); console.log('ok', name); };
const open = async (bridge, extra = '') => {
  const page = await browser.newPage({ viewport: { width: 1440, height: 900 }, deviceScaleFactor: 1 });
  page.on('pageerror', (e) => console.log('pageerror', e.message.slice(0, 200)));
  await page.addInitScript(mock);
  await page.goto(`http://127.0.0.1:8170/#lang=en&theme=${theme}${extra === 'classes' ? '' : '&simple=1'}&bridge=${encodeURIComponent(bridge)}`);
  await page.click('.site-open'); await page.waitForSelector('iframe.canvas-frame'); await page.waitForTimeout(4500);
  const later = page.locator('.dialog .btn', { hasText: /^Not now$/ }); if (await later.count()) { await later.first().click(); await page.waitForTimeout(300); }
  await page.addStyleTag({ content: CSS });
  return page;
};
const run = async (name, fn, extra) => {
  if (only && !only.includes(name)) return;
  const page = await open(EYE, extra);
  try { await fn(page); } catch (e) { console.log('ECHEC', name, e.message.split('\n')[0]); await page.screenshot({ path: `${OUT}/echec-${name}.png` }); }
  await page.close();
};
const tab = async (page, id) => { await page.click(`.dock-tab[data-panel="${id}"]`); await page.waitForTimeout(400); };
const frame = (page) => page.frames().find((f) => f.url().includes('rv='));
const layerRow = ([d, icon, name, prev, o = {}]) => `<div style="--depth:${d}" class="layer${o.sel ? ' is-selected' : ''}" role="treeitem" data-depth="${d}">
  <span class="layer-guides" aria-hidden="true"></span>
  <button class="layer-toggle${o.leaf ? ' is-hidden' : ''}" tabindex="-1">${o.closed ? I.chevR : I.chev}</button>
  <span class="layer-icon">${I[icon] || icon}</span><span class="layer-label${o.named ? ' is-named' : ''}">${name}</span>
  ${prev ? `<span class="layer-preview${o.prop ? ' is-prop' : ''}">${prev}</span>` : ''}
  <span class="layer-marks">${o.tool ? `<span class="layer-mark layer-tool">${I[o.tool]}</span>` : ''}</span></div>`;
const setLayers = (page, rows) => page.evaluate((html) => { const t = document.querySelector('.layers-tree'); t.innerHTML = html; t.scrollTop = 0; }, rows.map(layerRow).join(''));
const setTool = (page, html, title) => page.evaluate(({ html, title }) => {
  const p = document.querySelector('.dock-panel[data-panel="styles"]');
  if (title) { const h = [...p.querySelectorAll('*')].find((e) => e.children.length === 0 && /^(Span|Link|Text|Frame|Heading 1)$/.test(e.textContent.trim())); if (h) h.textContent = title; }
  p.querySelectorAll('section.text-fields').forEach((x) => x.remove());
  const cs = p.querySelector('.content-settings');
  if (cs) cs.innerHTML = html; else p.querySelector('div')?.insertAdjacentHTML('afterbegin', html);
  p.scrollTop = 0; p.querySelectorAll('*').forEach((e) => { if (e.scrollTop) e.scrollTop = 0; });
}, { html, title });
const row = (label, control, o = {}) => `<div class="style-row"><span class="style-label${o.here ? ' is-here' : ''}" title="${o.tip || ''}"><span class="style-label-text">${label}</span></span><div class="style-control">${control}</div></div>`;
const seg = (opts, on) => `<div class="seg seg--small" role="radiogroup">${opts.map((x, i) => `<button role="radio" class="${i === on ? 'is-on' : ''}" title="${x.tip || ''}"><span>${x.label}</span></button>`).join('')}</div>`;
const sel = (v) => `<div class="select"><select class="input"><option>${v}</option></select></div>`;

// Page d'une œuvre ouverte dans l'éditeur (contenu « Aurora » de la collection Pieces).
const openPiece = async (page) => {
  await tab(page, 'pages');
  await page.evaluate(() => {
    const r = document.querySelector('.collection-row');
    (r?.querySelector('.list-chevron') || r)?.click();
  });
  await page.waitForTimeout(700);
  console.log('rows', await page.$$eval('.page-row', (l) => l.map((e) => e.dataset.url)));
  const item = page.locator('.page-row[data-url^="/pieces/"]:not([data-url="/pieces/"])').first();
  await item.click(); await page.waitForTimeout(4000);
};

// ------------------------------------------------------------------ 1. Previous / Next : réglages
await run('prevnext-1', async (page) => {
  await openPiece(page);
  const f = frame(page);
  // Bloc « Next piece » : titre et image du contenu suivant (ce que l'outil affichera).
  await f.evaluate(() => {
    const a = document.querySelector('.next, a[class*="next"]');
    if (!a) return;
    a.scrollIntoView({ block: 'center' });
    const t = a.querySelector('[class*="next__title"]');
    if (t) t.firstChild.textContent = 'Liquid chrome';
  });
  await page.waitForTimeout(600);
  await f.click('a[class*="next"]', { force: true, timeout: 3000, position: { x: 6, y: 6 } });
  await page.waitForTimeout(800);
  await tab(page, 'layers');
  await setLayers(page, [
    [0, 'section', 'More pieces', '', { named: true }],
    [1, 'prevnext', 'Next item', 'Pieces', { sel: true, tool: 'prevnext' }],
    [2, 'link', 'Link', 'Liquid chrome'],
    [3, 'text', 'Text', 'Next piece', { leaf: true }],
    [3, 'text', 'Text', 'Title', { leaf: true, prop: true }],
    [1, 'text', 'Text', 'More pieces', { leaf: true }],
    [1, 'frame', 'Frame', '', { closed: true }],
    [2, 'db', 'List · Pieces', '', { closed: true }],
  ]);
  await tab(page, 'styles');
  await setTool(page, `<div class="insp-group"><p class="panel-title tool-head">${I.prevnext}<span>Previous / Next</span></p>
    ${row('Collection', sel('Pieces · this page'), { tip: 'Collection of the page that shows this block' })}
    ${row('Item', seg([{ label: 'Previous' }, { label: 'Next' }], 1), { here: true, tip: 'Item shown: the one before or after this page in the collection order' })}
    ${row('At the ends', seg([{ label: 'Hide', tip: 'First and last item: the block is not shown' }, { label: 'Loop', tip: 'After the last item comes the first one' }], 1), { here: true })}
    ${row('Order', `<div class="mq-ro" title="Order of the collection, set in its settings"><input class="input" readonly value="Order ↑"><button title="Collection settings">${I.link}</button></div>`)}
  </div>`, 'Next item');
  await shot(page, 'prevnext-1');
});

// ------------------------------------------------------------------ 2. Previous / Next : Insert
await run('prevnext-2', async (page) => {
  await openPiece(page);
  await tab(page, 'insert');
  await page.evaluate((ico) => {
    const p = document.querySelector('.dock-panel[data-panel="insert"]');
    const field = [...p.querySelectorAll('.insert-item')].find((b) => /CMS field/i.test(b.textContent));
    if (!field) return;
    const b = field.cloneNode(true);
    b.dataset.item = 'insert-prevnext';
    b.title = 'Link to the item before or after this page, with its fields (title, image)';
    const label = [...b.querySelectorAll('span')].reverse().find((s) => s.children.length === 0 && s.textContent.trim());
    if (label) label.textContent = 'Previous / Next';
    const icon = b.querySelector('svg'); if (icon) icon.outerHTML = ico;
    b.classList.add('is-hover');
    b.style.background = 'var(--surface-hover)';
    field.after(b);
    b.scrollIntoView({ block: 'center' });
  }, I.prevnext.replace('width="16" height="16"', 'width="20" height="20"'));
  await shot(page, 'prevnext-2');
});

// ------------------------------------------------------------------ 3. Import des collections
await run('cmsimport-3', async (page) => {
  await tab(page, 'pages');
  const btn = page.locator('.dock-panel[data-panel="pages"] [data-action="import-pages"], .dock-panel[data-panel="pages"] .panel-foot .icon-btn').first();
  await btn.click(); await page.waitForTimeout(900);
  await page.evaluate((I) => {
    const box = document.querySelector('.import-box');
    if (!box) return;
    const s = box.querySelector('.import-site select');
    if (s) s.innerHTML = '<option>Eyecandy Demo</option>';
    const it = (name, detail, on, cls = '') => `<label class="import-item ${cls}"><input type="checkbox" class="check" ${on ? 'checked' : ''}><span class="import-item-name">${name}</span><span class="import-item-detail mono">${detail}</span></label>`;
    const items = `<div class="import-items" role="group">
      <p class="mq-imp-sec">Pages</p>
      ${it('Home', '/', false)}${it('Pieces', '/pieces/', true)}${it('Contact', '/contact/', false)}
      <p class="mq-imp-sec" title="A collection brings its items, their fields, their page template and the media they use">Collections</p>
      ${it('Pieces <span class="chip" style="margin-left:6px">8 items</span>', '/pieces/{slug}/', true)}
    </div>`;
    const old = box.querySelector('.import-items, .import-empty, .import-loading');
    if (old) old.outerHTML = items; else box.querySelector('.import-bring')?.insertAdjacentHTML('beforebegin', items);
    const sum = box.querySelector('.import-summary');
    if (sum) { sum.textContent = '1 page · 1 collection (8 items) · 2 components · 27 media'; sum.title = 'Reused: piece-card (identical). Classes renamed: none.'; }
    const bl = box.querySelector('.import-bring .label'); if (bl) bl.textContent = 'Bring what these pages use (components, collections, styles, media)';
    const go = box.querySelector('.import-go'); if (go) { go.textContent = 'Import'; go.disabled = false; }
  }, I);
  await shot(page, 'cmsimport-3');
});

// ------------------------------------------------------------------ 4. Styles de texte rangés par glisser
await run('textstyles-4', async (page) => {
  await page.locator('.view-tab', { hasText: /^Settings$/ }).first().click(); await page.waitForTimeout(900);
  const styles = page.locator('.settings-nav-item', { hasText: /^Styles$/ }).first();
  if (await styles.count()) { await styles.click(); await page.waitForTimeout(900); }
  await page.evaluate((I) => {
    const sec = document.querySelector('.ts-settings'); if (!sec) return;
    sec.scrollIntoView({ block: 'start' }); sec.closest('.settings-content, main, .settings-scroll')?.scrollBy(0, -60);
    const table = sec.querySelector('.ts-table');
    table.style.setProperty('--ts-grip', '22px');
    const head = table.querySelector('.ts-head');
    head.insertAdjacentHTML('afterbegin', '<span></span>');
    const rows = [...table.querySelectorAll('.ts-item')];
    rows.forEach((r, i) => {
      const line = r.querySelector('.ts-line');
      line.insertAdjacentHTML('afterbegin', `<span class="mq-grip" title="Drag to reorder">${I.grip}</span>`);
    });
    // Grille : une colonne de plus pour la poignée.
    [head, ...rows.map((r) => r.querySelector('.ts-line'))].forEach((e) => {
      const cs = getComputedStyle(e).gridTemplateColumns;
      e.style.gridTemplateColumns = '22px ' + cs;
    });
    // Tailles lisibles : valeur calculée à la largeur de la colonne, formule en info-bulle.
    const widths = [1440, 991, 767];
    const calc = (t, w) => {
      const v = t.replace(/\s+/g, '');
      const m = v.match(/^clamp\(([\d.]+)px,([\d.]+)vw,([\d.]+)px\)$/);
      if (m) return Math.round(Math.min(+m[3], Math.max(+m[1], w * m[2] / 100)));
      const k = v.match(/^var\(--text-(\d+)\)$/); if (k) return +k[1];
      return null;
    };
    rows.forEach((r) => {
      [...r.querySelectorAll('.ts-size')].forEach((c, i) => {
        const t = c.textContent; const n = calc(t, widths[i] || 767);
        if (n !== null) { c.title = t.replace(/\s+/g, ''); c.textContent = n; }
      });
    });
    if (rows[1] && rows[3]) {
      rows[1].classList.add('mq-dragging');
      rows[3].insertAdjacentHTML('afterend', '<div class="mq-dropline"></div>');
    }
  }, I);
  await shot(page, 'textstyles-4');
});

// ------------------------------------------------------------------ 5. Valeur battue par une règle plus forte
await run('override-5', async (page) => {
  const f = frame(page);
  await f.$eval('h1', (e) => e.scrollIntoView({ block: 'center' }));
  await f.click('h1', { force: true }); await page.waitForTimeout(900);
  await tab(page, 'styles');
  await page.evaluate((I) => {
    const p = document.querySelector('.dock-panel[data-panel="styles"]');
    const rowEl = [...p.querySelectorAll('.style-row')].find((r) => /^Size$/.test(r.querySelector('.style-label-text')?.textContent.trim() || ''));
    if (!rowEl) return;
    rowEl.scrollIntoView({ block: 'center' });
    const lab = rowEl.querySelector('.style-label'); lab.classList.add('is-here');
    const input = rowEl.querySelector('input'); if (input) input.value = '32';
    lab.style.display = 'inline-flex'; lab.style.alignItems = 'center'; lab.style.gap = '2px';
    lab.insertAdjacentHTML('beforeend', `<button class="mq-warn is-open" style="width:20px;height:20px" title="A stronger rule wins">${I.alert}</button>`);
    rowEl.style.position = 'relative';
    const r = rowEl.getBoundingClientRect();
    const pop = document.createElement('div');
    pop.className = 'mq-pop';
    pop.innerHTML = `<span><b>A stronger rule wins</b></span><span><code>.hero h1</code> (imported styles) sets <b>48 px</b>: the page shows 48 px, not 32 px.</span>
      <div class="mq-pop-acts"><button class="btn btn--small">Go to the rule</button><button class="btn btn--small">Set 32 px there</button></div>`;
    pop.style.left = (r.left + 4) + 'px'; pop.style.top = (r.bottom + 6) + 'px';
    document.body.appendChild(pop);
  }, I);
  await shot(page, 'override-5');
}, 'classes');

await browser.close();
