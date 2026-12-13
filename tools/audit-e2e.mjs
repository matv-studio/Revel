#!/usr/bin/env node
// Essais de bout en bout du reste de l'audit 1.0 (D-209), interface en anglais : volet Insert
// (groupes, « N more » gardé, recherche, pastille de panier), panneau Assets (trois vues, styles
// de texte et couleurs appliqués au calque, ressources séparées depuis le menu des panneaux),
// Styles (plis « Wrapping and more » et « Outline »), vignette de l'image, résumé en clair d'une
// version. Site neuf du modèle Vitrine (styles par calque), relié par `revel canvas-serve --bridge`.
//
// Usage : node tools/audit-e2e.mjs ADRESSE_INTERFACE ADRESSE_PONT [DOSSIER_CAPTURES]

import { createRequire } from 'node:module';
import fs from 'node:fs';

const { chromium } = createRequire(import.meta.url)('playwright');
const [ui, bridge, shots] = process.argv.slice(2);
if (!ui || !bridge) {
  console.error('usage : audit-e2e.mjs ADRESSE_INTERFACE ADRESSE_PONT [DOSSIER_CAPTURES]');
  process.exit(2);
}
const mock = fs.readFileSync(new URL('../apps/revel-ui/dev/mock-tauri.js', import.meta.url), 'utf8');
if (shots) fs.mkdirSync(shots, { recursive: true });
const results = [];
const check = (name, ok, detail = '') => {
  results.push(!!ok);
  console.log(`${ok ? 'ok ' : 'ÉCHEC'} ${name}${detail ? ' — ' + detail : ''}`);
};
const invoke = async (cmd, args = {}) => {
  const r = await fetch(bridge.replace(/\/$/, '') + '/__revel/invoke/' + cmd, { method: 'POST', body: JSON.stringify(args) });
  return r.json();
};
const site = async () => (await invoke('edit_open')).site;
const until = async (f, ms = 6000) => {
  const t = Date.now();
  for (;;) {
    try { const v = await f(); if (v) return v; } catch { /* pas encore */ }
    if (Date.now() - t > ms) return false;
    await new Promise((r) => setTimeout(r, 150));
  }
};

const browser = await chromium.launch();
let page = null;
try {
  page = await browser.newPage({ viewport: { width: 1440, height: 1000 } });
  const errors = [];
  page.on('pageerror', (e) => errors.push(`${e.message} (after check ${results.length})`));
  page.on('console', (m) => { if (m.type() === 'error' && /panicked/.test(m.text())) { errors.push(m.text().slice(0, 200)); fs.appendFileSync('/tmp/e2e/panic.log', m.text() + '\n----\n'); } });
  await page.addInitScript(mock);
  const url = `${ui.replace(/\/$/, '')}/#lang=en&theme=dark&simple=1&bridge=${encodeURIComponent(bridge)}`;
  const w = (ms = 350) => page.waitForTimeout(ms);
  const shot = async (n) => { if (shots) await page.screenshot({ path: `${shots}/${n}.png` }); };
  const STY = '.dock-panel[data-panel="styles"]';
  const tab = async (id) => { await page.click(`.dock-tab[data-panel="${id}"]`); await w(250); };
  const layerNames = () => page.$$eval('.layers-tree .layer', (l) => l.map((e) => (e.querySelector('.layer-label')?.textContent || '').trim()));
  const selectLayer = async (re) => {
    await tab('layers');
    const names = await layerNames();
    const i = names.findIndex((n) => re.test(n));
    if (i < 0) throw new Error(`no layer ${re} among ${names.join(', ')}`);
    await page.locator('.layers-tree .layer').nth(i).click(); await w(600);
    return names[i];
  };
  const open = async () => {
    await page.goto('about:blank');
    await page.goto(url);
    await page.click('.site-open');
    await page.waitForSelector('iframe.canvas-frame');
    const frameOf = () => page.frames().find((f) => f.url().includes('rv='));
    await until(() => frameOf()?.evaluate(() => document.readyState === 'complete' && !!document.querySelector('[data-rv]')), 20000);
    await w(800);
  };
  await open();

  // ---------------------------------------------------------------- volet Insert (10.3)
  {
    await tab('insert');
    const tabLabel = (await page.textContent('.dock-tab[data-panel="insert"]')).trim();
    const groups = await page.$$eval('.insert-group-title > span:first-child', (l) => l.map((e) => e.textContent.trim()));
    const want = ['Layout', 'Text', 'Media', 'Navigation', 'Interactive', 'CMS', 'Forms', 'Shop', 'Sections', 'Code'];
    check('insert: tab "Insert", ten groups in the 10.3 order', tabLabel === 'Insert' && JSON.stringify(groups) === JSON.stringify(want), `${tabLabel} · ${groups.join(', ')}`);
    const items = await page.$$eval('.insert-item', (l) => l.map((e) => e.dataset.item));
    check('insert: Columns removed, less used tools shown by default (Lottie, Clock, HTML code)', !items.includes('insert-columns') && items.includes('insert-lottie') && items.includes('insert-clock') && items.includes('insert-embed') && items.includes('insert-cart-badge'), items.length + ' tiles');
    const labels = await page.$$eval('.insert-item span', (l) => l.map((e) => e.textContent.trim()));
    check('insert: Framer vocabulary (Stack, Text, Navigation, Slideshow, Hero, FAQ, Filters)', ['Stack', 'Text', 'Navigation', 'Slideshow', 'Hero', 'FAQ', 'Filters', 'Cart badge'].every((x) => labels.includes(x)), labels.join(', '));
    // Demande du 12/12/2026 : liste dépliée par défaut ; un groupe replié le reste après un rechargement.
    const more = page.locator('.insert-group[data-group="insert-group-media"] .insert-more');
    const lessText = (await more.textContent()).trim();
    await more.click(); await w(300);
    const folded = !(await page.$('.insert-item[data-item="insert-lottie"]'));
    const moreText = (await more.textContent()).trim();
    await shot('insert-more-folded');
    await open();
    await tab('insert');
    const kept = !(await page.$('.insert-item[data-item="insert-lottie"]'));
    const clockShown = !!(await page.$('.insert-item[data-item="insert-clock"]'));
    check('insert: "Less" folds the group, state kept after a reload, other groups still open', lessText === 'Less' && moreText === '2 more' && folded && kept && clockShown, `${lessText} / ${moreText}`);
    await page.fill('.insert-search-input', 'lottie'); await w(300);
    const found = await page.$$eval('.insert-item', (l) => l.map((e) => e.dataset.item));
    check('insert: search shows folded tools', found.length === 1 && found[0] === 'insert-lottie', found.join(','));
    await page.fill('.insert-search-input', ''); await w(200);
    await page.locator('.insert-group[data-group="insert-group-media"] .insert-more').click(); await w(200);
  }
  // ---------------------------------------------------------------- pastille de panier (§ 11)
  {
    await selectLayer(/^Heading/);
    await tab('insert');
    await page.dblclick('.insert-item[data-item="insert-cart-badge"]'); await w(1500);
    const doc = JSON.stringify((await site()).pages);
    const frame = page.frames().find((f) => f.url().includes('rv='));
    const inCanvas = await until(() => frame.evaluate(() => {
      const b = document.querySelector('[data-revel-base="cart-badge"]');
      return b && b.querySelector('[data-revel-cart-count]') && b.querySelector('svg') ? getComputedStyle(b).display : null;
    }));
    await tab('layers');
    const sel = await page.$eval('.layers-tree .layer.is-selected .layer-label', (e) => e.textContent.trim()).catch(() => '');
    check('cart badge: inserted (link, icon, count), drawn by its base style, layer named "Cart badge"', doc.includes('"cart-badge"') && doc.includes('data-revel-cart-count') && inCanvas === 'inline-grid' && sel === 'Cart badge', `${inCanvas} · ${sel}`);
    await shot('cart-badge');
    await page.click('.editor-toolbar .btn-undo'); await w(600);
  }
  // ---------------------------------------------------------------- Assets (10.5)
  {
    // Onglets séparés par défaut (D-221) ; panneau unique à vues quand le réglage est coupé.
    const top = await page.$$eval('.dock-col--left .dock-group:first-child .dock-tab', (l) => l.map((e) => e.dataset.panel));
    check('assets: left top group "Pages | Components | Media | Styles" by default', JSON.stringify(top) === '["pages","components","assets","site-styles"]', top.join(','));
    await page.click('.panels-menu summary'); await w(300);
    await page.click('[data-role="individual-assets"] .switch'); await w(600);
    await page.keyboard.press('Escape'); await w(200);
    const one = await page.$$eval('.dock-col--left .dock-group:first-child .dock-tab', (l) => l.map((e) => e.dataset.panel));
    check('assets: switched off, one "Assets" tab (no Components tab)', JSON.stringify(one) === '["pages","assets"]', one.join(','));
    await tab('assets');
    const views = await page.$$eval('.assets-switch button', (l) => l.map((e) => e.textContent.trim()));
    check('assets: three views Components, Media, Styles', JSON.stringify(views) === '["Components","Media","Styles"]', views.join(','));
    await page.click('.assets-switch [data-view="media"]'); await w(400);
    const media = await page.$('.assets-view[data-zone="assets"] .media');
    await page.click('.assets-switch [data-view="components"]'); await w(400);
    const comps = await page.$('.assets-view[data-zone="components"] .components');
    check('assets: media and components views shown', !!media && !!comps);
    // Styles du site : style de texte appliqué au calque choisi.
    const s0 = await site();
    const styles = s0.settings.text_styles || [];
    const heading = await selectLayer(/^Heading/);
    await tab('assets');
    await page.click('.assets-switch [data-view="styles"]'); await w(400);
    const rows = await page.$$eval('.asset-style', (l) => l.map((e) => e.dataset.style));
    const colors = await page.$$eval('.asset-color', (l) => l.map((e) => e.dataset.color));
    await shot('assets-styles');
    check('assets › styles: every text style and site color listed', rows.length === styles.length && rows.length > 0 && colors.length > 0, `${rows.length} styles, ${colors.length} colors`);
    const target = styles.at(-1).class;
    await page.click(`.asset-style[data-style="${target}"]`); await w(900);
    const follows = await until(async () => JSON.stringify((await site()).pages).includes(target));
    const marked = await until(() => page.$(`.asset-style.is-on[data-style="${target}"]`));
    check('assets › styles: click applies the text style to the selected layer (row marked)', follows && !!marked, `${heading} → ${target}`);
    await page.click('.editor-toolbar .btn-undo'); await w(600);
    const color = colors[0];
    await page.click(`.asset-color[data-color="${color}"]`); await w(900);
    const painted = await until(async () => JSON.stringify((await site()).stylesheet).includes(`var(${color})`) && (await page.$eval(`${STY} .style-row[data-prop="color"]`, (e) => e.textContent)).length >= 0);
    check('assets › colors: click sets the text color of the selected layer to the site color', painted, color);
    await page.click('.editor-toolbar .btn-undo'); await w(600);
    await page.locator(`.asset-color[data-color="${color}"]`).click({ button: 'right' }); await w(300);
    const items = await page.$$eval('.context-item', (l) => l.map((e) => e.textContent.trim()));
    check('assets › colors: right-click offers text, background, border, copy, manage', ['Text color', 'Background', 'Border color', 'Copy the variable', 'Copy the value', 'Manage'].every((x) => items.some((i) => i.startsWith(x))), items.join(' | '));
    await page.keyboard.press('Escape'); await w(200);
    // Ressources séparées (menu des panneaux).
    await page.click('.panels-menu summary'); await w(300);
    const label = (await page.textContent('[data-role="individual-assets"]')).trim();
    const tip = await page.getAttribute('[data-role="individual-assets"]', 'title');
    await shot('panels-menu');
    await page.click('[data-role="individual-assets"] .switch'); await w(600);
    const tabs = await page.$$eval('.dock-col--left .dock-group:first-child .dock-tab', (l) => l.map((e) => e.dataset.panel));
    const noSwitch = !(await page.$('.assets-switch'));
    check('individual assets: switch at the bottom of the panels menu (tooltip), three panels Components, Assets, Styles', label === 'Separate asset tabs' && !!tip && JSON.stringify(tabs) === '["pages","components","assets","site-styles"]' && noSwitch, tabs.join(','));
    await page.keyboard.press('Escape'); await w(200);
    await tab('site-styles');
    const sep = await page.$$eval('.dock-panel[data-panel="site-styles"] .asset-style', (l) => l.length);
    await shot('individual-assets');
    await open();
    const keptTabs = await page.$$eval('.dock-col--left .dock-group:first-child .dock-tab', (l) => l.map((e) => e.dataset.panel));
    check('individual assets: Styles panel lists the text styles; layout kept after a reload', sep === styles.length && keptTabs.includes('site-styles'), keptTabs.join(','));
    await page.click('.panels-menu summary'); await w(300);
    await page.click('[data-role="individual-assets"] .switch'); await w(600);
    await page.keyboard.press('Escape'); await w(200);
    const back = await page.$$eval('.dock-col--left .dock-group:first-child .dock-tab', (l) => l.map((e) => e.dataset.panel));
    check('individual assets: off again → one Assets panel', JSON.stringify(back) === '["pages","assets"]', back.join(','));
  }
  // ---------------------------------------------------------------- Styles : plis (§ 7)
  {
    // Titre du modèle : équilibré (`text-wrap`) — pli ouvert de lui-même, qui ne se replie pas.
    await selectLayer(/^Heading/);
    await tab('styles');
    const fold = `${STY} .style-fold[data-fold="styles-fold-wrapping"]`;
    const setOpen = await page.$eval(fold, (e) => e.classList.contains('is-set') && e.getAttribute('aria-expanded') === 'true');
    await page.click(fold); await w(300);
    const stays = await page.$eval(fold, (e) => e.getAttribute('aria-expanded') === 'true');
    check('styles: a fold holding a setting of the layer is open and stays open', setOpen && stays);
    await selectLayer(/^Text/);
    await tab('styles');
    const count = (await page.textContent(`${fold} .style-fold-count`)).trim();
    const hidden = !(await page.$(`${STY} .style-row[data-prop="white-space"]`));
    await page.click(fold); await w(300);
    const shown = !!(await page.$(`${STY} .style-row[data-prop="white-space"]`));
    await shot('styles-fold-open');
    await page.click(fold); await w(300);
    const outline = await page.$(`${STY} .style-fold[data-fold="styles-fold-outline"]`);
    const outlineHidden = !(await page.$(`${STY} .style-row[data-prop="outline-width"]`));
    check('styles: "Wrapping and more" (8) folded, opens and closes; Outline folded in Border', count === '8' && hidden && shown && !!outline && outlineHidden, `${count} ${hidden} ${shown}`);
  }
  // ---------------------------------------------------------------- vignette de l'image (§ 6)
  {
    const s = await site();
    const hasImg = JSON.stringify(s.pages).includes('"tag":"img"') || JSON.stringify(s.pages).includes('"node":"image"');
    let name = '';
    try { name = await selectLayer(/^Image/); } catch { /* aucune image */ }
    if (hasImg && name) {
      await tab('styles');
      const tile = await until(() => page.$(`${STY} .image-tile`));
      const file = (await page.textContent(`${STY} .image-tile-name`).catch(() => '')).trim();
      const dims = await until(async () => /^\d+ × \d+$/.test((await page.textContent(`${STY} .image-tile-meta`)).trim()) && (await page.textContent(`${STY} .image-tile-meta`)).trim());
      await page.click(`${STY} .image-tile-row .icon-btn`); await w(300);
      const items = await page.$$eval('.context-item', (l) => l.map((e) => e.textContent.trim()));
      await page.keyboard.press('Escape'); await w(200);
      const hover = await page.$$eval(`${STY} .hover-media`, (l) => l.every((e) => e.classList.contains('is-folded')));
      await shot('image-tile');
      check('image: thumbnail, file name, size; menu (Media, address, show in Media, remove); Media on hover folded', !!tile && file.length > 0 && !!dims && ['Choose an image', 'Use an address', 'Show in Media', 'Remove the image'].every((x) => items.some((i) => i.startsWith(x))) && hover, `${file} · ${dims} · ${items.join(' | ')}`);
    } else {
      check('image: an image layer in the test site', false, name);
    }
  }
  // ---------------------------------------------------------------- Versions en clair (§ 11)
  {
    await invoke('versions_init', { message: 'First version' });
    const s = await site();
    // Un texte de la première page changé, puis une version enregistrée.
    const p = s.pages[0];
    const find = (nodes) => {
      for (const n of nodes) {
        if (n.node === 'element' && /^h[1-3]$/.test(n.tag) && n.id && n.children?.some((c) => c.node === 'text')) return n;
        const r = find(n.children || []);
        if (r) return r;
      }
      return null;
    };
    const h = find(p.body);
    const index = h.children.findIndex((c) => c.node === 'text');
    const applied = await invoke('edit_apply', { command: { cmd: 'set_text', parent: { owner: { kind: 'page', id: p.id }, node: h.id, branch: 'children' }, index, text: 'A new heading' } });
    if (applied && applied.error) throw new Error('edit_apply: ' + JSON.stringify(applied));
    await invoke('versions_save', { message: 'New heading' });
    await page.locator('.view-tab', { hasText: /^Settings$/ }).first().click(); await w(800);
    await page.click('.settings-nav-item[data-section="settings-versions"]'); await w(1500);
    const sum = await until(() => page.$('[data-role="version-summary"]'), 8000);
    const groups = await page.$$eval('.ver-sum-group', (l) => l.map((g) => g.dataset.kind));
    const text = await page.textContent('[data-role="version-summary"]').catch(() => '');
    const tech = await page.$('.ver-tech-toggle');
    const filesHidden = !(await page.$('.ver-files-list'));
    await shot('versions-summary');
    check('versions: plain-language summary (page, "1 text changed"), files under Technical details', !!sum && groups.includes('pages') && /1 text changed/.test(text) && !!tech && filesHidden, `${groups.join(',')} · ${text.slice(0, 120)}`);
    await page.click('.ver-tech-toggle'); await w(800);
    const files = await page.$$eval('.ver-file', (l) => l.length);
    check('versions: Technical details open the files and their lines', files > 0, `${files} files`);
  }
  check('no error in the interface', errors.length === 0, errors.join(' | '));
} catch (e) {
  check('run', false, e.stack || String(e));
  if (page && shots) await page.screenshot({ path: `${shots}/echec.png` }).catch(() => {});
} finally {
  await browser.close();
}
const failed = results.filter((x) => !x).length;
console.log(`\n${results.length - failed}/${results.length} essais réussis`);
process.exit(failed ? 1 : 0);
