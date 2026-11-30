#!/usr/bin/env node
// Essais de bout en bout du lot B de l'audit 1.0 (D-210), interface en anglais : nom, description,
// adresse et langue saisis une fois dans Paramètres › Général et repris (informations du site,
// référencement), code du site sous Général, liens du menu modifiés dans Styles comme dans
// Paramètres › Navigation, filtre unique d'une liste avec « Is / Contains », types avancés des
// champs CMS sous « Advanced », plis (onglets, curseur et pointeur).
// Site neuf du modèle Vitrine (ADRESSE_PONT) et du modèle Blog (ADRESSE_PONT_BLOG).
//
// Usage : node tools/audit-b-e2e.mjs ADRESSE_INTERFACE ADRESSE_PONT ADRESSE_PONT_BLOG [DOSSIER_CAPTURES]

import { createRequire } from 'node:module';
import fs from 'node:fs';

const { chromium } = createRequire(import.meta.url)('playwright');
let [ui, bridge, blog, shots] = process.argv.slice(2);
if (!ui || !bridge || !blog) {
  console.error('usage : audit-b-e2e.mjs ADRESSE_INTERFACE ADRESSE_PONT ADRESSE_PONT_BLOG [DOSSIER_CAPTURES]');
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
  const url = () => `${ui.replace(/\/$/, '')}/#lang=en&theme=dark&simple=1&bridge=${encodeURIComponent(bridge)}`;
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
  const settings = async (section) => {
    await page.locator('.view-tab', { hasText: /^Settings$/ }).first().click(); await w(800);
    await page.click(`.settings-nav-item[data-section="${section}"]`); await w(900);
  };
  const editor = async () => { await page.locator('.view-tab', { hasText: /^Editor$/ }).first().click(); await w(900); };

  // ---------------------------------------------------------------- Général : saisi une fois (§ 5)
  {
    // Informations du site qui reprennent le nom et la description (comme un site importé).
    for (const [k, v] of [['title', 'Atelier'], ['description', 'Old text'], ['phone', '01 23 45 67 89']]) {
      const r = await invoke('edit_apply', { command: { cmd: 'set_global', path: ['site', k], value: v } });
      if (r && r.error) throw new Error('set_global: ' + JSON.stringify(r));
    }
    await open();
    await settings('settings-general');
    const parts = await page.$$eval('.settings-nav-part', (l) => l.map((e) => e.dataset.part));
    check('general: parts General, Site information, SEO, Forms, Code (Code moved from Publish)', ['general', 'site-info', 'seo', 'forms', 'code'].every((p) => parts.includes(p)), parts.join(','));
    const desc = await page.$('textarea#site-description');
    await page.fill('#site-description', 'A small design studio');
    await page.locator('#site-description').dispatchEvent('change'); await w(900);
    let s = await site();
    check('general: one Description field, written to the site information and to SEO', !!desc && s.data?.site?.description === 'A small design studio' && s.settings.seo?.description === 'A small design studio', `${s.data?.site?.description} · ${s.settings.seo?.description}`);
    await page.fill('#site-name', 'Atelier Nord');
    await page.locator('#site-name').dispatchEvent('change'); await w(900);
    s = await site();
    check('general: the name follows into the site information; no SEO title created', s.name === 'Atelier Nord' && s.data?.site?.title === 'Atelier Nord' && !s.settings.seo?.site_title && s.data?.site?.phone === '01 23 45 67 89', `${s.name} · ${s.data?.site?.title} · ${s.settings.seo?.site_title}`);
    await page.click('.settings-nav-part[data-part="site-info"]'); await w(900);
    const linked = await page.$$eval('.siteinfo-linked input', (l) => l.map((e) => [e.value, e.readOnly]));
    await shot('siteinfo-linked');
    check('site information: name and description shown read-only, linked to General', linked.some(([v, r]) => v === 'Atelier Nord' && r) && linked.some(([v, r]) => v === 'A small design studio' && r), JSON.stringify(linked));
    await page.locator('.siteinfo-linked [data-action="siteinfo-general"]').first().click(); await w(900);
    const focused = await page.evaluate(() => document.activeElement?.id || '');
    check('site information: the link button leads to the General field', ['site-name', 'site-description'].includes(focused), focused);
    await page.click('.settings-nav-part[data-part="seo"]'); await w(900);
    const sw = page.locator('[data-role="seo-site-title"]');
    const off = !(await sw.isChecked());
    const noDesc = !(await page.$('[data-section="seo"] textarea, .settings-card [data-field="seo-description"]'));
    await shot('seo-switch');
    await sw.click({ force: true }); await w(900);
    s = await site();
    check('SEO: "Show the site name in titles" off by default, on → site name used; no second description field', off && noDesc && s.settings.seo?.site_title === 'Atelier Nord', `${s.settings.seo?.site_title}`);
    await sw.click({ force: true }); await w(900);
    s = await site();
    check('SEO: switch off again → no site title', !s.settings.seo?.site_title, `${s.settings.seo?.site_title}`);
    await page.click('.settings-nav-part[data-part="general"]'); await w(600);
    await shot('general-description');
    await editor();
  }
  // ---------------------------------------------------------------- liens du menu dans Styles (§ 5)
  {
    // Menu principal du modèle : liste « Main » de la barre de navigation (composant de l'en-tête).
    await tab('layers');
    await page.locator('.layers-tree .layer', { hasText: 'Header' }).first().dblclick(); await w(2500);
    await selectLayer(/^List · Main/);
    await tab('styles');
    const create = await page.$(`${STY} [data-menu="create"] input`);
    if (create) {
      await page.fill(`${STY} [data-menu="create"] input`, 'main');
      await page.click(`${STY} [data-menu="create"] button`); await w(1200);
    }
    const L = `${STY} [data-menu-links]`;
    const before = await page.$$eval(`${L} .items-row`, (l) => l.length);
    // Liste d'éléments unique (D-211) : lien ajouté, son nom saisi aussitôt, adresse au double-clic.
    await page.click(`${L} [data-action="menus-add"]`);
    await page.waitForSelector(`${L} .items-rename`);
    const n = await page.$$eval(`${L} .items-row`, (l) => l.length);
    await page.fill(`${L} .items-rename`, 'Journal'); await page.press(`${L} .items-rename`, 'Enter');
    await until(async () => JSON.stringify((await site()).data?.site?.menus || {}).includes('Journal'));
    await until(() => page.$eval(`${L} .items-row:last-of-type .items-name`, (e) => e.textContent.trim() === 'Journal').catch(() => false));
    await page.locator(`${L} .items-row`).last().locator('.items-target').dblclick();
    await page.fill(`${L} .items-meta-edit`, '/journal/'); await page.press(`${L} .items-meta-edit`, 'Enter');
    await until(async () => JSON.stringify((await site()).data?.site?.menus || {}).includes('/journal/'));
    await w(600);
    await shot('menu-links-styles');
    const s = await site();
    const menus = s.data?.site?.menus || {};
    const flat = JSON.stringify(menus);
    check('menu links: edited in Styles (add, label, address), written to the site menu', n === before + 1 && flat.includes('Journal') && flat.includes('/journal/'), `${before}→${n} · ${JSON.stringify((menus.main || []).at(-1))}`);
    await settings('settings-navigation');
    const there = await page.$$eval('[data-list="menu-links"] .items-name', (l) => l.map((e) => e.textContent.trim()));
    check('menu links: the same link in Settings › Navigation', there.includes('Journal'), there.join(','));
    await open();
  }
  // ---------------------------------------------------------------- plis (§ 7)
  {
    await selectLayer(/^Text/);
    await tab('styles');
    const fold = `${STY} .style-fold[data-fold="styles-fold-pointer"]`;
    await page.$eval(fold, (e) => { e.closest('details').open = true; e.scrollIntoView(); }); await w(300);
    const count = (await page.textContent(`${fold} .style-fold-count`).catch(() => '')).trim();
    const hidden = !(await page.$(`${STY} .style-row[data-prop="cursor"]`));
    await page.click(fold); await w(300);
    const shown = !!(await page.$(`${STY} .style-row[data-prop="cursor"]`));
    await page.click(fold); await w(300);
    check('styles › effects: cursor, pointer events and isolation folded (3)', count === '3' && hidden && shown, `${count} ${hidden} ${shown}`);
    await selectLayer(/^Heading/);
    await tab('insert');
    await page.fill('.insert-search-input', 'tabs'); await w(300);
    await page.dblclick('.insert-item[data-item="insert-tabs"]'); await w(1500);
    await page.fill('.insert-search-input', ''); await w(200);
    await tab('styles');
    const tf = await until(() => page.$(`${STY} .style-fold[data-fold="tabs-more"]`));
    const closed = tf && (await tf.getAttribute('aria-expanded')) !== 'true';
    const order = await page.evaluate((sty) => {
      const f = document.querySelector(`${sty} .style-fold[data-fold="tabs-more"]`);
      const list = document.querySelector(`${sty} .items-list[data-list="items-tabs"]`);
      return !!(f && list && (list.compareDocumentPosition(f) & Node.DOCUMENT_POSITION_FOLLOWING));
    }, STY);
    await shot('tabs-fold');
    check('tabs: the list of tabs first, hover, keys and sound folded', !!tf && closed && order, `${!!tf} ${closed} ${order}`);
    await page.click('.editor-toolbar .btn-undo'); await w(600);
  }

  // ---------------------------------------------------------------- site Blog : liste et CMS
  bridge = blog;
  await open();
  {
    let name = '';
    try { name = await selectLayer(/list/i); } catch { /* aucune liste */ }
    await tab('styles');
    const selects = await page.$$(`${STY} select[data-list="filter"]`);
    const noOld = !(await page.$(`${STY} [data-list="contains"]`));
    const opts = await page.$$eval(`${STY} select[data-list="filter"] option`, (l) => l.map((o) => o.value).filter(Boolean));
    check('list: one Filter field (no separate "contains" filter)', selects.length === 1 && noOld && opts.length > 0, `${name} · ${opts.join(',')}`);
    const field = opts.includes('tags') ? 'tags' : opts[0];
    const p0 = JSON.stringify((await site()).pages);
    await page.selectOption(`${STY} select[data-list="filter"]`, field); await w(1200);
    const seg = await until(() => page.$(`${STY} [data-list="filter-op"]`));
    const isOn = await page.$eval(`${STY} [data-list="filter-op"] .is-on`, (e) => e.textContent.trim()).catch(() => '');
    await page.click(`${STY} [data-list="filter-op"] button:nth-child(2)`); await w(1200);
    const nowOn = await page.$eval(`${STY} [data-list="filter-op"] .is-on`, (e) => e.textContent.trim()).catch(() => '');
    const kept = await page.$eval(`${STY} select[data-list="filter"]`, (e) => e.value);
    const p1 = JSON.stringify((await site()).pages);
    await shot('list-filter');
    check('list: field, then Is / Contains on the same filter (field kept when switching)', !!seg && isOn === 'Is' && nowOn === 'Contains' && kept === field && p1 !== p0, `${field} · ${isOn} → ${nowOn} · kept ${kept} · changed ${p1 !== p0}`);
    await page.selectOption(`${STY} select[data-list="filter"]`, ''); await w(1000);
    const gone = !(await page.$(`${STY} [data-list="filter-op"]`));
    check('list: "All" removes the filter and the operator', gone);
  }
  {
    await page.locator('.view-tab', { hasText: /^CMS$/ }).first().click(); await w(1200);
    await page.click('.cms-fields-btn'); await w(600);
    await page.click('.new-field > .btn--primary'); await w(400);
    const first = await page.$$eval('.new-field-menu [data-type]', (l) => l.map((e) => e.dataset.type));
    const adv = (await page.textContent('[data-action="cms-types-more"]')).trim();
    await shot('cms-types');
    await page.click('[data-action="cms-types-more"]'); await w(300);
    const all = await page.$$eval('.new-field-menu [data-type]', (l) => l.map((e) => e.dataset.type));
    const still = await page.$('.new-field-menu');
    await shot('cms-types-advanced');
    check('CMS: Code, Field group and Blocks under "Advanced" in the new field menu', !first.some((t) => ['code', 'object', 'block'].includes(t)) && first.includes('string') && adv === 'Advanced' && ['code', 'object', 'block'].every((t) => all.includes(t)) && !!still, `${first.join(',')} | ${all.join(',')}`);
    await page.keyboard.press('Escape'); await w(200);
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
