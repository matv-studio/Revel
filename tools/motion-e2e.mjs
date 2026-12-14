#!/usr/bin/env node
// Mouvement de l'interface (D-239, D-240) : tailles des panneaux retenues par état et animées,
// double-clic sur une poignée animé, fond glissant des choix exclusifs, entrées après un geste,
// réglage « Animations » du système respecté.
// Usage : node tools/motion-e2e.mjs ADRESSE_INTERFACE ADRESSE_PONT [DOSSIER_CAPTURES]

import { createRequire } from 'node:module';
import fs from 'node:fs';
import path from 'node:path';

const { chromium } = createRequire(import.meta.url)('playwright');
const [ui, bridge, shots] = process.argv.slice(2);
if (!ui || !bridge) {
  console.error('usage : motion-e2e.mjs ADRESSE_INTERFACE ADRESSE_PONT [DOSSIER_CAPTURES]');
  process.exit(2);
}
if (shots) fs.mkdirSync(shots, { recursive: true });
const mock = fs.readFileSync(new URL('../apps/revel-ui/dev/mock-tauri.js', import.meta.url), 'utf8');
const results = [];
const check = (name, ok, detail = '') => {
  results.push(!!ok);
  console.log(`${ok ? 'ok ' : 'ÉCHEC'} ${name}${detail ? ' — ' + detail : ''}`);
};
const until = async (f, ms = 6000) => {
  const t = Date.now();
  for (;;) {
    try { const v = await f(); if (v) return v; } catch { /* pas encore */ }
    if (Date.now() - t > ms) return false;
    await new Promise((r) => setTimeout(r, 60));
  }
};
const open = async (browser, { motion = true, reduce = false } = {}) => {
  const ctx = await browser.newContext({ viewport: { width: 1440, height: 900 }, colorScheme: 'dark', reducedMotion: reduce ? 'reduce' : 'no-preference' });
  const page = await ctx.newPage();
  const errors = [];
  page.on('pageerror', (e) => errors.push(e.message));
  page.on('console', (m) => { if (m.type() === 'error') console.log('console', m.text().slice(0, 600)); });
  await page.addInitScript(mock);
  // Disposition par défaut à chaque essai.
  await page.addInitScript(() => { try { localStorage.removeItem('revel.workspace.v1'); } catch { /* */ } });
  await page.goto(`${ui.replace(/\/$/, '')}/#lang=en&theme=dark${motion ? '&motion=1' : ''}&bridge=${encodeURIComponent(bridge)}`);
  await page.click('.site-open');
  await page.waitForSelector('iframe.canvas-frame');
  await page.waitForTimeout(2000);
  for (const t of ['Switch', 'Not now']) {
    const b = page.locator('.overlay .btn, .dialog .btn', { hasText: new RegExp('^' + t + '$') });
    if (await b.count()) { await b.first().click(); await page.waitForTimeout(800); }
  }
  return { ctx, page, errors };
};
const colW = (page, side) => page.$eval(`.dock-col--${side}`, (c) => c.getBoundingClientRect().width);
const drag = async (page, sel, dx) => {
  const h = await page.$(sel);
  const b = await h.boundingBox();
  const x = b.x + b.width / 2, y = b.y + b.height / 2;
  await page.mouse.move(x, y);
  await page.mouse.down();
  for (let i = 1; i <= 8; i++) await page.mouse.move(x + (dx * i) / 8, y);
  await page.mouse.up();
};

const browser = await chromium.launch();
try {
  const { ctx, page, errors } = await open(browser);
  check('interface animée une fois ouverte (:root.rv-motion)', await until(() => page.evaluate(() => document.documentElement.classList.contains('rv-motion')), 4000));
  // --- Largeur par état : colonne de gauche, puis réglages d'une page par-dessus ---
  const left0 = await colW(page, 'left');
  const dur = await page.$eval('.dock-col--left', (c) => getComputedStyle(c).transitionDuration);
  check('colonne : largeur animée (180 ms)', /0\.18s/.test(dur), dur);
  // Pendant le glisser : pas d'animation (la colonne suit le pointeur).
  const handle = '.dock-col--left > .dock-resize';
  const h = await page.$(handle);
  const hb = await h.boundingBox();
  await page.mouse.move(hb.x + hb.width / 2, hb.y + 200);
  await page.mouse.down();
  await page.mouse.move(hb.x + hb.width / 2 + 40, hb.y + 200);
  const live = await page.evaluate(() => ({ resizing: document.querySelector('.workspace').classList.contains('is-resizing'),
    dur: getComputedStyle(document.querySelector('.dock-col--left')).transitionDuration }));
  await page.mouse.move(hb.x + hb.width / 2 + 60, hb.y + 200);
  await page.mouse.up();
  check('poignée tenue : la colonne suit sans délai', live.resizing && /^0s/.test(live.dur), JSON.stringify(live));
  await page.waitForTimeout(250);
  const left1 = await colW(page, 'left');
  check('poignée : largeur réglée', Math.abs(left1 - (left0 + 60)) <= 2, `${left0} → ${left1}`);
  // Réglages de la page (volet par-dessus la colonne) : largeur propre, retenue.
  await page.click('[data-panel="pages"] .page-row .row-action');
  await page.waitForSelector('.page-settings-overlay');
  await page.waitForTimeout(300);
  const ps0 = await colW(page, 'left');
  check('volet ouvert : même largeur tant qu\'elle n\'est pas réglée pour lui', Math.abs(ps0 - left1) <= 2, `${ps0}`);
  await drag(page, handle, 80);
  await page.waitForTimeout(250);
  const ps1 = await colW(page, 'left');
  const ov = await page.$eval('.page-settings-overlay', (o) => o.getBoundingClientRect().width);
  check('volet : largeur réglée pour lui, le volet suit la colonne', Math.abs(ps1 - (left1 + 80)) <= 3 && Math.abs(ov - ps1) <= 2, `${ps1} · volet ${ov}`);
  // Fermeture : la colonne reprend sa largeur en glissant (mesurée à mi-chemin puis à la fin).
  const gliding = () => page.$eval('.dock-col--left', (c) => c.getAnimations().some((a) => a.transitionProperty === 'width'));
  await page.click('.page-settings-head .icon-btn');
  const mid = await gliding();
  await page.waitForTimeout(300);
  const back = await colW(page, 'left');
  check('volet fermé : la colonne reprend sa largeur en glissant', Math.abs(back - left1) <= 2 && mid, `${ps1} → ${back} · transition ${mid}`);
  // Rouvert : sa largeur est retenue.
  await page.click('[data-panel="pages"] .page-row .row-action');
  await page.waitForSelector('.page-settings-overlay');
  await page.waitForTimeout(350);
  const again = await colW(page, 'left');
  check('volet rouvert : largeur retenue pour lui', Math.abs(again - ps1) <= 2, `${again}`);
  if (shots) await page.screenshot({ path: path.join(shots, 'volet-largeur-dark.png') });
  // Double-clic sur la poignée : largeur par défaut de cet état, animée.
  await page.dblclick(handle);
  const dmid = await gliding();
  await page.waitForTimeout(300);
  const dEnd = await colW(page, 'left');
  check('double-clic : largeur par défaut, animée', Math.abs(dEnd - 312) <= 2 && dmid, `${again} → ${dEnd} · transition ${dmid}`);
  await page.click('.page-settings-head .icon-btn');
  await page.waitForTimeout(300);
  check('volet fermé : la colonne garde sa propre largeur', Math.abs((await colW(page, 'left')) - left1) <= 2);
  // Largeurs gardées d'une session à l'autre.
  const stored = await page.evaluate(() => JSON.parse(localStorage.getItem('revel.workspace.v1') || '{}').widths || {});
  check('largeurs retenues par état dans la disposition', Object.keys(stored).some((k) => k === 'left:page-settings'), Object.keys(stored).join(', '));
  // Panneaux masqués (Ctrl+\) puis remontrés : le contenu glisse sans être tassé.
  await page.keyboard.press('Control+Backslash');
  await page.waitForTimeout(60);
  const hiding = await page.$eval('.dock-col--right', (c) => ({ w: c.getBoundingClientRect().width,
    inner: c.querySelector('.dock-group').getBoundingClientRect().width }));
  await page.waitForTimeout(300);
  const hidden = await colW(page, 'right');
  await page.keyboard.press('Control+Backslash');
  await page.waitForTimeout(300);
  check('panneaux masqués : glissent, contenu à sa largeur pendant le mouvement', hidden === 0 && hiding.w > 0 && hiding.inner >= 280, JSON.stringify(hiding));

  // --- Choix exclusif : le fond glisse ---
  await page.click('.dock-tab[data-panel="styles"]').catch(() => {});
  await page.frameLocator('iframe.canvas-frame').locator('h1').first().click();
  const seg = await until(async () => {
    for (const x of await page.$$('.segmented.rv-seg')) if (await x.isVisible() && await x.$('button:not(.is-on)')) return x;
    return null;
  }, 4000);
  if (seg) {
    const before = await seg.evaluate((s) => s.style.getPropertyValue('--seg-x'));
    const first = await seg.$('button.is-on');
    const other = await seg.$('button:not(.is-on)');
    await other.click();
    await page.waitForTimeout(40);
    const after = await seg.evaluate((s) => ({ x: s.style.getPropertyValue('--seg-x'), t: getComputedStyle(s, '::before').transitionDuration }));
    check('choix exclusif : le fond de l\'option choisie glisse (190 ms)', before !== after.x && /0\.19s/.test(after.t), `${before} → ${after.x} · ${after.t}`);
    if (shots) await page.screenshot({ path: path.join(shots, 'choix-exclusif-dark.png') });
    await first.click();
  } else check('choix exclusif visible', false);

  // --- Entrée après un geste : pli ouvert ---
  const fold = await page.$('.styles .style-fold:not(.is-open)');
  if (fold) {
    await fold.click();
    const entered = await until(() => page.$('.rv-enter'), 1500);
    check('pli ouvert : ses réglages entrent en fondu', !!entered);
  } else console.log('sans objet pli fermé dans Styles');
  // Changement d'onglet de vue : glisse de 24 px (190 ms).
  await page.click('.view-tab[data-view="view-cms"]');
  const anim = await page.evaluate(() => {
    const p = [...document.querySelectorAll('.view-pane')].find((x) => x.offsetParent);
    return p ? getComputedStyle(p).animationName + ' ' + getComputedStyle(p).animationDuration : '';
  });
  check('onglet de vue : glisse dans le sens de l\'onglet (190 ms)', /rv-tab-in 0\.19s/.test(anim), anim);
  await page.click('.view-tab[data-view="view-editor"]');
  check('aucune erreur de script', errors.length === 0, errors.join(' | '));
  await ctx.close();

  // --- Réglage « Animations » du système coupé ---
  const r = await open(browser, { reduce: true });
  await r.page.waitForTimeout(1200);
  const st = await r.page.evaluate(() => ({ dur: getComputedStyle(document.querySelector('.dock-col--left')).transitionDuration }));
  check('animations coupées par le système : aucune durée', /^0s/.test(st.dur), JSON.stringify(st));
  await r.ctx.close();
} finally {
  await browser.close();
}
const n = results.filter(Boolean).length;
console.log(`${n}/${results.length} essais réussis`);
process.exit(n === results.length ? 0 : 1);
