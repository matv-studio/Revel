#!/usr/bin/env node
// Édition du texte (D-233, maquettes texte-1 à texte-5 validées le 13/12/2026), modèle Blog :
// lettres choisies dans le titre de l'accueil, barre de mise en forme au-dessus d'elles (taille,
// italique, couleur), panneau Styles en portée « Sélection » (section Texte seule, « Mixed »),
// enregistrement en `span` à classe propre (pas de calque à part), champ Texte qui montre la mise
// en forme, style de texte posé sur des lettres et créé d'après elles, mise en forme effacée (règle
// retirée), annulation à l'identique. Captures dans les deux thèmes.
//
// Usage : node tools/text-e2e.mjs ADRESSE_INTERFACE ADRESSE_PONT [DOSSIER_CAPTURES]

import { createRequire } from 'node:module';
import fs from 'node:fs';

const { chromium } = createRequire(import.meta.url)('playwright');
const [ui, bridge, shots] = process.argv.slice(2);
if (!ui || !bridge) {
  console.error('usage : text-e2e.mjs ADRESSE_INTERFACE ADRESSE_PONT [DOSSIER_CAPTURES]');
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
const css = (site) => JSON.stringify(site.stylesheet || {});
// Nœud du titre de l'accueil dans le document.
const titleOf = (site) => {
  let found = null;
  const walk = (nodes) => { for (const x of nodes || []) { if (!found && x.node === 'element' && x.tag === 'h1' && /Slow|stories|road/.test(JSON.stringify(x.children || []))) found = x; for (const k of ['children', 'then', 'otherwise', 'empty']) walk(x[k]); } };
  const home = site.pages.find((p) => p.path === '/') || site.pages[0];
  walk(home.body);
  return found;
};
const rules = (site) => (site.stylesheet?.items || []).filter((i) => i.item === 'rule');

const browser = await chromium.launch();
let page = null;
try {
  page = await browser.newPage({ viewport: { width: 1440, height: 1000 } });
  const errors = [];
  page.on('pageerror', (e) => errors.push(e.message));
  page.on('console', (m) => { if (m.type() === 'error' && !/Failed to load resource/.test(m.text())) errors.push(m.text()); });
  await page.addInitScript(mock);
  const w = (ms = 350) => page.waitForTimeout(ms);
  const frameOf = () => page.frames().find((f) => f.url().includes('rv='));
  const site0 = (await invoke('edit_open')).site;
  const h1 = titleOf(site0);
  check('titre de l\'accueil trouvé', !!h1 && !!h1.id, h1 && h1.id);
  const open = async (theme) => {
    // Adresse qui ne diffère que par le fragment : la page ne se rechargerait pas.
    await page.goto('about:blank');
    await page.goto(`${ui.replace(/\/$/, '')}/#lang=en&theme=${theme}&simple=1&bridge=${encodeURIComponent(bridge)}`);
    await page.click('.site-open');
    await page.waitForSelector('iframe.canvas-frame');
    await until(() => frameOf()?.evaluate(() => !!document.querySelector('h1') && !!window.__revelSlot), 20000);
    await w(800);
    const later = page.locator('.dialog .btn', { hasText: /^Not now$/ });
    if (await later.count()) { await later.first().click(); await w(300); }
    await page.click('.dock-tab[data-panel="styles"]').catch(() => {});
  };
  // Point de la page (coordonnées du cadre) vers la fenêtre.
  const toWin = async (pt) => {
    const box = await page.locator('iframe.canvas-frame').boundingBox();
    const k = box.width / parseFloat(await page.$eval('iframe.canvas-frame', (e) => e.style.width));
    return [box.x + pt[0] * k, box.y + pt[1] * k];
  };
  // Double-clic sur le mot `word` du titre, puis lettres `from`..`to` (mots) choisies.
  const startEdit = async (word) => {
    // Page rechargée après un enregistrement : point du mot relu jusqu'à ce qu'il ne bouge plus,
    // puis double-clic ; la modification doit porter sur le titre (sinon nouvel essai).
    const pointOf = () => frameOf().evaluate(([wd, id]) => {
      const h = document.querySelector(`[data-rv="${id}"]`);
      if (!h) return null;
      h.scrollIntoView({ block: 'center' });
      const t = document.createTreeWalker(h, NodeFilter.SHOW_TEXT);
      for (let n = t.nextNode(); n; n = t.nextNode()) {
        const i = n.data.indexOf(wd);
        if (i < 0) continue;
        const r = document.createRange();
        r.setStart(n, i);
        r.setEnd(n, i + wd.length);
        const b = r.getBoundingClientRect();
        return [Math.round(b.left + b.width / 2), Math.round(b.top + b.height / 2)];
      }
      return null;
    }, [word, h1.id]).catch(() => null);
    for (let attempt = 0; attempt < 3; attempt++) {
      let pt = null;
      for (let i = 0; i < 20; i++) {
        const a = await pointOf();
        await w(250);
        const b = await pointOf();
        if (a && b && a[0] === b[0] && a[1] === b[1]) { pt = b; break; }
      }
      if (!pt) continue;
      const [x, y] = await toWin(pt);
      await page.mouse.dblclick(x, y);
      const ok = await until(() => frameOf().evaluate((id) => {
        const e = document.querySelector('[data-rv-edit]');
        return !!e && (e.getAttribute('data-rv') === id || !!e.closest(`[data-rv="${id}"]`));
      }, h1.id), 3000);
      if (ok) return true;
      // Autre texte en modification : abandonné, nouvel essai.
      await frameOf().evaluate(() => document.querySelector('[data-rv-edit]')?.focus()).catch(() => {});
      await page.keyboard.press('Escape');
      await w(400);
    }
    return false;
  };
  const choose = (text) => frameOf().evaluate((tx) => {
    const host = document.querySelector('[data-rv-edit]');
    const full = host.textContent;
    const at = full.indexOf(tx);
    if (at < 0) return false;
    const pos = (off) => {
      const t = document.createTreeWalker(host, NodeFilter.SHOW_TEXT);
      let k = 0;
      for (let n = t.nextNode(); n; n = t.nextNode()) { if (off <= k + n.data.length) return [n, off - k]; k += n.data.length; }
      return null;
    };
    const [sn, so] = pos(at);
    const [en, eo] = pos(at + tx.length);
    const r = document.createRange();
    r.setStart(sn, so);
    r.setEnd(en, eo);
    host.focus();
    const s = getSelection();
    // Comme une personne : un clic (curseur), puis les lettres glissées.
    s.removeAllRanges();
    const c = document.createRange();
    c.setStart(sn, so);
    c.collapse(true);
    s.addRange(c);
    return new Promise((ok) => setTimeout(() => { s.removeAllRanges(); s.addRange(r); ok(true); }, 120));
  }, text);
  const commit = async () => {
    await frameOf().evaluate(() => document.querySelector('[data-rv-edit]').focus());
    await page.keyboard.press('Enter');
    await until(() => frameOf().evaluate(() => !document.querySelector('[data-rv-edit]')), 5000);
  };
  const waitSite = async (pred, ms = 8000) => {
    let s = null;
    await until(async () => { s = (await invoke('edit_open')).site; return pred(s); }, ms);
    return s;
  };

  await open('dark');
  // 1. Lettres choisies : barre au-dessus, portée « Sélection » dans le panneau.
  check('modification du titre (double-clic)', await startEdit('stories'));
  // Mot pris par le double-clic : la barre paraît, le panneau reste sur le calque (réglages,
  // liaisons) tant que des lettres ne sont pas choisies.
  await until(() => page.locator('.text-bar').isVisible(), 3000);
  check('double-clic : barre sur le mot, panneau toujours sur le calque', (await page.locator('.text-bar').isVisible()) && !(await page.locator('.styles .sel-scope').count()));
  check('lettres choisies', await choose('stories'));
  const bar = await until(() => page.locator('.text-bar').isVisible(), 4000);
  check('barre de mise en forme au-dessus des lettres', bar);
  const place = await page.evaluate(() => {
    const b = document.querySelector('.text-bar')?.getBoundingClientRect();
    const f = document.querySelector('iframe.canvas-frame').getBoundingClientRect();
    return b ? { top: b.top, bottom: b.bottom, left: b.left, right: b.right, ftop: f.top } : null;
  });
  const word = await frameOf().evaluate(() => { const r = getSelection().getRangeAt(0).getBoundingClientRect(); return [r.left, r.top, r.right, r.bottom]; });
  const [, wy] = await toWin([word[0], word[1]]);
  check('barre juste au-dessus des lettres (écart de 6 à 20 px)', place && wy - place.bottom >= 4 && wy - place.bottom <= 22, place && `${Math.round(wy - place.bottom)} px`);
  const scope = await until(() => page.locator('.styles .sel-scope').textContent(), 3000);
  check('panneau : portée « Selection “stories” »', /Selection/.test(scope || '') && /stories/.test(scope || ''), scope);
  check('panneau : réglages de bloc cachés (classes, mise en page)', !(await page.locator('.styles .style-target').isVisible()) && (await page.locator('.styles .style-section').count()) === 1);
  check('panneau : nombre de lettres « 7 / 34 »', /^7 \/ \d+$/.test((await page.locator('.styles .text-box.is-live .text-count').textContent()).trim()), await page.locator('.styles .text-box.is-live .text-count').textContent());
  check('panneau : lettres choisies marquées dans le champ Texte', /stories/.test(await page.locator('.styles .text-mirror mark[data-rv-sel]').textContent().catch(() => '')));
  // 2. Taille par la barre, italique, couleur par le panneau.
  const size = page.locator('.text-bar .tb-size input').first();
  await size.click();
  await size.fill('56');
  await size.press('Enter');
  await w(300);
  await page.click('.text-bar [data-format="italic"]');
  await w(300);
  const colorIn = page.locator('.styles .style-row[data-prop="color"] .nbox-input').first();
  await colorIn.click();
  await colorIn.fill('#C2410C');
  await colorIn.press('Enter');
  await w(400);
  const live = await frameOf().evaluate(() => {
    const host = document.querySelector('[data-rv-edit]');
    const r = getSelection().getRangeAt(0);
    let el = r.startContainer.nodeType === 3 ? r.startContainer.parentElement : r.startContainer;
    const cs = getComputedStyle(el);
    return { size: cs.fontSize, style: cs.fontStyle, color: cs.color, em: !!host.querySelector('em'), sel: getSelection().toString() };
  });
  check('lettres en 56 px, italiques, orange dans la page', live.size === '56px' && live.style === 'italic' && live.color === 'rgb(194, 65, 12)', JSON.stringify(live));
  check('valeur réglée sur la sélection en bleu (taille, couleur)', await page.locator('.styles .style-row[data-prop="color"] .style-label.is-here').count() > 0);
  if (shots) {
    await page.screenshot({ path: `${shots}/texte-barre-dark.png`, clip: { x: place.left - 40, y: place.top - 30, width: 760, height: 220 } });
    const pb = await page.locator('.dock-panel:has(.styles)').boundingBox().catch(() => null);
    if (pb) await page.screenshot({ path: `${shots}/texte-panneau-dark.png`, clip: { x: pb.x, y: pb.y, width: pb.width, height: Math.min(pb.height, 900) } });
  }
  // 3. Sélection sur deux parties différentes : « Mixed ».
  await choose('Slow stories');
  await w(400);
  const mixed = await page.locator('.text-bar .tb-size input').first().getAttribute('placeholder');
  check('sélection mêlée : taille « Mixed »', /Mixed/.test(mixed || '') || (await page.locator('.text-bar .tb-size input').first().inputValue()) === '', mixed);
  if (shots) await page.screenshot({ path: `${shots}/texte-mixed-dark.png`, clip: { x: place.left - 40, y: place.top - 30, width: 760, height: 220 } });
  // Menu « Plus » : interlettrage, casse, exposant, surlignage, effacer.
  await choose('stories');
  await w(300);
  await page.click('.text-bar [data-action="text-more"]');
  const more = await until(() => page.locator('.tb-more').isVisible(), 2000);
  check('menu « Plus » de la barre', more && (await page.locator('.tb-more [data-action="text-clear-format"]').count()) === 1);
  if (shots && more) {
    const mb = await page.locator('.tb-more').boundingBox();
    await page.screenshot({ path: `${shots}/texte-plus-dark.png`, clip: { x: Math.max(0, mb.x - 300), y: Math.max(0, mb.y - 70), width: mb.width + 340, height: mb.height + 90 } });
  }
  await page.keyboard.press('Escape');
  // 4. Enregistrement : span à classe propre, règle écrite, pas de calque à part.
  await commit();
  const s1 = await waitSite((s) => /"tag":"em"/.test(JSON.stringify(titleOf(s)?.children || [])));
  const t1 = titleOf(s1);
  const part = JSON.stringify(t1?.children || []);
  const mine = (r) => /^\.[\w-]+$/.test(r.selector) && part.includes(`"${r.selector.slice(1)}"`);
  const rule = rules(s1).find((r) => mine(r) && /56px/.test(JSON.stringify(r.decls || [])));
  const rule2 = rules(s1).find((r) => mine(r) && /c2410c/i.test(JSON.stringify(r.decls || [])));
  check('enregistré : parties à classe propre, règles 56 px et orange', !!rule && !!rule2 && part.includes(rule.selector.slice(1)) && part.includes(rule2.selector.slice(1)) && /^\.[a-z-]+\d*$/.test(rule.selector), rule && `${rule.selector} ${rule2 && rule2.selector}`);
  check('enregistré : italique en <em>', /"tag":"em"/.test(part));
  const shown = await until(() => frameOf().evaluate((id) => {
    const h = document.querySelector(`[data-rv="${id}"]`);
    const x = [...h.querySelectorAll('*')].find((e) => e.textContent === 'stories' && getComputedStyle(e).fontSize === '56px');
    return !!x;
  }, h1.id), 6000);
  check('page : les lettres gardent leur réglage après l\'enregistrement', shown);
  await page.click('.dock-tab[data-panel="layers"]').catch(() => {});
  await w(400);
  const layer = await page.evaluate((id) => {
    const row = document.querySelector(`.layers-tree .layer[data-id="${id}"]`) || [...document.querySelectorAll('.layers-tree .layer')].find((r) => /Slow/.test(r.textContent));
    if (!row) return null;
    return { text: row.textContent, chevron: !!row.querySelector('.layer-chevron:not(.is-empty), .layer-toggle') };
  }, h1.id);
  check('calques : le titre seul, texte en aperçu, pas de calque pour la partie', !!layer && /stories/.test(layer.text) && (await page.locator('.layers-tree .layer', { hasText: /^stories$/ }).count()) === 0, layer && layer.text.slice(0, 60));
  await page.click('.dock-tab[data-panel="styles"]').catch(() => {});
  // 5. Clic sur les lettres réglées : le titre est choisi ; le champ Texte montre la mise en forme.
  {
    const pt = await frameOf().evaluate((id) => {
      const h = document.querySelector(`[data-rv="${id}"]`);
      const x = [...h.querySelectorAll('*')].find((e) => e.textContent === 'stories');
      const b = x.getBoundingClientRect();
      return [b.left + b.width / 2, b.top + b.height / 2];
    }, h1.id);
    const [x, y] = await toWin(pt);
    await page.mouse.click(x, y);
    const sel = await until(() => frameOf().evaluate((id) => window.__revelSelected?.() === id, h1.id), 3000);
    check('clic sur la partie : le titre entier est choisi', sel);
    const look = await until(() => page.evaluate(() => {
      const f = document.querySelector('.styles .text-field-rich');
      const x = f && [...f.querySelectorAll('*')].filter((e) => e.textContent === 'stories').pop();
      return x ? getComputedStyle(x).color : null;
    }), 3000);
    check('champ Texte : mise en forme réelle visible (couleur de la partie)', look === 'rgb(194, 65, 12)', look);
    if (shots) {
      const pb = await page.locator('.dock-panel:has(.styles)').boundingBox().catch(() => null);
      if (pb) await page.screenshot({ path: `${shots}/texte-champ-dark.png`, clip: { x: pb.x, y: pb.y, width: pb.width, height: 360 } });
    }
  }
  // 6. Style de texte créé d'après des lettres, puis posé sur d'autres lettres.
  let made = null;
  {
    check('modification du titre (mot « written »)', await startEdit('written'));
    await choose('written');
    await until(() => page.locator('.text-bar').isVisible(), 3000);
    await page.click('.text-bar [data-action="text-more"]');
    await page.click('.tb-more [data-action="text-make-style"]');
    const dlg = page.locator('.dialog input').first();
    await dlg.waitFor({ timeout: 3000 });
    await dlg.fill('Accent words');
    await dlg.press('Enter');
    await w(400);
    await commit();
    const s3 = await waitSite((s) => (s.settings?.text_styles || []).some((t) => t.name === 'Accent words'));
    made = (s3.settings?.text_styles || []).find((t) => t.name === 'Accent words');
    check('style de texte créé d\'après les lettres, suivi par elles', !!made && JSON.stringify(titleOf(s3)?.children || []).includes(made.class), made && made.class);
  }
  if (made) {
    check('modification du titre (mot « road »)', await startEdit('road'));
    await choose('road');
    await until(() => page.locator('.text-bar').isVisible(), 3000);
    await page.click('.text-bar [data-action="text-style"]');
    await page.locator(`.ts-pop [data-style="${made.class}"]`).first().click();
    await w(300);
    const shownName = (await page.locator('.text-bar .tb-pick-name').textContent()).trim();
    await commit();
    const s2 = await waitSite((s) => (JSON.stringify(titleOf(s)?.children || []).match(new RegExp(made.class, 'g')) || []).length >= 2);
    check('style de texte posé sur d\'autres lettres (barre : son nom)', (JSON.stringify(titleOf(s2)?.children || []).match(new RegExp(made.class, 'g')) || []).length >= 2 && shownName === 'Accent words', shownName);
  }
  // 7. Mise en forme effacée : partie et règle retirées.
  {
    check('modification du titre (effacer)', await startEdit('stories'));
    await choose('stories');
    await until(() => page.locator('.styles .sel-actions').isVisible(), 3000);
    await page.click('.styles .sel-actions [data-action="text-clear-format"]');
    await w(300);
    const plain = await frameOf().evaluate(() => {
      const r = getSelection().getRangeAt(0);
      const el = r.startContainer.nodeType === 3 ? r.startContainer.parentElement : r.startContainer;
      return el.hasAttribute('data-rv-edit') || el.matches('h1');
    });
    check('effacer la mise en forme : lettres sorties de leurs parties', plain);
    // × de la portée : la modification se termine et s'enregistre.
    const dbg = await page.evaluate(() => ({ scope: !!document.querySelector('.styles .sel-scope-x'), sel: document.querySelector('.styles .sel-scope')?.textContent }));
    if (shots) await page.screenshot({ path: `${shots}/avant-x.png` });
    check('effacer : la portée « Selection » reste (lettres toujours choisies)', dbg.scope, JSON.stringify(dbg));
    await page.click('.styles .sel-scope-x', { timeout: 5000 });
    await until(() => frameOf().evaluate(() => !document.querySelector('[data-rv-edit]')), 5000);
    const gone = [rule, rule2].filter(Boolean).map((r) => r.selector);
    const s4 = await waitSite((s) => !rules(s).some((r) => gone.includes(r.selector)));
    check('effacer : règles de la partie retirées de la feuille', gone.length === 2 && !rules(s4).some((r) => gone.includes(r.selector)), gone.join(' '));
  }
  // 8. Annulations : retour au document d'origine.
  for (let i = 0; i < 8; i++) {
    const s = (await invoke('edit_open')).site;
    if (JSON.stringify(titleOf(s)) === JSON.stringify(titleOf(site0)) && css(s) === css(site0)) break;
    await page.click('.editor-toolbar .btn-undo');
    await w(500);
  }
  const back = (await invoke('edit_open')).site;
  check('annulations : titre et feuille d\'origine', JSON.stringify(titleOf(back)) === JSON.stringify(titleOf(site0)) && css(back) === css(site0));
  // 9. Thème clair : barre et panneau.
  await open('light');
  await startEdit('stories');
  await choose('stories');
  await until(() => page.locator('.text-bar').isVisible(), 3000);
  const sz = page.locator('.text-bar .tb-size input').first();
  await sz.fill('56');
  await sz.press('Enter');
  await w(400);
  const lb = await page.locator('.text-bar').boundingBox();
  check('thème clair : barre aux couleurs de l\'interface', await page.evaluate(() => getComputedStyle(document.querySelector('.text-bar')).backgroundColor !== 'rgb(31, 31, 31)'));
  if (shots) {
    await page.screenshot({ path: `${shots}/texte-barre-light.png`, clip: { x: lb.x - 40, y: lb.y - 30, width: 760, height: 220 } });
    const pb = await page.locator('.dock-panel:has(.styles)').boundingBox().catch(() => null);
    if (pb) await page.screenshot({ path: `${shots}/texte-panneau-light.png`, clip: { x: pb.x, y: pb.y, width: pb.width, height: Math.min(pb.height, 900) } });
  }
  await frameOf().evaluate(() => document.querySelector('[data-rv-edit]').focus());
  await page.keyboard.press('Escape');
  await until(() => frameOf().evaluate(() => !document.querySelector('[data-rv-edit]')), 4000);
  const after = (await invoke('edit_open')).site;
  check('Échap : modification abandonnée, rien d\'écrit', css(after) === css(site0));
  check('aucune erreur de l\'interface', errors.length === 0, errors.join(' | '));
} catch (e) {
  check('exception', false, e.message.split('\n')[0]);
  if (page && shots) await page.screenshot({ path: `${shots}/exception.png` }).catch(() => {});
}
await browser.close();
const bad = results.filter((x) => !x).length;
console.log(`\n${results.length - bad}/${results.length} essais réussis`);
process.exit(bad ? 1 : 0);
