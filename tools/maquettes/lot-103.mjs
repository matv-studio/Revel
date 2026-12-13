// Maquettes du 12/12/2026 (1.0.3) : actions au survol d'un calque, repli « structure » des calques,
// allure du lecteur vidéo (préréglages, réglages avancés). Interface réelle retouchée dans la page avant
// capture (comme lot-d221).
// Usage : node tools/maquettes/lot-103.mjs [dark|light] [noms,séparés]
// Pont : site Eyecandy sur 8191 ; interface sur 8170.
import { createRequire } from 'node:module';
import fs from 'node:fs';
const { chromium } = createRequire('/home/claude/revel/tools/')('playwright');
const OUT = '/home/claude/revel/docs/maquettes/2026-12-12';
fs.mkdirSync(OUT, { recursive: true });
const theme = process.argv[2] || 'dark';
const only = process.argv[3] ? process.argv[3].split(',') : null;
const mock = fs.readFileSync('/home/claude/revel/apps/revel-ui/dev/mock-tauri.js', 'utf8');
const SITE = 'http://127.0.0.1:8191';
const IMG = '/home/claude/revel/docs/templates/eyecandy';
const img = (n) => 'data:image/webp;base64,' + fs.readFileSync(`${IMG}/${n}.webp`).toString('base64');

// Icônes de l'interface (icons.rs) et du lecteur (site).
const ui = (d, s = 16) => `<svg class="icon" viewBox="0 0 16 16" width="${s}" height="${s}" aria-hidden="true" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">${d}</svg>`;
const I = {
  eye: ui('<path d="M2 8s2.25-4.25 6-4.25S14 8 14 8s-2.25 4.25-6 4.25S2 8 2 8z"/><circle cx="8" cy="8" r="1.75"/>'),
  eyeOff: ui('<path d="M2 8s2.25-4.25 6-4.25S14 8 14 8s-2.25 4.25-6 4.25S2 8 2 8z"/><circle cx="8" cy="8" r="1.75"/><path d="M3 13 13 3"/>'),
  copy: ui('<rect x="5.5" y="5.5" width="8" height="8" rx="1.5"/><path d="M10.5 5.5v-2a1 1 0 0 0-1-1h-6a1 1 0 0 0-1 1v6a1 1 0 0 0 1 1h2"/>'),
  trash: ui('<path d="M3 4.5h10M6.5 4.5V3h3v1.5M4.5 4.5l.5 8.5h6l.5-8.5"/>'),
  collapse: ui('<path d="m4.5 6 3.5-3 3.5 3M4.5 10l3.5 3 3.5-3"/>'),
  structure: ui('<rect x="2.5" y="2.5" width="11" height="11" rx="1.5"/><path d="M2.5 6.5h11M6.5 6.5v7"/>'),
  chevron: ui('<path d="m4.5 6.5 3.5 3.5 3.5-3.5"/>', 12),
  check: ui('<path d="m3.5 8.5 3 3 6-7"/>', 13),
  info: ui('<circle cx="8" cy="8" r="6"/><path d="M8 7.5v3.5M8 5h.01"/>', 13),
};
const P = (d, fill) => `<svg viewBox="0 0 24 24" width="100%" height="100%" aria-hidden="true" ${fill ? 'fill="currentColor" stroke="none"' : 'fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"'}>${d}</svg>`;
const V = {
  play: (solid) => P(solid ? '<path d="M8 5.5v13l10.5-6.5z"/>' : '<path d="M8 5.5v13l10.5-6.5z" stroke-linejoin="round"/>', solid),
  pause: (solid) => P(solid ? '<rect x="7" y="5" width="3.5" height="14" rx="1"/><rect x="13.5" y="5" width="3.5" height="14" rx="1"/>' : '<path d="M9 5.5v13M15 5.5v13"/>', solid),
  vol: (solid) => P(solid ? '<path d="M4 9.5h3.5L12 5.5v13l-4.5-4H4z"/><path d="M15.5 9a4 4 0 0 1 0 6" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round"/>' : '<path d="M4 9.5h3.5L12 5.5v13l-4.5-4H4z"/><path d="M15.5 9a4 4 0 0 1 0 6M18 6.5a7.5 7.5 0 0 1 0 11"/>', solid),
  full: (solid) => P('<path d="M4.5 9V4.5H9M15 4.5h4.5V9M19.5 15v4.5H15M9 19.5H4.5V15"/>', false),
  more: () => P('<circle cx="12" cy="6" r="1.6"/><circle cx="12" cy="12" r="1.6"/><circle cx="12" cy="18" r="1.6"/>', true),
};

const CSS = `
.mq-acts{display:none;flex:none;align-items:center;gap:1px;margin-left:auto;padding-left:4px}
.layer.mq-hover{background:var(--surface-hover)}
.layer.mq-hover.is-selected{background:var(--set-bg)}
.layer.mq-hover .layer-marks{display:none}
.layer.mq-hover .mq-acts{display:flex}
.mq-act{display:grid;place-items:center;width:20px;height:20px;border:0;padding:0;border-radius:var(--radius-sm);background:none;color:var(--text-muted)}
.mq-act svg.icon{width:13px;height:13px}
.mq-act.is-hot{background:var(--surface-active);color:var(--text)}
.mq-act.is-hot.is-danger{color:var(--danger-text)}
.mq-act.is-on{color:var(--text)}
.mq-tip{position:fixed;z-index:9999;padding:4px 8px;border-radius:var(--radius-sm);background:var(--surface-raised);box-shadow:var(--shadow-dialog);font-size:var(--text-xs);color:var(--text);white-space:nowrap;pointer-events:none}
.mq-tip kbd{font:inherit;color:var(--text-faint);margin-left:6px}
.mq-split{display:inline-flex;align-items:center}
.mq-split .icon-btn{border-radius:var(--radius-md) 0 0 var(--radius-md)}
.mq-split .mq-split-arrow{width:16px;border-radius:0 var(--radius-md) var(--radius-md) 0}
.mq-split .mq-split-arrow svg.icon{width:10px;height:10px}
.mq-btn-on{background:var(--surface-active)!important;color:var(--text)!important}
.mq-menu{position:fixed;z-index:9999;min-width:220px;padding:4px;border-radius:var(--radius-lg);background:var(--surface-raised);box-shadow:var(--shadow-dialog)}
.mq-menu .mi{display:flex;align-items:center;gap:8px;height:28px;padding:0 8px;border-radius:var(--radius-sm);font-size:var(--text-md);color:var(--text)}
.mq-menu .mi svg.icon{color:var(--text-muted)}
.mq-menu .mi.is-hot{background:var(--surface-hover)}
.mq-menu .mi kbd{margin-left:auto;font:inherit;font-size:var(--text-xs);color:var(--text-faint)}
/* Lecteur : tuiles des allures */
.mq-tiles{display:grid;grid-template-columns:repeat(3,1fr);gap:6px;width:100%}
.mq-tile{display:flex;flex-direction:column;gap:5px;align-items:stretch;padding:4px 4px 6px;border:1px solid var(--line-strong);border-radius:var(--radius-md);background:var(--surface-raised);color:var(--text-muted);font-size:var(--text-xs);font-weight:var(--weight-medium);text-align:center}
.mq-tile.is-on{border-color:var(--text);color:var(--text);background:var(--surface-active)}
.mq-tile .mq-mini{position:relative;height:40px;border-radius:3px;overflow:hidden;background:#000}
.mq-tile .mq-mini img{width:100%;height:100%;object-fit:cover;display:block;opacity:.8}
.mq-tile .mq-mini .mq-p{position:absolute;inset:0}
.mq-dis{opacity:.45}
.mq-sep{height:1px;background:var(--line);margin:4px 0}
.mq-num{display:flex;align-items:center;gap:4px}
.mq-num .input{width:64px}
.mq-sub{font-size:var(--text-xs);color:var(--text-faint);font-weight:var(--weight-medium);margin:4px 0 0}
`;
// Lecteur du site, trois allures (rendu dans la page : canevas ou planche).
const PLAYER_CSS = `
.mqp{--acc:#fff;--bar:rgba(16,16,16,.6);--ico:#fff;position:relative;width:100%;aspect-ratio:16/9;border-radius:var(--mqp-r,12px);overflow:hidden;background:#000;font:500 13px/1 system-ui,-apple-system,"Segoe UI",sans-serif;color:var(--ico)}
.mqp>img{position:absolute;inset:0;width:100%;height:100%;object-fit:cover;display:block}
.mqp i{display:block;width:var(--is,20px);height:var(--is,20px);flex:none}
.mqp .t{font-variant-numeric:tabular-nums;white-space:nowrap;opacity:.92}
/* Natif (navigateur) */
.mqp--native .bar{position:absolute;left:0;right:0;bottom:0;height:72px;padding:0 14px 10px;display:flex;align-items:flex-end;gap:12px;background:linear-gradient(transparent,rgba(0,0,0,.55))}
.mqp--native .row{display:flex;align-items:center;gap:12px;width:100%}
.mqp--native .trk{position:absolute;left:14px;right:14px;bottom:44px;height:4px;border-radius:2px;background:rgba(255,255,255,.35)}
.mqp--native .trk b{position:absolute;left:0;top:0;bottom:0;width:32%;border-radius:2px;background:#fff}
.mqp--native .sp{flex:1}
/* Minimal */
.mqp--min .bar{position:absolute;left:0;right:0;bottom:0;padding:0 14px 12px;display:flex;align-items:center;gap:10px;background:linear-gradient(transparent,rgba(0,0,0,.45));height:64px;align-items:flex-end}
.mqp--min .sp{flex:1}
.mqp--min .line{position:absolute;left:0;right:0;bottom:0;height:3px;background:rgba(255,255,255,.22)}
.mqp--min .line b{position:absolute;left:0;top:0;bottom:0;width:32%;background:var(--acc)}
/* Cinéma */
.mqp--cin .big{position:absolute;left:50%;top:50%;width:var(--pb,64px);height:var(--pb,64px);margin:calc(var(--pb,64px)/-2) 0 0 calc(var(--pb,64px)/-2);border-radius:var(--pbr,50%);display:grid;place-items:center;background:rgba(255,255,255,.18);backdrop-filter:blur(10px);box-shadow:inset 0 0 0 1px rgba(255,255,255,.25)}
.mqp--cin .big i{--is:26px;margin-left:3px}
.mqp--cin .pill{position:absolute;left:12px;right:12px;bottom:12px;height:40px;padding:0 12px;border-radius:var(--pr,999px);display:flex;align-items:center;gap:10px;background:var(--bar);backdrop-filter:blur(12px)}
.mqp--cin .pill i{--is:18px}
.mqp--cin .scrub{position:relative;flex:1;height:4px;border-radius:2px;background:rgba(255,255,255,.25)}
.mqp--cin .scrub b{position:absolute;left:0;top:0;bottom:0;width:32%;border-radius:2px;background:var(--acc)}
.mqp--cin .scrub u{position:absolute;left:32%;top:50%;width:12px;height:12px;margin:-6px 0 0 -6px;border-radius:50%;background:var(--acc);box-shadow:0 1px 4px rgba(0,0,0,.4)}
.mqp-cap{margin-top:10px;font:500 13px/1.3 system-ui,sans-serif;color:#9a9a9a;text-align:center}
`;
const player = (kind, poster, o = {}) => {
  const s = !!o.solid;
  if (kind === 'native') return `<div class="mqp mqp--native"><img src="${poster}" alt=""><div class="trk"><b></b></div><div class="bar"><div class="row"><i>${V.play(true)}</i><span class="t">0:15 / 0:48</span><span class="sp"></span><i>${V.vol(true)}</i><i>${V.full()}</i><i>${V.more()}</i></div></div></div>`;
  if (kind === 'min') return `<div class="mqp mqp--min" style="${o.style || ''}"><img src="${poster}" alt=""><div class="bar"><i>${V.pause(s)}</i><span class="t">0:15</span><span class="sp"></span><i>${V.vol(s)}</i><i>${V.full()}</i></div><div class="line"><b></b></div></div>`;
  return `<div class="mqp mqp--cin" style="${o.style || ''}"><img src="${poster}" alt="">${o.paused === false ? '' : `<div class="big"><i>${V.play(true)}</i></div>`}<div class="pill"><i>${V.play(s || true)}</i><div class="scrub"><b></b><u></u></div><span class="t">0:15 / 0:48</span><i>${V.vol(s)}</i><i>${V.full()}</i></div></div>`;
};

const browser = await chromium.launch();
const shot = async (page, name, clip) => { await page.waitForTimeout(400); await page.screenshot({ path: `${OUT}/${name}-${theme}.png`, clip }); console.log('ok', name); };
const open = async (w = 1440, h = 900) => {
  const page = await browser.newPage({ viewport: { width: w, height: h }, deviceScaleFactor: 1 });
  page.on('pageerror', (e) => console.log('pageerror', e.message.slice(0, 200)));
  await page.addInitScript(mock);
  await page.goto(`http://127.0.0.1:8170/#lang=en&theme=${theme}&simple=1&bridge=${encodeURIComponent(SITE)}`);
  await page.click('.site-open'); await page.waitForSelector('iframe.canvas-frame'); await page.waitForTimeout(4000);
  const later = page.locator('.dialog .btn', { hasText: /^Not now$/ }); if (await later.count()) { await later.first().click(); await page.waitForTimeout(300); }
  await page.addStyleTag({ content: CSS });
  return page;
};
const run = async (name, fn, w, h) => {
  if (only && !only.includes(name)) return;
  const page = await open(w, h);
  try { await fn(page); } catch (e) { console.log('ECHEC', name, e.message.split('\n')[0]); await page.screenshot({ path: `${OUT}/echec-${name}.png` }); }
  await page.close();
};
const tab = async (page, id) => { await page.click(`.dock-tab[data-panel="${id}"]`); await page.waitForTimeout(400); };
const frame = (page) => page.frames().find((f) => f.url().includes('rv='));
const leftPanel = (page) => page.evaluate(() => { const c = document.querySelector('.dock-col--left').getBoundingClientRect(); const gs = document.querySelectorAll('.dock-col--left .dock-group'); const g = gs[gs.length - 1].getBoundingClientRect(); return { x: Math.round(c.x), y: Math.round(g.y), width: Math.round(c.width), height: Math.round(g.bottom - g.y) }; });
// Groupe des calques agrandi (poignée entre les deux groupes de la colonne).
const tallLayers = (page) => page.evaluate(() => { const gs = document.querySelectorAll('.dock-col--left .dock-group'); if (gs.length > 1) { gs[0].style.flex = '0 0 150px'; gs[1].style.flex = '1 1 auto'; } });
// Boutons au survol d'une ligne (masquer, dupliquer, supprimer) ; `hot` : bouton survolé.
const hoverRow = (page, re, hot, hidden) => page.evaluate(({ re, hot, hidden, I }) => {
  const row = [...document.querySelectorAll('.layers-tree .layer')].find((l) => new RegExp(re).test(l.textContent.trim()));
  if (!row) throw new Error('ligne ' + re);
  row.classList.add('mq-hover');
  const acts = document.createElement('span'); acts.className = 'mq-acts';
  const b = (k, icon, label, extra = '') => `<button class="mq-act ${k === hot ? 'is-hot' : ''} ${extra}" title="${label}" data-k="${k}">${icon}</button>`;
  acts.innerHTML = b('hide', hidden ? I.eyeOff : I.eye, hidden ? 'Show layer' : 'Hide layer', hidden ? 'is-on' : '')
    + b('dup', I.copy, 'Duplicate') + b('del', I.trash, 'Delete', 'is-danger');
  row.appendChild(acts);
  if (hidden) row.classList.add('is-hidden-layer');
  if (hot) {
    const t = acts.querySelector(`[data-k="${hot}"]`).getBoundingClientRect();
    const tip = document.createElement('div'); tip.className = 'mq-tip';
    const txt = { hide: hidden ? 'Show layer' : 'Hide layer', dup: 'Duplicate', del: 'Delete' }[hot];
    const key = { hide: 'Ctrl+Shift+H', dup: 'Ctrl+D', del: 'Delete' }[hot];
    tip.innerHTML = `${txt}<kbd>${key}</kbd>`; document.body.appendChild(tip);
    const col = document.querySelector('.dock-col--left').getBoundingClientRect(); tip.style.left = Math.round(Math.min(t.left + t.width / 2 - tip.offsetWidth / 2, col.right - tip.offsetWidth - 6)) + 'px'; tip.style.top = Math.round(t.bottom + 6) + 'px';
  }
}, { re, hot, hidden, I });

// ------------------------------------------------------------------ 1. Calques : actions au survol
await run('calques-1', async (page) => {
  await tab(page, 'layers'); await tallLayers(page);
  await page.locator('.layers-tree .layer', { hasText: /^Navigation/ }).nth(1).click(); await page.waitForTimeout(600);
  await page.evaluate(() => { const t = document.querySelector('.layers-tree'); if (t) t.scrollTop = 0; });
  await page.mouse.move(700, 880);
  await hoverRow(page, '^TextEyecandy', 'dup');
  await shot(page, 'calques-1', await leftPanel(page));
});
// Calque masqué survolé : l'œil barré reste allumé (déjà visible sans survol).
await run('calques-2', async (page) => {
  await tab(page, 'layers'); await tallLayers(page);
  await page.evaluate(() => { const r = [...document.querySelectorAll('.layers-tree .layer')].find((l) => /^FigureAurora/.test(l.textContent.trim())); r.scrollIntoView({ block: 'center' }); });
  await page.waitForTimeout(300); await page.mouse.move(700, 880);
  await hoverRow(page, '^FigureAurora', 'hide', true);
  await shot(page, 'calques-2', await leftPanel(page));
});

// ------------------------------------------------------------------ 3. Calques : repli « structure »
// Cadres, piles, grilles et blocs de mise en page ouverts ; tout le reste replié.
const structure = async (page) => {
  await page.click('.layers-foot .icon-btn[aria-label="Collapse all"]'); await page.waitForTimeout(400);
  const KEEP = /^(Body|Frame|Stack|Grid|Section|Header|Footer|Main|Aside|Article|Page content|Main content|Room )/;
  for (let k = 0; k < 40; k++) {
    const done = await page.evaluate((src) => {
      const re = new RegExp(src);
      const rows = [...document.querySelectorAll('.layers-tree .layer')];
      const r = rows.find((l) => { const t = l.querySelector('.layer-toggle'); const name = (l.querySelector('.layer-label')?.textContent || '').trim(); return t && !t.classList.contains('is-hidden') && re.test(name) && !l.dataset.mqOpen && t.querySelector('path')?.getAttribute('d')?.startsWith('m6'); });
      if (!r) return true; r.dataset.mqOpen = '1'; r.querySelector('.layer-toggle').click(); return false;
    }, KEEP.source);
    if (done) break; await page.waitForTimeout(120);
  }
};
await run('calques-3', async (page) => {
  await tab(page, 'layers'); await tallLayers(page);
  await structure(page);
  // Variante A : le bouton du bas alterne « Structure » puis « Tout replier ».
  await page.evaluate((I) => {
    const b = document.querySelector('.layers-foot .icon-btn[aria-label="Collapse all"]');
    b.innerHTML = I.structure; b.classList.add('mq-btn-on');
    const r = b.getBoundingClientRect();
    const tip = document.createElement('div'); tip.className = 'mq-tip';
    tip.innerHTML = 'Structure only · click again: collapse all'; document.body.appendChild(tip);
    tip.style.left = Math.round(r.left) + 'px'; tip.style.top = Math.round(r.top - 34) + 'px';
  }, I);
  await shot(page, 'calques-3', await leftPanel(page));
});
await run('calques-4', async (page) => {
  await tab(page, 'layers'); await tallLayers(page);
  // Variante B : menu du bouton (flèche) : Tout replier, Structure seulement, Tout déplier.
  await page.evaluate((I) => {
    const b = document.querySelector('.layers-foot .icon-btn[aria-label="Collapse all"]');
    const w = document.createElement('span'); w.className = 'mq-split';
    b.replaceWith(w); w.appendChild(b); b.classList.add('mq-btn-on');
    const a = document.createElement('button'); a.className = 'icon-btn icon-btn--small mq-split-arrow mq-btn-on'; a.innerHTML = I.chevron; w.appendChild(a);
    const r = w.getBoundingClientRect();
    const m = document.createElement('div'); m.className = 'mq-menu';
    m.innerHTML = `<div class="mi">${I.collapse}<span>Collapse all</span><kbd>Alt+←</kbd></div>`
      + `<div class="mi is-hot">${I.structure}<span>Structure only</span><kbd>Alt+Shift+←</kbd></div>`
      + `<div class="mi">${I.collapse.replace('m4.5 6 3.5-3 3.5 3M4.5 10l3.5 3 3.5-3', 'm4.5 3 3.5 3 3.5-3M4.5 13l3.5-3 3.5 3')}<span>Expand all</span><kbd>Alt+→</kbd></div>`;
    document.body.appendChild(m);
    m.style.left = Math.round(r.left) + 'px'; m.style.top = Math.round(r.top - m.offsetHeight - 4) + 'px';
  }, I);
  await shot(page, 'calques-4', await leftPanel(page));
});

// ------------------------------------------------------------------ 5-6. Lecteur vidéo : allure
const poster = img('liquid-chrome-wide');
// Lecteur posé dans la page du canevas, à la place de la grande image de la première salle.
const putPlayer = (page, kind, o = {}) => frame(page).evaluate(({ html, css }) => {
  const st = document.createElement('style'); st.textContent = css; document.head.appendChild(st);
  const im = [...document.querySelectorAll('img')].map((i) => [i, i.getBoundingClientRect()]).filter(([, r]) => r.width > 300 && r.top >= 0 && r.top < innerHeight).sort((a, b) => b[1].width - a[1].width)[0];
  const host = document.createElement('div'); host.innerHTML = html;
  const target = im ? im[0] : document.querySelector('main') || document.body;
  const r = target.getBoundingClientRect();
  const el = host.firstElementChild; el.style.position = 'fixed'; el.style.left = '40px'; el.style.top = '96px'; el.style.width = Math.min(720, innerWidth - 80) + 'px'; el.style.zIndex = 9999; el.style.outline = '1.5px solid #4084ff'; el.style.outlineOffset = '0'; el.style.boxShadow = '0 20px 60px rgba(0,0,0,.35)';
  document.body.appendChild(el);
}, { html: player(kind, poster, o), css: PLAYER_CSS });
// Section « Player » des styles (avant « On click ») : allure en tuiles, interrupteur « Advanced ».
const playerSection = (page, sel, adv) => page.evaluate(({ sel, adv, I, minis }) => {
  const st = document.querySelector('[data-panel="styles"] .styles');
  const first = st.querySelector('details.style-section');
  const row = (label, tip, control, extra = '') => `<div class="style-row ${extra}"><span class="style-label" title="${tip}"><span class="style-label-text">${label}</span></span><div class="style-control">${control}</div></div>`;
  const color = (v, a) => `<div class="color-input is-here"><button style="--swatch: ${v}" class="color-swatch"></button><input class="nbox-input" type="text" value="${v.startsWith('rgba') ? '#101010' : v}"><span class="color-alpha">${a || '100%'}</span></div>`;
  const seg = (opts, on) => `<div class="seg seg--small" role="radiogroup">${opts.map((o) => `<button type="button" role="radio" class="${o === on ? 'is-on' : ''}"><span>${o}</span></button>`).join('')}</div>`;
  const sw = (on) => `<label class="switch"><input type="checkbox" ${on ? 'checked' : ''}><span class="switch-track"></span></label>`;
  const num = (v, u) => `<span class="mq-num"><input class="input input--mono" value="${v}"><span class="muted">${u}</span></span>`;
  const tiles = `<div class="mq-tiles">${[['native', 'Native'], ['min', 'Minimal'], ['cin', 'Cinema']].map(([k, l]) => `<button class="mq-tile ${k === sel ? 'is-on' : ''}" title="${{ native: 'The browser\'s own controls', min: 'Thin progress line, icons only', cin: 'Large play button, floating bar' }[k]}"><span class="mq-mini"><span class="mq-p">${minis[k]}</span></span><span>${l}</span></button>`).join('')}</div>`;
  let body = row('Style', 'Look of the player\'s controls on the published site. YouTube and Vimeo keep their own player: only the cover and its play button follow it', tiles, 'mq-tiles-row');
  body += row('Advanced', sel === 'native' ? 'The browser\'s controls cannot be restyled: choose Minimal or Cinema' : 'Set each part of the player', sw(adv), sel === 'native' ? 'mq-dis' : '');
  if (adv) {
    body += '<div class="mq-sep"></div>';
    body += row('Accent', 'Progress and handle', color('#ffffff'));
    body += row('Bar', 'Background of the controls bar', color('rgba(16,16,16,.6)', '60%'));
    body += row('Icons', 'Colour of the icons and the time', color('#ffffff'));
    body += row('Icon style', 'Drawn with a line or filled', seg(['Line', 'Solid'], 'Line'));
    body += row('Play button', 'Large button in the middle, before playing', seg(['Round', 'Square', 'None'], 'Round'));
    body += row('Button size', '', num(64, 'px'));
    body += row('Bar shape', '', seg(['Pill', 'Square', 'Wide'], 'Pill'));
    body += '<p class="mq-sub">Shown</p>';
    body += row('Time', '', sw(true)) + row('Volume', '', sw(true)) + row('Fullscreen', '', sw(true)) + row('Speed', 'Playback speed menu (0.5× to 2×)', sw(false));
    body += row('Hide after', 'Controls fade out when the pointer is still', num(2, 's'));
  }
  const d = document.createElement('details'); d.className = 'style-section mq-player'; d.open = true;
  d.innerHTML = `<summary><span>Player</span><i class="dot ${sel !== 'native' ? 'is-on' : ''}" aria-hidden="true"></i></summary><div class="style-section-body">${body}</div>`;
  first.parentNode.insertBefore(d, first);
  // Nom du calque : lecteur vidéo.
  const n = st.querySelector('.style-layerbar-name'); if (n) n.textContent = 'Video player';
  // Contenu d'une image remplacé par celui d'un lecteur (adresse de la vidéo, couverture).
  const c = st.querySelector('.insp-content'); if (c) { c.querySelectorAll('.crop-field, .tool-function').forEach((x) => x.remove()); const lab = c.querySelector('.image-tile-field .label'); if (lab) lab.textContent = 'Cover'; }
  st.querySelectorAll('.tool-function, .hover-media').forEach((x) => x.remove());
  const tf = document.createElement('div'); tf.className = 'insp-group tool-function';
  tf.innerHTML = `<div class="style-row"><span class="style-label"><span class="style-label-text">Function</span></span><div class="style-control"><div class="segmented segmented--small" role="radiogroup"><button type="button">Video</button><button type="button" class="is-on">Player</button><button type="button">Hover</button></div></div></div>`;
  if (c) c.after(tf);
  const sc = st.closest('.panel-pad') || st.parentElement; sc.scrollTop = 0;
}, { sel, adv, I, minis: { native: player('native', poster).replace('class="mqp mqp--native"', 'class="mqp mqp--native" style="--is:7px;font-size:5px;border-radius:0"').replace(/height:72px/g, ''), min: player('min', poster).replace('class="mqp mqp--min" style=""', 'class="mqp mqp--min" style="--is:7px;font-size:5px;border-radius:0"'), cin: player('cin', poster).replace('class="mqp mqp--cin" style=""', 'class="mqp mqp--cin" style="--is:6px;--pb:16px;font-size:5px;border-radius:0"') } });
const miniCss = (page) => page.addStyleTag({ content: PLAYER_CSS + '.mq-mini .mqp{position:absolute;inset:0;aspect-ratio:auto;height:100%}.mq-mini .mqp--native .bar{height:20px;padding:0 4px 3px;gap:3px}.mq-mini .mqp--native .row{gap:3px}.mq-mini .mqp--native .trk{left:4px;right:4px;bottom:13px;height:1.5px}.mq-mini .mqp--min .bar{height:20px;padding:0 4px 4px;gap:3px}.mq-mini .mqp--min .line{height:1.5px}.mq-mini .mqp--cin .pill{left:3px;right:3px;bottom:3px;height:10px;padding:0 3px;gap:3px}.mq-mini .mqp--cin .scrub{height:1.5px}.mq-mini .mqp--cin .scrub u{width:4px;height:4px;margin:-2px 0 0 -2px}.mq-mini .mqp--cin .big i{--is:8px;margin-left:1px}.mq-mini .mqp .t{display:none}' });
const right = (page) => page.evaluate(() => { const r = document.querySelector('.dock-col--right').getBoundingClientRect(); return { x: Math.round(r.x), y: Math.round(r.y), width: Math.round(r.width), height: Math.round(r.height) }; });
const selectImage = async (page) => { await tab(page, 'layers'); await page.locator('.layers-tree .layer', { hasText: /^Image/ }).first().click(); await page.waitForTimeout(900); await tab(page, 'styles'); };
await run('lecteur-1', async (page) => {
  await selectImage(page); await miniCss(page);
  await playerSection(page, 'cin', false);
  await shot(page, 'lecteur-1', await right(page));
});
await run('lecteur-2', async (page) => {
  await selectImage(page); await miniCss(page);
  await playerSection(page, 'cin', true);
  await shot(page, 'lecteur-2', await right(page));
}, 1440, 1100);
await run('lecteur-3', async (page) => {
  await selectImage(page); await miniCss(page);
  await playerSection(page, 'native', false);
  await shot(page, 'lecteur-3', await right(page));
});
// Planche : les trois allures sur le site publié (lecture en cours pour Minimal, avant lecture pour Cinéma).
if (!only || only.includes('lecteur-4')) {
  const page = await browser.newPage({ viewport: { width: 1440, height: 330 }, deviceScaleFactor: 1 });
  const bg = theme === 'dark' ? '#101010' : '#f4f4f4';
  await page.setContent(`<!doctype html><html><head><style>${PLAYER_CSS}body{margin:0;background:${bg};padding:40px;display:grid;grid-template-columns:repeat(3,1fr);gap:32px}</style></head><body>
<div>${player('native', poster)}<p class="mqp-cap">Native</p></div>
<div>${player('min', poster)}<p class="mqp-cap">Minimal</p></div>
<div>${player('cin', poster)}<p class="mqp-cap">Cinema</p></div></body></html>`);
  await page.waitForTimeout(300);
  await page.screenshot({ path: `${OUT}/lecteur-4-${theme}.png` }); console.log('ok', 'lecteur-4');
  await page.close();
}
await browser.close();
