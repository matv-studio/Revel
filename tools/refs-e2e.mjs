#!/usr/bin/env node
// Essais de bout en bout des outils D-245 à D-247 (maquettes validées le 17/12/2026), interface en
// anglais, site neuf « Blog » complété par `--prepare` (données fictives : marques « Acme Studio »
// et « North Lab », champ référence simple « Brand », champ oui/non « Event », diaporama dont la
// piste est placée plus bas) :
// - D-245 : sur la carte posée dans la liste, la propriété « Brand » se relie au champ référence
//   simple (aperçu : titre du contenu désigné) et la propriété désigne alors la collection ; dans le
//   composant, « Source » de la liste propose la propriété, sans champ « List » en code ;
// - D-246 : élément filtré, « Add tag if » : champ oui/non → étiquette, valeur réécrite, retrait ;
// - D-247 : panneau du diaporama pour une piste placée plus bas ; fondu ; réglages des points écrits
//   en variables et lus par la feuille de l'outil dans le canevas.
//
// Usage : node tools/refs-e2e.mjs --prepare DOSSIER_SITE
//         node tools/refs-e2e.mjs ADRESSE_INTERFACE ADRESSE_PONT DOSSIER_SITE [DOSSIER_CAPTURES]

import { createRequire } from 'node:module';
import fs from 'node:fs';
import path from 'node:path';

if (process.argv[2] === '--prepare') {
  const dir = process.argv[3];
  const j = path.join(dir, 'site.revel.json');
  const d = JSON.parse(fs.readFileSync(j, 'utf8'));
  // Marques (contenus fictifs) et champs « Brand » (référence simple) et « Event » (oui / non).
  fs.mkdirSync(path.join(dir, 'content/brands'), { recursive: true });
  for (const [slug, title] of [['acme', 'Acme Studio'], ['north', 'North Lab']]) {
    fs.writeFileSync(path.join(dir, `content/brands/${slug}.md`), `---\ntitle: "${title}"\nslug: "${slug}"\n---\n`);
  }
  let yml = fs.readFileSync(path.join(dir, '.pages.yml'), 'utf8');
  yml = yml.replace(/(  - name: articles\n(?:.*\n)*?    fields:\n)/, `$1      - name: brand\n        label: "Brand"\n        type: reference\n        options:\n          collection: brands\n          value: "{slug}"\n          label: "{title}"\n      - name: event\n        label: "Event"\n        type: boolean\n`);
  yml += `  - name: brands\n    label: Brands\n    type: collection\n    path: content/brands\n    filename: "{fields.slug}.md"\n    fields:\n      - name: title\n        label: "Name"\n        type: string\n      - name: slug\n        label: "Identifier"\n        type: string\n`;
  fs.writeFileSync(path.join(dir, '.pages.yml'), yml);
  const arts = path.join(dir, 'content/articles');
  fs.readdirSync(arts).sort().forEach((f, i) => {
    const p = path.join(arts, f);
    fs.writeFileSync(p, fs.readFileSync(p, 'utf8').replace(/^---\n/, `---\nbrand: ${i % 2 ? 'north' : 'acme'}\n${i === 0 ? 'event: true\n' : ''}`));
  });
  d.collections.push({ id: 'brands', folder: 'content/brands' });
  const el = (id, tag, attrs, children = []) => ({ node: 'element', id, tag, attrs: attrs.map(([name, value]) => (value === null ? { name } : { name, value })), children });
  const out = (expr) => ({ node: 'out', expr });
  d.components.push({
    id: 'brand-card',
    name: 'Brand card',
    props: [
      { name: 'title', label: 'Title', type: 'text', default: 'Title' },
      { name: 'brand', label: 'Brand', type: 'text', default: 'acme' },
      { name: 'event', label: 'Event', type: 'switch' },
    ],
    body: [el('bcard', 'article', [['data-revel-tags', '{{ brand }}']], [
      el('bctitle', 'h3', [], [out('title')]),
      { node: 'each', id: 'bclist', expr: 'collections.brands | by_slugs(brand)', item: 'b', children: [el('bcname', 'span', [], [out('b.data.title')])] },
    ])],
  });
  const media = path.join(dir, 'media');
  fs.mkdirSync(media, { recursive: true });
  fs.copyFileSync(new URL('./fixtures/essai.jpg', import.meta.url), path.join(media, 'essai.jpg'));
  const img = (id) => el(id, 'img', [['src', '/media/essai.jpg'], ['alt', '']]);
  d.pages.push({
    id: 'work', title: 'Work', path: '/work/', layout: 'base',
    body: [
      el('wslider', 'section', [['aria-label', 'Slides'], ['data-revel-slider', 'autoplay=6 loop']], [
        el('wmedia', 'div', [], [el('wtrack', 'div', [['data-revel-track', null]], [img('ws1'), img('ws2'), img('ws3')])]),
        el('wdots', 'div', [['aria-label', 'Slides'], ['data-revel-dots', null]]),
      ]),
      el('wgroup', 'div', [['data-revel-filters', 'brand']], [el('wall', 'button', [['type', 'button'], ['data-revel-filter', '']], [{ node: 'text', text: 'All' }])]),
      el('wlist', 'div', [], [{
        node: 'each', id: 'weach', expr: 'collections.articles', item: 'item',
        children: [{ node: 'use', id: 'wuse', component: 'brand-card', args: { title: 'item.data.title', brand: 'item.data.category' } }],
      }]),
    ],
  });
  fs.writeFileSync(j, JSON.stringify(d, null, 2) + '\n');
  console.log('site préparé');
  process.exit(0);
}

const { chromium } = createRequire(import.meta.url)('playwright');
const [ui, bridge, siteDir, shots] = process.argv.slice(2);
if (!ui || !bridge || !siteDir) {
  console.error('usage : refs-e2e.mjs ADRESSE_INTERFACE ADRESSE_PONT DOSSIER_SITE [DOSSIER_CAPTURES]');
  process.exit(2);
}
const mock = fs.readFileSync(new URL('../apps/revel-ui/dev/mock-tauri.js', import.meta.url), 'utf8');
if (shots) fs.mkdirSync(shots, { recursive: true });
const results = [];
const check = (name, ok, detail = '') => {
  results.push(!!ok);
  console.log(`${ok ? 'ok ' : 'ÉCHEC'} ${name}${detail ? ' — ' + detail : ''}`);
};
const until = async (f, ms = 8000) => {
  const t = Date.now();
  for (;;) {
    try { const v = await f(); if (v) return v; } catch { /* pas encore */ }
    if (Date.now() - t > ms) return false;
    await new Promise((r) => setTimeout(r, 150));
  }
};
const site = () => JSON.parse(fs.readFileSync(path.join(siteDir, 'site.revel.json'), 'utf8'));
const find = (n, id) => {
  if (Array.isArray(n)) { for (const x of n) { const r = find(x, id); if (r) return r; } return null; }
  if (n && typeof n === 'object') {
    if (n.id === id) return n;
    for (const v of Object.values(n)) { const r = find(v, id); if (r) return r; }
  }
  return null;
};
const attrOf = (n, name) => (n?.attrs || []).find((a) => a.name === name)?.value;

const browser = await chromium.launch();
let page = null;
try {
  page = await browser.newPage({ viewport: { width: 1440, height: 1000 } });
  const errors = [];
  page.on('pageerror', (e) => errors.push(`${e.message} (after check ${results.length})`));
  page.on('console', (m) => { if (m.type() === 'error' && /panicked/.test(m.text())) errors.push(m.text().slice(0, 200)); });
  await page.addInitScript(mock);
  const w = (ms = 350) => page.waitForTimeout(ms);
  const frameOf = () => page.frames().find((f) => f.url().includes('rv='));
  await page.goto(`${ui.replace(/\/$/, '')}/#lang=en&theme=dark&simple=1&bridge=${encodeURIComponent(bridge)}`);
  await page.click('.site-open');
  await page.waitForSelector('iframe.canvas-frame');
  await until(() => frameOf()?.evaluate(() => document.readyState === 'complete' && !!document.querySelector('[data-rv]')), 20000);
  await w(800);
  const later = page.locator('.dialog .btn', { hasText: /^Not now$/ });
  if (await later.count()) { await later.first().click(); await w(300); }
  const tab = async (id) => { await page.click(`.dock-tab[data-panel="${id}"]`); await w(400); };
  const layer = async (re) => { await tab('layers'); await page.locator('.layers-tree .layer', { hasText: re }).first().click(); await w(900); };
  const styles = '.dock-panel[data-panel="styles"]';
  await page.click('.dock-tab[data-panel="styles"]').catch(() => {});
  // Page « Work ».
  await tab('pages');
  await page.locator('.pages-tree .list-label, .list-label', { hasText: /^Work$/ }).first().click();
  await until(() => frameOf()?.evaluate(() => !!document.querySelector('[data-revel-track]')), 15000);
  await w(800);

  // ---- D-245 : propriété reliée au champ référence simple
  await layer(/^Brand card/);
  const row = page.locator(`${styles} .prop-row[data-prop="brand"]`);
  check('ligne « Brand » de la carte', await row.count() === 1);
  const fieldSel = row.locator('select.prop-field-select');
  check('le champ « Brand » (référence) est proposé', await fieldSel.locator('option[value="f:brand"]').count() === 1);
  await fieldSel.selectOption('f:brand');
  const bound = await until(() => {
    const d = site();
    const u = find(d.pages, 'wuse');
    const c = d.components.find((x) => x.id === 'brand-card');
    return u?.args?.brand === 'item.data.brand' && c.props.find((p) => p.name === 'brand').collection === 'brands';
  });
  check('valeur reliée et propriété qui désigne « brands »', bound);
  await w(600);
  const preview = await row.locator('.prop-preview').textContent().catch(() => '');
  check('aperçu : titre du contenu désigné', /Acme Studio|North Lab/.test(preview || ''), preview);
  if (shots) await page.screenshot({ path: path.join(shots, 'd245-use.png') });

  // ---- D-245 : dans le composant, Source de la liste = la propriété
  await tab('components');
  await page.locator('.list-label', { hasText: /^Brand card$/ }).first().dblclick();
  await w(1500);
  await layer(/^List/);
  const src = page.locator(`${styles} .collection-list select`).first();
  check('Source : groupe « Component property »', await src.locator('optgroup').count() === 1);
  check('Source : la propriété « Brand » choisie', await src.evaluate((s) => s.value) === 'prop:brand', await src.evaluate((s) => s.value));
  check('pas de champ « List » en code', await page.locator(`${styles} .field`, { hasText: /^List$/ }).count() === 0);
  await src.selectOption('col:brands');
  check('Source : collection choisie', await until(() => find(site().components, 'bclist')?.expr === 'collections.brands'));
  await w(500);
  await page.locator(`${styles} .collection-list select`).first().selectOption('prop:brand');
  check('Source : retour à la propriété', await until(() => find(site().components, 'bclist')?.expr === 'collections.brands | by_slugs(brand)'));
  if (shots) await page.screenshot({ path: path.join(shots, 'd245-source.png') });

  // ---- D-246 : Add tag if
  await layer(/^Article/);
  const tags = page.locator(`${styles} .insp-group`).filter({ hasText: 'Filtered item' });
  check('rôle « Filtered item »', await tags.count() >= 1);
  const tagSel = tags.locator('label.field').filter({ hasText: /^Tags/ }).locator('select');
  check('Tags : la propriété « Brand »', await tagSel.evaluate((s) => s.value) === 'brand');
  await tags.locator('.tag-if-add').click();
  check('« Add tag if » écrit', await until(() => attrOf(find(site().components, 'bcard'), 'data-revel-tags') === '{{ brand }}{% if event %} event{% endif %}'), attrOf(find(site().components, 'bcard'), 'data-revel-tags'));
  await w(500);
  const val = page.locator(`${styles} .tag-if input`).first();
  await val.fill('brand-event'); await val.press('Enter');
  check('étiquette réécrite', await until(() => attrOf(find(site().components, 'bcard'), 'data-revel-tags') === '{{ brand }}{% if event %} brand-event{% endif %}'));
  await w(500);
  if (shots) await page.screenshot({ path: path.join(shots, 'd246-tag-if.png') });
  await page.locator(`${styles} .tag-if button`).first().click();
  check('« Add tag if » retiré', await until(() => attrOf(find(site().components, 'bcard'), 'data-revel-tags') === '{{ brand }}'));

  // ---- D-247 : diaporama dont la piste est plus bas
  await page.keyboard.press('Escape');
  await tab('pages');
  await page.locator('.pages-tree .list-label, .list-label', { hasText: /^Work$/ }).first().click();
  await w(1200);
  await layer(/^Section/);
  const dots = page.locator(`${styles} [data-row="carousel-dot-size"]`);
  check('panneau du diaporama (piste plus bas) et points', await until(() => dots.count()), '');
  const fade = page.locator(`${styles} [data-row="slider-fade"] input`);
  await fade.fill('1.4'); await fade.press('Enter');
  check('fondu écrit', await until(() => /fade=1\.4/.test(attrOf(find(site().pages, 'wslider'), 'data-revel-slider') || '')));
  await w(500);
  for (const [row, v] of [['carousel-dot-size', '8'], ['carousel-dot-active', '26']]) {
    const i = page.locator(`${styles} [data-row="${row}"] input`);
    await i.fill(v); await i.press('Enter'); await w(600);
  }
  const color = page.locator(`${styles} [data-row="carousel-dot-on-color"] select`);
  const first = await color.locator('option').nth(1).getAttribute('value');
  await color.selectOption(first); await w(600);
  const op = page.locator(`${styles} [data-row="carousel-dot-color"] select`);
  await op.selectOption(first); await w(500);
  const pc = page.locator(`${styles} [data-row="carousel-dot-color"] input`);
  await pc.fill('35'); await pc.press('Enter');
  const st = await until(() => {
    const s = attrOf(find(site().pages, 'wslider'), 'style') || '';
    return /--rv-dot: 8px/.test(s) && /--rv-dot-on: 26px/.test(s) && s.includes(`--rv-dot-on-color: var(${first})`)
      && s.includes(`--rv-dot-color: color-mix(in srgb,var(${first}) 35%,transparent)`) && s;
  });
  check('points écrits en variables', !!st, st || attrOf(find(site().pages, 'wslider'), 'style'));
  await w(1200);
  const drawn = await until(() => frameOf().evaluate(() => {
    // Points créés par le script du site ; sans lui (canevas), un point actif posé pour l'essai.
    let b = document.querySelector('[data-revel-dots] button.is-active');
    if (!b) {
      b = document.createElement('button');
      b.className = 'is-active';
      b.dataset.e2e = '1';
      document.querySelector('[data-revel-dots]').appendChild(b);
    }
    const a = getComputedStyle(b, '::after');
    return a.width === '26px' && a.height === '8px' && getComputedStyle(b).minWidth === '24px' && a.width;
  }), 8000);
  check('point actif dessiné par l\'outil dans le canevas', !!drawn, String(drawn));
  if (shots) await page.screenshot({ path: path.join(shots, 'd247-dots.png') });

  check('aucune erreur de page', errors.length === 0, errors.slice(0, 3).join(' | '));
} catch (e) {
  check('déroulé', false, e.message.split('\n')[0]);
  if (page && shots) await page.screenshot({ path: path.join(shots, 'erreur.png') }).catch(() => {});
} finally {
  await browser.close();
}
const ok = results.filter(Boolean).length;
console.log(`${ok}/${results.length} réussis`);
process.exit(ok === results.length ? 0 : 1);
