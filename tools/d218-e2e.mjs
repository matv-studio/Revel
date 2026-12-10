#!/usr/bin/env node
// Essais de bout en bout de D-218, interface en anglais, sur un site neuf du modèle Eyecandy relié
// par `revel canvas-serve --bridge` : outil Previous / Next (bloc « Next piece » d'Eyecandy, calque,
// réglages, ordre de la collection, ajout depuis Insert › CMS), import d'une collection et de sa
// page depuis un autre site Eyecandy (sections, collection lue cochée d'office, bilan, noms et
// dossiers libres, contenus copiés, annulation), styles de texte (poignées, ordre au clavier,
// tailles calculées), règle plus forte en mode classes (alerte, « Set … there »).
//
// Usage : node tools/d218-e2e.mjs ADRESSE_INTERFACE ADRESSE_PONT DOSSIER_SOURCE [DOSSIER_CAPTURES]
// DOSSIER_SOURCE : un autre site Eyecandy (`revel new src --lang en --template eyecandy`).

import { createRequire } from 'node:module';
import fs from 'node:fs';
import path from 'node:path';

const { chromium } = createRequire(import.meta.url)('playwright');
const [ui, bridge, sourceDir, shots] = process.argv.slice(2);
if (!ui || !bridge || !sourceDir) {
  console.error('usage : d218-e2e.mjs ADRESSE_INTERFACE ADRESSE_PONT DOSSIER_SOURCE [DOSSIER_CAPTURES]');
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
const findNode = (doc, test) => {
  let hit = null;
  const walk = (n) => {
    if (hit || !n || typeof n !== 'object') return;
    if (Array.isArray(n)) { n.forEach(walk); return; }
    if (test(n)) { hit = n; return; }
    Object.values(n).forEach(walk);
  };
  walk(doc);
  return hit;
};
const attr = (n, name) => n?.attrs?.find((a) => a.name === name)?.value;
// Boucle de l'outil Previous / Next d'un gabarit.
const prevnextEach = (layout) => {
  const box = findNode(layout?.body, (n) => attr(n, 'data-revel-base') === 'prevnext');
  return box?.children?.find((c) => c.kind === 'each' || c.expr !== undefined) || findNode(box?.children, (n) => typeof n.expr === 'string' && /neighbor\(/.test(n.expr));
};
const undoTo = async (doc0) => {
  for (let i = 0; i < 40 && JSON.stringify(await site()) !== doc0; i++) await invoke('edit_undo');
  return JSON.stringify(await site()) === doc0;
};

const browser = await chromium.launch();
let page = null;
try {
  page = await browser.newPage({ viewport: { width: 1440, height: 1000 } });
  const errors = [];
  page.on('pageerror', (e) => errors.push(`${e.message} (after check ${results.length})`));
  page.on('console', (m) => { if (m.type() === 'error' && /panicked/.test(m.text())) errors.push(m.text().slice(0, 300)); });
  await page.addInitScript(mock);
  const base = `${ui.replace(/\/$/, '')}/#lang=en&theme=${process.env.REVEL_THEME || 'dark'}&bridge=${encodeURIComponent(bridge)}`;
  const w = (ms = 350) => page.waitForTimeout(ms);
  const shot = async (n) => { if (shots) await page.screenshot({ path: `${shots}/${n}.png` }); };
  const STY = '.dock-panel[data-panel="styles"]';
  const tab = async (id) => { await page.click(`.dock-tab[data-panel="${id}"]`); await w(250); };
  const rows = () => page.$$eval('.layers-tree .layer', (l) => l.map((e) => [
    (e.querySelector('.layer-label')?.textContent || '').trim(),
    (e.querySelector('.layer-preview')?.textContent || '').trim(),
  ]));
  const frame = () => page.frames().find((f) => f.url().includes('rv='));
  const selectLayer = async (re, preview = null) => {
    await tab('layers');
    let list = await rows();
    const find = () => list.map((r, i) => [r, i]).filter(([r]) => re.test(r[0]) && (!preview || preview.test(r[1])));
    if (!find().length) {
      const exp = page.locator('.layers-panel .icon-btn[data-action="expand-all"], .layers .panel-foot .icon-btn').first();
      if (await exp.count()) { await exp.click(); await w(500); }
      list = await rows();
    }
    const hits = find();
    if (!hits[0]) throw new Error(`no layer ${re} ${preview || ''} among ${list.map((r) => r.join(' · ')).slice(0, 80).join(' | ')}`);
    await page.locator('.layers-tree .layer').nth(hits[0][1]).locator('.layer-label').click(); await w(700);
    return hits[0][0];
  };
  const open = async (extra = '') => {
    await page.goto('about:blank');
    await page.goto(base + extra);
    await page.click('.site-open');
    await page.waitForSelector('iframe.canvas-frame');
    await until(() => frame()?.evaluate(() => document.readyState === 'complete' && !!document.querySelector('[data-rv]')), 20000);
    await w(900);
    const later = page.locator('.dialog .btn', { hasText: /^Not now$/ });
    if (await later.count()) { await later.first().click(); await w(300); }
  };
  // Page d'une œuvre (contenu de la collection Pieces) ouverte dans l'éditeur.
  const openPiece = async () => {
    await tab('pages');
    await page.evaluate(() => {
      const r = document.querySelector('.collection-row');
      if (r && !r.classList.contains('is-open')) (r.querySelector('.list-chevron') || r).click();
    });
    await w(700);
    const item = page.locator('.page-row[data-url^="/pieces/"]:not([data-url="/pieces/"])').first();
    const url = await item.getAttribute('data-url');
    await item.click();
    await until(() => frame()?.evaluate(() => !!document.querySelector('.next__title, [data-revel-base="prevnext"]')), 15000);
    await w(800);
    return url;
  };
  const nextTitle = () => frame()?.evaluate(() => (document.querySelector('.next__title')?.textContent || '').trim());

  await open('&simple=1');
  const doc0 = JSON.stringify(await site());
  const cols = await invoke('cms_collections');
  const pieces = (Array.isArray(cols) ? cols : cols?.collections || []).find((c) => c.id === 'pieces');
  const titles = (pieces?.entries || []).map((e) => String(e.data?.title || '').trim()).filter(Boolean);

  // ---------------------------------------------------------------- Previous / Next
  {
    const url = await openPiece();
    const mine = (pieces?.entries || []).find((e) => e.url === url)?.data?.title || '';
    const t1 = await nextTitle();
    check('prev/next: Eyecandy “Next piece” shows the next piece’s title (not “Next”, not this piece)',
      t1 && titles.some((t) => t.toLowerCase() === t1.toLowerCase()) && t1.toLowerCase() !== String(mine).toLowerCase(),
      `${t1} (page ${url}, ${mine})`);
    const all = await rows();
    const row = all.find((r) => r[0] === 'Next item');
    check('prev/next: layer “Next item · Pieces”, its loop without a row', row && row[1] === 'Pieces' && !all.some((r) => /neighbor/.test(r.join(' '))),
      all.filter((r) => /item|List|Pieces/i.test(r.join(' '))).map((r) => r.join(' · ')).join(' | '));
    await selectLayer(/^Next item$/, /^Pieces$/);
    await tab('styles');
    const box = `${STY} .prevnext-settings`;
    await page.waitForSelector(box, { timeout: 5000 });
    const colLabel = await page.$eval(`${box} [data-prevnext="collection"] select`, (s) => s.selectedOptions[0]?.textContent.trim());
    const item = await page.$eval(`${box} [data-prevnext="prevnext-item"] .is-on`, (e) => e.dataset.value);
    const ends = await page.$eval(`${box} [data-prevnext="prevnext-ends"] .is-on`, (e) => e.dataset.value);
    const title = await page.$eval(`${box} .tool-head`, (e) => e.textContent.trim());
    await shot('prevnext-settings');
    check('prev/next: settings “Previous / Next”: Collection “Pieces · this page”, Item Next, At the ends Loop',
      title === 'Previous / Next' && colLabel === 'Pieces · this page' && item === 'prevnext-next' && ends === 'prevnext-loop',
      `${title} | ${colLabel} | ${item} | ${ends}`);
    // Précédent : expression et titre montré changent.
    await page.click(`${box} [data-prevnext="prevnext-item"] [data-value="prevnext-previous"]`);
    const prevExpr = await until(async () => {
      const d = await site();
      const e = prevnextEach(d.layouts.find((l) => l.id === 'piece'));
      return e && /neighbor\(page, "previous", true\)/.test(e.expr) ? e.expr : false;
    });
    const t2 = await until(async () => { const t = await nextTitle(); return t && t !== t1 ? t : false; }, 8000);
    check('prev/next: Previous writes neighbor(page, "previous", true); the block shows another piece', prevExpr && t2 && titles.some((t) => t.toLowerCase() === t2.toLowerCase()), `${prevExpr} | ${t2}`);
    await page.click(`${box} [data-prevnext="prevnext-ends"] [data-value="prevnext-hide"]`);
    const hideExpr = await until(async () => {
      const e = prevnextEach((await site()).layouts.find((l) => l.id === 'piece'));
      return e && /neighbor\(page, "previous"\)$/.test(e.expr.trim()) ? e.expr : false;
    });
    check('prev/next: Hide drops the loop at the ends', !!hideExpr, hideExpr || '');
    // Ordre de la collection : champ et sens écrits dans la collection.
    // Champs de la collection lus après coup (liste du CMS) : attendus avant de choisir.
    const opts = await until(async () => {
      const o = await page.$$eval(`${box} [data-prevnext="order"] select option`, (l) => l.map((x) => [x.value, x.textContent.trim()]));
      return o.length > 1 ? o : false;
    }, 8000) || [];
    const shownOrder = await page.$eval(`${box} [data-prevnext="order"] select`, (s) => s.selectedOptions[0]?.textContent.trim());
    check('prev/next: Order shows the collection order (Eyecandy: Order, ascending)', shownOrder === 'Order' && (await page.getAttribute(`${box} .prevnext-dir`, 'data-dir')) === 'asc', shownOrder);
    const order = opts.find(([v]) => v === 'data.order') || opts.find(([v]) => v.startsWith('data.'));
    if (order) await page.selectOption(`${box} [data-prevnext="order"] select`, order[0]);
    await w(500);
    await page.click(`${box} .prevnext-dir`);
    const sort = await until(async () => {
      const c = (await site()).collections.find((x) => x.id === 'pieces');
      return c?.sort && c.sort.descending && c.sort.field === order?.[0].slice(5) ? c.sort : false;
    });
    check('prev/next: Order sets the collection order (field, descending)', !!sort, JSON.stringify(sort || opts.slice(0, 4)));
    check('prev/next: settings undone in one step each', await undoTo(doc0));
    // Insert › CMS › Previous / Next, après CMS field ; posé dans le gabarit, il lit sa collection.
    await w(600);
    await selectLayer(/^Text$/, /^More pieces$/);
    await tab('insert');
    const cmsItems = await page.$$eval('.dock-panel[data-panel="insert"] .insert-item', (l) => l.map((e) => e.dataset.item));
    const at = cmsItems.indexOf('insert-prevnext');
    check('prev/next: Insert › CMS lists “Previous / Next” right after “CMS field”', at > 0 && cmsItems[at - 1] === 'insert-cms-field', cmsItems.filter((x) => /cms|collection|prevnext|filter/.test(x)).join(', '));
    const n0 = JSON.stringify((await site()).layouts.find((l) => l.id === 'piece')).split('"prevnext"').length;
    // Double-clic : ajouté à l'emplacement de la sélection (un clic seul n'ajoute rien).
    await page.dblclick('.dock-panel[data-panel="insert"] .insert-item[data-item="insert-prevnext"]');
    const added = await until(async () => {
      const l = (await site()).layouts.find((x) => x.id === 'piece');
      const n = JSON.stringify(l).split('"prevnext"').length;
      return n > n0 ? JSON.stringify(l).match(/collections\.pieces \| neighbor\(page, \\"next\\"\)/) : false;
    });
    await w(800);
    const after = await rows();
    check('prev/next: inserted in the template, it reads this page’s collection (layer “Next item · Pieces”)',
      !!added && after.filter((r) => r[0] === 'Next item' && r[1] === 'Pieces').length >= 2, after.filter((r) => /item/i.test(r[0])).map((r) => r.join(' · ')).join(' | '));
    await shot('prevnext-inserted');
    check('prev/next: insertion undone', await undoTo(doc0));
  }

  // ---------------------------------------------------------------- Import d'une collection
  {
    const other = path.resolve(sourceDir);
    const items = () => page.$$eval('.import-item', (l) => l.map((e) => ({
      name: (e.querySelector('.import-item-name')?.childNodes[0]?.textContent || '').trim(),
      chip: (e.querySelector('.import-entries')?.textContent || '').trim(),
      detail: (e.querySelector('.import-item-detail')?.textContent || '').trim(),
      on: e.querySelector('input').checked,
      off: e.querySelector('input').disabled,
      col: e.classList.contains('import-collection'),
    })));
    // Un média du site source dans un contenu (les images d'Eyecandy sont en ligne) : copié, et
    // son adresse suivie.
    const srcEntries = path.join(other, 'content/pieces');
    const first = fs.readdirSync(srcEntries).filter((f) => f.endsWith('.md')).sort()[0];
    fs.mkdirSync(path.join(other, 'media/essai'), { recursive: true });
    fs.writeFileSync(path.join(other, 'media/essai/vignette-218.png'), Buffer.from('iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mP8z8BQDwAEhQGAhKmMIQAAAABJRU5ErkJggg==', 'base64'));
    const entryPath = path.join(srcEntries, first);
    fs.writeFileSync(entryPath, fs.readFileSync(entryPath, 'utf8').replace(/^image: .*$/m, 'image: "/media/essai/vignette-218.png"'));
    await tab('pages');
    await page.click('.dock-panel[data-panel="pages"] .pages-import'); await w(500);
    await page.evaluate((p) => { window.__revelPick = p; }, other);
    await page.selectOption('.import-site select', '__other');
    const list = await until(async () => { const r = await items(); return r.some((x) => x.col) ? r : false; }, 15000);
    const secs = await page.$$eval('.import-sec', (l) => l.map((e) => e.textContent.trim()));
    const col = (list || []).find((x) => x.col && x.name === 'Pieces');
    const n = Number((col?.chip || '').match(/\d+/)?.[0] || 0);
    check('import: sections Pages and Collections; “Pieces” with its item count and page address',
      secs.join('|') === 'Pages|Collections' && col && n > 0 && col.detail === '/pieces/{slug}/' && !col.on, JSON.stringify(col) + ' ' + secs.join('|'));
    // La page qui liste les œuvres : la collection qu'elle lit est cochée d'office.
    const idx = (list || []).findIndex((x) => !x.col && x.detail === '/pieces/');
    await page.locator('.import-item input').nth(idx).check();
    const sum = await until(async () => { const t = (await page.textContent('.import-summary')).trim(); return /1 page · 1 collection \(\d+ items\)/.test(t) ? t : false; }, 10000);
    const now = await items();
    const c2 = now.find((x) => x.col && x.name === 'Pieces');
    const go = (await page.textContent('.import-go')).trim();
    const tip = await page.getAttribute('.import-summary', 'title');
    await shot('import-collection');
    check('import: the collection the page reads is ticked and locked; summary “1 page · 1 collection (N items)”; button “Import”',
      sum && c2?.on && c2?.off && go === 'Import' && sum.includes(`(${n} items)`), `${sum} | ${go} | ${JSON.stringify(c2)}`);
    check('import: renamed collection shown in the summary tooltip', /pieces → pieces_2/.test(tip || ''), tip || '');
    await page.click('.import-go');
    const done = await until(async () => !(await page.$('.import-box')), 20000);
    const d = await site();
    const c = d.collections.find((x) => x.id === 'pieces_2');
    const layout = d.layouts.find((l) => l.id === c?.layout);
    const pg = d.pages.find((p) => JSON.stringify(p.body).includes('collections.pieces_2'));
    const entries = await until(async () => {
      const cs = await invoke('cms_collections');
      const e = (Array.isArray(cs) ? cs : cs?.collections || []).find((x) => x.id === 'pieces_2');
      return e?.entries?.length ? e.entries : false;
    });
    check('import: collection “pieces_2” (folder content/pieces_2, pages /pieces-2/), its template reads pieces_2, the page too, items copied',
      done && c && c.folder === 'content/pieces_2' && c.path === '/pieces-2/{{ slug }}/' && layout && JSON.stringify(layout.body).includes('collections.pieces_2') && layout.id !== 'piece' && pg && entries && entries.length === n,
      JSON.stringify({ c, layout: layout?.id, page: pg?.path, entries: entries && entries.length }));
    const cover = entries && entries.map((e) => JSON.stringify(e.data)).join(' ').match(/\/media\/[^"]*vignette-218[^"]*\.png/);
    // Médias des contenus : adresses de ce site, fichiers présents (dossier du site ouvert donné par
    // REVEL_SITE_DIR).
    const dir = process.env.REVEL_SITE_DIR;
    const media = cover && dir ? path.join(dir, decodeURIComponent(cover[0]).replace(/^\//, '')) : null;
    check('import: the items’ media are files of this site', !!cover && (!dir || fs.existsSync(media)), cover ? `${cover[0]} ${media || ''}` : 'no media');
    await shot('import-collection-done');
    check('import: one undo removes the collection, its template and the page', await undoTo(doc0));
    // Collection seule : le dossier `pieces_2` resté sur le disque, elle prend `pieces_3`.
    await tab('pages');
    await page.click('.dock-panel[data-panel="pages"] .pages-import'); await w(500);
    await page.evaluate((p) => { window.__revelPick = p; }, other);
    await page.selectOption('.import-site select', '__other');
    await until(async () => (await items()).some((x) => x.col), 15000);
    await page.locator('.import-item.import-collection input').first().check();
    const sum2 = await until(async () => { const t = (await page.textContent('.import-summary')).trim(); return /^1 collection/.test(t) ? t : false; }, 10000);
    await page.click('.import-go');
    await until(async () => !(await page.$('.import-box')), 20000);
    const c3 = (await site()).collections.find((x) => x.id === 'pieces_2');
    check('import: a collection alone (summary without pages); a folder left on disk is not reused (content/pieces_3)', sum2 && c3?.folder === 'content/pieces_3', `${sum2} | ${c3?.folder}`);
    check('import: undone', await undoTo(doc0));
  }

  // ---------------------------------------------------------------- Styles de texte
  {
    await page.locator('.view-tab', { hasText: /^Settings$/ }).first().click(); await w(900);
    const st = page.locator('.settings-nav-item', { hasText: /^Styles$/ }).first();
    if (await st.count()) { await st.click(); await w(900); }
    await page.waitForSelector('.ts-settings .ts-item', { timeout: 8000 });
    const nRows = await page.$$eval('.ts-settings .ts-item', (l) => l.length);
    const grips = await page.$$eval('.ts-settings .ts-item .sort-grip', (l) => l.length);
    const computed = await page.$$eval('.ts-settings .ts-size.is-computed', (l) => l.map((e) => [e.textContent.trim(), e.title]));
    check('text styles: one drag handle per row; sizes computed per column, formula in the tooltip',
      nRows > 1 && grips === nRows && computed.length > 0 && computed.every(([v, t]) => /^\d+(\.\d)?$/.test(v) && /(clamp|var|vw|rem|calc)/.test(t)), `${nRows} rows, ${grips} grips, ${JSON.stringify(computed.slice(0, 3))}`);
    await shot('textstyles');
    const before = (await site()).settings.text_styles.map((t) => t.class);
    await page.locator('.ts-settings .ts-item .sort-grip').first().focus();
    await page.keyboard.press('ArrowDown');
    const moved = await until(async () => {
      const a = (await site()).settings.text_styles.map((t) => t.class);
      return a[0] === before[1] && a[1] === before[0] ? a : false;
    });
    check('text styles: reordered from the handle (keyboard), written to the site', !!moved, `${before.slice(0, 3)} → ${moved && moved.slice(0, 3)}`);
    check('text styles: reorder undone', await undoTo(doc0));
  }

  // ---------------------------------------------------------------- Règle plus forte (classes)
  {
    await open('');
    await page.locator('.view-tab', { hasText: /^Editor$/ }).first().click(); await w(900);
    // Titre de l'accueil : une classe, une taille réglée dessus, puis une règle plus forte ajoutée.
    const f = frame();
    await f.$eval('h1', (e) => e.scrollIntoView({ block: 'center' }));
    await f.click('h1', { force: true }); await w(800);
    await tab('styles');
    // Classe réglée : celle choisie dans le panneau (l'élément cliqué peut être un texte du titre).
    const cls = await page.$eval(`${STY} .sel-chip.is-on .sel-chip-name`, (e) => e.textContent.trim().replace(/^\./, ''));
    const sizeRow = `${STY} .style-row[data-prop="font-size"]`;
    await page.waitForSelector(sizeRow, { timeout: 8000 });
    const input = page.locator(`${sizeRow} input`).first();
    await input.fill('32'); await input.press('Enter'); await w(900);
    const d = await site();
    const n = d.stylesheet.items.length;
    await invoke('edit_apply', { command: { cmd: 'insert_style', index: n, item: { item: 'rule', id: 'essai-fort', selector: `body .${cls}`, decls: [{ prop: 'font-size', value: '48px' }] } }, coalesce: false });
    await w(1500);
    const warn = await until(() => page.$(`${sizeRow} .style-beaten`), 8000);
    check('stronger rule: orange alert next to “Size” when a stronger rule wins', !!warn, cls);
    if (warn) {
      await page.click(`${sizeRow} .style-beaten`); await w(400);
      const txt = (await page.textContent('.pop-beaten'))?.replace(/\s+/g, ' ').trim();
      await shot('stronger-rule');
      check('stronger rule: popover names the rule and the values (48px, not 32px), offers both actions',
        /A stronger rule wins/.test(txt) && txt.includes(`body .${cls}`) && /48px/.test(txt) && /not 32px/.test(txt) && /Go to the rule/.test(txt) && /Set 32px there/.test(txt), txt);
      await page.click('.pop-beaten [data-action="beaten-set"]');
      const fixed = await until(async () => {
        const r = (await site()).stylesheet.items.find((i) => i.id === 'essai-fort');
        return r?.decls?.find((x) => x.prop === 'font-size')?.value === '32px';
      });
      const gone = await until(async () => !(await page.$(`${sizeRow} .style-beaten`)), 6000);
      check('stronger rule: “Set 32px there” writes the value in that rule; the alert goes', fixed && gone);
    }
    check('stronger rule: undone', await undoTo(doc0));
  }

  check('no panic or page error', errors.length === 0, errors.slice(0, 3).join(' | '));
} catch (e) {
  check('unexpected error', false, e.stack?.split('\n').slice(0, 4).join(' '));
  if (page && shots) await page.screenshot({ path: `${shots}/erreur.png` }).catch(() => {});
} finally {
  await browser.close();
}
const ok = results.filter(Boolean).length;
console.log(`${ok}/${results.length} réussis`);
process.exit(ok === results.length ? 0 : 1);
