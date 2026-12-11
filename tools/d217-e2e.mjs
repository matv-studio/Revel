#!/usr/bin/env node
// Essais de bout en bout de D-217, interface en anglais, sur un site neuf du modèle Eyecandy relié
// par `revel canvas-serve --bridge` : Ticker en un seul menu (éléments, séparateur posé par
// l'outil), Clock (année seule, fuseau), Horizontal scroll, Drag zone (réglages hérités par les
// éléments), repère des utilisations de composant, texte et icône d'un bouton qui ouvre une
// surimpression, texte « copié », aperçus Google et lien partagé (réglages de la page et
// Paramètres › SEO), onglets de ressources séparés dans les paramètres de Revel, suppression
// définitive d'un site sans corbeille (simulée).
//
// Usage : node tools/d217-e2e.mjs ADRESSE_INTERFACE ADRESSE_PONT [DOSSIER_CAPTURES]

import { createRequire } from 'node:module';
import fs from 'node:fs';

const { chromium } = createRequire(import.meta.url)('playwright');
const [ui, bridge, shots] = process.argv.slice(2);
if (!ui || !bridge) {
  console.error('usage : d217-e2e.mjs ADRESSE_INTERFACE ADRESSE_PONT [DOSSIER_CAPTURES]');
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
// Nœud du document par une condition sur ses attributs (parcours de tout l'arbre des pages).
const findNode = (doc, test) => {
  let hit = null;
  const walk = (n) => {
    if (hit || !n || typeof n !== 'object') return;
    if (Array.isArray(n)) { n.forEach(walk); return; }
    if (Array.isArray(n.attrs) && test(n)) { hit = n; return; }
    Object.values(n).forEach(walk);
  };
  walk(doc);
  return hit;
};
const attr = (n, name) => n?.attrs?.find((a) => a.name === name)?.value;

const browser = await chromium.launch();
let page = null;
try {
  page = await browser.newPage({ viewport: { width: 1440, height: 1000 } });
  const errors = [];
  page.on('pageerror', (e) => errors.push(`${e.message} (after check ${results.length})`));
  page.on('console', (m) => { if (m.type() === 'error' && /panicked/.test(m.text())) errors.push(m.text().slice(0, 300)); });
  await page.addInitScript(mock);
  const url = `${ui.replace(/\/$/, '')}/#lang=en&theme=${process.env.REVEL_THEME || 'dark'}&simple=1&bridge=${encodeURIComponent(bridge)}`;
  const w = (ms = 350) => page.waitForTimeout(ms);
  const shot = async (n) => { if (shots) await page.screenshot({ path: `${shots}/${n}.png` }); };
  const STY = '.dock-panel[data-panel="styles"]';
  const tab = async (id) => { await page.click(`.dock-tab[data-panel="${id}"]`); await w(250); };
  const rows = () => page.$$eval('.layers-tree .layer', (l) => l.map((e) => [
    (e.querySelector('.layer-label')?.textContent || '').trim(),
    (e.querySelector('.layer-preview')?.textContent || '').trim(),
  ]));
  const frame = () => page.frames().find((f) => f.url().includes('rv='));
  // Calque choisi d'après son nom (et son aperçu) ; les dossiers sont ouverts au besoin.
  const selectLayer = async (re, preview = null, nth = 0) => {
    await tab('layers');
    let list = await rows();
    const find = () => list.map((r, i) => [r, i]).filter(([r]) => re.test(r[0]) && (!preview || preview.test(r[1])));
    if (!find().length) {
      await page.keyboard.press('Escape');
      const exp = page.locator('.layers-panel .icon-btn[data-action="expand-all"], .layers .panel-foot .icon-btn').first();
      if (await exp.count()) { await exp.click(); await w(500); }
      list = await rows();
    }
    const hits = find();
    if (!hits[nth]) throw new Error(`no layer ${re} ${preview || ''} among ${list.map((r) => r.join(' · ')).slice(0, 80).join(' | ')}`);
    await page.locator('.layers-tree .layer').nth(hits[nth][1]).locator('.layer-label').click(); await w(700);
    return hits[nth][0];
  };
  // Élément du canevas choisi en cliquant dessus (sélecteur dans la page du canevas).
  const selectInCanvas = async (sel, position = { x: 4, y: 4 }) => {
    const f = frame();
    await f.$eval(sel, (e) => e.scrollIntoView({ block: 'center' }));
    await w(400);
    await f.click(sel, { force: true, position }); await w(700);
  };
  const open = async (extra = '') => {
    await page.goto('about:blank');
    await page.goto(url + extra);
    await page.click('.site-open');
    await page.waitForSelector('iframe.canvas-frame');
    await until(() => frame()?.evaluate(() => document.readyState === 'complete' && !!document.querySelector('[data-rv]')), 20000);
    await w(900);
    const later = page.locator('.dialog .btn', { hasText: /^Not now$/ });
    if (await later.count()) { await later.first().click(); await w(300); }
  };
  await open();
  const doc0 = JSON.stringify(await site());

  // ---------------------------------------------------------------- Ticker en un seul menu
  {
    const all = await rows();
    const tickers = all.filter((r) => r[0] === 'Ticker');
    check('ticker: layer named "Ticker", preview of its texts', tickers.length >= 1 && /Appear, Hover/.test(tickers[0][1]), all.filter((r) => /Ticker/.test(r[0])).map((r) => r.join(' · ')).join(' | '));
    await selectLayer(/^Ticker$/, /Appear/);
    await tab('styles');
    const box = `${STY} .ticker-settings`;
    await page.waitForSelector(box);
    const items = await page.$$eval(`${STY} .items-list .items-row`, (l) => l.map((e) => (e.querySelector('.items-name')?.textContent || '').trim()));
    const sepKind = await page.$eval(`${box} [data-setting="separator"] .is-on`, (e) => e.textContent.trim()).catch(() => '');
    const sepText = await page.$eval(`${box} .ticker-sep-input`, (e) => e.value).catch(() => '');
    const noText = !(await page.$(`${STY} .text-field, ${STY} [data-setting="text"]`));
    await shot('ticker');
    check('ticker: one menu, six text items, separator "Text ✺" set by the tool', items.length === 6 && items[0] === 'Appear' && sepKind === 'Text' && sepText === '✺', `${items.join(',')} · ${sepKind} ${sepText}`);
    check('ticker: no Text field on the container', noText);
    await page.click(`${STY} [data-action="ticker-add-text"]`); await w(900);
    const d = await site();
    const tk = findNode(d, (n) => /^ticker speed=70/.test(attr(n, 'data-revel-loop') || ''));
    const kids = (tk?.children || []).filter((k) => k.attrs);
    const last = kids[kids.length - 1];
    check('ticker: an added text goes before the separator, which stays last', kids.length === 8 && attr(last, 'data-revel-part') === 'separator', `${kids.length} children`);
    const f = frame();
    const shown = await until(() => f.evaluate(() => {
      const t = document.querySelector('[data-revel-loop^="ticker speed=70"]');
      return t && t.querySelectorAll('[data-revel-part="separator"]').length >= 7;
    }), 4000);
    check('ticker: the canvas repeats the separator after each item', !!shown);
    await page.keyboard.press('Control+z'); await w(900);
  }

  // ---------------------------------------------------------------- Clock
  {
    await selectInCanvas('[data-revel-clock*="tz=Europe/Paris"]');
    await tab('styles');
    await page.waitForSelector(`${STY} [data-role="clock"]`);
    const kinds = await page.$$eval(`${STY} [data-role="clock"] [data-kind]`, (l) => l.map((e) => e.dataset.kind));
    const now = (await page.textContent(`${STY} .clock-now`)).trim();
    const zone = await page.$eval(`${STY} [data-role="clock"]`, (e) => [...e.querySelectorAll('select')].map((s) => s.value).join('|'));
    await shot('clock');
    check('clock: Time, Date, Both, Year; current value shown; Paris time zone', JSON.stringify(kinds) === '["time","date","both","yearonly"]' && /\d{1,2}:\d{2}/.test(now) && /Europe\/Paris/.test(zone), `${kinds.join(',')} · ${now} · ${zone}`);
  }

  // ---------------------------------------------------------------- Horizontal scroll
  {
    await selectInCanvas('[data-revel-hscroll]');
    await tab('styles');
    await page.waitForSelector(`${STY} [data-role="hscroll"]`);
    const opts = await page.$$eval(`${STY} [data-role="hscroll"] [data-opt]`, (l) => l.map((e) => e.dataset.opt));
    await shot('hscroll');
    check('horizontal scroll: one layer with its settings (direction, length, pinned, smoothing, snap, progress, phones)', ['hscroll-dir', 'hscroll-len', 'hscroll-top', 'hscroll-smooth', 'hscroll-snap', 'hscroll-progress', 'hscroll-phone'].every((k) => opts.includes(k)), opts.join(','));
    await tab('insert');
    const inInsert = !!(await page.$('.insert-item[data-item="insert-hscroll"]')) && !!(await page.$('.insert-item[data-item="insert-dragzone"]'));
    check('insert: Horizontal scroll and Drag zone in Interactive', inInsert);
  }

  // ---------------------------------------------------------------- Drag zone
  {
    await selectInCanvas('[data-revel-dragzone]', { x: 24, y: 30 });
    await tab('styles');
    await page.waitForSelector(`${STY} [data-role="dragzone"]`);
    const n = await page.$$eval(`${STY} [data-role="dragzone"] .items-row`, (l) => l.length);
    await shot('dragzone');
    check('drag zone: its items listed (eight stickers)', n === 8, `${n}`);
    // Élément de la zone : réglages hérités (orange), le sien changé sur lui.
    const f = frame();
    await f.$eval('[data-revel-dragzone] > :first-child', (e) => e.scrollIntoView({ block: 'center' }));
    await f.click('[data-revel-dragzone] > :first-child', { force: true }); await w(800);
    await tab('interactions');
    const inherited = await until(() => page.$$eval('.is-inherited', (l) => l.length));
    await shot('dragzone-item');
    check('drag zone: an item shows the zone settings as inherited', inherited > 0, `${inherited}`);
  }

  // ---------------------------------------------------------------- Repère des composants
  {
    const all = await rows();
    const heads = all.filter((r) => r[0] === 'Room heading');
    check('component: each Room heading shows its label in Layers', heads.length >= 5 && heads.some((r) => /Motion is a/.test(r[1])) && heads.some((r) => /Four/.test(r[1])), heads.map((r) => r[1]).join(' | '));
    const shows = all.filter((r) => r[0] === 'Showing');
    check('component: Showing instances labelled by their piece', shows.length === 5 && shows.some((r) => /SWARM/.test(r[1])), shows.map((r) => r[1]).join(' | '));
    await selectLayer(/^Room heading$/, /Four/);
    await tab('styles');
    const ph = await page.$eval(`${STY} .instance-label input`, (e) => e.placeholder).catch(() => '');
    await shot('component-label');
    check('component: Label field, placeholder from the chosen variables', /Four/.test(ph) && /moments/.test(ph), ph);
  }

  // ---------------------------------------------------------------- Bouton du menu, bouton « copier »
  {
    await selectLayer(/^Menu button$/);
    await tab('interactions');
    const txt = await until(() => page.$eval('.act-look input[data-opt="open-text"]', (e) => e.value));
    const tiles = await page.$$eval('.act-look .act-icon-tile', (l) => l.length);
    await shot('open-look');
    check('menu button: Text when open "Close", icon when open (menu → close)', txt === 'Close' && tiles === 2, `${txt} · ${tiles}`);
    await selectInCanvas('[data-revel-copied]', { x: 16, y: 26 });
    await tab('interactions');
    const copied = await until(() => page.$eval('.act-look input[data-opt="copied"]', (e) => e.value));
    await shot('copied');
    check('copy button: Copied text "Link copied"', copied === 'Link copied', copied);
  }

  // ---------------------------------------------------------------- Référencement : aperçus
  {
    await tab('pages');
    await page.hover('.pages .page-row[data-url="/"]');
    await page.click('.pages .page-row[data-url="/"] .row-action');
    await page.waitForSelector('.page-settings .seo-google');
    const g = await page.$eval('.page-settings .seo-google', (e) => [e.querySelector('.seo-g-name')?.textContent, e.querySelector('.seo-g-title')?.textContent, e.querySelector('.seo-g-desc')?.textContent]);
    const lens = await page.$$eval('.page-settings .seo-len', (l) => l.map((e) => e.textContent.trim()));
    await page.locator('.page-settings .seo-which button').nth(1).click(); await w(300);
    const og = !!(await page.$('.page-settings .seo-og'));
    await shot('seo-page');
    check('page settings: Google preview (site name, title, description), lengths, shared link', /Eyecandy/.test(g[0] || '') && /Eyecandy/.test(g[1] || '') && /study in motion/.test(g[2] || '') && lens.length === 2 && og, `${g.join(' / ')} · ${lens.join(' ')}`);
    await page.keyboard.press('Escape'); await w(400);
    await page.locator('.view-tab', { hasText: /^Settings$/ }).first().click(); await w(900);
    await page.click('.settings-nav-part[data-part="seo"]'); await w(900);
    await page.$eval('.seo-preview-section', (e) => e.scrollIntoView({ block: 'start' })); await w(400);
    const both = !!(await page.$('.seo-preview-section .seo-google')) && !!(await page.$('.seo-preview-section .seo-og'));
    await shot('seo-settings');
    await page.click('[data-action="seo-edit-page"]');
    const back = await until(() => page.$('.page-settings'));
    check('settings › SEO: Google and shared-link previews side by side; "Edit in page settings" opens them', both && !!back);
    await page.keyboard.press('Escape'); await w(400);
  }

  // ---------------------------------------------------------------- Onglets de ressources séparés
  {
    await page.click('.site-menu-btn'); await w(250);
    await page.locator('.site-menu-pop .menu-item').filter({ hasText: /Revel settings/ }).first().click(); await w(900);
    const sw = '.app-settings .settings-individual-assets';
    await page.waitForSelector(sw, { state: 'attached' });
    const label = await page.$eval(sw, (e) => e.getAttribute('aria-label'));
    await page.$eval(sw, (e) => e.scrollIntoView({ block: 'center' }));
    await shot('separate-tabs');
    const before = await page.$eval(sw, (e) => e.checked);
    // Réglage allumé par défaut (D-221) : coupé ici, un seul onglet Ressources.
    await page.locator(sw).evaluate((e) => e.click()); await w(500);
    await open();
    const one = await page.$eval('.dock-tab[data-panel="assets"]', (e) => e.textContent.trim());
    const noComp = !(await page.$('.dock-col--left .dock-tab[data-panel="components"]'));
    check('Revel settings › Editor: "Separate asset tabs" on by default; off gives one Assets tab', label === 'Separate asset tabs' && before && one === 'Assets' && noComp, `${before} · ${one}`);
    // Rallumé depuis le menu des panneaux : Composants, Médias, Styles.
    await page.click('.panels-menu summary'); await w(300);
    await page.click('[data-role="individual-assets"] .switch'); await w(600);
    await page.keyboard.press('Escape'); await w(200);
    const tabs = await page.$$eval('.dock-col--left .dock-group:first-child .dock-tab', (l) => l.map((e) => [e.dataset.panel, e.textContent.trim()]));
    const media = tabs.find((t) => t[0] === 'assets')?.[1];
    await shot('separate-tabs-editor');
    check('separate tabs again from the panels menu: Components, Media, Styles', ['components', 'assets', 'site-styles'].every((p) => tabs.some((t) => t[0] === p)) && media === 'Media', tabs.map((t) => t.join(':')).join(', '));
  }

  // ---------------------------------------------------------------- Rien de laissé dans le site
  {
    const same = JSON.stringify(await site()) === doc0;
    check('site document unchanged after undo', same);
  }

  // ---------------------------------------------------------------- Suppression depuis le menu contextuel
  {
    // Le menu est détruit avant la confirmation : l'action ne doit pas dépendre de ses valeurs.
    await page.goto('about:blank');
    await page.goto(url);
    const card = page.locator('.site-card.site-open', { hasText: 'Maison Oka' });
    await card.click({ button: 'right' }); await w(300);
    await page.locator('.context-item', { hasText: /^Delete/ }).first().click();
    await page.waitForSelector('.dialog .btn--danger');
    await page.click('.dialog .btn--danger');
    const gone = await until(() => page.evaluate(() => ![...document.querySelectorAll('.site-card')].some((c) => c.textContent.includes('Maison Oka'))));
    check('delete: from the context menu, the site leaves the list after confirmation', !!gone);
  }

  // ---------------------------------------------------------------- Suppression sans corbeille (simulée)
  {
    await page.goto('about:blank');
    await page.goto(url + '&notrash=1');
    const card = page.locator('.site-card.site-open').nth(1);
    const name = (await card.locator('.site-name').textContent()).trim();
    await card.click({ button: 'right' }); await w(300);
    await page.locator('.context-item', { hasText: /^Delete/ }).first().click();
    await page.waitForSelector('.dialog .btn--danger');
    await page.click('.dialog .btn--danger'); await w(700);
    await page.waitForSelector('.dialog .dialog-extra');
    const title = (await page.textContent('.dialog h2')).trim();
    const tip = await page.getAttribute('.dialog h2', 'title');
    const buttons = await page.$$eval('.dialog .dialog-actions .btn', (l) => l.map((b) => b.textContent.trim()));
    await shot('delete-no-trash');
    check('delete: no trash → title, tooltip, Cancel / Show folder / Delete permanently', title.includes(name) && /can.t go to the trash/.test(title) && /no trash/.test(tip || '') && JSON.stringify(buttons) === '["Cancel","Show folder","Delete permanently"]', `${title} · ${buttons.join(', ')}`);
    await page.click('.dialog .btn--danger');
    const gone = await until(() => page.evaluate((n) => ![...document.querySelectorAll('.site-card')].some((c) => c.textContent.includes(n)), name));
    check('delete: deleted permanently after confirmation', !!gone);
  }

  check('no error in the page', errors.length === 0, errors.slice(0, 3).join(' | '));
} catch (e) {
  console.log('ÉCHEC exception', e.message.split('\n')[0]);
  if (page && shots) await page.screenshot({ path: `${shots}/exception.png` }).catch(() => {});
  results.push(false);
} finally {
  await browser.close();
}
const ok = results.filter(Boolean).length;
console.log(`${ok}/${results.length} essais réussis`);
process.exit(ok === results.length ? 0 : 1);
