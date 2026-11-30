// Maquettes de l'audit 1.0, étapes 3 et 4 (§ 5 à 7, 10.3, 10.5, § 11) : interface réelle retouchée
// dans la page avant capture. Usage : node tools/maquettes/audit3.mjs [dark|light] [noms,séparés]
// Pont du site d'essai (modèle Vitrine, par calque) sur 8174, interface servie sur 8170.
import { chromium, open } from './base.mjs';
import fs from 'node:fs';
const OUT = '/home/claude/revel/docs/maquettes/2026-11-30';
fs.mkdirSync(OUT, { recursive: true });
const theme = process.argv[2] || 'dark';
const only = process.argv[3] ? process.argv[3].split(',') : null;
const CSS = `
.mq-more{margin-left:auto;display:inline-flex;align-items:center;gap:2px;height:20px;padding:0 6px;border:0;border-radius:var(--radius-sm);background:none;color:var(--text-muted);font:inherit;font-size:var(--text-xs);font-weight:var(--weight-medium)}
.mq-more:hover{background:var(--surface-hover);color:var(--text)} .mq-more svg{width:12px;height:12px}
.insert-group-title{display:flex;align-items:center}
.mq-new::after{content:"";position:absolute;top:6px;right:6px;width:6px;height:6px;border-radius:50%;background:var(--set-text)}
.insert-item{position:relative}
.mq-seg{flex:none;display:flex;padding:2px;gap:2px;margin:8px 10px;background:var(--bg);border:1px solid var(--line-strong);border-radius:var(--radius-md)}
.mq-seg button{flex:1;height:22px;border:0;border-radius:var(--radius-sm);background:none;color:var(--text-muted);font:inherit;font-size:var(--text-xs);font-weight:var(--weight-medium)}
.mq-seg button.is-on{background:var(--surface-active);color:var(--text)}
.mq-sub{flex:none;display:flex;align-items:center;justify-content:space-between;padding:10px 12px 4px;font-size:var(--text-xs);font-weight:var(--weight-medium);color:var(--text-muted)}
.mq-row{flex:none;display:flex;align-items:center;gap:8px;height:32px;padding:0 12px;font-size:var(--text-sm);color:var(--text)}
.mq-row:hover,.mq-row.is-hover{background:var(--surface-hover)}
.mq-row .mq-aa{width:28px;text-align:center;font-weight:var(--weight-strong);color:var(--text)}
.mq-row .mq-name{flex:1;min-width:0;white-space:nowrap;overflow:hidden;text-overflow:ellipsis}
.mq-row .mq-meta{color:var(--text-faint);font-size:var(--text-xs);font-variant-numeric:tabular-nums}
.mq-dot{width:16px;height:16px;border-radius:50%;border:1px solid var(--line-strong);flex:none}
.mq-thumbrow{display:flex;align-items:center;gap:10px;padding:2px 0}
.mq-thumb{width:48px;height:48px;border-radius:var(--radius-md);background-size:cover;background-position:center;border:1px solid var(--line-strong);flex:none}
.mq-thumbtext{flex:1;min-width:0;display:flex;flex-direction:column;gap:2px}
.mq-thumbtext b{font-weight:var(--weight-medium);font-size:var(--text-sm);white-space:nowrap;overflow:hidden;text-overflow:ellipsis}
.mq-thumbtext span{font-size:var(--text-xs);color:var(--text-faint)}
.mq-fold{display:flex;align-items:center;gap:6px;width:100%;height:28px;padding:0;border:0;background:none;color:var(--text-muted);font:inherit;font-size:var(--text-sm)}
.mq-fold:hover{color:var(--text)} .mq-fold svg{width:12px;height:12px}
.mq-fold .mq-count{margin-left:auto;color:var(--text-faint);font-size:var(--text-xs)}
.mq-sum{display:flex;flex-direction:column;gap:14px;padding:16px}
.mq-sum h4{margin:0 0 6px;font-size:var(--text-xs);font-weight:var(--weight-medium);color:var(--text-muted)}
.mq-sum ul{list-style:none;margin:0;padding:0;display:flex;flex-direction:column;gap:2px}
.mq-sum li{display:flex;align-items:center;gap:8px;min-height:28px;padding:0 8px;border-radius:var(--radius-sm);font-size:var(--text-sm)}
.mq-sum li:hover{background:var(--surface-hover)}
.mq-sum li .mq-what{color:var(--text-muted)} .mq-sum li .mq-go{margin-left:auto;color:var(--text-faint)}
.mq-badge{display:inline-grid;place-items:center;width:18px;height:18px;border-radius:4px;font-size:10px;font-weight:var(--weight-strong);flex:none}
.mq-badge.add{background:color-mix(in srgb,var(--success-text) 16%,transparent);color:var(--success-text)}
.mq-badge.mod{background:var(--set-bg);color:var(--set-text)}
.mq-badge.del{background:var(--danger-bg);color:var(--danger-text)}
.mq-tech{border-top:1px solid var(--line);padding:8px 16px}
.mq-voc{width:1100px;padding:32px;background:var(--bg);color:var(--text);font-size:var(--text-md)}
.mq-voc h2{margin:0 0 16px;font-size:var(--text-lg);font-weight:var(--weight-medium)}
.mq-voc table{width:100%;border-collapse:collapse}
.mq-voc th{text-align:left;font-size:var(--text-xs);font-weight:var(--weight-medium);color:var(--text-muted);padding:6px 10px;border-bottom:1px solid var(--line-strong)}
.mq-voc td{padding:7px 10px;border-bottom:1px solid var(--line);vertical-align:top}
.mq-voc td.old{color:var(--text-muted);text-decoration:line-through;text-decoration-color:var(--text-faint)}
.mq-voc td.new{color:var(--set-text);font-weight:var(--weight-medium)}
.mq-voc td.where{color:var(--text-faint);font-size:var(--text-sm)}
`;
const svg = (d) => `<svg class="icon" viewBox="0 0 16 16" width="16" height="16" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">${d}</svg>`;
const I = {
  chev: svg('<path d="M4.5 6.5L8 10l3.5-3.5"/>'),
  chevR: svg('<path d="M6.5 4.5L10 8l-3.5 3.5"/>'),
  badge: svg('<path d="M3 5h10l-1 8H4z"/><path d="M6 5a2 2 0 0 1 4 0"/><circle cx="12.5" cy="4" r="2" fill="currentColor" stroke="none"/>'),
  dots: svg('<circle cx="4" cy="8" r=".75"/><circle cx="8" cy="8" r=".75"/><circle cx="12" cy="8" r=".75"/>'),
  ext: svg('<path d="M9 3h4v4M13 3L7.5 8.5M11 9.5V13H3V5h3.5"/>'),
};
const browser = await chromium.launch();
const shot = async (page, name, clip) => { await page.waitForTimeout(400); await page.screenshot({ path: `${OUT}/${name}-${theme}.png`, clip }); console.log('ok', name); };
const prep = async (size) => { const s = await open(browser, theme, size || { width: 1440, height: 900 }, '&simple=1'); await s.page.addStyleTag({ content: CSS });
  await s.page.evaluate(() => { const t = document.querySelector('.dock-tab[data-panel="interactions"]'); if (t) (t.querySelector('.dock-tab-label') || t).textContent = 'Effects'; });
  return s; };
const run = async (name, fn, size) => {
  if (only && !only.includes(name)) return;
  const s = await prep(size);
  try { await fn(s); } catch (e) { console.log('ECHEC', name, e.message.split('\n')[0]); await s.page.screenshot({ path: `${OUT}/echec-${name}.png` }); }
  await s.page.close();
};
// Hauteur du groupe du haut de la colonne de gauche ; onglets du haut « Pages | Assets ».
const leftTop = (page, px) => page.evaluate((px) => {
  const [g, h] = document.querySelectorAll('.dock-col--left .dock-group');
  g.style.flex = `0 0 ${px}px`; if (h) h.style.flex = '1 1 0';
  const comp = document.querySelector('.dock-tab[data-panel="components"]'); if (comp) comp.remove();
  const ins = document.querySelector('.dock-tab[data-panel="insert"] .dock-tab-label') || document.querySelector('.dock-tab[data-panel="insert"]'); if (ins) ins.textContent = 'Insert';
}, px);
const leftCol = (page) => page.$eval('.dock-tab[data-panel="pages"]', (t) => { const c = t.closest('.dock-col, .dock-column, [class*="dock-col"]') || t.parentElement.parentElement.parentElement; const r = c.getBoundingClientRect(); return { x: r.x, y: r.y, width: r.width, height: r.height }; });
const rightCol = (page) => page.$eval('.dock-tab[data-panel="styles"]', (t) => { const c = t.closest('.dock-col, .dock-column, [class*="dock-col"]') || t.parentElement.parentElement.parentElement; const r = c.getBoundingClientRect(); return { x: r.x, y: r.y, width: r.width, height: r.height }; });

// 1. Volet « Insert » (10.3, 10.5) : groupes, « More », Columns retiré, nouveaux noms.
await run('insert-1', async ({ page }) => {
  await page.click('.dock-tab[data-panel="insert"]');
  await page.waitForTimeout(400);
  await page.evaluate(({ I }) => {
    const icon = (k) => document.querySelector(`.insert-item[data-item="${k}"] svg`)?.outerHTML || '';
    const it = (k, label, extra = '') => `<button class="insert-item${extra}" data-item="${k}"><span>${k.startsWith('<') ? k : icon(k)}</span><span>${label}</span></button>`.replace('<span><svg', '<svg').replace('</svg></span>', '</svg>');
    const groups = [
      ['Layout', [['insert-section', 'Section'], ['insert-container', 'Stack'], ['insert-grid', 'Grid']]],
      ['Text', [['insert-heading', 'Heading'], ['insert-paragraph', 'Text'], ['insert-link', 'Link'], ['insert-button', 'Button']]],
      ['Media', [['insert-image', 'Image'], ['insert-video', 'Video'], ['insert-icon', 'Icon']], [['insert-lottie', 'Lottie'], ['insert-model', '3D model']]],
      ['Navigation', [['insert-navbar', 'Navigation'], ['zone-header', 'Header'], ['zone-footer', 'Footer'], ['insert-locale-switch', 'Language switcher']], [['insert-toc', 'Table of contents'], ['insert-progress', 'Progress bar']]],
      ['Interactive', [['insert-carousel', 'Slideshow'], ['insert-ticker', 'Ticker'], ['insert-tabs', 'Tabs'], ['insert-accordion', 'Accordion']], [['insert-consent', 'Cookie banner'], ['insert-switch', 'Theme switch'], ['insert-clock', 'Clock'], ['insert-pixels', 'Pixel canvas']], true],
      ['CMS', [['insert-collection-list', 'Collection list'], ['insert-cms-field', 'CMS field'], ['insert-filters', 'Filters']]],
      ['Forms', [['insert-form', 'Form']]],
      ['Shop', [['insert-cart-add', 'Add to cart'], ['insert-cart', 'Cart'], ['badge', 'Cart badge', ' mq-new']]],
      ['Sections', [['insert-block-hero', 'Hero'], ['insert-block-features', 'Features'], ['insert-block-text-image', 'Text and image'], ['insert-block-cta', 'Call to action'], ['insert-block-testimonial', 'Testimonial'], ['insert-block-faq', 'FAQ'], ['insert-block-contact', 'Contact']]],
      ['Code', [], [['insert-embed', 'HTML code']]],
    ];
    const html = groups.map(([title, items, more, open]) => {
      const tiles = items.map(([k, l, x]) => k === 'badge' ? `<button class="insert-item${x}" data-item="badge">${I.badge}<span>${l}</span></button>` : it(k, l, x || '')).join('');
      const moreTiles = (more || []).map(([k, l]) => it(k, l)).join('');
      const btn = more ? `<button class="mq-more" title="${open ? 'Hide' : 'Show'} ${more.length} more">${open ? 'Less' : `${more.length} more`}${open ? I.chev.replace('M4.5 6.5L8 10l3.5-3.5', 'M4.5 9.5L8 6l3.5 3.5') : I.chev}</button>` : '';
      return `<section class="insert-group"><p class="insert-group-title">${title}${btn}</p>${items.length || open ? `<div class="insert-grid">${tiles}${open ? moreTiles : ''}</div>` : ''}</section>`;
    }).join('');
    const box = document.querySelector('.dock-panel[data-panel="insert"] .insert');
    box.querySelectorAll('.insert-group').forEach((g) => g.remove());
    box.insertAdjacentHTML('beforeend', html);
    box.querySelector('.insert-search-input').placeholder = 'Search';
    const tab = document.querySelector('.dock-tab[data-panel="insert"] .dock-tab-label'); if (tab) tab.textContent = 'Insert';
    // Volet du bas seul : pages réduites.
    const scroll = box.closest('.dock-panel'); scroll.scrollTop = 0;
  }, { I });
  await leftTop(page, 200);
  await page.setViewportSize({ width: 1440, height: 1900 });
  await page.waitForTimeout(500);
  const col = await leftCol(page);
  await shot(page, 'insert-1', { x: col.x, y: col.y, width: col.width, height: col.height });
}, { width: 1440, height: 2000 });

// 2. Volet de gauche : Pages · Assets (composants, médias, styles) ; Layers · Insert (10.5).
await run('assets-2', async ({ page }) => {
  await page.click('.dock-tab[data-panel="assets"]');
  await page.waitForTimeout(500);
  await page.evaluate(({ I }) => {
    const comp = document.querySelector('.dock-tab[data-panel="components"]'); if (comp) comp.remove();
    const ins = document.querySelector('.dock-tab[data-panel="insert"] .dock-tab-label'); if (ins) ins.textContent = 'Insert';
    const panel = document.querySelector('.dock-panel[data-panel="assets"]');
    const styles = [['Heading 1', '56 · 44 · 36', 22], ['Heading 2', '40 · 32 · 28', 19], ['Heading 3', '24 · 22 · 20', 16], ['Eyebrow', '12', 11], ['Lead', '20 · 18', 14], ['Body', '17 · 16', 13]];
    const colors = [['Ink', '#14130F'], ['Paper', '#F4F2EC'], ['Accent', '#2F45E0'], ['Muted', '#6B6860'], ['Line', '#DAD6CC']];
    panel.innerHTML = `<div class="mq-seg" role="radiogroup"><button>Components</button><button>Media</button><button class="is-on">Styles</button></div>
      <div class="mq-sub"><span>Text styles</span><button class="mq-more" title="Settings › Styles">Manage${I.ext}</button></div>
      ${styles.map(([n, s, px], i) => `<div class="mq-row${i === 1 ? ' is-hover' : ''}" title="Click: apply to the selected layer"><span class="mq-aa" style="font-size:${px}px">Aa</span><span class="mq-name">${n}</span><span class="mq-meta">${s}</span></div>`).join('')}
      <div class="mq-sub"><span>Colors</span><button class="mq-more" title="Settings › Styles">Manage${I.ext}</button></div>
      ${colors.map(([n, c]) => `<div class="mq-row" title="Drag onto a layer, or click to copy"><span class="mq-dot" style="background:${c}"></span><span class="mq-name">${n}</span><span class="mq-meta">${c}</span></div>`).join('')}`;
  }, { I });
  await leftTop(page, 520);
  const col = await leftCol(page);
  await shot(page, 'assets-2', { x: col.x, y: col.y, width: col.width, height: 720 });
});

// 3. Vocabulaire (10.5) : relevé des mots changés et des écrans qui les portent.
await run('vocabulaire-3', async ({ page }) => {
  const rows = [
    ['Add (tab)', 'Insert', 'Left panel, quick search, tooltips'],
    ['Components, Assets (tabs)', 'Assets (Components, Media, Styles)', 'Left panel'],
    ['Container', 'Stack', 'Insert, layer names, breadcrumb'],
    ['Block (layer of a box)', 'Frame', 'Layer names, breadcrumb'],
    ['Paragraph', 'Text', 'Insert, layer names'],
    ['Page header (block)', 'Hero', 'Insert › Sections, layer names'],
    ['Navbar', 'Navigation', 'Insert, layer names, settings title'],
    ['Carousel', 'Slideshow', 'Insert, layer names, settings title'],
    ['Accordion, Panels, Disclosure', 'Accordion, Item', 'Insert, layer names, settings'],
    ['Switch', 'Theme switch', 'Insert, layer names (D-207 tool)'],
    ['Cookie consent', 'Cookie banner', 'Insert, layer names'],
    ['Questions (block)', 'FAQ', 'Insert › Sections'],
    ['List filters', 'Filters', 'Insert › CMS'],
    ['Properties (component)', 'Variables', 'Component screen, instance settings'],
    ['Interactions (tab)', 'Effects', 'Right panel, menus, help'],
    ['Footer / Page footer', 'Footer', 'Layer names, breadcrumb, Insert'],
  ];
  await page.evaluate(({ rows }) => {
    document.body.innerHTML = `<div class="mq-voc"><h2>Vocabulary (10.5) — Revel today → 1.0</h2><table><thead><tr><th>Today</th><th>1.0</th><th>Where it changes</th></tr></thead><tbody>${rows.map(([a, b, c]) => `<tr><td class="old">${a}</td><td class="new">${b}</td><td class="where">${c}</td></tr>`).join('')}</tbody></table></div>`;
  }, { rows });
  const box = await page.$eval('.mq-voc', (e) => { const r = e.getBoundingClientRect(); return { x: r.x, y: r.y, width: r.width, height: r.height }; });
  await shot(page, 'vocabulaire-3', box);
});

// 4. Styles › Texte et Bordure (§ 7) : réglages de coupure et contour repliés.
await run('texte-4', async ({ page }) => {
  await page.click('.dock-tab[data-panel="layers"]');
  await page.locator('.layers-tree .layer .layer-label', { hasText: /^Heading/ }).first().click();
  await page.waitForTimeout(500);
  await page.click('.dock-tab[data-panel="styles"]');
  await page.waitForTimeout(400);
  await page.evaluate(({ I }) => {
    for (const d of document.querySelectorAll('.dock-panel[data-panel="styles"] details.style-section')) d.open = ['Text', 'Border'].includes(d.querySelector('summary span')?.textContent.trim());
    for (const tab of document.querySelectorAll('.dock-tab[data-panel="interactions"] .dock-tab-label, .dock-tab[data-panel="interactions"]')) if (tab.textContent.trim() === 'Interactions') tab.textContent = 'Effects';
    const rows = [...document.querySelectorAll('.dock-panel[data-panel="styles"] .style-row')];
    const label = (r) => r.querySelector('.style-label-text, .style-label')?.textContent.trim();
    const fold = (names, text, after) => {
      const hit = rows.filter((r) => names.includes(label(r)));
      hit.forEach((r) => { r.style.display = 'none'; });
      const b = document.createElement('button'); b.className = 'mq-fold'; b.innerHTML = `${I.chevR}<span>${text}</span><span class="mq-count">${hit.length}</span>`;
      const anchor = rows.find((r) => label(r) === after) || hit[0];
      anchor.after(b);
    };
    fold(['Line wrapping', 'Breaking', 'Long words', 'Word break', 'Truncate', 'Max lines', 'Writing mode', 'Text outline'], 'Wrapping and more', 'Case');
    // Bordure : contour replié.
    const all = [...document.querySelectorAll('.dock-panel[data-panel="styles"] details.style-section')].find((d) => d.querySelector('summary span')?.textContent.trim() === 'Border');
    if (all) {
      const kids = [...all.querySelectorAll('.style-row, .field, .style-sub')];
      const start = kids.findIndex((k) => (k.textContent || '').trim().startsWith('Outline'));
      const hidden = start >= 0 ? kids.slice(start) : [];
      hidden.forEach((k) => { k.style.display = 'none'; });
      const b = document.createElement('button'); b.className = 'mq-fold'; b.innerHTML = `${I.chevR}<span>Outline</span><span class="mq-count">4</span>`;
      (hidden[0] || all.lastElementChild).before(b);
    }
  }, { I });
  await page.setViewportSize({ width: 1440, height: 1500 });
  await page.waitForTimeout(500);
  await page.evaluate(() => { const s = [...document.querySelectorAll('.dock-panel[data-panel="styles"] details.style-section')].find((d) => d.open); s && s.scrollIntoView(); });
  const col = await rightCol(page);
  await shot(page, 'texte-4', { x: col.x, y: col.y, width: col.width, height: col.height });
}, { width: 1440, height: 1500 });

// 5. Image (§ 6, § 7) : vignette à la place de l'adresse ; « Media on hover » replié.
await run('image-5', async ({ page }) => {
  await page.click('.dock-tab[data-panel="layers"]');
  await page.locator('.layers-tree .layer .layer-label', { hasText: /^Media|^Image/ }).first().click();
  await page.waitForTimeout(600);
  await page.click('.dock-tab[data-panel="styles"]');
  await page.waitForTimeout(400);
  await page.evaluate(({ I }) => {
    const p = document.querySelector('.dock-panel[data-panel="styles"]');
    const lab = [...p.querySelectorAll('.label, .style-label-text, span')].find((e) => e.textContent.trim() === 'Image (address)');
    const field = lab?.closest('.field, .style-row, label, div');
    const src = document.querySelector('iframe.canvas-frame');
    const img = 'https://images.unsplash.com/photo-1497366216548-37526070297c?auto=format&fm=jpg&fit=crop&w=200&q=60';
    if (field) {
      field.outerHTML = `<div class="field"><span class="label">Image</span><div class="mq-thumbrow"><span class="mq-thumb" style="background-image:url(${img})" title="Drop an image here to replace it"></span><span class="mq-thumbtext"><b>bureau.jpg</b><span>1800 × 1200</span></span><button class="btn btn--small">Replace</button><button class="icon-btn icon-btn--small" aria-label="More" title="Choose from Media · Use an address · Remove">${I.dots}</button></div></div>`;
    }
    // Cadrage (zoom, X, Y) gardé sans seconde vignette ; Media on hover replié.
    p.querySelector('.crop-thumb')?.style.setProperty('display', 'none'); p.querySelector('.crop-field')?.style.setProperty('grid-template-columns', '1fr');
    const hover = [...p.querySelectorAll('*')].find((e) => e.childElementCount === 0 && e.textContent.trim() === 'Media on hover');
    const box = hover?.closest('.field, .insp-group, section, .stack, div');
    if (box) {
      const b = document.createElement('button'); b.className = 'mq-fold'; b.innerHTML = `${I.chevR}<span>Media on hover</span>`;
      box.replaceWith(b);
    }
  }, { I });
  const col = await rightCol(page);
  await shot(page, 'image-5', { x: col.x, y: col.y, width: col.width, height: 520 });
});

// 6. Versions (§ 11) : résumé en clair, détail technique replié.
await run('versions-6', async ({ page }) => {
  await page.locator('.view-tab', { hasText: /^Settings$/ }).first().click();
  await page.waitForTimeout(800);
  await page.click('.settings-nav-item[data-section="settings-versions"]');
  await page.waitForTimeout(900);
  if (await page.locator('button', { hasText: /^Local$/ }).count() && !(await page.$('.ver-list'))) { await page.locator('button', { hasText: /^Local$/ }).first().click(); await page.waitForTimeout(2500); }
  await page.evaluate(({ I }) => {
    const list = document.querySelector('.ver-list');
    if (list) {
      const first = (list.querySelector('.ver-item:not(.ver-item--current)') || list.querySelector('.ver-item'));
      const mk = (msg, meta, n, cur) => { const c = first.cloneNode(true); const m = c.querySelector('.ver-msg'); if (m) m.textContent = msg; const t = c.querySelector('.ver-meta'); if (t) t.textContent = meta; const k = c.querySelector('.ver-files'); if (k) k.textContent = n; c.classList.toggle('is-on', !!cur); return c; };
      list.innerHTML = '';
      list.append(mk('Publication', 'Nov 30 at 10:12 AM · MATV', '6', true), mk('New services page', 'Nov 29 at 6:40 PM · MATV', '3'), mk('First version', 'Nov 29 at 9:02 AM · MATV', '14'));
    }
    const detail = document.querySelector('.ver-detail');
    if (!detail) return;
    const head = detail.querySelector('.ver-detail-head');
    head.querySelector('h2').textContent = 'Publication';
    head.querySelector('.ver-meta').textContent = 'MATV · Nov 30 at 10:12 AM';
    const keep = head.outerHTML;
    const li = (kind, what, name, go) => `<li><span class="mq-badge ${kind}">${kind === 'add' ? '+' : kind === 'del' ? '−' : '•'}</span><span>${name}</span><span class="mq-what">${what}</span><span class="mq-go">${go || ''}</span></li>`;
    detail.innerHTML = `${keep}<div class="mq-sum">
      <div><h4>Pages</h4><ul>${li('mod', '2 texts changed, 1 image replaced', 'Home')}${li('add', 'new page', 'Services')}${li('mod', 'section moved', 'About')}</ul></div>
      <div><h4>Styles</h4><ul>${li('mod', 'size 40 → 44 on desktop', 'Text style · Heading 2')}${li('mod', '#2F45E0 → #1F3BD1', 'Color · Accent')}</ul></div>
      <div><h4>Content</h4><ul>${li('add', 'Projects', 'Atlas Café')}${li('mod', 'Year, Cover image', 'Nord — Projects')}</ul></div>
      <div><h4>Media</h4><ul>${li('add', '3 images', 'Added to Media')}</ul></div>
      <div><h4>Site</h4><ul>${li('mod', 'Name, Description', 'Settings › General')}</ul></div>
    </div><div class="mq-tech"><button class="mq-fold">${I.chevR}<span>Technical details</span><span class="mq-count">14 files</span></button></div>`;
  }, { I });
  await shot(page, 'versions-6');
});

await browser.close();
