#!/usr/bin/env node
// Balayage « aucune expression visible » (règle du 13/12/2026, après D-231) : chaque sorte d'élément
// dont une adresse, un texte ou un attribut peut venir d'un champ du CMS est posée dans la liste des
// articles de l'accueil du modèle Blog, reliée à un champ ; chaque élément est choisi dans le
// canevas, toutes les parties du panneau Styles sont ouvertes, et aucun champ, aucun texte visible
// ne doit montrer `{{` ou `{%` (la valeur réelle et la pastille du champ à la place).
//
// Usage : node tools/sweep-e2e.mjs ADRESSE_INTERFACE ADRESSE_PONT DOSSIER_SITE [DOSSIER_CAPTURES]

import { createRequire } from 'node:module';
import fs from 'node:fs';

const { chromium } = createRequire(import.meta.url)('playwright');
const [ui, bridge, siteDir, shots] = process.argv.slice(2);
if (!ui || !bridge || !siteDir) {
  console.error('usage : sweep-e2e.mjs ADRESSE_INTERFACE ADRESSE_PONT DOSSIER_SITE [DOSSIER_CAPTURES]');
  process.exit(2);
}
const mock = fs.readFileSync(new URL('../apps/revel-ui/dev/mock-tauri.js', import.meta.url), 'utf8');
if (shots) fs.mkdirSync(shots, { recursive: true });
const results = [];
const check = (name, ok, detail = '') => {
  results.push(!!ok);
  console.log(`${ok ? 'ok ' : 'ÉCHEC'} ${name}${detail ? ' — ' + detail : ''}`);
};
const invoke = async (cmd, args = {}) => (await fetch(bridge.replace(/\/$/, '') + '/__revel/invoke/' + cmd, { method: 'POST', body: JSON.stringify(args) })).json();
const until = async (f, ms = 8000) => {
  const t = Date.now();
  for (;;) {
    try { const v = await f(); if (v) return v; } catch { /* pas encore */ }
    if (Date.now() - t > ms) return false;
    await new Promise((r) => setTimeout(r, 150));
  }
};
// Nœuds du document (forme JSON du modèle).
const el = (id, tag, attrs, children = []) => ({ node: 'element', id, tag, attrs: Object.entries(attrs).map(([name, value]) => (value === true ? { name } : { name, value })), children });
const txt = (text) => ({ node: 'text', text });
const BOX = 'display:block;width:100%;height:90px;margin:8px 0;background:#ddd';
// Éléments essayés : identifiant, sélecteur dans le canevas, nœud.
const CASES = [
  ['image écrite (adresse, texte alternatif, titre)', '#sw-img', el('swimg', 'img', { id: 'sw-img', src: '{{ item.data.image }}', alt: '{{ item.data.title }}', title: '{{ item.data.category }}', style: 'display:block;width:200px;height:90px;object-fit:cover' })],
  ['image optimisée (adresse, texte alternatif)', 'img.sw-opt', { node: 'image', id: 'swopt', src: 'item.data.image', alt: 'item.data.title', class: '"sw-opt"' }],
  ['vidéo (adresse, image d\'attente)', '#sw-video', el('swvideo', 'video', { id: 'sw-video', src: '{{ item.data.image }}', poster: '{{ item.data.image }}', controls: true, style: BOX })],
  ['son', '#sw-audio', el('swaudio', 'audio', { id: 'sw-audio', src: '{{ item.data.image }}', controls: true, style: 'display:block;width:300px;height:40px' })],
  ['cadre intégré', '#sw-frame', el('swframe', 'iframe', { id: 'sw-frame', src: '{{ item.url }}', title: '{{ item.data.title }}', style: BOX })],
  ['bloc à image de fond', '#sw-bg', el('swbg', 'div', { id: 'sw-bg', style: "background-image: url('{{ item.data.image }}');display:block;height:90px" })],
  ['lien (adresse composée, titre)', '#sw-link', el('swlink', 'a', { id: 'sw-link', href: 'mailto:{{ item.data.category }}@example.com', title: '{{ item.data.title }}', style: 'display:inline-block;padding:10px' }, [txt('Write')])],
  ['bouton (libellé accessible)', '#sw-btn', el('swbtn', 'button', { id: 'sw-btn', 'aria-label': 'Read {{ item.data.title }}', style: 'padding:10px' }, [txt('Read')])],
  ['lecteur vidéo (adresse)', 'layer:Video player', el('swplayer', 'figure', { id: 'sw-player', 'data-revel-base': 'video-player', 'data-revel-widget': true, 'data-revel-video': '{{ item.data.image }}', style: 'position:relative;margin:8px 0;width:300px;height:120px;background:#222' }, [el('swplay', 'button', { 'data-revel-play': true, 'aria-label': 'Play {{ item.data.title }}', style: 'width:100%;height:100%' }, [txt('▶')])])],
  ['média au survol', '#sw-hover', el('swhover', 'a', { id: 'sw-hover', href: '{{ item.url }}', 'data-revel-media-for': 'sw', 'data-revel-media': '{{ item.data.image }}', 'data-revel-media-poster': '{{ item.data.image }}', style: 'display:inline-block;padding:10px' }, [txt('Hover')])],
  ['animation Lottie', '#sw-lottie', el('swlottie', 'div', { id: 'sw-lottie', 'data-lottie': '{{ item.data.image }}', style: BOX })],
  ['modèle 3D', '#sw-model', el('swmodel', 'div', { id: 'sw-model', 'data-model': '{{ item.data.image }}', 'data-model-poster': '{{ item.data.image }}', style: BOX })],
];

const browser = await chromium.launch();
let page = null;
try {
  page = await browser.newPage({ viewport: { width: 1440, height: 1000 } });
  const errors = [];
  // Lottie d'essai relié à une image (le site n'a pas d'animation) : la bibliothèque refuse le
  // fichier ; cette erreur-là vient du jeu d'essai, pas de l'interface.
  page.on('pageerror', (e) => { if (!/responseText/.test(e.message)) errors.push(e.message); });
  await page.addInitScript(mock);
  const w = (ms = 350) => page.waitForTimeout(ms);
  const frameOf = () => page.frames().find((f) => f.url().includes('rv='));
  // Éléments ajoutés avant l'ouverture : l'interface les connaît.
  const site0 = (await invoke('edit_open')).site;
  const home = site0.pages.find((p) => JSON.stringify(p.body || []).includes('featured__link'));
  let loop = null;
  const walk = (nodes) => { for (const x of nodes || []) { if (x.node === 'each' && JSON.stringify(x.children || []).includes('featured__link')) loop = x.id; for (const k of ['children', 'then', 'otherwise', 'empty']) walk(x[k]); } };
  walk(home.body);
  const ins = await invoke('edit_apply', { command: { cmd: 'insert', parent: { owner: { kind: 'page', id: home.id }, node: loop, branch: 'children' }, index: 1,
    node: el('sweep', 'div', { id: 'sweep', style: 'display:block;padding:8px' }, CASES.map((c) => c[2])) }, coalesce: false });
  check('éléments posés dans la liste des articles', !!ins.revision, JSON.stringify(ins).slice(0, 200));
  await page.goto(`${ui.replace(/\/$/, '')}/#lang=en&theme=dark&simple=1&bridge=${encodeURIComponent(bridge)}`);
  await page.click('.site-open');
  await page.waitForSelector('iframe.canvas-frame');
  await until(() => frameOf()?.evaluate(() => !!document.querySelector('#sweep')), 20000);
  await w(800);
  const later = page.locator('.dialog .btn', { hasText: /^Not now$/ });
  if (await later.count()) { await later.first().click(); await w(300); }
  await page.click('.dock-tab[data-panel="styles"]').catch(() => {});
  const clickIn = async (sel) => {
    const f = frameOf();
    await f.evaluate((s) => document.querySelector(s).scrollIntoView({ block: 'center' }), sel);
    await w(400);
    const pt = await f.evaluate((s) => { const r = document.querySelector(s).getBoundingClientRect(); return [r.x + Math.min(r.width / 2, 40), r.y + Math.min(r.height / 2, 20)]; }, sel);
    const box = await page.locator('iframe.canvas-frame').boundingBox();
    const sc = await page.evaluate(() => { const fr = document.querySelector('iframe.canvas-frame'); const m = /scale\(([\d.]+)\)/.exec(fr.style.transform || ''); return m ? +m[1] : 1; });
    await page.mouse.click(box.x + pt[0] * sc, box.y + pt[1] * sc);
    await w(900);
  };
  // Panneau Styles ouvert en entier (parties, plis), puis textes et champs visibles relevés.
  const exposed = () => page.evaluate(() => {
    const P = document.querySelector('.styles') || document.querySelector('.dock-panel [data-panel="styles"]');
    for (const d of P.querySelectorAll('details')) d.open = true;
    for (const b of P.querySelectorAll('.style-fold:not(.is-open) > button, button.style-fold-head[aria-expanded="false"]')) b.click();
    const bad = [];
    const vis = (e) => !!(e.offsetParent || e.getClientRects().length);
    for (const i of P.querySelectorAll('input, textarea')) if (vis(i) && /\{\{|\{%/.test(i.value || '')) bad.push(`${i.getAttribute('aria-label') || i.className}: ${i.value}`);
    const walker = document.createTreeWalker(P, NodeFilter.SHOW_TEXT);
    for (let n = walker.nextNode(); n; n = walker.nextNode()) if (/\{\{|\{%/.test(n.textContent) && n.parentElement && vis(n.parentElement) && !n.parentElement.closest('option, .is-hidden')) bad.push(`texte : ${n.textContent.trim().slice(0, 80)}`);
    for (const s of P.querySelectorAll('select')) if (vis(s) && /\{\{|\{%/.test(s.selectedOptions[0]?.textContent || '')) bad.push(`liste : ${s.selectedOptions[0].textContent}`);
    return { name: P.querySelector('.style-layerbar-name')?.textContent.trim() || '', bad };
  });
  for (const [label, sel] of CASES) {
    // Élément choisi (son calque dans le canevas) : jusqu'à trois essais.
    let picked = false;
    for (let i = 0; i < 3 && !picked; i++) {
      if (sel.startsWith('layer:')) {
        await page.click('.dock-tab[data-panel="layers"]').catch(() => {});
        await page.locator('.layers-tree .layer', { hasText: sel.slice(6) }).first().click();
        await page.click('.dock-tab[data-panel="styles"]').catch(() => {});
        picked = true;
        await w(800);
        break;
      }
      await clickIn(sel);
      picked = await until(() => frameOf().evaluate((s) => {
        const e = document.querySelector(s);
        return !!e && window.__revelSelected?.() === e.getAttribute('data-rv');
      }, sel), 2500);
    }
    check(`${label} : choisi`, picked);
    await w(300);
    const r = await exposed();
    if (shots) await page.screenshot({ path: `${shots}/sel-${sel.replace(/[^a-z]/g, '')}.png` });
    await w(200);
    const r2 = await exposed();
    const bad = [...new Set([...r.bad, ...r2.bad])];
    check(`${label} : aucune expression visible (${r.name})`, bad.length === 0, bad.join(' | ').slice(0, 400));
  }
  await invoke('edit_undo');
  check('aucune erreur de l\'interface', errors.length === 0, errors.join(' | '));
} catch (e) {
  check('exception', false, e.message.split('\n')[0]);
  if (page && shots) await page.screenshot({ path: `${shots}/exception.png` }).catch(() => {});
}
await browser.close();
const bad = results.filter((x) => !x).length;
console.log(`\n${results.length - bad}/${results.length} essais réussis`);
process.exit(bad ? 1 : 0);
