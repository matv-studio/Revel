#!/usr/bin/env node
// Essais de bout en bout des valeurs reliées montrées en clair (D-229) et de l'allure du lecteur
// vidéo (D-230), interface en anglais, site neuf « Blog » (articles du CMS) :
// - image écrite dont l'adresse est un champ du contenu (`src="{{ item.data.image }}"`) : média réel
//   du contenu affiché, pastille du champ, jamais l'expression ; « Replace » écrit le média choisi
//   dans la fiche du contenu (et Ctrl+Z la remet) ; menu de la liaison ; outil « Champ CMS » montré
//   « Image » ;
// - lien vers la page d'un contenu : pastille « Entry page » et adresse réelle ;
// - attribut relié (`data-revel-tags`) : valeur réelle sous le réglage ;
// - lecteur vidéo : allures en vignettes, « Advanced » (grisé pour « Native »), réglages écrits et
//   relus, variables de la couverture dans le canevas.
//
// Usage : node tools/values-e2e.mjs ADRESSE_INTERFACE ADRESSE_PONT DOSSIER_SITE [DOSSIER_CAPTURES]

import { createRequire } from 'node:module';
import fs from 'node:fs';
import path from 'node:path';

const { chromium } = createRequire(import.meta.url)('playwright');
const [ui, bridge, siteDir, shots] = process.argv.slice(2);
if (!ui || !bridge || !siteDir) {
  console.error('usage : values-e2e.mjs ADRESSE_INTERFACE ADRESSE_PONT DOSSIER_SITE [DOSSIER_CAPTURES]');
  process.exit(2);
}
const mock = fs.readFileSync(new URL('../apps/revel-ui/dev/mock-tauri.js', import.meta.url), 'utf8');
const PNG = fs.readFileSync(new URL('./fixtures/essai.jpg', import.meta.url));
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
const until = async (f, ms = 8000) => {
  const t = Date.now();
  for (;;) {
    try { const v = await f(); if (v) return v; } catch { /* pas encore */ }
    if (Date.now() - t > ms) return false;
    await new Promise((r) => setTimeout(r, 150));
  }
};
const articles = path.join(siteDir, 'content/articles');
const readAll = () => Object.fromEntries(fs.readdirSync(articles).map((f) => [f, fs.readFileSync(path.join(articles, f), 'utf8')]));

const browser = await chromium.launch();
let page = null;
try {
  page = await browser.newPage({ viewport: { width: 1440, height: 1000 }, deviceScaleFactor: Number(process.env.REVEL_E2E_SCALE || 1) });
  const errors = [];
  page.on('pageerror', (e) => errors.push(`${e.message} (after check ${results.length})`));
  page.on('console', (m) => { if (m.type() === 'error' && /panicked/.test(m.text())) errors.push(m.text().slice(0, 200)); });
  await page.addInitScript(mock);
  const w = (ms = 350) => page.waitForTimeout(ms);
  const frameOf = () => page.frames().find((f) => f.url().includes('rv='));
  await page.goto(`${ui.replace(/\/$/, '')}/#lang=en&theme=${process.env.REVEL_E2E_THEME || 'dark'}&simple=1&bridge=${encodeURIComponent(bridge)}`);
  await page.click('.site-open');
  await page.waitForSelector('iframe.canvas-frame');
  await until(() => frameOf()?.evaluate(() => document.readyState === 'complete' && !!document.querySelector('[data-rv]')), 20000);
  await w(800);
  const later = page.locator('.dialog .btn', { hasText: /^Not now$/ });
  if (await later.count()) { await later.first().click(); await w(300); }
  // Clic dans le canevas sur le premier élément du sélecteur.
  const clickIn = async (sel) => {
    const f = frameOf();
    await f.evaluate((s) => document.querySelector(s).scrollIntoView({ block: 'center' }), sel);
    await w(400);
    const pt = await f.evaluate((s) => { const r = document.querySelector(s).getBoundingClientRect(); return [r.x + r.width / 2, r.y + Math.min(r.height / 2, 60)]; }, sel);
    const box = await page.locator('iframe.canvas-frame').boundingBox();
    const sc = await page.evaluate(() => { const fr = document.querySelector('iframe.canvas-frame'); const m = /scale\(([\d.]+)\)/.exec(fr.style.transform || ''); return m ? +m[1] : 1; });
    await page.mouse.click(box.x + pt[0] * sc, box.y + pt[1] * sc);
    await w(900);
  };
  await page.click('.dock-tab[data-panel="styles"]').catch(() => {});

  // ---- image du contenu
  await clickIn('img.featured__image');
  const tile = '[data-panel="styles"] [data-role="bound-image"]';
  const shown = await until(async () => {
    const name = (await page.textContent(`${tile} .image-tile-name`) || '').trim();
    const pill = (await page.textContent(`${tile} .bound-pill`) || '').trim();
    return name && !name.includes('{') && pill ? { name, pill } : false;
  });
  const code = await page.$$eval('[data-panel="styles"] input', (l) => l.filter((i) => /\{\{/.test(i.value) && i.offsetParent).map((i) => i.value));
  check('image reliée : média réel du contenu affiché, pastille du champ, aucune expression visible',
    shown && /photo-/.test(shown.name) && shown.pill === 'Image' && code.length === 0, JSON.stringify({ shown, code }));
  const cmsShape = await page.$eval('[data-panel="styles"] .cms-field-tool [role="radio"].is-on, [data-panel="styles"] .cms-field-tool .is-on', (b) => b.textContent.trim()).catch(() => '');
  check('outil « Champ CMS » d\'une image écrite : montré « Image »', /Image/.test(cmsShape), cmsShape);
  if (shots) await page.screenshot({ path: `${shots}/valeurs-image.png` });
  // Menu de la liaison.
  await page.click(`${tile} [data-action="bound-menu"]`);
  const menu = await page.$$eval('.context-item', (l) => l.map((e) => e.textContent.trim()));
  if (shots) await page.screenshot({ path: `${shots}/valeurs-menu.png` });
  await page.keyboard.press('Escape');
  check('image reliée : menu (montrer dans les médias, ouvrir le contenu, détacher, expression)',
    ['Show in Media', 'Edit this item in the CMS', 'Unlink, keep this image', 'Edit the expression'].every((k) => menu.some((m) => m.startsWith(k))), menu.join(' | '));
  // Remplacer : média écrit dans la fiche du contenu.
  const before = readAll();
  const imp = await invoke('edit_import_media', { name: 'essai-relie.jpg', data: PNG.toString('base64') });
  await page.click(`${tile} [data-action="bound-replace"]`);
  await page.waitForSelector(`.picker-tile[data-url="${imp.url}"]`);
  await page.click(`.picker-tile[data-url="${imp.url}"]`);
  const written = await until(() => {
    const now = readAll();
    const changed = Object.keys(now).filter((f) => now[f] !== before[f]);
    return changed.length === 1 && now[changed[0]].includes(`image: "${imp.url}"`) || now[changed[0]]?.includes(`image: ${imp.url}`) ? changed : false;
  });
  const tileNow = await until(async () => ((await page.textContent(`${tile} .image-tile-name`)) || '').includes('essai-relie'));
  check('image reliée : « Replace » écrit le média dans la fiche du contenu, montré aussitôt', written && tileNow, JSON.stringify(written));
  await page.click('.canvas-area', { position: { x: 5, y: 5 } }).catch(() => {});
  await page.keyboard.press('Control+z');
  const back = await until(() => JSON.stringify(readAll()) === JSON.stringify(before));
  check('image reliée : Ctrl+Z remet la fiche du contenu', back);
  fs.rmSync(path.join(siteDir, 'media/essai-relie.jpg'), { force: true });

  // ---- lien vers la page du contenu : l'image, puis son parent (Maj+Entrée).
  await clickIn('img.featured__image');
  await page.keyboard.press('Shift+Enter'); await w(700);
  const hasLink = !!(await until(() => page.$('[data-panel="styles"] [data-role="bound-href"]')));
  const href = hasLink && await until(async () => {
    const pill = ((await page.textContent('[data-role="bound-href"] .bound-pill')) || '').trim();
    const v = ((await page.textContent('[data-role="bound-href"] .bound-resolved')) || '').trim();
    return pill && v ? { pill, v } : false;
  });
  check('lien vers la page du contenu : pastille « Entry page », adresse réelle', href && href.pill === 'Entry page' && /^\/.+\/$/.test(href.v), JSON.stringify(href));
  if (shots) await page.screenshot({ path: `${shots}/valeurs-lien.png` });

  // ---- vidéo reliée à un champ du contenu (D-231) : fichier réel en clair, un seul champ
  // d'adresse, « Replace » écrit dans la fiche ; allure du lecteur sur la vidéo de la page.
  {
    const site0 = (await invoke('edit_open')).site;
    const home = site0.pages.find((p) => (p.body || []).length && JSON.stringify(p.body).includes('featured__link'));
    let loop = null;
    const walk = (nodes) => { for (const x of nodes || []) { if (x.node === 'each' && JSON.stringify(x.children || []).includes('featured__link')) loop = x.id; for (const k of ['children', 'then', 'otherwise', 'empty']) walk(x[k]); } };
    walk(home.body);
    const film = await invoke('edit_import_media', { name: 'essai-film.webm', data: fs.readFileSync(new URL('./fixtures/essai.webm', import.meta.url)).toString('base64') });
    await invoke('edit_apply', { command: { cmd: 'insert', parent: { owner: { kind: 'page', id: home.id }, node: loop, branch: 'children' }, index: 1,
      node: { node: 'element', id: 'essaivid1', tag: 'video', attrs: [{ name: 'class', value: 'featured__video' }, { name: 'src', value: '{{ item.data.video }}' },
        { name: 'controls' }, { name: 'muted' }, { name: 'playsinline' }, { name: 'style', value: 'display:block;width:100%;aspect-ratio:16/9;background:#000' }] } }, coalesce: false });
    await until(() => frameOf().evaluate(() => !!document.querySelector('video.featured__video')));
    // L'interface connaît la vidéo ajoutée (son calque) : choisie dans le canevas.
    await page.click('.dock-tab[data-panel="layers"]').catch(() => {});
    await until(async () => (await page.locator('.layers-tree .layer', { hasText: /^Video$/ }).count()) > 0, 15000);
    await page.click('.dock-tab[data-panel="styles"]').catch(() => {});
    await clickIn('video.featured__video');
    const vt = '[data-panel="styles"] [data-role="bound-media"]';
    const empty = await until(async () => {
      const name = ((await page.textContent(`${vt} .image-tile-name`)) || '').trim();
      const pill = ((await page.textContent(`${vt} .bound-pill`)) || '').trim();
      return name && pill ? { name, pill } : false;
    });
    const labels = await page.$$eval('[data-panel="styles"] .label', (l) => l.filter((e) => e.offsetParent).map((e) => e.textContent.trim()));
    const vcode = await page.$$eval('[data-panel="styles"] input', (l) => l.filter((i) => /\{\{/.test(i.value) && i.offsetParent).map((i) => i.value));
    check('vidéo reliée : tuile du champ (« No video », pastille Video), un seul champ d\'adresse, aucune expression',
      empty && empty.name === 'No video' && empty.pill === 'Video' && !labels.includes('Video (address)') && !labels.includes('Shown as') && labels.filter((x) => x === 'Source').length === 1 && vcode.length === 0,
      JSON.stringify({ empty, labels, vcode }));
    const before2 = readAll();
    await page.click(`${vt} [data-action="bound-replace"]`);
    await page.waitForSelector(`.picker-tile[data-url="${film.url}"]`);
    await page.click(`.picker-tile[data-url="${film.url}"]`);
    const wrote = await until(() => { const now = readAll(); const ch = Object.keys(now).filter((f) => now[f] !== before2[f]); return ch.length === 1 && now[ch[0]].includes(film.url) ? ch : false; });
    const named = await until(async () => ((await page.textContent(`${vt} .image-tile-name`)) || '').trim() === 'essai-film.webm');
    const thumb = await until(async () => !!(await page.$(`${vt} .image-tile .asset-thumb--video`)));
    check('vidéo reliée : « Replace » écrit le fichier dans la fiche du contenu, nom et image du film montrés', wrote && named && thumb, JSON.stringify({ wrote, named, thumb }));
    const vtiles = await until(async () => (await page.$$eval('[data-panel="styles"] [data-tool="video"] .skin-tile', (l) => l.map((t) => t.dataset.skin + (t.classList.contains('is-on') ? '*' : '')))).join(','));
    check('vidéo de la page : trois allures (Native choisie) sous « Playback controls »', vtiles === 'native*,minimal,cinema', vtiles);
    await page.click('[data-tool="video"] .skin-tile[data-skin="cinema"]');
    const vid = await frameOf().evaluate(() => document.querySelector('video.featured__video').getAttribute('data-rv'));
    const shownSkin = await until(() => frameOf().evaluate((id) => document.querySelector(`[data-rv="${id}"]`).getAttribute('data-revel-skin') === 'cinema'
      && (window.__revelSkins() || []).includes(id), vid));
    check('vidéo de la page : allure Cinema écrite, commandes de Revel montrées dans le canevas', shownSkin);
    if (shots) {
      await frameOf().evaluate(() => document.querySelector('video.featured__video').scrollIntoView({ block: 'center' })); await w(500);
      await page.screenshot({ path: `${shots}/video-reliee.png` });
    }
    await page.click('[data-tool="video"] [data-row="player-advanced"] .switch');
    await until(() => frameOf().evaluate((id) => /shape:pill/.test(document.querySelector(`[data-rv="${id}"]`).getAttribute('data-revel-skin-opts') || ''), vid));
    await page.click('[data-tool="video"] [data-row="player-shape"] [data-value="player-wide"]');
    const wide = await until(() => frameOf().evaluate((id) => /shape:wide/.test(document.querySelector(`[data-rv="${id}"]`).getAttribute('data-revel-skin-opts') || ''), vid));
    check('vidéo de la page : réglages avancés de l\'allure (barre pleine largeur)', wide);
    for (let i = 0; i < 6; i++) await invoke('edit_undo');
    const restored = await until(() => JSON.stringify(readAll()) === JSON.stringify(before2) || JSON.stringify(readAll()) === JSON.stringify(before));
    const gone = await until(() => frameOf().evaluate(() => !document.querySelector('video.featured__video')));
    check('vidéo reliée : annulée, fiche du contenu remise', restored && gone, JSON.stringify({ restored, gone }));
    fs.rmSync(path.join(siteDir, 'media/essai-film.webm'), { force: true });
  }

  // ---- lecteur vidéo : allures
  const doc = (await invoke('edit_open')).site;
  const parent = { owner: { kind: 'page', id: doc.pages[0].id }, branch: 'children' };
  const ins = await invoke('edit_apply', { command: { cmd: 'insert_preset', parent, index: 0, preset: 'video_player' }, coalesce: false });
  const figId = await until(async () => frameOf().evaluate(() => document.querySelector('figure[data-revel-base="video-player"]')?.getAttribute('data-rv')));
  check('lecteur : outil ajouté à la page', !!figId, JSON.stringify(ins).slice(0, 200));
  if (figId) {
    // Calque du lecteur (pas sa couverture).
    await page.click('.dock-tab[data-panel="layers"]').catch(() => {});
    await page.click('.layers-tree .layer:has-text("Video player")');
    await w(700);
    await page.click('.dock-tab[data-panel="styles"]').catch(() => {});
    const tiles = await until(async () => (await page.$$eval('[data-panel="styles"] .skin-tile', (l) => l.map((t) => t.dataset.skin + (t.classList.contains('is-on') ? '*' : '')))).join(','));
    const advDisabled = await page.$eval('[data-action="player-advanced"]', (i) => i.disabled).catch(() => null);
    check('lecteur : trois allures en vignettes (Native choisie), « Advanced » grisé', tiles === 'native*,minimal,cinema' && advDisabled === true, `${tiles} ${advDisabled}`);
    await page.click('.skin-tile[data-skin="cinema"]');
    const attrOf = async (n) => {
      let v = null;
      const walk = (nodes) => { for (const x of nodes || []) { if (x.id === figId) v = (x.attrs || []).find((a) => a.name === n)?.value ?? null; for (const k of ['children', 'then', 'otherwise', 'empty']) walk(x[k]); } };
      walk((await invoke('edit_open')).site.pages[0].body);
      return v;
    };
    const cinema = await until(async () => (await attrOf('data-revel-skin')) === 'cinema');
    await page.click('[data-row="player-advanced"] .switch');
    const adv = await until(async () => /play:round;size:64;shape:pill/.test((await attrOf('data-revel-skin-opts')) || '') && !!(await page.$('[data-role="player-advanced"]')));
    if (shots) await page.screenshot({ path: `${shots}/lecteur-reglages.png` });
    await page.click('[data-row="player-play"] [data-value="player-square"]');
    await until(async () => /play:square/.test((await attrOf('data-revel-skin-opts')) || '') && !!(await page.$('[data-row="player-play"] [data-value="player-square"].is-on')));
    await page.fill('[data-row="player-size"] input', '88'); await page.press('[data-row="player-size"] input', 'Enter');
    await until(async () => /size:88/.test((await attrOf('data-revel-skin-opts')) || '') && (await page.inputValue('[data-row="player-size"] input')) === '88');
    await page.click('[data-row="player-speed"] .switch');
    const opts = await until(async () => { const o = (await attrOf('data-revel-skin-opts')) || ''; return /play:square;size:88/.test(o) && /show:time,volume,fullscreen,speed/.test(o) ? o : false; });
    const vars = await until(() => frameOf().evaluate((id) => { const s = document.querySelector(`[data-rv="${id}"]`).style; return s.getPropertyValue('--rv-pl-size') === '88px' && s.getPropertyValue('--rv-pl-radius') === '14px'; }, figId));
    check('lecteur : allure Cinema, « Advanced » (réglages de l\'allure écrits), bouton carré 88 px, vitesse montrée, couverture du canevas à jour',
      cinema && adv && opts && vars, JSON.stringify({ cinema, adv, opts: (await attrOf('data-revel-skin-opts')), vars: await frameOf().evaluate((id) => document.querySelector(`[data-rv="${id}"]`).getAttribute('style'), figId) }));
    // Couleur du site pour l'avancement (D-236) : gardée en variable, pastille à sa couleur.
    await page.fill('[data-row="player-accent"] .nbox-input', '--accent'); await page.press('[data-row="player-accent"] .nbox-input', 'Enter');
    const siteColor = await until(async () => /accent:var\(--accent\)/.test((await attrOf('data-revel-skin-opts')) || ''));
    const swatch = await page.$eval('[data-row="player-accent"] .color-swatch', (e) => e.getAttribute('style') || '');
    const labels = await page.$$eval('[data-role="player-advanced"] .style-label-text', (l) => l.slice(0, 2).map((x) => x.textContent.trim()).join(','));
    check('lecteur : couleur du site pour l\'avancement (variable gardée, pastille), libellés « Progress » et « Background »',
      siteColor && /--swatch: (?!transparent)\S/.test(swatch) && labels === 'Progress,Background', JSON.stringify({ opts: await attrOf('data-revel-skin-opts'), swatch, labels }));
    await page.click('.skin-tile[data-skin="native"]');
    const native = await until(async () => (await attrOf('data-revel-skin')) === null && (await attrOf('data-revel-skin-opts')) === null);
    check('lecteur : retour à Native, réglages avancés retirés', native);
    await invoke('edit_undo'); await invoke('edit_undo'); await invoke('edit_undo'); await invoke('edit_undo'); await invoke('edit_undo'); await invoke('edit_undo'); await invoke('edit_undo'); await invoke('edit_undo');
  }
  check('aucune erreur de l\'interface', errors.length === 0, errors.join(' | '));
} catch (e) {
  check('exception', false, e.message.split('\n')[0]);
  if (page && shots) await page.screenshot({ path: `${shots}/exception.png` }).catch(() => {});
}
await browser.close();
const bad = results.filter((x) => !x).length;
console.log(`\n${results.length - bad}/${results.length} essais réussis`);
process.exit(bad ? 1 : 0);
