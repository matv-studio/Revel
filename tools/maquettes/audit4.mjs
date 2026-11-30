// Maquettes de l'audit 1.0, § 6 et § 8 : interface réelle retouchée dans la page avant capture.
// Usage : node tools/maquettes/audit4.mjs [dark|light] [noms,séparés]
// Pont d'un site du modèle Vitrine sur 8174, interface servie sur 8170.
import { chromium, open } from './base.mjs';
import fs from 'node:fs';
import { createRequire } from 'node:module';
const OUT = '/home/claude/revel/docs/maquettes/2026-11-30';
fs.mkdirSync(OUT, { recursive: true });
const theme = process.argv[2] || 'dark';
const only = process.argv[3] ? process.argv[3].split(',') : null;
const mockTauri = fs.readFileSync('/home/claude/revel/apps/revel-ui/dev/mock-tauri.js', 'utf8');

const svg = (d, s = 16) => `<svg class="icon" viewBox="0 0 16 16" width="${s}" height="${s}" aria-hidden="true" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">${d}</svg>`;
const I = {
  grip: svg('<circle cx="6" cy="4" r=".6"/><circle cx="10" cy="4" r=".6"/><circle cx="6" cy="8" r=".6"/><circle cx="10" cy="8" r=".6"/><circle cx="6" cy="12" r=".6"/><circle cx="10" cy="12" r=".6"/>', 14),
  plus: svg('<path d="M8 3v10M3 8h10"/>'),
  dup: svg('<rect x="5.5" y="5.5" width="7" height="7" rx="1.5"/><path d="M3.5 10.5v-6a1 1 0 0 1 1-1h6"/>'),
  trash: svg('<path d="M3 4.5h10M6.5 4.5V3h3v1.5M4.5 4.5l.5 8.5h6l.5-8.5"/>'),
  link: svg('<path d="M6.5 9.5l3-3"/><path d="M7 4.5l1-1a2.5 2.5 0 0 1 3.5 3.5l-1 1"/><path d="M9 11.5l-1 1a2.5 2.5 0 0 1-3.5-3.5l1-1"/>'),
  tab: svg('<rect x="2.5" y="4.5" width="11" height="8" rx="1.5"/><path d="M2.5 7h5V4.5"/>'),
  chev: svg('<path d="M4.5 6.5L8 10l3.5-3.5"/>', 12),
  chevR: svg('<path d="M6.5 4.5L10 8l-3.5 3.5"/>', 12),
  edit: svg('<path d="M3 13l1-3.5L10.5 3a1.4 1.4 0 0 1 2 2L6 11.5z"/>'),
  img: svg('<rect x="2.5" y="3" width="11" height="10" rx="1.5"/><circle cx="6" cy="6.5" r="1"/><path d="M13.5 10.5L10.5 7.5 4 13"/>'),
  play: svg('<path d="M5 3.5v9l7-4.5z"/>'),
  close: svg('<path d="M4.5 4.5l7 7M11.5 4.5l-7 7"/>'),
  palette: svg('<path d="M8 2.5a5.5 5.5 0 0 0 0 11c.8 0 1.2-.6 1-1.3-.3-.9.2-1.7 1.1-1.7h1.4a2 2 0 0 0 2-2A5.5 5.5 0 0 0 8 2.5z"/><circle cx="5.5" cy="7" r=".7"/><circle cx="8" cy="5" r=".7"/><circle cx="10.5" cy="6.5" r=".7"/>'),
  gallery: svg('<rect x="4.5" y="4.5" width="9" height="8" rx="1.5"/><path d="M2.5 10.5v-7a1 1 0 0 1 1-1h7"/><path d="M13.5 10.5L11 8l-4.5 4.5"/>'),
  info: svg('<circle cx="8" cy="8" r="5.5"/><path d="M8 7.5v3M8 5.5v.01"/>', 13),
  layers: svg('<path d="M8 2.5l5.5 3L8 8.5 2.5 5.5z"/><path d="M2.5 8.5L8 11.5l5.5-3"/>'),
  overlay: svg('<rect x="2.5" y="3.5" width="11" height="9" rx="1.5"/><rect x="5" y="6" width="6" height="4" rx="1"/>'),
};
// Images du site d'essai, lues dans le canevas.
let PHOTOS = [];
const ph = (i) => PHOTOS[i % Math.max(1, PHOTOS.length)] || '';

const CSS = `
.mq-list{display:flex;flex-direction:column;gap:0;padding:2px 0}
.mq-head{display:flex;align-items:center;justify-content:space-between;height:24px;font-size:var(--text-xs);font-weight:var(--weight-medium);color:var(--text-muted)}
.mq-head b{font-weight:var(--weight-medium);color:var(--text-faint);font-variant-numeric:tabular-nums}
.mq-item{position:relative;display:flex;align-items:center;gap:8px;height:32px;padding:0 4px 0 0;border-radius:var(--radius-sm);font-size:var(--text-md)}
.mq-item:hover,.mq-item.is-hover{background:var(--surface-hover)}
.mq-item.is-sel{background:var(--surface-active)}
.mq-item.is-menu{box-shadow:inset 0 0 0 1px var(--focus)}
.mq-grip{display:grid;place-items:center;width:18px;height:24px;color:var(--text-faint);border-radius:4px;flex:none}
.mq-thumb{width:24px;height:24px;border-radius:4px;flex:none;display:grid;place-items:center;background:var(--surface-active);color:var(--text-muted);background-size:cover;background-position:center}
.mq-name{flex:1;min-width:0;white-space:nowrap;overflow:hidden;text-overflow:ellipsis}
.mq-meta{color:var(--text-faint);font-size:var(--text-xs);font-variant-numeric:tabular-nums;white-space:nowrap;overflow:hidden;text-overflow:ellipsis;max-width:96px}
.mq-meta.mono{font-family:var(--font-mono)}
.mq-acts{display:none;gap:0}
.mq-item:hover .mq-acts,.mq-item.is-hover .mq-acts{display:flex}
.mq-item:hover .mq-meta,.mq-item.is-hover .mq-meta{display:none}
.mq-acts button{display:grid;place-items:center;width:24px;height:24px;border:0;border-radius:4px;background:none;color:var(--text-muted)}
.mq-acts button:hover{background:var(--surface-active);color:var(--text)}
.mq-rename{flex:1;height:28px;margin:0;padding:0 7px;border:0;border-radius:var(--radius-md);background:var(--bg);box-shadow:0 0 0 2px var(--focus);color:var(--text);font:inherit}
.mq-add{align-self:flex-start;margin-top:6px}
.mq-ctx{position:absolute;z-index:40;min-width:220px;padding:4px;border-radius:var(--radius-lg);background:var(--surface-raised);box-shadow:var(--shadow-dialog);font-size:var(--text-md)}
.mq-ctx .r{display:flex;align-items:center;gap:8px;height:28px;padding:0 8px;border-radius:4px;color:var(--text)}
.mq-ctx .r svg{color:var(--text-muted)}
.mq-ctx .r.is-hover{background:var(--surface-hover)}
.mq-ctx .r .k{margin-left:auto;color:var(--text-faint);font-size:var(--text-xs)}
.mq-ctx .r.danger{color:var(--danger-text)} .mq-ctx .r.danger svg{color:var(--danger-text)}
.mq-ctx hr{border:0;height:1px;margin:4px 0;background:var(--line)}
.mq-ctx .sec{padding:6px 8px 2px;font-size:var(--text-xs);font-weight:var(--weight-medium);color:var(--text-faint)}
.mq-pop{position:absolute;z-index:40;width:260px;padding:12px;border-radius:var(--radius-lg);background:var(--surface-raised);box-shadow:var(--shadow-dialog);display:flex;flex-direction:column;gap:10px}
.mq-graph{display:block;width:100%;height:132px;border-radius:var(--radius-md);background:var(--bg);border:1px solid var(--line-strong)}
.mq-curvebtn{display:flex;align-items:center;gap:8px;width:100%;height:28px;padding:0 8px;border:1px solid var(--line-strong);border-radius:var(--radius-md);background:var(--bg);color:var(--text);font:inherit;text-align:left}
.mq-curvebtn svg.c{flex:none;width:28px;height:16px}
.mq-curvebtn .v{margin-left:auto;color:var(--text-faint);font-size:var(--text-xs)}
.mq-presets{display:flex;flex-direction:column;gap:0}
.mq-preset{display:flex;align-items:center;gap:8px;height:28px;padding:0 6px;border-radius:4px}
.mq-preset.is-on{background:var(--surface-active)}
.mq-preset svg.c{width:28px;height:16px;flex:none}
.mq-preset .v{margin-left:auto;color:var(--text-faint);font-size:var(--text-xs);font-family:var(--font-mono)}
.mq-nums{display:grid;grid-template-columns:repeat(4,1fr);gap:4px}
.mq-nums .nbox-input{text-align:center;padding:0 2px}
.mq-range{display:grid;grid-template-columns:64px 1fr 56px;align-items:center;gap:8px;font-size:var(--text-xs);color:var(--text-muted)}
.mq-track{position:relative;height:16px}
.mq-track::before{content:"";position:absolute;left:0;right:0;top:7px;height:2px;background:var(--range-track-bg)}
.mq-track i{position:absolute;left:0;top:6px;height:4px;background:var(--set-text)}
.mq-track b{position:absolute;top:1px;width:3px;height:14px;border-radius:2px;background:#fff;box-shadow:0 0 0 1px var(--range-handle-ring)}
.mq-kf{display:grid;grid-template-columns:1fr 64px 12px 64px 24px;align-items:center;gap:4px;height:30px;font-size:var(--text-xs);color:var(--text-muted)}
.mq-kf .arrow{color:var(--text-faint);text-align:center}
.mq-kf .is-set{color:var(--set-text)}
.mq-kfhead{display:grid;grid-template-columns:1fr 64px 12px 64px 24px;gap:4px;font-size:var(--text-xs);color:var(--text-faint);height:18px;align-items:end}
.mq-bar{position:relative;height:30px;margin:2px 0 4px;border-radius:var(--radius-md);background:var(--bg);border:1px solid var(--line-strong)}
.mq-bar .zone{position:absolute;top:5px;bottom:5px;border-radius:3px;background:var(--set-bg);border:1px solid var(--set-text)}
.mq-bar .lbl{position:absolute;top:50%;transform:translateY(-50%);font-size:10px;color:var(--text-faint)}
.mq-tiles .anim-tile.mq-custom .anim-stage{color:var(--text-muted)}
.mq-note{font-size:var(--text-xs);color:var(--text-faint)}
.mq-swatch{width:20px;height:20px;border-radius:4px;border:1px solid var(--line-strong);flex:none}
.mq-field{display:flex;flex-direction:column;gap:4px}
.mq-field .label{font-size:var(--text-xs);font-weight:var(--weight-medium);color:var(--text-muted)}
.mq-colorline{display:flex;align-items:center;gap:6px;height:28px;padding:0 4px;border:1px solid var(--line-strong);border-radius:var(--radius-md);background:var(--bg)}
.mq-colorline span.v{font-family:var(--font-mono);font-size:var(--text-sm)}
.mq-gal{display:grid;grid-template-columns:repeat(4,1fr);gap:6px}
.mq-gal span{aspect-ratio:1;border-radius:var(--radius-md);background-size:cover;background-position:center;border:1px solid var(--line-strong)}
.mq-gal span.add{display:grid;place-items:center;border-style:dashed;color:var(--text-muted)}
.drag-section .style-label-text{font-size:var(--text-md);color:var(--text)}
.mq-badge-new{margin-left:auto;padding:0 6px;height:18px;line-height:18px;border-radius:4px;background:var(--set-bg);color:var(--set-text);font-size:10px;font-weight:var(--weight-medium)}
`;

const browser = await chromium.launch();
const shot = async (page, name, clip) => { await page.waitForTimeout(400); await page.screenshot({ path: `${OUT}/a4-${name}-${theme}.png`, clip }); console.log('ok', name); };
const prep = async (size) => {
  const s = await open(browser, theme, size || { width: 1440, height: 1000 }, '&simple=1');
  await s.page.addStyleTag({ content: CSS });
  if (!PHOTOS.length) PHOTOS = await s.frameOf().evaluate(() => [...document.images].map((i) => i.currentSrc).filter((u) => u && !u.endsWith('.svg')).slice(0, 3)).catch(() => []);
  return s;
};
const run = async (name, fn, size) => {
  if (only && !only.includes(name)) return;
  const s = await prep(size);
  try { await fn(s); } catch (e) { console.log('ECHEC', name, e.message.split('\n')[0]); await s.page.screenshot({ path: `${OUT}/echec-${name}.png` }); }
  await s.page.close();
};
const rightCol = (page) => page.$eval('.dock-tab[data-panel="styles"]', (t) => { const r = t.closest('.dock-col').getBoundingClientRect(); return { x: r.x, y: r.y, width: r.width, height: r.height }; });
const selectLayer = async (page, re) => {
  await page.click('.dock-tab[data-panel="layers"]'); await page.waitForTimeout(300);
  const names = await page.$$eval('.layers-tree .layer .layer-label', (l) => l.map((e) => e.textContent.trim()));
  const i = names.findIndex((n) => re.test(n));
  await page.locator('.layers-tree .layer').nth(i).click(); await page.waitForTimeout(700);
};
const insert = async (page, item, search) => {
  await page.click('.dock-tab[data-panel="insert"]'); await page.waitForTimeout(300);
  if (search) { await page.fill('.insert-search-input', search); await page.waitForTimeout(300); }
  await page.dblclick(`.insert-item[data-item="${item}"]`); await page.waitForTimeout(1500);
  if (search) await page.fill('.insert-search-input', '');
};
// Courbes (pour les mini graphiques).
const bez = (x1, y1, x2, y2, w = 28, h = 16, pad = 2) => `<svg class="c" viewBox="0 0 ${w} ${h}"><path d="M${pad} ${h - pad} C ${pad + x1 * (w - 2 * pad)} ${h - pad - y1 * (h - 2 * pad)}, ${pad + x2 * (w - 2 * pad)} ${h - pad - y2 * (h - 2 * pad)}, ${w - pad} ${pad}" fill="none" stroke="currentColor" stroke-width="1.5"/></svg>`;
const springPath = (w, h, pad, bounce, n = 60) => {
  const pts = [];
  const zeta = Math.max(0.05, 1 - bounce); const om = 9;
  for (let i = 0; i <= n; i++) {
    const t = i / n;
    const wd = om * Math.sqrt(Math.max(0.0001, 1 - zeta * zeta));
    const y = 1 - Math.exp(-zeta * om * t) * (Math.cos(wd * t) + (zeta * om / wd) * Math.sin(wd * t));
    pts.push(`${(pad + t * (w - 2 * pad)).toFixed(1)} ${(h - pad - y * (h - 2 * pad) * 0.8).toFixed(1)}`);
  }
  return 'M' + pts.join(' L');
};

// ------------------------------------------------------------------ § 6.1 Liste d'éléments unique
const listHtml = ({ title, count, rows, add, rename, menuAt, hoverAt }) => `
  <div class="mq-list" data-mq="list">
    <div class="mq-head"><span>${title}</span><b>${count}</b></div>
    ${rows.map((r, i) => `<div class="mq-item${i === hoverAt ? ' is-hover' : ''}${i === menuAt ? ' is-menu' : ''}" title="Double-click: rename · Right-click: more">
      <span class="mq-grip">${I.grip}</span>
      <span class="mq-thumb" ${r.img ? `style="background-image:url(${r.img})"` : ''}>${r.img ? '' : r.icon}</span>
      ${i === rename ? `<input class="mq-rename" value="${r.name}">` : `<span class="mq-name">${r.name}</span>`}
      ${i === rename ? '' : `<span class="mq-meta${r.mono ? ' mono' : ''}">${r.meta || ''}</span>
      <span class="mq-acts"><button title="Duplicate">${I.dup}</button><button title="Remove">${I.trash}</button></span>`}
    </div>`).join('')}
    <button class="btn btn--small mq-add">${I.plus}${add}</button>
  </div>`;

await run('liste-1', async ({ page }) => {
  await selectLayer(page, /^Heading 1/);
  await insert(page, 'insert-carousel');
  await page.click('.dock-tab[data-panel="styles"]'); await page.waitForTimeout(700);
  await page.evaluate(({ html }) => {
    const list = document.querySelector('.dock-panel[data-panel="styles"] .items-list');
    list.insertAdjacentHTML('beforebegin', html); list.remove();
    const plus = document.querySelector('.dock-panel[data-panel="styles"] .items-head, .dock-panel[data-panel="styles"] [data-mq] + .items-add');
    document.querySelectorAll('.dock-panel[data-panel="styles"] .panel-title').forEach((p) => { if (/^Items$/.test(p.textContent.trim())) p.remove(); });
  }, { html: listHtml({ title: 'Images', count: 3, add: 'Add an image', hoverAt: 1, rows: [
    { img: ph(0), name: 'Open space', meta: '1600 × 1067' }, { img: ph(1), name: 'Meeting room', meta: '1400 × 935' }, { img: ph(2), name: 'Lounge', meta: '1600 × 1067' }] }) });
  await shot(page, 'liste-1', await rightCol(page));
  // Clic droit sur une ligne.
  await page.evaluate(({ I }) => {
    const row = document.querySelectorAll('[data-mq="list"] .mq-item')[1];
    row.classList.remove('is-hover'); row.classList.add('is-menu');
    const r = row.getBoundingClientRect();
    document.body.insertAdjacentHTML('beforeend', `<div class="mq-ctx" style="left:${r.left + 40}px;top:${r.bottom + 4}px">
      <div class="r">${I.edit}Rename<span class="k">F2</span></div>
      <div class="r is-hover">${I.img}Replace the image…</div>
      <div class="r">${I.dup}Duplicate<span class="k">Ctrl+D</span></div>
      <div class="r">${I.layers}Select in the page</div>
      <hr><div class="r danger">${I.trash}Remove<span class="k">Del</span></div></div>`);
  }, { I });
  await shot(page, 'liste-1-menu', await rightCol(page));
});

await run('liste-2', async ({ page }) => {
  await selectLayer(page, /^Heading 1/);
  await insert(page, 'insert-navbar', 'navigation');
  await page.click('.dock-tab[data-panel="styles"]'); await page.waitForTimeout(700);
  await page.evaluate(({ html }) => {
    const list = document.querySelector('.dock-panel[data-panel="styles"] .items-list');
    list.insertAdjacentHTML('beforebegin', html); list.remove();
    document.querySelectorAll('.dock-panel[data-panel="styles"] .panel-title').forEach((p) => { if (/^Links$/.test(p.textContent.trim())) p.remove(); });
  }, { html: listHtml({ title: 'Links', count: 4, add: 'Add a link', rename: 3, rows: [
    { icon: I.link, name: 'Home', meta: '/', mono: true }, { icon: I.link, name: 'Services', meta: '/services/', mono: true },
    { icon: I.link, name: 'About', meta: '/about/', mono: true }, { icon: I.link, name: 'Journal', meta: '/journal/', mono: true }] }) });
  // Onglets : même liste, dessous, pour comparaison.
  await page.evaluate(({ html }) => {
    const host = document.querySelector('.dock-panel[data-panel="styles"] [data-mq="list"]');
    host.insertAdjacentHTML('afterend', `<div style="margin-top:14px;padding-top:10px;border-top:1px dashed var(--line-strong)">${html}</div>`);
  }, { html: listHtml({ title: 'Tabs', count: 3, add: 'Add a tab', hoverAt: 0, rows: [
    { icon: I.tab, name: 'Strategy', meta: 'at start' }, { icon: I.tab, name: 'Identity' }, { icon: I.tab, name: 'Website' }] }) });
  await shot(page, 'liste-2', await rightCol(page));
});

// ------------------------------------------------------------------ § 6.2 Panneau « Variables »
await run('variables-3', async ({ page }) => {
  await page.click('.panels-menu summary'); await page.waitForTimeout(400);
  await page.evaluate(({ I }) => {
    const pop = document.querySelector('.panels-pop');
    const rows = [...pop.querySelectorAll('.menu-item, label, button')];
    const find = (re) => rows.find((r) => re.test(r.textContent.trim()));
    const vars = find(/^Variables/), classes = find(/^Classes/), cms = find(/^CMS/);
    const anchor = find(/^Hide panels/);
    const sepBefore = anchor.previousElementSibling && anchor.previousElementSibling.tagName === 'HR' ? anchor.previousElementSibling : anchor;
    const head = document.createElement('div');
    head.className = 'mq-ctx'; head.style.cssText = 'position:static;box-shadow:none;padding:0;background:none;min-width:0';
    head.innerHTML = '<hr style="border:0;height:1px;margin:4px 0;background:var(--line)"><div class="sec" title="Shown with classes, or when the page uses them">Advanced</div>';
    sepBefore.before(head);
    [classes, vars].forEach((r) => r && sepBefore.before(r));
    if (vars) {
      [...vars.querySelectorAll('span')].forEach((x) => { if (x.textContent.trim() === 'Variables') x.textContent = 'Template code'; });
      vars.title = 'Values computed by the template code ({% set %}) of the page, its layouts and components';
    }
  }, { I });
  const box = await page.$eval('.panels-pop', (e) => { const r = e.getBoundingClientRect(); return { x: r.x - 12, y: r.y - 12, width: r.width + 24, height: r.height + 24 }; });
  await shot(page, 'variables-3', box);
});

// ------------------------------------------------------------------ § 6.3 Courbe
const curveRow = (name, val, svgC) => `<div class="style-row" data-setting="ease"><span class="style-label" title="How the movement speeds up and slows down"><span class="style-label-text">Curve</span></span><div class="style-control"><button class="mq-curvebtn" data-mq="curve">${svgC}<span>${name}</span><span class="v">${val}</span></button></div></div>`;
const effectsWithText = async (page) => {
  await selectLayer(page, /^Heading 1/);
  await page.click('.dock-tab[data-panel="interactions"]'); await page.waitForTimeout(700);
};
await run('courbe-4', async ({ page }) => {
  await effectsWithText(page);
  await page.evaluate(({ row }) => {
    const r = [...document.querySelectorAll('.dock-panel[data-panel="interactions"] .style-row')].find((e) => /Curve/.test(e.textContent));
    r.insertAdjacentHTML('afterend', row); r.remove();
  }, { row: curveRow('Spring', '0.6 s · 40 %', `<svg class="c" viewBox="0 0 28 16"><path d="${springPath(28, 16, 2, 0.4, 30)}" fill="none" stroke="currentColor" stroke-width="1.5"/></svg>`) });
  await page.evaluate(({ I, path }) => {
    const btn = document.querySelector('[data-mq="curve"]'); const r = btn.getBoundingClientRect();
    document.body.insertAdjacentHTML('beforeend', `<div class="mq-pop" style="left:${r.right - 260}px;top:${r.bottom + 4}px">
      <div class="seg" role="radiogroup"><button>Ease</button><button class="is-on">Spring</button></div>
      <svg class="mq-graph" viewBox="0 0 236 132"><path d="M8 116 H228" stroke="var(--line-strong)" stroke-dasharray="3 3"/><path d="M8 24 H228" stroke="var(--line-strong)" stroke-dasharray="3 3"/><path d="${path}" fill="none" stroke="var(--set-text)" stroke-width="2"/></svg>
      <div class="mq-range"><span title="Time to settle">Time</span><span class="mq-track"><i style="width:40%"></i><b style="left:calc(40% - 1.5px)"></b></span><div class="nbox has-units"><input class="nbox-input" value="0.6"><span class="nbox-suffix">s</span></div></div>
      <div class="mq-range"><span title="How much it overshoots before settling">Bounce</span><span class="mq-track"><i style="width:40%"></i><b style="left:calc(40% - 1.5px)"></b></span><div class="nbox has-units"><input class="nbox-input" value="40"><span class="nbox-suffix">%</span></div></div>
      <button class="btn btn--small" style="align-self:flex-start" title="Plays the curve on the selected layer">${I.play}Preview</button>
    </div>`);
  }, { I, path: springPath(236, 132, 8, 0.4) });
  await shot(page, 'courbe-4', await rightCol(page));
});
await run('courbe-5', async ({ page }) => {
  await effectsWithText(page);
  await page.evaluate(({ row }) => {
    const r = [...document.querySelectorAll('.dock-panel[data-panel="interactions"] .style-row')].find((e) => /Curve/.test(e.textContent));
    r.insertAdjacentHTML('afterend', row); r.remove();
  }, { row: curveRow('Smooth', '', bez(0.2, 0, 0, 1)) });
  await page.evaluate(({ presets }) => {
    const btn = document.querySelector('[data-mq="curve"]'); const r = btn.getBoundingClientRect();
    const W = 236, H = 132, p = 14, X = (x) => p + x * (W - 2 * p), Y = (y) => H - p - y * (H - 2 * p);
    const [x1, y1, x2, y2] = [0.2, 0, 0, 1];
    document.body.insertAdjacentHTML('beforeend', `<div class="mq-pop" style="left:${r.right - 260}px;top:${r.bottom + 4}px">
      <div class="seg" role="radiogroup"><button class="is-on">Ease</button><button>Spring</button></div>
      <div class="mq-presets">${presets.map(([n, c, v, on]) => `<div class="mq-preset${on ? ' is-on' : ''}">${c}<span>${n}</span><span class="v">${v}</span></div>`).join('')}</div>
      <svg class="mq-graph" viewBox="0 0 ${W} ${H}" style="height:${H}px">
        <path d="M${X(0)} ${Y(0)} L${X(1)} ${Y(1)}" stroke="var(--line-strong)" stroke-dasharray="3 3"/>
        <path d="M${X(0)} ${Y(0)} L${X(x1)} ${Y(y1)} M${X(1)} ${Y(1)} L${X(x2)} ${Y(y2)}" stroke="var(--text-faint)"/>
        <path d="M${X(0)} ${Y(0)} C ${X(x1)} ${Y(y1)}, ${X(x2)} ${Y(y2)}, ${X(1)} ${Y(1)}" fill="none" stroke="var(--set-text)" stroke-width="2"/>
        <circle cx="${X(x1)}" cy="${Y(y1)}" r="5" fill="var(--surface-raised)" stroke="var(--text)" stroke-width="1.5"/>
        <circle cx="${X(x2)}" cy="${Y(y2)}" r="5" fill="var(--surface-raised)" stroke="var(--text)" stroke-width="1.5"/>
      </svg>
      <div class="mq-nums">${[x1, y1, x2, y2].map((v) => `<div class="nbox"><input class="nbox-input" value="${v}"></div>`).join('')}</div>
    </div>`);
  }, { presets: [['Smooth', bez(0.2, 0, 0, 1), '', true], ['Ease out', bez(0.22, 1, 0.36, 1), '', false], ['Ease in out', bez(0.65, 0, 0.35, 1), '', false], ['Ease in', bez(0.55, 0, 1, 0.45), '', false], ['Linear', bez(0, 0, 1, 1), '', false]] });
  await shot(page, 'courbe-5', await rightCol(page));
});

// ------------------------------------------------------------------ § 6.4 Tuile de modèle fixe
await run('modele-6', async () => {
  const page = await browser.newPage({ viewport: { width: 1440, height: 900 } });
  await page.addInitScript(mockTauri);
  await page.goto(`http://127.0.0.1:8170/#lang=en&theme=${theme}&simple=1&bridge=${encodeURIComponent('http://127.0.0.1:8174')}`);
  await page.waitForTimeout(1500);
  await page.locator('button', { hasText: /^New site$/ }).first().click(); await page.waitForTimeout(1200);
  await page.evaluate(() => {
    const blank = [...document.querySelectorAll('.dialog button')].find((b) => b.textContent.trim() === 'Blank');
    const mid = blank.nextElementSibling;
    const label = [...mid.querySelectorAll('*')].reverse().find((e) => e.children.length === 0 && e.textContent.trim());
    label.textContent = 'Showcase';
    const ico = mid.querySelector('svg, .tpl-dots, span'); 
    mid.title = 'Last template used (Showcase at first); others in More';
  });
  await page.mouse.move(720, 455); await page.waitForTimeout(300);
  const box = await page.$eval('.dialog', (e) => { const r = e.getBoundingClientRect(); return { x: r.x - 16, y: r.y - 16, width: r.width + 32, height: r.height + 32 }; });
  await shot(page, 'modele-6', box);
  await page.close();
});

// ------------------------------------------------------------------ § 8.1 Défilement
await run('defilement-7', async ({ page }) => {
  await selectLayer(page, /^Image/);
  await page.click('.dock-tab[data-panel="interactions"]'); await page.waitForTimeout(600);
  const addS = await page.$('.dock-panel[data-panel="interactions"] [data-family="scroll"] .anim-add'); if (addS) { await addS.click(); await page.waitForTimeout(700); }
  await page.evaluate(({ I }) => {
    const sec = document.querySelector('.dock-panel[data-panel="interactions"] [data-family="scroll"]');
    sec.querySelector('.anim-current').textContent = 'Custom';
    const tiles = sec.querySelector('.anim-presets');
    tiles.classList.add('mq-tiles');
    tiles.querySelectorAll('.anim-tile').forEach((t) => { t.classList.remove('is-on'); t.setAttribute('aria-checked', 'false'); });
    tiles.insertAdjacentHTML('beforeend', `<button class="anim-tile is-on mq-custom" role="radio" aria-checked="true" title="Your own values"><span class="anim-stage">${I.edit}</span><span class="anim-tile-name">Custom</span></button>`);
    const set = sec.querySelector('.anim-settings');
    const kf = (name, a, b, setA, setB) => `<div class="mq-kf"><span>${name}</span><div class="nbox has-units"><input class="nbox-input${setA ? ' is-set' : ''}" value="${a[0]}"><span class="nbox-suffix">${a[1]}</span></div><span class="arrow">→</span><div class="nbox has-units"><input class="nbox-input${setB ? ' is-set' : ''}" value="${b[0]}"><span class="nbox-suffix">${b[1]}</span></div><button class="icon-btn icon-btn--small" title="Remove">${I.close}</button></div>`;
    set.innerHTML = `
      <div class="style-row"><span class="style-label" title="What drives the effect"><span class="style-label-text">Follows</span></span><div class="style-control"><div class="seg seg--small"><button class="is-on" title="This layer crossing the window">Layer</button><button title="A section of the page (pick it in the page)">Section</button><button title="The whole page">Page</button></div></div></div>
      <div class="style-row"><span class="style-label"><span class="style-label-text">Starts</span></span><div class="style-control"><div class="select"><select class="input"><option>Top enters</option></select></div></div></div>
      <div class="style-row"><span class="style-label"><span class="style-label-text">Ends</span></span><div class="style-control"><div class="select"><select class="input"><option>Center at middle</option></select></div></div></div>
      <div class="mq-kfhead"><span></span><span style="text-align:center">From</span><span></span><span style="text-align:center">To</span><span></span></div>
      ${kf('Opacity', ['0', '%'], ['100', '%'], true, false)}
      ${kf('Scale', ['0.8', '×'], ['1', '×'], true, false)}
      ${kf('Move Y', ['60', 'px'], ['0', 'px'], true, false)}
      <button class="btn btn--small" style="align-self:flex-start">${I.plus}Add a property</button>
      <div class="style-row" style="margin-top:6px"><span class="style-label" title="Smooths the movement when scrolling fast"><span class="style-label-text">Smoothing</span></span><div class="style-control"><div class="nbox has-units"><input class="nbox-input" value="0.2"><span class="nbox-suffix">s</span></div></div></div>
      <div class="style-row"><span class="style-label" title="Slower (below 100 %) or faster than the page: depth effect"><span class="style-label-text">Speed</span></span><div class="style-control"><div class="nbox has-units"><input class="nbox-input" placeholder="100"><span class="nbox-suffix">%</span></div></div></div>`;
    set.style.display = 'flex'; set.style.flexDirection = 'column'; set.style.gap = '6px';
  }, { I });
  await shot(page, 'defilement-7', await rightCol(page));
});

// ------------------------------------------------------------------ § 8.2 Glisser
await run('glisser-8', async ({ page }) => {
  await selectLayer(page, /^Image/);
  await page.click('.dock-tab[data-panel="interactions"]'); await page.waitForTimeout(600);
  const addD = await page.$('.dock-panel[data-panel="interactions"] [data-family="drag"] .anim-add'); if (addD) { await addD.click(); await page.waitForTimeout(700); }
  await page.evaluate(() => {
    const sec = document.querySelector('.dock-panel[data-panel="interactions"] [data-family="drag"]');
    const bounds = sec.querySelector('[data-drag="bounds"]').closest('label');
    bounds.outerHTML = `<div class="style-row"><span class="style-label" title="The element can't leave this area"><span class="style-label-text">Stays in</span></span><div class="style-control"><div class="select"><select class="input"><option>Its section</option></select></div></div></div>`;
    const mom = sec.querySelector('[data-drag="momentum"]').closest('label');
    mom.insertAdjacentHTML('beforebegin', `<label class="view-line" title="Once released, the element goes back to its place"><span>Back on release</span><span class="switch"><input type="checkbox"><span class="switch-track"></span></span></label>
      <div class="style-row"><span class="style-label" title="How far the element can be pulled past the edge, then springs back"><span class="style-label-text">Elastic edge</span></span><div class="style-control"><div class="nbox has-units"><input class="nbox-input" value="35"><span class="nbox-suffix">%</span></div></div></div>`);
  });
  await page.evaluate(() => document.querySelector('[data-family="drag"]').scrollIntoView({ block: 'center' }));
  await shot(page, 'glisser-8', await rightCol(page));
});

// ------------------------------------------------------------------ § 8.3 Champs du CMS
await run('cms-9', async () => {
  // Site du modèle Blog (une collection) : pont sur 8192.
  const page = await browser.newPage({ viewport: { width: 1440, height: 1000 } });
  await page.addInitScript(mockTauri);
  await page.goto(`http://127.0.0.1:8170/#lang=en&theme=${theme}&simple=1&bridge=${encodeURIComponent('http://127.0.0.1:8192')}`);
  await page.click('.site-open'); await page.waitForSelector('iframe.canvas-frame'); await page.waitForTimeout(2500);
  await page.addStyleTag({ content: CSS });
  await page.locator('.view-tab', { hasText: /^CMS$/ }).first().click(); await page.waitForTimeout(1500);
  await page.click('.cms-fields-btn'); await page.waitForTimeout(600);
  await page.click('.new-field > .btn--primary'); await page.waitForTimeout(400);
  await page.evaluate(({ I }) => {
    const menu = document.querySelector('.new-field-menu');
    const after = (type, html) => menu.querySelector(`[data-type="${type}"]`)?.insertAdjacentHTML('afterend', html);
    after('image', `<button class="menu-item" role="menuitem" title="Several images, in order">${I.gallery}<span class="menu-label">Gallery</span><span class="mq-badge-new">New</span></button>`);
    after('select', `<button class="menu-item" role="menuitem" title="A color picked with the color picker">${I.palette}<span class="menu-label">Color</span><span class="mq-badge-new">New</span></button><button class="menu-item" role="menuitem" title="An address, with its text and “open in a new tab”">${I.link}<span class="menu-label">Link</span><span class="mq-badge-new">New</span></button>`);
  }, { I });
  const box = await page.$eval('.new-field-menu', (e) => { const r = e.getBoundingClientRect(); return { x: r.x - 12, y: r.y - 12, width: r.width + 24, height: r.height + 24 }; });
  await shot(page, 'cms-9', box);
  await page.close();
});
await run('cms-10', async ({ page }) => {
  // Fiche d'un contenu : champs Couleur, Lien et Galerie (rendus par la maquette).
  await page.setViewportSize({ width: 1440, height: 900 });
  await page.evaluate(({ I, ph }) => {
    document.body.insertAdjacentHTML('beforeend', `<div style="position:fixed;inset:0;z-index:1000;background:var(--bg)"></div><div class="mq-pop" style="z-index:1001;left:40px;top:40px;width:420px;gap:14px;padding:20px">
      <div class="mq-field"><span class="label">Title</span><input class="input" value="Maison Brune"></div>
      <div class="mq-field"><span class="label" title="Color of the project page accents">Accent color</span><div class="mq-colorline"><span class="mq-swatch" style="background:#8a5a3c"></span><span class="v">#8A5A3C</span></div></div>
      <div class="mq-field"><span class="label">Website</span><div style="display:grid;grid-template-columns:1fr 1fr;gap:6px"><input class="input input--mono" value="https://maisonbrune.fr"><input class="input" value="Visit the site"></div>
        <label class="view-line" style="height:24px"><span style="font-size:var(--text-sm);color:var(--text-muted)">Open in a new tab</span><span class="switch"><input type="checkbox" checked><span class="switch-track"></span></span></label></div>
      <div class="mq-field"><span class="label">Gallery <span style="color:var(--text-faint);font-weight:400">· 3</span></span><div class="mq-gal"><span style="background-image:url(${ph[0]})"></span><span style="background-image:url(${ph[1]})"></span><span style="background-image:url(${ph[2]})"></span><span class="add" title="Add images">${I.plus}</span></div></div>
    </div>`);
  }, { I, ph: [0, 1, 2].map(ph) });
  const card = await page.$eval('.mq-pop', (e) => { const r = e.getBoundingClientRect(); return { x: r.x - 20, y: r.y - 20, width: r.width + 40, height: r.height + 40 }; });
  await shot(page, 'cms-10', card);
});

// ------------------------------------------------------------------ § 8.4 Surimpression dans les actions
await run('surimpression-11', async ({ page }) => {
  await selectLayer(page, /^Button/);
  await page.click('.dock-tab[data-panel="interactions"]'); await page.waitForTimeout(600);
  await page.click('.dock-panel[data-panel="interactions"] [data-family="actions"] .anim-add'); await page.waitForTimeout(800);
  await page.evaluate(({ I }) => {
    const card = document.querySelector('.dock-panel[data-panel="interactions"] .act-card');
    const sels = card.querySelectorAll('select');
    sels[1].innerHTML = '<option>Open as overlay</option>';
    const tgt = sels[sels.length - 1]; tgt.innerHTML = '<option>Contact form</option>';
    card.insertAdjacentHTML('beforeend', `
      <div class="style-row"><span class="style-label" title="Centered over the page, or next to the button that opens it (menu, tooltip)"><span class="style-label-text">Position</span></span><div class="style-control"><div class="seg seg--small"><button class="is-on">Center</button><button>Next to it</button></div></div></div>
      <div class="style-row"><span class="style-label" title="Color over the page behind the overlay"><span class="style-label-text">Backdrop</span></span><div class="style-control"><div class="mq-colorline"><span class="mq-swatch" style="background:rgb(0 0 0 / .55)"></span><span class="v">#000000 · 55 %</span></div></div></div>
      <div class="style-row"><span class="style-label"><span class="style-label-text">Animation</span></span><div class="style-control"><div class="select"><select class="input"><option>Fade and rise</option></select></div></div></div>
      <label class="view-line" title="A click outside the overlay closes it (Escape always does)"><span>Close on outside click</span><span class="switch"><input type="checkbox" checked><span class="switch-track"></span></span></label>
      <label class="view-line" title="The page behind doesn't scroll while the overlay is open"><span>Lock page scroll</span><span class="switch"><input type="checkbox" checked><span class="switch-track"></span></span></label>`);
  }, { I });
  await page.evaluate(() => document.querySelector('[data-family="actions"]').scrollIntoView({ block: 'start' }));
  await shot(page, 'surimpression-11', await rightCol(page));
});

await browser.close();
