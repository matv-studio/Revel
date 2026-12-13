#!/usr/bin/env node
// Parité des outils selon la sorte de nœud (D-223) : une même chose visible (une image, une image dans
// un lien, une image d'une liste du CMS) peut être écrite de plusieurs façons dans le document — balise
// `<img>` écrite, image optimisée `{% image %}` (Insertion › Image, sites importés d'Eleventy), `<picture>`
// écrit. Pour chaque groupe de « jumeaux », l'essai choisit chacun sur le canevas et relève ce que
// proposent les onglets Styles et Interactions, la barre de l'élément choisi et le menu du clic
// droit ; tout outil présent pour l'un et absent pour l'autre est un échec, sauf écart consigné
// dans ALLOWED (avec sa raison).
//
// Usage : node tools/parity-e2e.mjs ADRESSE_INTERFACE ADRESSE_PONT [DOSSIER_CAPTURES]
// Variables : REVEL_THEME (dark, light), PARITY_CLASSES=1 (classes montrées ; par défaut, mode sans
// classes de l'application), PARITY_DUMP=1 (inventaires complets).

import { createRequire } from 'node:module';
import fs from 'node:fs';

const { chromium } = createRequire(import.meta.url)('playwright');
const [ui, bridge, shots] = process.argv.slice(2);
if (!ui || !bridge) {
  console.error('usage : parity-e2e.mjs ADRESSE_INTERFACE ADRESSE_PONT [DOSSIER_CAPTURES]');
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
const until = async (f, ms = 8000) => {
  const t = Date.now();
  for (;;) {
    try { const v = await f(); if (v) return v; } catch { /* pas encore */ }
    if (Date.now() - t > ms) return false;
    await new Promise((r) => setTimeout(r, 150));
  }
};

// Écarts admis entre jumeaux : « groupe|onglet|outil » (ou « …|jumeau » pour un seul) → raison. Toute entrée doit dire pourquoi
// l'outil n'a pas de sens pour l'une des sortes.
const ALLOWED = {
  // Image optimisée : toujours `<img>` dans `<picture>` (variantes AVIF, WebP) ; sa balise n'est
  // pas un choix (Paramètres avancés › Balise).
  'image|styles|label:Tag|optimised {% image %}': 'tag of an optimised image is fixed',
  'image in a link|styles|label:Tag|optimised {% image %}': 'tag of an optimised image is fixed',
  // Menu du clic droit : ce qui fait d'un bloc un composant, ou d'une utilisation un bloc.
  'block|menu|menu:Create component': 'a component use is already one',
  'block|menu|menu:Edit component': 'only a component use has a component to edit',
  'block|menu|menu:Detach': 'only a component use can be detached',
  // Média au survol : le script du site change `src`, que le `<picture>` d'une image optimisée
  // ignorerait (ses `<source>` AVIF/WebP) ; réservé aux images écrites et aux vidéos (D-223).
  'image|styles|label:Media on hover|optimised {% image %}': 'hover media swaps src, which a <picture> ignores',
  'image in a link|styles|label:Media on hover|optimised {% image %}': 'hover media swaps src, which a <picture> ignores',
  // « Do not optimize » (D-226) : seule une image optimisée est traitée à la publication ; une image
  // écrite (`<img>`, `<picture>` et ses sources) est toujours publiée telle quelle, sans éclair.
  'image|styles|action:image-optimize|written <img>': 'a written image is always published as written',
  'image|styles|control:Optimized when published: several sizes, AVIF and WebP. Click: publish as it is|written <img>': 'a written image is always published as written',
  'image|styles|action:image-optimize|written <picture>': 'a written image is always published as written',
  'image|styles|control:Optimized when published: several sizes, AVIF and WebP. Click: publish as it is|written <picture>': 'a written image is always published as written',
  'image in a link|styles|action:image-optimize|written <img>': 'a written image is always published as written',
  'image in a link|styles|control:Optimized when published: several sizes, AVIF and WebP. Click: publish as it is|written <img>': 'a written image is always published as written',
  // Image d'un `<picture>` écrit : pas de changement de fonction (ses sources resteraient seules).
  'image|styles|label:Function|written <picture>': 'image of a written <picture> keeps its function',
  'image|styles|control:Function|written <picture>': 'image of a written <picture> keeps its function',
  'image|styles|choice:Image|written <picture>': 'image of a written <picture> keeps its function',
  'image|styles|choice:Reveal|written <picture>': 'image of a written <picture> keeps its function',
};

// ---------------------------------------------------------------------------------------------- Site
const pic = await invoke('edit_import_media', { name: 'essai.jpg', data: fs.readFileSync(new URL('./fixtures/essai.jpg', import.meta.url)).toString('base64') });
const src = pic.url;
const el = (id, tag, attrs, children = []) => ({ node: 'element', id, tag, attrs: Object.entries(attrs).map(([name, value]) => ({ name, value })), children });
const opt = (id, cls, alt) => ({ node: 'image', id, src: JSON.stringify(src), alt: JSON.stringify(alt), class: JSON.stringify(cls) });
const insert = (node, index) => invoke('edit_apply', { command: { cmd: 'insert', parent: { owner: { kind: 'page', id: 'index' }, branch: 'children' }, index, node }, coalesce: false });
await insert(el('xpar0000', 'section', { class: 'par-zone' }, [
  el('xpar0001', 'img', { class: 'par-img-w', src, alt: 'Written' }),
  opt('xpar0002', 'par-img-o', 'Optimised'),
  el('xpar0003', 'picture', { class: 'par-pic-w' }, [el('xpar0004', 'img', { class: 'par-pic-img', src, alt: 'Picture' })]),
  el('xpar0010', 'a', { class: 'par-link-w', href: '/' }, [el('xpar0011', 'img', { class: 'par-limg-w', src, alt: 'Linked written' })]),
  el('xpar0012', 'a', { class: 'par-link-o', href: '/' }, [opt('xpar0013', 'par-limg-o', 'Linked optimised')]),
  // Bloc écrit et utilisation d'un composant (attributs posés sur la racine du composant, D-69).
  el('xpar0020', 'div', { class: 'par-block' }, [{ node: 'text', text: 'Block' }]),
  { node: 'use', id: 'xpar0021', component: 'stat', args: {}, attrs: [{ name: 'class', value: 'par-use' }], children: [] },
]), 0);

// Groupes de jumeaux : [nom, [[libellé, sélecteur dans le canevas], …], endroits comparés].
// L'onglet Réglages est fondu dans Styles (D-69) : Styles le couvre.
const ALL = ['styles', 'interactions', 'bar', 'menu'];
const GROUPS = [
  ['image', [['written <img>', '.par-img-w'], ['optimised {% image %}', '.par-img-o'], ['written <picture>', '.par-pic-w']], ALL],
  ['image in a link', [['written <img>', '.par-limg-w'], ['optimised {% image %}', '.par-limg-o']], ALL],
  // Un composant a ses propriétés dans Styles : seuls Interactions, la barre et le menu se comparent.
  ['block', [['written block', '.par-block'], ['component use', '.par-use']], ['interactions', 'bar', 'menu']],
];

// ---------------------------------------------------------------------------------------------- Relevés
const browser = await chromium.launch();
let page = null;
try {
  page = await browser.newPage({ viewport: { width: 1440, height: 1000 } });
  const errors = [];
  page.on('pageerror', (e) => errors.push(e.message));
  page.on('console', (m) => { if (m.type() === 'error' && /panicked/.test(m.text())) errors.push(m.text().slice(0, 300)); });
  await page.addInitScript(mock);
  // Mode par défaut de l'application : sans les classes (D-178, D-207) ; PARITY_CLASSES=1 : avec.
  const simple = process.env.PARITY_CLASSES === '1' ? '' : '&simple=1';
  const url = `${ui.replace(/\/$/, '')}/#lang=en&theme=${process.env.REVEL_THEME || 'dark'}${simple}&bridge=${encodeURIComponent(bridge)}`;
  const w = (ms = 350) => page.waitForTimeout(ms);
  const frame = () => page.frames().find((f) => f.url().includes('rv='));
  await page.goto(url);
  await page.click('.site-open');
  await page.waitForSelector('iframe.canvas-frame');
  await until(() => frame()?.evaluate(() => document.readyState === 'complete' && !!document.querySelector('.par-zone')), 20000);
  await w(900);
  const later = page.locator('.dialog .btn', { hasText: /^Not now$/ });
  if (await later.count()) { await later.first().click(); await w(300); }

  // Inventaire d'un onglet : outils proposés (familles, sections, champs, boutons), sans les valeurs.
  const inventory = async (panel) => {
    const tab = page.locator(`.dock-tab[data-panel="${panel}"]`);
    if (!(await tab.count())) return null;
    await tab.first().click(); await w(450);
    return page.$$eval(`.dock-panel[data-panel="${panel}"]`, (roots) => {
      const out = new Set();
      const txt = (e) => (e.textContent || '').replace(/\s+/g, ' ').trim().slice(0, 60);
      // Masqué (`hidden`) : absent ; un volet replié compte (ses réglages existent).
      const shown = (e) => !e.closest('[hidden]');
      for (const root of roots) {
        for (const e of [...root.querySelectorAll('[data-family],[data-role],[data-action],[data-zoom],[data-prop],[data-section]')].filter(shown)) {
          for (const k of ['family', 'role', 'action', 'zoom', 'prop', 'section']) if (e.dataset[k]) out.add(`${k}:${e.dataset[k]}`);
        }
        // Libellés (champs, rubriques, volets) et commandes nommées, sans les noms propres aux
        // jumeaux (classes `par-…`, textes alternatifs) : seuls les outils se comparent.
        const own = (t) => t.replace(/\bpar[- ][\w -]*/gi, '‹name›');
        const LABELS = '.label, .style-label-text, .style-fold-label, .panel-title, .section-title, .anim-title, .group-title, .tool-head, summary, legend, h3, h4';
        for (const e of [...root.querySelectorAll(LABELS)].filter(shown)) {
          const t = own(txt(e)); if (t) out.add(`label:${t}`);
        }
        for (const e of [...root.querySelectorAll('[aria-label]')].filter(shown)) {
          out.add(`control:${own(e.getAttribute('aria-label'))}`);
        }
        for (const e of [...root.querySelectorAll('[role="radio"], [role="tab"], .segmented button')].filter(shown)) {
          const t = own(txt(e)); if (t) out.add(`choice:${t}`);
        }
      }
      return [...out].sort();
    });
  };
  // Ordre des rubriques et des champs de Styles (libellés dans l'ordre de la page).
  const order = async () => page.$$eval('.dock-panel[data-panel="styles"]', (roots) => {
    const own = (t) => t.replace(/\bpar[- ][\w -]*/gi, '‹name›');
    const LABELS = '.label, .style-label-text, .style-fold-label, .panel-title, .section-title, summary';
    return roots.flatMap((r) => [...r.querySelectorAll(LABELS)].filter((e) => !e.closest('[hidden]'))
      .map((e) => own((e.textContent || '').replace(/\s+/g, ' ').trim().slice(0, 60))).filter(Boolean));
  });
  // Barre de l'élément choisi et menu du clic droit sur le canevas.
  const toolbar = async () => page.$$eval('.canvas-area [data-action], .canvas-area button[aria-label], .sel-bar button, .element-bar button', (l) =>
    [...new Set(l.filter((e) => !e.closest('.dock-panel') && e.getClientRects().length).map((e) => `bar:${e.dataset.action || e.getAttribute('aria-label')}`))].sort()).catch(() => []);
  const contextMenu = async (sel) => {
    const f = frame();
    await f.click(sel, { button: 'right', force: true, position: { x: 8, y: 8 } }).catch(() => {});
    await w(500);
    const items = await page.$$eval('.ctx-menu [role="menuitem"], .ctx-menu button', (l) => [...new Set(l.map((e) => `menu:${(e.textContent || '').replace(/\s+/g, ' ').trim()}`))].sort()).catch(() => []);
    await page.keyboard.press('Escape'); await w(250);
    return items;
  };
  const probe = async (sel, shotName) => {
    const f = frame();
    await f.$eval(sel, (e) => e.scrollIntoView({ block: 'center' }));
    await w(300);
    await f.click(sel, { force: true, position: { x: 8, y: 8 } }); await w(700);
    const out = {};
    for (const p of ['styles', 'interactions']) {
      out[p] = await inventory(p);
      if (p === 'styles') out.order = await order();
      if (shots && shotName && p === 'styles' && out[p]) {
        await page.locator(`.dock-panel[data-panel="styles"]`).first().screenshot({ path: `${shots}/${shotName}-styles.png` }).catch(() => {});
      }
    }
    out.bar = await toolbar();
    out.menu = await contextMenu(sel);
    // La sélection doit rester celle visée (le clic droit peut choisir autre chose).
    return out;
  };

  for (const [group, twins, wheres] of GROUPS) {
    const seen = [];
    for (const [label, sel] of twins) {
      const inv = await probe(sel, `${group.replace(/\W+/g, '-')}-${label.replace(/\W+/g, '-')}`);
      if (shots) await page.screenshot({ path: `${shots}/${group.replace(/\W+/g, '-')}-${label.replace(/\W+/g, '-')}.png` });
      seen.push([label, inv]);
      if (process.env.PARITY_DUMP === '1') console.log(`   ${group} · ${label}\n${JSON.stringify(inv, null, 1)}`);
    }
    for (const where of wheres) {
      const all = new Set(seen.flatMap(([, inv]) => inv[where] || []));
      // Relevé vide (sélection ratée, onglet absent) : la comparaison ne prouverait rien. La barre
      // de l'élément peut être vide.
      if (where !== 'bar') {
        const empty = seen.filter(([, inv]) => !(inv[where] || []).length).map(([l]) => l);
        check(`${group} › ${where}: tools found for every kind`, empty.length === 0, empty.join(', '));
      }
      const gaps = [];
      for (const [label, inv] of seen) {
        const have = new Set(inv[where] || []);
        for (const t of all) {
          if (have.has(t)) continue;
          const key = `${group}|${where}|${t}`;
          if (ALLOWED[key] || ALLOWED[`${key}|${label}`]) continue;
          gaps.push(`${label} lacks ${t}`);
        }
      }
      check(`${group} › ${where}: same tools for every kind`, gaps.length === 0, gaps.slice(0, 40).join(' ; '));
    }
    // Mêmes rubriques dans le même ordre (libellés communs à tous les jumeaux).
    if (wheres.includes('styles')) {
      const common = seen.map(([, inv]) => inv.order || []).reduce((a, b) => a.filter((x) => b.includes(x)));
      const seqs = seen.map(([l, inv]) => [l, (inv.order || []).filter((x) => common.includes(x)).filter((x, i, a) => a.indexOf(x) === i)]);
      const ref = JSON.stringify(seqs[0][1]);
      const off = seqs.filter(([, q]) => JSON.stringify(q) !== ref).map(([l, q]) => `${l}: ${q.join(' › ')}`);
      check(`${group} › styles: same order for every kind`, off.length === 0, off.length ? `${seqs[0][0]}: ${seqs[0][1].join(' › ')} · ${off.join(' · ')}` : '');
    }
  }
  // ------------------------------------------------------------------ Même effet sur le site
  // Les mêmes réglages faits dans l'interface sur chaque jumeau donnent la même image publiée :
  // agrandie au clic, animation d'apparition, cadrage, thème, identifiant (aperçu = site produit).
  const STY = '.dock-panel[data-panel="styles"]';
  const select = async (sel) => {
    const f = frame();
    await f.$eval(sel, (e) => e.scrollIntoView({ block: 'center' }));
    await w(250);
    await f.click(sel, { force: true, position: { x: 8, y: 8 } }); await w(700);
  };
  const settle = async (name, act) => { try { await act(); return null; } catch (e) { return `${name}: ${e.message.split('\n')[0].slice(0, 90)}`; } };
  const apply = async (sel, k) => {
    const fails = [];
    await select(sel);
    await page.click('.dock-tab[data-panel="styles"]'); await w(400);
    fails.push(await settle('on click', async () => { await page.selectOption(`${STY} .click-section .click-action`, 'zoom', { timeout: 3000 }); await w(700); }));
    fails.push(await settle('crop', async () => {
      await page.$eval(`${STY} [data-role="crop-zoom-panel"]`, (r) => { r.value = '150'; r.dispatchEvent(new Event('input', { bubbles: true })); r.dispatchEvent(new Event('change', { bubbles: true })); });
      await w(700);
    }));
    // Style réglé sur l'élément (sans classes : classe propre créée pour lui, D-178).
    fails.push(await settle('opacity', async () => {
      await page.$eval(`${STY} input[type="range"][aria-label="Opacity"]`, (r) => { r.value = '60'; r.dispatchEvent(new Event('input', { bubbles: true })); r.dispatchEvent(new Event('change', { bubbles: true })); });
      await w(800);
    }));
    fails.push(await settle('advanced', async () => {
      const adv = page.locator(`${STY} details.advanced-settings`);
      if (!(await adv.evaluate((d) => d.open))) { await adv.locator('summary').click(); await w(300); }
      await page.selectOption(`${STY} [data-role="scheme-only"]`, 'dark', { timeout: 3000 }); await w(600);
      const id = page.locator(`${STY} details.advanced-settings .field`, { hasText: 'Identifier' }).locator('input');
      await id.fill(`par-id-${k}`, { timeout: 3000 }); await id.press('Enter'); await w(600);
    }));
    await page.click('.dock-tab[data-panel="interactions"]'); await w(400);
    fails.push(await settle('appear', async () => { await page.click('button[aria-label="Add an animation: Appear"]', { timeout: 3000 }); await w(700); }));
    return fails.filter(Boolean);
  };
  const outcome = [];
  for (const [k, [label, sel, alt]] of [['w', ['written <img>', '.par-img-w', 'Written']], ['o', ['optimised {% image %}', '.par-img-o', 'Optimised']]]) {
    const fails = await apply(sel, k);
    check(`same settings applied through the interface · ${label}`, fails.length === 0, fails.join(' ; '));
    outcome.push([label, alt]);
  }
  await page.click('.preview-split .split-main'); await w(2500);
  const pf = await until(async () => {
    for (const x of page.frames()) {
      if (x === page.mainFrame() || x.url().includes('rv=')) continue;
      if (await x.$('.par-zone').catch(() => null)) return x;
    }
    return null;
  }, 15000);
  if (!pf) check('preview of the page', false);
  else {
    const seen = [];
    for (const [label, alt] of outcome) {
      const got = await pf.$eval(`img[alt="${alt}"]`, (img) => {
        const keep = ['data-revel-on', 'data-revel-appear', 'data-revel-scheme-only', 'id'];
        const o = {};
        for (const n of keep) if (img.hasAttribute(n)) o[n] = n === 'id' ? img.id.replace(/-[wo]$/, '') : img.getAttribute(n);
        o.crop = /object-position/.test(img.getAttribute('style') || '');
        o.opacity = getComputedStyle(img).opacity;
        return o;
      }).catch((e) => ({ error: e.message.slice(0, 80) }));
      seen.push([label, got]);
    }
    if (shots) await page.screenshot({ path: `${shots}/outcome-preview.png` });
    const [a, b] = seen.map(([, g]) => JSON.stringify(g));
    check('published image: same result for both kinds (on click, appear, crop, theme, id, opacity)', a === b && /data-revel-on/.test(a) && /data-revel-appear/.test(a) && /"crop":true/.test(a) && /scheme-only/.test(a) && /"id"/.test(a) && /"opacity":"0.6"/.test(a), seen.map(([l, g]) => `${l}: ${JSON.stringify(g)}`).join(' · '));
    await page.click('.preview-split .split-main').catch(() => {}); await w(800);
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
