// Maquettes du 13/12/2026 (1.0.4) : édition du texte, nouveau regard (canevas et panneau Styles),
// mise en forme d'une partie du texte (gras, italique, police, taille, couleur… par lettre).
// Usage : node tools/maquettes/lot-104-texte.mjs [dark|light] [noms,séparés]
// Pont : site Blog sur 8199 ; interface sur 8170.
import { createRequire } from 'node:module';
import fs from 'node:fs';
const { chromium } = createRequire('/home/claude/revel/tools/')('playwright');
const OUT = '/home/claude/revel/docs/maquettes/2026-12-13';
fs.mkdirSync(OUT, { recursive: true });
const theme = process.argv[2] || 'dark';
const only = process.argv[3] ? process.argv[3].split(',') : null;
const mock = fs.readFileSync('/home/claude/revel/apps/revel-ui/dev/mock-tauri.js', 'utf8');
const SITE = 'http://127.0.0.1:8199';
const ui = (d, s = 16) => `<svg class="icon" viewBox="0 0 16 16" width="${s}" height="${s}" aria-hidden="true" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">${d}</svg>`;
const I = {
  bold: ui('<path d="M5 3h4a2.5 2.5 0 0 1 0 5H5zM5 8h4.8a2.5 2.5 0 0 1 0 5H5z"/>'),
  italic: ui('<path d="M6.5 3h6M3.5 13h6M9.5 3l-3 10"/>'),
  under: ui('<path d="M4.5 2.5v5a3.5 3.5 0 0 0 7 0v-5M3.5 13.5h9"/>'),
  strike: ui('<path d="M3 8h10M11 4.5C10.4 3.6 9.3 3 8 3 6.3 3 5 4 5 5.3c0 .9.5 1.5 1.3 1.9M5 11.5c.6.9 1.7 1.5 3 1.5 1.7 0 3-1 3-2.3"/>'),
  link: ui('<path d="M6.5 9.5l3-3M7 4.5l1-1a2.8 2.8 0 0 1 4 4l-1 1M9 11.5l-1 1a2.8 2.8 0 0 1-4-4l1-1"/>'),
  more: ui('<circle cx="3.5" cy="8" r=".9" fill="currentColor"/><circle cx="8" cy="8" r=".9" fill="currentColor"/><circle cx="12.5" cy="8" r=".9" fill="currentColor"/>'),
  chev: ui('<path d="m4.5 6.5 3.5 3.5 3.5-3.5"/>', 12),
  clear: ui('<path d="M4 3.5h8M8 3.5 6 12.5M3 13.5l10-10"/>'),
  close: ui('<path d="M4.5 4.5l7 7M11.5 4.5l-7 7"/>', 12),
  sup: ui('<path d="M2.5 5l6 7M8.5 5l-6 7M11 3.5c.3-.6.9-1 1.6-1 .9 0 1.4.6 1.4 1.3 0 1.2-1.6 1.7-3 3.2h3"/>'),
  sub: ui('<path d="M2.5 3.5l6 7M8.5 3.5l-6 7M11 10c.3-.6.9-1 1.6-1 .9 0 1.4.6 1.4 1.3 0 1.2-1.6 1.7-3 3.2h3"/>'),
  caps: ui('<path d="M1.5 12 4.5 4l3 8M2.6 9.3h3.8M9 12V4h2.6a2 2 0 0 1 0 4H9h3a2 2 0 0 1 0 4H9z"/>'),
  sel: ui('<path d="M3 4.5h10M3 8h4.5M10 8h3M3 11.5h10"/><rect x="6.5" y="6" width="4" height="4" rx="1" fill="currentColor" stroke="none" opacity=".35"/>'),
  aa: '<span class="mq-aa">Aa</span>',
};
const CSS = `
.mq-bar{position:fixed;z-index:9999;display:flex;align-items:center;gap:2px;height:36px;padding:4px;border-radius:var(--radius-lg);
  background:var(--surface-raised);box-shadow:var(--shadow-dialog);font-family:var(--font);font-size:var(--text-sm);color:var(--text);box-sizing:border-box}
.mq-bar .sep{width:1px;align-self:stretch;margin:4px 3px;background:var(--line)}
.mq-bar .b{display:inline-grid;place-items:center;width:28px;height:28px;border-radius:var(--radius-md);color:var(--text-muted);flex:none}
.mq-bar .b.on{background:var(--surface-active);color:var(--text)}
.mq-bar .b.hot{background:var(--surface-hover);color:var(--text)}
.mq-bar .dd{display:inline-flex;align-items:center;gap:6px;height:28px;padding:0 6px 0 8px;border-radius:var(--radius-md);color:var(--text);white-space:nowrap}
.mq-bar .dd:hover{background:var(--surface-hover)}
.mq-bar .dd svg.icon{color:var(--text-muted)}
.mq-bar .dd.mixed span{color:var(--text-faint)}
.mq-bar .num{display:inline-flex;align-items:center;height:24px;width:44px;padding:0 6px;border-radius:var(--radius-sm);background:var(--bg);box-shadow:inset 0 0 0 1px var(--line-strong);font-variant-numeric:tabular-nums;justify-content:flex-end;color:var(--text)}
.mq-bar .num.mixed{color:var(--text-faint);justify-content:center}
.mq-bar .sw{width:16px;height:16px;border-radius:4px;box-shadow:inset 0 0 0 1px rgb(0 0 0 / .2);flex:none}
.mq-bar .set{color:var(--set-text)}
.mq-aa{font-family:var(--font);font-weight:var(--weight-strong);font-size:12px;letter-spacing:-.02em;color:var(--comp)}
.mq-menu{position:fixed;z-index:10000;min-width:220px;padding:4px;border-radius:var(--radius-lg);background:var(--surface-raised);box-shadow:var(--shadow-dialog);font-size:var(--text-md);color:var(--text)}
.mq-menu .mi{display:flex;align-items:center;gap:8px;height:28px;padding:0 8px;border-radius:var(--radius-sm)}
.mq-menu .mi svg.icon{color:var(--text-muted)}
.mq-menu .mi.is-hot{background:var(--surface-hover)}
.mq-menu .mi .note{margin-left:auto;font-size:var(--text-xs);color:var(--text-muted)}
.mq-menu .mi.danger{color:var(--danger-text)}
.mq-menu .mi.danger svg.icon{color:var(--danger-text)}
.mq-menu hr{border:0;border-top:1px solid var(--line);margin:4px 0}
.mq-menu .row{display:grid;grid-template-columns:96px 1fr;align-items:center;gap:8px;height:30px;padding:0 8px;font-size:var(--text-sm);color:var(--text-muted)}
.mq-menu .row .num{display:flex;align-items:center;justify-content:space-between;height:24px;padding:0 6px;border-radius:var(--radius-sm);background:var(--bg);box-shadow:inset 0 0 0 1px var(--line-strong);color:var(--text);font-variant-numeric:tabular-nums}
.mq-menu .row .num i{font-style:normal;color:var(--text-faint);font-size:var(--text-xs)}
.mq-menu .seg{display:flex;gap:2px;padding:2px;border:1px solid var(--line);border-radius:var(--radius-md);background:var(--bg)}
.mq-menu .seg span{flex:1;display:grid;place-items:center;height:22px;border-radius:4px;color:var(--text-muted)}
.mq-menu .seg span.on{background:var(--surface-active);color:var(--text)}
/* Champ « Text » du panneau : texte mis en forme, barre au focus. */
.mq-tf{display:flex;flex-direction:column;gap:6px}
.mq-tf-head{display:flex;align-items:center;justify-content:space-between;min-height:24px}
.mq-tf-head .lbl{font-size:var(--text-xs);font-weight:var(--weight-medium);color:var(--text-muted)}
.mq-tf-box{border:1px solid var(--line-strong);border-radius:var(--radius-md);background:var(--bg);overflow:hidden}
.mq-tf-box.focus{border-color:transparent;box-shadow:0 0 0 2px var(--focus)}
.mq-tf-tools{display:flex;align-items:center;gap:2px;height:30px;padding:0 3px;border-bottom:1px solid var(--line)}
.mq-tf-tools .b{display:inline-grid;place-items:center;width:24px;height:24px;border-radius:var(--radius-sm);color:var(--text-muted)}
.mq-tf-tools .b.on{background:var(--surface-active);color:var(--text)}
.mq-tf-tools .gap{flex:1}
.mq-tf-tools .count{font-size:var(--text-xs);color:var(--text-faint);font-variant-numeric:tabular-nums;padding-right:4px}
.mq-tf-text{padding:7px 8px 8px;font-size:var(--text-md);line-height:18px;color:var(--text);min-height:52px}
.mq-tf-text .mk{background:var(--selection);border-radius:2px;box-shadow:0 0 0 1px color-mix(in srgb,var(--text) 30%,transparent)}
.mq-tf-text .st{color:#c2410c;font-style:italic;font-weight:var(--weight-medium)}
.mq-tf-text .us{text-decoration:underline;text-decoration-color:var(--text-faint);text-underline-offset:2px}
/* Portée « Sélection » en tête du panneau. */
.mq-scope{display:flex;align-items:center;gap:6px;min-width:0}
.mq-scope .crumb{font-size:var(--text-md);font-weight:var(--weight-medium);color:var(--text-muted);white-space:nowrap}
.mq-scope .crumb-sep{color:var(--text-faint)}
.mq-chip{display:inline-flex;align-items:center;gap:6px;height:24px;padding:0 4px 0 8px;border-radius:12px;background:var(--set-bg);color:var(--set-text);font-size:var(--text-sm);font-weight:var(--weight-medium);white-space:nowrap;min-width:0;max-width:170px}
.mq-chip b{font-weight:var(--weight-medium);overflow:hidden;text-overflow:ellipsis}
.mq-chip .x{display:inline-grid;place-items:center;width:18px;height:18px;border-radius:9px}
.mq-chip .x:hover{background:color-mix(in srgb,var(--set-text) 20%,transparent)}
.mq-note{font-size:var(--text-xs);color:var(--text-faint)}
.mq-dim{opacity:.4}
.mq-mixed{color:var(--text-faint)!important;font-style:italic}
.mq-set .style-label-text{color:var(--set-text)!important}
.mq-btnrow{display:flex;gap:6px;padding-top:8px;flex-wrap:wrap}
.mq-selrow{display:flex;padding:2px 0 6px}
.mq-selrow .mq-chip{max-width:none;width:100%;box-sizing:border-box}
.mq-selrow .mq-chip b{flex:none}
.mq-selrow .mq-chip .q{flex:1;min-width:0;overflow:hidden;text-overflow:ellipsis;white-space:nowrap;font-weight:var(--weight-regular)}
.mq-set{color:var(--set-text)!important}
.mq-set .style-label-text{color:var(--set-text)!important}
`;
const browser = await chromium.launch();
const shot = async (page, name, clip) => { await page.waitForTimeout(400); await page.screenshot({ path: `${OUT}/${name}-${theme}.png`, clip }); console.log('ok', name); };
const open = async () => {
  const page = await browser.newPage({ viewport: { width: 1440, height: 900 }, deviceScaleFactor: 1 });
  page.on('pageerror', (e) => console.log('pageerror', e.message.slice(0, 200)));
  await page.addInitScript(mock);
  await page.goto(`http://127.0.0.1:8170/#lang=en&theme=${theme}&simple=1&bridge=${encodeURIComponent(SITE)}`);
  await page.click('.site-open'); await page.waitForSelector('iframe.canvas-frame'); await page.waitForTimeout(3500);
  const later = page.locator('.dialog .btn', { hasText: /^Not now$/ }); if (await later.count()) { await later.first().click(); await page.waitForTimeout(300); }
  await page.click('.dock-tab[data-panel="styles"]').catch(() => {});
  await page.addStyleTag({ content: CSS });
  return page;
};
const run = async (name, fn) => {
  if (only && !only.includes(name)) return;
  const page = await open();
  try { await fn(page); } catch (e) { console.log('ECHEC', name, e.message.split('\n')[0]); await page.screenshot({ path: `${OUT}/echec-${name}.png` }); }
  await page.close();
};
const frame = (page) => page.frames().find((f) => f.url().includes('rv='));
const right = (page) => page.evaluate(() => { const r = document.querySelector('.dock-col--right').getBoundingClientRect(); return { x: Math.round(r.x), y: Math.round(r.y), width: Math.round(r.width), height: Math.round(r.height) }; });
// Titre de l'accueil choisi ; « stories » mis en italique et en couleur (partie mise en forme).
const pickTitle = async (page) => {
  const f = frame(page);
  await f.evaluate(() => document.querySelector('h1').scrollIntoView({ block: 'center' }));
  await page.waitForTimeout(400);
  const pt = await f.evaluate(() => { const r = document.querySelector('h1').getBoundingClientRect(); return [r.x + 40, r.y + r.height / 2]; });
  const box = await page.locator('iframe.canvas-frame').boundingBox();
  const sc = await page.evaluate(() => { const fr = document.querySelector('iframe.canvas-frame'); const m = /scale\(([\d.]+)\)/.exec(fr.style.transform || ''); return m ? +m[1] : 1; });
  await page.mouse.click(box.x + pt[0] * sc, box.y + pt[1] * sc); await page.waitForTimeout(900);
  return { box, sc };
};
// Partie du titre mise en forme dans le canevas ; sélection dessinée (fond) ; rectangle rendu.
const styleWord = (page, { select, mixed }) => frame(page).evaluate(({ select, mixed }) => {
  const h = document.querySelector('h1');
  const t = h.firstChild;
  const txt = t.textContent;
  const i = txt.indexOf('stories');
  const before = txt.slice(0, i), after = txt.slice(i + 7);
  h.innerHTML = '';
  h.append(before);
  const sp = document.createElement('span');
  sp.textContent = 'stories';
  sp.style.cssText = 'font-style:italic;color:#c2410c;font-weight:500';
  h.append(sp, after.replace(/^,/, ','));
  for (const b of document.querySelectorAll('revel-overlay')) b.style.display = 'none';
  const r = document.createRange();
  if (mixed) { r.setStart(h.firstChild, 0); r.setEnd(sp.firstChild, 7); } else r.selectNodeContents(sp);
  const sel = window.getSelection(); sel.removeAllRanges(); sel.addRange(r);
  const st = document.createElement('style');
  st.textContent = '::selection{background:rgba(109,140,255,.35)} h1{outline:1.5px solid #6d8cff;outline-offset:6px;caret-color:#6d8cff}';
  document.head.appendChild(st);
  const b = r.getBoundingClientRect();
  return { left: b.left, top: b.top, width: b.width, bottom: b.bottom };
}, { select, mixed });
// Barre de mise en forme au-dessus de la sélection (coordonnées de l'interface).
const bar = (page, rect, { box, sc }, mixed) => page.evaluate(({ I, rect, box, sc, mixed }) => {
  const b = document.createElement('div'); b.className = 'mq-bar';
  b.innerHTML =
    `<span class="dd" title="Text style">${I.aa}<span>${mixed ? 'Mixed' : 'Heading 1'}</span>${I.chev}</span><span class="sep"></span>`
    + `<span class="dd ${mixed ? 'mixed' : ''}" title="Font"><span>Fraunces</span>${I.chev}</span>`
    + `<span class="dd ${mixed ? 'mixed' : ''}" title="Weight"><span class="${mixed ? '' : 'set'}">${mixed ? 'Mixed' : 'Medium'}</span>${I.chev}</span>`
    + `<span class="num ${mixed ? 'mixed' : ''}" title="Size (px)">${mixed ? '–' : '56'}</span>`
    + `<span class="b" title="Color"><span class="sw" style="background:${mixed ? 'conic-gradient(#1a1a1a 0 50%,#c2410c 0)' : '#c2410c'}"></span></span><span class="sep"></span>`
    + `<span class="b" title="Bold (Ctrl+B)">${I.bold}</span><span class="b ${mixed ? '' : 'on'}" title="Italic (Ctrl+I)">${I.italic}</span>`
    + `<span class="b" title="Underline (Ctrl+U)">${I.under}</span><span class="b" title="Link (Ctrl+K)">${I.link}</span><span class="sep"></span>`
    + `<span class="b ${mixed ? '' : 'hot'}" title="More">${I.more}</span>`;
  document.body.appendChild(b);
  const cx = box.x + (rect.left + rect.width / 2) * sc;
  b.style.left = Math.round(Math.max(box.x + 8, cx - b.offsetWidth / 2)) + 'px';
  b.style.top = Math.round(box.y + rect.top * sc - b.offsetHeight - 10) + 'px';
  return b.getBoundingClientRect().toJSON();
}, { I, rect, box, sc, mixed });

// Panneau Styles : portée « Sélection » et section Texte de la partie choisie.
const panelSelection = (page, mixed) => page.evaluate(({ I, mixed }) => {
  const P = document.querySelector('[data-panel="styles"] .styles');
  // Portée : ligne sous le nom du calque, « Selection “stories” 7 characters × ».
  const target = P.querySelector('.style-target');
  const row = document.createElement('div'); row.className = 'mq-selrow';
  row.innerHTML = `<span class="mq-chip" title="Styles set here apply to the selected characters only">${I.sel}<b>Selection</b><span class="q">${mixed ? '“Slow stories”' : '“stories”'}</span><span class="x" title="Back to the whole layer (Esc)">${I.close}</span></span>`;
  target.after(row);
  // Champ « Text » : texte mis en forme, barre au focus, partie choisie marquée.
  const tf = P.querySelector('.text-fields');
  const box = document.createElement('div'); box.className = 'mq-tf';
  box.innerHTML = `<div class="mq-tf-head"><span class="lbl" title="Text of the layer. Select words to style them on their own">Text</span></div>`
    + `<div class="mq-tf-box focus"><div class="mq-tf-tools"><span class="b">${I.bold}</span><span class="b ${mixed ? '' : 'on'}">${I.italic}</span><span class="b">${I.under}</span><span class="b">${I.link}</span><span class="b">${I.clear}</span><span class="gap"></span><span class="count">${mixed ? '12' : '7'} / 36</span></div>`
    + `<div class="mq-tf-text">${mixed ? '<span class="mk">Slow <span class="st">stories</span></span>' : 'Slow <span class="mk st">stories</span>'}, written on the road.</div></div>`;
  tf.replaceWith(box);
  // Réglages sans objet pour des lettres (niveau, mise en page, espacement…) : cachés ; Texte seul.
  P.querySelector('.content-settings')?.remove();
  const secs = [...P.querySelectorAll(':scope > details.style-section')];
  for (const s of secs) if (!/^Text/.test(s.querySelector('summary').textContent.trim())) s.remove();
  const text = P.querySelector(':scope > details.style-section');
  text.open = true;
  const rowOf = (prop) => text.querySelector(`.style-row[data-prop="${prop}"]`);
  const setLabel = (r) => r && r.querySelector('.style-label').classList.add('mq-set');
  const selVal = (prop, v, faint) => { const r = rowOf(prop); const sel = r?.querySelector('select'); if (!sel) return r; sel.options[0].textContent = v; sel.selectedIndex = 0; sel.parentElement.classList.remove('is-unset'); if (faint) sel.classList.add('mq-mixed'); return r; };
  const ts = text.querySelector('.style-row:first-child');
  if (mixed) {
    const tsv = [...ts.querySelectorAll('*')].find((e) => e.children.length === 0 && e.textContent.trim() === 'None'); if (tsv) { tsv.textContent = 'Mixed'; tsv.classList.add('mq-mixed'); }
    selVal('font-weight', 'Mixed', true);
    const sz = rowOf('font-size').querySelector('input'); sz.placeholder = 'Mixed'; sz.classList.add('mq-mixed');
    const c = rowOf('color'); c.querySelector('.color-swatch').style.setProperty('--swatch', 'conic-gradient(#1d1b18 0 50%,#c2410c 0)'); c.querySelector('.color-swatch').style.background = 'conic-gradient(#1d1b18 0 50%,#c2410c 0)'; const ci = c.querySelector('input'); ci.placeholder = 'Mixed'; ci.classList.add('mq-mixed');
    const it = rowOf('font-style').querySelector('button'); it.style.boxShadow = 'inset 0 0 0 1px var(--line-strong)'; it.title = 'Italic: mixed';
  } else {
    setLabel(selVal('font-weight', 'Medium'));
    const sz = rowOf('font-size').querySelector('input'); sz.placeholder = '56';
    const c = rowOf('color'); c.querySelector('.color-swatch').style.setProperty('--swatch', '#c2410c'); c.querySelector('input').value = '#C2410C'; setLabel(c);
    const st = rowOf('font-style'); st.querySelector('button').setAttribute('aria-pressed', 'true'); setLabel(st);
  }
  for (const prop of ['line-height', 'text-align']) rowOf(prop)?.classList.add('mq-dim');
  text.querySelector('.style-fold, details')?.remove();
  for (const r of [...text.querySelectorAll('.style-row')]) if (/^(Line wrapping|Breaking|Long words|Word break|Truncate|Columns)/.test(r.querySelector('.style-label')?.textContent.trim() || '')) r.remove();
  const foot = document.createElement('div'); foot.className = 'mq-btnrow';
  foot.innerHTML = `<button class="btn btn--small" type="button" title="Remove every style set on the selected characters (Ctrl+\\)">${I.clear}<span>Clear formatting</span></button><button class="btn btn--small" type="button" title="Save these values as a text style used by other texts">${I.sel}<span>Make a text style</span></button>`;
  (text.querySelector('.style-section-body') || text).appendChild(foot);
  (P.closest('.panel-pad') || P.parentElement).scrollTop = 0;
}, { I, mixed });

// 1. Canevas : partie du titre choisie, barre de mise en forme (style de texte, police, graisse,
// taille, couleur, gras, italique, souligné, lien, plus).
await run('texte-1', async (page) => {
  const pos = await pickTitle(page);
  const rect = await styleWord(page, { select: true, mixed: false });
  await bar(page, rect, pos, false);
  await shot(page, 'texte-1', { x: 330, y: 90, width: 810, height: 420 });
});
// 2. Menu « Plus » de la barre : interlettrage, hauteur, casse, exposant / indice, effacer.
await run('texte-2', async (page) => {
  const pos = await pickTitle(page);
  const rect = await styleWord(page, { select: true, mixed: false });
  const b = await bar(page, rect, pos, false);
  await page.evaluate(({ I, b }) => {
    const m = document.createElement('div'); m.className = 'mq-menu';
    m.innerHTML = `<div class="row"><span>Letter spacing</span><span class="num">-1.5<i>%</i></span></div>`
      + `<div class="row"><span>Case</span><span class="seg"><span class="on">–</span><span>AA</span><span>aa</span><span>Aa</span></span></div>`
      + `<div class="row"><span>Position</span><span class="seg"><span class="on">–</span><span>x²</span><span>x₂</span></span></div>`
      + `<div class="row"><span>Highlight</span><span class="num"><span style="display:inline-flex;align-items:center;gap:6px"><span style="width:14px;height:14px;border-radius:3px;background:repeating-conic-gradient(#8885 0 25%,transparent 0 50%) 0/6px 6px"></span>None</span></span></div>`
      + `<hr><div class="mi">${I.strike}<span>Strikethrough</span><span class="note">Ctrl+Shift+X</span></div>`
      + `<div class="mi">${I.sel}<span>Make a text style…</span></div>`
      + `<hr><div class="mi danger">${I.clear}<span>Clear formatting</span><span class="note">Ctrl+\\</span></div>`;
    document.body.appendChild(m);
    m.style.left = Math.round(b.right - m.offsetWidth) + 'px'; m.style.top = Math.round(b.bottom + 6) + 'px';
  }, { I, b });
  await shot(page, 'texte-2', { x: 330, y: 90, width: 810, height: 560 });
});
// 3. Panneau Styles pendant la modification : portée « Sélection », champ Texte mis en forme,
// section Texte appliquée aux lettres choisies (valeurs réglées ici en bleu).
await run('texte-3', async (page) => {
  const pos = await pickTitle(page);
  const rect = await styleWord(page, { select: true, mixed: false });
  await bar(page, rect, pos, false);
  await panelSelection(page, false);
  await shot(page, 'texte-3', await right(page));
});
// 4. Sélection qui couvre des parties différentes : valeurs « Mixed », taille vide.
await run('texte-4', async (page) => {
  const pos = await pickTitle(page);
  const rect = await styleWord(page, { select: true, mixed: true });
  await bar(page, rect, pos, true);
  await panelSelection(page, true);
  await shot(page, 'texte-4', { x: 330, y: 90, width: 1110, height: 520 });
});
// 5. Calque choisi, hors modification : champ Texte avec la mise en forme visible, barre au focus.
await run('texte-5', async (page) => {
  await pickTitle(page);
  await styleWord(page, { select: false, mixed: false });
  await frame(page).evaluate(() => { window.getSelection().removeAllRanges(); for (const s of document.querySelectorAll('style')) if (/::selection/.test(s.textContent)) s.textContent = ''; });
  await page.evaluate(({ I }) => {
    const tf = document.querySelector('[data-panel="styles"] .text-fields');
    const box = document.createElement('div'); box.className = 'mq-tf';
    box.innerHTML = `<div class="mq-tf-head"><span class="lbl" title="Text of the layer. Select words to style them on their own">Text</span></div>`
      + `<div class="mq-tf-box"><div class="mq-tf-text">Slow <span class="st">stories</span>, written on the road.</div></div>`;
    tf.replaceWith(box);
    const pad = document.querySelector('[data-panel="styles"] .panel-pad') || document.querySelector('[data-panel="styles"]');
    pad.scrollTop = 0;
  }, { I });
  await shot(page, 'texte-5', await right(page));
});
await browser.close();
