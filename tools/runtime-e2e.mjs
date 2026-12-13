// Essais des scripts du site ajoutés au lot D-212, sans serveur : surimpressions et glisser
// (`revel-actions.js`), défilement libre et ressort (`revel-animations.js`). Page servie en
// mémoire avec les scripts et en-têtes produits par Revel.
// Usage : node tools/runtime-e2e.mjs [dossier des captures]
import { createRequire } from 'node:module';
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
const here = path.dirname(fileURLToPath(import.meta.url));
const { chromium } = createRequire(here + '/')('playwright');
const dir = path.join(here, '../crates/revel-render/src');
const shots = process.argv[2] || '';
// Lecteur de Revel (D-231) posé à sa place, comme `actions::script` (ligne de la marque, quelle que soit
// la fin de ligne : D-235).
const actionsSrc = fs.readFileSync(path.join(dir, 'actions.js'), 'utf8');
if (!/^[ \t]*\/\*@player\*\/\r?$/m.test(actionsSrc)) throw new Error('marque /*@player*/ absente de actions.js');
const actions = actionsSrc.replace(/^[ \t]*\/\*@player\*\/\r?\n/m, () => fs.readFileSync(path.join(dir, 'player.js'), 'utf8'));
const anims = fs.readFileSync(path.join(dir, 'animations.js'), 'utf8');
const rs = fs.readFileSync(path.join(dir, 'animations.rs'), 'utf8');
const headSrc = rs.slice(rs.indexOf('const HEAD: &str = concat!('), rs.indexOf('\n);', rs.indexOf('const HEAD')));
const animHead = [...headSrc.matchAll(/"((?:[^"\\]|\\.)*)"/g)].map((m) => m[1].replace(/\\"/g, '"')).join('');
// En-tête des surimpressions : celui de `wire` (actions.rs) pour `#contact`, `#strict` et `.aide`.
const ovHead = '<script>document.documentElement.classList.add("rv-js")</script><style>.rv-js #contact:not(.rv-ov-open),.rv-js #strict:not(.rv-ov-open),.rv-js .aide:not(.rv-ov-open){display:none}</style>';
const html = `<!doctype html><html lang="en"><head><meta charset="utf-8"><title>Runtime</title>${animHead}${ovHead}
<script src="/assets/revel-animations.js" defer></script><script src="/assets/revel-actions.js" defer></script>
<style>
body{margin:0;font:16px system-ui;background:#111;color:#eee}
section{padding:40px;min-height:600px;border-bottom:1px solid #333}
button{font:inherit;padding:8px 14px}
#contact{width:420px;padding:24px;border-radius:12px}
#strict{padding:24px;background:#234}
#menu{display:flex;flex-direction:column;gap:6px;padding:10px;background:#222;border:1px solid #444;border-radius:8px}
.aide{padding:6px 10px;background:#333;border-radius:6px}
.zone{position:relative;width:400px;height:200px;background:#1b1b1b;margin-top:20px}
.pion{width:50px;height:50px;background:#3d7eff}
.bloc{width:200px;height:120px;background:#3d7eff;margin:40px}
</style></head><body>
<section id="s1">
  <button id="open" data-revel-on="click overlay:center:rise:outside+lock:000000@55 #contact">Contact</button>
  <button id="open-strict" data-revel-on="click overlay:center:scale:lock:3d7eff@30 #strict">Strict</button>
  <button id="menu-btn" data-revel-on="click overlay:next:fade:outside:none #menu">Menu</button>
  <a id="tip" href="#" data-revel-on="hover overlay:next:fade:-:none .aide">?</a>
  <button id="under" onclick="window.underClicks=(window.underClicks||0)+1">Under</button>
  <div id="contact"><h2>Write to us</h2><input id="f1" placeholder="Name"><textarea id="f2"></textarea>
    <button id="x" data-revel-on="click close self">Close</button></div>
  <div id="strict"><p>No outside close</p><button id="x2" data-revel-on="click close self">OK</button></div>
  <nav id="menu"><a id="m1" href="#s2">Two</a><a href="#s3">Three</a></nav>
  <span class="aide">Help text</span>
  <div class="zone" id="zone"><div class="pion" id="pion" data-revel-drag="bounds=parent elastic=40"></div></div>
  <div class="zone"><div class="pion" id="retour" data-revel-drag="back"></div></div>
</section>
<section id="s2"><div class="bloc" id="libre" data-revel-scroll="custom opacity=0:100 y=60:0"></div>
  <div class="bloc" id="ressort" data-revel-appear="up ease=spring(0.6,40)"></div></section>
<section id="s3"><div class="bloc" id="page" data-revel-scroll="custom follow=page scale=0.5:1"></div></section>
<section id="s4"></section>
</body></html>`;
const URL = 'http://revel.test/';
const serve = async (page) => {
  await page.route('http://revel.test/**', (r) => {
    const u = r.request().url();
    if (u.endsWith('/assets/revel-actions.js')) return r.fulfill({ contentType: 'text/javascript', body: actions });
    if (u.endsWith('/assets/revel-animations.js')) return r.fulfill({ contentType: 'text/javascript', body: anims });
    return r.fulfill({ contentType: 'text/html; charset=utf-8', body: html });
  });
};
const browser = await chromium.launch();
const results = [];
const check = (name, ok, info = '') => { results.push(ok); console.log(`${ok ? 'ok ' : 'ÉCHEC'} ${name}${info ? ' — ' + info : ''}`); };
const wait = (p, ms) => p.waitForTimeout(ms);
const state = (page, sel) => page.evaluate((s) => {
  const e = document.querySelector(s);
  const r = e.getBoundingClientRect();
  return {
    shown: getComputedStyle(e).display !== 'none',
    pop: e.matches(':popover-open'),
    x: r.x, y: r.y, w: r.width, h: r.height, cx: r.x + r.width / 2, cy: r.y + r.height / 2,
    back: document.querySelectorAll('.rv-ov-back').length,
    backColor: document.querySelector('.rv-ov-back') ? getComputedStyle(document.querySelector('.rv-ov-back')).backgroundColor : '',
    bg: getComputedStyle(e).backgroundColor,
    lock: document.documentElement.style.overflow,
    focus: document.activeElement && (document.activeElement.id || document.activeElement.tagName),
    inside: e.contains(document.activeElement),
    role: e.getAttribute('role'),
  };
}, sel);

{
  const page = await browser.newPage({ viewport: { width: 1200, height: 800 } });
  await serve(page);
  const errors = [];
  page.on('pageerror', (e) => errors.push(e.message));
  // Réglages de chaque animation lancée, notés (le ressort se joue quand le lien du menu y mène).
  await page.addInitScript(() => {
    window.__timings = [];
    const a = Element.prototype.animate;
    Element.prototype.animate = function (k, t) { window.__timings.push([this.id, t && t.easing, t && t.duration]); return a.call(this, k, t); };
  });
  await page.goto(URL);
  await page.waitForFunction(() => !!window.RevelAnimations);
  await wait(page, 200);

  // Surimpression au centre.
  let s = await state(page, '#contact');
  check('surimpression cachée au chargement', !s.shown);
  await page.click('#open');
  await wait(page, 350);
  s = await state(page, '#contact');
  const exp = await page.getAttribute('#open', 'aria-expanded');
  check('ouverte à l\'appui, dans la couche supérieure', s.shown && s.pop, JSON.stringify(s));
  check('au centre de la fenêtre', Math.abs(s.cx - 600) < 2 && Math.abs(s.cy - 400) < 2, `${s.cx},${s.cy}`);
  check('largeur réglée gardée (420 + marges intérieures)', Math.abs(s.w - 468) < 1, String(s.w));
  check('fond 55 %, un seul', s.back === 1 && s.backColor === 'rgba(0, 0, 0, 0.55)', s.backColor);
  check('sans couleur : celle de la page', s.bg === 'rgb(17, 17, 17)', s.bg);
  check('page figée', s.lock === 'hidden', s.lock);
  check('focus sur le premier champ, rôle dialog, aria-expanded', s.focus === 'f1' && s.role === 'dialog' && exp === 'true', `${s.focus} ${s.role} ${exp}`);
  if (shots) await page.screenshot({ path: path.join(shots, 'runtime-overlay-center.png') });
  for (let i = 0; i < 5; i++) await page.keyboard.press('Tab');
  s = await state(page, '#contact');
  check('Tab reste dans la fenêtre', s.inside, s.focus);
  await page.keyboard.press('Escape');
  await wait(page, 300);
  s = await state(page, '#contact');
  check('Échap la ferme, focus rendu, page libérée, fond retiré', !s.shown && s.focus === 'open' && s.lock === '' && s.back === 0, JSON.stringify(s));
  check('rôle retiré à la fermeture', s.role === null, String(s.role));

  await page.click('#open'); await wait(page, 300);
  await page.mouse.click(20, 20); await wait(page, 300);
  s = await state(page, '#contact');
  const under0 = await page.evaluate(() => window.underClicks || 0);
  check('clic sur le fond : fermée', !s.shown);
  await page.click('#open'); await wait(page, 300);
  await page.click('#x'); await wait(page, 300);
  s = await state(page, '#contact');
  check('bouton « Fermer la surimpression » : fermée', !s.shown);

  // Sans fermeture à côté.
  await page.click('#open-strict'); await wait(page, 300);
  await page.mouse.click(20, 20); await wait(page, 300);
  s = await state(page, '#strict');
  check('sans « clic à côté » : reste ouverte', s.shown && s.backColor === 'rgba(61, 126, 255, 0.3)', s.backColor);
  await page.click('#x2'); await wait(page, 300);
  check('fermée par son bouton', !(await state(page, '#strict')).shown);

  // Menu à côté.
  await page.click('#menu-btn'); await wait(page, 300);
  s = await state(page, '#menu');
  const b = await page.evaluate(() => { const r = document.querySelector('#menu-btn').getBoundingClientRect(); return { x: r.x, b: r.bottom }; });
  check('menu sous le bouton, aligné à gauche, sans fond ni page figée', s.shown && Math.abs(s.y - (b.b + 8)) < 1.5 && Math.abs(s.x - b.x) < 1.5 && s.back === 0 && s.lock === '', JSON.stringify({ s, b }));
  if (shots) await page.screenshot({ path: path.join(shots, 'runtime-overlay-next.png'), clip: { x: 0, y: 0, width: 600, height: 260 } });
  const underBox = await page.$eval('#under', (e) => { const r = e.getBoundingClientRect(); return [r.x + r.width / 2, r.y + r.height / 2]; });
  await page.mouse.click(underBox[0], underBox[1]); await wait(page, 300);
  s = await state(page, '#menu');
  const under1 = await page.evaluate(() => window.underClicks || 0);
  check('clic à côté du menu : fermé, et le clic agit', !s.shown && under1 === under0 + 1, `${under0} → ${under1}`);
  await page.click('#menu-btn'); await wait(page, 300);
  await page.click('#m1'); await wait(page, 300);
  check('lien suivi dans le menu : fermé', !(await state(page, '#menu')).shown);
  await page.evaluate(() => scrollTo(0, 0)); await wait(page, 100);

  // Info-bulle au survol.
  await page.hover('#tip'); await wait(page, 300);
  s = await state(page, '.aide');
  check('survol : info-bulle ouverte', s.shown);
  await page.hover('.aide'); await wait(page, 300);
  check('pointeur sur l\'info-bulle : reste ouverte', (await state(page, '.aide')).shown);
  await page.mouse.move(900, 700); await wait(page, 400);
  check('survol quitté : fermée', !(await state(page, '.aide')).shown);
  check('survol quitté : le focus n\'est pas mis sur le déclencheur', await page.evaluate(() => document.activeElement.id !== 'tip'));
  // Au clavier : ouverte au focus, fermée quand le focus part ailleurs (D-236).
  await page.focus('#tip'); await wait(page, 400);
  const kbOpen = (await state(page, '.aide')).shown;
  await page.evaluate(() => { const b = document.createElement('button'); b.id = 'after-tip'; b.textContent = 'x'; document.body.appendChild(b); b.focus(); });
  await wait(page, 400);
  const kbClosed = !(await state(page, '.aide')).shown;
  check('info-bulle au clavier : ouverte au focus, fermée quand il part', kbOpen && kbClosed, JSON.stringify({ kbOpen, kbClosed }));
  await page.evaluate(() => { document.getElementById('after-tip').remove(); document.activeElement.blur(); scrollTo(0, 0); });
  await page.mouse.move(900, 700); await wait(page, 200);

  // Glisser : zone du conteneur, bord élastique, retour.
  const z = await page.$eval('#zone', (e) => { const r = e.getBoundingClientRect(); return { x: r.x, y: r.y }; });
  await page.mouse.move(z.x + 25, z.y + 25);
  await page.mouse.down();
  await page.mouse.move(z.x + 525, z.y + 25, { steps: 10 });
  const during = await page.$eval('#pion', (e) => e.getBoundingClientRect().x);
  await page.mouse.up(); await wait(page, 500);
  const after = await page.$eval('#pion', (e) => e.getBoundingClientRect().x);
  check('bord élastique : dépasse pendant le geste', during > z.x + 350 + 10 && during < z.x + 525 - 25, String(during - z.x));
  check('au lâcher : ramené au bord', Math.abs(after - (z.x + 350)) < 1, String(after - z.x));
  const r0 = await page.$eval('#retour', (e) => e.getBoundingClientRect().x);
  const rb = await page.$eval('#retour', (e) => { const r = e.getBoundingClientRect(); return [r.x + 25, r.y + 25]; });
  await page.mouse.move(rb[0], rb[1]); await page.mouse.down();
  await page.mouse.move(rb[0] + 200, rb[1] + 40, { steps: 6 });
  const moved = await page.$eval('#retour', (e) => e.getBoundingClientRect().x);
  await page.mouse.up(); await wait(page, 500);
  const r1 = await page.$eval('#retour', (e) => e.getBoundingClientRect().x);
  check('« revient à sa place » : déplacé puis revenu', moved - r0 > 150 && Math.abs(r1 - r0) < 0.5, `${moved - r0} puis ${r1 - r0}`);

  // Ressort.
  const sp = await page.evaluate(() => window.__timings.filter((t) => t[0] === 'ressort'));
  check('ressort : courbe linear() et durée 0,6 s', sp.length > 0 && /^linear\(/.test(sp[0][1]) && sp[0][2] === 600, JSON.stringify(sp).slice(0, 80));
  // Défilement libre.
  const op = async () => page.$eval('#libre', (e) => Number(getComputedStyle(e).opacity));
  await page.evaluate(() => scrollTo(0, document.querySelector('#libre').offsetTop - innerHeight + 10)); await wait(page, 200);
  const o1 = await op();
  await page.evaluate(() => scrollTo(0, document.querySelector('#libre').offsetTop - innerHeight / 2)); await wait(page, 200);
  const o2 = await op();
  check('défilement libre : opacité suit le défilement', o1 < 0.2 && o2 > o1 + 0.2, `${o1} → ${o2}`);
  const pg = async () => page.$eval('#page', (e) => getComputedStyle(e).transform);
  await page.evaluate(() => scrollTo(0, 0)); await wait(page, 200);
  const p0 = await pg();
  await page.evaluate(() => scrollTo(0, document.documentElement.scrollHeight)); await wait(page, 200);
  const p1 = await pg();
  check('suivi « page » : du haut au bas de la page', /matrix\(0\.5,/.test(p0) && (p1 === 'none' || Number((p1.match(/matrix\(([\d.]+)/) || [])[1]) > 0.99), `${p0} → ${p1}`);

  check('aucune erreur', errors.length === 0, errors.join(' | '));
  await page.close();
}

// Mouvement réduit : surimpression ouverte sans animation.
{
  const ctx = await browser.newContext({ reducedMotion: 'reduce', viewport: { width: 1200, height: 800 } });
  const page = await ctx.newPage();
  await serve(page);
  await page.goto(URL);
  await page.waitForFunction(() => !!document.querySelector('[data-rv-ov]'));
  await page.click('#open');
  const n = await page.$eval('#contact', (e) => e.getAnimations().length);
  check('mouvement réduit : ouverte sans animation', n === 0 && (await state(page, '#contact')).shown, String(n));
  await page.keyboard.press('Escape');
  check('mouvement réduit : fermée tout de suite', !(await state(page, '#contact')).shown);
  await ctx.close();
}

// Sans JavaScript : contenu des surimpressions lisible dans la page.
{
  const ctx = await browser.newContext({ javaScriptEnabled: false });
  const page = await ctx.newPage();
  await serve(page);
  await page.goto(URL);
  const vis = await page.$eval('#contact', (e) => getComputedStyle(e).display !== 'none');
  check('sans JavaScript : surimpression lisible dans la page', vis);
  await ctx.close();
}

// Défilement doux (scroll.rs) : liens vers une section dans une colonne à défilement propre
// (mise en page à deux colonnes, la page ne défile pas) : la colonne glisse jusqu'à la cible ;
// lien vers la colonne elle-même : remise en haut.
{
  const scrollRs = fs.readFileSync(path.join(dir, 'scroll.rs'), 'utf8');
  const src = scrollRs.slice(scrollRs.indexOf('const SMOOTH: &str = concat!('), scrollRs.indexOf('\n);', scrollRs.indexOf('const SMOOTH')));
  const smooth = [...src.matchAll(/^\s*"((?:[^"\\]|\\.)*)",?$/gm)].map((m) => m[1].replace(/\\"/g, '"').replace(/\\\\/g, '\\')).join('');
  const page = await browser.newPage({ viewport: { width: 1200, height: 800 } });
  const errors = [];
  page.on('pageerror', (e) => errors.push(e.message));
  // Plateforme Linux : le script n'est pas laissé au navigateur (appareils Apple).
  await page.addInitScript(() => Object.defineProperty(navigator, 'platform', { get: () => 'Linux x86_64' }));
  await page.route('http://revel.test/cols', (r) => r.fulfill({ contentType: 'text/html', body: `<!doctype html><html><head>${smooth}<style>
body{margin:0}.l{display:grid;grid-template-columns:1fr 1fr;height:100vh;overflow:hidden}.c{overflow:visible auto}.c p{height:900px;margin:0}
</style></head><body><div class="l"><aside class="c" id="info"><p id="top">haut gauche</p><p>suite</p><p>fin <a id="up-l" href="#top">haut</a></p></aside>
<main class="c" id="gallery"><p id="g1">haut droite</p><p id="g2">deuxième</p><p>fin <a id="to-g2" href="#g2">deuxième</a> <a id="up-r" href="#gallery">haut</a></p></main></div></body></html>` }));
  await page.goto('http://revel.test/cols');
  const pos = () => page.evaluate(() => [document.querySelector('aside').scrollTop, document.querySelector('main').scrollTop, scrollY]);
  const settle = async () => { let a = await pos(); for (let i = 0; i < 40; i++) { await wait(page, 100); const b = await pos(); if (b.join() === a.join()) return b; a = b; } return a; };
  await page.evaluate(() => { for (const e of document.querySelectorAll('.c')) e.scrollTop = e.scrollHeight; });
  await page.click('#up-l');
  let [l, r, y] = await settle();
  check('colonne gauche : lien vers son haut, elle seule remonte', l <= 2 && r > 1000 && y === 0, `${l} ${r} ${y}`);
  await page.click('#to-g2');
  [l, r, y] = await settle();
  check('colonne droite : glisse jusqu\'à la section visée', Math.abs(r - 900) < 3 && l <= 2, `${l} ${r}`);
  await page.evaluate(() => { document.querySelector('main').scrollTop = 1500; });
  await page.click('#up-r');
  [l, r, y] = await settle();
  check('lien vers la colonne elle-même : remise en haut', r <= 2, `${r}`);
  check('adresse : #gallery', await page.evaluate(() => location.hash) === '#gallery');
  check('défilement doux : aucune erreur', errors.length === 0, errors.join(' | '));
  await page.close();
}

// Visionneuse (D-222) : une image déjà chargée, plus large que la fenêtre, tient dans la scène (la
// colonne de la grille ne prend pas la largeur propre de l'image).
{
  const page = await browser.newPage({ viewport: { width: 1200, height: 800 } });
  const big = 'data:image/svg+xml,' + encodeURIComponent('<svg xmlns="http://www.w3.org/2000/svg" width="3000" height="1500"><rect width="3000" height="1500" fill="#3d7eff"/></svg>');
  await page.route('http://revel.test/zoom', (r) => r.fulfill({ contentType: 'text/html', body: `<!doctype html><html><head></head><body style="margin:0"><section><img id="big" src="${big}" alt="Grande image" style="width:300px" data-revel-on="click zoom:zoom:gallery:caption+count:0b0b0c@92 self"></section><script src="/assets/revel-actions.js" defer></script></body></html>` }));
  await page.route('http://revel.test/assets/revel-actions.js', (r) => r.fulfill({ contentType: 'text/javascript', body: actions }));
  await page.goto('http://revel.test/zoom');
  await page.waitForFunction(() => document.getElementById('big').complete && document.querySelector('[data-rv-zoom]'));
  await page.click('#big');
  await wait(page, 900);
  const r = await page.evaluate(() => { const i = document.querySelector('.rv-zm-stage img'); const b = i.getBoundingClientRect(); return [Math.round(b.left), Math.round(b.right), Math.round(b.width)]; });
  check('visionneuse : image large tenue dans la fenêtre', r[0] >= 0 && r[1] <= 1200 && r[2] <= 1200 - 144, JSON.stringify(r));
  await page.close();
}

// Visionneuse : galerie d'une carte qui ne contient qu'une image (fonction en `article`) prise dans le
// bloc qui la contient ; flèches d'une image seule cachées (elles s'affichaient sans rien faire :
// `display:grid` l'emportait sur `hidden`).
{
  const page = await browser.newPage({ viewport: { width: 1200, height: 800 } });
  const svg = (c) => 'data:image/svg+xml,' + encodeURIComponent(`<svg xmlns="http://www.w3.org/2000/svg" width="800" height="500"><rect width="800" height="500" fill="${c}"/></svg>`);
  const z = 'data-revel-on="click zoom:zoom:gallery:count:0b0b0c@92 self"';
  await page.route('http://revel.test/cards', (r) => r.fulfill({ contentType: 'text/html', body: `<!doctype html><html><head></head><body style="margin:0">
<main><img id="b" src="${svg('#333')}" alt="Bannière" style="width:300px" ${z}>
<article><h2>Un</h2><img id="c1" src="${svg('#a33')}" alt="Un" style="width:200px" ${z}></article>
<article><h2>Deux</h2><img id="c2" src="${svg('#3a3')}" alt="Deux" style="width:200px" ${z}></article>
<article><h2>Trois</h2><img id="c3" src="${svg('#33a')}" alt="Trois" style="width:200px" ${z}></article></main>
<script src="/assets/revel-actions.js" defer></script></body></html>` }));
  await page.route('http://revel.test/assets/revel-actions.js', (r) => r.fulfill({ contentType: 'text/javascript', body: actions }));
  await page.goto('http://revel.test/cards');
  await page.waitForFunction(() => document.querySelectorAll('[data-rv-zoom]').length === 4);
  const state = () => page.evaluate(() => { const z = document.querySelector('.rv-zm.rv-zm-open'); if (!z) return null; const vis = (s) => { const b = z.querySelector(s); return !!b && getComputedStyle(b).display !== 'none' && b.getBoundingClientRect().width > 0; };
    return { count: z.querySelector('.rv-zm-count').textContent.trim(), alt: z.querySelector('.rv-zm-stage img').getAttribute('alt'), prev: vis('.rv-zm-prev'), next: vis('.rv-zm-next') }; });
  await page.click('#c2'); await wait(page, 500);
  let s = await state();
  check('visionneuse : image d\'une carte, galerie du bloc (4 images)', s && s.count === '3 / 4' && s.prev && s.next, JSON.stringify(s));
  await page.click('.rv-zm-next'); await wait(page, 500);
  s = await state();
  check('visionneuse : flèche suivante, carte suivante', s && s.count === '4 / 4' && s.alt === 'Trois', JSON.stringify(s));
  await page.keyboard.press('Escape'); await wait(page, 500);
  // Page à une seule image.
  await page.route('http://revel.test/one', (r) => r.fulfill({ contentType: 'text/html', body: `<!doctype html><html><head></head><body><section><img id="seule" src="${svg('#aa3')}" alt="Seule" style="width:100px" ${z}></section><script src="/assets/revel-actions.js" defer></script></body></html>` }));
  await page.goto('http://revel.test/one');
  await page.waitForFunction(() => document.querySelector('[data-rv-zoom]'));
  await page.click('#seule'); await wait(page, 500);
  s = await state();
  check('visionneuse : image seule, flèches cachées', s && !s.prev && !s.next, JSON.stringify(s));
  await page.close();
}

// Sélecteur de langue (scroll.rs, `KEEP`) : en changeant de langue, la page et ses colonnes reprennent
// au même élément, textes traduits plus hauts compris ; rien vers une ancre (#section).
{
  const scrollRs = fs.readFileSync(path.join(dir, 'scroll.rs'), 'utf8');
  const src = scrollRs.slice(scrollRs.indexOf('const KEEP: &str = concat!('), scrollRs.indexOf('\n);', scrollRs.indexOf('const KEEP')));
  const keep = [...src.matchAll(/^\s*"((?:[^"\\]|\\.)*)",?$/gm)].map((m) => m[1].replace(/\\"/g, '"').replace(/\\\\/g, '\\')).join('');
  const doc = (lang, h, cols) => `<!doctype html><html lang="${lang}"><head>${keep}<style>body{margin:0;font:16px system-ui}
.l{display:grid;grid-template-columns:1fr 1fr;height:100vh}.c{overflow:auto}p{margin:0;padding:10px}.t{height:${h}px}nav{position:sticky;top:0;background:#fff}</style></head><body>
${cols ? '<div class="l"><aside class="c">' : '<div>'}<nav><a id="en" href="/en/" hreflang="en">EN</a> <a id="fr" href="/fr/" hreflang="fr">FR</a> <a id="frs" href="/fr/#s9" hreflang="fr">FR §9</a></nav>
${Array.from({ length: 12 }, (_, i) => `<p class="t" id="s${i}">${lang} ${i}</p>`).join('')}${cols ? '</aside><main class="c">' + Array.from({ length: 12 }, (_, i) => `<p class="t">${lang} droite ${i}</p>`).join('') + '</main></div>' : '</div>'}</body></html>`;
  for (const cols of [true, false]) {
    const page = await browser.newPage({ viewport: { width: 1000, height: 700 } });
    const errors = []; page.on('pageerror', (e) => errors.push(e.message));
    await page.route('http://revel.test/**', (r) => { const u = new globalThis.URL(r.request().url()); r.fulfill({ contentType: 'text/html', body: u.pathname.startsWith('/fr/') ? doc('fr', 260, cols) : doc('en', 200, cols) }); });
    await page.goto('http://revel.test/en/');
    // Élément de chaque zone sous la ligne du haut, et part de sa hauteur déjà passée.
    const where = () => page.evaluate((c) => (c ? [...document.querySelectorAll('.c')] : [document.documentElement]).map((z) => {
      const top = c ? z.getBoundingClientRect().top + 1 : 1; const ps = [...(c ? z : document.body).querySelectorAll('.t')];
      const i = ps.findIndex((p) => { const r = p.getBoundingClientRect(); return r.top <= top && r.bottom > top; }); const r = ps[i].getBoundingClientRect();
      return [i, +((top - r.top) / r.height).toFixed(2)]; }), cols);
    await page.evaluate((c) => { if (c) { document.querySelector('aside').scrollTop = 5 * 200 + 60; document.querySelector('main').scrollTop = 7 * 200 + 100; } else scrollTo(0, 5 * 200 + 90); }, cols);
    await wait(page, 200);
    const before = await where();
    await Promise.all([page.waitForURL('**/fr/'), page.click('#fr')]);
    await page.waitForLoadState('load'); await wait(page, 500);
    const after = await where();
    check(`langue : même élément, même part, après le changement (${cols ? 'deux colonnes' : 'page'})`, after.every((v, i) => v[0] === before[i][0] && Math.abs(v[1] - before[i][1]) <= 0.03), JSON.stringify([before, after]));
    // Lien vers une section de l'autre langue : l'ancre l'emporte.
    await page.goto('http://revel.test/en/');
    await page.evaluate((c) => { if (c) document.querySelector('aside').scrollTop = 600; else scrollTo(0, 600); }, cols);
    await Promise.all([page.waitForURL('**/fr/#s9'), page.click('#frs')]);
    await wait(page, 500);
    const top = await page.evaluate(() => Math.round(document.getElementById('s9').getBoundingClientRect().top));
    check(`langue : lien vers une section, l'ancre l'emporte (${cols ? 'deux colonnes' : 'page'})`, Math.abs(top) <= 40, `${top}`);
    check('langue : aucune erreur', errors.length === 0, errors.join(' | '));
    await page.close();
  }
}

// Maçonnerie (masonry.rs) : attribut `style` de la grille réécrit (mise à jour sur place du canevas) :
// grille refaite, hauteur inchangée (elle passait à plusieurs milliers de pixels).
{
  const ms = fs.readFileSync(path.join(dir, 'masonry.rs'), 'utf8');
  const src = ms.slice(ms.indexOf('const SCRIPT: &str = concat!('), ms.indexOf('\n);', ms.indexOf('const SCRIPT')));
  const script = [...src.matchAll(/^\s*"((?:[^"\\]|\\.)*)",?$/gm)].map((m) => m[1].replace(/\\"/g, '"').replace(/\\\\/g, '\\')).join('');
  const page = await browser.newPage({ viewport: { width: 1000, height: 800 } });
  const errors = []; page.on('pageerror', (e) => errors.push(e.message));
  await page.route('http://revel.test/masonry', (r) => r.fulfill({ contentType: 'text/html', body: `<!doctype html><html><head>${script}<style>body{margin:0}
.g{display:grid;grid-template-columns:1fr 1fr;gap:8px}.g div{background:#36c}</style></head><body><div class="g" id="g" data-revel-masonry="order">
${[300, 180, 240, 120, 200, 260].map((h) => `<div style="height:${h}px"></div>`).join('')}</div></body></html>` }));
  await page.goto('http://revel.test/masonry'); await wait(page, 400);
  const h0 = await page.evaluate(() => Math.round(document.getElementById('g').getBoundingClientRect().height));
  await page.evaluate(() => { document.getElementById('g').setAttribute('style', ''); document.body.appendChild(document.createElement('p')); });
  await wait(page, 400);
  const h1 = await page.evaluate(() => Math.round(document.getElementById('g').getBoundingClientRect().height));
  check('maçonnerie : style de la grille réécrit, grille refaite', h0 > 600 && h0 < 900 && Math.abs(h1 - h0) <= 1, `${h0} -> ${h1}`);
  // Style réécrit sans autre changement de la page : refaite aussi.
  await page.evaluate(() => document.getElementById('g').removeAttribute('style')); await wait(page, 400);
  const h2 = await page.evaluate(() => Math.round(document.getElementById('g').getBoundingClientRect().height));
  check('maçonnerie : style retiré seul, grille refaite', Math.abs(h2 - h0) <= 1, `${h0} -> ${h2}`);
  check('maçonnerie : aucune erreur', errors.length === 0, errors.join(' | '));
  await page.close();
}

// Allure du lecteur vidéo (D-230) : « Cinema » réglé (accent, bouton carré de 80 px, temps et
// vitesse seulement, masquage après 1 s), « Minimal » (ligne d'avancement), « Native » (commandes du
// navigateur) ; clavier (K : pause), vitesse, masquage des commandes.
{
  const webm = fs.readFileSync(path.join(here, 'fixtures/essai.webm'));
  const page = await browser.newPage({ viewport: { width: 1000, height: 900 } });
  const errors = []; page.on('pageerror', (e) => errors.push(e.message));
  const box = (id, skin) => `<figure id="${id}" data-revel-video="/v.webm"${skin} style="position:relative;width:480px;aspect-ratio:16/9;margin:0 0 20px;background:#000">
<button data-revel-play aria-label="Play the film" style="width:100%;height:100%"><span data-revel-part="play">▶</span></button></figure>`;
  await page.route('http://revel.test/**', (r) => {
    const u = r.request().url();
    if (u.endsWith('/assets/revel-actions.js')) return r.fulfill({ contentType: 'text/javascript', body: actions });
    if (u.endsWith('/v.webm')) return r.fulfill({ contentType: 'video/webm', body: webm });
    return r.fulfill({ contentType: 'text/html; charset=utf-8', body: `<!doctype html><html lang="en"><head><script src="/assets/revel-actions.js" defer></script></head><body>
${box('pc', ' data-revel-skin="cinema" data-revel-skin-opts="accent:#ff3300;bar:#10101099;icons:#ffffff;icon:solid;play:square;size:80;shape:pill;show:time,speed;hide:1"')}
${box('pm', ' data-revel-skin="minimal"')}
${box('pn', '')}</body></html>` });
  });
  await page.goto('http://revel.test/player/'); await wait(page, 300);
  await page.click('#pc [data-revel-play]');
  const c = await page.waitForFunction(() => {
    const v = document.querySelector('#pc .rv-pl video');
    return v && v.currentTime > 0.3 && {
      controls: v.controls, seek: !!document.querySelector('#pc .rv-pl-seek'), time: document.querySelector('#pc .rv-pl-time')?.textContent,
      speed: !!document.querySelector('#pc .rv-pl-speed'), vol: document.querySelectorAll('#pc .rv-pl-bar .rv-pl-btn').length,
      size: getComputedStyle(document.querySelector('#pc .rv-pl-big')).width, radius: getComputedStyle(document.querySelector('#pc .rv-pl-big')).borderRadius,
      accent: getComputedStyle(document.querySelector('#pc .rv-pl')).getPropertyValue('--rv-pl-accent').trim(),
      solid: document.querySelector('#pc .rv-pl-bar .rv-pl-btn svg').getAttribute('fill'),
    };
  }, null, { timeout: 8000 }).then((h) => h.jsonValue()).catch(() => null);
  check('lecteur Cinema : commandes de Revel (pas celles du navigateur), réglages avancés appliqués',
    c && !c.controls && c.seek && /^0:0\d \/ 0:0[34]$/.test(c.time) && c.speed && c.vol === 2 && c.size === '80px' && c.radius === '14px' && c.accent === '#ff3300' && c.solid === 'currentColor',
    JSON.stringify(c));
  await page.click('#pc .rv-pl-speed');
  const rate = await page.evaluate(() => [document.querySelector('#pc video').playbackRate, document.querySelector('#pc .rv-pl-speed').textContent]);
  check('lecteur : vitesse changée au bouton', rate[0] === 1.25 && rate[1] === '1.25×', JSON.stringify(rate));
  await page.mouse.move(5, 850); await wait(page, 1400);
  const idle = await page.evaluate(() => document.querySelector('#pc .rv-pl').classList.contains('is-idle'));
  await page.mouse.move(200, 120); await wait(page, 100);
  const woke = await page.evaluate(() => !document.querySelector('#pc .rv-pl').classList.contains('is-idle'));
  check('lecteur : commandes cachées après le délai sans mouvement, revenues au mouvement', idle && woke);
  await page.focus('#pc .rv-pl'); await page.keyboard.press('k'); await wait(page, 200);
  const paused = await page.evaluate(() => [document.querySelector('#pc video').paused, document.querySelector('#pc .rv-pl').classList.contains('is-playing'),
    document.querySelector('#pc .rv-pl-bar .rv-pl-btn').getAttribute('aria-label')]);
  check('lecteur : K met en pause (bouton « Play » de nouveau)', paused[0] && !paused[1] && paused[2] === 'Play', JSON.stringify(paused));
  await page.click('#pm [data-revel-play]');
  const m = await page.waitForFunction(() => {
    const v = document.querySelector('#pm .rv-pl video');
    return v && v.currentTime > 0.3 && { line: !!document.querySelector('#pm .rv-pl-line span'), seek: !!document.querySelector('#pm .rv-pl-seek'),
      time: document.querySelector('#pm .rv-pl-time')?.textContent, big: getComputedStyle(document.querySelector('#pm .rv-pl-big')).display,
      btns: [...document.querySelectorAll('#pm .rv-pl-bar .rv-pl-btn')].map((b) => b.getAttribute('aria-label')) };
  }, null, { timeout: 8000 }).then((h) => h.jsonValue()).catch(() => null);
  check('lecteur Minimal : ligne d\'avancement, temps écoulé seul, pas de bouton central, son et plein écran',
    m && m.line && !m.seek && /^0:0\d$/.test(m.time) && m.big === 'none' && m.btns.join() === 'Pause,Mute,Full screen', JSON.stringify(m));
  await page.click('#pn [data-revel-play]'); await wait(page, 300);
  const n = await page.evaluate(() => { const v = document.querySelector('#pn video'); return v && { controls: v.controls, pl: !!document.querySelector('#pn .rv-pl') }; });
  check('lecteur Native : commandes du navigateur', n && n.controls && !n.pl, JSON.stringify(n));
  if (shots) {
    await page.hover('#pc .rv-pl'); await page.evaluate(() => { const v = document.querySelector('#pc video'); v.pause(); v.currentTime = 1.5; });
    await wait(page, 300);
    await page.screenshot({ path: `${shots}/lecteur-allures.png`, clip: { x: 0, y: 0, width: 520, height: 820 } });
  }
  check('lecteur : aucune erreur', errors.length === 0, errors.join(' | '));
  await page.close();
}

// Vidéo de la page aux commandes de Revel (D-231) : boîte qui reprend classe, style et
// identifiant ; commandes du navigateur retirées ; appui sur l'image : lecture puis pause ; vidéo
// sans commandes (fond animé) laissée telle quelle ; « Native » : commandes du navigateur.
{
  const webm = fs.readFileSync(path.join(here, 'fixtures/essai.webm'));
  const page = await browser.newPage({ viewport: { width: 1000, height: 900 } });
  const errors = []; page.on('pageerror', (e) => errors.push(e.message));
  await page.route('http://revel.test/**', (r) => {
    const u = r.request().url();
    if (u.endsWith('/assets/revel-actions.js')) return r.fulfill({ contentType: 'text/javascript', body: actions });
    if (u.endsWith('/v.webm')) return r.fulfill({ contentType: 'video/webm', body: webm });
    return r.fulfill({ contentType: 'text/html; charset=utf-8', body: `<!doctype html><html lang="en"><head><script src="/assets/revel-actions.js" defer></script>
<style>.film{width:480px;aspect-ratio:16/9;object-fit:cover;border-radius:12px;margin:0 0 20px}.grille>.film{display:block}</style></head><body>
<div class="grille"><video id="vc" class="film" src="/v.webm" controls muted playsinline data-revel-skin="cinema" style="outline:1px solid red"></video>
<video id="vm" class="film" src="/v.webm" controls data-revel-skin="minimal" data-revel-skin-opts="accent:#00ff88;bar:#00000000;icons:#ffffff;icon:line;play:none;size:56;shape:wide;show:time,volume,fullscreen;hide:2"></video>
<video id="vb" class="film" src="/v.webm" autoplay muted loop playsinline data-revel-skin="cinema"></video>
<video id="vn" class="film" src="/v.webm" controls></video></div></body></html>` });
  });
  await page.goto('http://revel.test/inline/'); await wait(page, 400);
  const st = await page.evaluate(() => {
    const host = document.getElementById('vc');
    const v = host && host.querySelector(':scope > video');
    const r = host.getBoundingClientRect();
    return host && v && { tag: host.tagName, cls: host.className, style: host.getAttribute('style'), controls: v.controls, vcls: v.getAttribute('class'),
      fit: getComputedStyle(v).objectFit, w: Math.round(r.width), h: Math.round(r.height), radius: getComputedStyle(host).borderRadius,
      bar: !!host.querySelector('.rv-pl-bar .rv-pl-seek'), muted: host.querySelector('.rv-pl-bar .rv-pl-btn:nth-of-type(2)')?.getAttribute('aria-label'),
      big: getComputedStyle(host.querySelector('.rv-pl-big')).display,
      bg: !!document.querySelector('#vb').closest('.rv-pl-host'), bgControls: document.querySelector('#vb').controls,
      native: document.querySelector('#vn').controls && !document.querySelector('#vn').closest('.rv-pl-host') };
  });
  check('vidéo de la page en Cinema : boîte avec classe, style et identifiant de la vidéo, commandes de Revel',
    st && st.tag === 'DIV' && st.cls === 'film rv-pl-host' && /outline/.test(st.style) && !st.controls && st.vcls === null && st.fit === 'cover'
      && st.w === 480 && st.h === 270 && st.radius === '12px' && st.bar && st.big === 'grid', JSON.stringify(st));
  check('vidéo coupée au départ : bouton « Rétablir le son »', st && st.muted === 'Unmute', st && st.muted);
  check('vidéo sans commandes (fond animé) et vidéo Native : laissées telles quelles', st && !st.bg && !st.bgControls && st.native, JSON.stringify(st));
  await page.click('#vc', { position: { x: 60, y: 40 } });
  const playing = await page.waitForFunction(() => { const v = document.querySelector('#vc video'); return v.currentTime > 0.3 && document.querySelector('#vc .rv-pl').classList.contains('is-playing'); },
    null, { timeout: 8000 }).then(() => true).catch(() => false);
  check('appui sur la vidéo : lecture', playing);
  await page.click('#vc', { position: { x: 60, y: 40 } }); await wait(page, 200);
  const paused = await page.evaluate(() => document.querySelector('#vc video').paused);
  check('second appui : pause', paused);
  const mm = await page.evaluate(() => {
    const host = document.getElementById('vm');
    return { line: !!host.querySelector('.rv-pl-line span'), accent: getComputedStyle(host.querySelector('.rv-pl')).getPropertyValue('--rv-pl-accent').trim(),
      btns: [...host.querySelectorAll('.rv-pl-bar .rv-pl-btn')].map((b) => b.getAttribute('aria-label')).join() };
  });
  check('vidéo de la page en Minimal, réglages avancés : ligne, accent, son et plein écran', mm.line && mm.accent === '#00ff88' && mm.btns === 'Play,Mute,Full screen', JSON.stringify(mm));
  if (shots) {
    await page.hover('#vc'); await wait(page, 300);
    await page.screenshot({ path: `${shots}/lecteur-video-page.png`, clip: { x: 0, y: 0, width: 520, height: 620 } });
  }
  check('vidéo de la page : aucune erreur', errors.length === 0, errors.join(' | '));
  await page.close();
}

await browser.close();
const bad = results.filter((x) => !x).length;
console.log(`\n${results.length - bad}/${results.length} essais réussis`);
process.exit(bad ? 1 : 0);
