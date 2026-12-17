// Maquettes du 09/12/2026 (D-216) : outils d'Eyecandy en un seul menu, repère des composants,
// référencement (aperçu Google et partage), onglets séparés, suppression d'un site.
// Interface réelle retouchée dans la page avant capture.
// Usage : node tools/maquettes/lot-d216.mjs [dark|light] [noms,séparés]
// Ponts : Eyecandy (modèle, anglais) sur 8190, copie du portfolio MATV sur 8191 ; interface sur 8170.
import { createRequire } from 'node:module';
import fs from 'node:fs';
const { chromium } = createRequire('/home/claude/revel/tools/')('playwright');
const OUT = '/home/claude/revel/docs/maquettes/2026-12-09';
fs.mkdirSync(OUT, { recursive: true });
const theme = process.argv[2] || 'dark';
const only = process.argv[3] ? process.argv[3].split(',') : null;
const mock = fs.readFileSync('/home/claude/revel/apps/revel-ui/dev/mock-tauri.js', 'utf8');
const EYE = 'http://127.0.0.1:8190', MATV = 'http://127.0.0.1:8191';

const svg = (d, s = 16) => `<svg class="icon" viewBox="0 0 16 16" width="${s}" height="${s}" aria-hidden="true" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">${d}</svg>`;
const I = {
  grip: svg('<circle cx="6" cy="4" r=".6"/><circle cx="10" cy="4" r=".6"/><circle cx="6" cy="8" r=".6"/><circle cx="10" cy="8" r=".6"/><circle cx="6" cy="12" r=".6"/><circle cx="10" cy="12" r=".6"/>', 14),
  plus: svg('<path d="M8 3v10M3 8h10"/>'),
  dup: svg('<rect x="5.5" y="5.5" width="7" height="7" rx="1.5"/><path d="M3.5 10.5v-6a1 1 0 0 1 1-1h6"/>'),
  trash: svg('<path d="M3 4.5h10M6.5 4.5V3h3v1.5M4.5 4.5l.5 8.5h6l.5-8.5"/>'),
  chev: svg('<path d="m4.5 6.5 3.5 3.5 3.5-3.5"/>'),
  chevR: svg('<path d="m6.5 4.5 3.5 3.5-3.5 3.5"/>'),
  close: svg('<path d="M4.5 4.5l7 7M11.5 4.5l-7 7"/>'),
  more: svg('<circle cx="4" cy="8" r=".7"/><circle cx="8" cy="8" r=".7"/><circle cx="12" cy="8" r=".7"/>'),
  info: svg('<circle cx="8" cy="8" r="5.5"/><path d="M8 7.5v3M8 5.5v.01"/>', 13),
  link: svg('<path d="M6.5 9.5l3-3"/><path d="M7 4.5l1-1a2.5 2.5 0 0 1 3.5 3.5l-1 1"/><path d="M9 11.5l-1 1a2.5 2.5 0 0 1-3.5-3.5l1-1"/>'),
  left: svg('<path d="M13 8H3M7 4L3 8l4 4"/>'), right: svg('<path d="M3 8h10M9 4l4 4-4 4"/>'),
  up: svg('<path d="M8 13V3M4 7l4-4 4 4"/>'), down: svg('<path d="M8 3v10M4 9l4 4 4-4"/>'),
  desktop: svg('<rect x="2" y="3" width="12" height="8" rx="1"/><path d="M6 13.5h4M8 11v2.5"/>'),
  phone: svg('<rect x="4.5" y="1.5" width="7" height="13" rx="1.5"/><path d="M7.5 12.5h1"/>'),
  folder: svg('<path d="M2 4.5a1 1 0 0 1 1-1h3l1.5 1.5H13a1 1 0 0 1 1 1V12a1 1 0 0 1-1 1H3a1 1 0 0 1-1-1z"/>'),
  // Outils
  body: svg('<path d="M4.5 2h4.5l2.5 2.5V13a.5.5 0 0 1-.5.5h-6.5A.5.5 0 0 1 4 13V2.5A.5.5 0 0 1 4.5 2z"/>'),
  frame: svg('<rect x="2.5" y="2.5" width="11" height="11" rx="1.5"/>'),
  section: svg('<rect x="1.5" y="3" width="13" height="10" rx="1.5"/><path d="M1.5 6h13"/>'),
  text: svg('<path d="M3 3.5h10M8 3.5v9"/>'),
  image: svg('<rect x="2" y="3" width="12" height="10" rx="1.5"/><circle cx="6" cy="6.5" r="1.2"/><path d="m2.5 12 4-3.5 3 2.5 2-1.5 2 2"/>'),
  ticker: svg('<rect x="1.5" y="5" width="3.5" height="4" rx="1"/><rect x="6.25" y="5" width="3.5" height="4" rx="1"/><rect x="11" y="5" width="3.5" height="4" rx="1"/><path d="M4 12h8M10 10.5L12 12l-2 1.5"/>'),
  clock: svg('<circle cx="8" cy="8" r="6"/><path d="M8 4.5V8l2.5 1.5"/>'),
  tabs: svg('<rect x="1.5" y="2.5" width="13" height="11" rx="1.5"/><path d="M6 2.5V6h8.5M10.25 2.5V6"/>'),
  comp: svg('<path d="M8 1.5 14.5 8 8 14.5 1.5 8z"/><path d="M8 5 11 8 8 11 5 8z"/>'),
  list: svg('<path d="M5.5 4h8M5.5 8h8M5.5 12h8M2.5 4h.01M2.5 8h.01M2.5 12h.01"/>'),
  star: svg('<path d="M8 2v12M2 8h12M3.8 3.8l8.4 8.4M12.2 3.8l-8.4 8.4"/>'),
  // Nouveaux outils : défilement de côté (piste qui glisse dans un cadre), zone de glisser.
  hscroll: svg('<rect x="1.5" y="3.5" width="13" height="9" rx="1.5"/><rect x="4" y="6" width="3" height="4" rx=".5"/><rect x="8.5" y="6" width="3" height="4" rx=".5"/><path d="M12.5 14.5h-9"/>'),
  dragzone: svg('<rect x="1.5" y="1.5" width="13" height="13" rx="1.5" stroke-dasharray="2 2"/><path d="M8 4.5v7M4.5 8h7M8 4.5 6.8 5.7M8 4.5l1.2 1.2M8 11.5l-1.2-1.2M8 11.5l1.2-1.2M4.5 8l1.2-1.2M4.5 8l1.2 1.2M11.5 8l-1.2-1.2M11.5 8l-1.2 1.2"/>'),
  aa: '<span style="font-size:11px;font-weight:600">T</span>',
};

const CSS = `
.mq-list{display:flex;flex-direction:column;gap:0;padding:2px 0}
.mq-head{display:flex;align-items:center;justify-content:space-between;height:24px;font-size:var(--text-xs);font-weight:var(--weight-medium);color:var(--text-muted)}
.mq-head b{font-weight:var(--weight-medium);color:var(--text-faint);font-variant-numeric:tabular-nums}
.mq-item{position:relative;display:flex;align-items:center;gap:8px;height:32px;padding:0 4px 0 0;border-radius:var(--radius-sm);font-size:var(--text-md)}
.mq-item.is-hover{background:var(--surface-hover)}
.mq-item.is-sel{background:var(--surface-active)}
.mq-grip{display:grid;place-items:center;width:18px;height:24px;color:var(--text-faint);border-radius:4px;flex:none}
.mq-thumb{width:24px;height:24px;border-radius:4px;flex:none;display:grid;place-items:center;background:var(--surface-active);color:var(--text-muted);background-size:cover;background-position:center}
.mq-thumb svg.icon{width:14px;height:14px}
.mq-name{flex:1;min-width:0;white-space:nowrap;overflow:hidden;text-overflow:ellipsis}
.mq-meta{color:var(--text-faint);font-size:var(--text-xs);font-variant-numeric:tabular-nums;white-space:nowrap}
.mq-acts{display:none}
.mq-item.is-hover .mq-acts{display:flex}
.mq-item.is-hover .mq-meta{display:none}
.mq-acts button{display:grid;place-items:center;width:24px;height:24px;border:0;border-radius:4px;background:none;color:var(--text-muted)}
.mq-acts svg.icon{width:14px;height:14px}
.mq-rename{flex:1;height:28px;margin:0;padding:0 7px;border:0;border-radius:var(--radius-md);background:var(--bg);box-shadow:0 0 0 2px var(--focus);color:var(--text);font:inherit}
.mq-addrow{display:flex;gap:6px;margin-top:6px}
.mq-menu{position:absolute;z-index:40;min-width:200px;padding:4px;border-radius:var(--radius-lg);background:var(--surface-raised);box-shadow:var(--shadow-dialog);font-size:var(--text-md)}
.mq-menu .r{display:flex;align-items:center;gap:8px;height:28px;padding:0 8px;border-radius:4px;color:var(--text)}
.mq-menu .r svg{color:var(--text-muted)}
.mq-menu .r.is-hover{background:var(--surface-hover)}
.mq-chip{display:inline-flex;align-items:center;height:22px;padding:0 8px;border-radius:4px;background:var(--surface-active);color:var(--text-muted);font-size:var(--text-xs);font-variant-numeric:tabular-nums}
.mq-sepfield{display:flex;gap:4px}
.mq-sepfield .input{width:100%;text-align:center}
.mq-note{font-size:var(--text-xs);color:var(--text-faint)}
.mq-count{margin-left:auto;font-size:var(--text-xs);color:var(--text-faint);font-variant-numeric:tabular-nums}
.layer .mq-count{margin-left:6px}
.mq-sub{display:flex;flex-direction:column;gap:var(--s-2)}
.mq-inherit .nbox-input,.mq-inherit .input{color:var(--inherit-text)}
/* Aperçus de référencement */
.mq-seohead{display:flex;align-items:center;gap:6px}
.mq-seohead .seg:first-child{flex:1}
.mq-len{margin-left:auto;font-size:var(--text-xs);color:var(--text-faint);font-variant-numeric:tabular-nums}
.mq-len.is-long{color:var(--warning-text)}
.mq-labelrow{display:flex;align-items:center}
.mq-g{padding:12px;border-radius:var(--radius-md);background:#fff;color:#202124;font-family:Arial,Helvetica,sans-serif;border:1px solid var(--line-strong)}
:root[data-theme="dark"] .mq-g{background:#1f1f1f;color:#e8eaed}
.mq-g .site{display:flex;align-items:center;gap:10px}
.mq-g .fav{width:26px;height:26px;border-radius:50%;display:grid;place-items:center;background:#f1f3f4;border:1px solid #dadce0;flex:none}
:root[data-theme="dark"] .mq-g .fav{background:#303134;border-color:#3c4043}
.mq-g .fav img{width:16px;height:16px;object-fit:contain}
.mq-g .nm{font-size:14px;line-height:20px}
.mq-g .url{font-size:12px;line-height:18px;color:#4d5156}
:root[data-theme="dark"] .mq-g .url{color:#bdc1c6}
.mq-g .t{margin-top:6px;font-size:20px;line-height:26px;color:#1a0dab}
:root[data-theme="dark"] .mq-g .t{color:#99c3ff}
.mq-g .d{margin-top:4px;font-size:14px;line-height:22px;color:#4d5156;display:-webkit-box;-webkit-line-clamp:2;-webkit-box-orient:vertical;overflow:hidden}
:root[data-theme="dark"] .mq-g .d{color:#bdc1c6}
.mq-g.is-narrow .t{font-size:18px;line-height:24px}
.mq-g.is-narrow .d{-webkit-line-clamp:3}
.mq-og{border-radius:var(--radius-md);overflow:hidden;border:1px solid var(--line-strong);background:var(--surface-raised)}
.mq-og .im{aspect-ratio:1.91/1;background-size:cover;background-position:center;background-color:#0a0a0a}
.mq-og .tx{padding:8px 10px;display:flex;flex-direction:column;gap:2px}
.mq-og .dom{font-size:11px;color:var(--text-faint);text-transform:uppercase;letter-spacing:.02em}
.mq-og .tt{font-size:13px;font-weight:var(--weight-strong);color:var(--text);white-space:nowrap;overflow:hidden;text-overflow:ellipsis}
.mq-og .dd{font-size:12px;color:var(--text-muted);white-space:nowrap;overflow:hidden;text-overflow:ellipsis}
.mq-prevgrid{display:grid;grid-template-columns:minmax(0,600px) minmax(0,1fr);gap:16px;align-items:start}
.mq-dialog-wrap{position:fixed;inset:0;z-index:90;display:grid;place-items:center;background:var(--overlay)}
`;

const browser = await chromium.launch();
const shot = async (page, name, clip) => { await page.waitForTimeout(400); await page.screenshot({ path: `${OUT}/${name}-${theme}.png`, clip }); console.log('ok', name); };
const open = async (bridge, size = { width: 1440, height: 900 }) => {
  const page = await browser.newPage({ viewport: size, deviceScaleFactor: 1 });
  page.on('pageerror', (e) => console.log('pageerror', e.message.slice(0, 200)));
  await page.addInitScript(mock);
  await page.goto(`http://127.0.0.1:8170/#lang=en&theme=${theme}&simple=1&bridge=${encodeURIComponent(bridge)}`);
  await page.click('.site-open'); await page.waitForSelector('iframe.canvas-frame'); await page.waitForTimeout(4500);
  const later = page.locator('.dialog .btn', { hasText: /^Not now$/ }); if (await later.count()) { await later.first().click(); await page.waitForTimeout(300); }
  await page.addStyleTag({ content: CSS });
  return page;
};
const run = async (name, bridge, fn, size) => {
  if (only && !only.includes(name)) return;
  const page = await open(bridge, size);
  try { await fn(page); } catch (e) { console.log('ECHEC', name, e.message.split('\n')[0]); await page.screenshot({ path: `${OUT}/echec-${name}.png` }); }
  await page.close();
};
const tab = async (page, id) => { await page.click(`.dock-tab[data-panel="${id}"]`); await page.waitForTimeout(400); };
const names = (page) => page.$$eval('.layers-tree .layer', (l) => l.map((e) => (e.querySelector('.layer-label')?.textContent || '').trim()));
const selectAt = async (page, label, offset = 0, nth = 0) => {
  await tab(page, 'layers');
  const n = await names(page); const idx = n.map((x, i) => (x === label ? i : -1)).filter((i) => i >= 0)[nth];
  if (idx === undefined) throw new Error(`calque ${label} absent`);
  await page.locator('.layers-tree .layer').nth(idx + offset).click(); await page.waitForTimeout(900);
  return idx + offset;
};
// Arbre des calques remplacé à partir d'une ligne : [profondeur, icône, nom, aperçu, options].
const layerRow = ([d, icon, name, prev, o = {}]) => `<div style="--depth:${d}" class="layer${o.sel ? ' is-selected' : ''}${o.comp ? ' is-component' : ''}" role="treeitem" data-depth="${d}">
  <span class="layer-guides" aria-hidden="true"></span>
  <button class="layer-toggle${o.leaf ? ' is-hidden' : ''}" tabindex="-1">${o.closed ? I.chevR : I.chev}</button>
  <span class="layer-icon">${I[icon] || icon}</span><span class="layer-label${o.named ? ' is-named' : ''}">${name}</span>
  ${prev ? `<span class="layer-preview${o.prop ? ' is-prop' : ''}">${prev}</span>` : ''}
  ${o.count ? `<span class="mq-count">${o.count}</span>` : ''}
  <span class="layer-marks">${o.tool ? `<span class="layer-mark layer-tool">${I[o.tool]}</span>` : ''}</span></div>`;
const setLayers = (page, rows) => page.evaluate((html) => {
  const t = document.querySelector('.layers-tree'); t.innerHTML = html; t.scrollTop = 0;
}, rows.map(layerRow).join(''));
const leftCol = (page) => page.$eval('.dock-tab[data-panel="layers"]', (t) => { const r = t.closest('.dock-col').getBoundingClientRect(); return { x: r.x, y: r.y, width: r.width, height: r.height }; });
// Contenu de l'onglet Styles : réglages de l'outil remplacés (le reste du panneau gardé dessous).
const setTool = (page, html, title) => page.evaluate(({ html, title }) => {
  const p = document.querySelector('.dock-panel[data-panel="styles"]');
  // Nom du calque en tête ; champ « Text » d'un conteneur retiré (les éléments sont dans la liste).
  if (title) { const h = [...p.querySelectorAll('*')].find((e) => e.children.length === 0 && /^(Frame|Text|Sticker desk|Gallery window.*|Departure board)$/.test(e.textContent.trim())); if (h) h.textContent = title; }
  if (title && title !== 'keep') p.querySelectorAll('section.text-fields').forEach((x) => x.remove());
  const cs = p.querySelector('.content-settings');
  if (cs) cs.innerHTML = html; else p.querySelector('.styles-panel, .inspector, div')?.insertAdjacentHTML('afterbegin', html);
  p.scrollTop = 0; p.querySelectorAll('*').forEach((e) => { if (e.scrollTop) e.scrollTop = 0; });
}, { html, title });
const row = (label, control, o = {}) => `<div class="style-row"><span class="style-label${o.here ? ' is-here' : ''}${o.inh ? ' is-inherited' : ''}" title="${o.tip || ''}"><span class="style-label-text">${label}</span></span><div class="style-control">${control}</div></div>`;
const nbox = (v, unit, o = {}) => `<div class="nbox has-units${o.here ? ' is-here' : ''}"><input class="nbox-input" ${o.ph ? `placeholder="${v}"` : `value="${v}"`}><span class="nbox-suffix">${unit}</span></div>`;
const seg = (opts, on, o = {}) => `<div class="seg${o.small ? ' seg--small' : ''}" role="radiogroup">${opts.map((x, i) => `<button role="radio" class="${i === on ? (o.implied ? 'is-implied' : 'is-on') : ''}" title="${x.tip || ''}">${x.icon ? I[x.icon] : ''}${x.label ? `<span>${x.label}</span>` : ''}</button>`).join('')}</div>`;
const sw = (on) => `<label class="switch"><input type="checkbox" ${on ? 'checked' : ''}><span class="switch-track"></span></label>`;
const sel = (v) => `<div class="select"><select class="input"><option>${v}</option></select></div>`;
const items = ({ title, count, rows, hoverAt, renameAt, add }) => `<div class="mq-list">
  <div class="mq-head"><span>${title}</span><b>${count}</b></div>
  ${rows.map((r, i) => `<div class="mq-item${i === hoverAt ? ' is-hover' : ''}${r.sel ? ' is-sel' : ''}" title="Double-click: edit · Right-click: more">
    <span class="mq-grip">${I.grip}</span><span class="mq-thumb">${I[r.icon] || r.icon}</span>
    ${i === renameAt ? `<input class="mq-rename" value="${r.name}">` : `<span class="mq-name">${r.name}</span><span class="mq-meta">${r.meta || ''}</span>
    <span class="mq-acts"><button title="Duplicate">${I.dup}</button><button title="Remove">${I.trash}</button></span>`}</div>`).join('')}
  <div class="mq-addrow">${add}</div></div>`;
const btn = (label, icon = 'plus', cls = 'btn btn--small') => `<button class="${cls}">${icon ? I[icon] : ''}${label}</button>`;

// ------------------------------------------------------------------ 1. Défilement continu
await run('ticker-1', EYE, async (page) => {
  await selectAt(page, 'Ticker A', 1);
  await tab(page, 'styles');
  await setTool(page, `<div class="insp-group ticker-settings"><p class="panel-title tool-head">${I.ticker}<span>Ticker</span></p>
    ${row('Speed', nbox('70', 'px/s'), { here: true, tip: 'Pixels travelled per second' })}
    ${row('Direction', seg([{ icon: 'left', tip: 'To the left' }, { icon: 'right' }, { icon: 'up' }, { icon: 'down' }], 0, { implied: true }))}
    ${row('Pause on hover', sw(true), { here: true })}
    ${row('Fade', nbox('0', 'px', { ph: true }), { tip: 'Fade at both edges (width)' })}
    ${items({ title: 'Items', count: 6, hoverAt: 1, renameAt: 3, add: btn('Text') + btn('Image') + btn('Icon'), rows: [
      { icon: 'aa', name: 'Appear' }, { icon: 'aa', name: 'Hover' }, { icon: 'aa', name: 'Press' }, { icon: 'aa', name: 'Loop' }, { icon: 'aa', name: 'Scroll' }, { icon: 'aa', name: 'Drag' }] })}
    <p class="panel-title" title="Placed between items by the ticker: not a layer, nothing to repeat">Separator</p>
    ${row('Type', seg([{ label: 'None' }, { label: 'Text' }, { label: 'Icon' }], 1, { small: true }), { here: true })}
    ${row('Text', `<input class="input" value="✺" style="text-align:center">`, { here: true })}
    ${row('Spacing', nbox('48', 'px'), { here: true, tip: 'Space between an item and the separator' })}
    ${row('Item style', `<button class="btn btn--small" style="width:100%" title="Selects all the items in the page: their style is shared">Edit items</button>`)}
    ${row('Separator style', `<button class="btn btn--small" style="width:100%" title="Colour, size and rotation of the separators">Edit separator</button>`)}
  </div>`, 'Ticker');
  await setLayers(page, [
    [0, 'section', 'Room 01 · Rhythm', '', { named: true }],
    [1, 'frame', 'Ticker A', '', { named: true }],
    [2, 'ticker', 'Ticker', 'Appear, Hover, Press…', { sel: true, closed: true, tool: 'ticker' }],
    [1, 'frame', 'Ticker B', '', { named: true }],
    [2, 'ticker', 'Ticker', 'Real HTML, Your files…', { closed: true, tool: 'ticker' }],
    [1, 'frame', 'Frame', ''],
    [2, 'comp', 'Room heading', 'Motion is a language.', { comp: true, prop: true, leaf: true }],
    [2, 'text', 'Manifesto', 'Revel writes real HTML…', { leaf: true, named: true }],
    [1, 'frame', 'Split-flap numbers', '', { named: true, closed: true }],
    [0, 'section', 'Room 02 · Pieces', '', { named: true, closed: true }],
    [0, 'section', 'Room 03 · Touch', '', { named: true, closed: true }],
  ]);
  await shot(page);
  async function shot() { await page.waitForTimeout(300); await page.screenshot({ path: `${OUT}/ticker-1-${theme}.png` }); console.log('ok ticker-1'); }
});

// ------------------------------------------------------------------ 2. Horloge
await run('clock-2', EYE, async (page) => {
  await selectAt(page, 'Departure board', 3);
  await tab(page, 'styles');
  await setTool(page, `<div class="insp-group"><p class="panel-title tool-head">${I.clock}<span>Clock</span><span class="mq-chip" style="margin-left:auto" title="What visitors see now">15:19:06</span></p>
    ${row('Shows', seg([{ label: 'Time' }, { label: 'Date' }, { label: 'Both' }, { label: 'Year' }], 0, { small: true }), { here: true })}
    ${row('Seconds', sw(true), { here: true })}
    ${row('12-hour clock', sw(false))}
    ${row('Time zone', sel('Visitor’s time zone'), { tip: 'Visitor’s own time, or a fixed city: Paris, New York, Tokyo…' })}
    ${row('Language', sel('Page language'), { tip: 'Names of days and months, 24 or 12 hours' })}
    ${row('Without script', `<input class="input" value="12:00:00">`, { tip: 'Shown while the page loads and to search engines' })}
  </div>`, 'Clock');
  await setLayers(page, [
    [0, 'section', 'Room 06 · Showings', '', { named: true }],
    [1, 'frame', 'Frame', ''],
    [2, 'comp', 'Room heading', 'Next showings.', { comp: true, prop: true, leaf: true }],
    [2, 'frame', 'Departure board', '', { named: true }],
    [3, 'frame', 'Board head', '', {}],
    [4, 'text', 'Text', 'Showings', { leaf: true }],
    [4, 'clock', 'Clock', 'Time · seconds', { leaf: true, sel: true, tool: 'clock' }],
    [3, 'list', 'Showing', 'Aurora', { closed: true }],
    [3, 'list', 'Showing', 'Liquid chrome', { closed: true }],
  ]);
  await page.waitForTimeout(300); await page.screenshot({ path: `${OUT}/clock-2-${theme}.png` }); console.log('ok clock-2');
  // Menu des fuseaux ouvert.
  await page.evaluate(({ I }) => {
    const r = [...document.querySelectorAll('.dock-panel[data-panel="styles"] .style-row')].find((x) => /Time zone/.test(x.textContent)).querySelector('.select').getBoundingClientRect();
    document.body.insertAdjacentHTML('beforeend', `<div class="mq-menu" style="left:${r.left}px;top:${r.bottom + 4}px;width:${r.width}px">
      <div class="r is-hover"><span style="width:16px"></span>Visitor’s time zone</div>
      <div class="r"><span style="width:16px"></span>Paris <span class="mq-count">UTC+1</span></div>
      <div class="r"><span style="width:16px"></span>London <span class="mq-count">UTC+0</span></div>
      <div class="r"><span style="width:16px"></span>New York <span class="mq-count">UTC−5</span></div>
      <div class="r"><span style="width:16px"></span>Tokyo <span class="mq-count">UTC+9</span></div>
      <div class="r"><span style="width:16px"></span>Other city…</div></div>`);
  }, { I });
  await page.waitForTimeout(300); await page.screenshot({ path: `${OUT}/clock-2b-${theme}.png` }); console.log('ok clock-2b');
});

// ------------------------------------------------------------------ 3. Défilement de côté
await run('hscroll-3', EYE, async (page) => {
  await selectAt(page, 'Gallery window (+100%)');
  await tab(page, 'styles');
  await setTool(page, `<div class="insp-group"><p class="panel-title tool-head">${I.hscroll}<span>Horizontal scroll</span></p>
    ${row('Direction', seg([{ icon: 'left', tip: 'Items come from the right' }, { icon: 'right', tip: 'Items come from the left' }], 0, { implied: true }))}
    ${row('Length', sel('Content width'), { tip: 'How much page scroll it takes to go through the items: the content width, or a set height (300vh…)' })}
    ${row('Pinned at', nbox('0', 'px', { ph: true }), { tip: 'Distance from the top of the window while the section stays pinned (height of a fixed header)' })}
    ${row('Smoothing', nbox('0.2', 's'), { here: true })}
    ${row('Snap to items', sw(false), { tip: 'Stops on an item when scrolling ends' })}
    ${row('Progress', sw(false), { tip: 'Thin bar under the items' })}
    ${row('On phones', seg([{ label: 'Same' }, { label: 'Swipe' }, { label: 'Stack' }], 1, { small: true }), { here: true, tip: 'Same: moves with the scroll · Swipe: the visitor swipes the row · Stack: items one under the other' })}
    ${row('Gap', nbox('24', 'px'), { here: true })}
  </div>`, 'Horizontal scroll');
  await setLayers(page, [
    [0, 'section', 'Room 02 · Pieces', '', { named: true }],
    [1, 'frame', 'Frame', ''],
    [2, 'comp', 'Room heading', 'Selected pieces.', { comp: true, prop: true, leaf: true }],
    [2, 'text', 'Link', 'All pieces', { closed: true }],
    [1, 'hscroll', 'Horizontal scroll', '', { sel: true, tool: 'hscroll' }],
    [2, 'list', 'List · Pieces', '', { named: true }],
    [3, 'frame', 'Piece card', 'Liquid chrome', { closed: true }],
    [1, 'text', 'Text', 'Keep scrolling', { leaf: true }],
    [0, 'section', 'Room 03 · Touch', '', { named: true, closed: true }],
  ]);
  // Outil dans Insérer (Interactive) : montré à gauche de la colonne.
  await page.waitForTimeout(300); await page.screenshot({ path: `${OUT}/hscroll-3-${theme}.png` }); console.log('ok hscroll-3');
});

// ------------------------------------------------------------------ 4. Zone de glisser
await run('dragzone-4', EYE, async (page) => {
  await selectAt(page, 'Sticker desk');
  await tab(page, 'styles');
  await setTool(page, `<div class="insp-group"><p class="panel-title tool-head">${I.dragzone}<span>Drag zone</span></p>
    ${items({ title: 'Items', count: 6, hoverAt: 2, add: btn('Image') + btn('Text') + btn('Shape'), rows: [
      { icon: 'aa', name: 'Drag me' }, { icon: 'image', name: 'Chrome drop', meta: '640 × 640' }, { icon: 'star', name: 'Star' }, { icon: 'aa', name: 'Spring' }, { icon: 'aa', name: '60 fps' }, { icon: 'aa', name: 'I always come back', sel: true }] })}
    <p class="panel-title" title="For every item; an item changes its own in Effects › Drag">All items</p>
    ${row('Axis', seg([{ label: 'Free' }, { label: 'Horizontal' }, { label: 'Vertical' }], 0, { small: true, implied: true }))}
    ${row('Elastic edge', nbox('40', '%'), { here: true, tip: 'How far an item can be pulled past the edge of the zone, then springs back' })}
    ${row('Momentum', sw(true), { here: true, tip: 'Keeps sliding once thrown' })}
    ${row('Collisions', sw(true), { here: true, tip: 'Items push each other' })}
    ${row('Back on release', sw(false))}
    ${row('Bring to front', sw(true), { here: true, tip: 'The grabbed item goes over the others' })}
    ${row('Random tilt', nbox('8', '°'), { here: true, tip: 'Each item starts slightly rotated, up to this angle' })}
  </div>`, 'Drag zone');
  await setLayers(page, [
    [0, 'section', 'Room 03 · Touch', '', { named: true }],
    [1, 'frame', 'Frame', ''],
    [2, 'comp', 'Room heading', 'Please touch.', { comp: true, prop: true, leaf: true }],
    [2, 'dragzone', 'Drag zone', '', { sel: true, tool: 'dragzone' }],
    [3, 'text', 'Text', 'Drag me', { leaf: true }],
    [3, 'image', 'Image', 'Chrome drop', { leaf: true }],
    [3, 'star', 'Shape', 'Star', { leaf: true }],
    [3, 'text', 'Text', 'Spring', { leaf: true }],
    [3, 'frame', 'Frame', '60 fps', { closed: true }],
    [3, 'text', 'Text', 'I always come back', { leaf: true }],
    [2, 'frame', 'Reveal lens', '', { named: true, closed: true }],
  ]);
  await page.waitForTimeout(300); await page.screenshot({ path: `${OUT}/dragzone-4-${theme}.png` }); console.log('ok dragzone-4');
  await page.evaluate(() => { const l = [...document.querySelectorAll('.layers-tree .layer')]; l.forEach((x) => x.classList.remove('is-selected')); l.find((x) => /I always come back/.test(x.textContent)).classList.add('is-selected'); });
  // Un élément de la zone : Effets › Glisser hérite de la zone (orange), changeable sur lui.
  await tab(page, 'interactions');
  await page.evaluate(({ I }) => {
    const p = document.querySelector('.dock-panel[data-panel="interactions"]');
    const drag = p.querySelector('[data-family="drag"]');
    const html = `<div class="mq-sub" style="padding:0 0 8px">
      <div class="style-row"><span class="style-label is-inherited" title="From the drag zone: click to set here"><span class="style-label-text">Axis</span></span><div class="style-control"><div class="seg seg--small"><button class="is-implied is-inherited"><span>Free</span></button><button><span>Horizontal</span></button><button><span>Vertical</span></button></div></div></div>
      <div class="style-row"><span class="style-label is-inherited"><span class="style-label-text">Elastic edge</span></span><div class="style-control mq-inherit"><div class="nbox has-units"><input class="nbox-input" value="40"><span class="nbox-suffix">%</span></div></div></div>
      <div class="style-row"><span class="style-label is-inherited"><span class="style-label-text">Momentum</span></span><div class="style-control"><label class="switch"><input type="checkbox" checked><span class="switch-track"></span></label></div></div>
      <div class="style-row"><span class="style-label is-here"><span class="style-label-text">Back on release</span></span><div class="style-control"><label class="switch"><input type="checkbox" checked><span class="switch-track"></span></label></div></div></div>`;
    if (drag) { const s = drag.querySelector('.anim-settings') || drag; s.innerHTML = html; drag.scrollIntoView({ block: 'center' }); }
  }, { I });
  await page.waitForTimeout(300); await page.screenshot({ path: `${OUT}/dragzone-4b-${theme}.png` }); console.log('ok dragzone-4b');
});

// ------------------------------------------------------------------ 5. Spécimen de mouvement (onglets)
await run('specimen-5', EYE, async (page) => {
  await selectAt(page, 'Motion specimen');
  await tab(page, 'styles');
  await setLayers(page, [
    [0, 'section', 'Room 05 · Moments', '', { named: true }],
    [1, 'frame', 'Frame', ''],
    [2, 'comp', 'Room heading', 'Four moments.', { comp: true, prop: true, leaf: true }],
    [2, 'tabs', 'Motion specimen', '', { named: true, sel: true, tool: 'tabs' }],
    [3, 'frame', 'Tab bar', '', { closed: true }],
    [3, 'tabs', 'Panel', 'Appear', {}],
    [4, 'frame', 'Tile', 'pop', { closed: true }],
    [4, 'frame', 'Tile', 'flip', { closed: true }],
    [4, 'frame', 'Tile', 'blur', { closed: true }],
    [4, 'frame', 'Tile', 'rotate', { closed: true }],
    [3, 'tabs', 'Panel', 'Hover', { closed: true }],
    [3, 'tabs', 'Panel', 'Press', { closed: true }],
    [3, 'tabs', 'Panel', 'Loop', { closed: true }],
    [0, 'section', 'Room 06 · Showings', '', { named: true, closed: true }],
  ]);
  await page.waitForTimeout(300); await page.screenshot({ path: `${OUT}/specimen-5-${theme}.png` }); console.log('ok specimen-5');
});

// ------------------------------------------------------------------ 6. Repère des composants
await run('component-6', EYE, async (page) => {
  await selectAt(page, 'Room heading', 0, 4);
  await tab(page, 'styles');
  await page.evaluate(() => {
    const p = document.querySelector('.dock-panel[data-panel="styles"]');
    const v = [...p.querySelectorAll('.panel-title, p, span')].find((e) => e.textContent.trim() === 'Variables');
    const html = `<div class="style-row" style="margin-bottom:6px"><span class="style-label is-here" title="Name shown next to the component in Layers, to tell instances apart (empty: the variables chosen in the component)"><span class="style-label-text">Label</span></span><div class="style-control"><input class="input" placeholder="Four moments." value=""></div></div>`;
    if (v) v.insertAdjacentHTML('afterend', html);
  });
  await setLayers(page, [
    [0, 'section', 'Room 00 · Arrival', '', { named: true, closed: true }],
    [0, 'section', 'Room 01 · Rhythm', '', { named: true }],
    [1, 'frame', 'Frame', ''],
    [2, 'comp', 'Room heading', 'Motion is a language.', { comp: true, prop: true, leaf: true }],
    [0, 'section', 'Room 02 · Pieces', '', { named: true }],
    [1, 'frame', 'Pinned view', '', { named: true }],
    [2, 'comp', 'Room heading', 'Selected pieces.', { comp: true, prop: true, leaf: true }],
    [0, 'section', 'Room 03 · Touch', '', { named: true }],
    [1, 'frame', 'Frame', ''],
    [2, 'comp', 'Room heading', 'Please touch.', { comp: true, prop: true, leaf: true }],
    [0, 'section', 'Room 05 · Moments', '', { named: true }],
    [1, 'frame', 'Frame', ''],
    [2, 'comp', 'Room heading', 'Four moments.', { comp: true, prop: true, leaf: true, sel: true }],
    [0, 'section', 'Footer', '', { named: true }],
    [1, 'comp', 'Contact', 'Footer contact', { comp: true, prop: true, leaf: true }],
  ]);
  await page.waitForTimeout(300); await page.screenshot({ path: `${OUT}/component-6-${theme}.png` }); console.log('ok component-6');
  // Définition du composant : propriété montrée par défaut.
  await page.evaluate(({ I }) => {
    const p = document.querySelector('.dock-panel[data-panel="styles"]');
    p.querySelector('.content-settings, .style-row')?.closest('div');
    const box = document.createElement('div');
    box.className = 'insp-group';
    box.innerHTML = `<p class="panel-title tool-head">${I.comp}<span>Room heading</span><span class="mq-count">component</span></p>
      <div class="style-row"><span class="style-label is-here" title="Variable whose value labels each instance in Layers"><span class="style-label-text">Label from</span></span><div class="style-control"><div class="select"><select class="input"><option>Title + Italic word</option></select></div></div></div>
      <div class="mq-list"><div class="mq-head"><span>Variables</span><b>4</b></div>
        ${['Number · text', 'Kicker · text', 'Title · text', 'Italic word · text'].map((n, i) => `<div class="mq-item${i >= 2 ? ' is-sel' : ''}"><span class="mq-grip">${I.grip}</span><span class="mq-thumb">${I.aa}</span><span class="mq-name">${n.split(' · ')[0]}</span><span class="mq-meta">${n.split(' · ')[1]}</span></div>`).join('')}</div>`;
    const first = p.querySelector('.insp-group, .style-row');
    (first?.parentElement || p).prepend(box);
    p.scrollTop = 0;
  }, { I });
  await page.waitForTimeout(300); await page.screenshot({ path: `${OUT}/component-6b-${theme}.png` }); console.log('ok component-6b');
});

// ------------------------------------------------------------------ 7. Référencement : réglages de la page
const FAV = 'http://127.0.0.1:8191/media/brand/favicon-' + (theme === 'dark' ? 'dark' : 'light') + '.svg';
const SHARE = 'http://127.0.0.1:8191/media/brand/share.png';
const gPreview = (narrow) => `<div class="mq-g${narrow ? ' is-narrow' : ''}">
  <div class="site"><span class="fav"><img src="${FAV}"></span><div><div class="nm">MATV</div><div class="url">https://portfolio.example</div></div></div>
  <div class="t">MATV — Portfolio</div>
  <div class="d">Portfolio of Camille Martin, digital artist: creative solutions to your technical problems.</div></div>`;
const ogPreview = `<div class="mq-og"><div class="im" style="background-image:url(${SHARE})"></div><div class="tx"><span class="dom">portfolio.example</span><span class="tt">MATV — Portfolio</span><span class="dd">Portfolio of Camille Martin, digital artist: creative solutions…</span></div></div>`;
await run('seo-7', MATV, async (page) => {
  await page.locator('.row-action[title="Page settings"]').first().click({ force: true }); await page.waitForTimeout(1200);
  await page.evaluate(({ I, g, og, SHARE }) => {
    const fs = document.querySelector('.page-settings-seo');
    fs.innerHTML = `
      <div class="field"><span class="mq-labelrow"><span class="label">Title in search results</span><span class="mq-len" title="Google shows about 60 characters (600 px)">16 / 60</span></span><input class="input" value="MATV — Portfolio"></div>
      <div class="field"><span class="mq-labelrow"><span class="label">Description</span><span class="mq-len" title="Google shows about 155 characters">96 / 155</span></span><textarea class="input" rows="3">Portfolio of Camille Martin, digital artist: creative solutions to your technical problems.</textarea></div>
      <div class="field"><span class="mq-labelrow"><span class="label" title="Image shown when the page is shared (1200 × 630). Empty: the site's default share image">Share image</span></span>
        <div class="image-tile-row"><button class="image-tile"><img src="${SHARE}"></button><span class="image-tile-text"><span class="image-tile-name" style="color:var(--inherit-text)" title="From Settings › SEO">share.png</span><span class="image-tile-meta">1200 × 630 · site default</span></span><button class="btn btn--small">Replace</button><button class="icon-btn icon-btn--small" title="More">${I.more}</button></div></div>
      <label class="view-line"><span>Visible to search engines</span><span class="switch"><input type="checkbox" checked><span class="switch-track"></span></span></label>`;
    document.querySelectorAll('.view-line').forEach((l) => { if (!fs.contains(l) && /Visible to search engines/.test(l.textContent)) l.remove(); });
    const serp = document.querySelector('.serp');
    serp.outerHTML = `<div class="mq-sub" style="margin-top:4px">
      <div class="mq-seohead"><div class="seg seg--small" role="radiogroup"><button class="is-on"><span>Google</span></button><button><span>Shared link</span></button></div>
      <div class="seg seg--small"><button class="is-on" title="Computer">${I.desktop}</button><button title="Phone">${I.phone}</button></div></div>${g}</div>`;
  }, { I, g: gPreview(true), og: ogPreview, SHARE });
  await page.evaluate(() => { const s = document.querySelector('.page-settings-seo'); s?.scrollIntoView({ block: 'start' }); });
  await page.waitForTimeout(300); await page.screenshot({ path: `${OUT}/seo-7-${theme}.png` }); console.log('ok seo-7');
  await page.evaluate(({ og }) => {
    const h = document.querySelector('.mq-seohead'); const segs = h.querySelectorAll('.seg')[0].querySelectorAll('button'); segs[0].classList.remove('is-on'); segs[1].classList.add('is-on');
    h.parentElement.querySelector('.mq-g').outerHTML = og;
  }, { og: ogPreview });
  await page.waitForTimeout(300); await page.screenshot({ path: `${OUT}/seo-7b-${theme}.png` }); console.log('ok seo-7b');
});

// ------------------------------------------------------------------ 8. Référencement : Paramètres › SEO
await run('seo-8', MATV, async (page) => {
  await page.locator('.view-tab', { hasText: /^Settings$/ }).first().click(); await page.waitForTimeout(1200);
  await page.locator('button, a').filter({ hasText: /^SEO$/ }).first().click(); await page.waitForTimeout(2000);
  await page.evaluate(({ I, g, og }) => {
    const head = [...document.querySelectorAll('.page-head h1, h1')].find((h) => h.textContent.trim() === 'SEO');
    const page = head.closest('.settings-page') || head.closest('section');
    const first = page.querySelector('.section');
    first.insertAdjacentHTML('beforebegin', `<div class="section">
      <div class="mq-seohead" style="gap:8px"><h2 title="How a page of the site appears in Google and when its link is shared">Preview</h2>
        <div style="margin-left:auto;width:200px"><div class="select"><select class="input"><option>Home</option></select></div></div>
        <div class="seg seg--small"><button class="is-on" title="Computer">${I.desktop}</button><button title="Phone">${I.phone}</button></div></div>
      <div class="mq-prevgrid">${g}${og}</div>
      <div style="display:flex;gap:6px"><button class="btn btn--small" title="Title, description and share image of this page">${I.link}Edit in page settings</button></div></div>`);
    head.scrollIntoView({ block: 'start', behavior: 'instant' });
  }, { I, g: gPreview(false), og: ogPreview });
  await page.waitForTimeout(400); await page.screenshot({ path: `${OUT}/seo-8-${theme}.png` }); console.log('ok seo-8');
});

// ------------------------------------------------------------------ 9. Onglets séparés dans les paramètres de Revel
await run('tabs-9', MATV, async (page) => {
  await page.click('.view-tab--icon');
  await page.waitForTimeout(1200);
  await page.evaluate(() => {
    const lab = [...document.querySelectorAll('*')].find((e) => e.children.length === 0 && e.textContent.trim() === 'Classes');
    let row = lab; while (row.parentElement && !row.parentElement.textContent.includes('Flag heavy media')) row = row.parentElement;
    const tip = 'Components, Media and Styles as three tabs of the left panel, instead of one Assets tab with three views (also in the panels menu ⋯)';
    const mark = (e) => { e.style.boxShadow = 'inset 0 0 0 1px var(--focus)'; e.style.borderRadius = '4px'; };
    if (row === lab || !row.querySelector('input')) {
      const l2 = row.cloneNode(true), s2 = row.nextElementSibling.cloneNode(true);
      (l2.children.length ? [...l2.querySelectorAll('*')].find((e) => e.children.length === 0 && e.textContent.trim() === 'Classes') : l2).textContent = 'Separate asset tabs';
      l2.title = tip; const inp = s2.querySelector('input'); if (inp) inp.checked = true;
      row.parentElement.insertBefore(l2, row); row.parentElement.insertBefore(s2, row); mark(l2);
    } else {
      const copy = row.cloneNode(true);
      [...copy.querySelectorAll('*')].find((e) => e.children.length === 0 && e.textContent.trim() === 'Classes').textContent = 'Separate asset tabs';
      copy.title = tip; const inp = copy.querySelector('input[type=checkbox]'); if (inp) inp.checked = true;
      row.parentElement.insertBefore(copy, row); mark(copy);
    }
    const h = [...document.querySelectorAll('h2, h1')].find((x) => x.textContent.trim().startsWith('Editor'));
    h.scrollIntoView({ block: 'start', behavior: 'instant' });
  });
  await page.waitForTimeout(500); await page.screenshot({ path: `${OUT}/tabs-9-${theme}.png` }); console.log('ok tabs-9');
  // Le volet de gauche une fois séparé : Pages · Components · Media · Styles.
  await page.locator('.view-tab', { hasText: /^Editor$/ }).first().click(); await page.waitForTimeout(1200);
  await page.click('.panels-menu > summary'); await page.waitForTimeout(400);
  await page.click('[data-role="individual-assets"]'); await page.waitForTimeout(600);
  await page.click('.panels-menu > summary'); await page.waitForTimeout(300);
  // Séparé, l'onglet des fichiers prend le nom de sa vue : Media (comme dans Assets › Media).
  await page.evaluate(() => { const t = [...document.querySelectorAll('.dock-tab')].find((x) => x.textContent.trim() === 'Assets'); if (t) t.textContent = 'Media'; });
  await page.keyboard.press('Escape'); await page.waitForTimeout(300);
  const comp = page.locator('.dock-tab', { hasText: /^Components$/ }); if (await comp.count()) { await comp.first().click(); await page.waitForTimeout(600); }
  await page.waitForTimeout(300); await page.screenshot({ path: `${OUT}/tabs-9b-${theme}.png` }); console.log('ok tabs-9b');
});

// ------------------------------------------------------------------ 10. Suppression impossible (pas de corbeille)
await run('delete-10', MATV, async (page) => {
  await page.goto('about:blank');
  await page.goto(`http://127.0.0.1:8170/#lang=en&theme=${theme}`); await page.waitForTimeout(2500);
  await page.addStyleTag({ content: CSS });
  await page.evaluate(() => {
    document.body.insertAdjacentHTML('beforeend', `<div class="mq-dialog-wrap"><div class="dialog" role="alertdialog" style="width:min(420px,100%)">
      <h2 class="dialog-title" title="This drive has no trash (USB drive, network folder): the folder can only be deleted for good">“Lumen” can’t go to the trash</h2>
      <div class="dialog-actions" style="display:flex;justify-content:flex-end;gap:8px;margin-top:16px">
        <button class="btn">Cancel</button><button class="btn" title="Open the folder in the file explorer">Show folder</button><button class="btn btn--danger">Delete permanently</button></div></div></div>`);
  });
  await page.waitForTimeout(300); await page.screenshot({ path: `${OUT}/delete-10-${theme}.png` }); console.log('ok delete-10');
});

// ------------------------------------------------------------------ 11. Bouton qui ouvre : texte et icône une fois ouvert
const actRows = (rows) => `<div class="mq-sub" style="margin-top:8px;padding-top:8px;border-top:1px solid var(--line)">${rows}</div>`;
await run('open-11', EYE, async (page) => {
  await selectAt(page, 'Menu button');
  await tab(page, 'interactions');
  await page.evaluate(({ html }) => {
    const card = document.querySelector('.dock-panel[data-panel="interactions"] .act-card');
    card.insertAdjacentHTML('beforeend', html);
    card.scrollIntoView({ block: 'center', behavior: 'instant' });
  }, { html: actRows(`
    ${row('Text when open', `<input class="input" value="Close">`, { here: true, tip: 'Replaces the button text while the overlay is open (Menu → Close)' })}
    ${row('Icon when open', `<div style="display:flex;gap:6px;align-items:center;width:100%"><span class="mq-thumb" title="Menu">${svg('<path d="M3 5.5h10M3 10.5h10"/>', 14)}</span><span style="color:var(--text-faint)">→</span><span class="mq-thumb" title="Close">${I.close}</span><button class="btn btn--small" style="margin-left:auto">Change</button></div>`, { here: true, tip: 'The button icon turns into this one while the overlay is open; the lines morph from one to the other' })}
  `) });
  await setLayers(page, [
    [0, 'body', 'Body', '', {}],
    [1, 'frame', 'Navigation', '', { named: true }],
    [2, 'text', 'Link', 'Eyecandy', { closed: true }],
    [2, 'list', 'Navigation', 'Main', { closed: true }],
    [2, 'frame', 'Theme switch', '', { named: true, closed: true }],
    [2, 'frame', 'Menu button', '', { named: true, sel: true }],
    [3, 'text', 'Text', 'Menu', { leaf: true }],
    [3, svg('<path d="M3 5.5h10M3 10.5h10"/>'), 'Icon', 'menu', { leaf: true }],
    [1, 'frame', 'Menu overlay', '', { named: true, closed: true }],
    [1, 'frame', 'Contact overlay', '', { named: true, closed: true }],
  ]);
  await page.waitForTimeout(300); await page.screenshot({ path: `${OUT}/open-11-${theme}.png` }); console.log('ok open-11');
});

// ------------------------------------------------------------------ 12. Copier l'adresse : texte une fois copié
await run('copy-12', EYE, async (page) => {
  await selectAt(page, 'Footer');
  await tab(page, 'interactions');
  await page.evaluate(({ html }) => {
    const p = document.querySelector('.dock-panel[data-panel="interactions"]');
    const fam = [...p.querySelectorAll('.anim-family, [data-family]')].find((x) => x.getAttribute('data-family') === 'actions') || p.querySelector('.act-card')?.parentElement;
    const host = fam || p;
    host.insertAdjacentHTML('beforeend', html);
    host.lastElementChild.scrollIntoView({ block: 'center', behavior: 'instant' });
  }, { html: `<div class="shadow-card act-card" style="display:flex;flex-direction:column;gap:8px">
      <div class="ctl-line"><div class="select"><select class="input"><option>On press</option></select></div><button class="icon-btn icon-btn--small" title="Remove the action">${I.trash}</button></div>
      <div class="select"><select class="input"><option>Copy the page address</option></select></div>
      ${actRows(`${row('Copied text', `<input class="input" value="Link copied">`, { here: true, tip: 'Replaces the button text for a moment once the address is copied' })}
      ${row('For', nbox('2', 's'), { tip: 'Then the button text comes back' })}`)}</div>` });
  await setLayers(page, [
    [0, 'frame', 'Footer', '', { named: true }],
    [1, 'frame', 'Frame', ''],
    [2, 'text', 'Text', 'Exit', { leaf: true }],
    [2, 'text', 'Heading 2', 'Let’s make something…', { closed: true }],
    [2, 'frame', 'Frame', ''],
    [3, 'frame', 'Button', 'Start a project', { closed: true }],
    [3, 'frame', 'Button', 'Copy the page link', { sel: true, leaf: true }],
    [1, 'frame', 'Frame', '', { closed: true }],
  ]);
  await page.waitForTimeout(300); await page.screenshot({ path: `${OUT}/copy-12-${theme}.png` }); console.log('ok copy-12');
});

await browser.close();
