#!/usr/bin/env node
// Essais de bout en bout de l'audit 1.0, § 6 (D-211), interface en anglais : liste d'éléments
// unique (diaporama : vignettes, dimensions, clic droit, renommer, dupliquer, retirer au clavier ;
// liens d'une barre de navigation : adresse modifiée sur place), panneau « Template code » dans la
// section avancée du menu des panneaux, courbe d'une animation (courbes prêtes, ressort, courbe
// libre). Site neuf du modèle Vitrine (ADRESSE_PONT).
// Captures : REVEL_E2E_THEME=light|dark (sombre par défaut), REVEL_E2E_SCALE=1.25 (échelle d'affichage).
//
// Usage : node tools/audit-c-e2e.mjs ADRESSE_INTERFACE ADRESSE_PONT DOSSIER_CAPTURES DOSSIER_DU_SITE

import { createRequire } from 'node:module';
import fs from 'node:fs';

const { chromium } = createRequire(import.meta.url)('playwright');
const [ui, bridge, shots, siteDir] = process.argv.slice(2);
if (!ui || !bridge) {
  console.error('usage : audit-c-e2e.mjs ADRESSE_INTERFACE ADRESSE_PONT [DOSSIER_CAPTURES]');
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
  page = await browser.newPage({ viewport: { width: 1440, height: 1000 }, deviceScaleFactor: Number(process.env.REVEL_E2E_SCALE || 1) });
  const errors = [];
  page.on('pageerror', (e) => errors.push(`${e.message} (after check ${results.length})`));
  page.on('console', (m) => { if (m.type() === 'error' && /panicked/.test(m.text())) { errors.push(m.text().slice(0, 200)); fs.appendFileSync('/tmp/e2e/panic.log', m.text() + '\n----\n'); } });
  await page.addInitScript(mock);
  const url = () => `${ui.replace(/\/$/, '')}/#lang=en&theme=${process.env.REVEL_E2E_THEME || 'dark'}&simple=1&bridge=${encodeURIComponent(bridge)}`;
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
    await page.goto(url());
    await page.click('.site-open');
    await page.waitForSelector('iframe.canvas-frame');
    const frameOf = () => page.frames().find((f) => f.url().includes('rv='));
    await until(() => frameOf()?.evaluate(() => document.readyState === 'complete' && !!document.querySelector('[data-rv]')), 20000);
    await w(800);
    // Proposition « Switch to per-layer styles » (site à classes, D-207) : pas l'objet de ces essais.
    const later = page.locator('.dialog .btn', { hasText: /^Not now$/ });
    if (await later.count()) { await later.first().click(); await w(300); }
  };
  await open();
  const doc = async () => JSON.stringify((await site()).pages);
  const insert = async (item, search) => {
    await tab('insert');
    if (search) { await page.fill('.insert-search-input', search); await w(250); }
    await page.dblclick(`.insert-item[data-item="${item}"]`); await w(1500);
    if (search) await page.fill('.insert-search-input', '');
  };
  const ctxItems = () => page.$$eval('.ctx-menu .ctx-item, .context-menu .menu-item', (l) => l.map((e) => e.textContent.trim()));

  // ---------------------------------------------------------------- liste unique : diaporama
  {
    await selectLayer(/^Heading 1/);
    await insert('insert-carousel');
    await tab('styles');
    const L = `${STY} .items-list[data-list="items"]`;
    await page.waitForSelector(`${L} .items-row`);
    const rows = () => page.$$eval(`${L} .items-row`, (l) => l.map((e) => ({ name: e.querySelector('.items-name')?.textContent.trim(), meta: e.querySelector('.items-target')?.textContent.trim() || '', img: !!e.querySelector('.items-thumb img') })));
    // Deux images ajoutées depuis les médias (déposées dans le dossier du site par l'essai).
    const dir = siteDir || '';
    if (dir) {
      fs.mkdirSync(`${dir}/media/images`, { recursive: true });
      // PNG 3 × 2 et 4 × 3 pixels.
      const png = (w, h) => { const { deflateSync } = createRequire(import.meta.url)('node:zlib'); const crc = (b) => { let c, t = []; for (let n = 0; n < 256; n++) { c = n; for (let k = 0; k < 8; k++) c = c & 1 ? 0xedb88320 ^ (c >>> 1) : c >>> 1; t[n] = c >>> 0; } c = 0xffffffff; for (const x of b) c = t[(c ^ x) & 0xff] ^ (c >>> 8); return (c ^ 0xffffffff) >>> 0; }; const chunk = (ty, d) => { const l = Buffer.alloc(4); l.writeUInt32BE(d.length); const td = Buffer.concat([Buffer.from(ty), d]); const c = Buffer.alloc(4); c.writeUInt32BE(crc(td)); return Buffer.concat([l, td, c]); }; const ih = Buffer.alloc(13); ih.writeUInt32BE(w, 0); ih.writeUInt32BE(h, 4); ih[8] = 8; ih[9] = 2; const raw = Buffer.alloc((w * 3 + 1) * h, 120); for (let y = 0; y < h; y++) raw[y * (w * 3 + 1)] = 0; return Buffer.concat([Buffer.from([137, 80, 78, 71, 13, 10, 26, 10]), chunk('IHDR', ih), chunk('IDAT', deflateSync(raw)), chunk('IEND', Buffer.alloc(0))]); };
      fs.writeFileSync(`${dir}/media/images/open-space.png`, png(300, 200));
      fs.writeFileSync(`${dir}/media/images/lounge.png`, png(400, 300));
    }
    for (let k = 0; k < 2; k++) {
      await page.click(`${L} [data-action="items-add-image"]`);
      await page.waitForSelector('.picker-tile');
      await page.locator('.picker-tile').nth(k).click(); await w(900);
    }
    const r0 = await until(async () => { const r = (await rows()).filter((x) => x.img); return r.length === 2 && r.every((x) => /^\d+ × \d+$/.test(x.meta)) ? r : false; }, 10000);
    const h = await page.$eval(`${L} .items-row`, (e) => Math.round(e.getBoundingClientRect().height));
    check('list: slideshow images as 32 px rows with thumbnail, name and size', !!r0 && h === 32, JSON.stringify({ h, r: await rows() }));
    // Survol : actions à la place du détail.
    const withImg = `${L} .items-row:has(.items-thumb img)`;
    await page.locator(withImg).first().hover(); await w(150);
    const hover = await page.$eval(withImg, (e) => ({ meta: getComputedStyle(e.querySelector('.items-target')).display, acts: getComputedStyle(e.querySelector('.items-actions')).display }));
    check('list: on hover, Duplicate and Remove replace the size', hover.meta === 'none' && hover.acts === 'flex', JSON.stringify(hover));
    await shot('list-slideshow');
    // Clic droit.
    await page.locator(withImg).first().click({ button: 'right' }); await w(300);
    const menu = await page.$$eval('[role="menu"] [role="menuitem"], .ctx [role="menuitem"]', (l) => l.map((e) => e.textContent.trim()));
    const outlined = await page.$eval(withImg, (e) => e.classList.contains('is-menu')).catch(() => false);
    await shot('list-menu');
    check('list: right-click menu (Rename, Replace image, Crop, Duplicate, Select on the page, Remove), targeted row outlined',
      ['Rename', 'Replace image', 'Crop image', 'Duplicate', 'Select on the page', 'Remove'].every((k) => menu.some((m) => m.startsWith(k))) && outlined, menu.join(' | '));
    await page.keyboard.press('Escape'); await w(200);
    // F2 : renommer sur place.
    await page.locator(`${L} .items-row`).nth(0).focus();
    await page.keyboard.press('F2');
    await page.waitForSelector(`${L} .items-rename`);
    await page.fill(`${L} .items-rename`, 'Open space'); await page.press(`${L} .items-rename`, 'Enter');
    const renamed = await until(async () => (await doc()).includes('Open space') && (await rows())[0].name === 'Open space');
    check('list: F2 renames the row in place (layer name)', renamed);
    // Dupliquer, puis Suppr retire.
    const n0 = (await rows()).length;
    await page.locator(`${L} .items-row`).nth(0).hover();
    await page.click(`${L} .items-row >> nth=0 >> [data-action="items-duplicate"]`);
    const dup = await until(async () => (await rows()).length === n0 + 1);
    await page.locator(`${L} .items-row`).nth(1).focus();
    await page.keyboard.press('Delete');
    const del = await until(async () => (await rows()).length === n0);
    check('list: Duplicate adds a row, Delete key removes it', dup && del, `${n0}`);
  }
  // ---------------------------------------------------------------- liste unique : liens
  {
    await selectLayer(/^Heading 1/);
    await insert('insert-navbar', 'navigation');
    await selectLayer(/^Navigation/);
    await tab('styles');
    const L = `${STY} .items-list[data-list="items-links"]`;
    await page.waitForSelector(`${L} .items-row`);
    const mono = await page.$eval(`${L} .items-target`, (e) => getComputedStyle(e).fontFamily);
    await page.locator(`${L} .items-row`).nth(1).locator('.items-target').dblclick();
    await page.fill(`${L} .items-meta-edit`, '/studio/'); await page.press(`${L} .items-meta-edit`, 'Enter');
    const href = await until(async () => (await doc()).includes('"/studio/"') && (await page.$$eval(`${L} .items-target`, (l) => l.map((e) => e.textContent.trim()))).includes('/studio/'));
    await shot('list-links');
    check('list: link address in monospace, changed in place with a double-click', /mono/i.test(mono) && href, mono);
  }
  // ---------------------------------------------------------------- Template code
  {
    await page.click('.panels-menu summary'); await w(300);
    const items = await page.$$eval('.panels-pop > *', (l) => l.map((e) => (e.className.includes('menu-section') ? '§' : '') + e.textContent.trim()));
    const adv = items.indexOf('§Advanced');
    const tc = items.findIndex((t) => t.startsWith('Template code'));
    await shot('panels-advanced');
    check('panels menu: "Template code" (formerly Variables) in an Advanced section, after the other panels',
      adv > 0 && tc > adv && !items.some((t) => /^Variables/.test(t)), items.join(' | '));
    await page.click('.panels-menu summary'); await w(200);
  }
  // ---------------------------------------------------------------- courbe
  {
    await selectLayer(/^Heading 1/);
    await tab('interactions');
    const P = '.dock-panel[data-panel="interactions"] [data-family="appear"]';
    if (await page.$(`${P} .anim-add`)) { await page.click(`${P} .anim-add`); await w(700); }
    // Toutes les apparitions du site (le modèle en pose sur d'autres éléments) : celle réglée ici s'y trouve.
    const appear = async () => [...(await doc()).matchAll(/data-revel-appear","value":"([^"]*)"/g)].map((m) => m[1]).join(' | ');
    await page.click(`${P} [data-action="curve"]`); await w(250);
    const presets = await page.$$eval(`${P} .curve-preset`, (l) => l.map((e) => e.dataset.preset));
    await page.click(`${P} .curve-preset[data-preset="ease-out"]`);
    const eo = await until(async () => /ease=ease-out/.test(await appear()));
    await shot('curve-ease');
    check('curve: ready-made curves listed (Smooth, Ease out, Ease in out, Ease in, Bounce, Linear), one picked',
      presets.join(',') === 'smooth,ease-out,ease,ease-in,bounce,linear' && eo, presets.join(','));
    // Courbe libre : quatre nombres.
    const nums = page.locator(`${P} .curve-nums .nbox-input`);
    for (const [i, v] of [[0, '0.3'], [1, '0'], [2, '0.1'], [3, '1']]) { await nums.nth(i).fill(v); await nums.nth(i).press('Enter'); await w(250); }
    const bz = await until(async () => /ease=cubic-bezier\(0\.3,0,0\.1,1\)/.test(await appear()));
    const label = await page.$eval(`${P} .curve-name`, (e) => e.textContent.trim());
    check('curve: custom curve from the four numbers (cubic-bezier written, named Custom)', bz && label === 'Custom', `${await appear()} · ${label}`);
    // Ressort.
    await page.click(`${P} .curve-pop [data-curve="spring"]`);
    const sp = await until(async () => /ease=spring\(0\.6,25\)/.test(await appear()));
    // Rangée « Duration » retirée une fois le ressort pris (laisser l'interface se redessiner).
    const durHidden = await until(async () => !(await page.$(`${P} .style-row [title*="Duration"], ${P} .style-label-text:text-is("Duration")`).catch(() => null)));
    const bounce = page.locator(`${P} [data-spring="bounce"] .nbox-input`);
    await bounce.fill('40'); await bounce.press('Enter');
    const sp2 = await until(async () => /ease=spring\(0\.6,40\)/.test(await appear()));
    const sum = await page.$eval(`${P} .curve-sum`, (e) => e.textContent.trim());
    await shot('curve-spring');
    check('curve: spring with time and bounce (spring(0.6,40) written, summary on the button, Duration row hidden)', sp && sp2 && durHidden && sum === "0.6 s · 40 %", `${!!sp} ${!!sp2} ${durHidden} · ${await appear()} · ${sum}`);
    await page.keyboard.press('Escape'); await w(200);
    const closed = !(await page.$(`${P} .curve-pop`));
    check('curve: Escape closes the window', closed);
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
