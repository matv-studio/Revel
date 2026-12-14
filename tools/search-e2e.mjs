#!/usr/bin/env node
// Outil « Search » (D-237), de bout en bout, sur un site tiré du modèle « docs » :
// 1. assistants (MCP) : insert_preset "search" puis set_search, en portée Site (pages de la
//    collection, boutons de filtres tirés d'un champ), Liste (liste du CMS de la page, champs) et Page ;
// 2. interface : réglages de l'outil (portée, pages, allure, parties qui choisissent leur calque) ;
// 3. site construit (`revel build`) : index par langue, résultats au clavier (flèches, Entrée),
//    sections, surlignage, filtres et leurs nombres, adresse gardée (?q=), raccourci Ctrl K, fenêtre,
//    liste filtrée pendant la frappe et combinée aux filtres de liste, recherche dans la page
//    (compteur, suivant, Échap), « aucun résultat ».
//
// Usage : node tools/search-e2e.mjs ADRESSE_INTERFACE ADRESSE_PONT DOSSIER_DU_SITE BINAIRE_REVEL [DOSSIER_CAPTURES]
// Variables : REVEL_E2E_MCP (adresse MCP du pont), REVEL_MCP_TOKEN.
// Le site est une copie jetable (créée par `revel new … --template docs`) : l'essai le modifie.

import { createRequire } from 'node:module';
import { execFileSync } from 'node:child_process';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';

const { chromium } = createRequire(import.meta.url)('playwright');
const [ui, bridge, siteDir, revelBin, shots] = process.argv.slice(2);
const mcpUrl = process.env.REVEL_E2E_MCP;
const mcpToken = process.env.REVEL_MCP_TOKEN;
if (!ui || !bridge || !siteDir || !revelBin || !mcpUrl || !mcpToken) {
  console.error('usage : REVEL_E2E_MCP=… REVEL_MCP_TOKEN=… search-e2e.mjs ADRESSE_INTERFACE ADRESSE_PONT DOSSIER_DU_SITE BINAIRE_REVEL [DOSSIER_CAPTURES]');
  process.exit(2);
}
if (shots) fs.mkdirSync(shots, { recursive: true });
const mock = fs.readFileSync(new URL('../apps/revel-ui/dev/mock-tauri.js', import.meta.url), 'utf8');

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
    await new Promise((r) => setTimeout(r, 120));
  }
};
let rpc = 0;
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
        'io.modelcontextprotocol/clientInfo': { name: 'search-e2e', version: '1' },
        'io.modelcontextprotocol/clientCapabilities': {},
      },
    } }),
  });
  const j = await r.json();
  if (!j.result || j.result.isError) throw new Error(`MCP ${name} : ${JSON.stringify(j).slice(0, 400)}`);
  return j.result.content[0].text;
};
const invoke = async (cmd, args = {}) => {
  const r = await fetch(bridge.replace(/\/$/, '') + '/__revel/invoke/' + cmd, { method: 'POST', body: JSON.stringify(args) });
  return r.json();
};

// --- 1. Construction par l'assistant ---------------------------------------------------------
// Recherches de l'accueil, dans l'ordre du document (lu par le pont).
const searches = async () => {
  const o = await invoke('edit_open', {});
  const home = (o.site || o.Ok?.site || {}).pages?.find((x) => x.path === '/') || {};
  const out = [];
  const walk = (n) => {
    if (!n || typeof n !== 'object') return;
    if (Array.isArray(n)) { n.forEach(walk); return; }
    if (n.node === 'element' && (n.attrs || []).some((a) => a.name === 'data-revel-search')) out.push(n.id);
    for (const v of Object.values(n)) if (v && typeof v === 'object') walk(v);
  };
  walk(home.body);
  return out;
};
const page0 = await mcp('get_page', { url: '/' });
// Liste du CMS de l'accueil (modèle docs : sommaire des pages) ; ajoutée sinon.
if (!(await invoke('edit_open', {}).then((o) => JSON.stringify(o).includes('collections.docs')))) {
  await mcp('insert_preset', { preset: 'collection_list', page: '/' });
}
const known = await searches();
const insertSearch = async () => {
  await mcp('insert_preset', { preset: 'search', page: '/' });
  return (await searches()).find((id) => !known.includes(id) && (known.push(id), true));
};
const siteId = await insertSearch();
check('assistants : insert_preset "search" (portée Site par défaut)', !!siteId, page0.slice(0, 40).replace(/\s+/g, ' '));
const r1 = await mcp('set_search', { id: siteId, filter_field: 'section' });
check('assistants : set_search, boutons de filtres tirés du champ « section »', /filter buttons/.test(r1), r1);
await mcp('set_attributes', { id: siteId, attributes: { 'data-revel-search-param': 'q', 'data-revel-search-options': 'sections,excerpt,counts' } });

const listId = await insertSearch();
const r2 = await mcp('set_search', { id: listId, scope: 'list', list_collection: 'docs', fields: ['title', 'description'] });
check('assistants : set_search portée Liste reliée à la liste de « docs »', /scope list/.test(r2) && /list/.test(r2), r2);
await mcp('set_attributes', { id: listId, attributes: { 'data-revel-search-key': '/' } });

const pageId = await insertSearch();
// Boutons « List filters » de la page, à relier à la recherche de liste depuis l'interface.
await mcp('insert_preset', { preset: 'list_filters', page: '/' });
const r3 = await mcp('set_search', { id: pageId, scope: 'page', look: 'pill' });
check('assistants : set_search portée Page, allure Pastille', /scope page/.test(r3) && /look pill/.test(r3), r3);
await mcp('set_attributes', { id: pageId, attributes: { 'data-revel-search-key': 'none', 'data-revel-search-area': 'body' } });
// `null` retire l'attribut (il était écrit vide, D-242) ; un attribut absent est ignoré.
await mcp('set_attributes', { id: pageId, attributes: { 'data-essai': 'x' } });
const rm = await mcp('set_attributes', { id: pageId, attributes: { 'data-essai': null, 'data-absent': null } });
const after = await mcp('get_node', { id: pageId });
check('assistants : set_attributes, null retire l\'attribut, attribut absent ignoré', !/data-essai|data-absent/.test(after) && !/error|No /i.test(rm), rm);
const audit = await mcp('check_site', {});
check('assistants : check_site sans relevé sur les recherches', !/data-revel-search/.test(audit), audit.slice(0, 120).replace(/\s+/g, ' '));

// --- 2. Interface ---------------------------------------------------------------------------
const browser = await chromium.launch();
try {
  const page = await browser.newPage({ viewport: { width: 1440, height: 900 }, colorScheme: 'dark' });
  const uiErrors = [];
  page.on('pageerror', (e) => uiErrors.push(e.message));
  await page.addInitScript(mock);
  await page.goto(`${ui.replace(/\/$/, '')}/#lang=en&theme=dark&bridge=${encodeURIComponent(bridge)}`);
  await page.click('.site-open');
  await page.waitForSelector('iframe.canvas-frame');
  await page.waitForTimeout(2500);
  for (const t of ['Switch', 'Not now']) {
    const b = page.locator('.overlay .btn, .dialog .btn', { hasText: new RegExp('^' + t + '$') });
    if (await b.count()) { await b.first().click(); await page.waitForTimeout(1200); }
  }
  const frame = page.frameLocator('iframe.canvas-frame');
  // Choix de l'outil : clic sur son champ puis, dans le chemin de l'élément, l'élément deux niveaux
  // au-dessus (outil › boîte › champ).
  const selectTool = async (id) => {
    // Un autre élément choisi d'abord : les résultats d'une recherche du site choisie se replient.
    await frame.locator('h1').first().click();
    await page.waitForTimeout(200);
    await frame.locator(`[data-rv$="${id}"] [data-revel-part="field"]`).first().click({ position: { x: 6, y: 6 } });
    await page.waitForTimeout(300);
    const crumbs = page.locator('.editor-status .node-crumb');
    const n = await crumbs.count();
    if (n >= 3) await crumbs.nth(n - 3).click();
    return until(() => page.$('.search-settings'), 5000);
  };
  const ok = await selectTool(siteId);
  check('interface : réglages de la recherche en tête de Styles', !!ok);
  if (ok) {
    const rows = await page.$$eval('.search-settings [data-row]', (r) => r.map((x) => x.getAttribute('data-row')));
    check('interface : portée Site — pages, contenu, résultats, sections, extrait, boutons de filtres',
      ['search-in', 'search-pages', 'search-content', 'search-max', 'search-min', 'search-sections', 'search-excerpt', 'search-counts', 'search-key', 'search-param', 'search-placeholder', 'search-empty', 'search-preview'].every((k) => rows.includes(k))
        && !!(await page.$('.search-settings .search-linked')), rows.join(','));
    // Boutons de filtres : retirés par la croix, remis par « Add filter buttons » (menu des champs).
    await page.click('.search-settings .search-linked__x');
    const add = await until(() => page.$('.search-settings .search-add:not([disabled])'), 6000);
    let relinked = false;
    if (add) {
      await add.click();
      // Champ « section » du modèle (libellé « Rubrique » en français).
      const item = await until(async () => {
        for (const it of await page.$$('.ctx-menu .menu-item')) if (/Rubrique|Section/i.test(await it.textContent())) return it;
        return null;
      }, 3000);
      if (item) { await item.click(); relinked = !!(await until(() => page.$('.search-settings .search-linked'), 6000)); }
    }
    check('interface : boutons de filtres retirés puis remis (menu des champs des pages)', relinked);
    const lang = await page.$eval('.search-settings .search-lang', (e) => e.textContent.trim()).catch(() => '');
    check('interface : aperçu avec la langue montrée', /^[A-Z]{2}/.test(lang), lang);
    const pagesOpts = await page.$$eval('.search-settings [data-row="search-pages"] option', (o) => o.map((x) => x.textContent));
    check('interface : « Pages » propose tout le site, la collection et une adresse', pagesOpts.length === 3, pagesOpts.join(' | '));
    const tiles = await page.$$eval('.search-look .skin-tile', (t) => t.map((x) => x.getAttribute('data-look')));
    check('interface : quatre allures en vignettes', tiles.join() === 'field,line,pill,window', tiles.join());
    const tip = await page.$eval('.search-settings [data-row="search-in"]', (e) => e.getAttribute('title'));
    check('interface : info-bulles sur les libellés (pas de phrase visible)', tip && tip.length > 10, tip);
    if (shots) await page.screenshot({ path: path.join(shots, 'recherche-site-dark.png') });
    // Allure Fenêtre : un bouton d'ouverture ajouté, la boîte passe en fenêtre ; annulé ensuite.
    await page.click('.search-look .skin-tile[data-look="window"]');
    const win = await until(() => frame.locator(`[data-rv$="${siteId}"] [data-revel-part="open"]`).count(), 6000);
    check('interface : allure Fenêtre ajoute le bouton d\'ouverture', win >= 1);
    await page.keyboard.press('Control+z');
    const back = await until(async () => (await frame.locator(`[data-rv$="${siteId}"] [data-revel-part="open"]`).count()) === 0, 6000);
    check('interface : annulation de l\'allure', !!back);
    // Parties : un clic choisit le calque.
    await until(() => page.$('.search-look .search-part[data-part="results"]'), 4000);
    const chip = await page.$('.search-look .search-part[data-part="results"]');
    if (chip) {
      await chip.click();
      const sel = await until(async () => {
        const t = await page.$eval('.editor-status .node-crumb.is-on', (c) => c.dataset.tech).catch(() => '');
        return t && !(await page.$('.search-settings')) ? t : false;
      }, 4000);
      check('interface : la partie « Résultats » choisit son calque', !!sel, String(sel));
    } else check('interface : parties listées (Résultats)', false);
    // Portée Liste.
    const okL = await selectTool(listId);
    const lrows = okL && await page.$$eval('.search-settings [data-row]', (x) => x.map((y) => y.getAttribute('data-row')));
    check('interface : portée Liste — liste, champs, surlignage, filtres de liste',
      lrows && ['search-list', 'search-fields', 'search-highlight'].every((k) => lrows.includes(k)) && !!(await page.$('.search-settings .search-add')), String(lrows));
    const chosen = okL && await page.$eval('.search-settings [data-row="search-list"] select', (s) => s.value).catch(() => '');
    check('interface : la liste reliée est choisie dans « List »', !!chosen, String(chosen));
    // Filtres de liste de la page reliés par « Link list filters » : ligne reliée et combinaison.
    const linkBtn = await until(() => page.$('.search-settings .search-add:not([disabled])'), 4000);
    let listLinked = false;
    if (linkBtn) {
      await linkBtn.click();
      const item = await until(() => page.$('.ctx-menu .menu-item'), 3000);
      if (item) {
        await item.click();
        listLinked = !!(await until(() => page.$('.search-settings .search-linked'), 6000))
          && !!(await until(() => page.$('.search-settings [data-row="search-combine"]'), 3000));
      }
    }
    check('interface : filtres de liste reliés (ligne reliée, « Show items matching »)', listLinked);
    if (shots) await page.screenshot({ path: path.join(shots, 'recherche-liste-dark.png') });
    if (listLinked) await page.click('.search-settings .search-linked__x');
    // Portée Page.
    const okP = await selectTool(pageId);
    const prows = okP && await page.$$eval('.search-settings [data-row]', (x) => x.map((y) => y.getAttribute('data-row')));
    check('interface : portée Page — zone, correspondance, compteur, parties fermées, pas d\'adresse',
      prows && ['search-area', 'search-match', 'search-counter', 'search-open-hidden'].every((k) => prows.includes(k)) && !prows.includes('search-param'), String(prows));
    if (shots) await page.screenshot({ path: path.join(shots, 'recherche-page-dark.png') });
    // Changer de portée depuis l'interface reconstruit les parties (Page → Site), puis annulé.
    await page.click('.search-settings [data-row="search-in"] button[data-value="search-in-site"]');
    const rebuilt = await until(() => frame.locator(`[data-rv$="${pageId}"] [data-revel-part="results"]`).count(), 6000);
    check('interface : portée changée, parties refaites (résultats ajoutés)', rebuilt >= 1);
    await page.keyboard.press('Control+z');
    await until(async () => (await frame.locator(`[data-rv$="${pageId}"] [data-revel-part="results"]`).count()) === 0, 6000);
  }
  check('interface : aucune erreur de script', uiErrors.length === 0, uiErrors.join(' | '));
  await page.close();

  // --- 3. Site construit -----------------------------------------------------------------------
  // Le pont enregistre chaque modification : le dossier est construit tel quel.
  const out = fs.mkdtempSync(path.join(os.tmpdir(), 'revel-search-'));
  execFileSync(revelBin, ['build', siteDir, '--out', out, '--no-images'], { stdio: 'pipe' });
  // Modèle « docs » en français : index de la langue du site.
  const lang = JSON.parse(fs.readFileSync(path.join(siteDir, 'site.revel.json'), 'utf8')).default_locale;
  const idx = path.join(out, 'assets', `search-${lang}.json`);
  check(`construction : index de la langue écrit (assets/search-${lang}.json)`, fs.existsSync(idx));
  const index = fs.existsSync(idx) ? JSON.parse(fs.readFileSync(idx, 'utf8')) : { pages: [] };
  const docs = index.pages.filter((p) => p.u.startsWith('/docs/'));
  check('construction : pages de la collection indexées avec intertitres et champ de filtre',
    docs.length >= 3 && docs.every((p) => Array.isArray(p.h) && p.h.length && p.f && p.f.section), `${docs.length} pages`);
  check('construction : en-tête, pied et la recherche elle-même hors de l\'index',
    !index.pages.some((p) => /Aucun résultat|Rechercher/.test(p.x || '')));
  check('construction : script de la recherche écrit', fs.existsSync(path.join(out, 'assets', 'revel-search.js')));

  const ctx = await browser.newContext({ viewport: { width: 1280, height: 860 }, colorScheme: 'dark' });
  await ctx.route('http://site.test/**', (r) => {
    let u = new URL(r.request().url()).pathname;
    if (u.endsWith('/')) u += 'index.html';
    const f = path.join(out, decodeURIComponent(u));
    if (!fs.existsSync(f)) return r.fulfill({ status: 404, body: 'not found' });
    const ext = path.extname(f);
    const type = { '.html': 'text/html', '.js': 'text/javascript', '.css': 'text/css', '.json': 'application/json', '.svg': 'image/svg+xml' }[ext] || 'application/octet-stream';
    return r.fulfill({ status: 200, body: fs.readFileSync(f), headers: { 'content-type': type } });
  });
  const p = await ctx.newPage();
  const errors = [];
  p.on('pageerror', (e) => errors.push(e.message));
  await p.goto('http://site.test/');
  const S = `[data-revel-search="site"]`;
  await p.waitForSelector(`${S} input[type="search"]`);
  // Raccourci Ctrl K.
  await p.keyboard.press('Control+k');
  check('site : Ctrl K met le curseur dans la recherche du site', await p.evaluate((s) => document.activeElement === document.querySelector(s + ' input'), S));
  await p.keyboard.type('mise en');
  const got = await until(() => p.$$eval(`${S} [data-revel-part="result"]`, (r) => r.length), 4000);
  check('site : résultats pendant la frappe', got >= 1, `${got} résultat(s)`);
  const first = await p.$eval(`${S} [data-revel-part="result"]`, (a) => ({ href: a.getAttribute('href'), mark: !!a.querySelector('mark'),
    ex: (a.querySelector('[data-revel-part="result-excerpt"]') || {}).textContent || '' }));
  check('site : premier résultat = la page « Mise en ligne », mots surlignés', /\/docs\/mise-en-ligne\//.test(first.href) && first.mark, JSON.stringify(first));
  check('site : extrait pris après le titre de la page (pas répété)', first.ex && !/Mise en ligne/.test(first.ex.slice(0, 30)), first.ex);
  check('site : mots gardés dans l\'adresse (?q=)', /[?&]q=mise/.test(p.url()), p.url());
  // « etapes » sans accent : trouve l'intertitre « Étapes ».
  await p.keyboard.type(' etapes');
  // Attendu jusqu'à la dernière lettre tapée (les sections suivent chaque frappe).
  const sec = await until(async () => {
    const h = await p.$$eval(`${S} [data-revel-part="section"]`, (r) => r.map((x) => x.getAttribute('href')));
    return h.some((x) => /#etapes$/.test(x)) ? h : false;
  }, 4000);
  check('site : sections sous la page, accents ignorés (lien vers l\'intertitre)', sec && sec.some((h) => /#etapes$/.test(h)), String(sec));
  await p.keyboard.press('ArrowDown');
  const act = await p.$eval(`${S} input`, (i) => i.getAttribute('aria-activedescendant'));
  check('site : flèche bas choisit un résultat (aria-activedescendant)', !!act);
  if (shots) await p.screenshot({ path: path.join(shots, 'site-resultats-dark.png') });
  // Filtres : nombres et réduction.
  const counts = await p.$$eval(`${S} [data-revel-filter] [data-revel-search-count]`, (c) => c.map((x) => x.textContent));
  check('site : nombres sur les boutons de filtres', counts.length >= 2 && counts.some((c) => /\d/.test(c)), counts.join(','));
  await p.fill(`${S} input`, 'apercu');
  await until(() => p.$$eval(`${S} [data-revel-part="result"]`, (r) => r.length >= 3), 4000);
  const before = await p.$$eval(`${S} [data-revel-part="result"]`, (r) => r.length);
  const btn = await p.$(`${S} [data-revel-filter="guides"]`);
  if (btn) await btn.click();
  const after = await until(async () => {
    const n = await p.$$eval(`${S} [data-revel-part="result"]`, (r) => r.length);
    return n < before ? n : false;
  }, 4000);
  check('site : un bouton de filtre réduit les résultats', after !== false, `${before} → ${after}`);
  await p.fill(`${S} input`, 'zzzzqx');
  const empty = await until(() => p.$eval(S, (r) => r.classList.contains('is-empty') && getComputedStyle(r.querySelector('[data-revel-part="empty"]')).display !== 'none'), 4000);
  check('site : « aucun résultat » montré', !!empty);
  await p.keyboard.press('Escape');
  await p.keyboard.press('Escape');
  check('site : Échap vide puis ferme', await p.$eval(`${S} input`, (i) => i.value === ''));
  // Adresse partagée : la recherche se rouvre avec ses résultats.
  await p.goto('http://site.test/?q=configuration');
  const shared = await until(() => p.$$eval(`${S} [data-revel-part="result"]`, (r) => r.length), 4000);
  check('site : lien ?q= rouvre les mêmes résultats', shared >= 1);

  // Liste du CMS.
  const L = `[data-revel-search="list"]`;
  const items = await p.$$eval('[data-revel-search-text]', (i) => i.length);
  check('liste : contenus porteurs du texte cherché', items >= 3, `${items}`);
  await p.click('body');
  await p.keyboard.press('/');
  check('liste : touche / met le curseur dans la recherche de liste', await p.evaluate((s) => document.activeElement === document.querySelector(s + ' input'), L));
  await p.keyboard.type('config');
  const visible = await until(async () => {
    const v = await p.$$eval('[data-revel-search-text]', (i) => i.filter((x) => getComputedStyle(x).display !== 'none').length);
    return v === 1 ? v : false;
  }, 4000);
  check('liste : un seul contenu montré pour « config »', visible === 1, String(visible));
  const hl = await p.$$eval('[data-revel-search-text] mark[data-revel-search-mark]', (m) => m.length);
  check('liste : mot surligné dans le contenu', hl >= 1);
  await p.fill(`${L} input`, '');
  const all = await until(async () => {
    const v = await p.$$eval('[data-revel-search-text]', (i) => i.filter((x) => getComputedStyle(x).display !== 'none').length);
    return v === items ? v : false;
  }, 4000);
  check('liste : champ vidé, tous les contenus revenus', all === items);

  // Recherche dans la page.
  const P = `[data-revel-search="page"]`;
  await p.fill(`${P} input`, 'demarrer');
  const cnt = await until(() => p.$eval(`${P} [data-revel-part="count"]`, (c) => /\d+\s*\/\s*\d+/.test(c.textContent) && c.textContent), 4000);
  check('page : compteur « n / total »', !!cnt, String(cnt));
  const marks = await p.$$eval('mark[data-revel-search-mark]', (m) => m.length);
  check('page : occurrences surlignées hors des champs de recherche', marks >= 1, `${marks}`);
  await p.press(`${P} input`, 'Enter');
  const cnt2 = await p.$eval(`${P} [data-revel-part="count"]`, (c) => c.textContent);
  check('page : Entrée passe à l\'occurrence suivante', cnt2 !== cnt, `${cnt} → ${cnt2}`);
  if (shots) await p.screenshot({ path: path.join(shots, 'site-page-dark.png') });
  await p.press(`${P} input`, 'Escape');
  const gone = await until(() => p.$$eval('mark[data-revel-search-mark]', (m) => m.length === 0), 3000);
  check('page : Échap retire le surlignage', !!gone);
  check('site : aucune erreur de script', errors.length === 0, errors.join(' | '));
  await ctx.close();
} finally {
  await browser.close();
}
const n = results.filter(Boolean).length;
console.log(`${n}/${results.length} essais réussis`);
process.exit(n === results.length ? 0 : 1);
