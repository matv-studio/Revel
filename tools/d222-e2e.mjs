#!/usr/bin/env node
// Essais de bout en bout de D-222, interface en anglais, sur un site neuf du modèle Eyecandy relié
// par `revel canvas-serve --bridge` : vidéos dans Médias (miniature tirée du film, durée, lecture
// sur place sans ouvrir la fiche, lecteur de la fiche : lecture, barre, Espace, format lu dans le
// fichier), section « On click » d'une image (Enlarge et ses réglages écrits dans l'interaction,
// marque du calque, même action dans Interactions, Open the file, Nothing, Link), visionneuse
// dans l'aperçu (galerie de la section, flèches, légende, rang, Échap).
//
// Usage : node tools/d222-e2e.mjs ADRESSE_INTERFACE ADRESSE_PONT [DOSSIER_CAPTURES]
// La vidéo d'essai (WebM VP8, 4 s, mire fictive, tools/fixtures/essai.webm) est importée dans le site.

import { createRequire } from 'node:module';
import fs from 'node:fs';

const { chromium } = createRequire(import.meta.url)('playwright');
const [ui, bridge, shots] = process.argv.slice(2);
if (!ui || !bridge) {
  console.error('usage : d222-e2e.mjs ADRESSE_INTERFACE ADRESSE_PONT [DOSSIER_CAPTURES]');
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
const until = async (f, ms = 8000) => {
  const t = Date.now();
  for (;;) {
    try { const v = await f(); if (v) return v; } catch { /* pas encore */ }
    if (Date.now() - t > ms) return false;
    await new Promise((r) => setTimeout(r, 150));
  }
};
const findNode = (doc, test) => {
  let hit = null;
  const walk = (n) => {
    if (hit || !n || typeof n !== 'object') return;
    if (Array.isArray(n)) { n.forEach(walk); return; }
    // Tout nœud du document (élément, image optimisée, utilisation…), pas seulement ceux qui ont des attributs.
    if (typeof n.node === 'string' && test(n)) { hit = n; return; }
    Object.values(n).forEach(walk);
  };
  walk(doc);
  return hit;
};
const attr = (n, name) => n?.attrs?.find((a) => a.name === name)?.value;
const cls = (c) => (n) => (attr(n, 'class') || '').split(/\s+/).includes(c);

// Vidéo d'essai : mire de ffmpeg (testsrc2, 320 × 180, 4 s, son de 440 Hz), fichier du dépôt.
const clip = new URL('./fixtures/essai.webm', import.meta.url);
const imported = await invoke('edit_import_media', { name: 'essai.webm', data: fs.readFileSync(clip).toString('base64') });
// Galerie d'essai en tête de l'accueil : trois images d'une même section (image du modèle).
{
  const d0 = await site();
  const src = attr(findNode(d0, (n) => n.tag === 'img' && /^\/(media|img)\//.test(attr(n, 'src') || '')), 'src')
    || attr(findNode(d0, (n) => n.tag === 'img' && !!attr(n, 'src')), 'src');
  const img = (k) => ({ node: 'element', id: `xzg2e00${k}`, tag: 'img', attrs: [{ name: 'class', value: 'e2e-shot' }, { name: 'src', value: src }, { name: 'alt', value: `Shot ${k}` }], children: [] });
  await invoke('edit_apply', { command: { cmd: 'insert', parent: { owner: { kind: 'page', id: 'index' }, branch: 'children' }, index: 0,
    node: { node: 'element', id: 'xzg2e000', tag: 'section', attrs: [{ name: 'class', value: 'e2e-gallery' }], children: [img(1), img(2), img(3)] } }, coalesce: false });
  // Images optimisées (`{% image %}`, celles des sites importés) : autre sorte de nœud, fichier du site.
  const pic = await invoke('edit_import_media', { name: 'essai.jpg', data: fs.readFileSync(new URL('./fixtures/essai.jpg', import.meta.url)).toString('base64') });
  const opt = (k) => ({ node: 'image', id: `xzg2e01${k}`, src: JSON.stringify(pic.url), alt: JSON.stringify(`Optimised ${k}`), class: '"e2e-opt"' });
  await invoke('edit_apply', { command: { cmd: 'insert', parent: { owner: { kind: 'page', id: 'index' }, branch: 'children' }, index: 1,
    node: { node: 'element', id: 'xzg2e010', tag: 'section', attrs: [{ name: 'class', value: 'e2e-optimised' }], children: [opt(1), opt(2)] } }, coalesce: false });
}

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
  const frame = () => page.frames().find((f) => f.url().includes('rv='));
  const open = async () => {
    await page.goto('about:blank');
    await page.goto(url);
    await page.click('.site-open');
    await page.waitForSelector('iframe.canvas-frame');
    await until(() => frame()?.evaluate(() => document.readyState === 'complete' && !!document.querySelector('[data-rv]')), 20000);
    await w(900);
    const later = page.locator('.dialog .btn', { hasText: /^Not now$/ });
    if (await later.count()) { await later.first().click(); await w(300); }
  };
  await open();
  check('video imported into the site', imported && imported.url === '/media/essai.webm', JSON.stringify(imported).slice(0, 120));

  // ---------------------------------------------------------------- Vidéos dans Médias
  {
    await tab('assets');
    await page.selectOption('.dock-panel[data-panel="assets"] .mini-select >> nth=0 >> select', 'video'); await w(500);
    const tile = page.locator('.media .asset[data-url="/media/essai.webm"]');
    await tile.waitFor();
    const thumb = await until(() => tile.evaluate((a) => {
      const i = a.querySelector('.asset-thumb--video img');
      return i && i.naturalWidth > 0 ? [i.naturalWidth, a.querySelector('.asset-duration')?.textContent] : null;
    }), 20000);
    await tile.hover(); await w(250);
    await shot('video-tile');
    check('media › video: frame of the film as thumbnail, duration "0:04"', thumb && thumb[0] === 320 && thumb[1] === '0:04', JSON.stringify(thumb));
    await tile.locator('.asset-play').click(); await w(1200);
    const live = await tile.evaluate((a) => { const v = a.querySelector('.asset-live'); return v ? [v.paused, v.muted, v.currentTime > 0] : null; });
    check('media › video: play here, without sound, details not opened', live && !live[0] && live[1] && live[2] && !(await page.$('.media-details')), JSON.stringify(live));
    await tile.locator('.asset-play').click(); await w(300);
    check('media › video: stop', !(await tile.evaluate((a) => !!a.querySelector('.asset-live'))));
    await tile.locator('figcaption').click(); await w(900);
    await page.waitForSelector('.media-details .media-player');
    const facts = await until(async () => {
      const l = await page.$$eval('.media-details .media-facts dt, .media-details .media-facts dd', (x) => x.map((e) => e.textContent.trim()));
      return l.includes('Format') && l.includes('Duration') ? l : null;
    });
    const map = {};
    for (let i = 0; facts && i < facts.length; i += 2) map[facts[i]] = facts[i + 1];
    check('media › details: duration, dimensions, format read from the file', map.Duration === '0:04' && map.Dimensions === '320 × 180' && map.Format === 'WebM · VP8 · Vorbis', JSON.stringify(map));
    await page.click('.media-player .media-toggle'); await w(900);
    const playing = await page.$eval('.media-player video', (v) => [v.paused, v.muted, v.loop]);
    check('media › player: plays with sound, in a loop', !playing[0] && !playing[1] && playing[2], JSON.stringify(playing));
    const bar = await page.$('.media-scrub'); const bb = await bar.boundingBox();
    await page.mouse.click(bb.x + bb.width * 0.75, bb.y + bb.height / 2); await w(400);
    const t = await page.$eval('.media-player video', (v) => v.currentTime);
    check('media › player: click on the bar jumps there', t > 2.6 && t < 3.6, t.toFixed(2));
    await page.focus('.media-player'); await page.keyboard.press(' '); await w(300);
    check('media › player: Space pauses', await page.$eval('.media-player video', (v) => v.paused));
    await shot('video-details');
    await page.click('.media-details .page-settings-head .icon-btn'); await w(300);
  }

  // ---------------------------------------------------------------- Image : au clic
  {
    const f = frame();
    await f.$eval('.e2e-shot', (e) => e.scrollIntoView({ block: 'center' })); await w(400);
    await f.click('.e2e-shot', { force: true, position: { x: 10, y: 10 } }); await w(800);
    await tab('styles');
    const sec = `${STY} .click-section`;
    await page.waitForSelector(sec);
    const first = await page.$eval(`${sec} .click-action`, (s) => [s.value, [...s.options].map((o) => o.textContent.trim())]);
    check('on click: section for an image, Nothing / Enlarge / Open the file / Link', first[0] === 'none' && JSON.stringify(first[1]) === '["Nothing","Enlarge","Open the file","Link"]', JSON.stringify(first));
    await page.selectOption(`${sec} .click-action`, 'zoom'); await w(800);
    const slide = async () => findNode(await site(), cls('e2e-shot'));
    const v1 = await until(async () => attr(await slide(), 'data-revel-on'));
    check('on click › Enlarge: written as an interaction of the image', v1 === 'click zoom:zoom:gallery:caption+count:0b0b0c@92 self', v1);
    const rowsShown = await page.$$eval(`${sec} [data-zoom]`, (l) => l.map((e) => e.dataset.zoom));
    await shot('click-zoom');
    check('on click › Enlarge: opening, backdrop, browse, caption, counter', JSON.stringify(rowsShown) === '["action","opening","backdrop","browse","click-caption","click-count"]', rowsShown.join(','));
    await page.click(`${sec} [data-zoom="opening"] button[aria-label="Fade"]`); await w(600);
    await page.click(`${sec} [data-zoom="browse"] button[aria-label="This one"]`); await w(600);
    const v2 = await until(async () => { const v = attr(await slide(), 'data-revel-on'); return v && v.includes(':one:') ? v : null; });
    check('on click › Fade, This one: written; counter hidden', v2 === 'click zoom:fade:one:caption+count:0b0b0c@92 self' && !(await page.$(`${sec} [data-zoom="click-count"]`)), v2);
    await page.click(`${sec} [data-zoom="browse"] button[aria-label="Gallery"]`); await w(600);
    await page.click(`${sec} [data-zoom="click-caption"] .switch`); await w(600);
    const v3 = await until(async () => { const v = attr(await slide(), 'data-revel-on'); return v && v.includes(':gallery:count:') ? v : null; });
    check('on click › caption off', v3 === 'click zoom:fade:gallery:count:0b0b0c@92 self', v3);
    // Galerie faite à la main : les trois images choisies ensemble (Maj + clic) reçoivent le réglage.
    const shots3 = await f.$$('.e2e-shot');
    await shots3[1].click({ force: true, modifiers: ['Shift'], position: { x: 10, y: 10 } }); await w(400);
    await shots3[2].click({ force: true, modifiers: ['Shift'], position: { x: 10, y: 10 } }); await w(700);
    await page.waitForSelector(sec);
    await page.selectOption(`${sec} .click-action`, 'zoom'); await w(800);
    const dflt = 'click zoom:zoom:gallery:caption+count:0b0b0c@92 self';
    const all3 = await until(async () => {
      const d = await site();
      const vs = [1, 2, 3].map((k) => attr(findNode(d, (n) => n.id === `xzg2e00${k}`), 'data-revel-on'));
      return vs.every((v) => v === dflt) ? vs : null;
    });
    check('on click › three images chosen together: same setting on each', !!all3, JSON.stringify(all3));
    await f.click('.e2e-shot', { force: true, position: { x: 10, y: 10 } }); await w(600);
    await tab('layers');
    const mark = await page.$eval('.layers-tree .layer.is-selected .layer-click', (e) => e.getAttribute('title')).catch(() => null);
    if (mark !== 'On click: enlarge') console.log('   calque', await page.$eval('.layers-tree .layer.is-selected', (e) => e.outerHTML.replace(/<svg.*?<\/svg>/g, '').slice(0, 500)).catch((e) => 'aucun ' + e.message.slice(0, 80)));
    check('on click › layer mark "On click: enlarge"', mark === 'On click: enlarge', mark);
    await tab('interactions');
    const act = await page.$eval('.act-card select[aria-label="Action"]', (s) => s.options[s.selectedIndex].textContent.trim()).catch(() => null);
    const same = await page.$$eval('.act-card [data-zoom]', (l) => l.map((e) => e.dataset.zoom));
    check('interactions: same action "Enlarge the media" with its settings', act === 'Enlarge the media' && same.includes('opening') && same.includes('browse'), `${act} · ${same.join(',')}`);
    await tab('styles');
    // Aperçu : visionneuse sur l'accueil (galerie de la section : trois images).
    await page.click('.preview-split .split-main'); await w(2500);
    const pf = await until(async () => {
      for (const x of page.frames()) {
        if (x === page.mainFrame() || x.url().includes('rv=')) continue;
        if (await x.$('.e2e-shot[data-rv-zoom]').catch(() => null)) return x;
      }
      return null;
    }, 15000);
    if (pf) {
      await pf.$eval('.e2e-shot', (e) => e.scrollIntoView({ block: 'center' })); await w(300);
      await pf.click('.e2e-shot'); await w(900);
      const box = await pf.evaluate(() => { const d = document.querySelector('.rv-zm'); return d ? [d.querySelector('.rv-zm-count').textContent, d.querySelector('.rv-zm-cap').textContent, !!d.querySelector('.rv-zm-stage img'), document.activeElement.classList.contains('rv-zm-close')] : null; });
      await shot('click-preview');
      check('preview: enlarged in a lightbox, counter of the section, caption, focus on ×', box && box[0] === '1 / 3' && box[1] === 'Shot 1' && box[2] && box[3], JSON.stringify(box));
      await pf.press('body', 'ArrowRight'); await w(500);
      check('preview: → shows the next media', (await pf.$eval('.rv-zm-count', (e) => e.textContent)) === '2 / 3');
      await pf.press('body', 'Escape'); await w(600);
      check('preview: Esc closes', !(await pf.$('.rv-zm')));
    } else {
      check('preview: frame of the page with the gallery', false);
    }
    await page.click('.preview-split .split-main').catch(() => {}); await w(800);
    // Ouvrir le fichier, puis rien.
    await f.click('.e2e-shot', { force: true, position: { x: 10, y: 10 } }).catch(() => {}); await w(600);
    await tab('styles');
    await page.selectOption(`${sec} .click-action`, 'open'); await w(700);
    const v4 = await until(async () => { const v = attr(await slide(), 'data-revel-on'); return v === 'click open self' ? v : null; });
    check('on click › Open the file: written', v4 === 'click open self', v4);
    await page.selectOption(`${sec} .click-action`, 'none'); await w(700);
    const v5 = await until(async () => attr(await slide(), 'data-revel-on') === undefined ? 'gone' : null);
    check('on click › Nothing: interaction removed', v5 === 'gone');
    // Lien : image mise dans un lien, le lien choisi.
    await page.selectOption(`${sec} .click-action`, 'link'); await w(1200);
    const wrapped = await until(async () => {
      const sec2 = findNode(await site(), (n) => n.id === 'xzg2e000');
      const a = (sec2?.children || []).find((n) => n.tag === 'a');
      return a && (a.children || []).some((c) => c.id === 'xzg2e001') ? 'a' : null;
    });
    const tag = await page.$eval('.status-bar, .statusbar, .editor-status', (e) => e.textContent).catch(() => '');
    if (!wrapped) {
      const d = await site();
      console.log('   lien ?', JSON.stringify(findNode(d, (n) => n.id === 'xzg2e000')).slice(0, 400));
    }
    check('on click › Link: image put in a link, the link selected', wrapped === 'a' && /Link/.test(tag), tag.slice(0, 80));
    await page.keyboard.press('Control+z'); await w(800);
  }

  // ---------------------------------------------------------------- Image optimisée : au clic
  {
    const f = frame();
    const sec = `${STY} .click-section`;
    const optNode = async (k) => findNode(await site(), (n) => n.id === `xzg2e01${k}`);
    await f.$eval('.e2e-opt', (e) => e.scrollIntoView({ block: 'center' })); await w(400);
    await f.click('.e2e-opt', { force: true, position: { x: 10, y: 10 } }); await w(800);
    await tab('styles');
    const shown = await page.waitForSelector(sec, { timeout: 5000 }).then(() => true).catch(() => false);
    check('optimised image: section "On click" shown', shown);
    if (shown) {
      await page.selectOption(`${sec} .click-action`, 'zoom'); await w(800);
      const dflt = 'click zoom:zoom:gallery:caption+count:0b0b0c@92 self';
      const o1 = await until(async () => attr(await optNode(1), 'data-revel-on') || null);
      check('optimised image › Enlarge: written on the image (its own attributes)', o1 === dflt, String(o1));
      await shot('click-optimised');
      await f.click('.e2e-opt >> nth=1', { force: true, position: { x: 10, y: 10 } }).catch(() => {}); await w(700);
      await page.waitForSelector(sec);
      await page.selectOption(`${sec} .click-action`, 'zoom'); await w(800);
      await until(async () => attr(await optNode(2), 'data-revel-on') || null);
      await tab('layers');
      const mark = await page.$eval('.layers-tree .layer.is-selected .layer-click', (e) => e.getAttribute('title')).catch(() => null);
      check('optimised image › layer mark "On click: enlarge"', mark === 'On click: enlarge', String(mark));
      await tab('interactions');
      const act = await page.$eval('.act-card select[aria-label="Action"]', (s) => s.options[s.selectedIndex].textContent.trim()).catch(() => null);
      check('optimised image › interactions: "Enlarge the media"', act === 'Enlarge the media', String(act));
      await tab('styles');
      await page.click('.preview-split .split-main'); await w(2500);
      const pf = await until(async () => {
        for (const x of page.frames()) {
          if (x === page.mainFrame() || x.url().includes('rv=')) continue;
          if (await x.$('img.e2e-opt[data-revel-on]').catch(() => null)) return x;
        }
        return null;
      }, 15000);
      if (pf) {
        await pf.$eval('img.e2e-opt', (e) => e.scrollIntoView({ block: 'center' })); await w(300);
        await pf.click('img.e2e-opt'); await w(900);
        const box = await pf.evaluate(() => { const d = document.querySelector('.rv-zm'); return d ? [d.querySelector('.rv-zm-count').textContent, d.querySelector('.rv-zm-cap').textContent] : null; });
        await shot('click-optimised-preview');
        check('optimised image › preview: lightbox, gallery of the section', box && box[0] === '1 / 2' && box[1] === 'Optimised 1', JSON.stringify(box));
        await pf.press('body', 'Escape'); await w(500);
      } else {
        check('optimised image › preview: frame of the page', false);
      }
      await page.click('.preview-split .split-main').catch(() => {}); await w(800);
      await frame().click('.e2e-opt', { force: true, position: { x: 10, y: 10 } }).catch(() => {}); await w(600);
      await tab('styles');
      await page.selectOption(`${sec} .click-action`, 'none'); await w(700);
      const gone = await until(async () => ((await optNode(1)) && attr(await optNode(1), 'data-revel-on') === undefined ? 'gone' : null));
      check('optimised image › Nothing: removed', gone === 'gone');
    }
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
