#!/usr/bin/env node
// Essais de bout en bout de l'audit 1.0, § 8 (D-212), interface en anglais : défilement libre
// (propriétés départ → arrivée, suivi, lissage), zone du glisser (conteneur, section, page ; bord
// élastique ; retour au lâcher), surimpression dans les actions (au centre, à côté, fond,
// animation, fermeture), champs Couleur, Lien et Galerie du CMS (écrits sous une forme lue par
// Pages CMS, puis remplis dans un contenu). Sites neufs Vitrine (ADRESSE_PONT) et Blog
// (ADRESSE_PONT_BLOG, dossier DOSSIER_BLOG).
// Captures : REVEL_E2E_THEME=light|dark (sombre par défaut), REVEL_E2E_SCALE=1.25 (échelle d'affichage).
//
// Usage : node tools/audit-d-e2e.mjs ADRESSE_INTERFACE ADRESSE_PONT ADRESSE_PONT_BLOG DOSSIER_BLOG [DOSSIER_CAPTURES]

import { createRequire } from 'node:module';
import fs from 'node:fs';
import path from 'node:path';

const { chromium } = createRequire(import.meta.url)('playwright');
const [ui, showcase, blog, blogDir, shots] = process.argv.slice(2);
if (!ui || !showcase || !blog || !blogDir) {
  console.error('usage : audit-d-e2e.mjs ADRESSE_INTERFACE ADRESSE_PONT ADRESSE_PONT_BLOG DOSSIER_BLOG [DOSSIER_CAPTURES]');
  process.exit(2);
}
const mock = fs.readFileSync(new URL('../apps/revel-ui/dev/mock-tauri.js', import.meta.url), 'utf8');
if (shots) fs.mkdirSync(shots, { recursive: true });
const results = [];
const check = (name, ok, detail = '') => {
  results.push(!!ok);
  console.log(`${ok ? 'ok ' : 'ÉCHEC'} ${name}${detail ? ' — ' + detail : ''}`);
};
let bridge = showcase;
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
  page.on('console', (m) => { if (m.type() === 'error' && /panicked/.test(m.text())) errors.push(m.text().slice(0, 200)); });
  await page.addInitScript(mock);
  const url = () => `${ui.replace(/\/$/, '')}/#lang=en&theme=${process.env.REVEL_E2E_THEME || 'dark'}&simple=1&bridge=${encodeURIComponent(bridge)}`;
  const w = (ms = 350) => page.waitForTimeout(ms);
  const shot = async (n, el) => {
    if (!shots) return;
    if (el) { const b = await page.$(el); if (b) { await b.screenshot({ path: `${shots}/${n}.png` }); return; } }
    await page.screenshot({ path: `${shots}/${n}.png` });
  };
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
  const attr = async (name) => (JSON.stringify((await site()).pages).match(new RegExp(`"${name}","value":"([^"]*)"`)) || [])[1] || '';
  const IX = '.dock-panel[data-panel="interactions"]';

  await open();
  // ---------------------------------------------------------------- logo (D-213)
  {
    const mark = () => page.$eval('.topbar .logo', (b) => [...b.querySelectorAll('img')].filter((i) => getComputedStyle(i).display !== 'none').map((i) => [i.getAttribute('src'), i.naturalWidth]));
    const m0 = await until(async () => { const m = await mark(); return m.length === 1 && m[0][1] > 0 ? m : false; });
    await shot('logo-topbar', '.topbar-start');
    await page.click('.site-menu-btn'); await w(250);
    await page.locator('.site-menu-pop .menu-item').filter({ hasText: /Revel settings|Réglages de Revel/ }).first().click(); await w(800);
    const seg = '.app-settings [data-setting="logo"]';
    await page.waitForSelector(seg);
    const opts = await page.$$eval(`${seg} button`, (l) => l.map((b) => [b.dataset.logo, b.classList.contains('is-on'), b.querySelector('img')?.getBoundingClientRect().width]));
    await page.$eval(seg, (e) => e.scrollIntoView({ block: 'center' }));
    await shot('logo-setting', '.settings-card[data-section="general"]');
    await page.click(`${seg} button[data-logo="dark"]`); await w(400);
    const m1 = await mark();
    const attr = await page.evaluate(() => document.documentElement.getAttribute('data-logo'));
    await page.click(`${seg} button[data-logo="light"]`); await w(400);
    const m2 = await mark();
    check('logo: light version in the top bar by default; Settings › Logo (Light / Dark, 16 px thumbnails) switches it',
      m0 && /revel-clair/.test(m0[0][0]) && opts.map((o) => o[0]).join() === 'light,dark' && opts[0][1] && opts.every((o) => o[2] === 16)
        && /revel-sombre/.test(m1[0]?.[0]) && attr === 'dark' && /revel-clair/.test(m2[0]?.[0]),
      JSON.stringify({ m0, opts, m1, attr, m2 }));
    await open();
  }
  // ---------------------------------------------------------------- défilement libre
  {
    await selectLayer(/^Heading 1/);
    await tab('interactions');
    const P = `${IX} [data-family="scroll"]`;
    if (await page.$(`${P} .anim-add`)) { await page.click(`${P} .anim-add`); await w(700); }
    await page.click(`${P} .anim-tile[data-preset="custom"]`); await w(700);
    const v0 = await until(async () => { const v = await attr('data-revel-scroll'); return /^custom /.test(v) ? v : false; });
    const rows = await page.$$eval(`${P} .scroll-kf`, (l) => l.map((e) => e.dataset.prop));
    check('scroll: "Custom" starts from opacity 0 → 100 and Y 60 → 0', v0 === 'custom opacity=0:100 y=60:0' && rows.join() === 'opacity,y', `${v0} · ${rows}`);
    await page.fill(`${P} .scroll-kf[data-prop="y"] [data-end="from"]`, '120'); await page.press(`${P} .scroll-kf[data-prop="y"] [data-end="from"]`, 'Enter');
    const v1 = await until(async () => (await attr('data-revel-scroll')).includes('y=120:0'));
    await page.click(`${P} [data-action="scroll-prop-add"]`); await w(300);
    const offered = await page.$$eval('[role="menu"] [role="menuitem"]', (l) => l.map((e) => e.textContent.trim()));
    await page.locator('[role="menu"] [role="menuitem"]', { hasText: /^Scale/ }).first().click(); await w(600);
    const added = await page.$$eval(`${P} .scroll-kf`, (l) => l.map((e) => e.dataset.prop));
    await page.click(`${P} .scroll-kf[data-prop="opacity"] [data-action="scroll-prop-remove"]`); await w(500);
    const v2 = await attr('data-revel-scroll');
    check('scroll: value edited, property added from the menu of missing ones, property removed', v1 && added.length === 3 && offered.length === 4 && !offered.some((o) => /^Opacity/.test(o)) && !v2.includes('opacity') && v2.includes('y=120:0'), `${offered} · ${added} · ${v2}`);
    await page.click(`${P} [data-follow="page"]`); await w(500);
    const v3 = await attr('data-revel-scroll');
    const edges = await page.$(`${P} [data-scroll="start"]`);
    await page.fill(`${P} [data-scroll="smooth"] .nbox-input`, '0.4'); await page.press(`${P} [data-scroll="smooth"] .nbox-input`, 'Enter');
    const v4 = await until(async () => { const v = await attr('data-revel-scroll'); return v.includes('smooth=0.4') ? v : false; });
    await page.$eval(P, (e) => e.scrollIntoView());
    await shot('scroll-custom', P);
    check('scroll: follow the page (start and end hidden), smoothing written', v3.includes('follow=page') && !edges && !!v4, `${v4}`);
    // Déplacement en % de la taille du calque (D-215) : « % » tapé, nombre seul qui garde l'unité,
    // « px » tapé qui la retire ; suffixe affiché et info-bulle.
    const Y = `${P} .scroll-kf[data-prop="y"]`;
    const setY = async (end, v) => { await page.fill(`${Y} [data-end="${end}"]`, v); await page.press(`${Y} [data-end="${end}"]`, 'Enter'); };
    await setY('to', '-75%');
    const p1 = await until(async () => { const v = await attr('data-revel-scroll'); return v.includes('y=120:-75%') ? v : false; });
    // Le document du pont change avant que l'interface ne se redessine : suffixe attendu.
    const suffix = (await until(async () => { const t = await page.$eval(`${Y} [data-end="to"] + .nbox-suffix`, (e) => e.textContent.trim()); return t === '%' ? t : false; }, 4000)) || 'px';
    const shown = await page.$eval(`${Y} [data-end="to"]`, (e) => e.value);
    const tip = await page.$eval(`${Y} [data-end="to"]`, (e) => e.getAttribute('title') || '');
    await setY('to', '-50');
    const p2 = await until(async () => { const v = await attr('data-revel-scroll'); return v.includes('y=120:-50%') ? v : false; });
    await setY('to', '30px');
    const p3 = await until(async () => { const v = await attr('data-revel-scroll'); return /y=120:30(\s|$)/.test(v) ? v : false; });
    check('scroll: X/Y in % of the layer ("%" typed, kept for a bare number, "px" removes it), suffix and tooltip',
      !!p1 && suffix === '%' && shown === '-75' && /%/.test(tip) && !!p2 && !!p3, JSON.stringify({ p1, suffix, shown, tip, p2, p3 }));
  }
  // ---------------------------------------------------------------- glisser
  {
    const P = `${IX} [data-family="drag"]`;
    await page.click(`${P} [data-drag="add"]`); await w(700);
    const elastic0 = !!(await page.$(`${P} [data-drag-row="elastic"]`));
    await page.selectOption(`${P} select[data-drag="bounds"]`, 'section'); await w(700);
    const d1 = await until(async () => { const v = await attr('data-revel-drag'); return v.includes('bounds=section') ? v : false; });
    await page.waitForSelector(`${P} [data-drag-row="elastic"]`);
    await page.fill(`${P} [data-drag="elastic"]`, '40'); await page.press(`${P} [data-drag="elastic"]`, 'Enter');
    const d2 = await until(async () => (await attr('data-revel-drag')).includes('elastic=40'));
    await page.click(`${P} label:has([data-drag="back"])`); await w(600);
    const d3 = await attr('data-revel-drag');
    await page.$eval(P, (e) => e.scrollIntoView());
    await shot('drag-zone', P);
    check('drag: zone (section), elastic edge shown only with a zone, back on release', !elastic0 && !!d1 && d2 && /\bback\b/.test(d3), d3);
    await page.selectOption(`${P} select[data-drag="bounds"]`, 'none'); await w(700);
    const d4 = await attr('data-revel-drag');
    check('drag: no zone removes the elastic edge too', !/bounds|elastic/.test(d4) && !(await page.$(`${P} [data-drag-row="elastic"]`)), d4);
    await page.click(`${P} [data-drag="remove"], ${P} .anim-head .icon-btn:not(.anim-add)`).catch(() => {}); await w(400);
  }
  // ---------------------------------------------------------------- surimpression
  {
    await selectLayer(/^Button|^Link/);
    await tab('interactions');
    const P = `${IX} [data-family="actions"]`;
    await page.click(`${P} .anim-add`); await w(700);
    const card = `${P} .act-card >> nth=-1`;
    const acts = await page.$$eval(`${P} .act-card:last-child select[aria-label="Action"] option`, (l) => l.map((o) => o.value)).catch(() => []);
    await page.locator(card).locator('select[aria-label="Action"]').selectOption('overlay'); await w(800);
    const o1 = await until(async () => { const v = await attr('data-revel-on'); return v.includes('overlay') ? v : false; });
    check('actions: "Open as overlay" and "Close the overlay" offered; overlay written centered, rise, outside + lock, black 55 %, aimed at the next element',
      acts.includes('overlay') && acts.includes('close') && /click overlay:center:rise:outside\+lock:000000@55 next/.test(o1), `${acts.join(',')} · ${o1}`);
    const settings = await page.locator(card).locator('.act-overlay').count();
    await page.locator(card).locator('.act-overlay').scrollIntoViewIfNeeded();
    await shot('overlay-center', `${P}`);
    await page.locator(card).locator('[data-place="next"]').click(); await w(700);
    const o2 = await attr('data-revel-on');
    check('overlay: "Next to it" keeps the animation, drops the backdrop and the scroll lock', settings === 1 && /overlay:next:rise:outside:none/.test(o2), o2);
    await page.locator(card).locator('select[data-overlay="anim"]').selectOption('scale'); await w(600);
    await page.locator(card).locator('label:has([data-overlay="ov-outside"])').click(); await w(600);
    const o3 = await attr('data-revel-on');
    check('overlay: animation and outside click changed', /overlay:next:scale:-:none/.test(o3), o3);
    // Fond : couleur saisie (rgba) écrite en hexadécimal et opacité.
    await page.locator(card).locator('[data-place="center"]').click(); await w(700);
    const hex = page.locator(card).locator('[data-overlay="backdrop"] .nbox-input');
    await hex.fill('rgba(20, 40, 60, 0.3)'); await hex.press('Enter'); await w(700);
    const o4 = await attr('data-revel-on');
    check('overlay: backdrop color and opacity written (14283c@30)', /overlay:center:scale:outside\+lock:14283c@30/.test(o4), o4);
    await page.locator(card).locator('.act-overlay').scrollIntoViewIfNeeded();
    await shot('overlay-settings', P);
    await page.locator(card).locator('select[aria-label="Action"]').selectOption('close'); await w(700);
    const o5 = await attr('data-revel-on');
    check('actions: "Close the overlay" written, overlay settings gone', /click close next/.test(o5) && (await page.locator(card).locator('.act-overlay').count()) === 0, o5);
    await page.click('.editor-toolbar .btn-undo'); await w(300);
  }

  // ---------------------------------------------------------------- CMS : Couleur, Lien, Galerie
  bridge = blog;
  await open();
  {
    await page.locator('.view-tab', { hasText: /^CMS$/ }).first().click(); await w(1200);
    const colName = (await page.locator('.cms-col').first().textContent()).trim();
    await page.locator('.cms-col').first().click(); await w(800);
    await page.click('.cms-fields-btn'); await w(600);
    const make = async (type, label) => {
      await page.click('.new-field > .btn--primary'); await w(300);
      if (!(await page.$(`.new-field-menu [data-type="${type}"]`))) { await page.click('[data-action="cms-types-more"]'); await w(200); }
      await page.click(`.new-field-menu [data-type="${type}"]`);
      await page.waitForSelector('.dialog input');
      await page.locator('.dialog input').fill(label); await page.keyboard.press('Enter'); await w(900);
    };
    await make('color', 'Accent');
    await make('link', 'Website');
    await make('gallery', 'Photos');
    const yml = () => fs.readFileSync(path.join(blogDir, '.pages.yml'), 'utf8');
    const y = await until(() => { const t = yml(); return /name: accent/.test(t) && /name: website/.test(t) && /name: photos/.test(t) ? t : false; });
    const block = (n) => { const t = y || ''; const i = t.indexOf(`name: ${n}`); return i < 0 ? '' : t.slice(i, i + 400).split(/\n\s{0,8}- name: (?!url|text|new_tab)/)[0]; };
    check('CMS: Color is a text field with a color pattern (Pages CMS reads it)', /type: string/.test(block('accent')) && /regex:/.test(block('accent')) && /0-9a-fA-F/.test(block('accent')), block('accent').slice(0, 200));
    check('CMS: Link is a group of URL, text and new tab', /type: object/.test(block('website')) && /name: url/.test(block('website')) && /name: new_tab/.test(block('website')) && /type: boolean/.test(block('website')), block('website').slice(0, 300));
    check('CMS: Gallery is a list of images', /type: image/.test(block('photos')) && /list: true/.test(block('photos')), block('photos').slice(0, 120));
    await shot('cms-fields-schema');
    // Type affiché : Couleur, Lien, Galerie (pas Text, Field group, Image).
    const icons = await page.$$eval('.schema-row', (l) => Object.fromEntries(l.map((e) => [e.dataset.field, e.querySelector('.schema-type')?.getAttribute('title')])));
    await page.click('.schema-row[data-field="website"]'); await w(500);
    const shownType = await page.$$eval('.schema-item select', (l) => l.map((x) => x.selectedOptions[0]?.textContent.trim()));
    await shot('cms-field-link', '.schema-item');
    check('CMS: the fields list and the field editor show Color, Link and Gallery (not Text, Field group, Image)',
      icons.accent === 'Color' && icons.website === 'Link' && icons.photos === 'Gallery' && shownType.includes('Link'), `${JSON.stringify(icons)} · ${shownType}`);
    // Contenu : remplir les trois champs.
    await page.keyboard.press('Escape');
    await page.click('.cms-fields-btn').catch(() => {}); await w(600);
    const row = page.locator('tr.row-link').first();
    const file = await row.getAttribute('data-entry');
    await row.click(); await w(900);
    const F = (n) => `.cms-item [data-field="${n}"]`;
    await page.fill(`${F('accent')} .cms-color input[type="text"]`, '3d7eff'); await page.press(`${F('accent')} .cms-color input[type="text"]`, 'Enter'); await w(600);
    await page.fill(`${F('website')} [data-part="url"]`, 'https://example.org'); await page.press(`${F('website')} [data-part="url"]`, 'Tab'); await w(400);
    await page.fill(`${F('website')} [data-part="text"]`, 'Example'); await page.press(`${F('website')} [data-part="text"]`, 'Tab'); await w(400);
    await page.click(`${F('website')} label:has([data-part="new_tab"])`); await w(800);
    const swatch = await page.$eval(`${F('accent')} .cms-color-swatch`, (e) => getComputedStyle(e).backgroundColor);
    await page.locator(F('accent')).scrollIntoViewIfNeeded();
    await shot('cms-entry-fields', '.cms-item');
    const entries = async () => (await invoke('cms_collections', { path: '.' })).flatMap((c) => c.entries || []);
    const data = await until(async () => { const e = (await entries()).find((x) => x.file === file); return e && e.data.website && e.data.website.new_tab ? e.data : false; }, 8000);
    check('CMS entry: color written #3D7EFF (swatch painted), link written {url, text, new_tab}',
      data && data.accent === '#3D7EFF' && data.website.url === 'https://example.org' && data.website.text === 'Example' && data.website.new_tab === true && swatch === 'rgb(61, 126, 255)',
      JSON.stringify(data && { accent: data.accent, website: data.website, swatch }));
    const gal = await page.$(`${F('photos')}`);
    check('CMS entry: Gallery field shown as a list of images', !!gal, colName);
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
