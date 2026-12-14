#!/usr/bin/env node
// Essais de bout en bout de l'éditeur (étape 2.3) : interface servie (dist de Trunk) avec l'API
// Tauri simulée, reliée à un vrai cœur par `revel canvas-serve --bridge` (copie du site : les
// essais le modifient puis annulent).
//
// Usage : node tools/editor-e2e.mjs ADRESSE_INTERFACE ADRESSE_PONT [DOSSIER_CAPTURES]
// Code de sortie 1 si un essai échoue.

import { createRequire } from 'node:module';
import fs from 'node:fs';
import path from 'node:path';
import os from 'node:os';
import { execFileSync } from 'node:child_process';

const { chromium } = createRequire(import.meta.url)('playwright');
// Préparation d'un site Eyecandy neuf (`--prepare DOSSIER`, avant le pont) : les images d'Eyecandy
// sont en ligne ; quelques fichiers locaux à la racine de ses médias pour les essais qui en choisissent.
if (process.argv[2] === '--prepare') {
  const dir = process.argv[3];
  const { deflateSync } = createRequire(import.meta.url)('node:zlib');
  const png = (w, h, v) => {
    const t = []; for (let n = 0; n < 256; n++) { let c = n; for (let k = 0; k < 8; k++) c = c & 1 ? 0xedb88320 ^ (c >>> 1) : c >>> 1; t[n] = c >>> 0; }
    const crc = (b) => { let c = 0xffffffff; for (const x of b) c = t[(c ^ x) & 0xff] ^ (c >>> 8); return (c ^ 0xffffffff) >>> 0; };
    const chunk = (ty, d) => { const l = Buffer.alloc(4); l.writeUInt32BE(d.length); const td = Buffer.concat([Buffer.from(ty), d]); const c = Buffer.alloc(4); c.writeUInt32BE(crc(td)); return Buffer.concat([l, td, c]); };
    const ih = Buffer.alloc(13); ih.writeUInt32BE(w, 0); ih.writeUInt32BE(h, 4); ih[8] = 8; ih[9] = 2;
    const raw = Buffer.alloc((w * 3 + 1) * h, v); for (let y = 0; y < h; y++) raw[y * (w * 3 + 1)] = 0;
    return Buffer.concat([Buffer.from([137, 80, 78, 71, 13, 10, 26, 10]), chunk('IHDR', ih), chunk('IDAT', deflateSync(raw)), chunk('IEND', Buffer.alloc(0))]);
  };
  fs.mkdirSync(path.join(dir, 'media'), { recursive: true });
  fs.writeFileSync(path.join(dir, 'media/atelier.png'), png(300, 200, 120));
  fs.writeFileSync(path.join(dir, 'media/salon.png'), png(400, 300, 80));
  fs.writeFileSync(path.join(dir, 'media/vitrine.png'), png(640, 360, 200));
  // Document (filtre « Documents » des médias) : PDF d'une page vide.
  const pdf = ['%PDF-1.4', '1 0 obj<</Type/Catalog/Pages 2 0 R>>endobj', '2 0 obj<</Type/Pages/Kids[3 0 R]/Count 1>>endobj',
    '3 0 obj<</Type/Page/Parent 2 0 R/MediaBox[0 0 200 200]>>endobj', 'trailer<</Root 1 0 R>>', '%%EOF'].join('\n');
  fs.writeFileSync(path.join(dir, 'media/brochure.pdf'), pdf);
  // En-tête du gabarit en composant « Header » (`partials/header`), comme sur la plupart des sites :
  // les essais des composants (utilisation, variante, canevas du composant) le prennent.
  const file = path.join(dir, 'site.revel.json');
  const site = JSON.parse(fs.readFileSync(file, 'utf8'));
  let moved = null;
  const swap = (nodes) => {
    for (let i = 0; i < (nodes || []).length; i++) {
      const n = nodes[i];
      if (!moved && n.node === 'element' && n.tag === 'header') {
        moved = n;
        nodes[i] = { node: 'use', id: 'xhdruse0', component: 'partials/header' };
        return;
      }
      swap(n.children);
    }
  };
  for (const l of site.layouts) swap(l.body);
  // Section de présentation (essais des éléments, des classes et du glisser) : titre, texte et
  // deux liens côte à côte, après la deuxième section de l'accueil, avec sa règle de style.
  const home = site.pages.find((p) => p.id === 'index');
  const main = home && home.body.find((n) => n.node === 'element');
  // Classe du corps de la page d'accueil (réglages de la page, synchronisation).
  if (home) home.props = { ...(home.props || {}), bodyClass: 'page-home' };
  if (main) {
    const el = (id, tag, cls, children, attrs = []) => ({ node: 'element', id, tag, attrs: [...(cls ? [{ name: 'class', value: cls }] : []), ...attrs], children });
    const txt = (text) => ({ node: 'text', text });
    const intro = el('xintro00', 'section', 'intro-agency', [
      el('xintro01', 'div', 'intro-agency__inner', [
        el('xintro02', 'h2', 'intro-agency__title', [txt('L’atelier')]),
        el('xintro07', 'div', 'intro-agency__badge', [txt('Visite libre')]),
        el('xintro03', 'p', 'intro-agency__text', [txt('Un atelier fictif pour les essais de l’éditeur.')]),
        el('xintro04', 'p', 'intro-agency__links', [
          el('xintro05', 'a', 'intro-agency__link', [txt('Œuvres')], [{ name: 'href', value: '/oeuvres/' }]),
          el('xintro06', 'a', 'intro-agency__link', [txt('Toucher')], [{ name: 'href', value: '/#toucher' }]),
        ]),
      ]),
    ]);
    const at = main.children.filter((n) => n.node === 'element')[1];
    main.children.splice(main.children.indexOf(at) + 1, 0, intro);
    site.stylesheet.items.push({ item: 'rule', id: 'xintroc0', selector: '.intro-agency', decls: [{ prop: 'padding', value: '96px 24px' }] });
    site.stylesheet.items.push({ item: 'rule', id: 'xintroc1', selector: '.intro-agency__links', decls: [{ prop: 'display', value: 'flex' }, { prop: 'gap', value: '24px' }] });
  }
  // Variables (panneau Variables) : une du gabarit, une du composant d'en-tête.
  const base = site.layouts.find((l) => l.id === 'base');
  if (base) base.body.unshift({ node: 'set', name: 'canonical', expr: '"https://eyecandy.example" + page.url' });
  if (moved) site.components.push({ id: 'partials/header', name: 'Header', body: [{ node: 'set', name: 'courante', expr: 'page.url' }, moved] });
  // Contenu des pages dans une boîte du gabarit (`div.site-content#contenu`, essais des propriétés
  // du gabarit) ; deux pages fixes de plus et un fichier du serveur (`.htaccess`) à balises.
  if (base) {
    const wrap = (nodes) => {
      for (let i = 0; i < (nodes || []).length; i++) {
        const n = nodes[i];
        if (n.node === 'slot') { nodes[i] = { node: 'element', id: 'xcontenu', tag: 'div', attrs: [{ name: 'class', value: 'site-content' }, { name: 'id', value: 'contenu' }], children: [n] }; return true; }
        if (wrap(n.children)) return true;
      }
      return false;
    };
    wrap(base.body);
  }
  const simple = (id, pth, name, title, text) => ({ id, path: pth, layout: 'base', name, props: { seo: { title: name } },
    body: [{ node: 'element', id: `x${id.slice(0, 3)}main`, tag: 'main', attrs: [{ name: 'class', value: `page-${id}` }], children: [
      { node: 'element', id: `x${id.slice(0, 3)}h1aa`, tag: 'h1', attrs: [], children: [{ node: 'text', text: title }] },
      { node: 'element', id: `x${id.slice(0, 3)}txta`, tag: 'p', attrs: [], children: [{ node: 'text', text }] }] }] });
  site.pages.push(simple('agence', '/agence/', 'Agence', 'L’agence', 'Une agence fictive pour les essais.'));
  site.pages.push(simple('contact', '/contact/', 'Contact', 'Contact', 'Écrire à une adresse fictive.'));
  site.pages.push({ id: 'htaccess', path: '/.htaccess', body: [
    { node: 'text', text: 'Options -Indexes\n' },
    { node: 'if', id: 'xhtcond0', cond: 'env.staging', then: [{ node: 'text', text: 'Header set X-Robots-Tag "noindex"\n' }], otherwise: [] },
    { node: 'each', id: 'xhteach0', expr: 'collections.pieces', item: 'oeuvre', children: [{ node: 'text', text: '# ' }, { node: 'out', expr: 'oeuvre.url' }, { node: 'text', text: '\n' }] }] });
  // Deuxième collection, sans pages (listes de plusieurs collections) : trois notes fictives.
  fs.mkdirSync(path.join(dir, 'content/notes'), { recursive: true });
  [['carnet', 'Carnet de couleurs', '2026-03-02'], ['esquisse', 'Esquisse au fusain', '2026-02-14'], ['releve', 'Relevé de lumière', '2026-01-20']].forEach(([slug, title, date]) => {
    // Le carnet cite deux vidéos (plan du site : médias et réseaux, adresse remplacée partout).
    const body = slug === 'carnet'
      ? '<p>Voir <a href="https://www.youtube.com/watch?v=nGzy-rbno-c"><strong>la vidéo</strong></a> et <a href="https://vimeo.com/1148938013">la suite</a>.</p>'
      : `<p>${title}.</p>`;
    fs.writeFileSync(path.join(dir, `content/notes/${slug}.md`), `---\ntitle: "${title}"\ndate: ${date}\ndescription: "Note fictive pour les essais."\n---\n\n${body}\n`);
  });
  site.collections.push({ id: 'notes', folder: 'content/notes' });
  fs.writeFileSync(file, JSON.stringify(site, null, 2));
  console.log('site préparé : 3 images et un PDF à la racine des médias, 2 variables, section « atelier », collection « notes », pages Agence, Contact et .htaccess' + (moved ? ', en-tête en composant Header' : ''));
  process.exit(0);
}
const [ui, bridge, shots, siteDir] = process.argv.slice(2);
// Médias du site : `media/` (Eyecandy) ou `src/media/` (sites Eleventy importés).
const siteMedia = siteDir && (fs.existsSync(path.join(siteDir, 'src/media')) ? path.join(siteDir, 'src/media') : path.join(siteDir, 'media'));
// Serveur des assistants (MCP) du même cœur (`canvas-serve --mcp-port`), facultatif.
const mcpUrl = process.env.REVEL_E2E_MCP;
const mcpToken = process.env.REVEL_MCP_TOKEN;
if (!ui || !bridge) {
  console.error('usage : editor-e2e.mjs ADRESSE_INTERFACE ADRESSE_PONT [DOSSIER_CAPTURES] [DOSSIER_DU_SITE]');
  process.exit(2);
}
const mock = fs.readFileSync(new URL('../apps/revel-ui/dev/mock-tauri.js', import.meta.url), 'utf8');
if (shots) fs.mkdirSync(shots, { recursive: true });

// Modèle 3D d'essai (D-160) : cube posé au sol, caméra « Vue », animation « Tour » (2 Ko).
const GLB_ESSAI = 'Z2xURgIAAACECAAApAUAAEpTT057ImFzc2V0Ijp7InZlcnNpb24iOiIyLjAiLCJnZW5lcmF0b3IiOiJyZXZlbC1lc3NhaSJ9LCJzY2VuZSI6MCwic2NlbmVzIjpbeyJub2RlcyI6WzAsMV19XSwibm9kZXMiOlt7Im5hbWUiOiJDdWJlIiwibWVzaCI6MH0seyJuYW1lIjoiVnVlIiwiY2FtZXJhIjowLCJ0cmFuc2xhdGlvbiI6WzIuNSwxLjUsMi41XSwicm90YXRpb24iOlstMC4xNDY0LDAuMzUzNiwwLjA2MDcsMC45MjE3XX1dLCJjYW1lcmFzIjpbeyJuYW1lIjoiVnVlIiwidHlwZSI6InBlcnNwZWN0aXZlIiwicGVyc3BlY3RpdmUiOnsieWZvdiI6MC42LCJ6bmVhciI6MC4wMSwiYXNwZWN0UmF0aW8iOjEuNX19XSwibWVzaGVzIjpbeyJwcmltaXRpdmVzIjpbeyJhdHRyaWJ1dGVzIjp7IlBPU0lUSU9OIjowLCJOT1JNQUwiOjF9LCJpbmRpY2VzIjoyLCJtYXRlcmlhbCI6MH1dfV0sIm1hdGVyaWFscyI6W3sibmFtZSI6IlJvdWdlIiwiZG91YmxlU2lkZWQiOnRydWUsInBick1ldGFsbGljUm91Z2huZXNzIjp7ImJhc2VDb2xvckZhY3RvciI6WzAuOSwwLjIsMC4xNSwxXSwibWV0YWxsaWNGYWN0b3IiOjAuMSwicm91Z2huZXNzRmFjdG9yIjowLjV9fV0sImFjY2Vzc29ycyI6W3siYnVmZmVyVmlldyI6MCwiY29tcG9uZW50VHlwZSI6NTEyNiwiY291bnQiOjI0LCJ0eXBlIjoiVkVDMyIsIm1pbiI6Wy0wLjUsMCwtMC41XSwibWF4IjpbMC41LDEsMC41XX0seyJidWZmZXJWaWV3IjoxLCJjb21wb25lbnRUeXBlIjo1MTI2LCJjb3VudCI6MjQsInR5cGUiOiJWRUMzIn0seyJidWZmZXJWaWV3IjoyLCJjb21wb25lbnRUeXBlIjo1MTIzLCJjb3VudCI6MzYsInR5cGUiOiJTQ0FMQVIifSx7ImJ1ZmZlclZpZXciOjMsImNvbXBvbmVudFR5cGUiOjUxMjYsImNvdW50IjozLCJ0eXBlIjoiU0NBTEFSIiwibWluIjpbMF0sIm1heCI6WzJdfSx7ImJ1ZmZlclZpZXciOjQsImNvbXBvbmVudFR5cGUiOjUxMjYsImNvdW50IjozLCJ0eXBlIjoiVkVDNCJ9XSwiYW5pbWF0aW9ucyI6W3sibmFtZSI6IlRvdXIiLCJzYW1wbGVycyI6W3siaW5wdXQiOjMsIm91dHB1dCI6NCwiaW50ZXJwb2xhdGlvbiI6IkxJTkVBUiJ9XSwiY2hhbm5lbHMiOlt7InNhbXBsZXIiOjAsInRhcmdldCI6eyJub2RlIjowLCJwYXRoIjoicm90YXRpb24ifX1dfV0sImJ1ZmZlcnMiOlt7ImJ5dGVMZW5ndGgiOjcwOH1dLCJidWZmZXJWaWV3cyI6W3siYnVmZmVyIjowLCJieXRlT2Zmc2V0IjowLCJieXRlTGVuZ3RoIjoyODgsInRhcmdldCI6MzQ5NjJ9LHsiYnVmZmVyIjowLCJieXRlT2Zmc2V0IjoyODgsImJ5dGVMZW5ndGgiOjI4OCwidGFyZ2V0IjozNDk2Mn0seyJidWZmZXIiOjAsImJ5dGVPZmZzZXQiOjU3NiwiYnl0ZUxlbmd0aCI6NzIsInRhcmdldCI6MzQ5NjN9LHsiYnVmZmVyIjowLCJieXRlT2Zmc2V0Ijo2NDgsImJ5dGVMZW5ndGgiOjEyfSx7ImJ1ZmZlciI6MCwiYnl0ZU9mZnNldCI6NjYwLCJieXRlTGVuZ3RoIjo0OH1dfSAgxAIAAEJJTgAAAAA/AAAAAAAAAL8AAAA/AACAPwAAAL8AAAA/AACAPwAAAD8AAAA/AAAAAAAAAD8AAAC/AAAAAAAAAD8AAAC/AACAPwAAAD8AAAC/AACAPwAAAL8AAAC/AAAAAAAAAL8AAAC/AACAPwAAAD8AAAC/AACAPwAAAL8AAAA/AACAPwAAAL8AAAA/AACAPwAAAD8AAAC/AAAAAAAAAL8AAAC/AAAAAAAAAD8AAAA/AAAAAAAAAD8AAAA/AAAAAAAAAL8AAAA/AAAAAAAAAD8AAAA/AACAPwAAAD8AAAC/AACAPwAAAD8AAAC/AAAAAAAAAD8AAAC/AAAAAAAAAL8AAAC/AACAPwAAAL8AAAA/AACAPwAAAL8AAAA/AAAAAAAAAL8AAIA/AAAAAAAAAAAAAIA/AAAAAAAAAAAAAIA/AAAAAAAAAAAAAIA/AAAAAAAAAAAAAIC/AAAAAAAAAAAAAIC/AAAAAAAAAAAAAIC/AAAAAAAAAAAAAIC/AAAAAAAAAAAAAAAAAACAPwAAAAAAAAAAAACAPwAAAAAAAAAAAACAPwAAAAAAAAAAAACAPwAAAAAAAAAAAACAvwAAAAAAAAAAAACAvwAAAAAAAAAAAACAvwAAAAAAAAAAAACAvwAAAAAAAAAAAAAAAAAAgD8AAAAAAAAAAAAAgD8AAAAAAAAAAAAAgD8AAAAAAAAAAAAAgD8AAAAAAAAAAAAAgL8AAAAAAAAAAAAAgL8AAAAAAAAAAAAAgL8AAAAAAAAAAAAAgL8AAAEAAgAAAAIAAwAEAAUABgAEAAYABwAIAAkACgAIAAoACwAMAA0ADgAMAA4ADwAQABEAEgAQABIAEwAUABUAFgAUABYAFwAAAAAAAACAPwAAAEAAAAAAAAAAAAAAAAAAAIA/AAAAAPMENT8AAAAA8wQ1PwAAAAAAAIA/AAAAADIxjSQ=';
const results = [];
// Premier écart entre deux textes (message d'un essai qui compare des documents).
const diffHint = (a, b) => {
  let i = 0;
  while (i < a.length && a[i] === b[i]) i++;
  return i >= a.length && i >= b.length ? '' : `écart à ${i} : …${a.slice(Math.max(0, i - 60), i + 80)}… / …${b.slice(Math.max(0, i - 60), i + 80)}…`;
};
// Ressources : onglets séparés (par défaut, D-221) ou panneau unique à vues (réglage « réunies »).
const assetsView = async (page, v) => {
  const id = { media: 'assets', components: 'components', styles: 'site-styles' }[v];
  if (await page.$(`.dock-tab[data-panel="${id}"]`) && !(await page.$('.assets-switch'))) { await page.click(`.dock-tab[data-panel="${id}"]`); return; }
  await page.click('.dock-tab[data-panel="assets"]'); await page.click(`.assets-switch [data-view="${v}"]`);
};
const check = (name, ok, detail = '') => {
  results.push(ok);
  console.log(`${ok ? 'ok ' : 'ÉCHEC'} ${name}${detail ? ' — ' + detail : ''}`);
};
// Essai sans objet sur ce site (fonction propre aux sites importés : fichiers de données, schéma de
// Pages CMS…) : signalé, pas compté ; couvert par les essais du cœur.
const skipped = [];
const skip = (name, why) => { skipped.push(name); console.log(`sans objet ${name} — ${why}`); };
const invoke = async (cmd, args = {}) => {
  const r = await fetch(bridge.replace(/\/$/, '') + '/__revel/invoke/' + cmd, { method: 'POST', body: JSON.stringify(args) });
  return r.json();
};

const browser = await chromium.launch();
let shotPage = null;
try {
  const page = await browser.newPage({ viewport: { width: 1440, height: 900 } });
  shotPage = page;
  const errors = [];
  page.on('pageerror', (e) => errors.push(e.message));
  page.on('console', (m) => { if (m.type() === 'error') console.log('console', m.text().slice(0, 300)); });
  await page.addInitScript(mock);
  // `syncevery=2` : synchronisation automatique (D-108) vérifiée toutes les 2 s.
  await page.goto(`${ui.replace(/\/$/, '')}/#lang=fr&theme=dark&syncevery=2&bridge=${encodeURIComponent(bridge)}`);
  // Nouveau site : dossier proposé d'après le nom, sans fenêtre du système.
  await page.click('.page-head .btn--primary');
  await page.waitForSelector('.dialog--form input');
  await page.keyboard.type('Atelier Lumière');
  await page.waitForFunction(() => /atelier-lumiere$/.test(document.querySelector('.path-value')?.textContent || ''));
  check('nouveau site : dossier proposé d\'après le nom', true, await page.textContent('.path-value'));
  // Fenêtre compacte : « Vide », un template au hasard, « Plus » qui élargit la fenêtre sur la galerie.
  await page.waitForSelector('.template-choice[data-template="random"]');
  const quick = await page.$$eval('.new-site .template-choice', (b) => b.map((x) => x.dataset.template));
  const randomId = await page.getAttribute('.template-choice[data-template="random"]', 'data-id');
  const narrowW = await page.$eval('.new-site', (f) => f.getBoundingClientRect().width);
  await page.click('.template-choice[data-template="more"]');
  await page.waitForSelector('.new-site.is-expanded .template-card');
  await page.waitForTimeout(400);
  const wideW = await page.$eval('.new-site', (f) => f.getBoundingClientRect().width);
  check('nouveau site : fenêtre compacte (Vide, template au hasard, Plus), galerie ouverte par « Plus »',
    quick.join(',') === 'blank,random,more' && !!randomId && wideW > narrowW + 300, `${randomId} · ${Math.round(narrowW)} → ${Math.round(wideW)} px`);
  // Galerie des modèles (D-128) : catégories, carte choisie, présentation du modèle.
  await page.waitForSelector('.template-card[data-template="showcase"]');
  const allCards = (await page.$$('.template-card')).length;
  await page.click('.cat-chip[data-cat="commerce"]');
  await page.waitForFunction(() => document.querySelectorAll('.template-card').length === 1);
  await page.click('.template-card[data-template="shop"]');
  const chosenName = (await page.textContent('.new-site__chosen-name')).trim();
  await page.click('.new-site__cats .cat-chip >> nth=0');
  await page.click('.template-card[data-template="showcase"]');
  await page.click('.site-bg button[data-bg="dark"]');
  check('nouveau site : galerie des modèles, catégorie, modèle et couleurs choisis', allCards === 7 && chosenName === 'Boutique'
    && (await page.getAttribute('.template-card[data-template="showcase"]', 'aria-checked')) === 'true', `${allCards} · ${chosenName}`);
  if (shots) await page.screenshot({ path: `${shots}/nouveau-site.png` });
  await page.keyboard.press('Escape');
  await page.waitForFunction(() => !document.querySelector('.dialog--form'));
  // Accueil : supprimer un site (confirmation, dossier mis à la corbeille ; simulé ici).
  {
    const card = page.locator('.site-card', { hasText: 'Maison Oka' });
    await card.hover();
    await card.locator('.site-delete').click();
    await page.waitForSelector('.dialog .btn--danger');
    const title = (await page.textContent('.dialog')).includes('Maison Oka');
    await page.click('.dialog .btn--danger');
    await page.waitForFunction(() => ![...document.querySelectorAll('.site-card')].some((c) => c.textContent.includes('Maison Oka')));
    check('accueil : site supprimé après confirmation', title);
  }
  // Dossier déposé sur l'accueil (D-122) : voile pendant le glisser ; des fichiers seuls sont
  // refusés (le dépôt d'un dossier est vérifié par les essais de l'application).
  {
    await page.evaluate(() => {
      const dt = new DataTransfer();
      dt.items.add(new File(['x'], 'notes.txt', { type: 'text/plain' }));
      window.__dt = dt;
      document.querySelector('.page').dispatchEvent(new DragEvent('dragover', { dataTransfer: dt, bubbles: true, cancelable: true }));
    });
    await page.waitForSelector('.drop-veil');
    await page.evaluate(() => document.querySelector('.page').dispatchEvent(new DragEvent('drop', { dataTransfer: window.__dt, bubbles: true, cancelable: true })));
    await page.waitForSelector('.drop-veil', { state: 'detached' });
    await page.waitForSelector('.notice--error');
    const msg = (await page.textContent('.notice--error')).trim();
    check('accueil : dépôt de fichiers montré, refusé (dossier attendu)', /dossier de site/.test(msg), msg);
    await page.click('.notice--error .icon-btn');
  }
  // Sites du compte GitHub sur un autre ordinateur (D-127) : site absent montré à part,
  // téléchargé dans le dossier des sites (devient un site connu, badge GitHub), copies mises à
  // jour par « Synchroniser » (bilan).
  {
    const gh = await browser.newPage({ viewport: { width: 1440, height: 900 } });
    gh.on('pageerror', (e) => errors.push(e.message));
    await gh.addInitScript(mock);
    await gh.goto(`${ui.replace(/\/$/, '')}/#lang=fr&theme=dark&github=matv-studio&bridge=${encodeURIComponent(bridge)}`);
    await gh.waitForSelector('.site-card--remote[data-repo="matv-studio/atelier-lumiere"]');
    const remoteOnly = (await gh.$$('.site-card--remote')).length === 1;
    await gh.waitForSelector('.site-card .site-badge:not(.site-badge--remote)');
    if (shots) await gh.screenshot({ path: `${shots}/github-sites.png` });
    const card = gh.locator('.site-card--remote[data-repo="matv-studio/atelier-lumiere"]');
    await card.hover();
    await card.locator('.gh-download').click();
    await gh.waitForSelector('.site-card--remote', { state: 'detached' });
    await gh.waitForFunction(() => [...document.querySelectorAll('.site-card.site-open')].some((c) => /Atelier Lumière/.test(c.textContent) && c.dataset.site.endsWith('atelier-lumiere')));
    check('GitHub : site absent montré, téléchargé dans le dossier des sites', remoteOnly);
    await gh.click('.gh-sync');
    await gh.waitForSelector('.gh-note');
    const note = (await gh.textContent('.gh-note')).trim();
    check('GitHub : synchronisation de toutes les copies, bilan', /1 mis à jour/.test(note), note);
    await gh.close();
  }
  // Mode simple (D-178) : classes non montrées, le réglage d'un élément qui partage ses classes
  // reste à lui ; médias lourds non signalés à la publication quand le réglage est coupé ;
  // classes activées dans les réglages de Revel, regroupement proposé au retour dans l'éditeur.
  {
    const p = await browser.newPage({ viewport: { width: 1440, height: 900 } });
    p.on('pageerror', (e) => errors.push(e.message));
    await p.addInitScript(mock);
    await p.goto(`${ui.replace(/\/$/, '')}/#lang=fr&theme=dark&simple=1&checks=1&noheavy=1&fitted=1&bridge=${encodeURIComponent(bridge)}`);
    await p.waitForSelector('.site-card');
    await p.click('.site-open');
    await p.waitForSelector('iframe.canvas-frame');
    // Vue d'ouverture (D-188) : canevas libre éteint par défaut ; barre : écrans au milieu, à droite
    // règle, zoom, volets, aide, annuler, rétablir.
    {
      const bar = await p.evaluate(() => {
        const x = (s) => { const e = document.querySelector('.editor-toolbar ' + s); return e ? e.getBoundingClientRect().left : -1; };
        const t = document.querySelector('.editor-toolbar').getBoundingClientRect(), c = document.querySelector('.toolbar-center').getBoundingClientRect();
        return { free: document.querySelector('.free-toggle').classList.contains('is-on'), side: document.querySelector('.side-toggle').classList.contains('is-on'),
          off: Math.abs((c.left + c.right) / 2 - (t.left + t.right) / 2), xs: ['.toolbar-center', '.view-menu', '.editor-zoom', '.panels-menu', '.shortcuts', '.btn-undo', '.btn-redo'].map(x) };
      });
      check('éditeur : ouvert sans canevas libre par défaut ; barre : écrans au milieu, puis règle, zoom, volets, aide, annuler, rétablir',
        !bar.free && !bar.side && bar.off <= 1 && bar.xs.every((v, i) => v >= 0 && (i === 0 || v > bar.xs[i - 1])), JSON.stringify(bar));
      await p.click('.free-toggle');
    }
    const frame = () => p.frames().find((f) => f.url().includes('rv='));
    for (let i = 0; i < 300; i++) { const f = frame(); if (f) { try { if (await f.evaluate(() => document.readyState === 'complete' && !!document.querySelector('[data-rv]'))) break; } catch {} } await p.waitForTimeout(100); }
    await p.waitForTimeout(500);
    const hidden = await p.evaluate(() => ['.dock-tab[data-panel="classes"]', '.selector-box', '.style-target-label'].every((s) => [...document.querySelectorAll(s)].every((e) => getComputedStyle(e).display === 'none')));
    // Titre ajouté, réglé, dupliqué : le second réglage ne touche que la copie (classe à elle).
    await p.frameLocator('iframe.canvas-frame').locator('h1, h2').first().click();
    const known = await frame().$$eval('h2', (l) => l.map((e) => e.getAttribute('data-rv')));
    await p.click('.dock-tab[data-panel="insert"]');
    await p.dblclick('.insert-item[data-item="insert-heading"]');
    let id = null;
    for (let i = 0; i < 100 && !id; i++) { id = await frame().$$eval('h2', (l, known) => l.map((e) => e.getAttribute('data-rv')).find((x) => !known.includes(x)) || null, known).catch(() => null); if (!id) await p.waitForTimeout(100); }
    const setSize = async (v) => { const n = p.locator('.styles [data-prop="font-size"] .nbox-input').first(); await n.click(); await n.fill(v); await n.press('Enter'); await p.waitForTimeout(600); };
    // Un élément dessiné plusieurs fois (liste, composant) compte une fois.
    const pair = () => frame().$$eval('h2', (l, known) => { const seen = new Map(); for (const e of l) { const id = e.getAttribute('data-rv'); if (!known.includes(id) && !seen.has(id)) seen.set(id, [getComputedStyle(e).fontSize, e.classList.length]); } return [...seen.values()]; }, known).catch(() => []);
    await setSize('40');
    await p.frameLocator('iframe.canvas-frame').locator(`[data-rv="${id}"]`).click();
    await p.keyboard.press('Control+d');
    for (let i = 0; i < 100 && (await pair()).length !== 2; i++) await p.waitForTimeout(100);
    await p.waitForTimeout(400);
    const before = await pair();
    await setSize('20');
    const after = await pair();
    check('mode simple : classes non montrées, réglage d\'un élément qui partage ses classes gardé pour lui (classe à lui)',
      hidden && before.length === 2 && before.every((x) => x[0] === '40px') && after.map((x) => x[0]).sort().join() === '20px,40px'
        && after.some((x) => x[1] === before[0][1] + 1), JSON.stringify([before, after]));
    if (shots) await p.screenshot({ path: `${shots}/mode-simple.png` });
    for (let i = 0; i < 10 && (await pair()).length > 0; i++) { await p.click('.editor-toolbar .btn-undo'); await p.waitForTimeout(350); }
    const gone = (await pair()).length === 0;
    await p.click('.pub-btn');
    await p.waitForSelector('.pub-pop .pub-dest');
    await p.click('.pub-foot .btn--primary');
    await p.waitForSelector('.check-group');
    const groups = await p.$$eval('.check-group', (l) => l.map((e) => e.dataset.check));
    check('médias lourds : non signalés à la publication quand le réglage est coupé (ajouts du mode simple annulés)',
      gone && groups.length === 4 && !groups.includes('heavy-image'), groups.join(','));
    // Icône que Google n'affichera pas (D-241) : groupe à part, règle en info-bulle.
    const icon = await p.$eval('.check-group[data-check="search-icon"] summary', (e) => [e.textContent.trim(), e.title]).catch(() => null);
    check('avant de publier : icône du site non affichée par Google signalée, règle (carré, 48 px) en info-bulle',
      icon && /Google/.test(icon[0]) && /48/.test(icon[1]), JSON.stringify(icon));
    await p.keyboard.press('Escape');
    await p.click('.view-tab--icon');
    await p.waitForSelector('.settings-classes');
    // Options de l'éditeur dans leur propre panneau (D-181).
    const inEditor = await p.$$eval('.settings-card[data-section="editor-options"] :is(.settings-classes, .settings-heavy, .settings-reveal)', (l) => l.length);
    check('réglages de Revel : classes, médias lourds et calques dans « Éditeur › Options »', inEditor === 3, String(inEditor));
    // Vue d'ouverture (D-188) : « tous les écrans » entraîne le canevas libre (coché, verrouillé).
    {
      const st = () => p.evaluate(() => [window.__revelSettings?.start_free, window.__revelSettings?.start_side, document.querySelector('.settings-start-free').checked, document.querySelector('.settings-start-free').disabled]);
      await p.click('label.switch:has(.settings-start-side)');
      await p.waitForFunction(() => window.__revelSettings?.start_side === true);
      const a = await st();
      await p.click('label.switch:has(.settings-start-side)');
      await p.waitForFunction(() => window.__revelSettings?.start_side === false);
      await p.click('label.switch:has(.settings-start-free)');
      await p.waitForFunction(() => window.__revelSettings?.start_free === true);
      const b = await st();
      await p.click('label.switch:has(.settings-start-free)');
      await p.waitForFunction(() => window.__revelSettings?.start_free === false);
      check('réglages de Revel : ouvrir en canevas libre, avec tous les écrans (qui entraîne le canevas libre)',
        a[1] === true && a[2] && a[3] && b[0] === true && b[1] === false && b[2] && !b[3], JSON.stringify([a, b]));
    }
    const off = await p.$eval('.settings-classes', (e) => !e.checked) && await p.$eval('.settings-heavy', (e) => !e.checked);
    if (shots) await p.screenshot({ path: `${shots}/reglages-classes.png` });
    await p.locator('.settings-classes').evaluate((e) => e.click());
    await p.click('.view-tab[data-view="view-editor"]');
    // Regroupement proposé seulement si le site a des classes de mêmes valeurs.
    const ask = await p.waitForSelector('.overlay', { timeout: 5000 }).then(() => true).catch(() => false);
    const tab = await p.evaluate(() => getComputedStyle(document.querySelector('.dock-tab[data-panel="classes"], [data-panel-item="classes"]') || document.body).display !== 'none');
    if (ask) await p.keyboard.press('Escape');
    check('réglages de Revel : classes et médias lourds coupés ; classes activées, panneau Classes de retour', off && tab, `proposition : ${ask}`);
    await p.close();
  }
  // Composants reliés au CMS (D-191) : à l'ouverture du site, la propriété « Contenu » d'un
  // composant devient une propriété par champ lu (message, une étape d'annulation) ; l'utilisation
  // règle sa source dans « Contenu » : collection, contenu, champ de chaque propriété, valeur écrite.
  {
    const wait = async (fn, ms = 12000) => { const end = Date.now() + ms; while (Date.now() < end) { try { if (await fn()) return true; } catch { /* rechargement */ } await new Promise((r) => setTimeout(r, 120)); } return false; };
    const doc0 = JSON.stringify((await invoke('edit_open')).site);
    const component = {
      id: 'fiche-e2e', name: 'Fiche e2e',
      props: [{ name: 'projet', label: 'Projet', type: 'entry', collection: 'pieces' }],
      body: [{ node: 'element', id: 'xfe2e000', tag: 'article', attrs: [{ name: 'class', value: 'fiche-e2e' }], children: [
        { node: 'element', id: 'xfe2e001', tag: 'h3', attrs: [], children: [{ node: 'out', expr: 'projet.data.title' }] },
        { node: 'element', id: 'xfe2e002', tag: 'a', attrs: [{ name: 'href', value: '{{ projet.url }}' }], children: [{ node: 'out', expr: 'projet.data.medium' }] },
      ] }],
    };
    await invoke('edit_apply', { command: { cmd: 'add_component', component }, coalesce: false });
    await invoke('edit_apply', { command: { cmd: 'insert', parent: { owner: { kind: 'page', id: 'index' }, branch: 'children' }, index: 0,
      node: { node: 'use', id: 'xfe2e0u0', component: 'fiche-e2e' } }, coalesce: false });
    const steps0 = 2;
    const p = await browser.newPage({ viewport: { width: 1440, height: 900 } });
    p.on('pageerror', (e) => errors.push(e.message));
    await p.addInitScript(mock);
    await p.goto(`${ui.replace(/\/$/, '')}/#lang=fr&theme=dark&bridge=${encodeURIComponent(bridge)}`);
    await p.waitForSelector('.site-card');
    await p.click('.site-open');
    await p.waitForSelector('iframe.canvas-frame');
    const comp = async () => (await invoke('edit_open')).site.components.find((c) => c.id === 'fiche-e2e');
    const args = async () => {
      let out = null;
      const walk = (ns) => { for (const n of ns || []) { if (n.id === 'xfe2e0u0') out = n.args || {}; for (const k of ['children', 'then', 'otherwise', 'empty']) walk(n[k]); } };
      walk((await invoke('edit_open')).site.pages.find((x) => x.id === 'index').body);
      return out;
    };
    const converted = await wait(async () => (await comp()).props.every((x) => x.type !== 'entry'));
    const c1 = await comp();
    const a1 = await args();
    const told = await p.waitForSelector('.notice--info', { timeout: 5000 }).then(() => true).catch(() => false);
    check('composants reliés au CMS : propriété « Contenu » convertie à l\'ouverture (une propriété par champ lu, utilisation reliée au premier contenu, message)',
      converted && told && c1.props.map((x) => `${x.name}:${x.type}`).join(',') === 'title:text,lien_page:link,medium:text'
        && JSON.stringify(c1.body).includes('"expr":"title"') && !JSON.stringify(c1.body).includes('projet.')
        && a1.title === '((collections.pieces)[0]).data.title' && a1.lien_page === '((collections.pieces)[0]).url',
      JSON.stringify({ converted, told, props: c1.props.map((x) => `${x.name}:${x.type}`), a1 }));
    await p.click('.notice .icon-btn');
    // Section « Contenu » de l'utilisation : collection et contenu lus dans ses valeurs.
    const fr = () => p.frames().find((f) => f.url().includes('rv='));
    await wait(async () => !!(await fr().$('.fiche-e2e')));
    await p.locator('.layers .layer', { hasText: 'Fiche e2e' }).first().click();
    await p.waitForSelector('.instance-content .content-collection');
    await p.waitForFunction(() => document.querySelector('.instance-content .content-collection')?.value === 'pieces'
      && document.querySelectorAll('.instance-content .content-entry option').length > 2);
    const row = (n) => `.instance-content .prop-row[data-prop="${n}"]`;
    const shown = await p.evaluate(([t, l]) => [document.querySelector(`${t} .prop-field-select`)?.value, document.querySelector(`${l} .prop-field-select`)?.value,
      !!document.querySelector(`${t} .prop-preview`)?.textContent.trim(), !!document.querySelector('.instance-content [data-action="cms-open-entry"]'), !document.querySelector('.styles .cms-fields')],
      [row('title'), row('lien_page')]);
    // Autre contenu : toutes les valeurs reliées le lisent.
    const second = await p.$eval('.instance-content .content-entry option:nth-child(3)', (o) => o.value);
    await p.selectOption('.instance-content .content-entry', second);
    const picked = await wait(async () => { const a = await args(); return a.title === `(collections.pieces | by_slug("${second}")).data.title` && a.medium.includes(`by_slug("${second}")`) && a.lien_page.endsWith('.url'); });
    await p.waitForFunction((v) => document.querySelector('.instance-content .content-entry')?.value === v, second);
    // Autre champ pour une propriété, puis valeur écrite.
    await p.selectOption(`${row('medium')} .prop-field-select`, 'f:title');
    const refield = await wait(async () => (await args()).medium === `(collections.pieces | by_slug("${second}")).data.title`);
    await p.waitForFunction((r) => document.querySelector(`${r} .prop-field-select`)?.value === 'f:title', row('medium'));
    await p.selectOption(`${row('medium')} .prop-field-select`, '@write');
    const written = await wait(async () => /^"/.test((await args()).medium || ''));
    await p.waitForSelector(`${row('medium')} input`);
    // Aucune collection : valeurs reliées rendues aux valeurs par défaut, valeur écrite gardée.
    await p.selectOption('.instance-content .content-collection', '');
    const none = await wait(async () => { const a = await args(); return !a.title && !a.lien_page && /^"/.test(a.medium || ''); });
    // Collection choisie de nouveau : propriétés libres reliées aux champs de même nom.
    await p.waitForFunction(() => document.querySelector('.instance-content .content-collection')?.value === '');
    await p.selectOption('.instance-content .content-collection', 'pieces');
    const again = await wait(async () => { const a = await args(); return a.title === '((collections.pieces)[0]).data.title' && a.lien_page === '((collections.pieces)[0]).url' && /^"/.test(a.medium || ''); });
    check('composants reliés au CMS : section « Contenu » (collection et contenu lus, champ et aperçu par propriété, autre contenu, autre champ, valeur écrite, aucune collection, collection de nouveau)',
      shown[0] === 'f:title' && shown[1] === '@url' && shown[2] && shown[3] && shown[4] && picked && refield && written && none && again,
      JSON.stringify({ shown, picked, refield, written, none, again, a: await args() }));
    if (shots) await p.screenshot({ path: `${shots}/composant-contenu.png` });
    // Composant ouvert : calques marqués de la propriété qui remplit l'élément ; plus de type « Contenu ».
    await p.click('[data-action="component-edit"]');
    await p.waitForSelector('.iso-bar');
    for (let i = 0; i < 6; i++) { const c = await p.$$('.layers .layer [aria-expanded="false"]'); if (!c.length) break; for (const x of c) { try { await x.click({ timeout: 300 }); } catch { /* replié entre-temps */ } } }
    const marks = await wait(async () => (await p.$$eval('.layers .layer-preview.is-prop', (l) => l.map((e) => e.textContent.trim()))).includes('Technique'));
    check('composants reliés au CMS : calques du composant marqués de la propriété qui remplit l\'élément', marks,
      JSON.stringify(await p.$$eval('.layers .layer', (l) => l.map((e) => e.textContent.trim().replace(/\s+/g, ' ')).slice(0, 12))));
    await p.close();
    // Retour à l'état d'origine.
    for (let i = 0; i < 30 && JSON.stringify((await invoke('edit_open')).site) !== doc0; i++) await invoke('edit_undo');
    check('composants reliés au CMS : tout annulé, document d\'origine', JSON.stringify((await invoke('edit_open')).site) === doc0, String(steps0));
  }
  // Import (étape 7), une boîte pour toutes les sources : dossier de pages HTML examiné puis
  // importé (bilan dans la boîte) ; export Webflow et contenus de son CMS (CSV ou API) ; site
  // lu depuis un lien (avancement, annulation) ; dépôt Git copié (site à construire signalé,
  // dossier produit importable, licence absente signalée, copie abandonnée retirée) ; fichier
  // Figma (jeton, cadres choisis) ; export WordPress (examen, images).
  {
    const openImport = async () => {
      await page.click('.page-head .toolbar .btn:has-text("Importer")');
      await page.waitForSelector('.import-dialog');
    };
    const closeSummary = async () => {
      await page.waitForSelector('.import-summary');
      await page.click('.import-close');
      await page.waitForFunction(() => !document.querySelector('.import-dialog'));
    };
    const stat = (k) => page.$eval(`.import-stat[data-stat="${k}"] .import-stat-value`, (e) => e.textContent.trim()).catch(() => null);
    await openImport();
    const tiles = await page.$$eval('.import-sources .import-tile', (l) => l.map((b) => b.dataset.source).join());
    const runOff = await page.$eval('.import-run', (b) => b.disabled);
    if (shots) await page.locator('.import-dialog').screenshot({ path: `${shots}/import-sources.png` });
    await page.evaluate(() => { window.__revelPick = 'C:\\Sites\\maquette-html'; });
    await page.click('.import-choose');
    await page.waitForSelector('.import-kind.chip--ok');
    const kind = (await page.textContent('.import-kind')).trim();
    if (shots) await page.locator('.import-dialog').screenshot({ path: `${shots}/import-dossier.png` });
    await page.click('.import-run');
    await page.waitForSelector('.import-summary');
    const pagesStat = await stat('import-stat-pages');
    const warnCount = (await page.textContent('.import-warnings summary .chip')).trim();
    const title = (await page.textContent('.import-summary h2')).trim();
    if (shots) await page.locator('.import-dialog').screenshot({ path: `${shots}/import-bilan.png` });
    await closeSummary();
    const listed = await page.locator('.site-card', { hasText: 'Maquette html' }).count();
    check('import : sources proposées, dossier examiné, importé, bilan dans la boîte',
      tiles === 'folder,link,git,figma,wordpress' && runOff && kind === 'Site HTML · 12 pages' && title === 'Site importé' && pagesStat === '12' && warnCount === '1' && listed === 1,
      `${tiles} · ${kind} · ${pagesStat} · ${warnCount}`);
    // Export Webflow : outil reconnu, fichiers CSV du CMS trouvés, ajoutés, retirés ; API.
    await openImport();
    await page.evaluate(() => { window.__revelPick = 'C:\\Sites\\export-webflow'; });
    await page.click('.import-choose');
    await page.waitForSelector('.import-cms');
    const madeWith = (await page.textContent('.import-status .import-made-with')).trim();
    const found = await page.locator('.import-file').count();
    await page.evaluate(() => { window.__revelPickFiles = ['C:\\Exports\\Atelier - Categories - 1.csv', 'C:\\Exports\\Atelier - Auteurs - 2.csv']; });
    await page.click('.import-cms-add');
    await page.waitForFunction(() => document.querySelectorAll('.import-file').length === 3);
    await page.locator('.import-file', { hasText: 'Auteurs' }).locator('.chip-remove').click();
    await page.waitForFunction(() => document.querySelectorAll('.import-file').length === 2);
    if (shots) await page.locator('.import-dialog').screenshot({ path: `${shots}/import-webflow-cms.png` });
    await page.click('.import-cms-mode button[data-mode="api"]');
    const apiOff = await page.$eval('.import-run', (b) => b.disabled);
    await page.fill('.import-wf-token', 'jeton-du-site');
    const apiOn = !(await page.$eval('.import-run', (b) => b.disabled));
    await page.click('.import-cms-mode button[data-mode="csv"]');
    await page.click('.import-run');
    await page.waitForSelector('.import-summary');
    const sent = await page.evaluate(() => window.__revelImportOptions);
    const entries = await stat('import-stat-entries');
    const forms = await stat('import-stat-forms');
    await closeSummary();
    check('import : export Webflow, contenus du CMS (fichiers CSV ajoutés, retirés ; jeton exigé pour l\'API)',
      madeWith === 'Fait avec Webflow' && found === 1 && apiOff && apiOn && sent.csv.length === 2 && !sent.webflow_token && entries === '24' && forms === '1',
      `${madeWith} · ${found} · ${JSON.stringify(sent)}`);
    // Lien : dossier créé d'après le domaine, avancement, annulation, puis import.
    await openImport();
    await page.click('.import-sources .import-tile[data-source="link"]');
    const linkOff = await page.$eval('.import-run', (b) => b.disabled);
    await page.fill('.import-link', 'https://www.studio.framer.website/');
    await page.waitForFunction(() => /studio-framer-website$/.test(document.querySelector('.import-target')?.textContent.trim() || ''));
    await page.evaluate(() => { window.__revelImportSlow = true; });
    await page.click('.import-run');
    const firstText = await page.waitForSelector('.import-progress-label').then((e) => e.textContent());
    await page.waitForFunction(() => /[1-9]\d* pages · \d+ fichiers · [\d,]+ Mo$/.test(document.querySelector('.import-progress-label')?.textContent || ''));
    const progressText = (await page.textContent('.import-progress-label')).trim();
    if (shots) await page.locator('.import-dialog').screenshot({ path: `${shots}/import-lien-lecture.png` });
    await page.click('.import-cancel');
    await page.waitForFunction(() => !document.querySelector('.import-progress'));
    const stillOpen = await page.locator('.import-dialog').count() === 1 && await page.locator('.import-error').count() === 0;
    await page.evaluate(() => { window.__revelImportSlow = false; });
    await page.click('.import-run');
    await page.waitForSelector('.import-summary');
    const framer = (await page.textContent('.import-summary .import-made-with')).trim();
    const anims = await stat('import-stat-animations');
    if (shots) await page.locator('.import-dialog').screenshot({ path: `${shots}/import-lien-bilan.png` });
    await closeSummary();
    check('import : site lu depuis un lien (avancement, annulation sans message, bilan Framer)',
      linkOff && firstText.trim() === 'Lecture du site…' && /^Lecture du site… \d+ pages · \d+ fichiers · [\d,]+ Mo$/.test(progressText) && stillOpen && framer === 'Fait avec Framer' && anims === '37',
      `${progressText} · ${framer} · ${anims}`);
    // Dépôt de l'équipe dans un dossier partagé (D-89) : choisi avec « Dossier… ».
    await openImport();
    await page.click('.import-sources .import-tile[data-source="git"]');
    await page.evaluate(() => { window.__revelPick = '\\\\NAS\\Equipe\\Sites\\vitrine.git'; });
    await page.click('.import-git-folder');
    await page.waitForFunction(() => /vitrine$/.test(document.querySelector('.import-target')?.textContent.trim() || ''));
    const nasUrl = await page.inputValue('.import-url');
    const nasRun = await page.$eval('.import-run', (b) => !b.disabled);
    await page.keyboard.press('Escape');
    await page.waitForFunction(() => !document.querySelector('.import-dialog'));
    check('import : dépôt de l\'équipe dans un dossier partagé (chemin réseau, nom du site)',
      nasUrl === '\\\\NAS\\Equipe\\Sites\\vitrine.git' && nasRun, nasUrl);
    // Dépôt Git : site à construire, sans licence ; son dossier produit s'importe.
    await openImport();
    await page.click('.import-sources .import-tile[data-source="git"]');
    await page.fill('.import-url', 'https://github.com/exemple/svelte-p3r');
    await page.waitForFunction(() => /svelte-p3r$/.test(document.querySelector('.import-target')?.textContent.trim() || ''));
    await page.click('.import-run');
    await page.waitForSelector('.import-kind.chip--warn');
    const build = (await page.textContent('.import-kind')).trim();
    const noLicense = await page.locator('.import-license').count() === 1;
    const output = (await page.textContent('.import-output')).trim();
    const help = await page.getAttribute('.import-kind', 'title');
    if (shots) await page.locator('.import-dialog').screenshot({ path: `${shots}/import-git-a-construire.png` });
    check('import : dépôt Git copié, site à construire signalé, licence absente, dossier produit proposé',
      build === 'Site à construire · SvelteKit' && noLicense && output === 'Importer « build »' && /Construire avec Revel/.test(help || ''), `${build} · ${output}`);
    // Abandon : copie retirée.
    await page.click('.import-cancel');
    await page.waitForFunction(() => !document.querySelector('.import-dialog'));
    const discarded = await page.evaluate(() => window.__revelDiscarded || []);
    check('import : copie abandonnée retirée', discarded.length === 1 && /svelte-p3r$/.test(discarded[0]), discarded.join());
    // Dossier produit importé.
    await openImport();
    await page.click('.import-sources .import-tile[data-source="git"]');
    await page.fill('.import-url', 'https://github.com/exemple/svelte-p3r');
    await page.click('.import-run');
    await page.waitForSelector('.import-output');
    await page.click('.import-output');
    await closeSummary();
    check('import : dossier produit par la construction importé', await page.locator('.site-card', { hasText: 'Build' }).count() === 1);
    // Construction par Revel (D-88) : accord (outils, dépendances, code exécuté), étapes, bilan.
    await openImport();
    await page.click('.import-sources .import-tile[data-source="git"]');
    await page.fill('.import-url', 'https://github.com/deltea/p3r-pause-menu');
    await page.click('.import-run');
    await page.waitForSelector('.import-build:not([disabled])');
    await page.waitForSelector('.import-published');
    const pub = (await page.textContent('.import-published')).trim();
    await page.click('.import-build');
    await page.waitForSelector('.import-build-panel');
    const items = await page.$$eval('.import-build-item', (l) => l.map((x) => [...x.children].map((c) => c.textContent.trim()).filter(Boolean).join(' ')));
    const risk = (await page.textContent('.import-build-risk')).trim();
    if (shots) await page.locator('.import-dialog').screenshot({ path: `${shots}/import-construire.png` });
    await page.evaluate(() => { window.__revelBuildSlow = true; });
    await page.click('.import-build-run');
    await page.waitForSelector('.import-build-progress[data-step="download"]');
    await page.waitForFunction(() => /Mo \/ 58 Mo$/.test(document.querySelector('.import-progress-label')?.textContent || ''));
    const dl = (await page.textContent('.import-progress-label')).trim();
    await page.waitForSelector('.import-build-progress[data-step="build"]');
    const buildLabel = (await page.textContent('.import-progress-label')).trim();
    if (shots) await page.locator('.import-dialog').screenshot({ path: `${shots}/import-construction.png` });
    await page.evaluate(() => { window.__revelBuildSlow = false; });
    await page.waitForSelector('.import-summary');
    const builtWarn = (await page.textContent('.import-warnings')).includes('site construit par Revel');
    await closeSummary();
    check('import : dépôt construit par Revel (site publié proposé, accord, téléchargement, construction, bilan)',
      pub === 'Importer le site publié · p3r.deltea.space'
        && items[0] === 'Node.js 24.22.0 58 Mo' && items[1] === 'Dépendances (npm) à télécharger' && /bun\.lock ignoré/.test(items[2] || '')
        && risk === 'Exécute le code du projet' && /^Téléchargement de Node\.js 24\.22\.0 · \d+ Mo \/ 58 Mo$/.test(dl)
        && buildLabel === 'Construction du site (SvelteKit)…' && builtWarn,
      `${items.join(' | ')} · ${dl} · ${buildLabel}`);
    // Site publié trouvé : importé depuis son adresse (copie retirée).
    await openImport();
    await page.click('.import-sources .import-tile[data-source="git"]');
    await page.fill('.import-url', 'https://github.com/deltea/p3r-pause-menu');
    await page.click('.import-run');
    await page.waitForSelector('.import-published');
    const before = (await page.evaluate(() => window.__revelDiscarded || [])).length;
    await page.click('.import-published');
    await page.waitForSelector('.import-summary');
    await closeSummary();
    const after = (await page.evaluate(() => window.__revelDiscarded || [])).length;
    check('import : site publié importé depuis son adresse, copie du dépôt retirée',
      after === before + 1 && await page.locator('.site-card', { hasText: 'p3r.deltea.space' }).count() === 1);
    // Échec de construction : message et journal dans la boîte.
    await openImport();
    await page.click('.import-sources .import-tile[data-source="git"]');
    await page.fill('.import-url', 'https://github.com/exemple/svelte-echec');
    await page.click('.import-run');
    await page.waitForSelector('.import-build:not([disabled])');
    await page.click('.import-build');
    await page.click('.import-build-run');
    await page.waitForSelector('.import-error .import-build-log');
    const failText = (await page.textContent('.import-error > span')).trim();
    await page.click('.import-error .import-build-log summary');
    const failLog = (await page.textContent('.import-error pre')).trim();
    await page.click('.import-cancel');
    await page.waitForFunction(() => !document.querySelector('.import-dialog'));
    check('import : échec de construction expliqué, journal affiché', failText === 'Échec de la construction (code 1).' && /Cannot find module/.test(failLog), failText);
    // Adresse d'un dossier sur GitHub : copie puis import direct de ce dossier.
    await openImport();
    await page.click('.import-sources .import-tile[data-source="git"]');
    await page.fill('.import-url', 'github.com/exemple/vitrine/tree/main/docs');
    await page.press('.import-url', 'Enter');
    await closeSummary();
    check('import : dossier nommé dans l\'adresse du dépôt, importé directement', await page.locator('.site-card', { hasText: 'Docs' }).count() === 1);
    // Adresse non reconnue : message, boîte gardée.
    await openImport();
    await page.click('.import-sources .import-tile[data-source="git"]');
    await page.fill('.import-url', 'ftp://exemple/depot');
    await page.click('.import-run');
    await page.waitForSelector('.import-dialog .import-error');
    check('import : adresse non reconnue signalée dans la boîte', (await page.textContent('.import-error')).trim() === 'Adresse de dépôt non reconnue.');
    // Figma : jeton demandé, fichier lu, cadres de la première page choisis, import des cadres
    // choisis ; jeton gardé puis oublié.
    await page.click('.import-sources .import-tile[data-source="figma"]');
    const figOff = await page.$eval('.import-run', (b) => b.disabled);
    const readLabel = (await page.textContent('.import-run')).trim();
    const figUrl = 'https://www.figma.com/design/AbCdEf1234567890/Maquette';
    await page.fill('.import-figma-url', figUrl);
    const noToken = await page.$eval('.import-run', (b) => b.disabled);
    // Champs saisis jusqu'à ce que le bouton s'active : il arrive (rarement, sur la CI) que la
    // saisie faite juste après le changement de source soit perdue ; le nombre de reprises est
    // donné dans le compte rendu pour suivre le défaut.
    let figRetries = 0;
    for (let i = 0; i < 20; i++) {
      if ((await page.inputValue('.import-figma-url')) !== figUrl) await page.fill('.import-figma-url', figUrl);
      await page.fill('.import-figma-token', 'mauvais');
      if (!(await page.$eval('.import-run', (b) => b.disabled))) break;
      figRetries++;
      await page.waitForTimeout(250);
    }
    await page.click('.import-run');
    await page.waitForSelector('.import-dialog .import-error');
    const badToken = (await page.textContent('.import-error')).trim();
    await page.fill('.import-figma-token', 'figd_essai');
    await page.click('.import-run');
    await page.waitForSelector('.import-frames');
    const count = (await page.textContent('.import-figma-count')).trim();
    const saved = await page.locator('.import-figma-saved .chip--ok').count() === 1;
    await page.locator('.import-frame', { hasText: 'Contact' }).locator('input').uncheck();
    if (shots) await page.locator('.import-dialog').screenshot({ path: `${shots}/import-figma-cadres.png` });
    await page.click('.import-run');
    await page.waitForSelector('.import-summary');
    const frames = await page.evaluate(() => window.__revelFigmaFrames);
    await closeSummary();
    await openImport();
    await page.click('.import-sources .import-tile[data-source="figma"]');
    await page.waitForSelector('.import-figma-forget');
    await page.click('.import-figma-forget');
    await page.waitForSelector('.import-figma-token');
    check('import : Figma (jeton refusé signalé, cadres lus et choisis, jeton gardé puis oublié)',
      figOff && readLabel === 'Lire le fichier' && noToken && badToken === 'Jeton Figma absent ou refusé.' && count === '3 / 4' && saved && frames.join() === '1:1,1:2',
      `${readLabel} · ${badToken} · ${count} · ${frames}${figRetries ? ` · saisie reprise ${figRetries} fois` : ''}`);
    // WordPress : fichier examiné, images non téléchargées sur demande.
    await page.click('.import-sources .import-tile[data-source="wordpress"]');
    await page.evaluate(() => { window.__revelPickFiles = ['C:\\Exports\\atelier.WordPress.2026-10-17.xml']; });
    await page.click('.import-choose-wxr');
    await page.waitForSelector('.import-wp-probe');
    const counts = (await page.textContent('.import-wp-probe')).replace(/\s+/g, ' ').trim();
    await page.waitForFunction(() => /atelier-lumen$/.test(document.querySelector('.import-target')?.textContent.trim() || ''));
    await page.click('.import-wp-media-row .switch');
    await page.waitForFunction(() => !document.querySelector('.import-wp-media').checked);
    if (shots) await page.locator('.import-dialog').screenshot({ path: `${shots}/import-wordpress.png` });
    await page.click('.import-run');
    await page.waitForSelector('.import-summary');
    const media = await page.evaluate(() => window.__revelWpMedia);
    const posts = await stat('import-stat-entries');
    await closeSummary();
    check('import : WordPress (fichier examiné, images gardées en ligne sur demande, articles repris)',
      /Atelier Lumen.*6 pages · 48 articles · 120 médias/.test(counts) && media === false && posts === '48', `${counts} · ${media} · ${posts}`);
    // Liste des sites d'origine pour la suite des essais.
    await page.reload();
    await page.waitForSelector('.site-card');
  }
  // Un clic sur un site l'ouvre dans l'éditeur.
  await page.click('.site-open');
  await page.waitForSelector('iframe.canvas-frame');
  const frameOf = () => page.frames().find((f) => f.url().includes('rv='));
  const waitFrame = async (pred, what, arg, tries = 150) => {
    for (let i = 0; i < tries; i++) {
      const f = frameOf();
      if (f) {
        try { if (await f.evaluate(pred, arg)) return f; } catch { /* rechargement en cours */ }
      }
      await page.waitForTimeout(100);
    }
    let seen = '';
    try { seen = await frameOf().evaluate(() => { const h = document.querySelector('section.hero'); return h ? [...h.attributes].map((x) => `${x.name}=${x.value}`).join(' | ') : ''; }); } catch { /* cadre absent */ }
    throw new Error('canevas : ' + what + ' — ' + seen);
  };
  let f = await waitFrame(() => document.readyState === 'complete' && !!document.querySelector('[data-rv]'), 'chargement');
  check('canevas chargé dans l\'éditeur', true, f.url());
  if (shots) await page.screenshot({ path: `${shots}/editeur-accueil.png` });

  // Sélection dans le canevas -> barre d'état.
  const h1 = page.frameLocator('iframe.canvas-frame').locator('h1').first();
  await h1.click();
  await page.waitForFunction(() => /(Page|Gabarit|Composant) /.test(document.querySelector('.editor-status')?.textContent || ''));
  const status = await page.textContent('.editor-status');
  const techs = await page.$$eval('.editor-status .node-crumb', (l) => l.map((c) => c.dataset.tech).join(' › '));
  check('clic dans le canevas : élément et propriétaire affichés', /h1|span|strong/.test(techs) && /(Page|Gabarit|Composant) /.test(status), `${status.trim().replace(/\s+/g, ' ')} (${techs})`);

  // Points de rupture : largeur du cadre.
  const bps = await page.$$('.editor-toolbar .segmented button');
  await bps[bps.length - 1].click();
  await page.waitForTimeout(300);
  const w = await page.$eval('iframe.canvas-frame', (e) => e.style.width);
  // Largeur du plus étroit des points de rupture du site.
  const narrowest = Math.min(...(await invoke('edit_open')).site.breakpoints.map((b) => b.max_width).filter(Boolean));
  check('point de rupture le plus étroit : largeur du cadre', w === `${narrowest}px`, `${w} (${narrowest})`);
  if (shots) await page.screenshot({ path: `${shots}/editeur-600.png` });
  await bps[0].click();

  // Zoom.
  await page.selectOption('.editor-zoom select', '0.5');
  await page.waitForTimeout(200);
  const tr = await page.$eval('iframe.canvas-frame', (e) => e.style.transform);
  check('zoom 50 %', tr === 'scale(0.5)', tr);
  await page.selectOption('.editor-zoom select', '');

  // Modification de style : feuille rechargée sans recharger la page.
  const doc = await invoke('edit_open');
  const selector = await f.evaluate(() => {
    const h = document.querySelector('h1');
    return h.className ? '.' + h.className.trim().split(/\s+/)[0] : 'h1';
  });
  const rule = doc.site.stylesheet.items.find((i) => i.item === 'rule' && i.selector === selector && !i.media);
  check('règle de style du titre trouvée', !!rule, `${selector} (${rule && rule.id})`);
  f = frameOf();
  await f.evaluate(() => { window.__mark = 1; });
  const before = await f.evaluate(() => getComputedStyle(document.querySelector('h1')).color);
  await page.evaluate((cmd) => window.__revelTest.apply(JSON.stringify(cmd), false),
    { cmd: 'set_decl', rule: rule.id, prop: 'color', value: 'rgb(255, 0, 0)' });
  f = await waitFrame(() => getComputedStyle(document.querySelector('h1')).color === 'rgb(255, 0, 0)', 'couleur modifiée');
  check('style modifié : appliqué en direct, sans rechargement', await f.evaluate(() => window.__mark === 1), before + ' → rgb(255, 0, 0)');
  const canUndo = await page.$eval('.editor-toolbar .btn-undo', (b) => !b.disabled);
  check('« Annuler » disponible', canUndo);

  // Annuler au clavier (focus dans l'interface).
  await page.click('.editor-status');
  await page.keyboard.press('Control+z');
  f = await waitFrame((c) => getComputedStyle(document.querySelector('h1')).color !== 'rgb(255, 0, 0)', 'couleur rétablie');
  const after = await f.evaluate(() => getComputedStyle(document.querySelector('h1')).color);
  check('Ctrl+Z : style d\'origine, toujours sans rechargement', after === before && (await f.evaluate(() => window.__mark === 1)), after);

  // Attribut modifié (classe, animation, lien…) : posé en direct, sans recharger la page.
  const h1id = await f.evaluate(() => document.querySelector('h1').getAttribute('data-rv'));
  const owner = await (async () => {
    for (const kind of ['page', 'layout', 'component']) {
      const list = kind === 'page' ? doc.site.pages : kind === 'layout' ? doc.site.layouts : doc.site.components;
      for (const o of list) if (JSON.stringify(o.body).includes(`"${h1id}"`)) return { kind, id: o.id };
    }
    return null;
  })();
  await page.evaluate((cmd) => window.__revelTest.apply(JSON.stringify(cmd), false),
    { cmd: 'set_attr', at: { owner, node: h1id }, name: 'data-essai', value: 'oui' });
  f = await waitFrame(() => document.querySelector('h1')?.getAttribute('data-essai') === 'oui', 'attribut posé');
  check('attribut modifié : posé en direct, sans rechargement', await f.evaluate(() => window.__mark === 1));
  await page.click('.editor-toolbar .btn-undo');
  f = await waitFrame(() => document.readyState === 'complete' && document.querySelector('h1') && !document.querySelector('h1').hasAttribute('data-essai'), 'annulation');
  check('attribut annulé : retiré en direct, sans rechargement', await f.evaluate(() => window.__mark === 1));
  const disk = await invoke('edit_open');
  check('annulé : document identique à l\'ouverture', JSON.stringify(disk.site) === JSON.stringify(doc.site));

  // ------------------------------------------------------------------ calques (étape 2.4)
  // Sélection dans le canevas -> ligne des calques sélectionnée et visible.
  f = frameOf();
  await page.frameLocator('iframe.canvas-frame').locator('h1').first().click({ position: { x: 24, y: 24 } });
  await page.waitForSelector('.layers .layer.is-selected');
  await page.waitForTimeout(300);
  const selLabel = (await page.textContent('.layers .layer.is-selected')).trim();
  const inView = await page.$eval('.layers .layer.is-selected', (el) => {
    const r = el.getBoundingClientRect();
    const t = el.closest('.layers-tree').getBoundingClientRect();
    return r.top >= t.top - 1 && r.bottom <= t.bottom + 1;
  });
  check('calques : élément cliqué sélectionné et visible dans l\'arbre', inView, selLabel);

  // Ligne cliquée -> sélection dans le canevas (barre d'état).
  await page.click('.layers .layer[data-tech*="section.hero"]');
  await page.waitForFunction(() => [...document.querySelectorAll('.editor-status .node-crumb')].some((c) => c.dataset.tech.startsWith('section.hero')));
  check('calques : ligne cliquée sélectionnée dans le canevas', true);
  // Masquer (Ctrl+Maj+H) : l'élément disparaît du canevas aussitôt, sans recharger ; annulé.
  await f.evaluate(() => { window.__hid = 1; });
  await page.keyboard.press('Control+Shift+H');
  f = await waitFrame(() => getComputedStyle(document.querySelector('section.hero')).display === 'none', 'calque masqué');
  check('calque masqué : caché dans le canevas, sans rechargement', await f.evaluate(() => window.__hid === 1));
  await page.click('.editor-toolbar .btn-undo');
  f = await waitFrame(() => getComputedStyle(document.querySelector('section.hero')).display !== 'none', 'calque montré');

  // Actions au survol d'un calque (12/12/2026) : masquer, dupliquer, supprimer, à la place des
  // repères ; un calque masqué garde l'œil barré, allumé au survol.
  {
    const row = '.layers .layer[data-tech*="section.hero"]';
    await page.hover(row);
    const shownActs = await page.$$eval(`${row} .layer-act`, (l) => l.map((b) => getComputedStyle(b).display !== 'none' && b.dataset.action));
    await page.click(`${row} .layer-act[data-action="layer-hide"]`);
    f = await waitFrame(() => getComputedStyle(document.querySelector('section.hero')).display === 'none', 'masqué au survol');
    await page.mouse.move(5, 5);
    const eyeKept = !!(await page.$(`${row} .layer-hidden`)) && await page.$eval(`${row} .layer-hidden`, (b) => getComputedStyle(b).display !== 'none');
    await page.hover(row);
    const eyeOn = await page.$eval(`${row} .layer-act[data-action="layer-hide"]`, (b) => b.classList.contains('is-on') && b.getAttribute('aria-label'));
    await page.click(`${row} .layer-act[data-action="layer-hide"]`);
    f = await waitFrame(() => getComputedStyle(document.querySelector('section.hero')).display !== 'none', 'montré au survol');
    check('calques : actions au survol (masquer, dupliquer, supprimer), calque masqué : œil barré gardé puis allumé au survol',
      shownActs.join(',') === 'layer-hide,layer-duplicate,layer-delete' && eyeKept && eyeOn === 'Afficher', `${shownActs} ${eyeKept} ${eyeOn}`);
    // Dupliquer et supprimer une ligne survolée (sans la choisir d'abord), puis annuler.
    const n0 = await f.evaluate(() => document.querySelectorAll('section.hero').length);
    await page.hover(row);
    await page.click(`${row} .layer-act[data-action="layer-duplicate"] >> nth=0`);
    f = await waitFrame((n) => document.querySelectorAll('section.hero').length === n + 1, 'copie au survol', n0);
    await page.click('.editor-toolbar .btn-undo');
    f = await waitFrame((n) => document.querySelectorAll('section.hero').length === n, 'copie annulée', n0);
    await page.hover(row);
    await page.click(`${row} .layer-act[data-action="layer-delete"]`);
    f = await waitFrame(() => !document.querySelector('section.hero'), 'suppression au survol');
    await page.click('.editor-toolbar .btn-undo');
    f = await waitFrame(() => !!document.querySelector('section.hero'), 'suppression annulée');
    check('calques : dupliquer et supprimer au survol, annulés', true);
  }
  // Repli (12/12/2026) : mode choisi par la flèche (« Tout replier » ou « Structure seulement »),
  // gardé ; le bouton replie selon le mode puis déplie tout au clic suivant.
  {
    const visible = () => page.$$eval('.layers .layer', (rs) => rs.map((e) => [e.dataset.tech || '', parseInt(e.dataset.depth, 10) || 0, e.querySelector('.layer-toggle:not(.is-hidden)') ? 1 : 0]));
    const all0 = await visible();
    await page.click('.layers .layers-foot [data-action="layers-fold"]'); await page.waitForTimeout(300);
    const foldedAll = await visible();
    const tip1 = await page.getAttribute('.layers .layers-foot [data-action="layers-fold"]', 'aria-label');
    await page.click('.layers .layers-foot [data-action="layers-fold"]'); await page.waitForTimeout(300);
    const reopened = await visible();
    await page.click('.layers .layers-foot [data-action="layers-fold-mode"]');
    const modes = await page.$$eval('.context-item', (l) => l.map((e) => e.textContent.trim() + (e.getAttribute('aria-checked') === 'true' ? '✓' : '')));
    await page.click('.context-item:has-text("Structure seulement")');
    await page.click('.layers .layers-foot [data-action="layers-fold"]'); await page.waitForTimeout(300);
    const struct = await visible();
    // Parent de chaque ligne visible (ligne précédente de profondeur inférieure) : un bloc de mise en page.
    // Contenu de la page (emplacement du gabarit) compris.
    const box = /^(body|div|section|header|footer|main|aside|article)\b|^Contenu de la page$/;
    const okStruct = struct.every(([, d], i) => d <= 1 || (() => { for (let j = i - 1; j >= 0; j--) if (struct[j][1] < d) return box.test(struct[j][0]) || struct[j][0] === ''; return true; })());
    await page.click('.layers .layers-foot [data-action="layers-fold-mode"]');
    const kept = await page.$$eval('.context-item[aria-checked="true"]', (l) => l.map((e) => e.textContent.trim()));
    await page.keyboard.press('Escape');
    await page.click('.layers .layers-foot [data-action="layers-fold"]'); await page.waitForTimeout(300);
    check('calques : repli « Tout replier » puis déplier ; mode « Structure seulement » (blocs de mise en page ouverts) gardé',
      foldedAll.length < all0.length && tip1 === 'Tout déplier' && reopened.length >= all0.length && modes.join('|') === 'Tout replier✓|Structure seulement'
      && struct.length > foldedAll.length && struct.length < reopened.length && okStruct && kept.join() === 'Structure seulement',
      `${all0.length} → ${foldedAll.length} → ${reopened.length} ; structure ${struct.length} ; ${modes.join('|')}`);
    // Mode remis à « Tout replier » pour les essais suivants.
    await page.click('.layers .layers-foot [data-action="layers-fold-mode"]');
    await page.click('.context-item:has-text("Tout replier")');
  }

  const docBefore = await invoke('edit_open');
  const bodyOf = (site) => JSON.stringify(site.pages.find((p) => p.id === 'index').body);
  // Dupliquer (bouton), puis annuler.
  await page.click('.layers .layers-foot .icon-btn >> nth=6');
  f = await waitFrame(() => document.querySelectorAll('section.hero').length === 2, 'section dupliquée');
  const dup = await invoke('edit_open');
  check('dupliquer : section copiée (nouveaux identifiants), sélectionnée', bodyOf(dup.site).length > bodyOf(docBefore.site).length
    && (await page.$$eval('.editor-status .node-crumb', (l) => l.some((c) => c.dataset.tech.startsWith('section.hero')))));
  await page.click('.editor-toolbar .btn-undo');
  f = await waitFrame(() => document.querySelectorAll('section.hero').length === 1, 'annulation de la copie');

  // Descendre (bouton) : la section passe après sa voisine.
  await page.click('.layers .layer[data-tech*="section.hero"]');
  const orderBefore = await f.evaluate(() => [...document.querySelector('main').children].map((e) => e.tagName + '.' + e.className.split(' ')[0]).join(','));
  await page.click('.layers .layers-foot .icon-btn >> nth=4');
  f = await waitFrame((ob) => [...document.querySelector('main').children].map((e) => e.tagName + '.' + e.className.split(' ')[0]).join(',') !== ob, 'déplacement', orderBefore);
  check('descendre : ordre modifié dans le canevas', true);
  await page.click('.editor-toolbar .btn-undo');
  f = await waitFrame((ob) => [...document.querySelector('main').children].map((e) => e.tagName + '.' + e.className.split(' ')[0]).join(',') === ob, 'annulation du déplacement', orderBefore);

  // Glisser-déposer : section.hero (repliée) déposée après la section suivante.
  await page.click('.layers .layer[data-tech*="section.hero"] .layer-toggle');
  await page.waitForTimeout(150);
  const info = await page.$$eval('.layers .layer', (rs) => rs.map((e) => [e.dataset.tech, parseInt(e.dataset.depth, 10)]));
  const si = info.findIndex(([t]) => t === 'section.hero' || t.startsWith('section.hero.'));
  const di = info.findIndex(([t, pad], i) => i > si && t.startsWith('section') && pad === info[si][1]);
  if (si >= 0 && di >= 0) {
    const rowsL = page.locator('.layers .layer');
    // Source et cible visibles ensemble (sinon le défilement pendant le glisser change la source).
    await rowsL.nth(si).evaluate((e) => e.scrollIntoView({ block: 'start' }));
    const box = await rowsL.nth(di).boundingBox();
    await rowsL.nth(si).dragTo(rowsL.nth(di), { targetPosition: { x: 40, y: box.height - 3 } });
    f = await waitFrame((ob) => [...document.querySelector('main').children].map((e) => e.tagName + '.' + e.className.split(' ')[0]).join(',') !== ob, 'glisser-déposer', orderBefore);
    check('glisser-déposer : section déplacée', true);
    await page.click('.editor-toolbar .btn-undo');
    f = await waitFrame((ob) => [...document.querySelector('main').children].map((e) => e.tagName + '.' + e.className.split(' ')[0]).join(',') === ob, 'annulation du glisser-déposer', orderBefore);
  } else {
    check('glisser-déposer : lignes trouvées', false);
  }

  // Supprimer (touche Suppr dans les calques), puis annuler.
  await page.click('.layers .layer[data-tech*="section.hero"]');
  await page.keyboard.press('Delete');
  f = await waitFrame(() => document.querySelectorAll('section.hero').length === 0, 'suppression');
  check('Suppr : section retirée, plus de sélection', !(await page.$('.layers .layer.is-selected')));
  await page.keyboard.press('Control+z');
  f = await waitFrame(() => document.querySelectorAll('section.hero').length === 1, 'annulation de la suppression');
  const docAfter = await invoke('edit_open');
  check('calques : tout annulé, document identique', JSON.stringify(docAfter.site) === JSON.stringify(docBefore.site));
  if (shots) await page.screenshot({ path: `${shots}/editeur-calques.png` });

  // ------------------------------------------------------------------ raccourcis dans le canevas (étape 2.9)
  {
    const canvas = page.frameLocator('iframe.canvas-frame');
    const baseK = await invoke('edit_open');
    // Le clic atteint l'élément le plus profond : on compte les éléments repérés.
    const marked = () => document.readyState === 'complete' && window.__revelSlot ? document.querySelectorAll('[data-rv]').length : -1;
    const count = await frameOf().evaluate(marked);
    await canvas.locator('h1').first().click({ position: { x: 24, y: 24 } });
    await page.waitForSelector('.layers .layer.is-selected');
    await page.keyboard.press('Delete');
    f = await waitFrame((n) => document.readyState === 'complete' && window.__revelSlot && document.querySelectorAll('[data-rv]').length < n, 'Suppr dans le canevas', count);
    check('Suppr dans le canevas : élément retiré', true);
    await page.waitForFunction(() => /Enregistré à \d\d:\d\d/.test(document.querySelector('.save-state')?.textContent || ''));
    check('état d\'enregistrement affiché', true, (await page.textContent('.save-state')).trim());
    await canvas.locator('main').first().click();
    await page.keyboard.press('Control+z');
    f = await waitFrame((n) => document.readyState === 'complete' && window.__revelSlot && document.querySelectorAll('[data-rv]').length === n, 'Ctrl+Z dans le canevas', count);
    check('Ctrl+Z dans le canevas : élément rétabli', true);
    await canvas.locator('h1').first().click({ position: { x: 24, y: 24 } });
    await page.waitForSelector('.layers .layer.is-selected');
    console.log('sélection avant Ctrl+D :', (await page.textContent('.layers .layer.is-selected')).trim().replace(/\s+/g, ' '));
    await page.keyboard.press('Control+d');
    f = await waitFrame((n) => document.readyState === 'complete' && window.__revelSlot && document.querySelectorAll('[data-rv]').length > n, 'Ctrl+D dans le canevas', count);
    check('Ctrl+D dans le canevas : élément dupliqué', true);
    await page.click('.editor-toolbar .btn-undo');
    f = await waitFrame((n) => document.readyState === 'complete' && window.__revelSlot && document.querySelectorAll('[data-rv]').length === n, 'annulation de Ctrl+D', count);
    await canvas.locator('h1').first().click({ position: { x: 24, y: 24 } });
    await page.waitForSelector('.layers .layer.is-selected');
    await page.keyboard.press('Escape');
    await page.waitForFunction(() => !document.querySelector('.layers .layer.is-selected'));
    check('Échap dans le canevas : sélection retirée', true);
    const docK = await invoke('edit_open');
    check('raccourcis : tout annulé, document identique', JSON.stringify(docK.site) === JSON.stringify(baseK.site));
  }


  // ------------------------------------------------------------------ réglages et ajout (étape 2.5)
  const base25 = await invoke('edit_open');
  const nodeById = (site, id) => {
    let found = null;
    const walk = (nodes) => { for (const n of nodes || []) { if (found) return; if ((n.id || (n.image && n.image.id)) === id) { found = n; return; } walk(n.children); walk(n.then); walk(n.otherwise); walk(n.empty); } };
    for (const o of [...site.pages, ...site.layouts, ...site.components]) walk(o.body);
    return found;
  };
  await page.click('.layers .layer[data-tech*="section.hero"]');
  // Réglages de l'élément : rubrique « Paramètres avancés » de l'onglet Styles.
  await page.click('.dock-tab[data-panel="styles"]');
  await page.click('.advanced-settings > summary');
  await page.waitForFunction(() => document.querySelector('.advanced-settings .field select.input')?.value === 'section');
  check('réglages : balise de l\'élément sélectionné (paramètres avancés de l\'onglet Styles)', !(await page.$('.dock-tab[data-panel="settings"]')));
  const secId = await f.evaluate(() => document.querySelector('section.hero').getAttribute('data-rv'));
  // Identifiant (Entrée).
  const idInput = page.locator('.advanced-settings .field >> nth=1').locator('input');
  await idInput.fill('essai-id');
  await idInput.press('Enter');
  f = await waitFrame(() => !!document.querySelector('section#essai-id'), 'identifiant');
  check('réglages : identifiant écrit dans la page', true);
  // Classe ajoutée puis retirée (pastilles de l'onglet Styles).
  await page.fill('.dock-panel[data-panel="styles"] .selector-add', 'essai-classe');
  await page.press('.dock-panel[data-panel="styles"] .selector-add', 'Enter');
  f = await waitFrame(() => document.querySelector('section.hero')?.classList.contains('essai-classe'), 'classe ajoutée');
  const cls = nodeById((await invoke('edit_open')).site, secId).attrs.find((a) => a.name === 'class').value;
  check('réglages : classe ajoutée', cls.split(' ').includes('essai-classe') && cls.split(' ')[0] === 'hero', cls);
  await page.click('.dock-panel[data-panel="styles"] .sel-chip:has(.sel-chip-name:text-is("essai-classe")) .sel-chip-x');
  f = await waitFrame(() => !document.querySelector('section.hero')?.classList.contains('essai-classe'), 'classe retirée');
  check('réglages : classe retirée', true);
  // Classes proposées à l'ajout (D-120) : liste au focus (sans les classes de l'élément), filtrée
  // par la saisie, « Créer » pour un nom nouveau ; Échap ferme.
  {
    const add = '.dock-panel[data-panel="styles"] .selector-add';
    await page.click(add);
    await page.waitForSelector('.class-suggest .class-suggest-item[data-class]');
    const sugg = await page.$$eval('.class-suggest .class-suggest-item[data-class]', (els) => els.map((e) => e.dataset.class));
    await page.fill(add, 'zz-nouvelle');
    await page.waitForSelector('.class-suggest .is-create[data-create="zz-nouvelle"]');
    await page.fill(add, '');
    await page.press(add, 'Escape');
    await page.waitForSelector('.class-suggest', { state: 'detached' });
    check('classes proposées : liste au focus (sans celles de l\'élément), création d\'un nom nouveau, Échap',
      sugg.length > 0 && !sugg.includes('hero'), sugg.slice(0, 4).join(', '));
    // État (D-120) : une section n'a que Normal et Survol (et les états déjà réglés).
    await page.click('.dock-panel[data-panel="styles"] .state-btn');
    await page.waitForSelector('.state-pop .state-item');
    const st = await page.$$eval('.state-pop .state-item', (els) => els.map((e) => e.dataset.state));
    check('état : Normal et Survol pour une section, pas d\'état propre aux liens ni aux accordéons',
      st[0] === '' && st[1] === ':hover' && !st.includes('[aria-current="page"]') && !st.includes('[open]'), st.join(' | '));
    await page.click('.state-pop .state-item[data-state=":hover"]');
    await page.waitForSelector('.dock-panel[data-panel="styles"] .state-btn.is-active');
    await page.click('.dock-panel[data-panel="styles"] .state-btn');
    await page.click('.state-pop .state-item[data-state=""]');
    await page.waitForSelector('.dock-panel[data-panel="styles"] .state-btn:not(.is-active)');
  }

  // Ajouter un titre dans la section sélectionnée.
  await page.click('.dock-tab[data-panel="insert"]');
  await page.dblclick('.insert-item:has-text("Titre")');
  f = await waitFrame(() => [...document.querySelectorAll('section.hero h2')].some((h) => h.textContent === 'Nouveau titre'), 'titre ajouté');
  await page.waitForFunction(() => document.querySelector('.editor-status .node-crumb.is-on')?.dataset.tech === 'h2');
  check('ajouter : titre inséré dans la section, sélectionné', true);
  // Recherche dans le panneau Ajouter (D-159) : nom ou description, sans accents.
  {
    // « accordeon » sans accent : l'accordéon seul (l'interrupteur n'est plus dans Ajouter, D-209).
    await page.fill('.insert-search-input', 'accordeon');
    await page.waitForFunction(() => document.querySelectorAll('.insert-item').length === 1, null, { timeout: 8000 })
      .catch(async (e) => { console.log('ajouter : éléments', await page.$$eval('.insert-item', (l) => l.map((x) => x.dataset.item))); throw e; });
    const only = await page.$eval('.insert-item', (e) => e.dataset.item);
    await page.fill('.insert-search-input', 'carre');
    const none = await page.$$eval('.insert-item', (l) => l.length);
    await page.fill('.insert-search-input', '');
    await page.waitForFunction(() => document.querySelectorAll('.insert-item').length > 20);
    check('ajouter : recherche sans accents (l\'accordéon seul ; texte riche et liste retirés)',
      only === 'insert-accordion' && !(await page.$('.insert-item[data-item="insert-rich-text"], .insert-item[data-item="insert-list"]')), `${only} · ${none}`);
  }
  // Défilement (D-123) : éléments réglés depuis Styles ; « Ajouter une image » en ajoute un.
  await page.dblclick('.insert-item[data-item="insert-ticker"]');
  await page.waitForSelector('.dock-panel[data-panel="styles"] .items-list .items-row');
  {
    const n0 = await page.$$eval('.items-list .items-row', (r) => r.length);
    await page.click('.dock-panel[data-panel="styles"] [data-action="ticker-add-image"]');
    await page.waitForSelector('.picker-tile');
    const url = await page.getAttribute('.picker-tile >> nth=0', 'data-url');
    await page.click('.picker-tile >> nth=0');
    await page.waitForFunction((n) => document.querySelectorAll('.items-list .items-row').length === n + 1, n0);
    const last = await page.$$eval('.items-list .items-row .items-thumb img', (l) => (l.length ? l[l.length - 1].getAttribute('src') : ''));
    check('défilement : éléments listés dans Styles, image ajoutée à la fin', n0 > 0 && last.endsWith(url.replace(/^\//, '')), `${n0} → ${n0 + 1} (${url})`);
  }
  // Carrousel (D-174) : outil fermé, une ligne dans les calques (marque de l'outil) ; images,
  // fonction et commandes réglées dans Styles, sans champ « Texte » ; tout annulé ensuite.
  {
    const known = await frameOf().evaluate(() => [...document.querySelectorAll('[data-revel-slider]')].map((e) => e.getAttribute('data-rv')));
    await page.click('.dock-tab[data-panel="insert"]');
    await page.dblclick('.insert-item[data-item="insert-carousel"]');
    await page.waitForSelector('.dock-panel[data-panel="styles"] .carousel-settings[data-carousel="images"]');
    let steps = 1;
    const state = () => frameOf().evaluate((known) => {
      const s = [...document.querySelectorAll('[data-revel-slider]')].find((e) => !known.includes(e.getAttribute('data-rv')));
      if (!s) return null;
      return { count: !s.querySelector('[data-revel-count]').hidden, dots: !s.querySelector('[data-revel-dots]').hidden,
        layout: s.getAttribute('data-revel-layout') || '', pos: s.getAttribute('data-revel-controls'),
        n: s.querySelector('[data-revel-track]').children.length };
    }, known);
    const stateIs = async (pred, what) => { for (let i = 0; i < 100; i++) { const st = await state().catch(() => null); if (st && pred(st)) return st; await page.waitForTimeout(100); } throw new Error('carrousel : ' + what); };
    const s0 = await stateIs((st) => st.n === 3, 'inséré');
    const noText = (await page.$('.dock-panel[data-panel="styles"] .text-fields')) === null;
    const thumbs = await page.$$eval('.carousel-settings .items-list .items-row', (r) => r.length);
    await page.click('.dock-tab[data-panel="layers"]');
    await page.waitForSelector('.layers .layer.is-selected .layer-tool');
    const parts = await page.$$eval('.layers .layer', (l) => l.filter((x) => /carrousel__|Précédente|Suivante/.test(x.textContent)).length);
    check('carrousel : trois images vides, compteur montré, une ligne dans les calques, pas de champ « Texte »',
      s0.count && !s0.dots && s0.pos === 'bottom' && noText && thumbs === 3 && parts === 0, `${s0.n} images · ${thumbs} vignettes · ${parts} partie(s) dans les calques`);
    await page.click('.carousel-controls [data-row="carousel-count"] .switch');
    await stateIs((st) => !st.count, 'compteur caché'); steps++;
    await page.click('.carousel-controls [data-row="carousel-dots"] .switch');
    await stateIs((st) => st.dots, 'points montrés'); steps++;
    await page.selectOption('.carousel-controls [data-row="carousel-position"] select', 'top');
    await stateIs((st) => st.pos === 'top', 'commandes au-dessus'); steps++;
    await page.click('.carousel-mode [data-mode="carousel-mosaic"]');
    const s1 = await stateIs((st) => st.layout === 'mosaic', 'mosaïque'); steps++;
    await page.waitForSelector('.dock-panel[data-panel="styles"] .carousel-settings[data-carousel="mosaic"]');
    const mosaicRows = await page.$$eval('.carousel-layout .style-row', (l) => l.map((r) => r.dataset.row).join(','));
    check('carrousel : compteur, points et position réglés par le panneau, fonction « Mosaïque » (colonnes, bouton « +N »)',
      !s1.count && s1.dots && /carousel-cols,carousel-more/.test(mosaicRows) && (await page.$('.carousel-controls')) === null, mosaicRows);
    if (shots) await page.screenshot({ path: `${shots}/carrousel.png` });
    for (let i = 0; i < steps; i++) { await page.click('.editor-toolbar .btn-undo'); await page.waitForTimeout(250); }
    for (let i = 0; i < 100 && await state().catch(() => null); i++) await page.waitForTimeout(100);
    check('carrousel : tout annulé', (await state().catch(() => null)) === null);
  }
  // Outils fermés (D-176) : onglets, accordéon, barre de navigation réglés dans leur panneau
  // (lignes renommées sur place, ordre, départ), sans champ « Texte » ; tout annulé ensuite.
  {
    const STY = '.dock-panel[data-panel="styles"]';
    const undo = async (n) => { for (let i = 0; i < n; i++) { await page.click('.editor-toolbar .btn-undo'); await page.waitForTimeout(250); } };
    const insert = async (item, sel) => {
      const known = await frameOf().evaluate((sel) => [...document.querySelectorAll(sel)].map((e) => e.getAttribute('data-rv')), sel);
      await page.click('.dock-tab[data-panel="insert"]');
      await page.dblclick(`.insert-item[data-item="${item}"]`);
      for (let i = 0; i < 100; i++) {
        const id = await frameOf().evaluate(([sel, known]) => [...document.querySelectorAll(sel)].map((e) => e.getAttribute('data-rv')).find((x) => !known.includes(x)) || null, [sel, known]).catch(() => null);
        if (id) return id;
        await page.waitForTimeout(100);
      }
      throw new Error('outil : ' + item + ' inséré');
    };
    const inTool = (id, fn, arg) => frameOf().$eval(`[data-rv="${id}"]`, fn, arg);
    const toolIs = async (id, fn, what) => { for (let i = 0; i < 100; i++) { const v = await inTool(id, fn).catch(() => null); if (v) return v; await page.waitForTimeout(100); } throw new Error('outil : ' + what); };
    const rename = async (sel, text) => { await page.fill(sel, text); await page.locator(sel).blur(); };
    // Liste d'éléments unique (D-211) : double-clic sur le nom ou le détail, saisie, Entrée.
    const renameRow = async (list, i, text) => {
      await page.locator(`${list} .items-row`).nth(i).locator('.items-name').dblclick();
      await page.fill(`${list} .items-rename`, text); await page.press(`${list} .items-rename`, 'Enter');
    };
    const metaRow = async (list, i, text) => {
      await page.locator(`${list} .items-row`).nth(i).locator('.items-target').dblclick();
      await page.fill(`${list} .items-meta-edit`, text); await page.press(`${list} .items-meta-edit`, 'Enter');
    };
    // Onglets : renommer, déplacer, onglet ouvert au départ.
    {
      const id = await insert('insert-tabs', '[data-revel-tabs]');
      await page.waitForSelector(`${STY} .items-list[data-list="items-tabs"] .items-row >> nth=1`);
      const noText = (await page.$(`${STY} .text-fields`)) === null;
      let steps = 1;
      await renameRow(`${STY} .items-list[data-list="items-tabs"]`, 0, 'Tarifs');
      await toolIs(id, (e) => e.querySelector('[data-revel-tab]').textContent.trim() === 'Tarifs', 'onglet renommé'); steps++;
      // Déplacé par la poignée (D-200), au clavier : flèche bas.
      await page.focus(`${STY} .items-list[data-list="items-tabs"] .items-row >> nth=0 >> .sort-grip`);
      await page.keyboard.press('ArrowDown');
      await toolIs(id, (e) => { const t = [...e.querySelectorAll('[data-revel-tab]')].map((x) => x.textContent.trim()); return t[1] === 'Tarifs' && e.querySelectorAll('[data-revel-panel]').length === 2; }, 'onglet déplacé'); steps++;
      await page.selectOption(`${STY} [data-row="tabs-start"] select`, '2');
      await toolIs(id, (e) => /(^| )start=2( |$)/.test(e.getAttribute('data-revel-tabs')), 'onglet de départ'); steps++;
      check('onglets : renommé dans la liste, déplacé avec son panneau, onglet ouvert au départ, pas de champ « Texte »', noText);
      await undo(steps);
    }
    // Accordéon : trois volets, renommer, un seul ouvert, ouvert au départ, ajouter.
    {
      const id = await insert('insert-accordion', '[data-revel-accordion]');
      await page.waitForSelector(`${STY} .accordion-settings .items-row >> nth=2`);
      const noText = (await page.$(`${STY} .text-fields`)) === null;
      let steps = 1;
      await renameRow(`${STY} .accordion-settings .items-list`, 0, 'Livraison');
      await toolIs(id, (e) => e.querySelector('summary').textContent.trim() === 'Livraison', 'volet renommé'); steps++;
      await page.click(`${STY} .accordion-settings [data-row="accordion-single"] .switch`);
      await toolIs(id, (e) => [...e.querySelectorAll(':scope > details')].every((d) => d.getAttribute('name')), 'un seul ouvert'); steps++;
      await page.selectOption(`${STY} .accordion-settings [data-row="accordion-start"] select`, '2');
      await toolIs(id, (e) => { const d = [...e.querySelectorAll(':scope > details')]; return d[1].hasAttribute('open') && !d[0].hasAttribute('open'); }, 'volet ouvert au départ'); steps++;
      await page.click(`${STY} .accordion-settings [data-action="accordion-add"]`);
      await toolIs(id, (e) => e.querySelectorAll(':scope > details').length === 4, 'volet ajouté'); steps++;
      const icon = await inTool(id, (e) => e.querySelectorAll('summary svg[data-icon="chevron-bas"]').length);
      await page.click('.dock-tab[data-panel="layers"]');
      await page.waitForSelector('.layers .layer.is-selected .layer-tool');
      check('accordéon : volets listés (renommé, ajouté), un seul ouvert à la fois, volet ouvert au départ, icône dans chaque titre',
        noText && icon === 4, `${icon} icônes`);
      // D-220 : volet fermé choisi (liste des volets) : ouvert dans le canevas le temps de la
      // sélection, refermé quand elle en sort ; le contenu glisse sur le site (`::details-content`).
      await page.click('.dock-tab[data-panel="styles"]');
      await page.click(`${STY} .accordion-settings .items-row >> nth=2`);
      const shownOpen = await toolIs(id, (e) => { const d = [...e.querySelectorAll(':scope > details')]; return d[2].open && !d[0].open; }, 'volet choisi ouvert dans le canevas').catch(() => false);
      await page.keyboard.press('Escape');
      const closedAgain = await toolIs(id, (e) => !e.querySelectorAll(':scope > details')[2].open, 'volet refermé').catch(() => false);
      const slide = await frameOf().evaluate(() => [...document.querySelectorAll('style[data-revel-tools]')].some((x) => x.textContent.includes('::details-content{display:grid;')));
      check('accordéon : volet fermé choisi ouvert dans le canevas puis refermé, contenu qui glisse', shownOpen && closedAgain && slide,
        `ouvert ${shownOpen}, refermé ${closedAgain}, glissement ${slide}`);
      await undo(steps);
    }
    // Barre de navigation : marque, largeur de repli, bouton du menu en icône.
    {
      const id = await insert('insert-navbar', 'nav[data-revel-base="navbar"]');
      await page.waitForSelector(`${STY} .navbar-settings [data-row="navbar-brand"] input`);
      const noText = (await page.$(`${STY} .text-fields`)) === null;
      let steps = 1;
      await rename(`${STY} .navbar-settings [data-row="navbar-brand"] input`, 'Atelier');
      await toolIs(id, (e) => e.querySelector(':scope > a').textContent.trim() === 'Atelier', 'marque renommée'); steps++;
      await page.selectOption(`${STY} .navbar-settings [data-row="navbar-collapse"] select`, 'tablet');
      await toolIs(id, (e) => e.getAttribute('data-revel-collapse') === 'tablet', 'repli sur tablette'); steps++;
      const toggle = await inTool(id, (e) => { const b = e.querySelector('[data-revel-part="toggle"]'); return !!b.querySelector('svg[data-icon="menu"]') && !!b.getAttribute('aria-label') && !b.textContent.trim(); });
      // Menu montré ouvert dans le canevas, sans rien écrire dans le site.
      await page.click(`${STY} .navbar-settings [data-row="navbar-open"] .switch`);
      await toolIs(id, (e) => e.classList.contains('is-open'), 'menu montré ouvert');
      await page.click(`${STY} .navbar-settings [data-row="navbar-open"] .switch`);
      await toolIs(id, (e) => !e.classList.contains('is-open'), 'menu refermé');
      check('barre de navigation : marque réglée au panneau, menu replié sur tablette, bouton du menu en icône', noText && toggle);
      await undo(steps);
    }
    // Filtres de liste : boutons listés (texte, valeur), ordre.
    {
      const id = await insert('insert-filters', '[data-revel-filters]');
      await page.waitForSelector(`${STY} .items-list[data-list="filters-buttons"] .items-row >> nth=2`);
      let steps = 1;
      await metaRow(`${STY} .items-list[data-list="filters-buttons"]`, 1, 'films');
      await toolIs(id, (e) => e.querySelectorAll('[data-revel-filter]')[1].getAttribute('data-revel-filter') === 'films', 'valeur du filtre'); steps++;
      await page.focus(`${STY} .items-list[data-list="filters-buttons"] .items-row >> nth=1 >> .sort-grip`);
      await page.keyboard.press('ArrowDown');
      await toolIs(id, (e) => e.querySelectorAll('[data-revel-filter]')[2].getAttribute('data-revel-filter') === 'films', 'filtre déplacé'); steps++;
      check('filtres de liste : valeur réglée dans la liste, bouton déplacé', true);
      await undo(steps);
    }
    // Lecteur vidéo : couverture, icône et nom du bouton réglés au panneau.
    {
      await page.click('.dock-tab[data-panel="insert"]');
      await page.dblclick('.insert-item[data-item="insert-video"]');
      await page.waitForSelector(`${STY} .tool-function [data-fn="fn-video-player"]`);
      await page.click(`${STY} .tool-function [data-fn="fn-video-player"]`);
      await page.waitForSelector(`${STY} .player-settings [data-row="player-label"] input`);
      const rows = await page.$$eval(`${STY} .player-settings .style-row`, (l) => l.map((r) => r.dataset.row).join(','));
      await rename(`${STY} .player-settings [data-row="player-label"] input`, 'Voir le film');
      const f2 = await waitFrame(() => !!document.querySelector('[data-revel-base="video-player"] [aria-label="Voir le film"]'), 'nom du bouton de lecture');
      const cover = (await page.$(`${STY} .insp-group[data-role="widget-image"]`)) !== null;
      check('lecteur vidéo : couverture, icône et nom du bouton au panneau', !!f2 && cover && rows === 'player-style,player-icon,player-label', rows);
      await undo(3);
    }
  }
  await page.click('.dock-tab[data-panel="layers"]');

  // D-179 : champs CMS d'une utilisation reliée à un contenu (repliés, grisés, remplacés sur
  // l'utilisation puis rendus), touche « . » du pavé numérique, gabarit partagé ouvert depuis
  // Pages, branche d'une condition montrée dans le canevas ; tout annulé ensuite.
  {
    const until = async (fn, ms = 10000) => {
      const end = Date.now() + ms;
      while (Date.now() < end) {
        try { if (await fn()) return true; } catch { /* cadre rechargé */ }
        await page.waitForTimeout(100);
      }
      return false;
    };
    const doc0 = JSON.stringify((await invoke('edit_open')).site);
    const slug = 'aurora';
    const component = {
      id: 'carte-e2e', name: 'Carte e2e',
      props: [{ name: 'projet', label: 'Projet', type: 'entry', collection: 'pieces' }],
      body: [{ node: 'element', id: 'xce2e000', tag: 'article', attrs: [{ name: 'class', value: 'carte-e2e' }], children: [
        { node: 'element', id: 'xce2e001', tag: 'h3', attrs: [], children: [{ node: 'out', expr: 'projet.data.title' }] },
        { node: 'element', id: 'xce2e002', tag: 'p', attrs: [], children: [{ node: 'out', expr: 'projet.data.title' }] },
      ] }],
    };
    await invoke('edit_apply', { command: { cmd: 'add_component', component }, coalesce: false });
    await invoke('edit_apply', { command: { cmd: 'insert', parent: { owner: { kind: 'page', id: 'index' }, branch: 'children' }, index: 0,
      node: { node: 'use', id: 'xue2e000', component: 'carte-e2e', args: { projet: `collections.pieces | by_slug("${slug}")` } } }, coalesce: false });
    const texts = () => frameOf().evaluate(() => [...document.querySelectorAll('.carte-e2e h3, .carte-e2e p')].map((e) => e.textContent.trim()));
    await until(async () => (await texts()).filter(Boolean).length === 2, 15000);
    const title = (await texts())[0];
    await page.click('.dock-tab[data-panel="layers"]');
    await until(async () => (await page.locator('.layers .layer', { hasText: 'Carte e2e' }).count()) > 0);
    await page.locator('.layers .layer', { hasText: 'Carte e2e' }).first().click();
    await page.waitForSelector('.dock-panel[data-panel="styles"] .cms-fields');
    // Dépliés d'emblée depuis D-184 (maquette validée), avec le bouton vers la fiche du CMS.
    const shown = (await page.$eval('.cms-fields', (d) => d.open)) && !!(await page.$('.cms-fields [data-action="cms-open-entry"]'));
    const fields = await page.$$eval('.cms-field', (l) => l.map((e) => [e.dataset.field, e.querySelector('textarea').readOnly, e.querySelector('textarea').value]));
    const freeHidden = (await page.$$eval('.dock-panel[data-panel="styles"] .text-fields .text-field', (l) => l.length)) === 0;
    check('champs CMS : montrés, un champ par valeur lue (sortie répétée une fois), grisés, absents des textes libres',
      shown && fields.length === 1 && fields[0][1] === true && fields[0][2] === title && !!title && freeHidden, JSON.stringify(fields));
    await page.click('.cms-field .cms-field-override');
    await page.fill('.cms-field textarea', 'Remplacé e2e');
    await page.press('.cms-field textarea', 'Enter');
    const replaced = await until(async () => (await texts()).every((t) => t === 'Remplacé e2e'));
    // Marque « remplacé » sans resélection : le canevas renvoie les textes de la sélection après
    // chaque mise à jour (audit P16).
    const marked = !!(await page.waitForSelector('.cms-field.is-overridden', { timeout: 8000 }).catch(() => null));
    check('champs CMS : marque « remplacé » dès la mise à jour du canevas (P16)', marked);
    const entryKept = (await invoke('edit_open')).site.components.find((c) => c.id === 'carte-e2e').props.length === 2;
    check('champs CMS : valeur remplacée sur l\'utilisation (toutes ses sorties), contenu inchangé', replaced && entryKept);
    if (shots) {
      for (const t of ['dark', 'light']) {
        await page.evaluate((v) => document.documentElement.setAttribute('data-theme', v), t);
        await page.waitForTimeout(300);
        await page.locator('.dock-panel[data-panel="styles"]').screenshot({ path: `${shots}/champs-cms-${t}.png` });
      }
      await page.evaluate(() => document.documentElement.setAttribute('data-theme', 'dark'));
    }
    await page.click('.cms-field .cms-field-reset');
    const back = await until(async () => (await texts()).every((t) => t === title));
    await page.waitForSelector('.cms-field:not(.is-overridden)');
    check('champs CMS : rendu au contenu, de nouveau remplaçable', back && !!(await page.$('.cms-field .cms-field-override')));
    // Touche « . » : calque sélectionné amené à l'écran (souris sur les calques), élément
    // amené à l'écran dans le canevas (souris sur le canevas).
    await page.evaluate(() => {
      const sc = [...document.querySelectorAll('.dock-panel[data-panel="layers"] *')].find((e) => e.scrollHeight > e.clientHeight + 40);
      if (sc) sc.scrollTop = sc.scrollHeight;
    });
    await page.hover('.dock-panel[data-panel="layers"]');
    await page.keyboard.press('NumpadDecimal');
    const layerSeen = await until(() => page.$eval('.layers .layer.is-selected', (e) => {
      const r = e.getBoundingClientRect();
      const box = e.closest('.dock-panel').getBoundingClientRect();
      return r.top >= box.top && r.bottom <= box.bottom;
    }));
    await frameOf().evaluate(() => window.scrollTo(0, document.body.scrollHeight));
    await page.hover('iframe.canvas-frame');
    await page.keyboard.press('NumpadDecimal');
    const canvasSeen = await until(() => frameOf().evaluate(() => {
      const r = document.querySelector('.carte-e2e').getBoundingClientRect();
      return r.bottom > 0 && r.top < innerHeight;
    }));
    check('touche « . » : calque puis élément amenés à l\'écran selon la souris', layerSeen && canvasSeen);
    // Propriété « Couleur » (D-184) : ajoutée dans le composant ouvert, sa valeur est une couleur
    // du site choisie par l'utilisation, proposée au sélecteur de couleur du composant.
    {
      const compNow = async () => (await invoke('edit_open')).site.components.find((c) => c.id === 'carte-e2e');
      await page.locator('.layers .layer', { hasText: 'Carte e2e' }).first().click();
      await page.click('[data-action="component-edit"]');
      await page.waitForSelector('.component-props-head button');
      await page.click('.component-props-head button');
      await page.waitForSelector('.ctx-menu');
      await page.click('.ctx-menu .menu-item:has-text("Couleur")');
      await until(async () => (await compNow()).props.some((p) => p.type === 'color'));
      const cprop = (await compNow()).props.find((p) => p.type === 'color');
      const rootStyle = ((await compNow()).body[0].attrs.find((a) => a.name === 'style') || {}).value || '';
      const names = await page.$$eval(`.prop-def[data-prop="${cprop.name}"] select option`, (o) => o.map((x) => x.value).filter(Boolean));
      check('propriété couleur : ajoutée avec une couleur du site par défaut, portée par l\'élément racine',
        names.length > 1 && names.includes(cprop.default) && rootStyle.includes(`--${cprop.name}: var(--{{ ${cprop.name} }})`), `${cprop.default} | ${rootStyle}`);
      await page.frameLocator('iframe.canvas-frame').locator('.carte-e2e h3').first().click();
      await page.locator('.style-row[data-prop="color"] .color-swatch').click();
      await page.waitForSelector('.cp-plane');
      await page.click('.cp-swatch.is-var[title="Couleur"]');
      const ruled = await until(async () => JSON.stringify((await invoke('edit_open')).site.stylesheet).includes(`var(--${cprop.name})`));
      check('propriété couleur : proposée par le sélecteur de couleur du composant', ruled);
      await page.keyboard.press('Escape');
      await page.click('.comp-back');
      await until(async () => (await page.locator('.layers .layer', { hasText: 'Carte e2e' }).count()) > 0);
      await page.locator('.layers .layer', { hasText: 'Carte e2e' }).first().click();
      await page.waitForSelector(`.prop-row[data-prop="${cprop.name}"] select`);
      const other = names.find((n) => n !== cprop.default);
      await page.selectOption(`.prop-row[data-prop="${cprop.name}"] select`, other);
      const shown = await until(() => frameOf().evaluate(([n, v]) => {
        const root = document.querySelector('.carte-e2e');
        const want = getComputedStyle(document.documentElement).getPropertyValue('--' + v).trim();
        return !!want && getComputedStyle(root).getPropertyValue('--' + n).trim() === want;
      }, [cprop.name, other]));
      await page.waitForSelector(`.prop-row[data-prop="${cprop.name}"] .is-set`);
      check('propriété couleur : couleur du site choisie par l\'utilisation, appliquée dans le canevas', shown, other);
      if (shots) {
        for (const t of ['dark', 'light']) {
          await page.evaluate((v) => document.documentElement.setAttribute('data-theme', v), t);
          await page.waitForTimeout(300);
          await page.locator('.dock-panel[data-panel="styles"]').screenshot({ path: `${shots}/propriete-couleur-${t}.png` });
        }
        await page.evaluate(() => document.documentElement.setAttribute('data-theme', 'dark'));
      }
    }
    for (let i = 0; i < 16 && JSON.stringify((await invoke('edit_open')).site) !== doc0; i++) await invoke('edit_undo');
    await until(async () => (await frameOf().evaluate(() => document.querySelectorAll('.carte-e2e').length)) === 0);
    check('champs CMS : essai annulé, document identique', JSON.stringify((await invoke('edit_open')).site) === doc0);
    // En-tête du site (D-182) : zone du gabarit nommée dans les calques de n'importe quelle page,
    // masquée puis remontrée sur cette page ; outil « En-tête » : la zone existante est sélectionnée ;
    // plus de section « Gabarits » dans Pages.
    {
      await page.click('.dock-tab[data-panel="pages"]');
      const noSection = (await page.$$('.layouts-tree')).length === 0;
      await page.click('.dock-tab[data-panel="layers"]');
      const row = page.locator('.layers .layer:has(.layer-badge)', { hasText: 'En-tête' }).first();
      await row.waitFor();
      await row.click();
      await page.waitForSelector('.zone-tool[data-zone="header"] .zone-shown');
      const site0 = JSON.stringify((await invoke('edit_open')).site);
      const headers = () => frameOf().evaluate(() => document.querySelectorAll('header').length).catch(() => -1);
      const n0 = await headers();
      const wasShown = await page.$eval('.zone-tool .zone-shown', (i) => i.checked) && n0 > 0;
      await page.click('.zone-tool label.view-line');
      const hiddenHere = await until(async () => {
        const s = (await invoke('edit_open')).site;
        return s.pages.some((p) => p.props?.sans_entete === true) && s.layouts.some((l) => (l.fields || []).some((f) => f.name === 'sans_entete'))
          && (await headers()) === n0 - 1;
      });
      await invoke('edit_undo');
      const restored = await until(async () => JSON.stringify((await invoke('edit_open')).site) === site0 && (await headers()) === n0);
      await page.click('.dock-tab[data-panel="insert"]');
      await page.dblclick('.insert-item[data-item="zone-header"]');
      await page.click('.dock-tab[data-panel="layers"]');
      const selected = await until(async () => (await page.$$eval('.layers .layer.is-selected', (l) => l.map((e) => e.textContent))).some((t) => /En-tête/.test(t)));
      const untouched = JSON.stringify((await invoke('edit_open')).site) === site0;
      check('zones du site : en-tête nommé dans les calques, masqué puis remontré sur la page, outil « En-tête » qui sélectionne la zone, section Gabarits retirée',
        noSection && wasShown && hiddenHere && restored && selected && untouched, JSON.stringify({ noSection, wasShown, hiddenHere, restored, selected, untouched }));
      if (shots) await page.screenshot({ path: `${shots}/zone-entete.png` });
    }
    // Condition : outil lisible, branche « Si » / « Sinon » montrée dans le canevas. Eyecandy n'en
    // a pas dans son gabarit : une condition d'essai posée en tête du corps, retirée ensuite.
    {
      const d = (await invoke('edit_open')).site;
      const base = d.layouts.find((l) => JSON.stringify(l.body).includes('"tag":"body"'));
      let bodyId = null;
      const walk = (ns) => { for (const n of ns || []) { if (n.tag === 'body') bodyId = n.id; walk(n.children); } };
      walk(base.body);
      const para = (id, text) => ({ node: 'element', id, tag: 'p', attrs: [], children: [{ node: 'text', text }] });
      await invoke('edit_apply', { command: { cmd: 'insert', parent: { owner: { kind: 'layout', id: base.id }, node: bodyId, branch: 'children' }, index: 0,
        node: { node: 'if', id: 'xcond000', cond: 'site.title', then: [para('xcond001', 'Si e2e')], otherwise: [para('xcond002', 'Sinon e2e')] } }, coalesce: false });
      await until(() => frameOf().evaluate(() => [...document.querySelectorAll('p')].some((p) => p.textContent === 'Si e2e')));
    }
    await page.click('.dock-tab[data-panel="layers"]');
    const cond = page.locator('.layers .layer', { hasText: 'Condition' }).first();
    if (await cond.count()) {
      await cond.click();
      await page.waitForSelector('.cond-tool [data-row="cond-show"]');
      const btns = page.locator('.cond-tool [data-row="cond-show"] button');
      await btns.nth(2).click();
      const forced = await until(() => /[?&]rvif=[^&]+\.0/.test(frameOf()?.url() || ''));
      // Calques (D-182) : « Si » et « Sinon » sous la condition, la branche montrée marquée,
      // l'autre estompée avec son contenu ; repère du canevas : nom de la branche.
      const branches = () => page.evaluate(() => {
        const l = [...document.querySelectorAll('.layers .layer')];
        const i = l.findIndex((e) => /Condition/.test(e.textContent));
        const d0 = Number(l[i].dataset.depth);
        const out = {};
        for (const e of l.slice(i + 1)) {
          const d = Number(e.dataset.depth);
          if (d <= d0) break;
          const name = e.querySelector('.layer-label')?.textContent.trim();
          if (d === d0 + 1 && (name === 'Si' || name === 'Sinon')) out[name] = { shown: !!e.querySelector('.layer-shown'), dim: e.classList.contains('is-hidden-layer') };
        }
        return out;
      });
      const elseShown = await until(async () => { const b = await branches(); return !!b.Si && !!b.Sinon && b.Sinon.shown && !b.Sinon.dim && b.Si.dim && !b.Si.shown; });
      await btns.nth(1).click();
      const thenShown = await until(async () => { const b = await branches(); return !!b.Si && b.Si.shown && !b.Si.dim && b.Sinon.dim && !b.Sinon.shown; });
      check('condition : branches « Si » et « Sinon » dans les calques, celle du canevas marquée, l\'autre estompée', elseShown && thenShown, JSON.stringify(await branches()));
      if (shots) await page.screenshot({ path: `${shots}/condition.png` });
      await btns.nth(0).click();
      const auto = await until(() => !/rvif=/.test(frameOf()?.url() || ''));
      check('condition : outil (lisible, code replié), branche « Sinon » montrée puis rendue à la page',
        forced && auto && (await page.$$eval('.cond-tool .cond-code', (l) => l.every((d) => !d.open))));
    } else check('condition : présente dans le gabarit', false);
    await invoke('edit_undo');
    await page.click('.dock-tab[data-panel="pages"]');
    await page.click('.pages .page-row[data-url="/"]');
    await until(() => !/__revel\/layout/.test(frameOf()?.url() || '') && frameOf().evaluate(() => !!document.querySelector('[data-rv]')));
    await page.click('.dock-tab[data-panel="layers"]');
  }

  // D-180 : recadrage sans perte d'une image (double-clic dans le canevas), cadrage écrit dans
  // `data-revel-crop` et rendu sur place, réglages dans Styles ; annulé ensuite.
  {
    const until = async (fn, ms = 10000) => {
      const end = Date.now() + ms;
      while (Date.now() < end) {
        try { if (await fn()) return true; } catch { /* cadre rechargé */ }
        await page.waitForTimeout(100);
      }
      return false;
    };
    const doc0 = JSON.stringify((await invoke('edit_open')).site);
    // Image ajoutée en tête de la page (retirée par l'annulation).
    const srcImg = await frameOf().evaluate(() => [...document.querySelectorAll('img')].map((i) => i.getAttribute('src')).find((u) => u && u.startsWith('/') && !u.endsWith('.svg')));
    await invoke('edit_apply', { command: { cmd: 'insert', parent: { owner: { kind: 'page', id: 'index' }, branch: 'children' }, index: 0,
      node: { node: 'element', id: 'xime2e00', tag: 'img', attrs: [{ name: 'src', value: srcImg }, { name: 'alt', value: '' }, { name: 'width', value: '480' }, { name: 'height', value: '270' }] } }, coalesce: false });
    await until(async () => (await frameOf().evaluate(() => !!document.querySelector('img[data-rv="xime2e00"]'))), 15000);
    const ids = ['xime2e00'];
    let id = null;
    for (const cand of ids.slice(0, 8)) {
      await frameOf().evaluate((c) => document.querySelector(`img[data-rv="${c}"]`).scrollIntoView({ block: 'center' }), cand);
      await page.waitForTimeout(150);
      await page.frameLocator('iframe.canvas-frame').locator(`img[data-rv="${cand}"]`).first().dblclick({ force: true });
      if (await until(async () => !!(await page.$('.crop-dialog')), 2500)) { id = cand; break; }
    }
    check('recadrage : double-clic sur une image du canevas, fenêtre ouverte', !!id, ids.slice(0, 8).join(','));
    if (id) {
      await page.locator('[data-role="crop-zoom"]').fill('150');
      await page.fill('[data-role="crop-x"]', '30');
      await page.press('[data-role="crop-x"]', 'Tab');
      if (shots) {
        for (const t of ['dark', 'light']) {
          await page.evaluate((v) => document.documentElement.setAttribute('data-theme', v), t);
          await page.waitForTimeout(250);
          await page.screenshot({ path: `${shots}/recadrage-${t}.png` });
        }
        await page.evaluate(() => document.documentElement.setAttribute('data-theme', 'dark'));
      }
      await page.click('[data-action="crop-apply"]');
      const attrOf = async () => {
        let v = null;
        const walk = (nodes) => { for (const n of nodes || []) { if (n.id === id) v = (n.attrs || []).find((a) => a.name === 'data-revel-crop')?.value ?? null; for (const k of ['children', 'then', 'otherwise', 'empty']) walk(n[k]); } };
        const site = (await invoke('edit_open')).site;
        for (const o of [...site.pages, ...site.layouts, ...site.components]) walk(o.body);
        return v;
      };
      // Quatrième valeur : rayon des coins repris de l'image (D-210), s'il y en a un.
      const written = await until(async () => /^30 50 1\.5( \d+)?$/.test((await attrOf()) || ''));
      const shown = await until(() => frameOf().evaluate((c) => {
        const st = document.querySelector(`img[data-rv="${c}"]`).style;
        return st.scale === '1.5' && /30% 50%/.test(st.objectPosition) && /inset/.test(st.clipPath);
      }, id));
      const panel = await until(async () => (await page.inputValue('[data-role="crop-panel-x"]')) === '30');
      check('recadrage : cadrage écrit (zoom 150 %, point 30 % 50 %), rendu dans le canevas, repris dans Styles', written && shown && panel, String(await attrOf()));
      // Zoom réglé depuis Styles.
      await page.locator('[data-role="crop-zoom-panel"]').fill('200');
      await page.locator('[data-role="crop-zoom-panel"]').dispatchEvent('change');
      const zoom2 = await until(async () => /^30 50 2( \d+)?$/.test((await attrOf()) || ''));
      check('recadrage : zoom réglé dans Styles', zoom2, String(await attrOf()));
      // « Do not optimize » d'une image écrite (D-226) : même éclair, même réglage (attribut de
      // l'outil) que pour une image optimisée.
      const nativeOf = async () => {
        let v = false;
        const walk = (nodes) => { for (const n of nodes || []) { if (n.id === id) v = (n.attrs || []).some((a) => a.name === 'data-revel-native'); for (const k of ['children', 'then', 'otherwise', 'empty']) walk(n[k]); } };
        const site = (await invoke('edit_open')).site;
        for (const o of [...site.pages, ...site.layouts, ...site.components]) walk(o.body);
        return v;
      };
      const wbolt = '.dock-panel[data-panel="styles"] .image-tile-field .optim-btn';
      const hasBolt = await until(async () => !!(await page.$(`${wbolt}.is-on`)), 4000);
      if (hasBolt) {
        await page.click(wbolt);
        const off = await until(async () => (await nativeOf()) && !!(await page.$(`${wbolt}:not(.is-on)`)));
        await page.click(wbolt);
        const on = await until(async () => !(await nativeOf()) && !!(await page.$(`${wbolt}.is-on`)));
        check('image écrite : éclair « optimisée » allumé par défaut, éteint puis rallumé (attribut de l\'outil)', off && on);
      } else {
        check('image écrite : éclair « optimisée » allumé par défaut', /\.svg$|^http/i.test(srcImg || ''), srcImg);
      }
    }
    for (let i = 0; i < 10 && JSON.stringify((await invoke('edit_open')).site) !== doc0; i++) await invoke('edit_undo');
    check('recadrage : annulé, document identique', JSON.stringify((await invoke('edit_open')).site) === doc0);
    // Haut de la page (en-tête de nouveau affiché) pour la suite.
    await frameOf().evaluate(() => window.scrollTo(0, 0));
    await page.waitForTimeout(600);
  }

  // Lien : nouvel onglet (target + rel). Le lien est dans le composant de l'en-tête : un clic
  // sélectionne l'utilisation ; « Modifier » ouvre le canevas du composant, où le lien se
  // sélectionne directement.
  await page.frameLocator('iframe.canvas-frame').locator('header nav a', { hasText: 'Œuvres' }).first().click();
  await page.waitForSelector('.dock-panel[data-panel="styles"] .style-layerbar .instance-actions');
  check('composant : un clic sélectionne l\'utilisation entière', (await page.textContent('.dock-panel[data-panel="styles"] .style-layerbar-name')).trim() === 'Header');
  // Styles propres à une utilisation (comme Framer) : Position réglée sur cette utilisation
  // seule, par une classe posée sur la racine du composant ; annulée ensuite.
  {
    const sec = page.locator('.dock-panel[data-panel="styles"] details.style-section', { has: page.locator('summary', { hasText: /^\s*Position\s*$/ }) });
    const has = (await sec.count()) === 1;
    const untilE = async (fn, ms = 8000) => {
      const end = Date.now() + ms;
      while (Date.now() < end) {
        if (await fn()) return true;
        await page.waitForTimeout(100);
      }
      return false;
    };
    let set = false;
    let undone = false;
    if (has) {
      await sec.locator('summary').click();
      await sec.locator('select.input').first().selectOption('relative');
      const fr = () => page.frameLocator('iframe.canvas-frame').locator('header').first();
      const own = (h) => [...h.classList].some((c) => c.endsWith('-instance'));
      set = await untilE(async () => (await fr().evaluate((h) => [...h.classList].some((c) => c.endsWith('-instance')) && getComputedStyle(h).position === 'relative').catch(() => false)));
      if (!set) {
        const info = await fr().evaluate((h) => `${h.className} | ${getComputedStyle(h).position}`).catch((e) => String(e));
        const doc = fs.readFileSync(path.join(siteDir, 'site.revel.json'), 'utf8').match(/.{0,60}header-instance.{0,80}/g);
        console.log('DBG instance', info, doc && doc.slice(0, 4));
      }
      if (await fr().evaluate(own).catch(() => false)) {
        await page.keyboard.press('Control+z');
        undone = await untilE(async () => !(await fr().evaluate(own).catch(() => true)), 4000);
      }
    }
    check('composant : position réglée sur l\'utilisation seule (classe propre), annulée', has && set && undone, `${has} ${set} ${undone}`);
  }
  await page.click('.dock-panel[data-panel="styles"] [data-action="component-edit"]');
  await page.waitForSelector('.comp-bar');
  await page.waitForSelector('iframe.canvas-frame[data-key="@"]');
  await page.waitForTimeout(800);
  await page.frameLocator('iframe.canvas-frame[data-key="@"]').locator('header nav a', { hasText: 'Œuvres' }).first().click();
  await page.waitForSelector('.dock-panel[data-panel="styles"] #insp-new-tab', { state: 'attached' });
  check('composant : canevas du composant ouvert (variante principale), lien sélectionné', !!(await page.$('.comp-bar')));
  // État d'un lien (D-120) : appui, focus clavier, page actuelle proposés.
  await page.waitForFunction(() => document.querySelector('.dock-panel[data-panel="styles"] .state-btn'));
  await page.waitForTimeout(400);
  await page.click('.dock-panel[data-panel="styles"] .state-btn');
  await page.waitForSelector('.state-pop .state-item');
  {
    const st = await page.$$eval('.state-pop .state-item', (els) => els.map((e) => e.dataset.state));
    check('état : appui, focus clavier et page actuelle proposés pour un lien',
      [':active', ':focus-visible', '[aria-current="page"]'].every((x) => st.includes(x)) && !st.includes('[open]'), st.join(' | '));
  }
  await page.keyboard.press('Escape');
  await page.click('.dock-panel[data-panel="styles"] .row-switch:has(#insp-new-tab) .switch');
  f = await waitFrame(() => [...document.querySelectorAll('header nav a')].some((a) => a.textContent.trim() === 'Œuvres' && a.target === '_blank' && a.rel === 'noopener'), 'nouvel onglet');
  check('lien : ouverture dans un nouvel onglet', true);
  // Variante prise au clic (D-121) : interaction de l'élément racine, flèche et geste dans le
  // canevas des composants.
  await page.click('.frame-add');
  await page.click('.ctx-menu .menu-item:has-text("Au clic")');
  await page.waitForSelector('.dialog input');
  await page.fill('.dialog input', 'Ouvert');
  await page.press('.dialog input', 'Enter');
  await page.waitForSelector('.variant-trigger[data-variant="@ouvert"]');
  {
    const c = (await invoke('edit_open')).site.components.find((x) => x.id === 'partials/header');
    const root = c && c.body.find((n) => n.node === 'element');
    const on = root && (root.attrs.find((a) => a.name === 'data-revel-on') || {}).value;
    check('variante au clic : interaction de la racine, flèche et geste dans le canevas',
      /(^|; )click class:is-ouvert self$/.test(on || '') && (await page.$$('.variant-link')).length >= 1, on);
  }
  await page.click('.comp-back');
  await page.waitForFunction(() => !document.querySelector('.comp-bar') && !!document.querySelector('iframe.canvas-frame[data-key="desktop"]'));

  // Image : champs de l'image.
  // Eyecandy nomme ses images par leur classe : sélection par le canevas.
  {
    const img = await frameOf().evaluate(() => { const i = [...document.querySelectorAll('img[data-rv]')].find((x) => x.getBoundingClientRect().width > 40); i.scrollIntoView({ block: 'center' }); return i.getAttribute('data-rv'); });
    await page.waitForTimeout(200);
    await page.frameLocator('iframe.canvas-frame[data-key="desktop"]').locator(`img[data-rv="${img}"]`).first().click({ force: true });
  }
  await page.waitForFunction(() => /Texte alternatif|Image \(/.test(document.querySelector('.dock-panel[data-panel="styles"] .content-settings')?.textContent || ''));
  check('image : source et texte alternatif proposés', true);

  // Tout annuler.
  for (let i = 0; i < 12; i++) {
    const st = await invoke('edit_open');
    if (JSON.stringify(st.site) === JSON.stringify(base25.site)) break;
    await page.click('.editor-toolbar .btn-undo');
    await page.waitForTimeout(400);
  }
  check('réglages et ajout : tout annulé, document identique', JSON.stringify((await invoke('edit_open')).site) === JSON.stringify(base25.site));
  if (shots) await page.screenshot({ path: `${shots}/editeur-reglages.png` });


  // ------------------------------------------------------------------ espace de travail (D-21)
  {
    const inCol = (side, panel) => page.$(`.dock-col--${side} .dock-tab[data-panel="${panel}"]`);
    const dragTo = async (from, to, pos) => {
      const a = await page.locator(from).boundingBox();
      const b = await page.locator(to).first().boundingBox();
      await page.mouse.move(a.x + a.width / 2, a.y + a.height / 2);
      await page.mouse.down();
      await page.mouse.move(a.x + a.width / 2 + 12, a.y + a.height / 2 + 4, { steps: 3 });
      const tx = pos ? b.x + pos.x : b.x + b.width / 2;
      const ty = pos ? b.y + pos.y : b.y + b.height / 2;
      await page.mouse.move(tx, ty, { steps: 8 });
      await page.waitForTimeout(150);
      const hint = !!(await page.$('.dock-hint'));
      await page.mouse.up();
      await page.waitForTimeout(200);
      return hint;
    };
    // Onglet « Ajouter » déposé dans le groupe de droite.
    const hint = await dragTo('.dock-tab[data-panel="insert"]', '.dock-col--right .dock-tabs');
    check('espace de travail : onglet glissé dans une autre colonne', hint && !!(await inCol('right', 'insert')) && !(await inCol('left', 'insert')));
    const saved = await page.evaluate(() => localStorage.getItem('revel.workspace.v1') || '');
    check('espace de travail : disposition gardée', saved.includes('"insert"') && JSON.parse(saved).right[0].tabs.includes('insert'));
    // Fenêtre flottante : onglet « Médias » déposé sur le canevas.
    await page.click('.dock-tab[data-panel="assets"]');
    await dragTo('.dock-tab[data-panel="assets"]', '.canvas-area', { x: 200, y: 160 });
    check('espace de travail : panneau détaché en fenêtre flottante', !!(await page.$('.dock-float .dock-tab[data-panel="assets"]')));
    // Fenêtre déplacée par son bandeau (onglet seul compris), puis ancrée avec Maj.
    const fpos = () => page.$eval('.dock-float', (f) => [parseFloat(f.style.left), parseFloat(f.style.top)]);
    const f0 = await fpos();
    const ft = await page.locator('.dock-float .dock-tab').boundingBox();
    await page.mouse.move(ft.x + ft.width / 2, ft.y + ft.height / 2);
    await page.mouse.down();
    await page.mouse.move(ft.x + ft.width / 2 + 80, ft.y + ft.height / 2 + 40, { steps: 6 });
    await page.mouse.up();
    const f1 = await fpos();
    check('fenêtre détachée : déplacée par son bandeau', Math.abs(f1[0] - f0[0] - 80) < 2 && Math.abs(f1[1] - f0[1] - 40) < 2, `${f0} → ${f1}`);
    const fh = await page.locator('.dock-float .dock-head').boundingBox();
    const rt = await page.locator('.dock-col--right .dock-tabs').first().boundingBox();
    await page.mouse.move(fh.x + fh.width - 40, fh.y + fh.height / 2);
    await page.mouse.down();
    await page.keyboard.down('Shift');
    await page.mouse.move(rt.x + rt.width / 2, rt.y + rt.height / 2, { steps: 10 });
    const shiftHint = !!(await page.$('.dock-hint'));
    await page.mouse.up();
    await page.keyboard.up('Shift');
    await page.waitForTimeout(150);
    check('fenêtre détachée : Maj montre l\'ancrage et range la fenêtre', shiftHint && !!(await inCol('right', 'assets')) && !(await page.$('.dock-float')));
    // Menu contextuel d'un onglet : détacher, ancrer.
    await page.click('.dock-tab[data-panel="assets"]', { button: 'right' });
    await page.waitForSelector('.ctx-menu');
    const labels = await page.$$eval('.ctx-menu .menu-label', (ls) => ls.map((l) => l.textContent));
    await page.click('.ctx-menu .menu-item:has-text("Détacher")');
    await page.waitForSelector('.dock-float .dock-tab[data-panel="assets"]');
    await page.click('.dock-float .dock-tab[data-panel="assets"]', { button: 'right' });
    await page.click('.ctx-menu .menu-item:has-text("Ancrer")');
    await page.waitForFunction(() => !document.querySelector('.dock-float'));
    check('onglet : menu contextuel (détacher, ancrer, fermer)', labels.join('|') === 'Détacher|Fermer', labels.join('|'));
    // Groupe redimensionné (poignée entre deux groupes de la colonne de gauche).
    const g2 = page.locator('.dock-col--left .dock-group').nth(1);
    const h0 = (await g2.boundingBox()).height;
    const sp = await page.locator('.dock-col--left .dock-split').first().boundingBox();
    await page.mouse.move(sp.x + sp.width / 2, sp.y + sp.height / 2);
    await page.mouse.down();
    await page.mouse.move(sp.x + sp.width / 2, sp.y + sp.height / 2 + 60, { steps: 6 });
    await page.mouse.up();
    const h1 = (await g2.boundingBox()).height;
    check('espace de travail : groupes redimensionnés', Math.abs(h0 - 60 - h1) < 4, `${h0} → ${h1}`);
    // Colonne redimensionnée.
    const lw0 = (await page.locator('.dock-col--left').boundingBox()).width;
    const rz = await page.locator('.dock-col--left .dock-resize').boundingBox();
    await page.mouse.move(rz.x + 3, rz.y + 200);
    await page.mouse.down();
    await page.mouse.move(rz.x + 43, rz.y + 200, { steps: 5 });
    await page.mouse.up();
    const lw1 = (await page.locator('.dock-col--left').boundingBox()).width;
    check('espace de travail : colonne élargie', Math.abs(lw1 - lw0 - 40) < 3, `${lw0} → ${lw1}`);
    // Fermer un panneau (menu du groupe), le rouvrir (menu « Panneaux »).
    await page.click('.dock-tab[data-panel="interactions"]');
    await page.click('.dock-col--right .dock-group:has(.dock-tab[data-panel="interactions"]) .dock-menu-btn');
    await page.click('.dock-menu .menu-item:has-text("Fermer")');
    check('espace de travail : panneau fermé', !(await page.$('.dock-tab[data-panel="interactions"]')));
    await page.click('.panels-menu > summary');
    await page.click('.panels-pop .menu-item--check[data-panel-item="interactions"]');
    check('espace de travail : panneau rouvert', !!(await page.$('.dock-tab[data-panel="interactions"]')));
    await page.click('.panels-menu > summary');
    // Ctrl+\ : panneaux masqués puis affichés.
    await page.locator('.canvas-area').click({ position: { x: 5, y: 5 } });
    await page.keyboard.press('Control+Backslash');
    await page.waitForTimeout(150);
    const hidden = (await page.locator('.dock-col--left').boundingBox()).width;
    await page.keyboard.press('Control+Backslash');
    await page.waitForTimeout(150);
    check('espace de travail : Ctrl+\\ masque et affiche les panneaux', hidden === 0 && (await page.locator('.dock-col--left').boundingBox()).width > 100);
    if (shots) await page.screenshot({ path: `${shots}/editeur-espace-modifie.png` });
    // Disposition par défaut.
    await page.click('.panels-menu > summary');
    await page.click('.panels-pop .menu-item:has-text("Disposition par défaut")');
    await page.click('.panels-menu > summary');
    check('espace de travail : disposition par défaut rétablie', !!(await inCol('left', 'insert')) && !(await page.$('.dock-float')));
  }

  // Calques : recherche, clavier, menu contextuel ; fil d'Ariane ; zoom au clavier.
  {
    await page.click('.dock-tab[data-panel="layers"]');
    const n0 = await page.$$eval('.layers .layer', (r) => r.length);
    await page.fill('.layers .panel-search input', 'hero__title');
    await page.waitForTimeout(200);
    const found = await page.$$eval('.layers .layer', (r) => r.map((e) => e.dataset.tech));
    check('calques : recherche (lignes trouvées et leurs parents)', found.length < n0 && found.some((t) => t.startsWith('h1.hero__title')), `${n0} → ${found.length}`);
    await page.fill('.layers .panel-search input', '');
    await page.click('.layers .layer[data-tech*="h1.hero__title"]');
    await page.keyboard.press('ArrowDown');
    await page.waitForTimeout(200);
    const after = await page.getAttribute('.layers .layer.is-selected', 'data-tech');
    check('calques : flèche vers le bas, élément suivant', !after.startsWith('h1.hero__title'), after);
    await page.click('.layers .layer[data-tech*="h1.hero__title"]', { button: 'right' });
    check('calques : menu contextuel', !!(await page.waitForSelector('.context-menu')));
    // Une ligne par action : icône et libellé alignés, raccourci à droite, sans répétition.
    const rowsOk = await page.$$eval('.context-menu .context-item', (items) => items.every((it) => {
      const i = it.querySelector('.menu-icon').getBoundingClientRect(), l = it.querySelector('.menu-label').getBoundingClientRect();
      return Math.abs((i.top + i.bottom) / 2 - (l.top + l.bottom) / 2) < 3 && !/\(/.test(l.textContent);
    }));
    check('calques : menu en lignes (icône, libellé, raccourci)', rowsOk);
    await page.mouse.click(700, 400);
    await page.waitForTimeout(100);
    check('calques : menu contextuel fermé par un clic ailleurs', !(await page.$('.context-menu')));
    await page.click('.layers .layer[data-tech*="h1.hero__title"]');
    await page.click('.node-path .node-crumb[data-tech*="section.hero"]');
    await page.waitForTimeout(200);
    check('fil d\'Ariane : parent sélectionné', (await page.getAttribute('.layers .layer.is-selected', 'data-tech')).startsWith('section.hero'));
    // Composant dans les calques : une ligne sans contenu ; double-clic : son canevas.
    {
      // Un composant à emplacement (D-118) se déplie, sur son seul contenu propre.
      // Emplacement : nœud « slot » ou attribut data-revel-slot.
      const slotted = (await invoke('edit_open')).site.components.filter((c) => /"node":"slot"|"name":"data-revel-slot"/.test(JSON.stringify(c.body))).map((c) => c.name || c.id);
      const comps = await page.$$eval('.layers .layer.is-component', (l, sl) => l.map((r) => !!r.querySelector('.layer-toggle.is-hidden') || sl.includes(r.dataset.tech)), slotted);
      const compsWhy = await page.$$eval('.layers .layer.is-component', (l) => l.map((r) => `${r.dataset.tech}:${r.querySelector('.layer-label')?.textContent}:${!!r.querySelector('.layer-toggle.is-hidden')}`).join(', '));
      if (comps.length) {
        await page.dblclick('.layers .layer.is-component >> nth=0');
        await page.waitForSelector('.canvas-area.is-comp');
        await page.click('.comp-back');
        await page.waitForSelector('.canvas-area:not(.is-comp)');
        f = await waitFrame(() => document.readyState === 'complete' && !!window.__revelSlot, 'retour à la page');
      }
      check('calques : composant non dépliable, double-clic ouvre son canevas', comps.every(Boolean), `${comps.length} composant(s) — ${slotted.join(',')} — ${compsWhy}`);
      await page.click('.layers .layer[data-tech*="section.hero"]');
    }
    // Interactions (6.1) : animation prête à l'emploi ajoutée, changée, réglée, essayée dans le
    // canevas, retirée ; document identique après annulation.
    {
      const docA = JSON.stringify((await invoke('edit_open')).site);
      await page.click('.dock-tab[data-panel="interactions"]');
      await page.click('.anim-family[data-family="appear"] .anim-add');
      f = await waitFrame((v) => document.querySelector('section.hero')?.getAttribute('data-revel-appear') === v, 'apparition ajoutée', 'fade');
      await page.click('.anim-family[data-family="appear"] .anim-tile[data-preset="up"]');
      f = await waitFrame((v) => document.querySelector('section.hero')?.getAttribute('data-revel-appear') === v, 'animation changée', 'up');
      const dur = page.locator('.anim-family[data-family="appear"] [data-setting="dur"] input');
      await dur.fill('1.2');
      await dur.press('Enter');
      f = await waitFrame((v) => document.querySelector('section.hero')?.getAttribute('data-revel-appear') === v, 'durée réglée', 'up dur=1.2');
      check('interactions : apparition ajoutée, changée, durée réglée', true);
      await page.click('.anim-family[data-family="appear"] .anim-play');
      f = await waitFrame(() => (document.querySelector('section.hero')?.getAnimations().length || 0) > 0, 'aperçu de l\'animation');
      check('interactions : aperçu joué dans le canevas', true);
      if (shots) await page.screenshot({ path: `${shots}/editeur-interactions.png` });
      await page.click('.anim-family[data-family="appear"] .anim-remove');
      f = await waitFrame(() => !document.querySelector('section.hero')?.hasAttribute('data-revel-appear'), 'animation retirée');
      for (let i = 0; i < 6 && JSON.stringify((await invoke('edit_open')).site) !== docA; i++) {
        await page.click('.editor-toolbar .btn-undo');
        await page.waitForTimeout(400);
      }
      check('interactions : retirée puis tout annulé, document identique', JSON.stringify((await invoke('edit_open')).site) === docA);
      // Actions (6.3) : un appui ajoute une classe ; déclencheur changé ; tout annulé.
      // La section d'arrivée d'Eyecandy a déjà une action (« click toggle self ») : la nouvelle s'ajoute.
      // Nouvelle action : « montrer ou cacher » sur elle-même (D-210), ajoutée en dernier.
      const onList = () => (document.querySelector('section.hero')?.getAttribute('data-revel-on') || '').split(';').map((x) => x.trim()).filter(Boolean);
      const onLast = ([n, v]) => { const l = (document.querySelector('section.hero')?.getAttribute('data-revel-on') || '').split(';').map((x) => x.trim()).filter(Boolean); return l.length === n && l[n - 1] === v; };
      const nOn = (await f.evaluate(onList)).length;
      await page.click('.act-family .anim-add');
      f = await waitFrame(onLast, 'action ajoutée', [nOn + 1, 'click toggle self']);
      await page.locator('.act-card').last().locator('select').nth(0).selectOption('hover');
      f = await waitFrame(onLast, 'déclencheur changé', [nOn + 1, 'hover toggle self']);
      check('interactions : action ajoutée (appui, classe), déclencheur changé (survol)', true);
      for (let i = 0; i < 4 && JSON.stringify((await invoke('edit_open')).site) !== docA; i++) {
        await page.click('.editor-toolbar .btn-undo');
        await page.waitForTimeout(400);
      }
      check('interactions : action annulée, document identique', JSON.stringify((await invoke('edit_open')).site) === docA);
      // Audit du 23/11/2026 (P1, P3) : l'aperçu part 350 ms après chaque écriture ; l'élément
      // désélectionné entre-temps ne doit pas faire planter l'interface. Chaque modèle a son info-bulle.
      {
        let crashed = '';
        const onErr = (e) => { crashed = e.message; };
        page.on('pageerror', onErr);
        await page.click('.anim-family[data-family="loop"] .anim-add');
        f = await waitFrame(() => document.querySelector('section.hero')?.hasAttribute('data-revel-loop'), 'boucle ajoutée');
        await page.click('.anim-family[data-family="loop"] .anim-remove');
        await page.keyboard.press('Escape');
        await page.waitForTimeout(900);
        await page.click('.dock-tab[data-panel="layers"]');
        await page.click('.layers .layer[data-tech*="section.hero"]');
        await page.click('.dock-tab[data-panel="interactions"]');
        const alive = await page.locator('.anim-family[data-family="appear"] .anim-add').count();
        page.off('pageerror', onErr);
        check('interactions : désélection pendant l\'aperçu différé, interface toujours vivante', !crashed && alive === 1, crashed);
        for (let i = 0; i < 4 && JSON.stringify((await invoke('edit_open')).site) !== docA; i++) {
          await page.click('.editor-toolbar .btn-undo');
          await page.waitForTimeout(400);
        }
        const raw = [];
        for (const fam of ['appear', 'text', 'hover', 'press', 'loop', 'scroll', 'active']) {
          await page.click(`.anim-family[data-family="${fam}"] .anim-add`);
          await page.waitForSelector(`.anim-family[data-family="${fam}"] .anim-tile`);
          raw.push(...(await page.$$eval(`.anim-family[data-family="${fam}"] .anim-tile`, (els) => els.map((e) => e.title).filter((t) => !t || t.startsWith('anim-d-')))));
          await page.click(`.anim-family[data-family="${fam}"] .anim-remove`);
          await page.waitForTimeout(500);
        }
        check('interactions : chaque modèle a une info-bulle traduite', raw.length === 0, raw.join(', '));
        for (let i = 0; i < 20 && JSON.stringify((await invoke('edit_open')).site) !== docA; i++) {
          await page.click('.editor-toolbar .btn-undo');
          await page.waitForTimeout(300);
        }
        check('interactions : essais de l\'audit annulés, document identique', JSON.stringify((await invoke('edit_open')).site) === docA);
      }
      // D-168 : dévoiler une image (apparition), suivre le curseur (survol, côté opposé), gouttes
      // (défilement), action « Afficher la suite d'une liste » ; tout annulé.
      {
        const attr = (name) => f.evaluate((n) => document.querySelector('section.hero')?.getAttribute(n), name);
        // Actions : la valeur attendue parmi celles de la section (Eyecandy en a déjà une).
        const until = async (name, value, why) => { f = await waitFrame(([n, v]) => { const a = document.querySelector('section.hero')?.getAttribute(n); return n === 'data-revel-on' ? (a || '').split(';').map((x) => x.trim()).includes(v) : a === v; }, why, [name, value]); };
        await page.click('.anim-family[data-family="appear"] .anim-add');
        await page.click('.anim-family[data-family="appear"] .anim-tile[data-preset="unveil"]');
        await until('data-revel-appear', 'unveil', 'dévoiler une image');
        await page.click('.anim-family[data-family="hover"] .anim-add');
        await page.click('.anim-family[data-family="hover"] .anim-tile[data-preset="follow"]');
        await until('data-revel-hover', 'follow', 'suivre le curseur');
        // Durée par défaut de l'animation : montrée en valeur proposée tant qu'elle n'est pas réglée.
        const shownDur = (fam) => page.$eval(`.anim-family[data-family="${fam}"] [data-setting="dur"] input`, (i) => i.value || i.placeholder);
        const followDur = await shownDur('hover');
        await page.click('.anim-family[data-family="hover"] [data-setting="opposite"] .switch');
        await until('data-revel-hover', 'follow opposite', 'côté opposé');
        await page.click('.anim-family[data-family="scroll"] .anim-add');
        await page.click('.anim-family[data-family="scroll"] .anim-tile[data-preset="drops"]');
        await until('data-revel-scroll', 'drops', 'gouttes');
        const dropsDur = await shownDur('scroll');
        if (shots) await page.screenshot({ path: `${shots}/editeur-interactions-d168.png` });
        check('interactions : dévoiler une image, suivre le curseur (1,2 s, côté opposé), gouttes (1 s)',
          followDur === '1.2' && dropsDur === '1', `${followDur} s ; ${dropsDur} s ; ${await attr('data-revel-hover')}`);
        const nOn2 = (await frameOf().evaluate(onList)).length;
        await page.click('.act-family .anim-add');
        f = await waitFrame(onLast, 'action ajoutée', [nOn2 + 1, 'click toggle self']);
        await page.locator('.act-card').last().locator('select').nth(1).selectOption('more');
        f = await waitFrame(onLast, 'suite d\'une liste', [nOn2 + 1, 'click more self']);
        check('interactions : action « Afficher la suite d\'une liste »', true);
        for (let i = 0; i < 14 && JSON.stringify((await invoke('edit_open')).site) !== docA; i++) {
          await page.click('.editor-toolbar .btn-undo');
          await page.waitForTimeout(400);
        }
        check('interactions : nouveautés annulées, document identique', JSON.stringify((await invoke('edit_open')).site) === docA);
      }
      await page.click('.dock-tab[data-panel="styles"]');
      // Élément montré en mode clair ou sombre seulement (D-168) : réglage sous l'identifiant.
      {
        if (!(await page.$('.advanced-settings[open]'))) await page.click('.advanced-settings > summary');
        await page.selectOption('.advanced-settings select[data-role="scheme-only"]', 'dark');
        f = await waitFrame(() => document.querySelector('section.hero')?.getAttribute('data-revel-scheme-only') === 'dark', 'montré en sombre seulement');
        const css = await f.evaluate(() => [...document.styleSheets].some((sh) => { try { return [...sh.cssRules].some((r) => /data-revel-scheme-only/.test(r.cssText)); } catch { return false; } }));
        if (shots) await page.screenshot({ path: `${shots}/editeur-theme-element.png` });
        await page.selectOption('.advanced-settings select[data-role="scheme-only"]', '');
        f = await waitFrame(() => !document.querySelector('section.hero')?.hasAttribute('data-revel-scheme-only'), 'montré dans les deux thèmes');
        check('réglages : élément montré en mode sombre seulement (règle de l\'outil posée), puis dans les deux', css);
        for (let i = 0; i < 4 && JSON.stringify((await invoke('edit_open')).site) !== docA; i++) {
          await page.click('.editor-toolbar .btn-undo');
          await page.waitForTimeout(400);
        }
      }
      // D-169 : partie « avant » (contenu vide posé d'office, texte), bordure tracée dès que son
      // épaisseur est réglée, Échap dans le canevas ferme d'abord un menu de l'interface.
      {
        await page.click('.dock-tab[data-panel="styles"]');
        await page.waitForSelector('.styles .state-btn');
        const openAll = () => page.evaluate(() => document.querySelectorAll('.styles details').forEach((d) => { d.open = true; }));
        const setNum = async (prop, v) => { const n = page.locator(`.styles [data-prop="${prop}"] .nbox-input`).first(); await n.click(); await n.fill(v); await n.press('Enter'); };
        const part = (prop) => f.evaluate((p) => getComputedStyle(document.querySelector('section.hero'), '::before').getPropertyValue(p), prop);
        await page.click('.styles .state-btn');
        const offered = await page.$$eval('.state-pop .state-item', (l) => l.map((e) => e.getAttribute('data-state')));
        await page.click('.state-pop .state-item[data-state="::before"]');
        await page.waitForSelector('.styles .part-content input');
        await openAll();
        await setNum('width', '7');
        f = await waitFrame(() => getComputedStyle(document.querySelector('section.hero'), '::before').content === '""', 'partie avant : contenu vide posé');
        // Le panneau se redessine après le contenu vide posé : saisie reprise si elle a été perdue.
        for (let i = 0; i < 3; i++) {
          await page.fill('.styles .part-content input', 'Avant');
          await page.press('.styles .part-content input', 'Enter');
          try { f = await waitFrame(() => getComputedStyle(document.querySelector('section.hero'), '::before').content === '"Avant"', 'partie avant : texte', undefined, 50); break; } catch { /* nouvel essai */ }
        }
        f = await waitFrame(() => getComputedStyle(document.querySelector('section.hero'), '::before').content === '"Avant"', 'partie avant : texte');
        if (shots) await page.screenshot({ path: `${shots}/editeur-styles-partie-avant.png` });
        check('styles : partie « avant » proposée, créée avec un contenu vide, puis son texte', offered.includes('::before') && offered.includes('::after') && (await part('width')) === '7px');
        await page.click('.styles .state-btn');
        await page.click('.state-pop .state-item[data-state=""]');
        await openAll();
        await setNum('border-width', '3');
        f = await waitFrame(() => { const cs = getComputedStyle(document.querySelector('section.hero')); return cs.borderTopStyle === 'solid' && cs.borderTopWidth === '3px'; }, 'bordure tracée');
        check('styles : épaisseur de bordure réglée, trait plein posé avec elle', true);
        // Menu « Options de l'aperçu » ouvert, Échap dans le canevas : le menu se ferme, la
        // sélection reste.
        await page.click('.preview-split .split-more');
        await page.waitForSelector('.preview-split [role="menuitem"]');
        await f.locator('section.hero').press('Escape');
        await page.waitForSelector('.preview-split [role="menuitem"]', { state: 'detached' });
        check('Échap dans le canevas : le menu ouvert se ferme, la sélection reste', !!(await page.$('.layers .layer.is-selected')));
        for (let i = 0; i < 6 && JSON.stringify((await invoke('edit_open')).site) !== docA; i++) {
          await page.click('.editor-toolbar .btn-undo');
          await page.waitForTimeout(400);
        }
        check('styles : partie « avant » et bordure annulées', JSON.stringify((await invoke('edit_open')).site) === docA);
        await page.click('.dock-tab[data-panel="interactions"]');
      }
    }
    // Variables : affectations de la page (plus dans les calques), valeur calculée au rendu ;
    // expression modifiée sur place, refusée si sa syntaxe est fausse, annulée par Ctrl+Z.
    const varLayers = await page.$$eval('.layers .layer', (r) => r.filter((e) => /^variable /.test(e.textContent.trim())).length);
    // Panneau fermé par défaut : ouvert par le menu « Panneaux », à côté des calques.
    const varHidden = !(await page.$('.dock-tab[data-panel="variables"]'));
    await page.click('.panels-menu > summary');
    await page.click('.panels-pop [data-panel-item="variables"]');
    await page.click('.panels-menu > summary');
    const besideLayers = await page.$eval('.dock-tab[data-panel="variables"]', (t) => { const ps = [...t.closest('.dock-tabs').querySelectorAll('.dock-tab')].map((x) => x.dataset.panel); return ps.indexOf('variables') === ps.indexOf('layers') + 1; });
    check('variables : panneau fermé par défaut, rouvert à côté des calques', varHidden && besideLayers);
    await page.click('.dock-tab[data-panel="variables"]');
    await page.waitForSelector('.variables .var[data-var="canonical"] .var-value:not(.is-muted)');
    const owners = await page.$$eval('.variables .var-owner .list-label', (r) => r.map((e) => e.textContent.trim()));
    const canon = '.variables .var[data-var="canonical"]';
    const v0 = (await page.textContent(canon + ' .var-value')).trim();
    check('variables : rangées par gabarit, page et composant, valeur calculée', varLayers === 0 && owners.includes('base') && owners.includes('header') && /^https?:\/\//.test(v0), `${owners.join(', ')} ; canonical = ${v0}`);
    const docV = JSON.stringify((await invoke('edit_open')).site);
    await page.click(canon + ' .var-head');
    await page.fill(canon + ' .var-expr', 'page.url |');
    await page.keyboard.press('Enter');
    await page.waitForSelector('.notice--error');
    check('variables : expression invalide refusée, rien n\'est écrit', JSON.stringify((await invoke('edit_open')).site) === docV, (await page.textContent('.notice--error')).trim());
    await page.click('.notice--error .icon-btn');
    await page.waitForSelector('.notice--error', { state: 'detached' });
    await page.click(canon + ' .var-head');
    await page.waitForSelector(canon + '.is-open .var-expr');
    // Le champ est réécrit quand le panneau se redessine (message d'erreur fermé) : la saisie est
    // reprise tant que sa valeur n'est pas celle écrite (vu sur la CI : ancienne valeur + saisie).
    for (let i = 0; i < 6; i++) {
      await page.fill(canon + ' .var-expr', '"https://essai.example/"');
      await page.waitForTimeout(250);
      if ((await page.inputValue(canon + ' .var-expr')) === '"https://essai.example/"') break;
    }
    await page.waitForFunction((sel) => document.querySelector(sel + ' .var-expr')?.value === '"https://essai.example/"', canon);
    await page.keyboard.press('Enter');
    await page.waitForFunction((sel) => document.querySelector(sel + ' .var-value')?.textContent.trim() === 'https://essai.example/', canon);
    check('variables : expression modifiée, valeur recalculée', true);
    await page.click('.canvas-area', { position: { x: 5, y: 5 } }).catch(() => {});
    await page.keyboard.press('Control+z');
    await page.waitForFunction(([sel, v]) => document.querySelector(sel + ' .var-value')?.textContent.trim() === v, [canon, v0]);
    check('variables : Ctrl+Z, document identique', JSON.stringify((await invoke('edit_open')).site) === docV);
    // Échap dans l'expression : rien n'est appliqué.
    await page.click(canon + ' .var-head');
    await page.fill(canon + ' .var-expr', 'x');
    await page.keyboard.press('Escape');
    await page.waitForTimeout(200);
    check('variables : Échap abandonne la saisie', !(await page.$(canon + '.is-open')) && JSON.stringify((await invoke('edit_open')).site) === docV);
    // Médias : filtre par type, tri ; dossier créé, média rangé (glisser), renommé, supprimé.
    const lib = async () => (await invoke('edit_open')).site.library || {};
    await assetsView(page, 'media');
    await page.waitForSelector('.media .asset');
    const nAll = await page.$$eval('.media .asset', (a) => a.length);
    await page.selectOption('.media .mini-select >> nth=0 >> select', 'document');
    await page.waitForTimeout(150);
    const docs = await page.$$eval('.media .asset', (a) => a.map((x) => x.dataset.url));
    await page.selectOption('.media .mini-select >> nth=0 >> select', '');
    await page.selectOption('.media .mini-select >> nth=1 >> select', 'name');
    await page.waitForTimeout(150);
    const names = await page.$$eval('.media .asset figcaption', (a) => a.slice(0, 20).map((x) => x.textContent.toLowerCase()));
    check('médias : fichiers du site, filtre par type et tri par nom', nAll >= 5 && docs.length > 0 && docs.every((u) => /\.pdf$/i.test(u)) && names.every((n, i) => i === 0 || names[i - 1] <= n), `${nAll} médias, ${docs.length} documents`);
    await page.selectOption('.media .mini-select >> nth=1 >> select', 'recent');
    await page.click('.media .panel-foot .icon-btn:not(.is-planned)');
    await page.keyboard.type('Logos');
    await page.keyboard.press('Enter');
    await page.waitForSelector('.media .list-folder[data-folder="Logos"]');
    const firstUrl = await page.getAttribute('.media .asset >> nth=0', 'data-url');
    await page.dragAndDrop('.media .asset >> nth=0', '.media .list-folder[data-folder="Logos"]');
    await page.waitForFunction((u) => !document.querySelector(`.media .asset[data-url="${u}"]`), firstUrl);
    const l1 = await lib();
    check('médias : dossier créé, média glissé dedans (fichier inchangé)', JSON.stringify(l1.media) === JSON.stringify({ folders: ['Logos'], items: { [firstUrl]: 'Logos' } }), JSON.stringify(l1.media));
    await page.click('.media .list-folder[data-folder="Logos"]', { button: 'right' });
    await page.click('.ctx-menu .menu-item:has-text("Renommer")');
    await page.keyboard.press('Control+a');
    await page.keyboard.type('Marques');
    await page.keyboard.press('Enter');
    await page.waitForSelector('.media .list-folder[data-folder="Marques"]');
    await page.click('.media .list-folder[data-folder="Marques"]');
    await page.waitForSelector(`.media .asset[data-url="${firstUrl}"]`);
    const crumbs = await page.$$eval('.media-crumb', (c) => c.map((x) => x.textContent));
    check('médias : dossier renommé, ouvert (fil d\'Ariane)', crumbs.join('|') === 'Médias|Marques' && (await lib()).media.items[firstUrl] === 'Marques', crumbs.join(' › '));
    await page.click('.media-crumb >> nth=0');
    await page.click('.media .list-folder[data-folder="Marques"]', { button: 'right' });
    await page.click('.ctx-menu .menu-item:has-text("Supprimer le dossier")');
    await page.waitForSelector(`.media .asset[data-url="${firstUrl}"]`);
    check('médias : dossier supprimé, média revenu à la racine', !(await lib()).media);
    // Médias : import (sélecteur, dépôt de fichiers du système), détails (texte alternatif par
    // défaut, remplacement), placement dans la page, choix d'une image dans les réglages.
    if (siteDir) {
      const until = async (fn, ms = 8000) => {
        const end = Date.now() + ms;
        while (Date.now() < end) {
          if (await fn()) return true;
          await page.waitForTimeout(100);
        }
        return false;
      };
      const PNG_A = Buffer.from('iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mP8z8DwHwAFBQIAX8jx0gAAAABJRU5ErkJggg==', 'base64');
      const PNG_B = Buffer.from('iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mNkYPhfDwAChwGA60e6kgAAAABJRU5ErkJggg==', 'base64');
      const mediaDir = siteMedia;
      const essais = ['essai-import.png', 'essai-depot.png', 'essai-choix.png'];
      const docM = JSON.stringify((await invoke('edit_open')).site);
      const [chooser] = await Promise.all([page.waitForEvent('filechooser'), page.click('.media .panel-foot .icon-btn >> nth=1')]);
      await chooser.setFiles({ name: 'Essai Import.png', mimeType: 'image/png', buffer: PNG_A });
      await page.waitForSelector('.media .asset[data-url="/media/essai-import.png"]');
      check('médias : fichier importé par le sélecteur (nom simplifié, document inchangé)',
        fs.existsSync(path.join(mediaDir, 'essai-import.png')) && JSON.stringify((await invoke('edit_open')).site) === docM);
      await page.evaluate((b64) => {
        const bytes = Uint8Array.from(atob(b64), (c) => c.charCodeAt(0));
        const dt = new DataTransfer();
        dt.items.add(new File([bytes], 'essai-depot.png', { type: 'image/png' }));
        const el = document.querySelector('.media .list-scroll');
        el.dispatchEvent(new DragEvent('dragover', { dataTransfer: dt, bubbles: true, cancelable: true }));
        el.dispatchEvent(new DragEvent('drop', { dataTransfer: dt, bubbles: true, cancelable: true }));
      }, PNG_A.toString('base64'));
      await page.waitForSelector('.media .asset[data-url="/media/essai-depot.png"]');
      check('médias : fichier déposé depuis le système', fs.existsSync(path.join(mediaDir, 'essai-depot.png')));
      // Détails : texte alternatif par défaut, remplacement (même adresse, ancien à la corbeille).
      await page.click('.media .asset[data-url="/media/essai-import.png"]');
      await page.waitForSelector('.media-details .media-facts');
      await page.fill('.media-details .field input', 'Carré rouge');
      await page.keyboard.press('Enter');
      const altOk = await until(async () => (await lib()).alt?.['/media/essai-import.png'] === 'Carré rouge');
      if (shots) await page.screenshot({ path: `${shots}/editeur-media-details.png` });
      check('médias : texte alternatif par défaut enregistré', altOk);
      const [ch2] = await Promise.all([page.waitForEvent('filechooser'), page.click('.media-details .page-settings-foot .btn >> nth=0')]);
      await ch2.setFiles({ name: 'autre.png', mimeType: 'image/png', buffer: PNG_B });
      const replaced = await until(() => fs.readFileSync(path.join(mediaDir, 'essai-import.png')).equals(PNG_B));
      const trash = path.join(siteDir, '.revel/corbeille');
      check('médias : fichier remplacé (même adresse, ancien gardé à la corbeille)',
        replaced && fs.existsSync(trash) && fs.readdirSync(trash).some((f) => f.endsWith('-essai-import.png')));
      await page.click('.media-details .page-settings-head .icon-btn');
      await page.waitForFunction(() => !document.querySelector('.media-details'));
      // Glisser la vignette sur la page : image placée avec le texte alternatif par défaut.
      const tileBox = await page.locator('.media .asset[data-url="/media/essai-import.png"]').boundingBox();
      const frameBox = await page.locator('iframe.canvas-frame').boundingBox();
      await page.mouse.move(tileBox.x + tileBox.width / 2, tileBox.y + tileBox.height / 2);
      await page.mouse.down();
      for (let i = 1; i <= 12; i++) {
        await page.mouse.move(tileBox.x + (frameBox.x + frameBox.width / 2 - tileBox.x) * i / 12, tileBox.y + (frameBox.y + 300 - tileBox.y) * i / 12);
      }
      await page.mouse.up();
      const placed = () => invoke('edit_open').then((o) => JSON.stringify(o.site));
      const inserted = await until(async () => (await placed()).includes('"src":"\\"/media/essai-import.png\\"","alt":"\\"Carré rouge\\""'));
      check('médias : vignette glissée sur la page (image et texte alternatif par défaut)', inserted);
      // Réglages de l'image : choix parmi les médias, puis import depuis la fenêtre (choisi aussitôt).
      await page.click('.dock-tab[data-panel="styles"]');
      // Image optimisée : même vignette qu'une image écrite (D-223), clic : choix parmi les médias.
      await page.click('.dock-panel[data-panel="styles"] .content-settings .image-tile');
      await page.waitForSelector('.picker-tile[data-url="/media/essai-depot.png"]');
      const onlyImages = await page.$$eval('.picker-tile', (a) => a.every((x) => /\.(png|jpe?g|gif|webp|avif|svg)$/i.test(x.dataset.url)));
      if (shots) await page.screenshot({ path: `${shots}/editeur-choix-image.png` });
      await page.click('.picker-tile[data-url="/media/essai-depot.png"]');
      const picked = await until(async () => (await placed()).includes('"src":"\\"/media/essai-depot.png\\""'));
      check('choix d\'une image : fenêtre (images seulement), image choisie, fenêtre fermée', onlyImages && picked && !(await page.$('.picker')));
      // Image optimisée : même vignette qu'une image écrite (D-223), clic : choix parmi les médias.
      await page.click('.dock-panel[data-panel="styles"] .content-settings .image-tile');
      await page.waitForSelector('.picker-tile');
      const [ch3] = await Promise.all([page.waitForEvent('filechooser'), page.click('.picker-foot .btn')]);
      await ch3.setFiles({ name: 'essai-choix.png', mimeType: 'image/png', buffer: PNG_A });
      const pickedNew = await until(async () => (await placed()).includes('"src":"\\"/media/essai-choix.png\\""'));
      check('choix d\'une image : fichier importé depuis la fenêtre et choisi', pickedNew && fs.existsSync(path.join(mediaDir, 'essai-choix.png')) && !(await page.$('.picker')));
      // « Montrer dans les médias » d'un fichier rangé dans un dossier (13/12/2026 : rien ne se
      // passait) : le panneau ouvre le dossier, retire la recherche, la vignette du fichier clignote.
      {
        const asset = '.media .asset[data-url="/media/essai-choix.png"]';
        await assetsView(page, 'media');
        await page.waitForSelector(asset);
        await page.click('.media .panel-foot .icon-btn:not(.is-planned)');
        await page.keyboard.type('Essais'); await page.keyboard.press('Enter');
        await page.waitForSelector('.media .list-folder[data-folder="Essais"]');
        await page.dragAndDrop(asset, '.media .list-folder[data-folder="Essais"]');
        await page.waitForFunction((a) => !document.querySelector(a), asset);
        await page.fill('.media .panel-search input', 'zzz');
        await page.click('.dock-tab[data-panel="styles"]');
        await page.click('.dock-panel[data-panel="styles"] .content-settings .image-tile-row .icon-btn[aria-label="Plus"]');
        await page.click('.context-item:has-text("Montrer dans les médias")');
        const shown = await until(async () => {
          const crumbs = await page.$$eval('.media-crumb', (c) => c.map((x) => x.textContent.trim()));
          return crumbs.join('|') === 'Médias|Essais' && !!(await page.$(`${asset}.is-flash`)) && (await page.inputValue('.media .panel-search input')) === '';
        });
        if (shots) await page.screenshot({ path: `${shots}/editeur-montrer-dans-les-medias.png` });
        check('médias : « Montrer dans les médias » ouvre le dossier du fichier, sans recherche, fichier mis en évidence', shown);
        await page.click('.media-crumb >> nth=0');
        await page.click('.media .list-folder[data-folder="Essais"]', { button: 'right' });
        await page.click('.ctx-menu .menu-item:has-text("Supprimer le dossier")');
        await page.waitForSelector(asset);
        await page.click('.dock-tab[data-panel="styles"]');
      }
      // « Do not optimize » (D-226) : éclair sur la ligne du titre Image, près de la chaîne (allumé
      // par défaut), interrupteur et ligne « Publié » dans la fiche du fichier, repère sur la vignette.
      {
        const url = '/media/essai-choix.png';
        const bolt = '.dock-panel[data-panel="styles"] .content-settings .image-tile-field .optim-btn';
        await page.waitForSelector(bolt);
        const lit = await page.$eval(bolt, (b) => b.classList.contains('is-on') && b.getAttribute('aria-pressed') === 'true');
        await page.click(bolt);
        const offImg = await until(async () => (await placed()).includes('data-revel-native')
          && !!(await page.$(`${bolt}:not(.is-on)`)));
        if (shots) await page.screenshot({ path: `${shots}/editeur-image-telle-quelle.png` });
        await page.click(bolt);
        const backImg = await until(async () => !(await placed()).includes('data-revel-native') && !!(await page.$(`${bolt}.is-on`)));
        check('image : éclair « optimisée » allumé par défaut, éteint = publiée telle quelle, rallumé', lit && offImg && backImg);
        await assetsView(page, 'media');
        await page.click(`.media .asset[data-url="${url}"]`);
        await page.waitForSelector('.media-details .media-native');
        const fact = () => page.$eval('.media-details [data-fact="published"]', (d) => d.textContent.trim());
        const before = await fact();
        await page.click('.media-details .media-native .switch');
        const fileOn = await until(async () => ((await lib()).native || []).includes(url)
          && /^Tel quel/.test(await fact()) && !!(await page.$(`.media .asset[data-url="${url}"] .asset-native`)));
        if (shots) await page.screenshot({ path: `${shots}/editeur-media-tel-quel.png` });
        check('médias : « Ne pas optimiser » du fichier (ligne Publié, repère sur la vignette)', /^Optimisé/.test(before) && fileOn);
        await page.click('.media-details .page-settings-head .icon-btn');
        await page.click('.dock-tab[data-panel="styles"]');
        await page.waitForSelector(`${bolt}.is-file:not(.is-on)`);
        await page.click(bolt);
        const revealed = await until(async () => !!(await page.$(`.media .asset[data-url="${url}"].is-flash`)));
        check('image d\'un fichier « Ne pas optimiser » : éclair éteint, clic : fichier montré dans les médias', revealed && !(await placed()).includes('data-revel-native'));
        await page.click('.dock-tab[data-panel="styles"]');
      }
      // Sélection de plusieurs médias (D-227) : Ctrl + clic, rangement de la sélection dans un
      // dossier, Ctrl + A dans le dossier, suppression confirmée (fichiers à la corbeille du site,
      // réglages retirés de la bibliothèque).
      {
        const A = '/media/essai-import.png', B = '/media/essai-depot.png';
        const tileOf = (u) => `.media .asset[data-url="${u}"]`;
        await assetsView(page, 'media');
        await page.click('.media .panel-foot .icon-btn:not(.is-planned)');
        await page.keyboard.type('Lot'); await page.keyboard.press('Enter');
        await page.waitForSelector('.media .list-folder[data-folder="Lot"]');
        await page.click(tileOf(A), { modifiers: ['Control'] });
        await page.click(tileOf(B), { modifiers: ['Control'] });
        const two = await until(async () => (await page.$$('.media .asset.is-selected')).length === 2
          && /^2 sélectionnés$/.test((await page.textContent('[data-role="media-selection"] .panel-foot-text') || '').trim())
          && !(await page.$('.media-details')));
        if (shots) await page.screenshot({ path: `${shots}/editeur-medias-selection.png` });
        check('médias : Ctrl + clic choisit plusieurs vignettes, barre de sélection (nombre), pas de fiche', two);
        await page.click('[data-action="media-move"]');
        await page.click('.context-item:has-text("Déplacer dans « Lot »")');
        const moved = await until(async () => {
          const it = (await lib()).media?.items || {};
          return it[A] === 'Lot' && it[B] === 'Lot' && !(await page.$('[data-role="media-selection"]'));
        });
        check('médias : sélection rangée dans un dossier en une fois, sélection vidée', moved);
        await page.click('.media .list-folder[data-folder="Lot"]');
        await page.waitForSelector(tileOf(A));
        await page.focus(tileOf(A));
        await page.keyboard.press('Control+a');
        const all = await until(async () => (await page.$$('.media .asset.is-selected')).length === 2);
        await page.keyboard.press('Escape');
        const none = await until(async () => (await page.$$('.media .asset.is-selected')).length === 0);
        await page.focus(tileOf(A));
        await page.keyboard.press('Control+a');
        await page.keyboard.press('Delete');
        await page.waitForSelector('.dialog .btn--danger');
        const title = (await page.textContent('.dialog #dialog-title') || '').trim();
        await page.click('.dialog .btn--danger');
        const gone = await until(async () => !fs.existsSync(path.join(mediaDir, 'essai-import.png'))
          && !fs.existsSync(path.join(mediaDir, 'essai-depot.png'))
          && !(await page.$(tileOf(A))) && !(await page.$(tileOf(B)))
          && !((await lib()).media?.items || {})[A] && !(await lib()).alt?.[A]);
        const trash = path.join(siteDir, '.revel/corbeille');
        check('médias : Ctrl + A, Échap, Suppr : confirmation, fichiers à la corbeille du site, réglages retirés',
          all && none && /^Supprimer 2 fichiers/.test(title) && gone && fs.readdirSync(trash).some((f) => f.endsWith('-essai-depot.png')), title);
        await page.click('.media-crumb >> nth=0');
        await page.click('.dock-tab[data-panel="styles"]');
      }
      await page.click('.canvas-area', { position: { x: 5, y: 5 } }).catch(() => {});
      // Ctrl+Z jusqu'au document d'avant (choix, placement, texte alternatif, rangement des médias).
      for (let i = 0; i < 30 && (await placed()) !== docM; i++) { await page.keyboard.press('Control+z'); await page.waitForTimeout(250); }
      const back = await until(async () => (await placed()) === docM);
      check('médias : Ctrl+Z (choix, placement, texte alternatif), document identique', back);
      for (const f of essais) fs.rmSync(path.join(mediaDir, f), { force: true });
    }
    // Composants : créer à partir de la sélection, ouvrir (modification isolée), relier un texte
    // à une propriété, valeur propre à une utilisation, glisser depuis le panneau, détacher, tout
    // annuler.
    {
      // Élément pris pour le composant : la pastille de la section « atelier » (une boîte, pour
      // l'emplacement, D-210, avec son seul texte).
      const CP = { sel: '.intro-agency__badge', tag: 'div', id: 'pastille', name: 'Pastille', prop: 'intro_agency_badge', label: 'Intro agency badge', text: 'Visite libre' };
      const frame = page.frameLocator('iframe.canvas-frame');
      const untilC = async (fn, ms = 8000) => {
        const end = Date.now() + ms;
        while (Date.now() < end) {
          if (await fn()) return true;
          await page.waitForTimeout(100);
        }
        return false;
      };
      const docC = JSON.stringify((await invoke('edit_open')).site);
      const site = async () => (await invoke('edit_open')).site;
      const comp = async () => (await site()).components.find((c) => c.id === CP.id);
      const usesOf = async () => JSON.stringify((await site()).pages).split(`"component":"${CP.id}"`).length - 1;
      await frame.locator(CP.sel).click();
      await frame.locator(CP.sel).click({ button: 'right' });
      await page.click('.ctx-menu .menu-item:has-text("Créer un composant")');
      await page.waitForSelector('.dialog input');
      await page.fill('.dialog input', CP.name);
      await page.keyboard.press('Enter');
      await untilC(async () => !!(await comp()));
      await page.click('.dock-tab[data-panel="styles"]');
      await page.waitForSelector('.style-layerbar .instance-actions');
      const made = await comp();
      check('composants : créé à partir de la sélection, son utilisation sélectionnée',
        made && made.name === CP.name && made.body[0].tag === CP.tag && (await usesOf()) === 1
          && (await page.textContent('.style-layerbar-name')).trim() === CP.name);
      await frame.locator(CP.sel).dblclick();
      await page.waitForSelector('.iso-bar');
      await page.click('.bind-row[data-bind="component-bind-text"] .bind-btn');
      await page.click('.ctx-menu .menu-item >> nth=0');
      await untilC(async () => ((await comp()).props || []).length === 1);
      const bound = await comp();
      if (shots) await page.screenshot({ path: `${shots}/editeur-composant-ouvert.png` });
      check('composants : ouvert (reste estompé), texte relié à une nouvelle propriété (valeur par défaut : le texte)',
        // Variable nommée d'après le calque (D-196) : « Intro agency badge » -> `intro_agency_badge`.
        bound.props[0].name === CP.prop && bound.props[0].label === CP.label && bound.props[0].default === CP.text
          && bound.body[0].children[0].expr === CP.prop && !!(await page.$('.iso-bar')), JSON.stringify(bound.props[0]));
      // Emplacement (D-118) : le bouton du composant reçoit le contenu propre de chaque utilisation.
      await page.click('.dock-tab[data-panel="styles"]');
      await page.waitForSelector('#insp-slot');
      await page.click('label.row-switch:has(#insp-slot) .switch');
      const slotted = await untilC(async () => ((await comp()).body[0].attrs || []).some((a) => a.name === 'data-revel-slot'));
      check('composants : élément du composant marqué comme emplacement du contenu', slotted);
      await page.click('.iso-bar .iso-done');
      await page.waitForFunction(() => !document.querySelector('.iso-bar'));
      await frame.locator(CP.sel).click();
      await page.waitForSelector(`.prop-row[data-prop="${CP.prop}"] input`);
      await page.fill(`.prop-row[data-prop="${CP.prop}"] input`, 'Pause');
      await page.keyboard.press('Enter');
      const own = await untilC(async () => ((await frame.locator(CP.sel).first().textContent()) || '').trim() === 'Pause');
      check('composants : valeur propre à une utilisation', own);
      // Contenu du composant copié dans l'utilisation (« Modifier ici ») : texte de la page.
      await page.click('.dock-tab[data-panel="styles"]');
      await page.waitForSelector('.instance-slot[data-slot="default"]');
      if (shots) await page.locator('.dock-col--right').screenshot({ path: `${shots}/editeur-emplacement.png` });
      await page.click('.instance-slot [data-action="slot-edit"]');
      await page.waitForSelector('.instance-slot[data-slot="own"]');
      const ownSlot = await untilC(async () => JSON.stringify((await site()).pages).includes(`"component":"${CP.id}","args":{"${CP.prop}":"\\"Pause\\""},"children":[{"node":"text","text":"Pause"}]`)
        && ((await frame.locator(CP.sel).first().textContent()) || '').trim() === 'Pause');
      check('composants : contenu propre à l’utilisation (copie du contenu du composant, valeurs écrites)', ownSlot);
      // Glisser depuis le panneau Composants : nouvelle utilisation, valeur par défaut.
      await assetsView(page, 'components');
      const rowSel = `.components .component-row[data-component="${CP.id}"]`;
      await page.waitForSelector(rowSel);
      // Liste courte (plusieurs composants) : ligne amenée à l'écran avant de la prendre.
      await page.locator(rowSel).scrollIntoViewIfNeeded();
      const rb = await page.locator(rowSel).boundingBox();
      const fb = await page.locator('iframe.canvas-frame').boundingBox();
      // Dépôt sur le texte de la section « atelier » (montré dans le cadre).
      await frameOf().evaluate(() => document.querySelector('.intro-agency__text').scrollIntoView({ block: 'center', behavior: 'instant' }));
      await page.waitForTimeout(200);
      const tb = await frame.locator('.intro-agency__text').boundingBox();
      const [tx, ty] = tb ? [tb.x + tb.width / 2, tb.y + tb.height - 3] : [fb.x + fb.width / 2, fb.y + 320];
      await page.mouse.move(rb.x + 30, rb.y + rb.height / 2);
      await page.mouse.down();
      for (let i = 1; i <= 12; i++) {
        await page.mouse.move(rb.x + 30 + (tx - rb.x - 30) * i / 12, rb.y + (ty - rb.y) * i / 12);
      }
      if (shots) await page.screenshot({ path: `${shots}/composant-glisse.png` });
      await page.mouse.up();
      const two = await untilC(async () => (await usesOf()) === 2 && (await frame.locator(CP.sel).count()) === 2);
      const texts = await frame.locator(CP.sel).allTextContents();
      check('composants : glissé depuis le panneau, deuxième utilisation (valeur par défaut)',
        two && texts.map((t) => t.trim()).sort().join('|') === [CP.text, 'Pause'].sort().join('|'), texts.join(' | '));
      // Détacher la première : copie modifiable séparément, valeur écrite.
      await frame.locator(CP.sel, { hasText: /^\s*Pause\s*$/ }).click({ button: 'right' });
      await page.click('.ctx-menu .menu-item:has-text("Détacher")');
      const detached = await untilC(async () => (await usesOf()) === 1);
      check('composants : utilisation détachée (copie avec sa valeur)', detached
        && JSON.stringify((await site()).pages).includes('"text":"Pause"'));
      if (shots) await page.locator('.dock-col--left').screenshot({ path: `${shots}/editeur-composants-panneau.png` });
      await page.click('.canvas-area', { position: { x: 5, y: 5 } }).catch(() => {});
      for (let i = 0; i < 7; i++) {
        await page.keyboard.press('Control+z');
        await page.waitForTimeout(250);
      }
      const backC = await untilC(async () => JSON.stringify(await site()) === docC);
      check('composants : Ctrl+Z (détacher, glisser, contenu propre, valeur, emplacement, propriété, création), document identique', backC);
    }
    // Éléments (3.7) : liste de collection (tri, nombre, texte relié à un champ), grille avec ses
    // styles, icône, code HTML ; tout annulé.
    {
      const frame = page.frameLocator('iframe.canvas-frame');
      const untilE = async (fn, ms = 8000) => {
        const end = Date.now() + ms;
        while (Date.now() < end) {
          if (await fn()) return true;
          await page.waitForTimeout(100);
        }
        return false;
      };
      const siteE = async () => (await invoke('edit_open')).site;
      const docE = JSON.stringify(await siteE());
      const pageJson = async () => JSON.stringify((await siteE()).pages);
      await page.click('.dock-tab[data-panel="layers"]');
      await page.click('.layers .layer[data-tech*="section.intro-agency"] .layer-label');
      await page.click('.dock-tab[data-panel="insert"]');
      // Éléments rangés sous « N de plus » (D-209) : tous montrés pour la suite (état gardé).
      for (const b of await page.$$('.insert-more')) { if (!(await b.$('.insert-more-icon.is-open'))) await b.click(); }
      await page.dblclick('.insert-item[data-item="insert-collection-list"]');
      const listed = await untilE(async () => (await frame.locator('.intro-agency [data-revel-base="collection"] article').count()) > 2);
      await page.click('.dock-tab[data-panel="styles"]');
      await page.waitForSelector('.collection-list select');
      await page.selectOption('.collection-list select[data-list="sort"]', 'date');
      await untilE(async () => (await pageJson()).includes('sort(attribute=\\"date\\", reverse=true)'));
      await page.fill('.collection-list input[type=number]:not([data-list])', '2');
      await page.keyboard.press('Tab');
      const two = await untilE(async () => (await frame.locator('.intro-agency [data-revel-base="collection"] article').count()) === 2);
      check('éléments : liste de collection (collection, tri par date décroissante, 2 contenus)', listed && two
        && (await pageJson()).includes('[:2]'));
      // Affichage progressif (D-114) : « Afficher d'abord » sur la liste ; le canevas montre tout.
      await page.fill('.collection-list input[data-list="more"]', '1');
      await page.keyboard.press('Tab');
      const moreOn = await untilE(async () => (await pageJson()).includes('"name":"data-revel-more","value":"1"'));
      const allShown = (await frame.locator('.intro-agency [data-revel-base="collection"] article').count()) === 2
        && (await frame.locator('.intro-agency [data-revel-more="1"]').count()) === 1;
      await page.fill('.collection-list input[data-list="more"]', '');
      await page.keyboard.press('Tab');
      const moreOff = await untilE(async () => !(await pageJson()).includes('data-revel-more'));
      check('éléments : liste à affichage progressif (réglée puis retirée, tout montré dans le canevas)', moreOn && allShown && moreOff);
      // Liste de plusieurs collections (D-97, menu à coches D-197) : seconde collection cochée, puis décochée.
      const listCols = async () => {
        // Le panneau se redessine après chaque réglage : le clic est repris tant que le menu n'est pas là.
        for (let i = 0; i < 8 && !(await page.$('.context-item')); i++) {
          await page.click('.collection-list [data-action="list-collections"]', { timeout: 2000 }).catch(() => {});
          await page.waitForSelector('.context-item', { timeout: 1500 }).catch(() => {});
        }
        return page.$$eval('.context-item', (l) => l.map((e) => e.textContent.trim())); };
      const colsMenu = await listCols();
      const before2 = await pageJson();
      // Première collection non cochée (icône vide).
      const freeCol = await page.$$eval('.context-item', (l) => l.findIndex((e, i) => i > 0 && !e.querySelector('svg *')));
      await page.locator('.context-item').nth(freeCol).click();
      const multi = await untilE(async () => (await pageJson()).includes(' + collections.'));
      const shownCols = await untilE(async () => /Toutes|,/.test(await page.$eval('.collection-list [data-action="list-collections"]', (e) => e.textContent)));
      check('éléments : liste de collection à deux collections (menu à coches, « Toutes » en tête)', multi && shownCols && colsMenu[0] === 'Toutes' && colsMenu.length >= 3, colsMenu.join(' | '));
      await listCols();
      await page.locator('.context-item').nth(freeCol).click();
      check('éléments : seconde collection retirée', await untilE(async () => !(await pageJson()).includes(' + collections.')) && before2.length > 0);
      // Automatique ou choix manuel (D-182) : réglages automatiques masqués, contenu choisi puis retour.
      {
        await page.click('.collection-list [data-mode="pick"]');
        const hiddenAuto = await untilE(async () => page.$eval('.collection-list .list-auto', (e) => getComputedStyle(e).display === 'none'));
        await page.waitForFunction(() => document.querySelectorAll('.collection-list .pick-add select option').length > 1);
        const first = await page.$eval('.collection-list .pick-add select option:nth-child(2)', (o) => o.value);
        const exprBefore = await pageJson();
        await page.selectOption('.collection-list .pick-add select', first);
        await page.waitForSelector('.collection-list .list-picks .pick-item');
        const picked = await untilE(async () => (await pageJson()) !== exprBefore && (await pageJson()).includes(first));
        const manual = await page.$eval('.collection-list [data-mode="pick"]', (b) => b.classList.contains('is-on'));
        await page.click('.collection-list [data-mode="auto"]');
        const back = await untilE(async () => (await pageJson()) === exprBefore);
        const shownAuto = await page.$eval('.collection-list .list-auto', (e) => getComputedStyle(e).display !== 'none');
        check('éléments : liste de collection en choix manuel (réglages automatiques masqués, contenu choisi) puis automatique', hiddenAuto && picked && manual && back && shownAuto, JSON.stringify({ hiddenAuto, picked, manual, back, shownAuto }));
        // Historique rendu (l'essai d'annulation complète plus bas ne dispose que de 50 retours).
        for (let i = 0; i < 2; i++) { await page.click('.editor-toolbar .btn-undo'); await page.waitForTimeout(400); }
      }
      await frame.locator('.intro-agency [data-revel-base="collection"] article h3').first().click();
      await page.waitForSelector('[data-bound="block-bound-text-label"] select');
      await page.waitForFunction(() => document.querySelectorAll('[data-bound="block-bound-text-label"] select option').length > 2);
      const boundTitle = await page.inputValue('[data-bound="block-bound-text-label"] select');
      const opts = await page.$$eval('[data-bound="block-bound-text-label"] select option', (o) => o.map((x) => x.value));
      const other = opts.find((v) => v && v !== 'title');
      await page.selectOption('[data-bound="block-bound-text-label"] select', other);
      const rebound = await untilE(async () => (await pageJson()).includes(`"expr":"item.data.${other}"`));
      check('éléments : texte d\'un élément de la liste relié à un champ du contenu', boundTitle === 'title' && rebound, `${boundTitle} -> ${other}`);
      if (shots) await page.screenshot({ path: `${shots}/editeur-liste-collection.png` });
      // Outil « Champ CMS » (D-182) : collection et champ en menus, aucune expression ; affiché en
      // image puis en texte ; champ vide : élément masqué (condition) puis gardé ; outil posé relié.
      {
        const tool = '.cms-field-tool';
        await page.waitForSelector(`${tool} [data-bound="cms-field-collection"] select`);
        const noCode = !(await page.$eval(tool, (e) => e.textContent)).includes('{{');
        // Calque d'un champ relié (D-196) : icône du CMS, nom du champ.
        const layer = await untilE(async () => (await page.$$eval('.layers .layer.is-selected', (l) => l.map((e) => !!e.querySelector('.layer-icon.is-cms') && !/Paragraphe|Titre \d/.test(e.querySelector('.layer-label')?.textContent || '')))).some(Boolean));
        await page.selectOption(`${tool} [data-bound="cms-field-empty"] select`, 'hide');
        const hidden = await untilE(async () => (await pageJson()).includes(`"cond":"item.data.${other}"`));
        await page.waitForFunction((t) => document.querySelector(`${t} [data-bound="cms-field-empty"] select`)?.value === 'hide', tool);
        await page.selectOption(`${tool} [data-bound="cms-field-empty"] select`, 'keep');
        const kept = await untilE(async () => !(await pageJson()).includes(`"cond":"item.data.${other}"`));
        await page.click(`${tool} [data-as="link"]`);
        const asLink = await untilE(async () => /"tag":"a","attrs":\[[^\]]*"href","value":"\{\{ item\.url \}\}"/.test(await pageJson()));
        await page.waitForSelector(`${tool} [data-as="link"].is-on`);
        await page.click('.editor-toolbar .btn-undo');
        await page.waitForSelector(`${tool} [data-as="text"].is-on`);
        await page.click('.dock-tab[data-panel="insert"]');
        const before = (await pageJson()).split('"expr":"item.data.').length;
        await page.dblclick('.insert-item[data-item="insert-cms-field"]');
        const added = await untilE(async () => (await pageJson()).split('"expr":"item.data.').length === before + 1);
        check('éléments : outil « Champ CMS » (menus sans expression, calque nommé, champ vide masqué puis gardé, affiché en lien, outil posé relié)',
          noCode && layer && hidden && kept && asLink && added, JSON.stringify({ noCode, layer, hidden, kept, asLink, added }));
        if (added) { await page.click('.editor-toolbar .btn-undo'); await page.waitForTimeout(400); }
        for (let i = 0; i < 2; i++) { await page.click('.editor-toolbar .btn-undo'); await page.waitForTimeout(400); }
      }
      // Grille : élément et ses règles de style.
      await page.click('.dock-tab[data-panel="layers"]');
      await page.click('.layers .layer[data-tech*="section.intro-agency"] .layer-label');
      await page.click('.dock-tab[data-panel="insert"]');
      // Un clic seul n'ajoute rien ; le double-clic ajoute, page mise à jour sur place (pas de
      // rechargement : animations non rejouées).
      await frameOf().evaluate(() => { window.__sansRechargement = 1; });
      const before1 = await pageJson();
      await page.click('.insert-item[data-item="insert-grid"]');
      await page.waitForTimeout(500);
      const oneClick = (await pageJson()) === before1;
      await page.dblclick('.insert-item[data-item="insert-grid"]');
      const grid = await untilE(async () => (await frame.locator('.intro-agency [data-revel-base="grid"] > div').count()) === 2);
      check('ajouter : un clic n\'ajoute rien, un double-clic ajoute', oneClick && grid);
      check('canevas : page mise à jour sur place après un ajout (sans rechargement)',
        await frameOf().evaluate(() => window.__sansRechargement === 1));
      const gridCss = await frame.locator('.intro-agency [data-revel-base="grid"]').evaluate((g) => getComputedStyle(g).display);
      check('éléments : grille insérée avec ses styles', grid && gridCss === 'grid', gridCss);
      // Icône : dessin choisi dans les réglages.
      await page.dblclick('.insert-item[data-item="insert-icon"]');
      await page.click('.dock-tab[data-panel="styles"]');
      await page.click('.icon-tab[data-tab="icons-objects"]');
      await page.waitForSelector('.icon-choice[data-icon="coeur"]');
      await page.click('.icon-choice[data-icon="coeur"]');
      const heart = await untilE(async () => (await frame.locator('svg[data-icon="coeur"]').count()) === 1);
      check('éléments : icône insérée, dessin changé', heart);
      // Code HTML écrit tel quel.
      await page.click('.dock-tab[data-panel="insert"]');
      await page.dblclick('.insert-item[data-item="insert-embed"]');
      await page.click('.dock-tab[data-panel="styles"]');
      await page.waitForSelector('.embed-code');
      await page.fill('.embed-code', '<p class="essai-code">Bonjour</p>');
      await page.locator('.embed-code').blur();
      const embed = await untilE(async () => (await frame.locator('.essai-code').count()) === 1);
      check('éléments : code HTML écrit tel quel', embed);
      // Bloc prêt à l'emploi : section complète avec ses icônes et ses styles.
      await page.click('.dock-tab[data-panel="layers"]');
      await page.click('.layers .layer[data-tech*="section.intro-agency"] .layer-label');
      await page.click('.dock-tab[data-panel="insert"]');
      await page.locator('.insert-item[data-item="insert-block-features"]').scrollIntoViewIfNeeded();
      await page.dblclick('.insert-item[data-item="insert-block-features"]');
      const block = await untilE(async () => (await frame.locator('.bloc-avantages .bloc-avantage .icone').count()) === 3);
      const blockCss = block && await frame.locator('.bloc-avantages__grille').evaluate((g) => getComputedStyle(g).display);
      check('éléments : bloc prêt à l\'emploi (avantages, icônes, styles)', block && blockCss === 'grid', String(blockCss));
      // Onglets et accordéon (6.4), animation Lottie (6.2), ajoutés depuis le panneau Ajouter.
      const addIn = async (key) => {
        await page.click('.dock-tab[data-panel="layers"]');
        await page.click('.layers .layer[data-tech*="section.intro-agency"] .layer-label');
        await page.click('.dock-tab[data-panel="insert"]');
        await page.locator(`.insert-item[data-item="insert-${key}"]`).scrollIntoViewIfNeeded();
        await page.dblclick(`.insert-item[data-item="insert-${key}"]`);
      };
      // Élément vide : icône et hauteur d'environ 50 px dans le canevas seulement.
      await addIn('container');
      const empty = await untilE(async () => (await frame.locator('.intro-agency [data-rv-empty="box"]').count()) > 0);
      const emptyH = empty ? await frame.locator('.intro-agency [data-rv-empty="box"]').first().evaluate((e) => e.getBoundingClientRect().height) : 0;
      check('canevas : élément vide montré (icône, environ 50 px de haut)', empty && emptyH >= 48, String(emptyH));
      await addIn('tabs');
      const tabsIn = await untilE(async () => (await frame.locator('.intro-agency [data-revel-tabs] [data-revel-tab]').count()) === 2
        && (await frame.locator('.intro-agency [data-revel-tabs] [data-revel-panel]').count()) === 2);
      // Élément dans les onglets sans rôle : un seul choix « Rôle » (groupé par élément
      // interactif) ; une fois choisi, les réglages de ce rôle.
      await frame.locator('.intro-agency [data-revel-tabs] [data-revel-panel] p').first().click();
      await page.click('.dock-tab[data-panel="styles"]');
      // Rôle : réglage avancé (D-159), rubrique repliée en bas de Styles.
      await page.evaluate(() => { const d = document.querySelector('.advanced-settings'); if (d) d.open = true; });
      await page.waitForSelector('.insp-group[data-role="picker"] select');
      const groups = await page.$$eval('.insp-group[data-role="picker"] optgroup', (g) => g.map((x) => x.label));
      const others = await page.$$eval('.styles .insp-group:not([data-role="picker"]) select option', (o) => o.map((x) => x.textContent).filter((t) => /Onglet|Panneau/.test(t)));
      check('rôle : un seul choix pour un élément sans rôle (groupé)', groups.includes('Dans les onglets') && others.length === 0, groups.join(', '));
      await page.locator('.insp-group[data-role="picker"] select').selectOption({ label: 'Panneau' });
      const panelSet = await untilE(async () => (await frame.locator('.intro-agency [data-revel-panel] p[data-revel-panel]').count()) === 1);
      await page.waitForFunction(() => !document.querySelector('.insp-group[data-role="picker"]'));
      check('rôle : choisi (attribut posé), réglages du rôle à la place du choix', panelSet);
      await addIn('accordion');
      const accIn = await untilE(async () => (await frame.locator('.intro-agency [data-revel-base="accordion-group"][data-revel-accordion] > details > summary[data-revel-part="summary"]').count()) === 3);
      check('éléments : onglets (deux boutons, deux panneaux), accordéon', tabsIn && accIn);
      // Élément construit fermé (D-159) : un clic sur une partie (bouton d'onglet) choisit
      // l'élément ; « Décomposer » retire la fermeture.
      {
        await frame.locator('.intro-agency [data-revel-tabs] [data-revel-tab]').first().click();
        await page.click('.dock-tab[data-panel="styles"]');
        await page.waitForSelector('.styles .style-layerbar-name');
        const rootPick = await page.$eval('.editor-status .node-crumb.is-on', (e) => e.dataset.tech);
        const closedRow = await page.$eval('.styles .style-layerbar-name', (e) => e.textContent.trim());
        // « Décomposer » : au clic droit sur la ligne des calques, plus dans le panneau Styles (D-177).
        const noButton = (await page.$('.styles .widget-decompose')) === null;
        const classesLabel = (await page.textContent('.styles .style-target-label')).trim();
        await page.click('.dock-tab[data-panel="layers"]');
        await page.click('.layers .layer.is-selected', { button: 'right' });
        await page.click('.ctx-menu .menu-item:has-text("Décomposer")');
        check('panneau Styles : pas de bouton « Décomposer », champ des classes nommé', noButton && classesLabel === 'Classes', classesLabel);
        const opened = await untilE(async () => (await frame.locator('.intro-agency [data-revel-tabs][data-revel-widget]').count()) === 0
          && (await frame.locator('.intro-agency [data-revel-tabs]').count()) === 1);
        check('élément fermé : clic sur une partie = l\'élément entier (Onglets), Décomposer',
          rootPick === 'div' && closedRow === 'Onglets' && opened, `${rootPick} · ${closedRow}`);
      }
      // Barre de progression (D-110) : ajoutée, suit la colonne qui la contient puis la page.
      await addIn('progress');
      const barIn = await untilE(async () => (await frame.locator('.intro-agency [data-revel-base="progress"][data-revel-progress="parent"] > [data-revel-part="fill"]').count()) === 1);
      // Barre ajoutée : déjà choisie (la cliquer dans le canevas viserait 4 px de haut).
      await page.click('.dock-tab[data-panel="styles"]');
      await page.locator('.content-settings .seg button', { hasText: 'Page' }).click();
      const barPage = await untilE(async () => (await frame.locator('.intro-agency [data-revel-base="progress"][data-revel-progress="page"]').count()) === 1);
      check('éléments : barre de progression (colonne, puis page)', barIn && barPage);
      // Maçonnerie (D-110) : grille du bloc « avantages » mise en maçonnerie puis remise.
      await frame.locator('.bloc-avantages .bloc-avantage').first().click();
      await page.click('.node-crumb[data-tech*="bloc-avantages__grille"]');
      await page.click('.dock-tab[data-panel="styles"]');
      const gridSel = await untilE(async () => (await page.locator('.tool-toggle[data-tool="masonry"]').count()) > 0);
      if (gridSel) {
        await page.click('.tool-toggle[data-tool="masonry"]');
        const masOn = await untilE(async () => (await frame.locator('.bloc-avantages__grille[data-revel-masonry]').count()) === 1);
        await page.click('.tool-toggle[data-tool="masonry-order"]');
        const masOrder = await untilE(async () => (await frame.locator('.bloc-avantages__grille[data-revel-masonry="order"]').count()) === 1);
        await page.click('.tool-toggle[data-tool="masonry"]');
        const masOff = await untilE(async () => (await frame.locator('.intro-agency [data-revel-masonry]').count()) === 0);
        check('grille : maçonnerie posée (colonnes à tour de rôle) puis retirée', masOn && masOrder && masOff);
      } else {
        check('grille : maçonnerie posée puis retirée', false, 'bouton absent');
      }
      // Navigation qui suit la section affichée (D-111) : réglage proposé pour un élément qui
      // contient des liens vers des sections ; cible « … qui le contient » des interactions.
      {
        const s0 = await siteE();
        let owner = null; let sectionId = null;
        const findSec = (nodes, o) => { for (const n of nodes || []) { if (n.node === 'element' && (n.attrs || []).some((a) => a.name === 'class' && /intro-agency/.test(a.value || ''))) { owner = o; sectionId = n.id; return; } findSec(n.children, o); } };
        for (const pg of s0.pages) if (!sectionId) findSec(pg.body, { kind: 'page', id: pg.id });
        const link = { node: 'element', id: 'xliene2e', tag: 'a', attrs: [{ name: 'href', value: '#e2e-cible' }], children: [{ node: 'text', text: 'Cible' }] };
        await invoke('edit_apply', { command: { cmd: 'insert', parent: { owner, node: sectionId, branch: 'children' }, index: 0, node: { node: 'element', id: 'xnave2e0', tag: 'nav', attrs: [{ name: 'class', value: 'nav-e2e' }], children: [link] } }, coalesce: false });
        await page.click('.dock-tab[data-panel="layers"]');
        await page.click('.layers .layer[data-tech*="nav.nav-e2e"] .layer-label');
        await page.click('.dock-tab[data-panel="styles"]');
        await page.waitForSelector('#insp-spy');
        await page.click('.row-switch:has(#insp-spy) .switch');
        const spyOn = await untilE(async () => (await frame.locator('nav.nav-e2e[data-revel-spy="section"]').count()) === 1);
        check('navigation : suit la section affichée (réglage de l\'élément)', spyOn);
        await page.click('.dock-tab[data-panel="layers"]');
        await page.click('.layers .layer:has-text("Cible") .layer-label');
        await page.click('.dock-tab[data-panel="interactions"]');
        await page.click('.act-family .anim-add');
        const closest = await untilE(async () => (await page.$$eval('.act-family select option', (o) => o.map((x) => x.value))).includes('closest:.nav-e2e'));
        check('interactions : cible « élément qui le contient »', closest);
        const s1 = await siteE();
        let navId = null;
        const findNav = (nodes) => { for (const n of nodes || []) { if (n.node === 'element' && n.tag === 'nav' && (n.attrs || []).some((a) => a.value === 'nav-e2e')) navId = n.id; findNav(n.children); } };
        for (const pg of s1.pages) findNav(pg.body);
        if (navId) await invoke('edit_apply', { command: { cmd: 'remove', at: { owner, node: navId } }, coalesce: false });
        // Retrait fait hors de l'interface : attendre qu'elle l'ait repris.
        await untilE(async () => (await frame.locator('nav.nav-e2e').count()) === 0
          && (await page.locator('.layers .layer[data-tech*="nav.nav-e2e"]').count()) === 0, 15000);
      }
      // Gestionnaire de classes (D-113) : liste, recherche, renommer partout, inutilisées.
      {
        await page.click('.panels-menu > summary');
        const listed = await page.$('.panels-pop .menu-item--check:has-text("Classes")');
        await page.click('.panels-menu > summary');
        await page.click('.dock-tab[data-panel="classes"]');
        await page.waitForSelector('.class-row');
        const nClasses = await page.locator('.class-row').count();
        await page.fill('.class-manager .panel-search input', 'intro-agency');
        await page.click('.class-row[data-class="intro-agency"]');
        await page.waitForSelector('.class-detail .class-use');
        const uses = await page.locator('.class-detail .class-use').count();
        await page.click('.class-detail [data-action="rename"]');
        await page.waitForSelector('.dialog input');
        await page.fill('.dialog input', 'Intro Agence E2E');
        await page.click('.dialog button[type="submit"]');
        const renamed = await untilE(async () => (await frame.locator('section.intro-agence-e2e').count()) > 0
          && (await frame.locator('.intro-agency').count()) === 0, 15000);
        const ruleOk = (await siteE()).stylesheet.items.some((i) => i.item === 'rule' && i.selector.includes('.intro-agence-e2e'));
        check('classes : panneau listé, classe renommée partout (éléments et styles, nom proposé)',
          !!listed && nClasses > 20 && uses > 0 && renamed && ruleOk, `${nClasses} classes, ${uses} élément(s)`);
        if (shots) await page.screenshot({ path: `${shots}/editeur-classes.png` });
        // Retour au nom d'origine par le même panneau (double-clic d'une pastille dans Styles).
        await page.fill('.class-manager .panel-search input', 'intro-agence-e2e');
        await page.click('.class-row[data-class="intro-agence-e2e"]');
        await page.click('.class-detail .class-use');
        await page.click('.dock-tab[data-panel="styles"]');
        await page.dblclick('.sel-chip-name:has-text("intro-agence-e2e")');
        await page.waitForSelector('.dialog input');
        await page.fill('.dialog input', 'intro-agency');
        await page.click('.dialog button[type="submit"]');
        const back = await untilE(async () => (await frame.locator('section.intro-agency').count()) > 0, 15000);
        await page.click('.dock-tab[data-panel="classes"]');
        await page.fill('.class-manager .panel-search input', '');
        await page.click('.class-manager [data-action="unused-filter"]');
        const unusedRows = await page.locator('.class-row').count();
        const allUnused = await page.locator('.class-row:not(.is-unused)').count() === 0;
        await page.click('.class-manager [data-action="unused-filter"]');
        check('classes : renommée depuis Styles (double-clic), filtre des classes inutilisées', back && allUnused, `${unusedRows} inutilisée(s)`);
        await page.click('.dock-tab[data-panel="pages"]');
      }
      await addIn('lottie');
      const lottieIn = await untilE(async () => (await frame.locator('.intro-agency [data-revel-base="lottie"][data-lottie]').count()) === 1);
      await page.click('.dock-tab[data-panel="styles"]');
      await page.locator('.styles label.field:has(> .label:text-is("Lecture")) select').selectOption('hover');
      const hover = await untilE(async () => (await frame.locator('.intro-agency [data-revel-base="lottie"][data-lottie-play="hover"]').count()) === 1);
      check('éléments : animation Lottie ajoutée, lecture au survol', lottieIn && hover);
      // Modèle 3D (D-160) : élément fermé, repère vide, fichier choisi et rendu dans le canevas,
      // animation du fichier proposée, caméra chiffrée puis réglée au glisser, boutons des vues.
      const glbPath = siteDir ? path.join(siteMedia, 'essai-3d.glb') : null;
      if (glbPath) {
        fs.writeFileSync(glbPath, Buffer.from(GLB_ESSAI, 'base64'));
        await addIn('model');
        const modelIn = await untilE(async () => (await frame.locator('.intro-agency [data-revel-base="model"][data-revel-widget] [data-model-do="reset"]').count()) === 1);
        const modelEmpty = await untilE(async () => (await frame.locator('.intro-agency [data-revel-base="model"][data-rv-empty="model"]').count()) === 1);
        await page.click('.dock-tab[data-panel="styles"]');
        await page.waitForSelector('[data-model-settings] input[data-model-file="data-model"]');
        await page.click('[data-model-settings] input[data-model-file="data-model"]');
        await page.waitForSelector('.picker-tile[data-url$="essai-3d.glb"]');
        await page.click('.picker-tile[data-url$="essai-3d.glb"]');
        // Chargé à l'approche de l'écran : l'élément est amené à l'écran.
        await frame.locator('.intro-agency [data-revel-base="model"]').first().scrollIntoViewIfNeeded().catch(() => {});
        const loaded = await untilE(async () => (await frame.locator('.intro-agency [data-revel-base="model"][data-model-state="ready"] > canvas[data-rv-live]').count()) === 1, 30000);
        const modelState = await frame.locator('.intro-agency [data-revel-base="model"]').first().evaluate((el) =>
          `${el.getAttribute('data-model')} ${el.getAttribute('data-model-state')} ${!!window.RevelModel}`).catch((e) => e.message);
        check('modèle 3D : ajouté fermé, repère vide, fichier rendu dans le canevas', modelIn && modelEmpty && loaded,
          `${modelIn} ${modelEmpty} ${modelState}`);
        if (!loaded) throw new Error('modèle 3D non chargé');
        const anim = await untilE(async () => (await page.locator('select[data-model-select="data-model-animation"] option[value="Tour"]').count()) === 1, 15000);
        const cam = await untilE(async () => (await page.locator('select[data-model-select="data-model-camera"] option[value="Vue"]').count()) === 1);
        if (anim) await page.selectOption('select[data-model-select="data-model-animation"]', 'Tour');
        const animSet = await untilE(async () => (await frame.locator('.intro-agency [data-revel-base="model"][data-model-animation="Tour"]').count()) === 1);
        check('modèle 3D : animations et caméras du fichier proposées', anim && cam && animSet);
        // Captures du panneau et du canevas dans les deux thèmes (contrôle visuel, D-160).
        if (shots) {
          await page.waitForTimeout(800);
          const theme = await page.evaluate(() => document.documentElement.getAttribute('data-theme'));
          for (const t of ['dark', 'light']) {
            await page.evaluate((v) => document.documentElement.setAttribute('data-theme', v), t);
            await page.waitForTimeout(400);
            await page.screenshot({ path: `${shots}/modele-3d-${t}.png` });
          }
          await page.evaluate((v) => (v ? document.documentElement.setAttribute('data-theme', v)
            : document.documentElement.removeAttribute('data-theme')), theme);
        }
        const view = () => frame.locator('.intro-agency [data-revel-base="model"]').evaluate((el) => window.RevelModel.view(el));
        await page.fill('[data-model-field="data-model-yaw"] .nbox-input', '45');
        await page.press('[data-model-field="data-model-yaw"] .nbox-input', 'Enter');
        const yawSet = await untilE(async () => (await frame.locator('.intro-agency [data-revel-base="model"][data-model-yaw="45"]').count()) === 1
          && Math.abs(((await view()) || {}).yaw - 45) <= 1);
        // Tourner dans le canevas : glisser fait tourner le modèle (l'élément ne bouge pas),
        // « Prendre la vue » écrit l'angle.
        await page.click('[data-action="model-orbit"]');
        const mb = await frame.locator('.intro-agency [data-revel-base="model"] > canvas[data-rv-live]').boundingBox();
        const mx = mb.x + mb.width / 2;
        const my = mb.y + mb.height / 3;
        await frame.locator('.intro-agency [data-revel-base="model"]').first().evaluate((el) => {
          const c = el.querySelector(':scope > canvas[data-rv-live]');
          window.__rvDbg = { down: 0, move: 0, start: 0, prevented: 0 };
          c.addEventListener('pointerdown', (e) => { window.__rvDbg.down++; if (e.defaultPrevented) window.__rvDbg.prevented++; });
          c.addEventListener('pointermove', () => { window.__rvDbg.move++; });
          el.__rvModel.controls.addEventListener('start', () => { window.__rvDbg.start++; });
        });
        await page.mouse.move(mx, my);
        await page.mouse.down();
        await page.mouse.move(mx + 160, my, { steps: 10 });
        await page.mouse.up();
        await page.waitForTimeout(700);
        const orbitDbg = await frame.locator('.intro-agency [data-revel-base="model"]').first().evaluate((el) => {
          const v = el.__rvModel;
          const r = el.getBoundingClientRect();
          const hit = document.elementFromPoint(r.left + r.width / 2, r.top + r.height / 3);
          return JSON.stringify({ dbg: window.__rvDbg, on: v && v.orbiting, en: v && v.controls && v.controls.enabled, view: window.RevelModel.view(el),
            hit: hit ? hit.tagName + (hit.hasAttribute('data-rv-live') ? '*' : '') : null });
        }).catch((e) => e.message);
        await page.click('[data-action="model-take"]');
        const taken = await untilE(async () => {
          const y = await frame.locator('.intro-agency [data-revel-base="model"]').getAttribute('data-model-yaw');
          return y !== null && y !== '45';
        });
        const notMoved = (await frame.locator('section.intro-agency [data-revel-base="model"]').count()) === 1;
        await page.click('[data-action="model-orbit"]');
        check('modèle 3D : caméra chiffrée, réglée au glisser puis prise', yawSet && taken && notMoved,
          `${await frame.locator('.intro-agency [data-revel-base="model"]').getAttribute('data-model-yaw')} ${orbitDbg}`);
        await page.check('input[data-model-button="views"]');
        const views = await untilE(async () => (await frame.locator('.intro-agency [data-revel-base="model"] [data-revel-part="views"] [data-model-do^="view:"]').count()) === 7);
        await page.selectOption('select[data-model-select="data-model-view"]', 'normals');
        const normals = await untilE(async () => (await frame.locator('.intro-agency [data-revel-base="model"] [data-model-do="view:normals"].is-active').count()) === 1);
        check('modèle 3D : boutons des vues ajoutés, vue « Normales » montrée', views && normals);
        if (shots) await frame.locator('.intro-agency [data-revel-base="model"]').screenshot({ path: `${shots}/editeur-modele-3d.png` });
        // Calques (vues en bandes obliques égales, nommées) et compteur de triangles et de vertex.
        await page.selectOption('select[data-model-select="data-model-view"]', 'layers');
        const layers = await untilE(async () => (await frame.locator('.intro-agency [data-revel-base="model"] [data-rv-layer]').count()) === 5
          && (await frame.locator('.intro-agency [data-revel-base="model"]').getAttribute('data-model-shown')) === 'layers'
          && (await frame.locator('.intro-agency [data-revel-base="model"] [data-model-do="view:layers"].is-active').count()) === 1);
        const layerNames = await frame.locator('.intro-agency [data-revel-base="model"] [data-rv-layers]').innerText().catch(() => '');
        await page.check('input[data-model-toggle="data-model-stats"]');
        const stats = await untilE(async () => {
          const l = await frame.locator('.intro-agency [data-revel-base="model"] [data-rv-stat]').evaluateAll((xs) => xs.map((x) => x.getAttribute('aria-label') + '|' + !!x.querySelector('svg')));
          return l.length === 2 && /^Triangles : [\d\s\u202f,.]+\|true$/.test(l[0]) && /^Vertex : [\d\s\u202f,.]+\|true$/.test(l[1]);
        });
        check('modèle 3D : vue « Calques » (5 bandes nommées et le rendu) et compteur triangles / vertex en icônes', layers && stats
          && /Normales/.test(layerNames) && /Filaire/.test(layerNames), layerNames.replace(/\s+/g, ' '));
        if (shots) {
          await frame.locator('.intro-agency [data-revel-base="model"]').evaluate(() => new Promise((r) => setTimeout(r, 1500)));
          for (const t of ['dark', 'light']) {
            await page.evaluate((v) => document.documentElement.setAttribute('data-theme', v), t);
            await page.waitForTimeout(400);
            await frame.locator('.intro-agency [data-revel-base="model"]').screenshot({ path: `${shots}/editeur-modele-3d-calques-${t}.png` });
          }
          await page.evaluate(() => document.documentElement.setAttribute('data-theme', 'dark'));
        }
        await page.uncheck('input[data-model-toggle="data-model-stats"]');
        await page.selectOption('select[data-model-select="data-model-view"]', 'normals');
        if (shots) {
          // Réglages du modèle dans les deux thèmes : colonne du panneau, en haut des réglages
          // puis sur le rendu.
          const col = page.locator('.dock-col:has([data-model-settings])');
          for (const theme of ['dark', 'light']) {
            await page.evaluate((t) => document.documentElement.setAttribute('data-theme', t), theme);
            await page.locator('[data-model-settings]').evaluate((e) => e.scrollIntoView({ block: 'start' }));
            await page.waitForTimeout(200);
            await col.screenshot({ path: `${shots}/editeur-modele-3d-reglages-${theme}-1.png` });
            await page.locator('[data-model-field="data-model-exposure"]').evaluate((e) => e.scrollIntoView({ block: 'start' }));
            await page.waitForTimeout(200);
            await col.screenshot({ path: `${shots}/editeur-modele-3d-reglages-${theme}-2.png` });
          }
          await page.evaluate(() => document.documentElement.setAttribute('data-theme', 'dark'));
        }
        // Format (D-160) : un seul élément « Modèle 3D » ; Marmoset se choisit dans ses réglages,
        // l'élément est gardé (même calque, mêmes classes), puis retour au format GLB / glTF.
        const modelId = await frame.locator('.intro-agency [data-revel-base="model"]').first().getAttribute('data-rv');
        const oneTile = (await page.locator('.insert-item[data-item="insert-mview"]').count()) === 0;
        await page.click('[data-model-settings] [data-model-kind="mview"]');
        const toMview = await untilE(async () => (await frame.locator(`[data-rv="${modelId}"][data-revel-base="mview"][data-mview]`).count()) === 1
          && (await frame.locator('.intro-agency [data-revel-base="model"]').count()) === 0);
        const mviewPanel = await untilE(async () => (await page.locator('[data-mview-settings] [data-model-kind="mview"].is-on').count()) === 1);
        if (shots) {
          await page.waitForTimeout(500);
          for (const t of ['dark', 'light']) {
            await page.evaluate((v) => document.documentElement.setAttribute('data-theme', v), t);
            await page.waitForTimeout(400);
            await page.screenshot({ path: `${shots}/modele-3d-marmoset-${t}.png` });
          }
          await page.evaluate(() => document.documentElement.setAttribute('data-theme', 'dark'));
        }
        if (mviewPanel) await page.click('[data-mview-settings] [data-model-kind="model"]');
        const backToModel = await untilE(async () => (await frame.locator(`[data-rv="${modelId}"][data-revel-base="model"] [data-model-do="reset"]`).count()) === 1);
        check('modèle 3D : format Marmoset choisi dans ses réglages, élément gardé, retour au GLB / glTF',
          oneTile && toMview && mviewPanel && backToModel, `${oneTile} ${toMview} ${mviewPanel} ${backToModel}`);
        fs.rmSync(glbPath, { force: true });
      }
      // Média au survol (D-99) : liste de collection et média ajoutés ; le média piloté par la
      // liste choisie comme source ; éléments survolés listés et sélectionnables.
      await addIn('collection-list');
      const listIn = await untilE(async () => (await frame.locator('section.intro-agency [data-revel-base="collection"] a').count()) > 0);
      // Un seul outil Vidéo (D-172) : fonction « Média au survol » choisie dans ses réglages.
      await addIn('video');
      await page.click('.dock-tab[data-panel="styles"]');
      await page.click('.tool-function [data-fn="fn-hover-media"]');
      const mediaIn = await untilE(async () => (await frame.locator('video[data-revel-base="hover-media"]').count()) === 1);
      await page.click('.dock-tab[data-panel="styles"]');
      await page.waitForSelector('.hover-media[data-hover="display"] [data-hover="source"] select');
      const listOpt = await page.$eval('.hover-media[data-hover="display"] [data-hover="source"] select',
        (sel) => [...sel.options].map((o) => o.value).find((v) => v.startsWith('list:')));
      await page.selectOption('.hover-media[data-hover="display"] [data-hover="source"] select', listOpt);
      const linked = await untilE(async () => (await frame.locator('.intro-agency [data-revel-base="collection"] a[data-revel-media-for]').count()) > 0);
      await page.waitForSelector('.hover-media[data-hover="display"] .hover-row');
      check('média au survol : piloté par la liste choisie, éléments survolés listés', listIn && mediaIn && linked, String(listOpt));
      if (shots) await page.locator('.hover-media[data-hover="display"]').screenshot({ path: `${shots}/editeur-media-survol.png` });
      await page.click('.hover-media[data-hover="display"] .hover-row .icon-btn');
      await page.waitForSelector('.hover-media[data-hover="trigger"] [data-hover="shown-in"] select');
      check('média au survol : élément survolé sélectionné, média où il s\'affiche', true);
      // Champ de la vidéo : seulement les champs qui en donnent une (fichier, adresse de vidéo).
      const srcOpts = await page.$$eval('.hover-media [data-hover="src-field"] select option', (o) => o.map((x) => x.value).filter(Boolean));
      const noField = await page.$('.hover-media [data-hover="no-field"]');
      check('média au survol : seuls les champs qui donnent une vidéo proposés',
        (srcOpts.length > 0 || !!noField) && !srcOpts.some((v) => /^(title|titre|slug|client|description)$/.test(v)), srcOpts.join(', ') || 'aucun (message)');
      await page.click('.canvas-area', { position: { x: 5, y: 5 } }).catch(() => {});
      for (let i = 0; i < 50; i++) {
        if (JSON.stringify(await siteE()) === docE) break;
        await page.keyboard.press('Control+z');
        await page.waitForTimeout(300);
      }
      const undoneE = await untilE(async () => JSON.stringify(await siteE()) === docE, 20000);
      check('éléments : Ctrl+Z, document identique', undoneE, undoneE ? '' : diffHint(docE, JSON.stringify(await siteE())));
    }
    // Tri et filtre des médias : liste ouverte aux couleurs de Revel (sélecteur personnalisable).
    {
      await page.click('.dock-tab[data-panel="assets"]').catch(() => {});
      const sel = await page.$('.media-tools .mini-select select');
      if (sel) {
        const st = await sel.evaluate((s) => ({ supported: CSS.supports('appearance', 'base-select'), appearance: getComputedStyle(s).appearance }));
        check('médias : tri et filtre en listes de Revel (pas la liste du système)', !st.supported || st.appearance === 'base-select', JSON.stringify(st));
      }
    }
    // Composants : dossier, rangement par le menu contextuel.
    await assetsView(page, 'components');
    await page.waitForSelector('.components .component-row');
    await page.click('.components .panel-foot .icon-btn[title="Nouveau dossier"]');
    await page.keyboard.type('Cartes');
    await page.keyboard.press('Enter');
    await page.waitForSelector('.components .list-folder[data-folder="Cartes"]');
    await page.click('.components .component-row[data-component="piece-card"]', { button: 'right' });
    await page.click('.ctx-menu .menu-item:has-text("Cartes")');
    await page.waitForSelector('.components .list-folder[data-folder="Cartes"] + .component-row[data-component="piece-card"]');
    await page.click('.components .list-folder[data-folder="Cartes"]');
    await page.waitForTimeout(150);
    const hiddenRow = !(await page.$('.components .component-row[data-component="piece-card"]'));
    await page.click('.components .list-folder[data-folder="Cartes"]');
    check('composants : dossier créé, composant rangé, dossier replié', hiddenRow && (await lib()).components.items['piece-card'] === 'Cartes');
    if (shots) await page.locator('.dock-col--left').screenshot({ path: `${shots}/editeur-composants.png` });
    for (let i = 0; i < 6; i++) {
      await page.click('.canvas-area', { position: { x: 5, y: 5 } }).catch(() => {});
      await page.keyboard.press('Control+z');
      await page.waitForTimeout(120);
    }
    await page.waitForFunction(async () => true);
    check('rangement : tout annulé, document identique', JSON.stringify((await invoke('edit_open')).site) === docV);
    // Pages : pages fixes et collections (modèle) ; contenu affiché sous sa collection repliée ;
    // design propre créé puis retiré (fichier du contenu, .pages.yml), annulé ; menu des pages
    // dans la barre d'outils quand le panneau Pages est fermé.
    await page.click('.dock-tab[data-panel="pages"]');
    await page.waitForSelector('.pages .collection-row[data-collection="pieces"]');
    const entriesListed = await page.$$eval('.pages .entry-row', (r) => r.length);
    // Clic sur la collection : son modèle des pages (page interne, tous les champs).
    await page.click('.pages .collection-row[data-collection="pieces"]');
    await page.waitForSelector('.pages .collection-row[data-collection="pieces"].is-current');
    await page.waitForSelector('.pages .template-row.is-on');
    await waitFrame(() => document.readyState === 'complete' && location.pathname === '/__revel/template/pieces/' && !!document.querySelector('[data-rv]'), 'modèle des pages');
    const tplRows = await page.$$eval('.pages .entry-row', (r) => r.length);
    check('pages : clic sur une collection, son modèle des pages (page interne)', tplRows === 1);
    // Un contenu : collection dépliée, premier contenu, collection repliée.
    await page.click('.pages .collection-row[data-collection="pieces"] .list-chevron');
    await page.click('.pages .entry-row:not(.template-row) >> nth=0');
    await page.click('.pages .collection-row[data-collection="pieces"] .list-chevron');
    const entryUrl0 = await page.$eval('.pages .entry-row.is-on', (r) => r.dataset.url);
    const shownRows = await page.$$eval('.pages .entry-row', (r) => r.length);
    check('pages : collections (modèles) sans leurs contenus ; contenu affiché sous sa collection repliée', entriesListed === 0 && shownRows === 1 && !(await page.$('.page-pick')), entryUrl0);
    await waitFrame(() => document.readyState === 'complete' && location.pathname !== '/__revel/template/pieces/' && !!document.querySelector('[data-rv]'), 'contenu');
    const pinfo = (await invoke('edit_pages')).find((p) => p.url === entryUrl0);
    const colFolder = (await invoke('edit_open')).site.collections.find((c) => c.id === pinfo.collection).folder;
    const entryFile = path.join(siteDir, colFolder, pinfo.file + '.md');
    const entry0 = fs.readFileSync(entryFile, 'utf8');
    const pagesYml = path.join(siteDir, '.pages.yml');
    const yml0 = fs.existsSync(pagesYml) ? fs.readFileSync(pagesYml, 'utf8') : null;
    const docP = JSON.stringify((await invoke('edit_open')).site);
    check('pages : modèle de la collection signalé dans la barre d\'outils', !!(await page.$('.design-chip:not(.is-own)')));
    await page.click('.design-chip .icon-btn');
    await page.waitForSelector('.design-chip.is-own', { timeout: 15000 });
    const own = (await invoke('edit_pages')).find((p) => p.url === entryUrl0).layout;
    const entry1 = fs.readFileSync(entryFile, 'utf8');
    const yml1 = yml0 === null ? null : fs.readFileSync(pagesYml, 'utf8');
    check('pages : design propre (copie du modèle, clé layout du contenu, champ caché dans .pages.yml)',
      /--/.test(own) && entry1.includes('layout: ' + own) && !!(await invoke('edit_open')).site.layouts.find((l) => l.id === own)
        && (yml0 === null || yml1.includes('name: layout')) && !!(await page.$('.pages .entry-row.is-on .list-badge')), own);
    await page.click('.design-chip .icon-btn');
    await page.waitForSelector('.design-chip:not(.is-own)', { timeout: 15000 });
    check('pages : retour au modèle (clé et gabarit retirés)', !fs.readFileSync(entryFile, 'utf8').includes('layout:') && !(await invoke('edit_open')).site.layouts.find((l) => l.id === own));
    for (let i = 0; i < 2; i++) {
      await page.click('.canvas-area', { position: { x: 5, y: 5 } }).catch(() => {});
      await page.keyboard.press('Control+z');
      await page.waitForTimeout(400);
    }
    await page.waitForFunction(() => !!document.querySelector('.design-chip:not(.is-own)'));
    check('pages : annulé, contenu, .pages.yml et document identiques', fs.readFileSync(entryFile, 'utf8') === entry0
      && (yml0 === null || fs.readFileSync(pagesYml, 'utf8') === yml0) && JSON.stringify((await invoke('edit_open')).site) === docP);
    await page.click('.dock-tab[data-panel="pages"]', { button: 'right' });
    await page.click('.ctx-menu .menu-item:has-text("Fermer")');
    await page.click('.page-pick > summary');
    await page.waitForSelector('.page-pop .page-row');
    await page.click('.page-pop .page-row[data-url="/"]');
    await page.waitForFunction(() => !document.querySelector('.page-pick[open]'));
    await waitFrame(() => document.readyState === 'complete' && location.pathname === '/', 'accueil');
    check('pages : menu des pages dans la barre d\'outils (panneau fermé)', !(await page.$('.design-chip')));
    if (shots) await page.screenshot({ path: `${shots}/editeur-pages-menu.png` });
    await page.click('.panels-menu > summary');
    await page.click('.panels-pop .menu-item--check:has-text("Pages")');
    await page.click('.panels-menu > summary');
    await page.waitForFunction(() => !document.querySelector('.page-pick'));
    // Gabarit du site (celui de l'accueil) : `base` (Eyecandy) ou `layouts/base` (site importé).
    const BASE = (await invoke('edit_open')).site.pages.find((p) => p.path === '/').layout;
    // Pages (3.4) : nouvelle page ouverte, paramètres (référencement, adresse avec redirection,
    // brouillon), dossier, page rangée ; référencement d'une page lu dans un fichier de données ;
    // tout annulé (document et fichiers identiques).
    {
      const doc34 = JSON.stringify((await invoke('edit_open')).site);
      // Référencement lu dans un fichier de données (site importé) ou dans le site (Eyecandy).
      const agenceYml = path.join(siteDir, 'src/_data/pages/agence.yml');
      const dataFile = fs.existsSync(agenceYml);
      const agence0 = dataFile ? fs.readFileSync(agenceYml, 'utf8') : '';
      const site34 = () => invoke('edit_open').then((o) => o.site);
      await page.click('.dock-tab[data-panel="pages"]');
      await page.click('.pages .panel-foot .icon-btn[title="Nouvelle page"]');
      await page.keyboard.type('Offres d\'été');
      await page.keyboard.press('Enter');
      await page.waitForSelector('.pages .page-row[data-url="/offres-d-ete/"]');
      await waitFrame(() => location.pathname === '/offres-d-ete/' && !!document.querySelector('h1'), 'nouvelle page');
      const np = (await site34()).pages.find((p) => p.path === '/offres-d-ete/');
      check('pages : nouvelle page (gabarit du site, titre, ouverte)', !!np && np.layout === BASE && np.name === 'Offres d\'été');
      await page.hover('.pages .page-row[data-url="/offres-d-ete/"]');
      await page.click('.pages .page-row[data-url="/offres-d-ete/"] .row-action');
      await page.waitForSelector('.page-settings');
      const seoTitle = page.locator('.page-settings-seo .field').nth(0).locator('input');
      await seoTitle.fill('Nos offres');
      await seoTitle.press('Enter');
      await page.waitForFunction(() => (document.querySelector('.page-settings .seo-g-title')?.textContent || '').startsWith('Nos offres'));
      const slugIn = page.locator('.path-input input');
      // Aperçu Google (D-217) : titre suivi du nom du site.
      // Le panneau se redessine après le titre : adresse resaisie si la saisie a été perdue.
      for (let i = 0; i < 3; i++) {
        await slugIn.fill('emplois-ete');
        await slugIn.blur();
        try { await waitFrame(() => location.pathname === '/emplois-ete/', 'adresse changée', undefined, 50); break; } catch { /* nouvel essai */ }
      }
      await waitFrame(() => location.pathname === '/emplois-ete/', 'adresse changée');
      await page.waitForTimeout(300);
      let s34 = await site34();
      const moved = s34.pages.find((p) => p.id === np.id);
      check('pages : référencement et adresse (redirection de l\'ancienne)', moved.props.seo.title === 'Nos offres' && moved.path === '/emplois-ete/'
        && s34.redirects.some((r) => r.from === '/offres-d-ete/' && r.to === '/emplois-ete/'));
      await page.click('.page-settings .view-line:has-text("Brouillon") .switch');
      await page.waitForTimeout(600);
      check('pages : brouillon', (await site34()).pages.find((p) => p.id === np.id).draft === true);
      await page.click('.page-settings-head .icon-btn');
      await page.click('.pages .panel-foot .icon-btn[title="Nouveau dossier"]');
      await page.keyboard.type('Recrutement');
      await page.keyboard.press('Enter');
      await page.waitForSelector('.pages .list-folder[data-folder="recrutement"]');
      await page.click('.pages .page-row[data-url="/emplois-ete/"]', { button: 'right' });
      await page.click('.ctx-menu .menu-item:has-text("recrutement")');
      await page.waitForFunction(() => !!document.querySelector('.pages .page-row[data-url="/recrutement/emplois-ete/"]'));
      check('pages : dossier créé, page rangée (adresse dans le dossier)', (await site34()).pages.some((p) => p.path === '/recrutement/emplois-ete/'));
      if (shots) await page.locator('.dock-col--left').screenshot({ path: `${shots}/editeur-pages-dossier.png` });
      // Page dont le référencement vient d'un fichier de données (site importé).
      await page.hover('.pages .page-row[data-url="/agence/"]');
      await page.click('.pages .page-row[data-url="/agence/"] .row-action');
      await page.waitForSelector(dataFile ? '.page-settings .empty-tip .info-tip' : '.page-settings-seo textarea');
      const desc = page.locator('.page-settings-seo textarea');
      await desc.fill('Agence de communication plurielle, essai.');
      await desc.blur();
      await page.waitForFunction(() => (document.querySelector('.page-settings .seo-g-desc')?.textContent || '').includes('Agence de communication plurielle, essai.'));
      if (dataFile) {
        const agence1 = fs.readFileSync(agenceYml, 'utf8');
        check('pages : référencement écrit dans le fichier de données de la page', agence1 !== agence0 && agence1.includes('Agence de communication plurielle, essai.'));
      } else {
        let seoDesc = null;
        for (let i = 0; i < 20 && seoDesc !== 'Agence de communication plurielle, essai.'; i++) { await page.waitForTimeout(150); seoDesc = (await site34()).pages.find((p) => p.path === '/agence/')?.props?.seo?.description; }
        check('pages : référencement écrit dans la page', seoDesc === 'Agence de communication plurielle, essai.', String(seoDesc));
      }
      if (shots) await page.locator('.dock-col--left').screenshot({ path: `${shots}/editeur-page-parametres.png` });
      await page.click('.page-settings-head .icon-btn');
      for (let i = 0; i < 7; i++) {
        await page.click('.canvas-area', { position: { x: 5, y: 5 } }).catch(() => {});
        await page.keyboard.press('Control+z');
        await page.waitForTimeout(350);
      }
      await page.waitForTimeout(800);
      check('pages : tout annulé, document et fichier de données identiques', JSON.stringify(await site34()) === doc34 && (!dataFile || fs.readFileSync(agenceYml, 'utf8') === agence0));
      await waitFrame(() => location.pathname === '/' || !!document.querySelector('[data-rv]'), 'retour');
      await page.click('.pages .page-row[data-url="/"]');
    }
    // Propriétés du gabarit (D-96) : ajoutée depuis les réglages d'une page (au gabarit le plus
    // extérieur), valeur de cette page, élément du gabarit relié (visibilité), autres pages à la
    // valeur par défaut ; tout annulé.
    {
      const site96 = () => invoke('edit_open').then((o) => o.site);
      const doc96 = JSON.stringify(await site96());
      await page.click('.dock-tab[data-panel="pages"]');
      await page.hover('.pages .page-row[data-url="/agence/"]');
      await page.click('.pages .page-row[data-url="/agence/"] .row-action');
      await page.waitForSelector('.page-settings .page-settings-section-head');
      await page.click('.page-settings-section-head .icon-btn');
      await page.click('.ctx-menu .menu-item:has-text("Visibilité")');
      await page.waitForSelector('.layout-prop');
      const base96 = (s) => s.layouts.find((l) => l.id === BASE);
      const f96 = (base96(await site96()).fields || [])[0];
      check('gabarit : propriété ajoutée depuis la page (gabarit du site, visibilité)', !!f96 && f96.type === 'switch');
      await page.click('.layout-prop .switch');
      await page.waitForFunction(() => document.querySelector('.layout-prop')?.classList.contains('is-set'));
      const ag96 = (await site96()).pages.find((p) => p.path === '/agence/');
      check('gabarit : valeur choisie pour la page', ag96.props[f96.name] === true);
      if (shots) await page.locator('.dock-col--left').screenshot({ path: `${shots}/editeur-gabarit-proprietes.png` });
      await page.click('.page-settings-head .icon-btn');
      await page.click('.pages .page-row[data-url="/agence/"]');
      await waitFrame(() => location.pathname === '/agence/', 'agence');
      await page.click('.dock-tab[data-panel="layers"]');
      await page.locator('.layers .layer[data-tech="div.site-content"]').first().click({ position: { x: 60, y: 8 } });
      await page.click('.dock-tab[data-panel="styles"]');
      await page.waitForSelector('.component-bindings .bind-row[data-bind="component-bind-visibility"] .bind-btn');
      await page.click('.component-bindings .bind-row[data-bind="component-bind-visibility"] .bind-btn');
      await page.locator('.ctx-menu .menu-item', { hasText: /^Visibilité$/ }).click();
      let body96 = '';
      for (let i = 0; i < 20 && !body96.includes(`"cond":"${f96.name}"`); i++) {
        await page.waitForTimeout(250);
        body96 = JSON.stringify(base96(await site96()).body);
      }
      check('gabarit : élément relié à la propriété (condition dans le gabarit)', body96.includes(`"cond":"${f96.name}"`));
      await waitFrame(() => !!document.querySelector('#contenu'), 'contenu affiché (valeur de la page)');
      await page.click('.dock-tab[data-panel="pages"]');
      await page.click('.pages .page-row[data-url="/contact/"]');
      await waitFrame(() => location.pathname === '/contact/' && !document.querySelector('#contenu'), 'masqué ailleurs (valeur par défaut)');
      check('gabarit : affiché sur la page qui l\'active, masqué ailleurs', true);
      for (let i = 0; i < 6 && JSON.stringify(await site96()) !== doc96; i++) {
        await page.click('.canvas-area', { position: { x: 5, y: 5 } }).catch(() => {});
        await page.keyboard.press('Control+z');
        await page.waitForTimeout(400);
      }
      check('gabarit : tout annulé, document identique', JSON.stringify(await site96()) === doc96);
      await page.click('.pages .page-row[data-url="/"]');
      await waitFrame(() => location.pathname === '/', 'accueil');
    }
    // Fichier du serveur (7.10) : `.htaccess` montré avec ses balises (conditions sur
    // l'environnement, boucles sur les contenus), modifié comme texte et relu ; texte mal fermé
    // refusé avec sa raison ; annulé.
    {
      const siteF = () => invoke('edit_open').then((o) => o.site);
      const docF = JSON.stringify(await siteF());
      const bodyF = async () => JSON.stringify((await siteF()).pages.find((p) => p.path === '/.htaccess').body);
      await page.click('.dock-tab[data-panel="pages"]');
      await page.hover('.pages .page-row[data-url="/.htaccess"]');
      await page.click('.pages .page-row[data-url="/.htaccess"] .row-action');
      await page.waitForSelector('.page-settings-file textarea');
      const ta = page.locator('.page-settings-file textarea');
      const text0 = await ta.inputValue();
      check('fichier du serveur : texte avec ses balises (conditions, boucles), modifiable',
        await ta.isEnabled() && text0.includes('{% if env.staging %}') && /\{% for \w+ in collections\./.test(text0), `${text0.length} caractères`);
      await ta.fill(text0 + '\n# Essai Revel {{ site.url }}\n');
      await ta.blur();
      let b1 = '';
      for (let i = 0; i < 20 && !b1.includes('Essai Revel'); i++) { await page.waitForTimeout(250); b1 = await bodyF(); }
      check('fichier du serveur : texte relu (valeur, conditions et boucles gardées)',
        b1.includes('Essai Revel') && b1.includes('"expr":"site.url"') && b1.includes('"node":"each"') && b1.includes('"cond":"env.staging"'));
      if (shots) await page.locator('.dock-col--left').screenshot({ path: `${shots}/editeur-fichier-serveur.png` });
      await ta.fill(text0 + '{% for x in %}');
      await ta.blur();
      await page.waitForSelector('.page-settings-file .field-error');
      check('fichier du serveur : texte illisible refusé, raison affichée', (await bodyF()) === b1,
        (await page.textContent('.page-settings-file .field-error')).trim().slice(0, 80));
      await page.click('.page-settings-head .icon-btn');
      for (let i = 0; i < 4 && JSON.stringify(await siteF()) !== docF; i++) {
        await page.click('.canvas-area', { position: { x: 5, y: 5 } }).catch(() => {});
        await page.keyboard.press('Control+z');
        await page.waitForTimeout(400);
      }
      check('fichier du serveur : annulé, document identique', JSON.stringify(await siteF()) === docF);
      await page.click('.pages .page-row[data-url="/"]');
      await waitFrame(() => location.pathname === '/', 'accueil');
    }
    // Valeur reliée d'un attribut (Inspecteur › Attributs) : attribut écrit relié à une
    // information du site, texte autour, « seulement si remplie » ; délié ; annulé.
    {
      const siteB = () => invoke('edit_open').then((o) => o.site);
      const docB = JSON.stringify(await siteB());
      // Titre du modèle des projets : champs du contenu proposés.
      await page.click('.dock-tab[data-panel="pages"]');
      await page.click('.pages .collection-row[data-collection="pieces"]');
      await waitFrame(() => location.pathname === '/__revel/template/pieces/' && !!document.querySelector('.more .more__kicker'), 'modèle des projets');
      await page.frameLocator('iframe.canvas-frame').locator('.more .more__kicker').first().click();
      await page.click('.dock-tab[data-panel="styles"]');
      if (!(await page.$('.advanced-settings[open]'))) await page.click('.advanced-settings > summary');
      const secB = await frameOf().evaluate(() => document.querySelector('.more .more__kicker').getAttribute('data-rv'));
      const attrB = async () => (nodeById(await siteB(), secB).attrs || []).find((a) => a.name === 'aria-label')?.value;
      await page.fill('.insp-attrs > input.input--mono', 'aria-label=Écrire à');
      await page.press('.insp-attrs > input.input--mono', 'Enter');
      await page.waitForSelector('.attr-row[data-attr="aria-label"] .attr-actions .icon-btn >> nth=0');
      await page.click('.attr-row[data-attr="aria-label"] .attr-actions .icon-btn >> nth=0');
      await page.waitForSelector('.bound-attr');
      let v1 = '';
      for (let i = 0; i < 20 && !(v1 || '').includes('{{'); i++) { await page.waitForTimeout(200); v1 = await attrB(); }
      check('attribut relié : texte écrit gardé devant, champ du contenu relié', /^Écrire à\{\{ [\w.]+ \}\}$/.test(v1 || ''), v1);
      await page.click('.bound-attr .view-line .switch');
      let v2 = '';
      for (let i = 0; i < 20 && !(v2 || '').includes('{% if'); i++) { await page.waitForTimeout(200); v2 = await attrB(); }
      check('attribut relié : seulement si la valeur est remplie', /^\{% if [\w.]+ %\}Écrire à\{\{ [\w.]+ \}\}\{% endif %\}$/.test(v2 || ''), v2);
      if (shots) await page.locator('.insp-attrs').screenshot({ path: `${shots}/editeur-attribut-relie.png` });
      await page.click('.attr-row[data-attr="aria-label"] .attr-actions .icon-btn >> nth=0');
      let v3 = '';
      for (let i = 0; i < 20 && (v3 || '{').includes('{'); i++) { await page.waitForTimeout(200); v3 = await attrB(); }
      check('attribut relié : délié (texte écrit à la place)', v3 === '', String(v3));
      for (let i = 0; i < 8 && JSON.stringify(await siteB()) !== docB; i++) {
        await page.click('.canvas-area', { position: { x: 5, y: 5 } }).catch(() => {});
        await page.keyboard.press('Control+z');
        await page.waitForTimeout(350);
      }
      check('attribut relié : annulé, document identique', JSON.stringify(await siteB()) === docB);
      await page.click('.dock-tab[data-panel="pages"]');
      await page.click('.pages .page-row[data-url="/"]');
      await waitFrame(() => location.pathname === '/', 'accueil');
    }
    await page.click('.dock-tab[data-panel="layers"]');
    await page.keyboard.press('Control+0');
    await page.waitForFunction(() => document.querySelector('iframe.canvas-frame').style.transform === 'scale(1)');
    await page.keyboard.press('Control+1');
    await page.waitForTimeout(150);
    check('zoom : Ctrl+0 à 100 %, Ctrl+1 ajusté', await page.$eval('.editor-zoom select', (s) => s.value === ''));
  }

  // ------------------------------------------------------------------ canevas : glisser-déposer, parcours, vue (2.12)
  {
    const base212 = await invoke('edit_open');
    const canvas = page.frameLocator('iframe.canvas-frame');
    // Élément montré dans le cadre, puis sa position dans la fenêtre.
    const boxOf = async (sel) => {
      await frameOf().evaluate((s) => document.querySelector(s).scrollIntoView({ block: 'center', behavior: 'instant' }), sel);
      await page.waitForTimeout(200);
      return canvas.locator(sel).first().boundingBox();
    };
    const links = () => [...document.querySelectorAll('.intro-agency__links a')].map((a) => a.textContent.trim()).join(' | ');
    const links0 = await frameOf().evaluate(links);

    // Glisser « Paragraphe » du panneau « Ajouter » au-dessus des liens de la présentation.
    await page.click('.dock-tab[data-panel="insert"]');
    await page.locator('.insert-item[data-item="insert-paragraph"]').scrollIntoViewIfNeeded();
    const tile = await page.locator('.insert-item[data-item="insert-paragraph"]').boundingBox();
    const lp = await boxOf('.intro-agency__links');
    await page.mouse.move(tile.x + tile.width / 2, tile.y + tile.height / 2);
    await page.mouse.down();
    await page.mouse.move(tile.x + tile.width / 2 + 30, tile.y + 10, { steps: 3 });
    await page.mouse.move(lp.x + lp.width / 2, lp.y + 3, { steps: 10 });
    await page.waitForFunction(() => !document.querySelector('.drag-ghost.is-off'));
    check('glisser depuis « Ajouter » : emplacement montré dans la page', !!(await page.$('.drag-ghost')));
    if (shots) await page.screenshot({ path: `${shots}/editeur-glisser-ajouter.png` });
    await page.mouse.up();
    f = await waitFrame(() => { const p = document.querySelector('.intro-agency__links'); const prev = p && p.previousElementSibling; return !!prev && prev.tagName === 'P' && prev.textContent === 'Nouveau paragraphe.'; }, 'paragraphe déposé');
    check('glisser depuis « Ajouter » : paragraphe déposé à l\'endroit montré', true);
    await page.click('.editor-toolbar .btn-undo');
    f = await waitFrame(() => ![...document.querySelectorAll('p')].some((p) => p.textContent === 'Nouveau paragraphe.'), 'annulation du dépôt');

    // Déplacer un lien avant l'autre (glisser dans le canevas).
    await page.click('.dock-tab[data-panel="layers"]');
    const a2 = await boxOf('.intro-agency__links a:nth-of-type(2)');
    const a1 = await canvas.locator('.intro-agency__links a').first().boundingBox();
    await page.mouse.move(a2.x + a2.width / 2, a2.y + a2.height / 2);
    await page.mouse.down();
    await page.mouse.move(a2.x + a2.width / 2 - 10, a2.y + a2.height / 2, { steps: 3 });
    await page.mouse.move(a1.x + 6, a1.y + a1.height / 2, { steps: 10 });
    await page.waitForTimeout(150);
    if (shots) await page.screenshot({ path: `${shots}/editeur-deplacer.png` });
    await page.mouse.up();
    f = await waitFrame((l0) => document.readyState === 'complete' && !!window.__revelSlot && (() => { const l = [...document.querySelectorAll('.intro-agency__links a')].map((a) => a.textContent.trim()); return l.length === 2 && l.join(' | ') === l0.split(' | ').reverse().join(' | '); })(), 'lien déplacé', links0);
    check('glisser dans le canevas : élément déplacé', true, await f.evaluate(links));
    await page.click('.editor-toolbar .btn-undo');
    f = await waitFrame((l0) => document.readyState === 'complete' && !!window.__revelSlot && [...document.querySelectorAll('.intro-agency__links a')].map((a) => a.textContent.trim()).join(' | ') === l0, 'annulation du déplacement', links0);

    // Alt+glisser : copie.
    const b1 = await boxOf('.intro-agency__links a');
    const b2 = await canvas.locator('.intro-agency__links a').nth(1).boundingBox();
    await page.mouse.move(b1.x + b1.width / 2, b1.y + b1.height / 2);
    await page.mouse.down();
    await page.mouse.move(b1.x + b1.width / 2 + 10, b1.y + b1.height / 2, { steps: 3 });
    await page.keyboard.down('Alt');
    await page.mouse.move(b2.x + b2.width - 6, b2.y + b2.height / 2, { steps: 10 });
    await page.mouse.up();
    await page.keyboard.up('Alt');
    f = await waitFrame(() => document.readyState === 'complete' && !!window.__revelSlot && document.querySelectorAll('.intro-agency__links a').length === 3, 'copie par Alt+glisser');
    check('Alt+glisser : copie déposée', true, await f.evaluate(links));
    await page.click('.editor-toolbar .btn-undo');
    f = await waitFrame(() => document.readyState === 'complete' && !!window.__revelSlot && document.querySelectorAll('.intro-agency__links a').length === 2, 'annulation de la copie');

    // Parcours de la sélection au clavier (comme Figma).
    const crumb = () => page.$eval('.editor-status .node-crumb.is-on', (e) => e.dataset.tech);
    await canvas.locator('.intro-agency__links a').first().click();
    await page.waitForFunction(() => /^a\./.test(document.querySelector('.editor-status .node-crumb.is-on')?.dataset.tech || ''));
    await page.keyboard.press('Tab');
    await page.waitForFunction(() => /^a\.intro-agency__link/.test(document.querySelector('.editor-status .node-crumb.is-on')?.dataset.tech || '') && document.querySelectorAll('.editor-status .node-crumb').length > 0);
    const sib = await crumb();
    await page.keyboard.press('Shift+Enter');
    await page.waitForFunction(() => /^p\.intro-agency__links/.test(document.querySelector('.editor-status .node-crumb.is-on')?.dataset.tech || ''));
    const par = await crumb();
    await page.keyboard.press('Enter');
    await page.waitForFunction(() => /^a\./.test(document.querySelector('.editor-status .node-crumb.is-on')?.dataset.tech || ''));
    check('clavier : Tab frère suivant, Maj+Entrée parent, Entrée enfant', true, `${sib} → ${par} → ${await crumb()}`);

    // Menu contextuel du canevas : copier, puis coller à côté (Ctrl+V).
    await canvas.locator('.intro-agency__links a').first().click({ button: 'right' });
    await page.waitForSelector('.ctx-menu');
    check('clic droit dans le canevas : menu de l\'éditeur', true);
    if (shots) await page.screenshot({ path: `${shots}/editeur-menu-canevas.png` });
    await page.click('.ctx-menu .menu-item:has-text("Copier")');
    await page.waitForFunction(() => !document.querySelector('.ctx-menu'));
    await canvas.locator('.intro-agency__links a').nth(1).click();
    await page.keyboard.press('Control+v');
    f = await waitFrame(() => document.readyState === 'complete' && !!window.__revelSlot && document.querySelectorAll('.intro-agency__links a').length === 3, 'collage');
    check('copier / coller : élément collé à côté de la sélection', true, await f.evaluate(links));
    await page.click('.editor-toolbar .btn-undo');
    f = await waitFrame(() => document.readyState === 'complete' && !!window.__revelSlot && document.querySelectorAll('.intro-agency__links a').length === 2, 'annulation du collage');
    // Envelopper (Ctrl+G) puis retirer l'enveloppe (Ctrl+Maj+G).
    const wrapBase = JSON.stringify((await invoke('edit_open')).site);
    await canvas.locator('.intro-agency__links a').first().click();
    await page.keyboard.press('Control+g');
    f = await waitFrame(() => document.readyState === 'complete' && !!window.__revelSlot && !!document.querySelector('.intro-agency__links > span > a'), 'enveloppe');
    await page.waitForFunction(() => document.querySelector('.editor-status .node-crumb.is-on')?.dataset.tech === 'span');
    await page.keyboard.press('Control+Shift+g');
    f = await waitFrame(() => document.readyState === 'complete' && !!window.__revelSlot && !document.querySelector('.intro-agency__links > span') && document.querySelectorAll('.intro-agency__links > a').length === 2, 'enveloppe retirée');
    check('Ctrl+G puis Ctrl+Maj+G : enveloppe (span dans un paragraphe) ajoutée puis retirée, document identique', JSON.stringify((await invoke('edit_open')).site) === wrapBase);
    for (let i = 0; i < 2; i++) { await page.click('.editor-toolbar .btn-undo'); await page.waitForTimeout(400); }
    await canvas.locator('.intro-agency__links a').first().click();

    // Vue : zoom sur la sélection, ajusté, déplacement à l'espace, molette autour du cadre.
    await page.keyboard.press('Shift+Digit2');
    await page.waitForFunction(() => document.querySelector('.editor-zoom select').value !== '');
    const zSel = await page.$eval('iframe.canvas-frame', (e) => e.style.transform);
    check('Maj+2 : zoom sur la sélection', /scale\((?!1\))/.test(zSel), zSel);
    await page.keyboard.press('Shift+Digit1');
    await page.waitForFunction(() => document.querySelector('.editor-zoom select').value === '');
    check('Maj+1 : zoom ajusté', true);
    const pos = () => page.$eval('iframe.canvas-frame', (e) => [parseFloat(e.style.left), parseFloat(e.style.top)]);
    const area = await page.locator('.canvas-area').boundingBox();
    const p0 = await pos();
    await page.mouse.move(area.x + area.width / 2, area.y + area.height / 2);
    await page.keyboard.down('Space');
    await page.waitForSelector('.canvas-area.is-space');
    await page.mouse.down();
    await page.mouse.move(area.x + area.width / 2 - 120, area.y + area.height / 2 - 80, { steps: 6 });
    await page.mouse.up();
    await page.keyboard.up('Space');
    const p1 = await pos();
    check('espace+glisser : la vue se déplace', Math.abs(p1[0] - p0[0] + 120) < 2 && Math.abs(p1[1] - p0[1] + 80) < 2, `${p0} → ${p1}`);
    // Bord droit de la zone, hors du cadre (déplacé vers la gauche).
    await page.mouse.move(area.x + area.width - 6, area.y + area.height / 2);
    await page.mouse.wheel(0, 100);
    await page.waitForTimeout(150);
    const p2 = await pos();
    check('molette autour du cadre : la vue se déplace', Math.abs(p2[1] - p1[1] + 100) < 2, `${p1} → ${p2}`);
    // Alt+molette hors du cadre, juste après un défilement : zoom, action du navigateur empêchée.
    await page.evaluate(() => { window.__wheel = []; document.addEventListener('wheel', (e) => window.__wheel.push(e.defaultPrevented)); });
    const s0 = await page.$eval('iframe.canvas-frame', (e) => e.style.transform);
    await page.keyboard.down('Alt');
    await page.mouse.wheel(0, -200);
    await page.keyboard.up('Alt');
    await page.waitForFunction((t) => document.querySelector('iframe.canvas-frame').style.transform !== t, s0);
    check('Alt+molette hors du cadre : zoom', (await page.evaluate(() => window.__wheel)).every(Boolean), await page.$eval('iframe.canvas-frame', (e) => e.style.transform));
    await page.keyboard.press('Shift+Digit1');
    await page.waitForFunction(() => document.querySelector('.editor-zoom select').value === '');
    // Règles (Ctrl+R) et guides de colonnes.
    await page.mouse.click(area.x + area.width - 6, area.y + area.height - 10);
    await page.keyboard.press('Control+r');
    await page.waitForSelector('.canvas-rulers canvas.ruler--top');
    await page.click('.view-menu summary');
    await page.click('.view-menu .view-line:nth-child(2) .switch');
    await page.fill('.view-menu .view-guides .view-line:nth-child(1) input', '4');
    await page.keyboard.press('Tab');
    await page.waitForFunction(() => document.querySelectorAll('.column-guide').length === 4);
    await page.mouse.click(area.x + area.width - 6, area.y + area.height - 10);
    check('règles (Ctrl+R), guides de colonnes, menu fermé au clic ailleurs', !(await page.$('.view-menu[open]')));
    await page.keyboard.press('Control+r');
    await page.click('.view-menu summary');
    await page.click('.view-menu .view-line:nth-child(2) .switch');
    await page.keyboard.press('Escape');
    await page.waitForFunction(() => !document.querySelector('.canvas-rulers') && !document.querySelector('.column-guide') && !document.querySelector('.view-menu[open]'));
    // Aperçu dans l'espace de travail, à la page affichée ; Échap le ferme.
    await page.click('.preview-split .split-main');
    await page.waitForSelector('.preview-pane iframe.preview-frame');
    const psrc = await page.getAttribute('.preview-frame', 'src');
    const pframe = await (await page.$('.preview-frame')).contentFrame();
    await pframe.waitForLoadState();
    const ptitle = await pframe.title();
    await page.click('.preview-pane .segmented button:nth-child(3)');
    await page.waitForFunction(() => Math.abs(document.querySelector('.preview-frame').getBoundingClientRect().width - 390) < 2).catch(() => {});
    const pw = await page.$eval('.preview-frame', (f) => f.getBoundingClientRect().width);
    // « Recharger » : la page affichée dans le cadre est rendue de nouveau (signalé le 13/12/2026 :
    // le bouton ne faisait rien).
    {
      const pf = await (await page.$('.preview-frame')).contentFrame();
      await pf.evaluate(() => { window.__avantRecharge = 1; });
      await page.click('.preview-pane [data-action="preview-reload"]');
      let again = false;
      for (let i = 0; i < 40 && !again; i++) {
        await page.waitForTimeout(150);
        const f2 = await (await page.$('.preview-frame')).contentFrame();
        again = await f2.evaluate(() => document.readyState === 'complete' && !window.__avantRecharge).catch(() => false);
      }
      check('aperçu : « Recharger » recharge la page affichée', again);
    }
    await page.keyboard.press('Escape');
    await page.waitForFunction(() => !document.querySelector('.preview-pane'));
    check('aperçu dans l\'espace de travail (page affichée, largeur mobile, Échap)', psrc.includes('/__preview/') && ptitle.length > 0 && Math.abs(pw - 390) < 2, `${psrc} « ${ptitle} » ${pw}`);

    // Vues du site : CMS puis retour à l'éditeur sans recharger le canevas.
    await frameOf().evaluate(() => { window.__keep = 1; });
    await page.click('.view-tab[data-view="view-cms"]');
    await page.waitForSelector('.cms-table tbody tr[data-entry]');
    check('vue CMS : collections et contenus du site', (await page.$$('.cms-col')).length > 0, `${(await page.$$('.cms-col')).length} collections`);
    if (shots) await page.screenshot({ path: `${shots}/vue-cms.png` });
    // Modèle des pages ouvert depuis le CMS (D-172) : onglet CMS gardé actif, bouton de retour en
    // haut à gauche ; collection et défilement retrouvés au retour, et d'un onglet à l'autre.
    {
      const cols = await page.$$eval('.cms-col', (b) => b.map((x) => x.dataset.collection));
      const target = cols.includes('pieces') ? 'pieces' : cols.includes('projets') ? 'projets' : cols[cols.length - 1];
      await page.click(`.cms-col[data-collection="${target}"]`);
      await page.waitForSelector(`.cms-col.is-on[data-collection="${target}"]`);
      await page.waitForSelector('.cms-table tbody tr[data-entry]');
      await page.$eval('.cms-table-wrap', (w) => { w.style.maxHeight = '160px'; w.scrollTop = 60; w.dispatchEvent(new Event('scroll')); });
      const top0 = await page.$eval('.cms-table-wrap', (w) => w.scrollTop);
      await page.click('.view-tab[data-view="view-map"]');
      await page.waitForFunction(() => !document.querySelector('.cms-table-wrap'));
      await page.click('.view-tab[data-view="view-cms"]');
      await page.waitForSelector(`.cms-col.is-on[data-collection="${target}"]`);
      check('CMS : collection retrouvée en revenant dans l\'onglet', true, target);
      await page.click('.cms-template-btn');
      await page.waitForSelector('.cms-back');
      const tabs = await page.$$eval('.view-tab.is-on', (t) => t.map((x) => x.dataset.view));
      check('modèle ouvert depuis le CMS : onglet CMS actif, bouton de retour en haut à gauche',
        tabs.length === 1 && tabs[0] === 'view-cms' && !!(await page.$('.topbar .cms-back')), tabs.join(','));
      if (shots) await page.screenshot({ path: `${shots}/cms-modele-retour.png` });
      await page.click('.cms-back');
      await page.waitForSelector(`.cms-col.is-on[data-collection="${target}"]`);
      await page.waitForSelector('.cms-table tbody tr[data-entry]');
      await page.$eval('.cms-table-wrap', (w) => { w.style.maxHeight = '160px'; });
      const top1 = await page.waitForFunction((t) => { const w = document.querySelector('.cms-table-wrap'); return w && (t === 0 || w.scrollTop > 0) && w.scrollTop; }, top0, { timeout: 3000 }).then((h) => h.jsonValue()).catch(() => -1);
      check('retour au CMS : même collection, sans bouton de retour, onglet CMS seul actif',
        !(await page.$('.cms-back')) && (await page.$$eval('.view-tab.is-on', (t) => t.map((x) => x.dataset.view).join(','))) === 'view-cms', `défilement ${top0} -> ${top1}`);
      await page.$eval('.cms-table-wrap', (w) => { w.style.maxHeight = ''; });
    }
    await page.click('.view-tab[data-view="view-settings"]');
    await page.waitForSelector('.settings-nav');
    // Paramètres (D-104) : rubrique ouverte raccordée à la page (ses parties listées) ;
    // informations du site alignées, sans code affiché ; partie suivie au défilement.
    {
      await page.waitForSelector('.settings-sub[data-sub="site-info"] .siteinfo-row');
      const tab = await page.$eval('.settings-nav-group.is-on', (g) => ({
        parts: [...g.querySelectorAll('.settings-nav-part')].filter((x) => x.offsetParent).length,
        bg: getComputedStyle(g).backgroundColor,
        right: Math.round(g.getBoundingClientRect().right),
      }));
      const content = await page.$eval('.settings-content', (c) => ({ bg: getComputedStyle(c).backgroundColor, left: Math.round(c.getBoundingClientRect().left) }));
      const raw = await page.$$eval('.siteinfo-row, .navlist-head, .items-list', (rs) => rs.some((r) => /on\s*:\s*click|move \||=>/.test(r.textContent)));
      const cols = await page.$$eval('.siteinfo-list .siteinfo-uses', (us) => new Set(us.map((u) => Math.round(u.getBoundingClientRect().right))).size);
      // Une entrée du rail par partie de la page (Général : cinq parties depuis D-209).
      const subs = await page.$$eval('.settings-content .settings-sub', (l) => l.length);
      check('paramètres : rubrique raccordée à la page (parties), informations du site alignées, sans code affiché',
        tab.parts === subs && tab.bg === content.bg && tab.right > content.left && !raw && cols === 1, `${tab.parts} parties / ${subs}, ${cols} colonne(s)`);
      if (shots) await page.screenshot({ path: `${shots}/parametres-general.png` });
      await page.$eval('.settings-content', (c) => c.scrollTo(0, c.scrollHeight));
      // Dernière partie de la rubrique marquée au bas de la page.
      const lastPart = await page.$$eval('.settings-nav-group.is-on .settings-nav-part', (l) => l[l.length - 1].dataset.part);
      await page.waitForFunction((k) => document.querySelector(`.settings-nav-part[data-part="${k}"]`)?.classList.contains('is-on'), lastPart);
      // Surbrillance relevée pendant le défilement vers la partie : jamais une partie traversée.
      await page.evaluate(() => {
        window.__railSeen = new Set();
        const tick = () => {
          const on = document.querySelector('.settings-nav-part.is-on');
          if (on) window.__railSeen.add(on.dataset.part);
          if (window.__railSeen.size < 50) window.__railTick = requestAnimationFrame(tick);
        };
        window.__railTick = requestAnimationFrame(tick);
      });
      await page.click('.settings-nav-part[data-part="site-info"]');
      await page.waitForFunction(() => {
        const c = document.querySelector('.settings-content').getBoundingClientRect().top;
        const t = document.querySelector('.settings-sub[data-sub="site-info"]').getBoundingClientRect().top;
        return Math.abs(t - c) < 40;
      });
      await page.waitForTimeout(400);
      const railSeen = await page.evaluate(() => { cancelAnimationFrame(window.__railTick); return [...window.__railSeen]; });
      check('paramètres : partie à l\'écran marquée dans le rail, aller à une partie (sans passer par les autres)',
        railSeen.filter((p) => p !== lastPart && p !== 'site-info').length === 0
          && await page.$eval('.settings-nav-part[data-part="site-info"]', (b) => b.classList.contains('is-on')), railSeen.join(' → '));
      // Couleurs du site et mode sombre (D-115) : couleur ajoutée, mode sombre activé, valeur
      // sombre réglée ; aperçu sombre du canevas ; tout retiré.
      {
        // Icônes du site, PNG et d'écran d'accueil : clair et sombre sur une ligne (D-180).
        {
          await page.click('.settings-nav-part[data-part="seo"]').catch(() => {});
          const pairs = await page.$$eval('.icon-pair', (l) => l.map((e) => e.dataset.icons + ':' + e.querySelectorAll('.icon-pair__item').length));
          check('réglages : icônes claire et sombre côte à côte (site, PNG, écran d\'accueil)',
            pairs.join(',') === 'seo-favicon:2,seo-favicon-png:2,seo-touch-icon:2', pairs.join(','));
          if (shots) await page.locator('.icon-pair').first().scrollIntoViewIfNeeded().then(() => page.screenshot({ path: `${shots}/reglages-icones.png` })).catch(() => {});
        }
        const docC = JSON.stringify((await invoke('edit_open')).site);
        const rootOf = async (media) => ((await invoke('edit_open')).site.stylesheet.items
          .find((i) => i.item === 'rule' && i.selector === ':root' && (i.media || null) === media) || { decls: [] }).decls;
        // Couleurs par thème (D-207) : une colonne par thème ; Eyecandy a un thème clair et un sombre.
        await page.click('.settings-nav-item[data-section="settings-styles"]');
        await page.waitForSelector('.settings-nav-part[data-part="colors"]');
        await page.click('.settings-nav-part[data-part="colors"]');
        await page.waitForSelector('.site-colors [data-action="add-color"]');
        const nThemes = await page.$$eval('.site-colors .colors-head .label', (l) => l.length - 2);
        await page.click('.site-colors [data-action="add-color"]');
        await page.waitForSelector('.dialog input');
        await page.fill('.dialog input', 'Accent E2E');
        await page.click('.dialog button[type="submit"]');
        await page.waitForSelector('.colors-row[data-var="--accent-e2e"]');
        const added = (await rootOf(null)).some((d) => d.prop === '--accent-e2e');
        const lightV = (await rootOf(null)).find((d) => d.prop === '--accent-e2e')?.value || '';
        const dark = '(prefers-color-scheme: dark)';
        const cells = await page.locator('.colors-row[data-var="--accent-e2e"] .color-cell').count();
        const darkInput = page.locator('.colors-row[data-var="--accent-e2e"] .color-cell').nth(1).locator('.color-value');
        await darkInput.fill('#112233');
        await darkInput.press('Enter');
        const darkSet = await (async () => {
          for (let i = 0; i < 40; i++) {
            if ((await rootOf(dark)).some((d) => d.prop === '--accent-e2e' && d.value === '#112233')) return true;
            await page.waitForTimeout(100);
          }
          return false;
        })();
        check('couleurs du site : couleur ajoutée (une case par thème), valeur du thème sombre réglée',
          added && nThemes === 2 && cells === nThemes && darkSet, `${nThemes} thème(s), ${cells} case(s), clair ${lightV}`);
        // Thème montré aux visiteurs (D-168, D-207) : un autre que celui du site (Eyecandy : sombre),
        // puis de nouveau celui du site.
        {
          const scheme = async () => (await invoke('edit_open')).site.settings.default_scheme || '';
          const wait = async (v) => { for (let i = 0; i < 40 && (await scheme()) !== v; i++) await page.waitForTimeout(100); return (await scheme()) === v; };
          const scheme0 = await scheme();
          const opts = await page.$$eval('[data-role="default-scheme"] [data-scheme]', (l) => l.map((b) => b.dataset.scheme));
          const other = scheme0 === '' ? opts.filter(Boolean)[1] || '' : '';
          const pick = (v) => page.click(`[data-role="default-scheme"] [data-scheme="${v}"]`);
          await pick(other);
          const set = await wait(other);
          // Le bouton suit le document relu par l'interface : attendu (lu trop tôt sur une machine chargée).
          const on = await page.waitForFunction((k) => document.querySelector(`[data-role="default-scheme"] [data-scheme="${k}"]`)?.getAttribute('aria-checked') === 'true', other, { timeout: 8000 }).then(() => true).catch(() => false);
          if (shots) await page.locator('.site-colors').screenshot({ path: `${shots}/parametres-couleurs-theme.png` });
          await pick(scheme0);
          check('couleurs du site : thème des visiteurs changé, puis celui du site', opts.length === 3 && set && on && (await wait(scheme0)), `${scheme0 || 'appareil'} → ${other || 'appareil'} → ${scheme0 || 'appareil'}`);
        }
        if (shots) await page.locator('.site-colors').screenshot({ path: `${shots}/parametres-couleurs.png` });
        // Aperçu sombre du canevas : la variable prend sa valeur sombre, quel que soit le système.
        await page.click('.view-tab[data-view="view-editor"]');
        await page.waitForSelector('.scheme-toggle');
        const varIn = () => frameOf().evaluate(() => getComputedStyle(document.documentElement).getPropertyValue('--accent-e2e').trim());
        if (await page.$('.scheme-toggle.is-on')) await page.click('.scheme-toggle');
        await page.waitForFunction(() => !document.querySelector('.scheme-toggle.is-on'));
        let light = '';
        for (let i = 0; i < 40 && light !== lightV; i++) { light = await varIn(); await page.waitForTimeout(100); }
        await page.click('.scheme-toggle');
        let darkV = '';
        for (let i = 0; i < 40 && darkV !== '#112233'; i++) { darkV = await varIn(); await page.waitForTimeout(100); }
        const dbgV = await Promise.all(page.frames().map(async (fr) => fr.url().slice(-60) + ' ' + await fr.evaluate(() => getComputedStyle(document.documentElement).getPropertyValue('--accent-e2e') + '|' + [...document.querySelectorAll('style')].filter((x) => x.textContent.includes('accent-e2e')).length).catch(() => 'x')));
        check('canevas : aperçu en mode sombre (couleurs sombres du site)', !!lightV && light === lightV && darkV === '#112233', `${light} / ${darkV} ; ${dbgV.join(' ;; ')}`);
        if (shots) await page.screenshot({ path: `${shots}/editeur-apercu-sombre.png` });
        await page.click('.scheme-toggle');
        await page.click('.view-tab[data-view="view-settings"]');
        await page.click('.settings-nav-item[data-section="settings-styles"]');
        await page.click('.settings-nav-part[data-part="colors"]');
        await page.waitForSelector('.colors-row[data-var="--accent-e2e"]');
        await page.click('.colors-row[data-var="--accent-e2e"] > .icon-btn');
        await page.click('.dialog button[type="submit"]');
        await page.waitForSelector('.colors-row[data-var="--accent-e2e"]', { state: 'detached' });
        let same = false;
        let lastC = '';
        for (let i = 0; i < 40 && !same; i++) { lastC = JSON.stringify((await invoke('edit_open')).site); same = lastC === docC; if (!same) await page.waitForTimeout(100); }
        check('couleurs du site : couleur retirée de tous les thèmes, document identique', same, diffHint(docC, lastC));
      }
      await page.$eval('.settings-content', (c) => c.scrollTo(0, 0));
      // Rubrique sans parties : le bouton remplit tout l'onglet (fond de l'accent étendu compris).
      await page.click('.settings-nav-item[data-section="settings-versions"]');
      await page.waitForSelector('.settings-nav-group.is-on.is-single');
      const single = await page.$eval('.settings-nav-group.is-on.is-single', (g) => {
        const r = g.getBoundingClientRect();
        const i = g.querySelector('.settings-nav-item').getBoundingClientRect();
        return { dw: Math.round(r.width - i.width), dh: Math.round(r.height - i.height) };
      });
      check('paramètres : rubrique sans parties, le bouton remplit tout l\'onglet', single.dw <= 2 && single.dh <= 2, JSON.stringify(single));
      await page.click('.settings-nav-item[data-section="settings-general"]');
      await page.waitForSelector('.settings-sub[data-sub="site-info"]');
    }
    // Plan du site (D-103) : pages, collections, menus et liens ; zoom, déplacement, nœud
    // déplacé (gardé dans le site), panneau, destination d'un lien changée, lien ajouté à un
    // menu, page ouverte dans l'éditeur ; tout annulé.
    {
      const docM = await invoke('edit_open');
      const doc0 = JSON.stringify(docM.site);
      // Anciennes adresses redirigées (D-185) : un groupe « Redirections », masqué à l'ouverture.
      // La redirection est posée avant d'ouvrir le plan (il lit le site à son ouverture).
      await invoke('edit_apply', { command: { cmd: 'set_redirects', redirects: [{ from: '/ancienne-e2e/', to: '/contact/' }] }, coalesce: false });
      await page.click('.view-tab[data-view="view-map"]');
      await page.waitForSelector('.map-node[data-node="page:index"]');
      {
        const btn = await page.waitForSelector('.map-filters [data-group="redirects"]', { timeout: 10000 }).catch(() => null);
        const oldNode = '.map-node[data-node="missing:/ancienne-e2e/"]';
        const hiddenFirst = !!btn && (await btn.getAttribute('aria-pressed')) === 'false' && !(await page.$(oldNode));
        if (btn) await btn.click();
        const shownAfter = await page.waitForSelector(oldNode, { timeout: 8000 }).then(() => true).catch(() => false);
        check('plan du site : anciennes adresses redirigées masquées, montrées par « Redirections »', hiddenFirst && shownAfter);
        await invoke('edit_undo');
        await page.click('.view-tab[data-view="view-editor"]');
        await page.waitForSelector('iframe.canvas-frame');
      }
      await page.click('.view-tab[data-view="view-map"]');
      await page.waitForSelector('.map-node[data-node="page:index"]');
      await page.waitForTimeout(400);
      // Parties communes masquées à l'ouverture (D-152), montrées par leur bouton.
      const hidden = await page.$$eval('.map-node', (n) => n.every((x) => !x.dataset.node.startsWith('comp:')));
      await page.click('.map-groups button[data-group="shared"], button[data-group="shared"]');
      await page.waitForSelector('.map-node[data-node^="comp:"]');
      await page.waitForTimeout(300);
      const keys = await page.$$eval('.map-node', (n) => n.map((x) => x.dataset.node));
      const nEdges = await page.$$eval('.map-edge', (e) => e.length);
      check('plan du site : parties communes masquées à l\'ouverture', hidden);
      check('plan du site : pages, collections, parties communes et liens',
        keys.includes('page:index') && keys.some((k) => k.startsWith('col:')) && keys.some((k) => k.startsWith('comp:')) && nEdges > 5,
        `${keys.length} nœuds, ${nEdges} traits`);
      if (shots) await page.screenshot({ path: `${shots}/plan-du-site.png` });
      const tr = () => page.$eval('.map-world', (w) => w.style.transform);
      const st = await page.locator('.map-stage').boundingBox();
      const t0 = await tr();
      await page.mouse.move(st.x + st.width / 2, st.y + st.height / 2);
      await page.keyboard.down('Control');
      await page.mouse.wheel(0, -240);
      await page.keyboard.up('Control');
      await page.waitForFunction((t) => document.querySelector('.map-world').style.transform !== t, t0);
      const t1 = await tr();
      // Plan déplacé (bouton du milieu, n'importe où).
      await page.mouse.move(st.x + st.width / 2, st.y + st.height / 2);
      await page.mouse.down({ button: 'middle' });
      await page.mouse.move(st.x + st.width / 2 + 100, st.y + st.height / 2 + 60, { steps: 5 });
      await page.mouse.up({ button: 'middle' });
      const t2 = await tr();
      check('plan du site : zoom (Ctrl+molette), déplacement (glisser)', t0 !== t1 && t1 !== t2, `${t0} → ${t1} → ${t2}`);
      // Zoom avec Alt, comme le canevas d'édition ; « Ranger » centré dans la barre.
      await page.mouse.move(st.x + st.width / 2, st.y + st.height / 2);
      await page.keyboard.down('Alt');
      await page.mouse.wheel(0, 240);
      await page.keyboard.up('Alt');
      await page.waitForFunction((t) => document.querySelector('.map-world').style.transform !== t, t2);
      const arrange = await page.$eval('.map-toolbar', (t) => {
        const b = t.querySelector(':scope > .btn--small').getBoundingClientRect();
        const r = t.getBoundingClientRect();
        return Math.abs((b.top + b.bottom) / 2 - (r.top + r.bottom) / 2);
      });
      check('plan du site : zoom avec Alt+molette, « Ranger » centré dans la barre', arrange <= 1.5, `écart ${arrange.toFixed(1)} px`);
      await page.keyboard.press('f');
      // Nœud déplacé : position gardée dans le site.
      const node = page.locator('.map-node[data-node="page:contact"]');
      const nb = await node.boundingBox();
      await page.mouse.move(nb.x + 30, nb.y + 12);
      await page.mouse.down();
      await page.mouse.move(nb.x + 130, nb.y + 92, { steps: 8 });
      await page.mouse.up();
      let saved = null;
      for (let i = 0; i < 40 && !saved; i++) {
        saved = (await invoke('edit_open')).site.library?.map?.['page:contact'] || null;
        if (!saved) await page.waitForTimeout(100);
      }
      await page.waitForSelector('.map-panel .map-panel-title');
      const title = (await page.textContent('.map-panel .map-panel-title')).trim();
      check('plan du site : nœud déplacé (position gardée), sélectionné (panneau)', !!saved && title.length > 0, `${JSON.stringify(saved)} « ${title} »`);
      // Lien écrit dans l'accueil : destination changée par le panneau du trait.
      await page.click('.map-node[data-node="page:index"]', { position: { x: 20, y: 10 } });
      await page.waitForSelector('.map-panel .map-link');
      const row = page.locator('.map-panel .map-link:has(.icon-btn)').first();
      if (await row.count()) {
        const before = JSON.stringify((await invoke('edit_open')).site.pages);
        await row.locator('.map-link-main').click();
        await page.waitForSelector('.map-panel select');
        // Autre destination que l'actuelle (Contact si elle est proposée).
        const target = await page.$eval('.map-panel select', (sel) => { const vs = [...sel.options].map((o) => o.value).filter((v) => v && v !== sel.value); return vs.find((v) => v === 'page:contact') || vs.pop(); });
        await page.selectOption('.map-panel select', target);
        let changed = false;
        for (let i = 0; i < 40 && !changed; i++) {
          changed = JSON.stringify((await invoke('edit_open')).site.pages) !== before;
          if (!changed) await page.waitForTimeout(100);
        }
        check('plan du site : destination d\'un lien changée (panneau du trait)', changed, target);
      } else {
        check('plan du site : lien écrit dans l\'accueil trouvé', false);
      }
      // Lien ajouté : point d'une page tiré sur une autre (lien écrit à la fin de la page).
      await page.locator('.map-stage').focus();
      await page.keyboard.press('Escape');
      await page.keyboard.press('f');
      await page.waitForTimeout(300);
      const port = page.locator('.map-node[data-node="page:contact"] .map-port');
      const pb = await port.boundingBox();
      const tb = await page.locator('.map-node[data-node="page:agence"]').boundingBox();
      const hitAt = await page.evaluate(([x, y]) => String(document.elementFromPoint(x, y)?.className || ''), [pb.x + pb.width / 2, pb.y + pb.height / 2]);
      await page.mouse.move(pb.x + pb.width / 2, pb.y + pb.height / 2);
      await page.mouse.down();
      await page.mouse.move(tb.x + tb.width / 2, tb.y + tb.height / 2, { steps: 10 });
      await page.mouse.up();
      let added = false;
      for (let i = 0; i < 40 && !added; i++) {
        const body = (await invoke('edit_open')).site.pages.find((p) => p.id === 'contact')?.body || [];
        added = JSON.stringify(body[body.length - 1] || {}).includes('"/agence/"');
        if (!added) await page.waitForTimeout(100);
      }
      const notice = added ? (await page.waitForSelector('.map-notice').then((n) => n.textContent()).catch(() => '')) : `point : ${hitAt}`;
      check('plan du site : lien ajouté (point d\'une page tiré sur une autre)', added, notice.trim());
      if (shots) await page.screenshot({ path: `${shots}/plan-du-site-lien.png` });
      // Tout annulé (Ctrl+Z dans le plan).
      await page.locator('.map-stage').focus();
      for (let i = 0; i < 8; i++) {
        if (JSON.stringify((await invoke('edit_open')).site) === doc0) break;
        await page.keyboard.press('Control+z');
        await page.waitForTimeout(400);
      }
      check('plan du site : Ctrl+Z, document identique', JSON.stringify((await invoke('edit_open')).site) === doc0);
      // Médias et réseaux (D-107) : plateformes, adresses vérifiées (résultats simulés), à revoir
      // d'abord ; adresse remplacée partout (contenu du CMS, mise en forme gardée), annulée.
      {
        const untilM = async (pred, what) => {
          for (let i = 0; i < 80; i++) { if (await pred()) return true; await page.waitForTimeout(100); }
          throw new Error('plan du site : ' + what);
        };
        await page.click('.map-filters button:nth-child(3)');
        await page.waitForSelector('.map-node--media');
        await page.waitForSelector('.map-node[data-node="media:vimeo"] .map-status-dot--bad', { timeout: 20000 });
        const media = await page.$$eval('.map-node--media', (n) => n.map((x) => x.dataset.node));
        const review = (await page.textContent('.map-count-urls')).trim();
        check('plan du site : médias et réseaux (plateformes, adresses vérifiées, à revoir)',
          ['media:vimeo', 'media:youtube', 'media:instagram'].every((k) => media.includes(k)) && /1 adresse à revoir/.test(review),
          `${media.join(', ')} · ${review}`);
        await page.click('.map-node[data-node="media:vimeo"]', { position: { x: 20, y: 10 } });
        await page.waitForSelector('.map-panel .map-url');
        const first = await page.$eval('.map-panel .map-url', (r) => ({
          state: r.querySelector('.map-status').className, url: r.dataset.url, places: r.querySelectorAll('.map-url-places li').length,
        }));
        check('plan du site : adresses d\'une plateforme, à revoir d\'abord, endroits où elles servent',
          /map-status--bad/.test(first.state) && /1148938013/.test(first.url) && first.places > 0, `${first.places} endroit(s)`);
        if (shots) await page.screenshot({ path: `${shots}/plan-du-site-medias.png` });
        const entryFile = fs.existsSync(path.join(siteDir, 'content/notes/carnet.md')) ? path.join(siteDir, 'content/notes/carnet.md') : path.join(siteDir, 'src/content/projets/gen-z-et-produits-bancaires.md');
        const entrySlug = path.basename(entryFile, '.md');
        const entry0 = fs.readFileSync(entryFile, 'utf8');
        const yt = 'https://www.youtube.com/watch?v=nGzy-rbno-c';
        await page.click('.map-node[data-node="media:youtube"]', { position: { x: 20, y: 10 } });
        await page.locator(`.map-panel .map-url[data-url="${yt}"] .map-url-replace`).click();
        await page.waitForSelector('.dialog input');
        await page.fill('.dialog input', 'https://youtu.be/nGzy-rbno-c');
        await page.keyboard.press('Enter');
        await untilM(() => fs.readFileSync(entryFile, 'utf8').includes('https://youtu.be/nGzy-rbno-c'), 'adresse remplacée dans le contenu');
        const entry1 = fs.readFileSync(entryFile, 'utf8');
        check('plan du site : adresse remplacée partout (contenu du CMS, mise en forme gardée)',
          entry1.replace('https://youtu.be/nGzy-rbno-c', yt) === entry0);
        await page.locator('.map-stage').focus();
        await page.keyboard.press('Control+z');
        await untilM(() => fs.readFileSync(entryFile, 'utf8') === entry0, 'remplacement annulé');
        check('plan du site : remplacement annulé (Ctrl+Z)', true);
        // Double-clic sur une adresse (D-152) : le contenu du CMS où elle sert, ouvert.
        await page.dblclick(`.map-panel .map-url[data-url="${yt}"] .map-url-uses`);
        const opened = await page.waitForSelector(`.cms-item[data-entry^="${entrySlug}"]`, { timeout: 15000 }).then(() => true).catch(() => false);
        check('plan du site : double-clic sur une adresse, contenu du CMS ouvert', opened);
        await page.click('.view-tab[data-view="view-map"]');
        await page.waitForSelector('.map-node[data-node="page:contact"]');
        await page.waitForTimeout(300);
      }
      // Double-clic : page ouverte dans l'éditeur.
      await page.dblclick('.map-node[data-node="page:contact"]', { position: { x: 20, y: 10 } });
      await page.waitForSelector('.view-pane--editor:not(.is-hidden)');
      f = await waitFrame(() => location.pathname === '/contact/', 'page ouverte depuis le plan');
      check('plan du site : double-clic, page ouverte dans l\'éditeur', true);
      // Retour à l'accueil (canevas marqué : la suite vérifie qu'il n'est pas rechargé).
      await page.click('.pages .page-row[data-url="/"]');
      f = await waitFrame(() => location.pathname === '/', 'accueil après le plan');
      await f.evaluate(() => { window.__keep = 1; });
      await page.click('.view-tab[data-view="view-settings"]');
      await page.waitForSelector('.settings-nav');
    }
    // Transition entre les pages (6.4) : Paramètres › Général, choisie puis retirée.
    const transition = async (v) => {
      for (let i = 0; i < 40; i++) {
        if (((await invoke('edit_open')).site.settings.page_transition ?? '') === v) return true;
        await page.waitForTimeout(100);
      }
      return false;
    };
    // Valeur du site gardée (Eyecandy : fondu) : une autre choisie, puis la sienne.
    const trans0 = (await invoke('edit_open')).site.settings.page_transition ?? '';
    const transOther = trans0 === 'slide' ? '' : 'slide';
    await page.click(`#site-transition [data-transition="${transOther}"]`);
    const slide = await transition(transOther);
    await page.click(`#site-transition [data-transition="${trans0}"]`);
    check('paramètres : transition entre les pages changée puis rendue', slide && await transition(trans0), `${trans0 || 'aucune'} → ${transOther || 'aucune'}`);
    // Tailles du site (D-148) : partie retirée par D-207 (les styles de texte en tiennent lieu).
    // Défilement doux (D-110) : Paramètres › Général, activé puis coupé.
    const smooth = async (v) => {
      for (let i = 0; i < 40; i++) {
        if (((await invoke('edit_open')).site.settings.smooth_scroll ?? false) === v) return true;
        await page.waitForTimeout(100);
      }
      return false;
    };
    // Valeur du site gardée (Eyecandy : activé) : inversée, puis rendue.
    const smooth0 = (await invoke('edit_open')).site.settings.smooth_scroll ?? false;
    await page.click('.switch:has(> #site-smooth-scroll)');
    const smoothOn = await smooth(!smooth0);
    await page.waitForFunction((v) => document.querySelector('#site-smooth-scroll').checked === v, !smooth0);
    await page.waitForTimeout(300);
    await page.click('.switch:has(> #site-smooth-scroll)');
    const smoothOff = await smooth(smooth0);
    if (!smoothOff) console.log('défilement doux', await page.$eval('#site-smooth-scroll', (e) => e.checked), JSON.stringify((await invoke('edit_open')).site.settings.smooth_scroll));
    check('paramètres : défilement doux inversé puis rendu', smoothOn && smoothOff, String(smooth0));
    await page.click('.view-tab[data-view="view-editor"]');
    await page.waitForSelector('.view-pane--editor:not(.is-hidden)');
    check('retour à l\'éditeur : canevas gardé (pas rechargé)', await frameOf().evaluate(() => window.__keep === 1));
    // Guide intégré (6.8) : menu « ? », rubriques, fermé par Échap.
    await page.click('.shortcuts > summary');
    await page.click('.help-open');
    await page.waitForSelector('.help-dialog');
    const helpN = await page.locator('.help-nav-item').count();
    await page.locator('.help-nav-item', { hasText: 'Contenus (CMS)' }).click();
    const helpH = await page.locator('.help-body h2').first().textContent();
    if (shots) await page.screenshot({ path: `${shots}/aide.png` });
    await page.keyboard.press('Escape');
    await page.waitForSelector('.help-dialog', { state: 'detached' });
    check('aide : guide intégré (rubriques, rubrique affichée, Échap)', helpN >= 10 && helpH === 'Contenus (CMS)', `${helpN} rubriques`);
    // Contenu ouvert depuis la vue CMS : sa page s'affiche dans l'éditeur.
    await page.click('.view-tab[data-view="view-cms"]');
    await page.click('.cms-col[data-collection="pieces"]');
    await page.waitForSelector('.cms-col.is-on[data-collection="pieces"]');
    await page.click('.cms-table tbody tr[data-entry] .icon-btn');
    await page.waitForSelector('.view-pane--editor:not(.is-hidden)');
    await page.click('.dock-tab[data-panel="pages"]');
    const entryUrl = await (await page.waitForSelector('.pages .entry-row.is-on')).getAttribute('data-url');
    f = await waitFrame((u) => location.pathname === u && !!window.__revelSlot, 'page du contenu', entryUrl);
    check('vue CMS : « Ouvrir la page » affiche le contenu dans l\'éditeur', entryUrl !== '/', entryUrl);
    await page.click('.pages .page-row[data-url="/"]');
    f = await waitFrame(() => location.pathname === '/' && !!window.__revelSlot, 'retour à l\'accueil');

    // Revue d'ergonomie (D-139) : variable du site en pastille, classes du corps de page,
    // colonnes repliables en fenêtre étroite, barre du texte riche au clavier.
    {
      await page.click('.dock-tab[data-panel="layers"]');
      // Haut de l'arrivée d'Eyecandy : taille du texte lue dans une variable du site (--text-13).
      await page.click('.layers .layer[data-tech*="hero__top"]');
      await page.waitForSelector('.style-row[data-prop="font-size"] .nbox-chip');
      const chipText = (await page.textContent('.style-row[data-prop="font-size"] .nbox-chip')).trim();
      await page.click('.style-row[data-prop="font-size"] .nbox-chip');
      await page.waitForSelector('.nbox-vars .menu-item');
      const varItems = await page.$$eval('.nbox-vars .menu-item', (m) => m.map((x) => x.textContent.trim()));
      await page.keyboard.press('Escape');
      check('styles : variable du site en pastille, autres variables et « Détacher » proposés', /13/.test(chipText)
        && varItems.filter((t) => !/Détacher/.test(t)).length >= 2 && varItems.some((t) => /Détacher/.test(t)), `${chipText} · ${varItems.length} choix`);
      await page.click('.dock-tab[data-panel="pages"]');
      await page.hover('.pages .page-row[data-url="/"]');
      await page.click('.pages .page-row[data-url="/"] .row-action');
      await page.waitForSelector('.page-settings .body-classes');
      const bodyChips = await page.$$eval('.body-classes .chip--class', (c) => c.map((x) => x.textContent.trim()));
      const suggested = await page.$$eval('#body-class-names option', (o) => o.length);
      check('pages : classes du corps en pastilles, classes du site proposées', bodyChips.join(' ') === 'page-home' && suggested > 20, `${bodyChips} · ${suggested}`);
      await page.click('.page-settings-head .icon-btn');
      await page.setViewportSize({ width: 900, height: 800 });
      await page.waitForSelector('.dock-fold--right', { state: 'visible' });
      await page.click('.dock-fold--right');
      await page.waitForFunction(() => document.querySelector('.dock-col--right').getBoundingClientRect().width === 0);
      await page.click('.dock-fold--right');
      await page.waitForFunction(() => document.querySelector('.dock-col--right').getBoundingClientRect().width > 100);
      check('éditeur étroit : colonne de droite repliée puis rouverte par sa languette', true);
      await page.setViewportSize({ width: 1440, height: 900 });
      await page.click('.view-tab[data-view="view-cms"]');
      await page.click('.cms-col[data-collection="pieces"]');
      await page.click('.cms-table tbody tr[data-entry] >> nth=0');
      await page.waitForSelector('.cms-item .rt-body');
      await page.click('.cms-item .rt-body');
      await page.keyboard.press('Alt+F10');
      const first = await page.evaluate(() => document.activeElement?.tagName);
      await page.keyboard.press('ArrowRight');
      const second = await page.evaluate(() => document.activeElement?.getAttribute('aria-label') || '');
      await page.keyboard.press('Escape');
      const back = await page.evaluate(() => document.activeElement?.classList.contains('rt-body'));
      check('CMS : barre du texte riche au clavier (Alt+F10, flèches, Échap)', first === 'SELECT' && /Gras/.test(second) && back, `${first} · ${second}`);
      await page.click('.view-tab[data-view="view-editor"]');
      await page.waitForSelector('.view-pane--editor:not(.is-hidden)');
    }
    check('canevas : tout annulé, document identique', JSON.stringify((await invoke('edit_open')).site) === JSON.stringify(base212.site));
  }

  // ------------------------------------------------------------------ styles et points de rupture (2.6, 2.8)
  const base26 = await invoke('edit_open');
  const rulesOf = (site, sel) => site.stylesheet.items.map((it, i) => [it, i]).filter(([it]) => it.item === 'rule' && it.selector === sel);
  await page.click('.layers .layer[data-tech*="h1.hero__title"]');
  await page.click('.dock-tab[data-panel="styles"]');
  await page.waitForFunction(() => document.querySelector('.styles .sel-chip.is-on')?.textContent.trim() === 'hero__title');
  check('styles : sélecteur de la classe de l\'élément', true);
  // Balises dans une classe (D-151) : « Contenu… » d'un élément à classe, puis retour.
  {
    await page.click('.styles .selector-add');
    await page.click('.class-suggest .class-suggest-item[data-sel=".hero__title strong"]');
    await page.waitForSelector('.styles .sel-chip.is-nested.is-on');
    const nested = (await page.textContent('.styles .sel-chip.is-nested.is-on')).trim();
    await page.click('.styles .sel-chip.is-nested.is-on .sel-chip-x');
    await page.waitForFunction(() => document.querySelector('.styles .sel-chip.is-on')?.textContent.trim() === 'hero__title');
    check('styles : balises dans une classe (menu « + »), puis retour à la classe', /hero__title/.test(nested), nested);
  }
  // Élément à glisser (D-154) : réglages écrits, puis retirés.
  {
    const docF = JSON.stringify((await invoke('edit_open')).site);
    // Attribut du titre sélectionné (Eyecandy a d'autres éléments à glisser).
    const titleId = await frameOf().evaluate(() => document.querySelector('h1.hero__title').getAttribute('data-rv'));
    const attrOf = async (name) => {
      const n = nodeById((await invoke('edit_open')).site, titleId);
      const a = n && (n.attrs || []).find((x) => x.name === name);
      return a ? (a.value ?? '') : null;
    };
    const until = async (name, pred, what) => {
      for (let i = 0; i < 60; i++) { const v = await attrOf(name); if (pred(v)) return v; await page.waitForTimeout(100); }
      throw new Error(what + ' — ' + await attrOf(name));
    };
    await page.click('.dock-tab[data-panel="interactions"]');
    await page.click('.anim-family[data-family="drag"] .anim-add');
    const d1 = await until('data-revel-drag', (v) => v === 'momentum', 'glisser : ajouté');
    await page.click('.drag-section label.view-line:has(input[data-drag="collide"])');
    await until('data-revel-drag', (v) => v === 'momentum collide', 'glisser : collisions');
    await page.click('.drag-section .drag-axis button[data-axis="x"]');
    const d3 = await until('data-revel-drag', (v) => v === 'axis=x momentum collide', 'glisser : sens');
    await page.click('.anim-family[data-family="drag"] .anim-remove');
    await until('data-revel-drag', (v) => !v, 'glisser : retiré');
    check('interactions : élément à glisser (sens, élan, collisions), retiré', d1 === 'momentum' && !!d3, d3);
    {
      const now = JSON.stringify((await invoke('edit_open')).site);
      let at = 0;
      while (at < now.length && now[at] === docF[at]) at++;
      check('réglages : document identique après retrait', now === docF, `${docF.slice(Math.max(0, at - 80), at + 80)} ≠ ${now.slice(Math.max(0, at - 80), at + 80)}`);
    }
    await page.click('.dock-tab[data-panel="styles"]');
    await page.waitForFunction(() => document.querySelector('.styles .sel-chip.is-on')?.textContent.trim() === 'hero__title');
  }
  const styleInput = (prop) => page.locator(`.style-row[data-prop="${prop}"]`).locator('input, select').first();
  f = frameOf();
  await f.evaluate(() => { window.__mark2 = 1; });
  // Saisie refaite si le panneau a été redessiné pendant la frappe (éditeur relu après la
  // lecture du document par l'essai juste avant).
  for (let attempt = 0; ; attempt++) {
    await styleInput('color').fill('rgb(10, 20, 30)');
    await styleInput('color').press('Enter');
    try {
      f = await waitFrame(() => getComputedStyle(document.querySelector('h1.hero__title')).color === 'rgb(10, 20, 30)', 'couleur du titre', undefined, 50);
      break;
    } catch (e) {
      if (attempt === 2) throw e;
    }
  }
  check('styles : couleur appliquée en direct (sans rechargement)', await f.evaluate(() => window.__mark2 === 1));
  const r1 = rulesOf((await invoke('edit_open')).site, '.hero__title').find(([it]) => !it.media);
  check('styles : déclaration écrite dans la règle de base', r1 && r1[0].decls.some((d) => d.prop === 'color' && d.value === 'rgb(10, 20, 30)'));

  // Panneau de styles (D-20) : contrôles visuels, une seule étape d'annulation par geste.
  const titleRule = async () => rulesOf((await invoke('edit_open')).site, '.hero__title').find(([it]) => !it.media)[0];
  const decl = (rule, prop) => (rule.decls.filter((d) => d.prop === prop).pop() || {}).value;
  const cs = async (prop) => (await frameOf().evaluate((p) => getComputedStyle(document.querySelector('h1.hero__title')).getPropertyValue(p), prop));
  const dragBy = async (sel, dx, dy) => {
    await page.locator(sel).first().scrollIntoViewIfNeeded();
    const b = await page.locator(sel).first().boundingBox();
    await page.mouse.move(b.x + b.width / 2, b.y + b.height / 2);
    await page.mouse.down();
    await page.mouse.move(b.x + b.width / 2 + dx / 2, b.y + b.height / 2 + dy / 2, { steps: 4 });
    await page.mouse.move(b.x + b.width / 2 + dx, b.y + b.height / 2 + dy, { steps: 4 });
    return async () => page.mouse.up();
  };
  // Disposition comme Webflow : Bloc, Flex, Grille, Masqué et la flèche des autres affichages ;
  // flex (direction, matrice X / Y, écarts) ; grille (colonnes, lignes) ; tout annulé.
  {
    const layDecls = async () => JSON.stringify((await titleRule()).decls);
    const lay0 = await layDecls();
    const untilD = async (prop, v) => {
      for (let i = 0; i < 60; i++) {
        if (decl(await titleRule(), prop) === v) return true;
        await page.waitForTimeout(100);
      }
      return false;
    };
    const labels = await page.$$eval('.display-ctl .seg button', (l) => l.map((b) => b.textContent.trim()));
    await page.click('.display-ctl .seg button:has-text("Pile")');
    const flex = await untilD('display', 'flex');
    await page.click('.seg-more');
    await page.click('.display-more .menu-item:has-text("Bloc en ligne")');
    const inline = await untilD('display', 'inline-block');
    await page.click('.display-ctl .seg button:has-text("Pile")');
    await untilD('display', 'flex');
    await page.click('.align-box:not(.align-box--small) .align-cell >> nth=4');
    const centre = await untilD('justify-content', 'center') && await untilD('align-items', 'center');
    // « Pile » : nom de la disposition en flex (D-209).
    check('disposition : Bloc, Pile, Grille, Masqué ; autres affichages par la flèche ; matrice d\'alignement',
      labels.join('|') === 'Bloc|Pile|Grille|Masqué' && flex && inline && centre, labels.join('|'));
    await page.click('.display-ctl .seg button:has-text("Grille")');
    await untilD('display', 'grid');
    await page.locator('.stepper').nth(0).locator('.stepper-arrows button').nth(0).click();
    const cols = await untilD('grid-template-columns', 'repeat(2, minmax(0, 1fr))');
    // Lignes non fixées : nombre de lignes affichées dans la page (implicites comprises), plus une.
    await page.waitForTimeout(800);
    const rowsInput = page.locator('.stepper').nth(1).locator('input');
    const shown = parseInt((await rowsInput.inputValue()) || (await rowsInput.getAttribute('placeholder')) || '1', 10) || 1;
    await page.locator('.stepper').nth(1).locator('.stepper-arrows button').nth(0).click();
    const rows = await untilD('grid-template-rows', `repeat(${shown + 1}, auto)`);
    check('disposition : grille, colonnes et lignes par les flèches', cols && rows,
      `${decl(await titleRule(), 'grid-template-columns')} / ${decl(await titleRule(), 'grid-template-rows')}`);
    if (shots) await page.locator('.dock-col--right').screenshot({ path: `${shots}/styles-disposition.png` });
    for (let i = 0; i < 12 && (await layDecls()) !== lay0; i++) {
      await page.click('.editor-toolbar .btn-undo');
      await page.waitForTimeout(250);
    }
    check('disposition : tout annulé', (await layDecls()) === lay0);
  }
  // Boîte des marges : glisser la marge du haut de 20 px vers le haut.
  {
    const before = await titleRule();
    const mt0 = parseFloat(await cs('margin-top'));
    const release = await dragBy('.bm-side[data-prop="margin-top"] .bm-value', 0, -20);
    await page.waitForTimeout(250);
    const during = parseFloat(await cs('margin-top'));
    const unchanged = JSON.stringify(await titleRule()) === JSON.stringify(before);
    await release();
    await page.waitForFunction(() => document.querySelector('.save-state')?.textContent?.length > 0);
    await page.waitForTimeout(600);
    const after = await titleRule();
    const mt = decl(after, 'margin-top') || decl(after, 'margin');
    check('styles : marge glissée, aperçu sans écriture puis une valeur écrite', during === mt0 + 20 && unchanged && !!mt && parseFloat(await cs('margin-top')) === mt0 + 20,
      `${mt0} → ${during} (aperçu), règle : ${mt}`);
    await page.click('.editor-toolbar .btn-undo');
    await page.waitForTimeout(600);
    check('styles : un seul Ctrl+Z annule le glisser', JSON.stringify(await titleRule()) === JSON.stringify(before));
  }
  // Sélecteur de couleur : glisser dans le plan saturation-luminosité.
  {
    const before = await titleRule();
    await page.locator('.style-row[data-prop="color"] .color-swatch').click();
    await page.waitForSelector('.cp-plane');
    const c0 = await cs('color');
    const release = await dragBy('.cp-plane', -40, 30);
    await page.waitForTimeout(250);
    const during = await cs('color');
    await release();
    await page.waitForTimeout(800);
    const after = decl(await titleRule(), 'color');
    check('styles : couleur choisie au glisser, aperçu en direct puis écrite', during !== c0 && /^#[0-9a-f]{6}$/.test(after || ''), `${c0} → ${during}, règle : ${after}`);
    if (shots) await page.screenshot({ path: `${shots}/editeur-couleur.png` });
    await page.keyboard.press('Escape');
    check('styles : Échap ferme le sélecteur sans désélectionner', !(await page.$('.cp')) && !!(await page.$('.style-row[data-prop="color"]')));
    // Alt+clic sur le libellé : valeur retirée.
    await page.locator('.style-row[data-prop="color"] .style-label').click({ modifiers: ['Alt'] });
    await page.waitForTimeout(600);
    check('styles : Alt+clic sur le libellé réinitialise', decl(await titleRule(), 'color') === undefined);
    for (let i = 0; i < 2; i++) { await page.click('.editor-toolbar .btn-undo'); await page.waitForTimeout(500); }
    check('styles : couleur annulée', JSON.stringify(await titleRule()) === JSON.stringify(before));
  }
  // Menu d'unités et boutons à icônes.
  {
    const before = await titleRule();
    await page.locator('.style-row[data-prop="font-size"] .nbox-unit').click();
    await page.locator('.pop .menu-item:text-is("rem")').click();
    await page.waitForTimeout(600);
    const fs1 = decl(await titleRule(), 'font-size') || '';
    check('styles : unité choisie dans le menu', /rem$/.test(fs1), fs1);
    await page.locator('.style-row[data-prop="text-align"] button[role="radio"]').nth(1).click();
    await page.waitForTimeout(600);
    check('styles : alignement du texte par bouton', decl(await titleRule(), 'text-align') === 'center' && (await cs('text-align')) === 'center');
    for (let i = 0; i < 2; i++) { await page.click('.editor-toolbar .btn-undo'); await page.waitForTimeout(500); }
    check('styles : unité et alignement annulés', JSON.stringify(await titleRule()) === JSON.stringify(before));
    // Unité « Écran » (D-153) : `--revel-fit` dans la règle, taille écrite gardée ; le canevas
    // calcule la taille ; une autre unité la retire.
    const fs0 = decl(await titleRule(), 'font-size');
    await page.locator('.style-row[data-prop="font-size"] .nbox-unit').click();
    await page.locator('.pop .menu-item:text-is("Écran")').click();
    await page.waitForTimeout(600);
    const fitV = decl(await titleRule(), '--revel-fit');
    const shown = (await page.locator('.style-row[data-prop="font-size"] .nbox-unit').textContent()).trim();
    const fitPx = await waitFrame(() => {
      const h = document.querySelector('h1.hero__title');
      return !!h && h.style.fontSize !== '' && h.offsetHeight <= innerHeight * 0.4 + 1;
    }, 'taille ajustée à l\'écran').then(() => cs('font-size')).catch(() => 'non ajustée');
    await styleInput('font-size').fill('30');
    await styleInput('font-size').press('Enter');
    await page.waitForTimeout(600);
    const fitV2 = decl(await titleRule(), '--revel-fit');
    await page.locator('.style-row[data-prop="font-size"] .nbox-unit').click();
    await page.locator('.pop .menu-item:text-is("px")').click();
    await page.waitForTimeout(600);
    const off = await titleRule();
    check('styles : unité « Écran » de la taille du texte (réglée, calculée, retirée)',
      fitV === '40' && shown === 'Écran' && fitV2 === '30' && decl(off, 'font-size') === fs0 && decl(off, '--revel-fit') === undefined && /px$/.test(fitPx),
      `${fitV} ${shown} ${fitPx} ${fitV2} → ${decl(off, 'font-size')} ${decl(off, '--revel-fit')}`);
    for (let i = 0; i < 3; i++) { await page.click('.editor-toolbar .btn-undo'); await page.waitForTimeout(500); }
    check('styles : unité « Écran » annulée', JSON.stringify(await titleRule()) === JSON.stringify(before));
  }

  // Point de rupture le plus étroit (Eyecandy : 767 px, « mobile ») : nouvelle règle placée dans
  // la cascade, largeur modifiée, retrait refusé.
  const nbp = (await invoke('edit_open')).site.breakpoints.filter((b) => b.max_width).sort((a, b) => a.max_width - b.max_width)[0];
  const NW = nbp.max_width;
  const NW2 = NW + 20;
  const bps2 = await page.$$('.editor-toolbar .segmented button');
  await bps2[bps2.length - 1].click();
  // Fin du glissement du cadre vers la nouvelle largeur.
  await page.waitForFunction(() => !document.querySelector('.canvas-area.is-resizing'));
  await page.waitForTimeout(400);
  await styleInput('font-size').fill('40px');
  await styleInput('font-size').press('Enter');
  f = await waitFrame(() => getComputedStyle(document.querySelector('h1.hero__title')).fontSize === '40px', 'taille au plus étroit');
  const after600 = (await invoke('edit_open')).site;
  const rs = rulesOf(after600, '.hero__title');
  const r600 = rs.find(([it]) => it.media === `(max-width: ${NW}px)`);
  const wider = rs.filter(([it]) => !it.media || (Number((/max-width: (\d+)px/.exec(it.media) || [])[1]) > NW)).map(([, i]) => i);
  check(`styles : règle créée pour ${NW} px, après les règles plus larges du même sélecteur`, !!r600 && wider.every((i) => i < r600[1]), `position ${r600 && r600[1]} > ${wider.join(',')}`);
  await bps2[0].click();
  await page.waitForTimeout(400);
  f = frameOf();
  const desktopSize = await f.evaluate(() => getComputedStyle(document.querySelector('h1.hero__title')).fontSize);
  check(`styles : la base n'est pas touchée par la règle ${NW} px`, desktopSize !== '40px', desktopSize);

  // Points de rupture : ajout, retrait ; retrait refusé s'il a des styles.
  await page.click('.bp-menu > summary');
  await page.fill('.bp-add input', '480');
  await page.click('.bp-add .btn');
  await page.waitForFunction(() => [...document.querySelectorAll('.editor-toolbar .segmented .bp-width')].some((e) => e.textContent === '480'));
  check('points de rupture : 480 px ajouté', JSON.stringify((await invoke('edit_open')).site.breakpoints).includes('max-480'));
  await page.click('.bp-edit[data-bp="max-480"] .icon-btn');
  await page.waitForFunction(() => ![...document.querySelectorAll('.editor-toolbar .segmented .bp-width')].some((e) => e.textContent === '480'));
  // Largeur modifiée dans sa case : les règles du point de rupture suivent ; annulée.
  await page.fill(`.bp-edit[data-bp="${nbp.id}"] input`, String(NW2));
  await page.press(`.bp-edit[data-bp="${nbp.id}"] input`, 'Enter');
  await page.waitForFunction((w) => [...document.querySelectorAll('.editor-toolbar .segmented .bp-width')].some((e) => e.textContent === w), String(NW2));
  const siteW2 = (await invoke('edit_open')).site;
  const mediaW2 = rulesOf(siteW2, '.hero__title').map(([it]) => it.media).filter(Boolean);
  check('points de rupture : largeur modifiée, règles déplacées avec elle', mediaW2.includes(`(max-width: ${NW2}px)`) && !mediaW2.includes(`(max-width: ${NW}px)`), mediaW2.join(' ; '));
  await page.click('.editor-toolbar .btn-undo');
  await page.waitForFunction((w) => [...document.querySelectorAll('.editor-toolbar .segmented .bp-width')].some((e) => e.textContent === w), String(NW));
  await page.click('.bp-manage > summary');
  await page.click(`.bp-edit[data-bp="${nbp.id}"] .icon-btn`);
  await page.waitForSelector('.notice--error');
  check('points de rupture : retrait refusé quand des styles l\'utilisent', JSON.stringify((await invoke('edit_open')).site.breakpoints).includes(`"${nbp.id}"`));
  await page.click('.notice--error .icon-btn');
  check('points de rupture : menu fermé par un clic ailleurs', !(await page.$('.bp-menu[open]')));
  if (shots) await page.screenshot({ path: `${shots}/editeur-styles.png` });
  // Aucun libellé tronqué dans l'inspecteur (sections dépliées).
  for (const d of await page.$$('.dock-panel[data-panel="styles"] details:not([open]) > summary')) await d.click().catch(() => {});
  const truncated = () => page.$$eval('.dock-panel[data-panel="styles"] :is(.style-label, .style-label-text, .label, .seg button span, .mini-label, .pair-label), .dock-tab-label', (els) =>
    els.filter((e) => e.scrollWidth > e.clientWidth + 1).map((e) => e.textContent.trim()));
  const cut = await truncated();
  check('styles : aucun libellé tronqué (français)', cut.length === 0, cut.join(', '));
  if (shots) await page.locator('.dock-col--right').screenshot({ path: `${shots}/editeur-styles-panneau-fr.png` });
  await page.evaluate(() => window.__revelTest.lang('en'));
  await page.waitForFunction(() => document.querySelector('.dock-tab[data-panel="layers"]')?.textContent.includes('Layers'));
  const cutEn = await truncated();
  check('styles : aucun libellé tronqué (anglais)', cutEn.length === 0, cutEn.join(', '));
  if (shots) await page.locator('.dock-col--right').screenshot({ path: `${shots}/editeur-styles-panneau-en.png` });
  // Les treize autres langues : même panneau, mêmes libellés.
  {
    const cutAll = [];
    for (const l of ['de', 'es', 'hi', 'id', 'it', 'ja', 'ko', 'nl', 'pl', 'pt', 'ru', 'tr', 'zh']) {
      await page.evaluate((x) => window.__revelTest.lang(x), l);
      await page.waitForTimeout(300);
      for (const t of await truncated()) cutAll.push(`${l}: ${t}`);
    }
    check('styles : aucun libellé tronqué (treize autres langues)', cutAll.length === 0, cutAll.join(' | '));
  }
  await page.evaluate(() => window.__revelTest.lang('fr'));

  // Tout annuler.
  for (let i = 0; i < 20; i++) {
    if (JSON.stringify((await invoke('edit_open')).site) === JSON.stringify(base26.site)) break;
    await page.click('.editor-toolbar .btn-undo');
    await page.waitForTimeout(400);
  }
  check('styles : tout annulé, document identique', JSON.stringify((await invoke('edit_open')).site) === JSON.stringify(base26.site));


  // ------------------------------------------------------------------ textes (étape 2.7)
  const base27 = await invoke('edit_open');
  // Position (dans la page de l'interface) du repère n du canevas, cadre mis à l'échelle compris.
  const slotPoint = async (pred) => {
    await page.waitForTimeout(300);
    f = await waitFrame(() => typeof window.__revelSlot === 'function' && document.readyState === 'complete', 'canevas prêt');
    const r = await f.evaluate((src) => {
      const test = new Function('s', 'return ' + src);
      for (let n = 0; n < 5000; n++) {
        const x = window.__revelSlot(n);
        if (!x.slot) return null;
        if (!x.range || !test(x.slot)) continue;
        const b = [...x.range.getClientRects()].find((q) => q.width > 4 && q.height > 4 && q.top > 0 && q.bottom < innerHeight);
        if (b) return { n, x: b.left + Math.min(b.width / 2, 20), y: b.top + b.height / 2, text: x.range.toString(), slot: x.slot };
      }
      return null;
    }, pred);
    if (!r) return null;
    const box = await page.locator('iframe.canvas-frame').boundingBox();
    const w = parseFloat(await page.$eval('iframe.canvas-frame', (e) => e.style.width));
    const k = box.width / w;
    return { ...r, px: box.x + r.x * k, py: box.y + r.y * k };
  };
  // Texte écrit dans la page.
  const t1 = await slotPoint("s.slot === 'text' && s.parent.owner.kind === 'page'");
  check('textes : texte de la page repéré', !!t1, t1 && t1.text.trim());
  if (t1) {
    await page.mouse.dblclick(t1.px, t1.py);
    f = await waitFrame(() => !!document.querySelector('[data-rv-edit]'), 'mode édition');
    await page.keyboard.press('Control+a');
    await page.keyboard.type('Texte essai');
    await page.keyboard.press('Enter');
    let saved = false;
    for (let i = 0; i < 50 && !saved; i++) {
      saved = JSON.stringify((await invoke('edit_open')).site).includes('Texte essai');
      if (!saved) await page.waitForTimeout(100);
    }
    f = await waitFrame(() => document.body.textContent.includes('Texte essai') && !document.querySelector('[data-rv-edit]'), 'texte enregistré');
    check('textes : texte de la page modifié sur place (SetText)', saved);
    await page.click('.editor-toolbar .btn-undo');
    f = await waitFrame(() => !document.body.textContent.includes('Texte essai'), 'annulation du texte');
  }
  // Mise en forme dans le texte (barre au-dessus de la sélection, comme Webflow) :
  // gras par la barre, italique au clavier, une seule annulation pour le tout.
  const t4 = await slotPoint("s.slot === 'text' && s.parent.owner.kind === 'page'");
  if (t4) {
    const count = (site, tag) => JSON.stringify(site).split(`"tag":"${tag}"`).length - 1;
    const site0 = (await invoke('edit_open')).site;
    await page.mouse.dblclick(t4.px, t4.py);
    f = await waitFrame(() => !!document.querySelector('[data-rv-edit]'), 'mode édition (mise en forme)');
    const word = await f.evaluate(() => {
      const span = document.querySelector('[data-rv-edit]');
      const w = document.createTreeWalker(span, NodeFilter.SHOW_TEXT);
      // Mot assez loin du bord gauche : la barre est centrée sur lui, pas calée contre le bord.
      let first = null;
      for (let t; (t = w.nextNode());) {
        for (const m of t.data.matchAll(/\p{L}{3,}/gu)) {
          const r = document.createRange();
          r.setStart(t, m.index);
          r.setEnd(t, m.index + m[0].length);
          const b = r.getBoundingClientRect();
          const hit = { r, text: m[0], x: b.left + b.width / 2, y: b.top };
          if (!first) first = hit;
          if (b.left > 120) { first = hit; break; }
        }
        if (first && first.x - 0 > 120) break;
      }
      if (first) {
        const s = getSelection();
        s.removeAllRanges();
        s.addRange(first.r);
        return { text: first.text, x: first.x, y: first.y };
      }
      return null;
    });
    check('mise en forme : mot sélectionné dans le texte', !!word, word && word.text);
    if (word) {
      await page.waitForTimeout(200);
      const box = await page.locator('iframe.canvas-frame').boundingBox();
      const k = box.width / parseFloat(await page.$eval('iframe.canvas-frame', (e) => e.style.width));
      if (shots) await page.screenshot({ path: `${shots}/mise-en-forme.png`, clip: { x: Math.max(0, box.x + word.x * k - 200), y: Math.max(0, box.y + word.y * k - 80), width: 400, height: 140 } });
      // Barre de mise en forme de l'interface au-dessus des lettres (D-233) : gras.
      await page.waitForSelector('.text-bar [data-format="bold"]', { timeout: 4000 });
      await page.click('.text-bar [data-format="bold"]');
      await page.waitForTimeout(200);
      await f.evaluate(() => document.querySelector('[data-rv-edit]').focus());
      await page.keyboard.press('Control+i');
      const html = await f.evaluate(() => document.querySelector('[data-rv-edit]').innerHTML);
      check('mise en forme : gras (barre) et italique (clavier) dans le texte', /<(b|strong)\b/.test(html) && /<(i|em)\b/.test(html), html.slice(0, 160));
      await page.keyboard.press('Enter');
      let site1 = site0;
      for (let i = 0; i < 50 && count(site1, 'strong') === count(site0, 'strong'); i++) {
        await page.waitForTimeout(100);
        site1 = (await invoke('edit_open')).site;
      }
      check('mise en forme : strong et em enregistrés dans le document',
        count(site1, 'strong') === count(site0, 'strong') + 1 && count(site1, 'em') === count(site0, 'em') + 1 && JSON.stringify(site1).includes(word.text));
      f = await waitFrame(() => !document.querySelector('[data-rv-edit]') && !!document.querySelector('strong em, em strong'), 'mise en forme affichée');
      await page.click('.editor-toolbar .btn-undo');
      let back = false;
      for (let i = 0; i < 50 && !back; i++) {
        back = JSON.stringify((await invoke('edit_open')).site) === JSON.stringify(site0);
        if (!back) await page.waitForTimeout(100);
      }
      check('mise en forme : une seule annulation rend le texte d\'origine', back);
      f = await waitFrame(() => !document.querySelector('strong em, em strong'), 'annulation de la mise en forme');
    }
  }
  // Texte et éléments de mise en forme modifiés d'un bloc (D-72) : le titre entier, ses spans
  // gardés (mêmes identifiants), une seule annulation.
  {
    const site0 = (await invoke('edit_open')).site;
    f = await waitFrame(() => document.readyState === 'complete', 'canevas prêt (bloc)');
    const pt = await f.evaluate(() => {
      // Textes de la page (hors composants) : élément qui les contient.
      const hosts = new Set();
      for (let n = 0; n < 5000; n++) {
        const x = window.__revelSlot(n);
        if (!x.slot) break;
        if (x.slot.slot !== 'text' || x.slot.parent.owner.kind === 'component' || !x.range) continue;
        let c = x.range.commonAncestorContainer;
        if (c.nodeType !== 1) c = c.parentElement;
        for (let e = c && c.closest('[data-rv]'); e; e = e.parentElement && e.parentElement.closest('[data-rv]')) hosts.add(e);
      }
      // Bloc avec une horloge d'abord (Eyecandy : « Vol. 01 — 12:00 ») : son texte réécrit chaque
      // seconde ne doit ni recevoir la saisie ni être enregistré avec l'heure du moment.
      const clockOf = (e) => e.querySelector('[data-revel-clock][data-rv]');
      for (const el of [...hosts].sort((a, b) => !!clockOf(b) - !!clockOf(a))) {
        const kids = [...el.childNodes];
        if (!kids.some((k) => k.nodeType === 1 && k.hasAttribute('data-rv'))) continue;
        if (!kids.every((k) => k.nodeType === 3 || (k.nodeType === 1 && /^(SPAN|STRONG|EM|BR|A)$/.test(k.tagName)))) continue;
        const w = document.createTreeWalker(el, NodeFilter.SHOW_TEXT);
        for (let t; (t = w.nextNode());) {
          const m = /\p{L}{3,}/u.exec(t.data);
          if (!m) continue;
          const r = document.createRange();
          r.setStart(t, m.index);
          r.setEnd(t, m.index + m[0].length);
          const b = r.getBoundingClientRect();
          if (b.width > 2 && b.top > 0 && b.bottom < innerHeight) return { x: b.left + b.width / 2, y: b.top + b.height / 2, word: m[0], clock: clockOf(el)?.getAttribute('data-rv') || null };
        }
      }
      return null;
    });
    check('bloc : texte avec des éléments de mise en forme repéré', !!pt);
    if (pt) {
      const box = await page.locator('iframe.canvas-frame').boundingBox();
      const k = box.width / parseFloat(await page.$eval('iframe.canvas-frame', (e) => e.style.width));
      await page.mouse.dblclick(box.x + pt.x * k, box.y + pt.y * k);
      f = await waitFrame(() => !!document.querySelector('[data-rv-edit][data-rv]'), 'modification d\'un bloc');
      const st = await f.evaluate(() => {
        const e = document.querySelector('[data-rv-edit]');
        return { id: e.getAttribute('data-rv'), kids: [...e.querySelectorAll('[data-rv]')].map((k) => k.getAttribute('data-rv')), sel: getSelection().toString() };
      });
      check('bloc : élément entier modifiable, mot pointé sélectionné', st.kids.length > 0 && st.sel.toLowerCase() === pt.word.toLowerCase(), `${st.sel} / ${pt.word}`);
      await page.keyboard.press('Control+End');
      await page.keyboard.type(' bloc');
      await page.keyboard.press('Enter');
      let site1 = site0;
      for (let i = 0; i < 50 && JSON.stringify(site1) === JSON.stringify(site0); i++) {
        await page.waitForTimeout(100);
        site1 = (await invoke('edit_open')).site;
      }
      const s1 = JSON.stringify(site1);
      check('bloc : texte enregistré, éléments de mise en forme gardés', s1.includes(' bloc') && st.kids.every((id) => s1.includes(`"id":"${id}"`)));
      if (pt.clock) {
        const nodeById = (v, id) => {
          if (!v || typeof v !== 'object') return null;
          if (v.id === id) return v;
          for (const x of Object.values(v)) { const r = nodeById(x, id); if (r) return r; }
          return null;
        };
        const c0 = JSON.stringify(nodeById(site0, pt.clock));
        const c1 = JSON.stringify(nodeById(site1, pt.clock));
        check('bloc : horloge gardée telle quelle (texte du document, saisie à côté)', !!c0 && c0 === c1 && !c1.includes('bloc'), c1);
      } else skip('bloc : horloge gardée telle quelle', 'aucun bloc avec une horloge dans ce site');
      f = await waitFrame(() => !document.querySelector('[data-rv-edit]') && document.body.textContent.includes(' bloc'), 'bloc enregistré');
      await page.click('.editor-toolbar .btn-undo');
      let back = false;
      for (let i = 0; i < 50 && !back; i++) {
        back = JSON.stringify((await invoke('edit_open')).site) === JSON.stringify(site0);
        if (!back) await page.waitForTimeout(100);
      }
      check('bloc : une seule annulation', back);
      f = await waitFrame(() => !document.body.textContent.includes(' bloc'), 'annulation du bloc');
    }
  }
  // Texte lié à l'en-tête d'un contenu (fichier Markdown).
  const t2pred = "s.slot === 'expr' && s.binding && s.binding.source.kind === 'entry' && !s.transformed && !s.html";
  let t2 = await slotPoint(t2pred);
  // Accueil sans texte lié à un contenu (Eyecandy : cartes en composant) : page d'une œuvre.
  let t2Away = false;
  if (!t2) {
    await page.click('.dock-tab[data-panel="pages"]');
    await page.click('.pages .collection-row[data-collection="pieces"] .list-chevron');
    await page.click('.pages .entry-row:not(.template-row) >> nth=0');
    await page.click('.pages .collection-row[data-collection="pieces"] .list-chevron');
    f = await waitFrame(() => document.readyState === 'complete' && /^\/oeuvres\/[^/]+\/$/.test(location.pathname) && !!window.__revelSlot, 'page d\'une œuvre');
    // Premier texte lié amené dans le cadre (titre de l'œuvre, sous la grande image).
    await f.evaluate(() => {
      for (let n = 0; n < 400; n++) {
        const x = window.__revelSlot(n);
        if (!x.slot) break;
        if (x.slot.binding && x.slot.binding.source.kind === 'entry' && x.slot.expr === 'title' && x.range) {
          x.range.startContainer.parentElement.scrollIntoView({ block: 'center', behavior: 'instant' });
          break;
        }
      }
    });
    await page.waitForTimeout(400);
    t2 = await slotPoint(t2pred);
    t2Away = true;
  }
  const t2dbg = t2 ? '' : await frameOf().evaluate(() => {
    const o = [location.pathname, innerHeight];
    for (let n = 0; n < 400; n++) { const x = window.__revelSlot(n); if (!x.slot) break; if (x.slot.binding && x.range) { const r = x.range.getClientRects()[0]; o.push(`${x.slot.expr}:${x.slot.transformed ? 'T' : ''}${x.slot.html ? 'H' : ''}:${r ? Math.round(r.top) + '/' + Math.round(r.bottom) + '/' + Math.round(r.width) : '-'}`); } }
    return o.slice(0, 14).join(' ');
  }).catch((e) => String(e));
  check('textes : texte lié à un contenu repéré', !!t2, t2 ? `${t2.text.trim()} (${t2.slot.binding.source.folder}/${t2.slot.binding.source.file})` : t2dbg);
  if (t2 && siteDir) {
    const file = path.join(siteDir, t2.slot.binding.source.folder, t2.slot.binding.source.file + '.md');
    const before = fs.readFileSync(file, 'utf8');
    // Double-clic (D-182, D-184) : plus de saisie sur place ; menu des actions, fichier inchangé.
    await page.mouse.dblclick(t2.px, t2.py);
    await page.waitForSelector('.ctx-menu');
    const cmsLabels = await page.$$eval('.ctx-menu .menu-label', (ls) => ls.map((l) => l.textContent.trim()));
    const noEdit = !(await frameOf().evaluate(() => !!document.querySelector('[data-rv-edit]')));
    check('texte du CMS : double-clic sans saisie sur place, menu des actions', noEdit && cmsLabels.includes('Modifier ce contenu dans le CMS'), cmsLabels.join(' | '));
    check('texte du CMS : fichier du contenu inchangé', fs.readFileSync(file, 'utf8') === before);
    await page.keyboard.press('Escape');
    // Panneau Styles : le texte est un champ CMS en lecture seule, plus un champ « Texte » libre.
    await page.mouse.click(t2.px, t2.py);
    const roField = await page.waitForSelector('.cms-fields .cms-field textarea.is-readonly', { timeout: 8000 }).then(() => true).catch(() => false);
    const freeValues = await page.$$eval('.text-fields textarea', (l) => l.map((t) => t.value.trim()));
    check('texte du CMS : champ en lecture seule dans le panneau', roField && !freeValues.includes(t2.text.trim()), freeValues.join(' | '));
    // « Modifier ce contenu dans le CMS » : la fiche du contenu, puis retour à l'éditeur.
    await page.mouse.dblclick(t2.px, t2.py);
    await page.waitForSelector('.ctx-menu');
    await page.click('.ctx-menu .menu-item:has-text("Modifier ce contenu dans le CMS")');
    const openedCms = await page.waitForSelector(`.cms-item[data-entry^="${t2.slot.binding.source.file}"]`, { timeout: 15000 }).then(() => true).catch(() => false);
    check('texte du CMS : contenu ouvert dans le CMS', openedCms);
    await page.click('.view-tab[data-view="view-editor"]');
    f = await waitFrame(() => document.readyState === 'complete' && !!document.querySelector('[data-rv]'), 'retour à l\'éditeur');

    // Modification hors de Revel (comme un enregistrement de Pages CMS) : page rechargée.
    await page.waitForTimeout(2600);
    fs.writeFileSync(file, before.replace(t2.text.trim(), 'Modifié dehors'));
    f = await waitFrame(() => document.body.textContent.includes('Modifié dehors'), 'relecture du fichier');
    check('textes : fichier modifié hors de Revel, page relue', true);
    fs.writeFileSync(file, before);
    f = await waitFrame(() => !document.body.textContent.includes('Modifié dehors'), 'relecture après remise en état');
  }
  if (t2Away) {
    await page.click('.dock-tab[data-panel="pages"]');
    await page.click('.pages .page-row[data-url="/"]');
    f = await waitFrame(() => location.pathname === '/' && !!window.__revelSlot, 'retour à l\'accueil (textes)');
  }
  // Échap : abandon sans modification.
  const t3 = await slotPoint("s.slot === 'text'");
  if (t3) {
    await page.mouse.dblclick(t3.px, t3.py);
    f = await waitFrame(() => !!document.querySelector('[data-rv-edit]'), 'mode édition (Échap)');
    await page.keyboard.type('xyz');
    await page.keyboard.press('Escape');
    f = await waitFrame(() => !document.querySelector('[data-rv-edit]'), 'abandon');
    check('textes : Échap abandonne la saisie', !(await f.evaluate(() => document.body.textContent.includes('xyz'))));
  }
  check('textes : document identique', JSON.stringify((await invoke('edit_open')).site) === JSON.stringify(base27.site));

  // ------------------------------------------------------------------ CMS : contenus modifiés (3.1)
  if (siteDir) {
    // Dossier de la collection des œuvres (Eyecandy) ou des projets (site importé).
    const colsCms = (await invoke('edit_open')).site.collections;
    const dir = path.join(siteDir, (colsCms.find((c) => c.id === 'pieces') || colsCms.find((c) => c.id === 'projets')).folder);
    const listing = () => fs.readdirSync(dir).sort().join(',');
    const list0 = listing();
    const until = async (pred, what) => {
      for (let i = 0; i < 60; i++) { if (pred()) return true; await page.waitForTimeout(100); }
      if (shots) await page.screenshot({ path: `${shots}/cms-echec.png` });
      const notice = await page.$eval('.notice', (n) => n.textContent).catch(() => '');
      throw new Error('CMS : ' + what + (notice ? ` (${notice})` : ''));
    };
    await page.click('.view-tab[data-view="view-cms"]');
    await page.click('.cms-col[data-collection="pieces"]');
    await page.waitForSelector('.cms-table tbody tr[data-entry]');
    const first = await page.$eval('.cms-table tbody tr[data-entry]', (r) => r.dataset.entry);
    const file = path.join(dir, first + '.md');
    const original = fs.readFileSync(file, 'utf8');
    await page.click(`.cms-table tbody tr[data-entry="${first}"]`);
    const row = (name) => `.cms-item-body > [data-field="${name}"]`;
    await page.waitForSelector(row('title') + ' input');
    await page.fill(row('title') + ' input', 'Titre essai CMS');
    await page.keyboard.press('Tab');
    await until(() => fs.readFileSync(file, 'utf8').includes('Titre essai CMS'), 'titre écrit');
    const changed = fs.readFileSync(file, 'utf8').split('\n').filter((l, i) => l !== original.split('\n')[i]);
    check('CMS : champ modifié, seule sa ligne change dans le fichier', changed.length === 1 && changed[0].startsWith('title:'), changed.join(' | '));
    // Texte du contenu (texte riche écrit en Markdown) : saisi, puis mis en gras.
    const body = '.cms-item [data-field="--body"] .rt-body';
    // Texte remplacé en entier (Eyecandy : chaque œuvre a déjà un texte).
    await page.click(body);
    await page.keyboard.press('Control+a');
    await page.keyboard.type('Texte essai CMS');
    await page.click('.cms-item-head h2');
    // Écrit dans le format du texte d'origine : Markdown, ou HTML (Eyecandy).
    await until(() => /---\n+(Texte essai CMS|<p>Texte essai CMS<\/p>)\n$/.test(fs.readFileSync(file, 'utf8')), 'texte écrit');
    await page.click(body);
    await page.keyboard.press('Control+a');
    await page.click('.cms-item [data-field="--body"] .rt-btn[title^="Gras"]');
    await page.click('.cms-item-head h2');
    await until(() => /---\n+(\*\*Texte essai CMS\*\*|<p><(strong|b)>Texte essai CMS<\/(strong|b)><\/p>)\n$/.test(fs.readFileSync(file, 'utf8')), 'gras');
    check('CMS : texte riche saisi et mis en gras, écrit dans son format (Markdown ou HTML)', true);
    let cmsSteps = 4;
    // Champ HTML importé (texte riche écrit en HTML, bloc littéral gardé).
    if (await page.$('.cms-item [data-field="intro"] .rt-body')) {
      await page.click('.cms-item [data-field="intro"] .rt-body');
      await page.keyboard.press('Control+End');
      await page.keyboard.type(' Ajout essai.');
      await page.click('.cms-item-head h2');
      await until(() => /intro: \|-\n[^]*Ajout essai\.<\/p>/.test(fs.readFileSync(file, 'utf8')), 'champ HTML');
      check('CMS : champ HTML modifié au texte riche, bloc littéral gardé', true);
    } else {
      cmsSteps = 3;
      skip('CMS : champ HTML modifié au texte riche', 'aucun champ HTML importé');
    }
    if (shots) await page.screenshot({ path: `${shots}/cms-fiche.png` });
    for (let i = 0; i < cmsSteps + 2 && fs.readFileSync(file, 'utf8') !== original; i++) {
      await page.click('.cms-head .icon-btn[title^="Annuler"]');
      await page.waitForTimeout(300);
    }
    await until(() => fs.readFileSync(file, 'utf8') === original, 'annulation');
    check('CMS : annulé, fichier identique octet pour octet', true);
    // Blocs (3.7) : une carte par bloc (type, champs), ordre changé, bloc ajouté, annulés.
    const blocksRow = row('blocks');
    if (!(await page.$(`${blocksRow} .cms-repeat-item`))) {
      skip('CMS : blocs en cartes, ordre changé, bloc ajouté, annulés', 'aucun champ de blocs');
    } else {
    await page.waitForSelector(`${blocksRow} .cms-repeat-item`);
    const types = () => (fs.readFileSync(file, 'utf8').match(/^- type: \w+/gm) || []).map((l) => l.slice(8));
    const types0 = types();
    const cards = await page.$$eval(`${blocksRow} .cms-repeat-title`, (t) => t.map((x) => x.textContent));
    // Descendu par la poignée (D-200), au clavier.
    await page.focus(`${blocksRow} .cms-repeat-item[data-index="0"] .cms-repeat-head .sort-grip`);
    await page.keyboard.press('ArrowDown');
    await until(() => types()[0] === types0[1] && types()[1] === types0[0], 'bloc descendu');
    await page.click(`${blocksRow} .cms-repeat-add`);
    await page.click('.ctx-menu .menu-item:has-text("Texte")');
    await until(() => types().length === types0.length + 1 && types().at(-1) === 'text', 'bloc ajouté');
    // Carte repliée : une ligne (titre et résumé), champs cachés ; dépliée de nouveau.
    await page.click(`${blocksRow} .cms-repeat-item[data-index="0"] .cms-repeat-toggle`);
    const foldedOk = await page.$eval(`${blocksRow} .cms-repeat-item[data-index="0"]`, (c) => c.classList.contains('is-folded')
      && c.querySelector('.cms-repeat-body').hidden && !!c.querySelector('.cms-repeat-summary'));
    await page.click(`${blocksRow} .cms-repeat-item[data-index="0"] .cms-repeat-toggle`);
    check('CMS : bloc replié sur une ligne (résumé), déplié', foldedOk);
    check('CMS : blocs en cartes (type et champs), ordre changé, bloc ajouté',
      cards.length === types0.length && cards[0] === 'Citation', `${cards.length} blocs : ${cards.slice(0, 3).join(', ')}`);
    for (let i = 0; i < 2; i++) {
      await page.click('.cms-head .icon-btn[title^="Annuler"]');
      await page.waitForTimeout(300);
    }
    await until(() => fs.readFileSync(file, 'utf8') === original, 'annulation des blocs');
    check('CMS : blocs annulés, fichier identique', true);
    }

    // ---------------------------------------------------------------- Schéma de Pages CMS (3.3)
    // Schéma `.pages.yml` des sites importés de Pages CMS ; Eyecandy n'en a pas.
    const hasSchema = fs.existsSync(path.join(siteDir, '.pages.yml'));
    if (!hasSchema) {
      skip('CMS : schéma de Pages CMS (colonnes, tri, champ obligatoire, motif, date, références, objets)', 'pas de .pages.yml');
    } else if (fs.readFileSync(path.join(siteDir, '.pages.yml'), 'utf8').includes('name: pieces')) {
      // Schéma d'Eyecandy : nom et colonnes, titre obligatoire, motif de la teinte, liste de choix.
      const heads = await page.$$eval('.cms-table thead th', (ths) => ths.map((t) => t.textContent.trim()));
      check('CMS : nom et colonnes du schéma (.pages.yml)',
        (await page.textContent('.cms-col[data-collection="pieces"] .list-label')) === 'Œuvres'
          && heads[0] === 'Titre' && heads[1] === 'Technique' && heads[2] === 'Année', heads.join(' | '));
      check('CMS : champ obligatoire marqué', !!(await page.$(row('title') + ' .cms-req')));
      const title0 = await page.inputValue(row('title') + ' input');
      await page.fill(row('title') + ' input', '');
      await page.keyboard.press('Tab');
      await page.waitForSelector(row('title') + ' .field-error');
      // Teinte : champ Couleur (D-212), saisie dans sa case de texte.
      const tintIn = row('tint') + ' input[type="text"]';
      const tint0 = await page.inputValue(tintIn);
      await page.fill(tintIn, 'Pas Valide');
      await page.keyboard.press('Tab');
      await page.waitForSelector(row('tint') + ' .field-error');
      const why = (await page.textContent(row('tint') + ' .field-error')).trim();
      await page.waitForTimeout(300);
      check('CMS : valeur obligatoire vide et motif non respecté refusés (message du schéma)', fs.readFileSync(file, 'utf8') === original && why === 'Une couleur comme #1A2B3C', why);
      await page.fill(row('title') + ' input', title0);
      await page.fill(tintIn, tint0);
      await page.keyboard.press('Tab');
      await page.waitForFunction(() => !document.querySelector('.cms-item .field-error'));
      // Liste de choix : valeurs du schéma, valeur écrite, annulée.
      const opts = await page.$$eval(row('medium') + ' select option', (o) => o.map((x) => x.value).filter(Boolean));
      const other = opts.find((v) => !new RegExp(`^medium: "?${v}"?$`, 'm').test(original));
      await page.selectOption(row('medium') + ' select', other);
      await until(() => new RegExp(`^medium: "?${other}"?$`, 'm').test(fs.readFileSync(file, 'utf8')), 'choix écrit');
      check('CMS : liste de choix (valeurs du schéma), valeur écrite', opts.join('|') === 'Rendu 3D|Shader|Particules|Objet', opts.join('|'));
      if (shots) await page.screenshot({ path: `${shots}/cms-schema.png` });
      for (let i = 0; i < 6 && fs.readFileSync(file, 'utf8') !== original; i++) {
        await page.click('.cms-head .icon-btn[title^="Annuler"]');
        await page.waitForTimeout(300);
      }
      await until(() => fs.readFileSync(file, 'utf8') === original, 'annulation (schéma)');
      check('CMS : choix annulé, fichier identique', true);
      skip('CMS : tri par date, date et heure, références, objet, champ caché', 'absents du schéma d\'Eyecandy');
    } else {
    const heads = await page.$$eval('.cms-table thead th', (ths) => ths.map((t) => t.textContent.trim()));
    check('CMS : nom, colonnes et tri du schéma (.pages.yml)',
      (await page.textContent('.cms-col[data-collection="pieces"] .list-label')) === 'Projets'
        && heads[0] === 'Titre' && heads[1] === 'Client' && heads[2] === 'Date↓' && heads[3] === 'Publié', heads.join(' | '));
    const newest = fs.readdirSync(dir).filter((f) => f.endsWith('.md'))
      .map((f) => [f.slice(0, -3), (fs.readFileSync(path.join(dir, f), 'utf8').match(/^date: '?([^'\n]+)/m) || [])[1] || ''])
      .sort((a, b) => b[1].localeCompare(a[1]))[0][0];
    check('CMS : tri par date décroissante', first === newest, `${first} / ${newest}`);
    // Champ obligatoire vidé, adresse hors motif : refusés, rien n'est écrit.
    check('CMS : champ obligatoire marqué', !!(await page.$(row('title') + ' .cms-req')));
    const title0 = await page.inputValue(row('title') + ' input');
    await page.fill(row('title') + ' input', '');
    await page.keyboard.press('Tab');
    await page.waitForSelector(row('title') + ' .field-error');
    const slug0 = await page.inputValue(row('slug') + ' input');
    await page.fill(row('slug') + ' input', 'Pas Valide');
    await page.keyboard.press('Tab');
    await page.waitForSelector(row('slug') + ' .field-error');
    await page.waitForTimeout(300);
    check('CMS : valeur obligatoire vide et motif non respecté refusés', fs.readFileSync(file, 'utf8') === original);
    await page.fill(row('title') + ' input', title0);
    await page.fill(row('slug') + ' input', slug0);
    await page.keyboard.press('Tab');
    await page.waitForFunction(() => !document.querySelector('.cms-item .field-error'));
    // Date avec heure, écrite au format du schéma.
    const dateIn = row('date') + ' input';
    const d0 = await page.inputValue(dateIn);
    check('CMS : date et heure lues au format du schéma', (await page.getAttribute(dateIn, 'type')) === 'datetime-local' && /^\d{4}-\d\d-\d\dT\d\d:\d\d$/.test(d0), d0);
    await page.fill(dateIn, '2026-03-20T08:15');
    await page.click('.cms-item-head h2');
    await until(() => /^date: '?2026-03-20T08:15:00'?$/m.test(fs.readFileSync(file, 'utf8')), 'date écrite');
    check('CMS : date écrite au format du schéma', true);
    // Références : libellés des contenus liés, ajout depuis la liste.
    const refs = await page.$$eval(row('expertises') + ' .chip--tag', (cs) => cs.map((c) => c.textContent.trim()));
    const refValues = await page.$$eval(row('expertises') + ' .chip--tag', (cs) => cs.map((c) => c.dataset.value));
    check('CMS : références affichées par leur titre', refs.length > 0 && refs.every((r, i) => r !== refValues[i]), refs.join(', '));
    const option = await page.$eval(row('expertises') + ' .tags-pick option:nth-child(2)', (o) => o.value);
    await page.selectOption(row('expertises') + ' .tags-pick', option);
    await until(() => fs.readFileSync(file, 'utf8').includes('- ' + option + '\n'), 'référence ajoutée');
    check('CMS : référence ajoutée', true);
    check('CMS : objet (référencement) en sous-fiche, blocs en cartes, champ caché replié',
      !!(await page.$('.cms-item-body > .cms-object[data-field="seo"] legend'))
        && !!(await page.$(row('blocks') + ' .cms-repeat-item'))
        && !!(await page.$('.cms-more [data-field="wp_id"]')));
    if (shots) await page.screenshot({ path: `${shots}/cms-schema.png` });
    for (let i = 0; i < 2; i++) {
      await page.click('.cms-head .icon-btn[title^="Annuler"]');
      await page.waitForTimeout(300);
    }
    await until(() => fs.readFileSync(file, 'utf8') === original, 'annulation (schéma)');
    check('CMS : date et référence annulées, fichier identique', true);
    }
    // Nouveau contenu, puis supprimé ; annulé : dossier identique.
    await page.click('.cms-new');
    await page.fill('.dialog input', 'Essai Revel');
    await page.press('.dialog input', 'Enter');
    const created = path.join(dir, 'essai-revel.md');
    await until(() => fs.existsSync(created), 'contenu créé');
    await page.waitForSelector('.cms-item[data-entry="essai-revel"]');
    // Schéma des projets (site importé) : adresse, publié, date du jour ; d'Eyecandy : adresse.
    const projSchema = hasSchema && fs.readFileSync(path.join(siteDir, '.pages.yml'), 'utf8').includes('name: projets');
    check(projSchema ? 'CMS : nouveau contenu créé et ouvert, valeurs du schéma (adresse, publié, date du jour)' : 'CMS : nouveau contenu créé et ouvert, valeurs du schéma (adresse)',
      (projSchema ? /^---\ntitle: Essai Revel\nslug: essai-revel\npublished: true\ndate: '?\d{4}-\d\d-\d\dT\d\d:\d\d:\d\d'?\n/ : /^---\ntitle: Essai Revel\nslug: essai-revel\n/).test(fs.readFileSync(created, 'utf8')),
      fs.readFileSync(created, 'utf8').split('\n').slice(0, 5).join(' | '));
    await page.click('.cms-item-foot [data-action="delete"]');
    await page.click('.dialog .btn--danger');
    await until(() => !fs.existsSync(created), 'contenu supprimé');
    check('CMS : contenu supprimé', true);
    await page.keyboard.press('Control+z');
    await until(() => fs.existsSync(created), 'suppression annulée (Ctrl+Z)');
    await page.keyboard.press('Control+z');
    await until(() => !fs.existsSync(created) && listing() === list0, 'création annulée');
    check('CMS : Ctrl+Z rétablit puis retire le contenu, dossier identique', true);

    // ---------------------------------------------------------------- Flux relié à la collection (D-167)
    {
      const http = await import('node:http');
      const rss = `<?xml version="1.0" encoding="UTF-8"?><rss version="2.0" xmlns:content="http://purl.org/rss/1.0/modules/content/"><channel><title>Studio Nord</title><link>https://nord.example/</link><description>Projets</description>
<item><title>Maison du lac</title><link>https://nord.example/projets/lac/</link><guid>nord-1</guid><pubDate>Tue, 03 Nov 2026 09:30:00 +0100</pubDate><category>Architecture</category><description>Une maison ouverte sur le lac.</description><content:encoded><![CDATA[<p>Texte complet.</p>]]></content:encoded><enclosure url="https://nord.example/lac.jpg" type="image/jpeg" length="1"/></item>
<item><title>Atelier bois</title><link>https://nord.example/projets/atelier/</link><guid>nord-2</guid><pubDate>Mon, 02 Nov 2026 08:00:00 +0100</pubDate><description>Charpente apparente.</description></item>
</channel></rss>`;
      const server = http.createServer((req, res) => { res.writeHead(200, { 'content-type': 'application/rss+xml' }); res.end(rss); });
      await new Promise((r) => server.listen(0, '127.0.0.1', r));
      const feedUrl = `http://127.0.0.1:${server.address().port}/feed.xml`;
      await page.click('.cms-feed-btn');
      await page.fill('[data-role="feed-source"]', 'Nord');
      // Adresse sans `https://` (donnée par Webflow) : complétée (D-179).
      await page.fill('[data-role="feed-url"]', 'nord.invalid/feed.xml');
      await page.click('[data-action="feed-sync"]');
      const completed = await page.waitForFunction(() => document.querySelector('[data-role="feed-url"]')?.value === 'https://nord.invalid/feed.xml', null, { timeout: 8000 }).then(() => true).catch(() => false);
      await page.waitForFunction(() => !document.querySelector('[data-action="feed-sync"]')?.disabled, null, { timeout: 30000 }).catch(() => {});
      check('CMS : adresse de flux sans https:// complétée', completed, await page.inputValue('[data-role="feed-url"]'));
      await page.fill('[data-role="feed-url"]', feedUrl);
      await page.click('[data-action="feed-sync"]');
      const lac = path.join(dir, 'maison-du-lac.md');
      await until(() => fs.existsSync(lac) && fs.existsSync(path.join(dir, 'atelier-bois.md')), 'contenus repris du flux');
      await page.waitForSelector('[data-role="feed-report"]');
      const lacText = fs.readFileSync(lac, 'utf8');
      check('CMS : flux RSS relié, articles repris en contenus (titre, date, image, catégories, adresse d\'origine, texte)',
        /title: Maison du lac/.test(lacText) && /date: '?2026-11-03'?/.test(lacText) && /image: https:\/\/nord\.example\/lac\.jpg/.test(lacText)
          && /tags:\n\s+- Architecture/.test(lacText) && /guid: nord-1/.test(lacText) && /source: Nord/.test(lacText) && /<p>Texte complet\.<\/p>/.test(lacText)
          && (await page.$eval('.cms-feed-btn', (b) => b.classList.contains('is-on'))),
        lacText.split('\n').slice(0, 12).join(' | '));
      if (shots) {
        for (const t of ['dark', 'light']) {
          await page.evaluate((v) => document.documentElement.setAttribute('data-theme', v), t);
          await page.waitForTimeout(300);
          await page.screenshot({ path: `${shots}/cms-flux-${t}.png` });
        }
        await page.evaluate(() => document.documentElement.setAttribute('data-theme', 'dark'));
      }
      // Nouvelle reprise : rien d'ajouté, contenus identiques.
      const before = fs.readFileSync(lac, 'utf8');
      await page.click('[data-action="feed-sync"]');
      await page.waitForFunction(() => /0 ajoutés/.test(document.querySelector('[data-role="feed-report"]')?.textContent || ''), null, { timeout: 15000 });
      check('CMS : nouvelle reprise du flux sans doublon', fs.readFileSync(lac, 'utf8') === before && fs.readdirSync(dir).length === list0.split(',').length + 2);
      await page.keyboard.press('Escape');
      for (let i = 0; i < 4; i++) {
        await page.keyboard.press('Control+z');
        await page.waitForTimeout(400);
      }
      await until(() => listing() === list0, 'reprise annulée');
      await page.waitForFunction(() => !document.querySelector('.cms-feed-btn')?.classList.contains('is-on'), null, { timeout: 8000 }).catch(() => {});
      check('CMS : reprise du flux annulée (Ctrl+Z), dossier identique, bouton « Flux » éteint', !(await page.$eval('.cms-feed-btn', (b) => b.classList.contains('is-on')).catch(() => true)));
      server.close();
    }

    // ---------------------------------------------------------------- Champs de la collection (3.3)
    const cfgPath = path.join(siteDir, '.pages.yml');
    const cfg0 = fs.readFileSync(cfgPath, 'utf8');
    const cfg = () => fs.readFileSync(cfgPath, 'utf8');
    const lineDiff = (a, b) => { const x = a.split('\n'), y = b.split('\n'); return y.filter((l, i) => l !== x[i]); };
    // Champ essayé : « Client » des projets (site importé) ou « Teinte » des œuvres (Eyecandy),
    // écrit en bloc dans .pages.yml ; le champ qui le précède.
    const projets = cfg0.includes('name: projets');
    const FLD = projets ? 'client' : 'tint';
    const FLABEL = projets ? 'Client (marque)' : 'Teinte (couleur)';
    await page.click('.cms-fields-btn');
    await page.waitForSelector(`.schema-row[data-field="${FLD}"]`);
    const rows0 = await page.$$eval('.schema-row', (rs) => rs.map((r) => r.dataset.field));
    // 17 champs, puis le texte du contenu en ligne fixe (audit M10, D-204).
    check('champs : liste du schéma, texte du contenu en dernier', rows0.length === (projets ? 18 : 13) && rows0[0] === 'title' && /^(--)?body$/.test(rows0[rows0.length - 1]), rows0.join(','));
    const FPREV = rows0[rows0.indexOf(FLD) - 1];
    await page.click(`.schema-row[data-field="${FLD}"]`);
    await page.waitForSelector(`.schema-item[data-field="${FLD}"]`);
    await page.fill('.schema-item [data-setting="label"] input', FLABEL);
    await page.keyboard.press('Tab');
    await until(() => new RegExp(`label: "?${FLABEL.replace(/[()]/g, '\\$&')}"?\n`).test(cfg()), 'libellé écrit');
    check('champs : libellé modifié, seule sa ligne change dans .pages.yml', lineDiff(cfg0, cfg()).length === 1, lineDiff(cfg0, cfg()).join(' | '));
    await page.click('.schema-item [data-setting="required"] .switch');
    // Bloc du champ (jusqu'au champ suivant) : `required: true` ajouté.
    const fieldBlock = () => { const t = cfg(); const i = t.indexOf(`- name: ${FLD}\n`); const j = t.indexOf('\n      - ', i + 1); return i < 0 ? '' : t.slice(i, j < 0 ? undefined : j); };
    await until(() => /\n {8}required: true(\n|$)/.test(fieldBlock()), 'obligatoire');
    check('champs : rendu obligatoire', true);
    // Ordre : flèche, puis glisser la poignée au-dessus du premier champ.
    await page.click('.schema-item .icon-btn[title="Monter"]');
    await until(() => cfg().indexOf(`name: ${FLD}\n`) < cfg().search(new RegExp(`name: ${FPREV}[,\\n]`)), 'monté');
    const uiOrder = () => page.$$eval('.schema-row', (rs) => rs.map((r) => r.dataset.field).join(','));
    await page.waitForFunction(([k, at]) => [...document.querySelectorAll('.schema-row')].map((r) => r.dataset.field).indexOf(k) === at, [FLD, rows0.indexOf(FLD) - 1]);
    const grip = await page.$(`.schema-row[data-field="${FLD}"] .schema-grip`);
    const gb = await grip.boundingBox();
    const top = await (await page.$('.schema-row[data-field="title"]')).boundingBox();
    await page.mouse.move(gb.x + gb.width / 2, gb.y + gb.height / 2);
    await page.mouse.down();
    await page.mouse.move(gb.x + gb.width / 2, top.y + 10, { steps: 8 });
    await page.waitForSelector('.schema-row.is-drop-before[data-field="title"]');
    await page.mouse.up();
    await until(() => new RegExp(`fields:\\n {6}- name: ${FLD}\\n`).test(cfg()), 'glissé en tête');
    await page.waitForFunction((k) => document.querySelector('.schema-row')?.dataset.field === k, FLD);
    const rows1 = (await uiOrder()).split(',');
    check('champs : ordre changé (flèche, glisser)', rows1[0] === FLD && rows1[1] === 'title', rows1.slice(0, 3).join(','));
    // Nouveau champ (choix), un choix ajouté, puis retiré.
    await page.click('.new-field .btn');
    await page.click('.new-field-menu [data-type="select"]');
    await page.fill('.dialog input', 'Couleur dominante');
    await page.press('.dialog input', 'Enter');
    await until(() => cfg().includes('- name: couleur_dominante\n'), 'nouveau champ');
    await page.waitForSelector('.schema-item[data-field="couleur_dominante"]');
    await page.fill('.schema-item [data-setting="values"] .choice-add', 'Bleu nuit');
    await page.press('.schema-item [data-setting="values"] .choice-add', 'Enter');
    await until(() => /options:\n {10}values:\n {12}- name: bleu-nuit\n {14}label: Bleu nuit\n/.test(cfg()), 'choix ajouté');
    check('champs : nouveau champ « Choix » et sa valeur', true);
    await page.click('.schema-item .cms-item-foot .btn--danger-ghost');
    await page.click('.dialog .btn--danger');
    await until(() => !cfg().includes('couleur_dominante'), 'champ retiré');
    // Collection relue (en-tête redessiné) avant d'ouvrir le menu « Nouveau champ ».
    await page.waitForFunction(() => !document.querySelector('.schema-row[data-field="couleur_dominante"]'));
    check('champs : champ retiré', true);
    // Groupe de champs (3.7) : créé avec un premier champ, un champ ajouté, puis retiré.
    await page.click('.new-field .btn');
    // Groupe : sous « Avancé » du menu.
    if (!(await page.isVisible('.new-field-menu [data-type="object"]'))) await page.click('.new-field-menu .menu-item:has-text("Avancé")');
    await page.click('.new-field-menu [data-type="object"]');
    await page.fill('.dialog input', 'Galerie');
    await page.press('.dialog input', 'Enter');
    await until(() => /- name: galerie\n {8}label: Galerie\n {8}type: object\n {8}fields:\n {10}- name: texte\n/.test(cfg()), 'groupe créé');
    await page.waitForSelector('.schema-item [data-setting="fields"] .schema-sub-add');
    await page.click('.schema-item [data-setting="fields"] .schema-sub-add');
    await page.fill('.dialog input', 'Légende');
    await page.press('.dialog input', 'Enter');
    await until(() => /- name: legende\n {12}label: Légende\n {12}type: string\n/.test(cfg()), 'champ du groupe ajouté');
    check('champs : groupe de champs créé, champ du groupe ajouté', true);
    await page.click('.schema-item .cms-item-foot .btn--danger-ghost');
    await page.click('.dialog .btn--danger');
    await until(() => !cfg().includes('galerie'), 'groupe retiré');
    if (shots) await page.screenshot({ path: `${shots}/cms-champs.png` });
    // Fiche d'un contenu : le nouveau libellé et l'ordre du schéma.
    await page.click('.cms-fields-btn');
    await page.click(`.cms-table tbody tr[data-entry="${first}"]`);
    await page.waitForSelector(`.cms-item-body > [data-field="${FLD}"] .cms-req`);
    const formOrder = await page.$$eval('.cms-item-body > [data-field]', (fs) => fs.slice(0, 2).map((f) => f.dataset.field));
    check('champs : fiche d\'un contenu dans l\'ordre et avec les réglages du schéma', formOrder[0] === FLD, formOrder.join(','));
    await page.click('.cms-item-head h2');
    for (let i = 0; i < 10; i++) {
      await page.click('.cms-head .icon-btn[title^="Annuler"]');
      await page.waitForTimeout(250);
    }
    await until(() => cfg() === cfg0, 'annulation du schéma');
    check('champs : tout annulé, .pages.yml identique octet pour octet', true);

    // ---------------------------------------------------------------- Nouvelle collection (3.3)
    const doc0 = fs.readFileSync(path.join(siteDir, 'site.revel.json'), 'utf8');
    await page.click('.cms-col-new');
    await page.fill('.dialog input', 'Offres de stage');
    await page.press('.dialog input', 'Enter');
    // Dossier des contenus à côté de ceux du site : `src/content/…` (importé) ou `content/…`.
    await until(() => /- name: offres_de_stage\n {4}label: Offres de stage\n {4}type: collection\n {4}path: (src\/)?content\/offres-de-stage\n/.test(cfg()), 'collection décrite');
    await page.waitForSelector('.cms-col.is-on[data-collection="offres_de_stage"]');
    await page.waitForSelector('.schema-row[data-field="slug"]');
    await until(() => fs.readFileSync(path.join(siteDir, 'site.revel.json'), 'utf8').includes('"path": "/offres-de-stage/{{ slug }}/"'), 'pages de la collection');
    check('collection : créée avec ses pages (site, .pages.yml, modèle), ouverte dans « Champs »', fs.readFileSync(path.join(siteDir, 'site.revel.json'), 'utf8').includes('"modele-offres-de-stage"'));
    await page.click('.cms-fields-btn');
    await page.click('.cms-new');
    await page.fill('.dialog input', 'Stage design graphique');
    await page.press('.dialog input', 'Enter');
    const stage = path.join(siteDir, (/path: (src\/)?content\/offres-de-stage/.exec(cfg())?.[1] || ''), 'content/offres-de-stage/stage-design-graphique.md');
    await until(() => fs.existsSync(stage), 'premier contenu');
    check('collection : premier contenu (titre, adresse)', fs.readFileSync(stage, 'utf8') === '---\ntitle: Stage design graphique\nslug: stage-design-graphique\n---\n', fs.readFileSync(stage, 'utf8').replace(/\n/g, ' | '));
    if (shots) await page.screenshot({ path: `${shots}/cms-collection.png` });
    await page.click('.cms-item-head h2');
    for (let i = 0; i < 2; i++) {
      await page.click('.cms-head .icon-btn[title^="Annuler"]');
      await page.waitForTimeout(300);
    }
    await until(() => cfg() === cfg0 && fs.readFileSync(path.join(siteDir, 'site.revel.json'), 'utf8') === doc0 && !fs.existsSync(path.dirname(stage)), 'collection annulée');
    check('collection : annulée, fichiers identiques', true);

    // ---------------------------------------------------------------- Réglages du site (3.9)
    {
      const docS = () => fs.readFileSync(path.join(siteDir, 'site.revel.json'), 'utf8');
      const doc9 = docS();
      await page.click('.view-tab[data-view="view-settings"]');
      await page.click('.settings-nav-item[data-section="settings-general"]');
      await page.waitForSelector('#site-name');
      await page.waitForFunction(() => document.querySelector('#site-name').value !== '');
      const oldName = await page.inputValue('#site-name');
      await page.fill('#site-name', oldName + ' essai');
      await page.press('#site-name', 'Tab');
      await until(() => JSON.parse(docS()).name === oldName + ' essai', 'nom du site');
      await page.waitForFunction((n) => document.querySelector('.site-menu-name')?.textContent === n, oldName + ' essai');
      await page.fill('#site-url', 'pas une adresse');
      await page.press('#site-url', 'Tab');
      await page.waitForSelector('.notice--error');
      const refused = (await page.textContent('.notice--error')).trim();
      check('réglages du site : nom modifié (barre supérieure), adresse invalide refusée', JSON.parse(docS()).base_url !== 'pas une adresse', refused);
      await page.click('.notice--error .icon-btn');
      // Code personnalisé du site.
      // Code personnalisé : partie de Général (D-210).
      await page.click('.settings-nav-item[data-section="settings-general"]');
      await page.click('.settings-nav-part[data-part="code"]');
      await page.waitForSelector('.code-input');
      await page.fill('.code-field >> nth=0 >> textarea', '<meta name="essai-e2e" content="1">');
      await page.locator('.code-field >> nth=0 >> textarea').blur();
      await until(() => JSON.parse(docS()).settings?.code?.head === '<meta name="essai-e2e" content="1">', 'code ajouté');
      check('réglages du site : code personnalisé (en-tête) enregistré', true);
      if (shots) await page.screenshot({ path: `${shots}/code-personnalise.png` });
      // Polices : fichier importé (graisse et style lus dans le nom), puis retiré.
      // Polices : partie de Styles (D-207).
      await page.click('.settings-nav-item[data-section="settings-styles"]');
      await page.click('.settings-nav-part[data-part="fonts"]');
      await page.waitForSelector('.settings-sub[data-sub="fonts"] .font-list');
      const [chooser] = await Promise.all([page.waitForEvent('filechooser'), page.click('.fonts-page .page-head .btn:not(.btn--primary)')]);
      await chooser.setFiles({ name: 'EssaiSans-BoldItalic.woff2', mimeType: 'font/woff2', buffer: Buffer.from('wOF2essai-e2e') });
      await page.waitForSelector('.fonts-dialog .fi-row');
      const fam = await page.inputValue('.fonts-dialog .field input');
      const w = await page.$eval('.fonts-dialog .fi-row select', (s) => s.value);
      const it = await page.$eval('.fonts-dialog .fi-row input[type="checkbox"]', (c) => c.checked);
      check('polices : famille, graisse et italique lus dans le nom du fichier', fam === 'Essai Sans' && w === '700' && it, `${fam} ${w} ${it}`);
      if (shots) await page.screenshot({ path: `${shots}/polices-import.png` });
      await page.click('.fonts-dialog button[type="submit"]');
      await page.waitForSelector('.font-row[data-family="Essai Sans"]');
      const fontDir = path.join(siteMedia, 'fonts/essai-sans');
      check('polices : fichier copié dans le site, règle @font-face ajoutée', fs.existsSync(path.join(fontDir, 'essaisans-bolditalic.woff2'))
        && docS().includes('font-family: \\"Essai Sans\\"'), (await page.textContent('.font-row[data-family="Essai Sans"]')).trim());
      if (shots) await page.screenshot({ path: `${shots}/polices.png` });
      await page.click('.font-row[data-family="Essai Sans"] .icon-btn');
      await page.click('.dialog .btn--danger');
      await page.waitForSelector('.font-row[data-family="Essai Sans"]', { state: 'detached' });
      check('polices : retirée (fichier rangé dans .revel)', !fs.existsSync(fontDir));
      // Tout annuler : document et fichiers identiques.
      await page.click('.view-tab[data-view="view-editor"]');
      for (let i = 0; i < 6 && (docS() !== doc9 || fs.existsSync(fontDir)); i++) {
        await page.click('.editor-toolbar .btn-undo');
        await page.waitForTimeout(400);
      }
      await until(() => docS() === doc9 && !fs.existsSync(fontDir), 'réglages annulés');
      check('réglages du site : tout annulé (document, polices)', true);
    }

    // ---------------------------------------------------------------- Versions (3.10)
    {
      const docV = () => fs.readFileSync(path.join(siteDir, 'site.revel.json'), 'utf8');
      const docv0 = docV();
      await page.click('.view-tab[data-view="view-settings"]');
      await page.click('.settings-nav-item[data-section="settings-versions"]');
      await page.waitForSelector('.versions-empty .btn, .ver-item');
      if (await page.$('.versions-empty .btn')) {
        await page.click('.versions-empty .btn');
        await page.waitForSelector('.ver-item', { timeout: 120000 });
      }
      check('versions : activées (dépôt du site, première version)', fs.existsSync(path.join(siteDir, '.git'))
        && fs.readFileSync(path.join(siteDir, '.gitignore'), 'utf8').includes('.revel/'));
      // Changement : code personnalisé ajouté, comparé à la dernière version.
      // Code personnalisé : partie de Général (D-210).
      await page.click('.settings-nav-item[data-section="settings-general"]');
      await page.click('.settings-nav-part[data-part="code"]');
      await page.waitForSelector('.code-input');
      await page.fill('.code-field >> nth=0 >> textarea', '<meta name="version-e2e">');
      await page.locator('.code-field >> nth=0 >> textarea').blur();
      await until(() => docV().includes('version-e2e'), 'changement enregistré');
      await page.click('.settings-nav-item[data-section="settings-versions"]');
      await page.waitForSelector('.ver-item--current');
      await page.click('.ver-item--current');
      // Changements en clair (D-209), le détail ligne à ligne sous « Détails techniques ».
      await page.waitForSelector('.ver-sum[data-role="version-summary"] .ver-sum-item');
      const sumItems = await page.$$eval('.ver-sum-item', (l) => l.map((x) => x.textContent.trim()));
      check('versions : changements en cours dits en clair (partie du site touchée)', sumItems.some((t) => /Réglages/.test(t)), sumItems.join(' | '));
      await page.waitForSelector('.ver-tech-toggle');
      if (!(await page.$('.ver-tech.is-open'))) await page.click('.ver-tech-toggle');
      await page.waitForSelector('.diff tr.is-add');
      const added = await page.$$eval('.diff tr.is-add .diff-text', (l) => l.map((x) => x.textContent).join(' '));
      check('versions : changements en cours comparés ligne à ligne', added.includes('version-e2e'), added.slice(0, 80));
      if (shots) await page.screenshot({ path: `${shots}/versions.png` });
      await page.click('.versions-save');
      await page.fill('.dialog input', 'Essai e2e');
      await page.click('.dialog button[type="submit"]');
      await page.waitForFunction(() => document.querySelector('.ver-item:not(.ver-item--current) .ver-msg')?.textContent === 'Essai e2e', null, { timeout: 60000 });
      check('versions : version enregistrée (plus de changement en cours)', !(await page.$('.ver-item--current')));
      // Restauration de la version précédente : document revenu à l'identique.
      await page.click('.ver-item:not(.ver-item--current) >> nth=1');
      await page.waitForSelector('.ver-detail-head .btn--danger-ghost');
      await page.click('.ver-detail-head .btn--danger-ghost');
      await page.click('.dialog .btn--danger');
      await until(() => docV() === docv0, 'version restaurée');
      await page.waitForFunction(() => /Restauration/.test(document.querySelector('.ver-item:not(.ver-item--current) .ver-msg')?.textContent || ''), null, { timeout: 60000 });
      check('versions : version précédente restaurée (document identique, nouvelle version)', true,
        (await page.textContent('.ver-item:not(.ver-item--current) .ver-msg')).trim());

      // Travail à plusieurs (D-89) : dossier partagé (dépôt central créé, premier envoi), équipier
      // qui modifie d'autres endroits (fusion sans rien demander) et un même endroit (choisi).
      {
        const shared = fs.mkdtempSync(path.join(os.tmpdir(), 'revel-partage-'));
        const mate = fs.mkdtempSync(path.join(os.tmpdir(), 'revel-equipier-'));
        const central = path.join(shared, path.basename(siteDir) + '.git');
        const git = (args, cwd) => execFileSync('git', ['-c', 'user.name=Bruno', '-c', 'user.email=bruno@exemple.invalid', ...args], { cwd, encoding: 'utf8' }).trim();
        const head = (dir) => { try { return git(['--git-dir', dir, 'rev-parse', 'HEAD']); } catch (_) { return ''; } };
        const edit = (dir, f) => {
          const p = path.join(dir, 'site.revel.json');
          const d = JSON.parse(fs.readFileSync(p, 'utf8'));
          f(Object.fromEntries(d.pages.map((x) => [x.id, x.props])));
          fs.writeFileSync(p, JSON.stringify(d, null, 2) + '\n');
        };
        // Synchronisation automatique (D-108) arrêtée pendant la synchronisation à la main.
        // Sauvegarde (D-172) : « Local » ou « Dépôt en ligne » ; plus de dossier partagé proposé.
        // Dépôt choisi : première synchronisation lancée d'elle-même (fichiers envoyés). Ici, un
        // dépôt nu local tient lieu de dépôt en ligne.
        const modes = await page.$$eval('.versions-mode button', (l) => l.map((b) => b.dataset.mode).join(','));
        execFileSync('git', ['init', '-q', '--bare', central]);
        await page.click('.versions-mode button[data-mode="online"]');
        await page.waitForSelector('.team-dialog .team-url');
        const compare = await page.$('.team-compare');
        const disabled = await page.$eval('.team-on', (b) => b.disabled);
        await page.fill('.team-url', central);
        if (shots) await page.locator('.team-dialog').screenshot({ path: `${shots}/versions-plusieurs.png` });
        await page.click('.team-on');
        await page.waitForSelector('.versions-mode button.is-on:not([data-mode="solo"])', { timeout: 60000 });
        // Dépôt nu créé à la main : sa branche par défaut peut différer de celle du site ; elle
        // suit la branche reçue (comme un dépôt GitHub neuf).
        // Premier envoi : tous les fichiers du site (médias compris), jusqu'à deux minutes.
        {
          const sent = () => {
            const ref = git(['--git-dir', central, 'for-each-ref', '--count=1', '--format=%(refname)', 'refs/heads']);
            if (!ref) return false;
            git(['--git-dir', central, 'symbolic-ref', 'HEAD', ref]);
            return head(central) !== '' && head(central) === head(path.join(siteDir, '.git'));
          };
          let ok = false;
          for (let i = 0; i < 480 && !(ok = sent()); i++) await page.waitForTimeout(250);
          if (!ok) throw new Error('CMS : premier envoi au dépôt d\'elle-même');
        }
        const shown = (await page.textContent('.versions-remote-value')).replace(/\u200e/g, '').trim();
        check('sauvegarde : Local ou dépôt en ligne, dépôt choisi puis premier envoi fait seul',
          modes === 'solo,online' && !compare && disabled && shown === central, `${modes} · ${shown}`);
        await page.waitForSelector('.versions-auto-sync');
        const autoOn = () => page.$eval('.versions-auto-sync', (i) => i.checked);
        if (await autoOn()) await page.click('.versions-auto > span:last-child');
        await page.waitForFunction(() => !document.querySelector('.versions-auto-sync').checked);
        // Équipier : copie du dépôt central, autre page et même endroit modifiés, envoi.
        git(['clone', '-q', central, mate]);
        edit(mate, (p) => { p.agence.e2eEquipe = 'Bruno'; p.index.bodyClass = 'page-home bruno'; });
        git(['commit', '-qam', 'Bruno : agence et accueil'], mate);
        git(['push', '-q', 'origin', 'HEAD'], mate);
        // Ici : contact et le même endroit de l'accueil.
        edit(siteDir, (p) => { p.contact.e2eEquipe = 'Anne'; p.index.bodyClass = 'page-home anne'; });
        await page.waitForTimeout(400);
        await page.click('.versions-sync');
        await page.waitForSelector('.versions-item', { timeout: 60000 });
        const place = (await page.textContent('.versions-item .versions-item-area')).trim();
        const ours = (await page.textContent('.versions-item .versions-pick--ours .versions-pick-value')).trim();
        const theirs = (await page.textContent('.versions-item .versions-pick--theirs .versions-pick-value')).trim();
        const waiting = await page.$eval('.versions-apply', (b) => b.disabled);
        if (shots) await page.screenshot({ path: `${shots}/versions-endroits.png` });
        await page.click('.versions-item .versions-pick--theirs');
        await page.click('.versions-apply');
        await page.waitForSelector('.versions-item', { state: 'detached', timeout: 60000 });
        await until(() => head(central) === head(path.join(siteDir, '.git')), 'choix envoyé');
        const props = Object.fromEntries(JSON.parse(docV()).pages.map((x) => [x.id, x.props]));
        check('versions : endroits différents combinés, même endroit choisi un par un puis envoyé',
          place === 'Page /' && /page-home anne/.test(ours) && /page-home bruno/.test(theirs) && waiting
            && props.agence.e2eEquipe === 'Bruno' && props.contact.e2eEquipe === 'Anne' && props.index.bodyClass === 'page-home bruno',
          `${place} · ${ours} / ${theirs} · ${JSON.stringify([props.agence.e2eEquipe, props.contact.e2eEquipe, props.index.bodyClass])}`);
        // Synchronisation automatique (D-108) : version de l'équipier reçue d'elle-même, sans créer
        // de version ; modification en cours gardée et annulable (Ctrl+Z) ; même endroit modifié
        // des deux côtés : pause, « Vérifier », endroit choisi.
        {
          const waitFor = async (pred, what, ms = 40000) => {
            for (let t = 0; t < ms; t += 200) { if (pred()) return true; await page.waitForTimeout(200); }
            if (shots) await page.screenshot({ path: `${shots}/synchronisation-echec.png` });
            throw new Error('synchronisation automatique : ' + what);
          };
          if (!(await autoOn())) await page.click('.versions-auto > span:last-child');
          await page.waitForFunction(() => document.querySelector('.versions-auto-sync').checked);
          await page.waitForSelector('.sync-btn', { timeout: 15000 });
          git(['pull', '-q', '--no-rebase', 'origin', 'HEAD'], mate);
          const local = (props) => invoke('edit_apply', { command: { cmd: 'set_page_prop', page: 'contact', key: 'e2eLocal', value: props }, coalesce: false });
          await local('Anne');
          const before = head(path.join(siteDir, '.git'));
          edit(mate, (p) => { p.agence.e2eAuto = 'Bruno'; });
          git(['commit', '-qam', 'Bruno : agence'], mate);
          git(['push', '-q', 'origin', 'HEAD'], mate);
          await waitFor(() => (JSON.parse(docV()).pages.find((x) => x.id === 'agence')?.props?.e2eAuto) === 'Bruno', 'version reçue d\'elle-même');
          const flash = await page.waitForSelector('.sync-flash', { timeout: 5000 }).then((n) => n.textContent()).catch(() => '');
          const nowHead = head(path.join(siteDir, '.git'));
          const props1 = Object.fromEntries(JSON.parse(docV()).pages.map((x) => [x.id, x.props]));
          check('synchronisation automatique : version de l\'équipier reçue, sans créer de version, modification en cours gardée',
            nowHead === head(central) && nowHead !== before && props1.contact.e2eLocal === 'Anne' && /Bruno/.test(flash),
            flash.trim());
          if (shots) await page.screenshot({ path: `${shots}/synchronisation-recue.png` });
          await invoke('edit_undo');
          const props2 = Object.fromEntries(JSON.parse(docV()).pages.map((x) => [x.id, x.props]));
          check('synchronisation automatique : Ctrl+Z annule sa propre modification, celle de l\'équipier reste',
            props2.contact.e2eLocal === undefined && props2.agence.e2eAuto === 'Bruno');
          // Même endroit des deux côtés : pause et vérification.
          git(['pull', '-q', '--no-rebase', 'origin', 'HEAD'], mate);
          await local('Anne 2');
          edit(mate, (p) => { p.contact.e2eLocal = 'Bruno 2'; });
          git(['commit', '-qam', 'Bruno : contact'], mate);
          git(['push', '-q', 'origin', 'HEAD'], mate);
          await page.waitForSelector('.sync-pop .sync-verify', { timeout: 30000 });
          const msg = (await page.textContent('.sync-pop-state')).trim();
          if (shots) await page.screenshot({ path: `${shots}/synchronisation-pause.png` });
          await page.click('.sync-pop .sync-verify');
          await page.waitForSelector('.versions-item', { timeout: 60000 });
          await page.click('.versions-item .versions-pick--theirs');
          await page.click('.versions-apply');
          await page.waitForSelector('.versions-item', { state: 'detached', timeout: 60000 });
          await waitFor(() => head(central) === head(path.join(siteDir, '.git')), 'choix envoyé');
          const props3 = Object.fromEntries(JSON.parse(docV()).pages.map((x) => [x.id, x.props]));
          const paused = await page.$('.sync-btn--paused');
          check('synchronisation automatique : même endroit des deux côtés, pause, « Vérifier », endroit choisi et envoyé',
            /2 endroits|1 endroit/.test(msg) && props3.contact.e2eLocal === 'Bruno 2' && !paused, msg);
        }
        // Retour au travail seul : dépôt commun retiré, versions gardées.
        await page.click('.versions-mode button[data-mode="solo"]');
        await page.click('.dialog .btn--danger');
        await page.waitForSelector('.versions-mode button[data-mode="solo"].is-on');
        check('versions : retour au travail seul (dépôt commun retiré)', !(await page.$('.versions-remote-value')));
        fs.writeFileSync(path.join(siteDir, 'site.revel.json'), docv0);
        await until(() => docV() === docv0, 'document d\'origine');
        fs.rmSync(shared, { recursive: true, force: true });
        fs.rmSync(mate, { recursive: true, force: true });
      }
    }

    // ---------------------------------------------------------------- Canevas, suite (3.11)
    {
      const docC = () => fs.readFileSync(path.join(siteDir, 'site.revel.json'), 'utf8');
      const doc11 = docC();
      await page.click('.view-tab[data-view="view-editor"]');
      await page.waitForSelector('iframe.canvas-frame.is-active');
      // Zoom ajusté : toute la largeur de la page visible.
      await page.selectOption('.editor-zoom select', '');
      await page.waitForTimeout(400);
      const scaleOf = () => page.evaluate(() => {
        const t = getComputedStyle(document.querySelector('iframe.canvas-frame.is-active')).transform;
        const m = /matrix\(([^,]+)/.exec(t);
        return m ? Number(m[1]) : 1;
      });
      const toPage = async (x, y) => {
        const box = await page.locator('iframe.canvas-frame.is-active').boundingBox();
        const s = await scaleOf();
        return [box.x + x * s, box.y + y * s];
      };
      const layer = (tech) => page.locator(`.layers .layer[data-tech*="${tech}"]`).first();
      const undoAll = async (target, what) => {
        for (let i = 0; i < 6 && docC() !== target; i++) {
          await page.click('.editor-toolbar .btn-undo');
          await page.waitForTimeout(400);
        }
        await until(() => docC() === target, what);
      };
      // Poignées de taille : largeur écrite dans la classe, au point de rupture affiché.
      await layer('div.intro-agency__inner').click();
      await page.waitForTimeout(600);
      // Élément montré (le canevas a pu être rechargé après la restauration des versions).
      const r = await waitFrame(() => {
        const e = document.querySelector('.intro-agency__inner');
        if (!e) return false;
        const b = e.getBoundingClientRect();
        if (b.top < 0 || b.bottom > innerHeight) e.scrollIntoView({ block: 'center' });
        return true;
      }, 'élément visible');
      await page.waitForTimeout(400);
      // Poignée en place (calque du canevas sous le point) avant d'appuyer.
      const rf = await waitFrame(() => {
        const b = document.querySelector('.intro-agency__inner')?.getBoundingClientRect();
        const el = b && document.elementFromPoint(b.right, b.top + b.height / 2);
        return !!el && el.tagName === 'REVEL-OVERLAY';
      }, 'poignée de taille affichée');
      const rect = await rf.evaluate(() => {
        const b = document.querySelector('.intro-agency__inner').getBoundingClientRect();
        return { x: b.right, y: b.top + b.height / 2, w: b.width };
      });
      const [hx, hy] = await toPage(rect.x, rect.y);
      await page.mouse.move(hx, hy);
      await page.mouse.down();
      await page.mouse.move(hx - 30, hy, { steps: 4 });
      await page.mouse.move(hx - 60, hy, { steps: 4 });
      await page.mouse.up();
      await until(() => {
        const d = JSON.parse(docC());
        return (d.stylesheet.items || []).some((i) => i.selector === '.intro-agency__inner' && !i.media
          && (i.decls || []).some((x) => x.prop === 'width' && /^\d+px$/.test(x.value)));
      }, 'largeur écrite');
      const wNow = await (await waitFrame(() => !document.querySelector('.intro-agency__inner')?.getAttribute('style'), 'style en ligne retiré'))
        .evaluate(() => document.querySelector('.intro-agency__inner').getBoundingClientRect().width);
      check('canevas : poignée de taille (largeur écrite dans la classe, style en ligne retiré)', wNow < rect.w - 20, `${Math.round(rect.w)} → ${Math.round(wNow)} px`);
      if (shots) await page.screenshot({ path: `${shots}/poignees.png` });
      await undoAll(doc11, 'taille annulée');
      check('canevas : taille annulée (document identique)', true);
      // Sélection multiple (Maj+clic dans les calques) : dupliquée en une étape, annulée.
      await layer('section.hero').click();
      await layer('section.intro-agency').click({ modifiers: ['Shift'] });
      await page.waitForSelector('.chip--multi');
      const chip = (await page.textContent('.chip--multi')).trim();
      check('canevas : sélection multiple (Maj+clic), compte affiché', /^2\b/.test(chip), chip);
      const n0 = (docC().match(/"hero"/g) || []).length;
      await page.keyboard.press('Control+d');
      await until(() => docC() !== doc11, 'sélection dupliquée');
      const d1 = JSON.parse(docC());
      const countClass = (nodes, c) => nodes.reduce((n, x) => n + ((x.attrs || []).some((a) => a.name === 'class' && (a.value || '').split(/\s+/).includes(c)) ? 1 : 0)
        + countClass(x.children || [], c) + countClass(x.then || [], c) + countClass(x.otherwise || [], c), 0);
      const pagesBody = (d) => d.pages.flatMap((p) => p.body || []);
      const dupHero = countClass(pagesBody(d1), 'hero') - countClass(pagesBody(JSON.parse(doc11)), 'hero');
      const dupIntro = countClass(pagesBody(d1), 'intro-agency') - countClass(pagesBody(JSON.parse(doc11)), 'intro-agency');
      check('canevas : sélection multiple dupliquée (les deux éléments)', dupHero === 1 && dupIntro === 1, `${dupHero} + ${dupIntro}`);
      await page.click('.editor-toolbar .btn-undo');
      await until(() => docC() === doc11, 'duplication annulée');
      check('canevas : duplication multiple annulée en une étape', true, String(n0));
      await page.keyboard.press('Escape');
      // Palette de commandes (Ctrl+K) : page ouverte par son nom, puis l'accueil.
      await page.keyboard.press('Control+k');
      await page.waitForSelector('.palette-input');
      await page.keyboard.type('agence');
      const first = (await page.textContent('.palette-item.is-cur .palette-label')).trim();
      if (shots) await page.screenshot({ path: `${shots}/palette.png` });
      await page.keyboard.press('Enter');
      await page.waitForFunction(() => /agence/.test(document.querySelector('iframe.canvas-frame.is-active')?.src || ''));
      check('palette : recherche, page ouverte avec Entrée', !(await page.$('.palette')), first);
      await page.keyboard.press('Control+k');
      await page.waitForSelector('.palette-input');
      await page.keyboard.press('Escape');
      await page.waitForSelector('.palette', { state: 'detached' });
      await page.keyboard.press('Control+k');
      await page.waitForSelector('.palette-input');
      await page.keyboard.type('/');
      await page.locator('.palette-item', { has: page.locator('.palette-hint', { hasText: /^\/$/ }) }).first().click();
      await page.waitForFunction(() => !/agence/.test(document.querySelector('iframe.canvas-frame.is-active')?.src || ''));
      check('palette : Échap ferme, retour à l\'accueil', true);
      // Tous les écrans côte à côte : un cadre par écran, clic dans un écran = écran choisi,
      // bouton d'un écran = affiché ou masqué.
      const nbp = JSON.parse(docC()).breakpoints.length;
      await page.click('.side-toggle');
      await page.waitForFunction((n) => document.querySelectorAll('iframe.canvas-frame').length === n, nbp);
      await page.waitForTimeout(2500);
      const second = page.locator('iframe.canvas-frame').nth(1);
      const sb = await second.boundingBox();
      const bp2 = await second.getAttribute('data-bp');
      await page.mouse.click(sb.x + sb.width / 2, sb.y + sb.height / 2);
      await page.waitForFunction((b) => document.querySelector('iframe.canvas-frame.is-active')?.dataset.bp === b, bp2);
      if (shots) await page.screenshot({ path: `${shots}/ecrans-cote-a-cote.png` });
      const cur = await page.$eval('.editor-toolbar .segmented button.is-current', (b) => b.textContent.trim());
      check('écrans côte à côte : un cadre par écran, clic dans un écran = écran choisi', true, `${nbp} cadres, choisi : ${cur}`);
      await page.click('.editor-toolbar .segmented button >> nth=-1');
      await page.waitForFunction((n) => document.querySelectorAll('iframe.canvas-frame').length === n - 1, nbp);
      await page.click('.editor-toolbar .segmented button >> nth=-1');
      await page.waitForFunction((n) => document.querySelectorAll('iframe.canvas-frame').length === n, nbp);
      check('écrans côte à côte : écran masqué puis affiché (bouton de l\'écran)', true);
      await page.click('.side-toggle');
      await page.waitForFunction(() => document.querySelectorAll('iframe.canvas-frame').length === 1);
      await page.click('.editor-toolbar .segmented button >> nth=0');
      // Cadre allongé : plus de page visible, mise en page inchangée (unités vh).
      f = await waitFrame(() => document.readyState === 'complete' && !!document.querySelector('.hero'), 'cadre unique');
      const hero0 = await f.evaluate(() => document.querySelector('.hero').getBoundingClientRect().height);
      const ih0 = await f.evaluate(() => innerHeight);
      const g = await page.locator('.frame-grow').boundingBox();
      await page.mouse.move(g.x + g.width / 2, g.y + 3);
      await page.mouse.down();
      await page.mouse.move(g.x + g.width / 2, g.y + 250, { steps: 5 });
      await page.mouse.up();
      f = await waitFrame((h) => innerHeight > h + 100, 'cadre allongé', ih0);
      await page.waitForTimeout(300);
      const [hero1, ih1] = await f.evaluate(() => [document.querySelector('.hero').getBoundingClientRect().height, innerHeight]);
      check('cadre allongé : plus de page affichée, mise en page inchangée', Math.abs(hero1 - hero0) < 1 && ih1 > ih0 + 100, `${ih0} → ${ih1} px, héro ${Math.round(hero0)} → ${Math.round(hero1)} px`);
      // Poignée sous la zone visible (zone du canevas jamais défilée) : double-clic envoyé.
      await page.locator('.frame-grow').dispatchEvent('dblclick');
      await waitFrame((h) => Math.abs(innerHeight - h) < 2, 'hauteur rétablie', ih0);
      check('cadre allongé : double-clic, hauteur par défaut', docC() === doc11);
    }

    // ---------------------------------------------------------------- Réglages lisibles (3.12)
    // Site sans fichiers de données (Eyecandy) : menu du site écrit dans ses données (site.menus).
    if (!fs.existsSync(path.join(siteDir, 'src/_data/pages/accueil.yml'))) {
      skip('réglages lisibles : titre de l\'onglet (filtre réécrit), image de partage (site.yml), contenus mis en avant', 'site sans fichiers de données importés');
      const docR = () => fs.readFileSync(path.join(siteDir, 'site.revel.json'), 'utf8');
      const doc12 = docR();
      const mainMenu = () => JSON.parse(docR()).data.site.menus.main.map((l) => l.label);
      const m0 = mainMenu();
      await page.click('.view-tab[data-view="view-settings"]');
      await page.click('.settings-nav-item[data-section="settings-navigation"]');
      await page.waitForSelector('[data-list="menu-links"] .items-row');
      await page.locator('[data-list="menu-links"] .items-row').first().locator('.items-name').dblclick();
      await page.fill('[data-list="menu-links"] .items-rename', 'Les œuvres');
      await page.press('[data-list="menu-links"] .items-rename', 'Enter');
      await until(() => mainMenu()[0] === 'Les œuvres', 'lien renommé');
      // Deuxième lien monté par la poignée (D-200), au clavier ; touche redonnée si la liste a été
      // redessinée entre-temps.
      const upDone = () => mainMenu()[0] === m0[1] && mainMenu()[1] === 'Les œuvres';
      for (let i = 0; i < 4 && !upDone(); i++) {
        const shownFirst = await page.$eval('[data-list="menu-links"] .items-row .items-name', (e) => e.textContent.trim()).catch(() => '');
        if (shownFirst === 'Les œuvres') {
          await page.focus('[data-list="menu-links"] .items-row >> nth=1 >> .sort-grip');
          await page.keyboard.press('ArrowUp');
        }
        for (let k = 0; k < 60 && !upDone(); k++) await page.waitForTimeout(100);
      }
      await until(upDone, 'lien monté');
      if (shots) await page.screenshot({ path: `${shots}/navigation.png` });
      check('menu du site : lien renommé, ordre changé (données du site)', true, mainMenu().join(' | '));
      await page.click('.view-tab[data-view="view-editor"]');
      for (let i = 0; i < 6 && docR() !== doc12; i++) {
        await page.click('.editor-toolbar .btn-undo');
        await page.waitForTimeout(500);
      }
      await until(() => docR() === doc12, 'menu annulé');
      check('menu du site : tout annulé, document identique', true);
    } else {
      const docR = () => fs.readFileSync(path.join(siteDir, 'site.revel.json'), 'utf8');
      const home = path.join(siteDir, 'src/_data/pages/accueil.yml');
      const siteYml = path.join(siteDir, 'src/_data/site.yml');
      const doc12 = docR();
      const home0 = fs.readFileSync(home, 'utf8');
      const site0 = fs.readFileSync(siteYml, 'utf8');
      const undoUntil = async (pred, what) => {
        await page.click('.view-tab[data-view="view-editor"]');
        for (let i = 0; i < 6 && !pred(); i++) {
          await page.click('.editor-toolbar .btn-undo');
          await page.waitForTimeout(500);
        }
        await until(pred, what);
      };
      // Titre de l'onglet : « Site | Page », filtre du site réécrit, aperçu à jour.
      await page.click('.view-tab[data-view="view-settings"]');
      await page.click('.settings-nav-item[data-section="settings-general"]');
      await page.waitForSelector('.readable-title');
      await page.click('.readable-title button[data-mode="site"]');
      await until(() => JSON.parse(docR()).settings.filters.seo_title.expr.startsWith('(site.title ~'), 'format du titre');
      await page.waitForFunction(() => document.querySelector('.readable-title button[data-mode="site"]')?.classList.contains('is-on'));
      const sample = (await page.textContent('.readable-sample')).trim();
      check('réglages lisibles : titre de l\'onglet « Site | Page » (filtre réécrit, aperçu)', /^Alunites.* \| /.test(sample), sample);
      if (shots) await page.screenshot({ path: `${shots}/referencement-lisible.png` });
      // Image de partage par défaut : donnée du site.
      await page.fill('.readable .field >> nth=1 >> input', '/assets/img/essai.jpg');
      await page.press('.readable .field >> nth=1 >> input', 'Enter');
      await until(() => fs.readFileSync(siteYml, 'utf8').includes('share_image: /assets/img/essai.jpg'), 'image de partage');
      check('réglages lisibles : image de partage par défaut écrite dans les données (site.yml)', true);
      // Menu du site : texte d'un lien changé (affectation réécrite, canevas à jour).
      await page.click('.settings-nav-item[data-section="settings-navigation"]');
      await page.waitForSelector('[data-list="menu-links"] .items-row');
      await page.locator('[data-list="menu-links"] .items-row').first().locator('.items-name').dblclick();
      await page.fill('[data-list="menu-links"] .items-rename', 'L’agence');
      await page.press('[data-list="menu-links"] .items-rename', 'Enter');
      await until(() => docR().includes('L’agence'), 'lien renommé');
      // Monté par la poignée (D-200), au clavier.
      const navExpr = () => {
        const find = (nodes) => {
          for (const n of nodes || []) {
            if (n.node === 'set' && n.name === 'nav') return n.expr;
            const r = find(n.children) || find(n.then) || find(n.otherwise);
            if (r) return r;
          }
          return null;
        };
        return find(JSON.parse(docR()).components.find((c) => c.id === 'partials/header').body) || '';
      };
      // La liste se redessine après le renommage : touche redonnée si la poignée a été remplacée.
      const navUp = () => /"label": "Projets"[^\]]*"label": "L’agence"/s.test(navExpr());
      // Touche redonnée seulement si la liste affichée n'a pas bougé (sinon elle remonterait l'autre).
      const shownFirst = () => page.$eval('[data-list="menu-links"] .items-row .items-name', (e) => e.textContent.trim()).catch(() => '');
      for (let i = 0; i < 4 && !navUp(); i++) {
        if ((await shownFirst()) === 'L’agence') {
          await page.focus('[data-list="menu-links"] .items-row >> nth=1 >> .sort-grip');
          await page.keyboard.press('ArrowUp');
        }
        for (let k = 0; k < 60 && !navUp(); k++) await page.waitForTimeout(100);
      }
      await until(() => navUp(), 'lien monté');
      if (shots) await page.screenshot({ path: `${shots}/navigation.png` });
      check('réglages lisibles : menu du site (lien renommé, ordre changé)', true);
      // Contenus mis en avant (paramètres de l'accueil) : un contenu retiré, un autre ajouté.
      await page.click('.view-tab[data-view="view-editor"]');
      await page.locator('.page-row', { has: page.locator('.list-meta', { hasText: /^\/$/ }) }).first().locator('.row-action').click();
      await page.waitForSelector('.picks .pick-item');
      const n0 = await page.locator('.pick[data-pick="pages.accueil.featured"] .pick-item').count();
      await page.locator('.pick[data-pick="pages.accueil.featured"] .pick-item >> nth=1').hover();
      await page.click('.pick[data-pick="pages.accueil.featured"] .pick-item >> nth=1 >> button >> nth=0');
      await until(() => fs.readFileSync(home, 'utf8') !== home0, 'contenu retiré');
      await page.waitForFunction((n) => document.querySelectorAll('.pick[data-pick="pages.accueil.featured"] .pick-item').length === n - 1, n0);
      const opt = await page.$eval('.pick[data-pick="pages.accueil.featured"] select option:nth-child(2)', (o) => o.value);
      await page.selectOption('.pick[data-pick="pages.accueil.featured"] select', opt);
      await page.waitForFunction((n) => document.querySelectorAll('.pick[data-pick="pages.accueil.featured"] .pick-item').length === n, n0);
      const featured = fs.readFileSync(home, 'utf8');
      check('réglages lisibles : contenus mis en avant (retiré, ajouté, écrits dans les données)', featured.includes(`- ${opt}`), opt);
      if (shots) await page.screenshot({ path: `${shots}/mis-en-avant.png` });
      await page.click('.page-settings-head .icon-btn');
      // Tout annulé : document et données identiques.
      await undoUntil(() => docR() === doc12 && fs.readFileSync(home, 'utf8') === home0 && fs.readFileSync(siteYml, 'utf8') === site0, 'réglages lisibles annulés');
      check('réglages lisibles : tout annulé (document, données)', true);
    }

    // ---------------------------------------------------------------- Publier en un clic (5.1)
    // Bouton « Publier » de la barre supérieure (hébergement simulé) : publication sans quitter
    // l'éditeur, date de la dernière publication mise à jour.
    {
      await page.click('.pub-btn');
      await page.waitForSelector('.pub-pop .pub-dest');
      const meta0 = (await page.textContent('.pub-dest-meta')).trim();
      const single = (await page.$$('.pub-check')).length === 0;
      await page.click('.pub-foot .btn--primary');
      await page.waitForSelector('.pub-dest .chip--ok', { timeout: 15000 });
      const meta1 = (await page.textContent('.pub-dest-meta')).trim();
      const stay = await page.isVisible('.view-tab.is-on[data-view="view-editor"]');
      if (shots) await page.locator('.pub-pop').screenshot({ path: `${shots}/publier.png` });
      await page.keyboard.press('Escape');
      await page.waitForSelector('.pub-pop', { state: 'detached' });
      check('publier en un clic : publié depuis la barre supérieure, sans quitter l\'éditeur',
        /Jamais publié/.test(meta0) && single && /Publié à l’instant/.test(meta1) && stay, `${meta0} -> ${meta1}`);
    }

    // ---------------------------------------------------------------- Mise en ligne guidée (5.2, 5.3)
    // Paramètres › Publication › Ajouter un hébergement : hébergeur et accès saisis, connexion
    // d'essai (simulée), dossier choisi dans la liste
    // trouvée sur le serveur (aucun d'office ; enregistrer grisé avant ce choix, D-202).
    {
      await page.click('.pub-btn');
      await page.click('.pub-foot .pub-manage');
      await page.waitForSelector('.settings-page .host');
      const before = (await page.$$('.settings-page .host')).length;
      await page.click('.settings-page .page-head .btn');
      await page.waitForSelector('.setup');
      await page.selectOption('.setup-preset', 'ovh');
      await page.fill('.setup-server', 'ftp.cluster031.hosting.ovh.net');
      await page.fill('.setup-user', 'alunitp');
      await page.fill('.setup-password', 'Xy7-kQ2pLm');
      const preset = await page.inputValue('.setup-preset');
      const filled = [await page.inputValue('.setup-server'), await page.inputValue('.setup-user'), (await page.inputValue('.setup-password')).length];
      const noPaste = !(await page.$('.setup-paste'));
      await page.click('.setup .btn--primary');
      await page.waitForSelector('.setup-state.status--ok');
      await page.waitForSelector('.setup-folder-row[data-folder="www/"]');
      const none = await page.$$eval('.setup-folder-row.is-on', (l) => l.length) === 0;
      const lockedSave = await page.isDisabled('.setup .dialog-actions .btn:not(.btn--primary)');
      const tag = (await page.textContent('.setup-folder-row[data-folder="www/"] .setup-folder-tag').catch(() => '')) || '';
      await page.click('.setup-folder-row[data-folder="www/"]');
      const picked = await page.$eval('.setup-folder-row[data-folder="www/"]', (e) => e.classList.contains('is-on'));
      const openSave = !(await page.isDisabled('.setup .dialog-actions .btn:not(.btn--primary)'));
      if (shots) await page.locator('.setup').screenshot({ path: `${shots}/mise-en-ligne.png` });
      await page.click('.setup .dialog-actions .btn:not(.btn--primary)');
      await page.waitForSelector('.setup', { state: 'detached' });
      await page.waitForFunction((n) => document.querySelectorAll('.settings-page .host').length === n + 1, before);
      check('ajout d\'hébergement : accès saisis, champ du message retiré, aucun dossier d\'office, enregistrer après le choix de www/, hébergement ajouté',
        preset === 'ovh' && filled[0] === 'ftp.cluster031.hosting.ovh.net' && filled[1] === 'alunitp' && filled[2] === 10
          && noPaste && none && lockedSave && tag !== '' && picked && openSave, `${preset} ${filled.join(' ')} ${none} ${lockedSave} ${tag} ${picked} ${openSave}`);
      await page.click('.view-tab[data-view="view-editor"]');
      await page.waitForSelector('.view-tab.is-on[data-view="view-editor"]');
    }

    // ---------------------------------------------------------------- Assistants IA (4.1)
    // Un assistant (MCP, même cœur) modifie un texte de la page et une donnée du site : l'éditeur
    // les affiche aussitôt ; Ctrl+Z dans l'éditeur les annule (même historique).
    if (mcpUrl && mcpToken) {
      const docM = () => fs.readFileSync(path.join(siteDir, 'site.revel.json'), 'utf8');
      // Données du site dans un fichier (site importé) ou dans site.revel.json (Eyecandy).
      const homeM = path.join(siteDir, 'src/_data/pages/accueil.yml');
      const dataFile = fs.existsSync(homeM);
      const readM = () => (dataFile ? fs.readFileSync(homeM, 'utf8') : '');
      const doc4 = docM();
      const home4 = readM();
      // Texte de l'accueil et donnée affichée : celles du site importé, ou d'Eyecandy.
      const T0 = dataFile ? 'Faire rayonner' : 'Une exposition en sept salles';
      const [DPATH, DVAL] = dataFile ? ['pages.accueil.news_title', 'Les nouvelles vues par un assistant'] : ['site.address', 'Lyon, France (assistant)'];
      let rpc = 0;
      // Protocole 2026-07-28 : appel sans session, en-têtes du protocole.
      const mcp = async (name, args) => {
        const r = await fetch(mcpUrl, {
          method: 'POST',
          headers: {
            'content-type': 'application/json', accept: 'application/json, text/event-stream',
            authorization: `Bearer ${mcpToken}`, 'mcp-protocol-version': '2026-07-28',
            'mcp-method': 'tools/call', 'mcp-name': name,
          },
          body: JSON.stringify({ jsonrpc: '2.0', id: ++rpc, method: 'tools/call', params: {
            name, arguments: args,
            _meta: {
              'io.modelcontextprotocol/protocolVersion': '2026-07-28',
              'io.modelcontextprotocol/clientInfo': { name: 'editor-e2e', version: '1' },
              'io.modelcontextprotocol/clientCapabilities': {},
            },
          } }),
        });
        const j = await r.json();
        if (!j.result || j.result.isError) throw new Error(`MCP ${name} : ${JSON.stringify(j).slice(0, 300)}`);
        return j.result.content[0].text;
      };
      // Relevé des styles (D-151) : ce que le panneau Styles ne règle pas, signalé à l'assistant.
      const audit = await mcp('check_site', {});
      // Site importé : sélecteurs écrits et variables locales relevés ; Eyecandy (relevé à zéro,
      // D-215) : aucun relevé de styles.
      check('assistants (MCP) : relevé des styles (sélecteurs écrits, variables locales)', dataFile
        ? /style_selector/.test(audit) && /style_variable/.test(audit)
        : /"summary"/.test(audit) && !/"kind": "style_/.test(audit), audit.slice(0, 80).replace(/\s+/g, ' '));
      await page.click('.view-tab[data-view="view-editor"]');
      await page.click('.pages .page-row[data-url="/"]');
      await waitFrame((t) => location.pathname === '/' && document.body.textContent.includes(t), 'accueil', T0);
      const outline = await mcp('get_page', { url: '/' });
      const line = outline.split('\n').find((l) => l.includes(`« ${T0} »`)) || '';
      const id = (/#(\S+)/.exec(line) || [])[1];
      // Dernière action relevée par l'application (simulée ici) : signalée dans la barre d'état.
      await page.evaluate((target) => { window.__revelMcpActs = [{ at: Date.now() + 500, client: 'claude-ai', tool: 'set_text', target }]; }, id);
      await mcp('set_text', { id, text: 'Rayonner avec un assistant' });
      await waitFrame(() => document.body.textContent.includes('Rayonner avec un assistant'), 'texte de l\'assistant affiché');
      await page.waitForSelector('.assistant-note');
      const note = (await page.textContent('.assistant-note')).trim();
      if (shots) await page.screenshot({ path: `${shots}/assistant-barre.png` });
      check('assistants (MCP) : texte de la page modifié par un assistant, affiché aussitôt dans l\'éditeur, signalé', !!id && note === 'Claude · Texte modifié', `#${id} — ${note}`);
      await page.evaluate(() => { delete window.__revelMcpActs; });
      await mcp('set_data', { path: DPATH, value: DVAL });
      if (dataFile) {
        await until(() => readM() !== home4, 'donnée écrite');
        await waitFrame((v) => document.body.textContent.includes(v), 'donnée affichée', DVAL);
        const home4l = home4.split('\n');
        const changed = readM().split('\n').filter((l, i) => l !== home4l[i]);
        check('assistants (MCP) : donnée du site modifiée (seule sa ligne change), affichée', changed.length === 1, changed[0]);
      } else {
        await until(() => JSON.parse(docM()).data.site.address === DVAL, 'donnée écrite');
        await waitFrame((v) => document.body.textContent.includes(v), 'donnée affichée', DVAL);
        check('assistants (MCP) : donnée du site modifiée (données du site), affichée', true);
      }
      if (shots) await page.screenshot({ path: `${shots}/assistant-mcp.png` });
      for (let i = 0; i < 4 && (docM() !== doc4 || readM() !== home4); i++) {
        await page.click('.editor-toolbar .btn-undo');
        await page.waitForTimeout(500);
      }
      await until(() => docM() === doc4 && readM() === home4, 'modifications de l\'assistant annulées');
      await waitFrame((t) => document.body.textContent.includes(t), 'texte d\'origine', T0);
      check('assistants (MCP) : annulé depuis l\'éditeur (document et données identiques)', true);
    }

    // ---------------------------------------------------------------- Langues (3.8)
    const docL = () => fs.readFileSync(path.join(siteDir, 'site.revel.json'), 'utf8');
    const dataEn = path.join(siteDir, 'src/_data/en');
    const docL0 = docL();
    // Texte de l'accueil traduit et nom propre gardé : ceux du site importé, ou d'Eyecandy.
    const imported = fs.existsSync(path.join(siteDir, 'src/_data'));
    const [TL, TLen, KEEP] = imported ? ['Faire rayonner', 'Make it shine', 'Alunites'] : ['Une exposition en sept salles', 'An exhibition in seven rooms', 'Eyecandy'];
    await page.click('.view-tab[data-view="view-locales"]');
    await page.click('.locales-add > summary');
    await page.click('.locales-menu .menu-item[data-code="en"]');
    await page.waitForSelector('.locales-table tr[data-locale="en"]');
    await until(() => /"locales": \[\s*\{\s*"code": "en"/.test(docL()), 'langue ajoutée');
    check('langues : anglais ajouté (adresse /en/, avancement)', (await page.textContent('.locales-table tr[data-locale="en"]')).includes('/en/'),
      (await page.textContent('.locales-table tr[data-locale="en"] .meter-num')).trim());
    // Textes des pages : traduction saisie dans le tableau.
    await page.fill('.locales-texts input[type="search"]', TL);
    await page.waitForFunction(() => document.querySelectorAll('.loc-table tbody tr').length === 1);
    await page.fill('.loc-table .loc-input', TLen);
    await page.press('.loc-table .loc-input', 'Tab');
    await until(() => docL().includes(`${JSON.stringify(TL)}: ${JSON.stringify(TLen)}`), 'traduction enregistrée');
    check('langues : texte de page traduit (document du site)', true);
    // Coche « garder le texte d'origine » : la ligne passe traduite, avec le texte d'origine.
    await page.fill('.locales-texts input[type="search"]', KEEP);
    await page.waitForSelector('.loc-table tbody tr:not(.is-done) .loc-keep');
    const keepSrc = (await page.textContent('.loc-table tbody tr:not(.is-done) .loc-source')).trim();
    await page.click('.loc-table tbody tr:not(.is-done) .loc-keep');
    await until(() => docL().includes(`${JSON.stringify(keepSrc)}: ${JSON.stringify(keepSrc)}`), 'texte d\'origine gardé');
    check('langues : coche « garder le texte d\'origine »', true, keepSrc);
    // Données : écrites dans le dossier de la langue (copie du fichier).
    await page.fill('.locales-texts input[type="search"]', '');
    await page.click('.locales-texts .segmented button:nth-child(2)');
    await page.waitForSelector('.loc-table .loc-key');
    const dataKey = (await page.textContent('.loc-table tbody tr:first-child .loc-key')).trim();
    await page.fill('.loc-table tbody tr:first-child .loc-input', 'Data in English');
    await page.press('.loc-table tbody tr:first-child .loc-input', 'Tab');
    if (imported) {
      const enYaml = () => (fs.existsSync(dataEn) ? fs.readdirSync(dataEn, { recursive: true }) : []).filter((f) => /\.ya?ml$/.test(f));
      await until(() => enYaml().some((f) => fs.readFileSync(path.join(dataEn, f), 'utf8').includes('Data in English')), 'fichier de données de la langue');
      const enFiles = enYaml();
      check('langues : donnée traduite dans src/_data/en (copie du fichier)', enFiles.length === 1
        && fs.readFileSync(path.join(dataEn, enFiles[0]), 'utf8').includes('Data in English'), `${dataKey} → ${enFiles.join(',')}`);
    } else {
      // Données du site (Eyecandy) : traduction gardée avec la langue, dans le document.
      await until(() => docL().includes('Data in English'), 'donnée traduite');
      check('langues : donnée du site traduite (document du site)', !fs.existsSync(dataEn), dataKey);
    }
    if (shots) await page.screenshot({ path: `${shots}/localisation.png` });
    // Traduction automatique hors ligne (D-36) : modèles présents (pont lancé avec REVEL_MODELS)
    // ou bouton indisponible, avec sa raison au survol (CI, sans modèles).
    await page.click('.locales-texts .segmented button:nth-child(1)');
    await page.waitForSelector('.locales-auto');
    await page.waitForTimeout(300);
    let autoSteps = 0;
    if (await page.$eval('.locales-auto', (b) => b.disabled)) {
      check('traduction auto : indisponible sans modèle (raison au survol)', /mod[eè]l|traduit/i.test(await page.getAttribute('.locales-auto', 'title')),
        await page.getAttribute('.locales-auto', 'title'));
    } else {
      await page.click('.locales-auto');
      await page.waitForSelector('.auto-dialog');
      const counts = await page.$$eval('.auto-part-count', (l) => l.map((x) => x.textContent.trim()));
      check('traduction auto : fenêtre (parties à traduire, mots gardés)', counts.length === 3 && !!(await page.$('.auto-dialog input[type="text"]')), counts.join(' · '));
      if (shots) await page.screenshot({ path: `${shots}/traduction-auto-fenetre.png` });
      // Pages seulement (données et contenus décochés : essai rapide).
      for (const n of [2, 3]) {
        const box = `.auto-dialog label.auto-part:nth-of-type(${n}) input`;
        if (await page.$eval(box, (i) => i.checked)) await page.click(`.auto-dialog label.auto-part:nth-of-type(${n}) .switch`);
      }
      await page.click('.auto-dialog button[type="submit"]');
      await page.waitForSelector('.auto-run');
      if (shots) await page.screenshot({ path: `${shots}/traduction-auto-en-cours.png` });
      await page.waitForSelector('.auto-run', { state: 'detached', timeout: 300000 });
      await until(() => /"machine": \[/.test(docL()), 'marques à relire');
      const enDoc = JSON.parse(docL()).locales.find((l) => l.code === 'en');
      const marked = enDoc.machine.filter((k) => k.startsWith('text:'));
      check('traduction auto : textes des pages traduits, marqués « à relire », saisie gardée',
        marked.length > 3 && marked.every((k) => enDoc.texts[k.slice(5)]) && enDoc.texts[TL] === TLen && !marked.includes(`text:${TL}`),
        `${marked.length} textes ; ${marked.slice(0, 2).map((k) => `${k.slice(5)} → ${enDoc.texts[k.slice(5)]}`).join(' ; ')}`);
      await page.waitForSelector('.loc-table tr.is-auto .loc-review');
      if (shots) await page.screenshot({ path: `${shots}/traduction-auto.png` });
      // Relu : marque retirée ; filtre « À relire ».
      await page.click('.loc-table tr.is-auto .loc-review');
      await until(() => JSON.parse(docL()).locales[0].machine.length === enDoc.machine.length - 1, 'marque retirée');
      await page.click('.locales-review');
      await page.waitForTimeout(200);
      const rows = await page.$$eval('.loc-table tbody tr:not(.loc-review-bar)', (l) => l.map((r) => r.classList.contains('is-auto')));
      check('traduction auto : relu (marque retirée), filtre « À relire »', rows.length === enDoc.machine.length - 1 && rows.every(Boolean)
        && !!(await page.$('.loc-review-bar')), `${rows.length} lignes`);
      await page.click('.locales-review');
      autoSteps = 2;
    }
    // Contenus : ouverture dans le CMS, langue choisie.
    await page.click('.locales-texts .segmented button:nth-child(3)');
    await page.waitForSelector('.loc-table tr[data-entry]');
    await page.click('.loc-table tr[data-entry]');
    await page.waitForSelector('.cms-locale.is-other');
    await page.waitForSelector('.cms-item-body');
    check('langues : contenu ouvert dans le CMS en anglais (à traduire)', (await page.$$('.cms-table .loc-dot:not(.is-done)')).length > 0
      && await page.$eval('.cms-new', (b) => b.disabled));
    if (shots) await page.screenshot({ path: `${shots}/cms-langue.png` });
    // Éditeur : page en anglais (adresse, lang, texte traduit).
    await page.click('.view-tab[data-view="view-editor"]');
    f = await waitFrame((t) => location.pathname.startsWith('/en/') && document.body.textContent.includes(t), 'page en anglais', TLen);
    check('langues : canevas en anglais (/en/, <html lang="en">, texte traduit)', await f.evaluate(() => document.documentElement.lang === 'en'), f.url());
    check('langues : langue affichée dans la barre de l\'éditeur', (await page.$eval('.editor-locale select', (s) => s.value)) === 'en'
      && !!(await page.$('.editor-locale.is-other')));
    if (shots) await page.screenshot({ path: `${shots}/editeur-anglais.png` });
    // Texte écrit modifié sur place en anglais : traduction (le texte français ne change pas).
    const tL = await slotPoint("s.slot === 'text' && s.parent.owner.kind === 'page'");
    if (tL) {
      const before = tL.text.trim();
      await page.mouse.dblclick(tL.px, tL.py);
      f = await waitFrame(() => !!document.querySelector('[data-rv-edit]'), 'mode édition (anglais)');
      await page.keyboard.press('Control+a');
      await page.keyboard.type('Typed in English');
      await page.keyboard.press('Enter');
      await until(() => docL().includes(': "Typed in English"'), 'traduction depuis le canevas');
      check('langues : texte modifié dans le canevas → traduction', !JSON.parse(docL()).pages.some((p) => JSON.stringify(p.body).includes('Typed in English')), before);
    }
    // Langue principale, puis tout annuler : fichiers identiques.
    await page.selectOption('.editor-locale select', '');
    f = await waitFrame(() => !location.pathname.startsWith('/en/'), 'retour en français');
    for (let i = 0; i < 6 + autoSteps && (docL() !== docL0 || fs.existsSync(dataEn)); i++) {
      await page.click('.editor-toolbar .btn-undo');
      await page.waitForTimeout(400);
    }
    await until(() => docL() === docL0 && !fs.existsSync(dataEn), 'langue annulée');
    check('langues : tout annulé (document, dossier de la langue retiré)', true);
  }

  // Réglages de Revel ouverts depuis le site : menu du site gardé, retour au projet.
  {
    await page.click('.site-menu-btn');
    await page.click('.site-menu-pop .menu-item:has-text("Réglages de Revel")');
    await page.waitForSelector('.section[data-section="translate"] :is(.packs-more, .packs-none, .pack)');
    const kept = await page.locator('.site-menu-btn').count() === 1;
    // Rail des parties (D-104) : six parties, la partie choisie montrée et marquée.
    const rail = await page.$$eval('.app-settings .settings-nav-item', (b) => b.map((x) => x.dataset.section));
    await page.click('.app-settings .settings-nav-item[data-section="updates"]');
    await page.waitForFunction(() => {
      const c = document.querySelector('.app-settings .settings-content').getBoundingClientRect().top;
      const t = document.querySelector('.settings-sub[data-sub="updates"]').getBoundingClientRect().top;
      return Math.abs(t - c) < 40 || document.querySelector('.app-settings .settings-nav-group.is-on [data-section="updates"]');
    });
    // Onze parties depuis les bibliothèques d'icônes (D-205 : « icon-libraries »).
    check('réglages de Revel : rail des parties, aller à une partie', rail.length === 11 && rail.includes('icon-libraries'), rail.join(', '));
    // Éditeur, couleurs, raccourcis (D-125).
    {
      await page.click('.app-settings .settings-nav-item[data-section="shortcuts"]');
      const row = '.shortcut-row[data-action="duplicate"]';
      await page.click(`${row} [data-action="record"]`);
      await page.waitForSelector(`${row} .key-capture`);
      await page.keyboard.press('Control+Shift+KeyU');
      await page.waitForSelector(`${row}.is-custom`);
      const shown = (await page.textContent(`${row} .shortcut-keys`)).trim();
      const saved = await page.evaluate(() => window.__revelSettings?.shortcuts?.duplicate);
      await page.click(`${row} .shortcut-actions .icon-btn >> nth=-1`);
      await page.waitForSelector(`${row}:not(.is-custom)`);
      check('raccourcis : combinaison enregistrée, affichée, puis touches par défaut', saved === 'Ctrl+Shift+U' && shown === 'Ctrl+Maj+U', `${saved} · ${shown}`);
      const byDefault = await page.evaluate(() => document.querySelector('.prefs-links [data-value="square"]')?.classList.contains('is-on')
        && document.querySelector('.prefs-link-end [data-value="dot"]')?.classList.contains('is-on'));
      await page.click('.prefs-links [data-value="curve"]');
      await page.waitForFunction(() => document.querySelector('.prefs-links [data-value="curve"]')?.classList.contains('is-on'));
      const links = await page.evaluate(() => window.__revelSettings?.variant_links);
      await page.click('.prefs-links [data-value="square"]');
      await page.click('.switch[data-group="palette-pages"]');
      const hidden = await page.evaluate(() => window.__revelSettings?.palette_hidden || []);
      await page.click('.switch[data-group="palette-pages"]');
      check('éditeur : liens en équerre à bout rond par défaut, forme changée, familles de la recherche rapide', byDefault && links === 'curve' && hidden.includes('palette-pages'), `${byDefault} · ${links} · ${hidden}`);
      await page.fill('.ui-color-row[data-color="comp"] input[type="color"]', '#ff0000');
      await page.waitForFunction(() => getComputedStyle(document.documentElement).getPropertyValue('--comp').trim() === '#ff0000');
      await page.click('.ui-color-row[data-color="comp"] .icon-btn');
      await page.waitForFunction(() => getComputedStyle(document.documentElement).getPropertyValue('--comp').trim() !== '#ff0000');
      check('couleurs de l\'interface : composants recolorés, puis couleur par défaut', true);
    }
    if (shots) await page.screenshot({ path: `${shots}/reglages-revel.png` });
    // Réglages de Revel ouverts depuis un site (D-175) : rouage actif à droite des vues du site,
    // plus de bouton « Revenir » ; un clic sur une vue ramène au site.
    const tabs = await page.$$eval('.views .view-tab', (l) => l.map((b) => b.dataset.view + (b.classList.contains('is-on') ? '*' : '')).join(' '));
    const noBack = (await page.$('.topbar-back')) === null;
    await page.click('.view-tab[data-view="view-editor"]');
    await page.waitForSelector('iframe.canvas-frame');
    // Rouage : réglages de Revel sans passer par le menu du site.
    await page.click('.view-tab[data-view="nav-settings"]');
    await page.waitForSelector('.settings-nav');
    const gearOn = await page.$eval('.view-tab[data-view="nav-settings"]', (b) => b.classList.contains('is-on') && !!b.querySelector('svg') && !b.textContent.trim());
    await page.click('.view-tab[data-view="view-editor"]');
    await page.waitForSelector('iframe.canvas-frame');
    check('réglages : menu et vues du site gardés, rouage actif, retour au projet par une vue',
      kept && noBack && gearOn && /^view-editor .*view-settings nav-settings\*$/.test(tabs), tabs);
    // Élément ajouté montré dans les calques (D-175) : réglage activé, « Calques » passe devant.
    {
      const reveal = async (on) => {
        await page.click('.view-tab[data-view="nav-settings"]');
        await page.waitForSelector('.settings-reveal');
        if (await page.$eval('.settings-reveal', (i) => i.checked) !== on) await page.click('label.switch:has(.settings-reveal)');
        await page.waitForFunction((on) => window.__revelSettings?.reveal_inserted === on, on);
        await page.click('.view-tab[data-view="view-editor"]');
        await page.waitForSelector('iframe.canvas-frame');
        await waitFrame(() => document.readyState === 'complete' && !!document.querySelector('[data-rv]'), 'retour au canevas');
      };
      await reveal(true);
      await page.frameLocator('iframe.canvas-frame').locator('h1').first().click({ position: { x: 24, y: 24 } });
      await page.click('.dock-tab[data-panel="insert"]');
      await page.dblclick('.insert-item[data-item="insert-carousel"]');
      await page.waitForSelector('.dock-tab[data-panel="layers"].is-on');
      await page.waitForSelector('.layers .layer.is-selected .layer-tool');
      await page.click('.editor-toolbar .btn-undo');
      await page.waitForTimeout(400);
      await reveal(false);
      check('ajout : élément montré dans les calques (réglage), panneau « Calques » passé devant', true);
    }
  }

  // ---------------------------------------------------------------- Langues de traduction (D-36)
  await page.click('.topbar button.logo');
  await page.click('.view-tab[data-view="nav-settings"]');
  const TR = '.section[data-section="translate"]';
  await page.waitForSelector(`${TR} :is(.packs-more, .packs-none, .pack)`);
  // Langues installées seulement ; les autres sous « Plus de langues ».
  const shownFirst = await page.$$eval(`${TR} .pack`, (l) => l.every((x) => !!x.querySelector('.pack-remove')));
  // Aucune langue installée : dit sans ouvrir la liste.
  const noneLine = (await page.$(`${TR} .packs-none`)) !== null;
  const nShown = (await page.$$(`${TR} .pack`)).length;
  await page.click(`${TR} .packs-more`);
  await page.waitForSelector(`${TR} .packs .pack .pack-get`);
  check('réglages : langues installées, puis « Plus de langues »', shownFirst && noneLine === (nShown === 0), `${nShown} installée(s)`);
  const packs = await page.$$eval(`${TR} .pack`, (l) => l.map((x) => [x.dataset.pack, x.querySelector('.pack-get') ? 'get' : x.querySelector('.pack-remove') ? 'rm' : '?']));
  const bundled = packs.filter(([, a]) => a === 'rm').map(([c]) => c);
  check('réglages : langues de traduction (catalogue, chacune retirable ou téléchargeable)', packs.length >= 20
    && packs.every(([, a]) => a !== '?'), packs.map(([c, a]) => c + (a === 'rm' ? '✓' : '')).join(' '));
  // Langue livrée retirée puis remise en service (sans téléchargement).
  if (bundled.includes('fr')) {
    await page.click(`${TR} .pack[data-pack="fr"] .pack-remove`);
    await page.click('.dialog .btn--danger');
    await page.waitForSelector(`${TR} .pack[data-pack="fr"] .pack-get`);
    const off = await page.textContent(`${TR} .pack[data-pack="fr"] .pack-get`);
    await page.click(`${TR} .pack[data-pack="fr"] .pack-get`);
    await page.waitForSelector(`${TR} .pack[data-pack="fr"] .pack-remove`);
    check('réglages : langue livrée retirée, puis remise sans téléchargement', true, off.trim());
  }
  // Téléchargement simulé (sans `dl=1`, l'interface ne télécharge pas réellement) : avancement.
  const getBtn = `${TR} .pack:has(.pack-get) .pack-get`;
  const getCode = await page.$eval(getBtn, (b) => b.closest('.pack').dataset.pack);
  await page.click(getBtn);
  await page.waitForSelector(`${TR} .pack[data-pack="${getCode}"] .pack-bar`);
  const others = await page.$$eval(`${TR} .pack-get`, (l) => l.every((b) => b.disabled));
  if (shots) await page.screenshot({ path: `${shots}/reglages-traduction.png` });
  await page.waitForSelector(`${TR} .pack[data-pack="${getCode}"] .pack-bar`, { state: 'detached', timeout: 20000 });
  check('réglages : téléchargement d\'une langue (avancement, un seul à la fois)', others, getCode);

  // Réglages › Comptes : nom inscrit sur les versions (travail à plusieurs, D-89).
  {
    await page.locator('.settings-author').scrollIntoViewIfNeeded();
    const help = await page.getAttribute('.settings-author', 'title');
    await page.fill('.settings-author', 'Anne Martin');
    await page.locator('.settings-author').blur();
    await page.waitForFunction(() => window.__revelSettings?.author === 'Anne Martin');
    await page.fill('.settings-author', '');
    await page.locator('.settings-author').blur();
    await page.waitForFunction(() => window.__revelSettings && !window.__revelSettings.author);
    check('réglages : nom inscrit sur les versions (enregistré puis retiré)', /qui a modifié quoi/.test(help || ''));
  }

  // Profil (D-106) : en haut à droite, photo et nom modifiés sans quitter l'écran ; photo
  // recadrée et gardée dans les réglages, retirée ; mêmes réglages dans Réglages › Comptes.
  {
    // Photo : image du site (Eyecandy préparé : media/vitrine.png ; site importé : icône d'écran d'accueil).
    const png = fs.readFileSync(fs.existsSync(path.join(siteMedia, 'vitrine.png')) ? path.join(siteMedia, 'vitrine.png') : path.join(siteDir, 'src/static/apple-touch-icon.png'));
    await page.click('.profile-btn');
    await page.waitForSelector('.profile-pop');
    await page.fill('.profile-pop .settings-author', 'Anne Martin');
    await page.locator('.profile-pop .settings-author').blur();
    await page.waitForFunction(() => window.__revelSettings?.author === 'Anne Martin');
    const shown = await page.getAttribute('.profile-btn', 'title');
    const nameInBar = await page.$$eval('.topbar .profile-btn', (b) => b[0].textContent.replace(/AM/, '').trim());
    const initials = (await page.textContent('.profile-btn .avatar')).trim();
    await page.setInputFiles('.profile-pop .profile-file', { name: 'photo.png', mimeType: 'image/png', buffer: png });
    await page.waitForFunction(() => /^data:image\/(webp|png);base64,/.test(window.__revelSettings?.avatar || ''));
    await page.waitForSelector('.profile-btn .avatar img');
    const inSettings = await page.$$eval('.settings-sub[data-sub="accounts"] .avatar img', (l) => l.length);
    if (shots) await page.screenshot({ path: `${shots}/profil.png` });
    await page.click('.profile-pop .profile-picture-reset');
    await page.waitForFunction(() => !window.__revelSettings?.avatar);
    await page.fill('.profile-pop .settings-author', '');
    await page.locator('.profile-pop .settings-author').blur();
    await page.waitForFunction(() => !window.__revelSettings?.author);
    await page.keyboard.press('Escape');
    check('profil : nom et photo (recadrée, gardée, retirée), mêmes réglages dans Comptes',
      shown === 'Anne Martin' && initials === 'AM' && nameInBar === '' && inSettings === 1, `${shown} ${initials}`);
  }

  // Réglages › Outils de construction (D-88) : Node.js téléchargé pour l'import construit,
  // paquets en cache vidés, outil retiré.
  {
    const card = '.section[data-section="build-tools"]';
    await page.locator(card).scrollIntoViewIfNeeded();
    await page.waitForSelector(`${card} .pack[data-tool="node-24.22.0"]`);
    const words = (sel) => page.$$eval(`${sel} *`, (l) => l.filter((x) => !x.children.length).map((x) => x.textContent.trim()).filter(Boolean).join(' '));
    const row = await words(`${card} .pack[data-tool="node-24.22.0"]`);
    const cache = await words(`${card} .build-cache`);
    if (shots) await page.locator(card).screenshot({ path: `${shots}/reglages-outils.png` });
    await page.click(`${card} .build-cache-clear`);
    await page.waitForSelector(`${card} .build-cache`, { state: 'detached' });
    await page.click(`${card} .build-tool-remove`);
    await page.waitForSelector(`${card} .packs-none`);
    check('réglages : outils de construction (taille, paquets en cache vidés, outil retiré)',
      /^Node\.js 24\.22\.0 \d+ Mo$/.test(row) && /^Paquets en cache \d+ Mo Vider$/.test(cache), `${row} · ${cache}`);
  }

  // Réglages › Mises à jour : préversions demandées puis retirées (D-86), recherche relancée.
  {
    await page.evaluate(() => { window.__revelUpdates = true; });
    const card = '.section[data-section="updates"]';
    const status = (re) => page.waitForFunction(([c, r]) => new RegExp(r).test(document.querySelector(`${c} .update-status`)?.textContent || ''), [card, re]);
    await page.locator(card).scrollIntoViewIfNeeded();
    await page.click(`${card} .update-actions .btn >> nth=0`);
    await status('à jour');
    const help = await page.getAttribute(`${card} .label:has-text("Recevoir les préversions")`, 'title');
    await page.click(`${card} .switch`);
    await status('^Préversion 1\\.0\\.5-beta\\.1 disponible$');
    await page.waitForSelector('.update-pill');
    const pill = (await page.textContent('.update-pill')).trim();
    // Pastille (D-175) : fenêtre « installer et redémarrer », installation lancée à l'accord.
    await page.click('.update-pill');
    await page.waitForSelector('.dialog');
    const askTitle = (await page.textContent('.dialog h2, .dialog .dialog-title')).trim();
    const stayed = (await page.$('.settings-nav')) !== null;
    await page.click('.dialog .btn--primary');
    await page.waitForFunction(() => window.__revelInstalled === true);
    check('mise à jour : la pastille demande d\'installer et de redémarrer, puis installe', /Installer Revel 1\.0\.5-beta\.1 et redémarrer/.test(askTitle) && stayed, askTitle);
    const saved = await page.evaluate(() => window.__revelSettings?.prereleases === true);
    if (shots) await page.screenshot({ path: `${shots}/reglages-preversions.png` });
    await page.click(`${card} .switch`);
    await status('à jour');
    const pillGone = (await page.$('.update-pill')) === null;
    const off = await page.evaluate(() => window.__revelSettings?.prereleases === false);
    await page.evaluate(() => { window.__revelUpdates = false; });
    check('réglages : préversions demandées puis retirées (enregistrées, recherche relancée, « Préversion » dans la barre)',
      !!help && pill === 'Préversion 1.0.5-beta.1' && saved && pillGone && off, pill);
  }

  // Réglages › Assistants IA (4.2, serveur simulé) : activation, port, clé, configurations.
  {
    const state = () => page.textContent('.mcp-state');
    await page.locator('.mcp').scrollIntoViewIfNeeded();
    const off = (await state()).trim();
    await page.click('.mcp-server .switch');
    await page.waitForFunction(() => /127\.0\.0\.1:47520/.test(document.querySelector('.mcp-state')?.textContent || ''));
    check('assistants : serveur local activé (état et adresse)', /Désactivé/.test(off), (await state()).trim());
    await page.fill('.mcp-port', '47600');
    await page.press('.mcp-port', 'Enter');
    await page.waitForFunction(() => /:47600/.test(document.querySelector('.mcp-state')?.textContent || ''));
    await page.fill('.mcp-port', '80');
    await page.press('.mcp-port', 'Enter');
    await page.waitForTimeout(200);
    check('assistants : port changé (adresses suivies), port réservé refusé', await page.inputValue('.mcp-port') === '47600'
      && (await page.textContent('.mcp-openapi .mcp-key-value')) === 'http://127.0.0.1:47600/openapi.json');
    const snip = () => page.textContent('.snippet-code');
    const desktop = JSON.parse(await snip());
    await page.click('.mcp-clients [data-client="claude-code"]');
    const code = await snip();
    await page.click('.mcp-clients [data-client="codex"]');
    const codex = await snip();
    check('assistants : configurations prêtes (Claude Desktop, Claude Code, Codex)',
      desktop.mcpServers.revel.args[0] === '--mcp' && /revel\.exe$/.test(desktop.mcpServers.revel.command)
      && /^claude mcp add .* revel -- ".*revel\.exe" --mcp$/.test(code) && /\[mcp_servers\.revel\]/.test(codex), code);
    await page.click('.mcp-clients [data-client="open-webui"]');
    const fields = await page.$$eval('.mcp-field-value', (l) => l.map((e) => e.textContent));
    const hidden = fields[4];
    await page.click('.mcp-key-show');
    const key1 = await page.textContent('.mcp-key-value');
    await page.click('.mcp-key-renew');
    await page.click('.dialog .btn--primary');
    await page.waitForFunction((k) => document.querySelector('.mcp-key-value')?.textContent !== k, key1);
    const key2 = await page.textContent('.mcp-key-value');
    check('assistants : Open WebUI (adresse, clé masquée), clé affichée puis renouvelée',
      fields[1] === 'http://127.0.0.1:47600/mcp' && /^•+$/.test(hidden) && /^[0-9a-f]{64}$/.test(key2) && key2 !== key1, fields[1]);
    if (shots) await page.locator('.mcp').screenshot({ path: `${shots}/reglages-assistants.png` });
    await page.click('.mcp-server .switch');
    await page.waitForFunction(() => /Désactivé/.test(document.querySelector('.mcp-state')?.textContent || ''));
  }

  check('aucune erreur dans l\'interface', errors.length === 0, errors.join(' | '));
} catch (e) {
  // Ligne de l'essai en cause (le message de Playwright ne la donne pas).
  const at = (e.stack || '').split('\n').find((l) => l.includes('editor-e2e.mjs')) || '';
  check('déroulement', false, `${e.message.split('\n')[0]} ${at.trim()}`);
  if (shots && shotPage) await shotPage.screenshot({ path: `${shots}/echec.png` }).catch(() => {});
} finally {
  await browser.close();
}
const failed = results.filter((r) => !r).length;
console.log(`${results.length - failed}/${results.length} essais réussis${skipped.length ? `, ${skipped.length} sans objet sur ce site` : ""}`);
process.exit(failed ? 1 : 0);
