// Maquettes du 14/12/2026 (1.0.5) : outil « Search » (recherche dans la page, dans le site, dans une
// liste du CMS ; boutons de filtres associés ; allures ; page exclue de la recherche du site).
// Usage : node tools/maquettes/lot-105-recherche.mjs [dark|light] [noms,séparés]
// Pont : site Docs (modèle « docs », styles par calque) sur 8199 ; interface sur 8170.
import { createRequire } from 'node:module';
import fs from 'node:fs';
const { chromium } = createRequire('/home/claude/revel/tools/')('playwright');
const OUT = '/home/claude/revel/docs/maquettes/2026-12-14';
fs.mkdirSync(OUT, { recursive: true });
const theme = process.argv[2] || 'dark';
const only = process.argv[3] ? process.argv[3].split(',') : null;
const mock = fs.readFileSync('/home/claude/revel/apps/revel-ui/dev/mock-tauri.js', 'utf8');
const SITE = 'http://127.0.0.1:8199';

// Icônes de l'interface (trait 1.5, 16 px).
const ui = (d, s = 16) => `<svg class="icon" viewBox="0 0 16 16" width="${s}" height="${s}" aria-hidden="true" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">${d}</svg>`;
const I = {
  search: ui('<circle cx="7" cy="7" r="4.5"/><path d="m10.5 10.5 3 3"/>'),
  chev: ui('<path d="m4.5 6.5 3.5 3.5 3.5-3.5"/>', 12),
  page: ui('<path d="M4 2.5h5.5L12 5v8.5H4z"/><path d="M9.5 2.5V5H12"/>'),
  site: ui('<circle cx="8" cy="8" r="5.5"/><path d="M2.5 8h11M8 2.5c1.6 1.7 2.3 3.6 2.3 5.5S9.6 11.8 8 13.5C6.4 11.8 5.7 9.9 5.7 8S6.4 4.2 8 2.5z"/>'),
  list: ui('<path d="M6 4h7.5M6 8h7.5M6 12h7.5"/><circle cx="3" cy="4" r=".8" fill="currentColor"/><circle cx="3" cy="8" r=".8" fill="currentColor"/><circle cx="3" cy="12" r=".8" fill="currentColor"/>'),
  filter: ui('<path d="M2.5 4h11M4.5 8h7M6.5 12h3"/>'),
  plus: ui('<path d="M8 3.5v9M3.5 8h9"/>', 14),
  link: ui('<path d="M6.5 9.5l3-3M7 4.5l1-1a2.8 2.8 0 0 1 4 4l-1 1M9 11.5l-1 1a2.8 2.8 0 0 1-4-4l1-1"/>', 14),
  up: ui('<path d="m4.5 9.5 3.5-3.5 3.5 3.5"/>', 14),
  down: ui('<path d="m4.5 6.5 3.5 3.5 3.5-3.5"/>', 14),
  close: ui('<path d="M4.5 4.5l7 7M11.5 4.5l-7 7"/>', 14),
  layer: ui('<rect x="2.5" y="5" width="11" height="6" rx="3"/><circle cx="5.5" cy="8" r="1.2"/>'),
  doc: ui('<path d="M4 2.5h5.5L12 5v8.5H4z"/><path d="M6 8h4M6 10.5h4"/>', 14),
  hash: ui('<path d="M6 2.5 5 13.5M11 2.5l-1 11M3 6h10.5M2.5 10H13"/>', 14),
  enter: ui('<path d="M12.5 3.5v4a2 2 0 0 1-2 2h-7M6 7l-2.5 2.5L6 12"/>', 12),
};

// Habillage des maquettes dans l'interface (jetons de l'interface uniquement).
const CSS = `
.mq-panel .insp-group{display:flex;flex-direction:column;gap:10px}
.mq-panel .field-pair{display:grid;grid-template-columns:1fr 1fr;gap:8px}
.mq-panel .segmented{width:100%}
.mq-panel .segmented button{display:inline-flex;align-items:center;justify-content:center;gap:6px}
.mq-panel .segmented button svg.icon{color:inherit}
.mq-panel .chips .chip--choice{gap:4px}
.mq-panel .mq-sub{margin:4px 0 0;font-size:var(--text-xs);font-weight:var(--weight-medium);color:var(--text-muted)}
.mq-panel .mq-line{display:flex;align-items:center;justify-content:space-between;gap:8px;min-height:24px;font-size:var(--text-sm);color:var(--text)}
.mq-panel .mq-line .muted{color:var(--text-muted)}
.mq-panel .mq-linked{display:flex;align-items:center;gap:8px;height:32px;padding:0 8px;border:var(--border) solid var(--line-strong);border-radius:var(--radius-md);font-size:var(--text-sm);color:var(--text)}
.mq-panel .mq-linked svg.icon{color:var(--comp)}
.mq-panel .mq-linked .mq-x{margin-left:auto;color:var(--text-faint)}
.mq-panel .mq-linked .muted{color:var(--text-muted)}
.mq-panel .mq-add{border:0;background:none;font:inherit;align-self:flex-start;display:inline-flex;align-items:center;gap:6px;height:28px;padding:0 8px;border-radius:var(--radius-md);color:var(--text-muted);font-size:var(--text-sm)}
.mq-panel .mq-add:hover{background:var(--surface-hover);color:var(--text)}
.mq-panel .mq-preview{display:flex;align-items:center;gap:6px}
.mq-panel .mq-preview .input{flex:1}
.mq-panel .mq-lang{flex:none;display:inline-grid;place-items:center;height:20px;padding:0 6px;border-radius:var(--radius-sm);background:var(--surface-active);color:var(--text-muted);font-size:var(--text-xs);font-weight:var(--weight-medium)}
.mq-panel .mq-swatch{display:flex;align-items:center;gap:8px;height:28px;padding:0 8px;border:var(--border) solid var(--line-strong);border-radius:var(--radius-md);font-size:var(--text-sm);color:var(--text)}
.mq-panel .mq-swatch i{width:14px;height:14px;border-radius:4px;box-shadow:inset 0 0 0 1px rgb(0 0 0 / .2)}
.mq-panel .mq-swatch .tok{margin-left:auto;color:var(--comp);font-size:var(--text-xs)}
.mq-panel .mq-parts{display:flex;flex-wrap:wrap;gap:4px}
.mq-panel .mq-parts span{display:inline-flex;align-items:center;height:22px;padding:0 8px;border-radius:11px;background:var(--surface-active);color:var(--text-muted);font-size:var(--text-xs)}
.mq-panel .skin-tiles.mq-4{grid-template-columns:repeat(4,minmax(0,1fr))}
.mq-thumb{position:relative;display:block;aspect-ratio:16/11;border-radius:var(--radius-sm);overflow:hidden;background:#f1f5f9}
.mq-thumb b{position:absolute;left:12%;right:12%;top:26%;height:18%;border-radius:3px;background:#fff;box-shadow:inset 0 0 0 1px #94a3b8}
.mq-thumb[data-s=line] b{background:none;box-shadow:inset 0 -1.5px 0 #0f172a;border-radius:0}
.mq-thumb[data-s=pill] b{border-radius:999px;background:#e2e8f0;box-shadow:none}
.mq-thumb[data-s=window]{background:#64748b}
.mq-thumb[data-s=window] b{top:16%;height:16%;border-radius:3px 3px 0 0;box-shadow:none}
.mq-thumb[data-s=window] u{position:absolute;left:12%;right:12%;top:32%;height:46%;border-radius:0 0 3px 3px;background:#fff;
  background-image:linear-gradient(#cbd5e1,#cbd5e1),linear-gradient(#e2e8f0,#e2e8f0),linear-gradient(#cbd5e1,#cbd5e1);
  background-size:60% 2px,45% 2px,55% 2px;background-position:6px 6px,6px 13px,6px 20px;background-repeat:no-repeat}
.mq-thumb s{position:absolute;left:12%;right:12%;top:50%;height:30%;border-radius:3px;background:#fff;box-shadow:0 2px 6px rgb(15 23 42 / .18);
  background-image:linear-gradient(#cbd5e1,#cbd5e1),linear-gradient(#e2e8f0,#e2e8f0);background-size:60% 2px,40% 2px;background-position:6px 5px,6px 11px;background-repeat:no-repeat}
.mq-thumb[data-s=window] s{display:none}
.mq-hot{background:var(--surface-hover)!important;color:var(--text)!important;box-shadow:inset 0 0 0 1px var(--focus)}
.mq-tip{position:fixed;z-index:10001;max-width:260px;padding:6px 8px;border-radius:var(--radius-md);background:var(--tooltip-bg,var(--surface-raised));color:var(--tooltip-text,var(--text));font-size:var(--text-xs);line-height:1.4;box-shadow:var(--shadow-dialog)}
`;

// Recherche posée sur la page (site Docs) : styles du site seulement (variables du thème).
const SITE_CSS = `
.rv-search{position:relative;max-width:560px;margin-top:28px;font-family:inherit}
.rv-search__field{display:flex;align-items:center;gap:10px;height:48px;padding:0 14px;border:1px solid var(--line-strong);border-radius:var(--radius);background:var(--bg);color:var(--muted);font-size:16px;box-shadow:0 1px 2px rgb(15 23 42 / .04)}
.rv-search__field svg{flex:none;width:18px;height:18px}
.rv-search__field .q{flex:1;color:var(--text)}
.rv-search__field .ph{flex:1}
.rv-search__field kbd{font:inherit;font-size:12px;padding:2px 6px;border-radius:6px;border:1px solid var(--line-strong);color:var(--muted)}
.rv-search__field.is-focus{border-color:var(--accent);box-shadow:0 0 0 3px color-mix(in srgb,var(--accent) 22%,transparent)}
.rv-search__count{display:flex;align-items:center;gap:2px;color:var(--muted);font-size:14px}
.rv-search__count i{display:inline-grid;place-items:center;width:24px;height:24px;border-radius:6px;font-style:normal}
.rv-search__results{position:absolute;left:0;right:0;top:56px;z-index:5;padding:6px;border:1px solid var(--line);border-radius:var(--radius-lg);background:var(--bg);box-shadow:0 18px 40px rgb(15 23 42 / .16)}
.rv-search__group{padding:8px 10px 4px;font-size:12px;font-weight:600;letter-spacing:.04em;text-transform:uppercase;color:var(--muted)}
.rv-search__hit{display:grid;gap:2px;padding:9px 10px;border-radius:10px;color:var(--text);text-decoration:none}
.rv-search__hit.is-active{background:var(--surface)}
.rv-search__hit b{font-size:15px;font-weight:600}
.rv-search__hit p{margin:0;font-size:14px;line-height:1.45;color:var(--muted)}
.rv-search__sub{display:flex;align-items:center;gap:8px;margin:0 0 0 12px;padding:6px 10px;border-left:1px solid var(--line);font-size:14px;color:var(--text)}
.rv-search__sub span{color:var(--muted)}
.rv-search mark,.rv-mark{background:color-mix(in srgb,var(--accent) 22%,transparent);color:inherit;border-radius:3px;padding:0 1px}
.rv-mark.is-current{background:var(--accent);color:var(--accent-ink)}
.rv-search__foot{display:flex;gap:14px;padding:8px 10px 4px;border-top:1px solid var(--line);margin-top:4px;font-size:12px;color:var(--muted)}
.rv-search__foot kbd{font:inherit;padding:0 5px;border-radius:5px;border:1px solid var(--line-strong)}
.rv-filters{display:flex;flex-wrap:wrap;gap:8px;margin-top:14px}
.rv-filters button{height:34px;padding:0 14px;border:1px solid var(--line-strong);border-radius:999px;background:none;color:var(--text);font:inherit;font-size:14px}
.rv-filters button.is-active{background:var(--text);border-color:var(--text);color:var(--bg)}
.rv-filters button span{margin-left:6px;color:var(--muted)}
.rv-filters button.is-active span{color:inherit;opacity:.7}
.rv-empty{display:none}
.rv-sel{outline:1.5px solid #6d8cff;outline-offset:4px;border-radius:2px}
.rv-dim{display:none!important}
/* Fenêtre (allure « Window ») : la page voilée, la recherche au centre. */
.rv-veil{position:fixed;inset:0;z-index:40;background:rgb(15 23 42 / .5)}
.rv-window{position:fixed;z-index:41;left:50%;top:84px;width:min(640px,calc(100% - 48px));transform:translateX(-50%);border:1px solid var(--line);border-radius:16px;background:var(--bg);box-shadow:0 30px 80px rgb(15 23 42 / .35);overflow:hidden}
.rv-window .rv-search__field{height:56px;border:0;border-bottom:1px solid var(--line);border-radius:0;box-shadow:none;font-size:17px}
.rv-window .rv-filters{margin:0;padding:12px 14px 4px}
.rv-window .rv-list{padding:6px}
`;

const browser = await chromium.launch();
const shot = async (page, name) => { await page.waitForTimeout(500); await page.screenshot({ path: `${OUT}/${name}-${theme}.png` }); console.log('ok', name); };
const open = async () => {
  const page = await browser.newPage({ viewport: { width: 1440, height: 900 }, deviceScaleFactor: 1 });
  page.on('pageerror', (e) => console.log('pageerror', e.message.slice(0, 200)));
  await page.addInitScript(mock);
  await page.goto(`http://127.0.0.1:8170/#lang=en&theme=${theme}&simple=1&bridge=${encodeURIComponent(SITE)}`);
  await page.click('.site-open'); await page.waitForSelector('iframe.canvas-frame'); await page.waitForTimeout(3000);
  for (const t of ['Switch', 'Not now']) { const b = page.locator('.overlay .btn, .dialog .btn', { hasText: new RegExp('^' + t + '$') }); if (await b.count()) { await b.first().click(); await page.waitForTimeout(1500); } }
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

// Recherche dans la page du site (canevas) : champ sous le sous-titre, contenu selon la maquette.
const placeSearch = (page, html, { dark } = {}) => frame(page).evaluate(({ html, css, I, dark }) => {
  const st = document.createElement('style'); st.textContent = css; document.head.appendChild(st);
  for (const b of document.querySelectorAll('revel-overlay')) b.style.display = 'none';
  if (dark) document.documentElement.style.colorScheme = 'dark';
  const lead = [...document.querySelectorAll('p')].find((p) => /User guide and API reference/.test(p.textContent));
  const box = document.createElement('div'); box.className = 'rv-search'; box.innerHTML = html.replace(/@search@/g, I.search);
  lead.after(box);
  window.scrollTo(0, 0);
  return true;
}, { html, css: SITE_CSS, I, dark });

// Panneau Styles : réglages de l'outil (remplace le contenu du panneau).
const panel = (page, html) => page.evaluate(({ html }) => {
  const P = document.querySelector('[data-panel="styles"] .styles');
  P.innerHTML = `<div class="content-settings mq-panel">${html}</div>`;
  document.querySelector('.dock-tab[data-panel="styles"]')?.click();
}, { html });

// Calques : « Search » choisi dans la page (sous le sous-titre).
const layers = (page, parts) => page.evaluate(({ I, parts }) => {
  const rows = [...document.querySelectorAll('.layer')];
  const lead = rows.find((r) => /User guide and API/.test(r.textContent));
  for (const r of rows) r.classList.remove('is-selected', 'is-on');
  const mk = (label, depth, sel, icon) => {
    const d = lead.cloneNode(true);
    d.dataset.depth = depth; d.style.setProperty('--depth', depth);
    const lab = d.querySelector('.layer-label'); if (lab) lab.textContent = label;
    const ic = d.querySelector('.layer-icon'); if (ic && icon) ic.innerHTML = icon;
    d.querySelectorAll('.layer-preview, .layer-marks').forEach((x) => x.remove());
    d.title = label;
    if (icon) { const t = d.querySelector('.layer-toggle'); t.classList.remove('is-hidden'); t.style.transform = 'rotate(0deg)'; }
    if (sel) d.classList.add('is-selected');
    return d;
  };
  let at = lead;
  const depth = +(lead.dataset.depth || 4);
  for (const [label, dd, sel] of parts) { const n = mk(label, depth + dd, sel, dd === 0 ? I.search : null); at.after(n); at = n; }
}, { I, parts });

// ---------------------------------------------------------------------------------------------
// Réglages communs de la partie « Look ».
const LOOK = (on) => `
<div class="insp-group">
  <p class="panel-title tool-head"><span>Look</span></p>
  <div class="skin-tiles mq-4" role="radiogroup" aria-label="Look">
    ${[['field', 'Field', 'Bordered field, results below it'], ['line', 'Line', 'Underlined field, results below it'], ['pill', 'Pill', 'Rounded field, results below it'], ['window', 'Window', 'A button opens a centered window over the page (Ctrl K)']].map(([k, n, h]) =>
      `<button type="button" role="radio" class="skin-tile ${k === on ? 'is-on' : ''}" title="${h}"><span class="mq-thumb" data-s="${k}"><b></b><u></u><s></s></span><span class="skin-tile__name">${n}</span></button>`).join('')}
  </div>
  <div class="field-pair">
    <label class="field" title="Color of the found words in the results and in the page"><span class="label">Highlight</span><span class="mq-swatch"><i style="background:#2563eb"></i>Accent<span class="tok">site</span></span></label>
    <label class="field" title="Background of the result under the pointer or chosen with the arrows"><span class="label">Active result</span><span class="mq-swatch"><i style="background:#f8fafc"></i>Surface<span class="tok">site</span></span></label>
  </div>
  <div class="field" title="Each part is a layer: select it in Layers to style it like any element"><span class="label">Parts</span>
    <div class="mq-parts"><span>Field</span><span>Results</span><span>Result</span><span>Section</span><span>Filter button</span><span>No result</span></div></div>
</div>`;

// Réglages de l'outil selon la portée.
const HEAD = (scope) => `
<div class="insp-group">
  <p class="panel-title tool-head"><span class="tool-icon">${I.search}</span><span>Search</span></p>
  <div class="field"><span class="label">Search in</span>
    <div class="segmented" role="radiogroup">
      <button type="button" role="radio" class="${scope === 'page' ? 'is-on' : ''}" title="Finds the words in this page, like Ctrl F: highlighted, with previous / next">${I.page}This page</button>
      <button type="button" role="radio" class="${scope === 'site' ? 'is-on' : ''}" title="Pages of the site, indexed at each publish: titles, headings and text, in the visitor's language">${I.site}Site</button>
      <button type="button" role="radio" class="${scope === 'list' ? 'is-on' : ''}" title="Items of a CMS list on this page: those that don't match are hidden as you type">${I.list}List</button>
    </div></div>`;

const TEXTS = (ph, none) => `
  <div class="field-pair">
    <label class="field" title="Text of the empty field; translated in Localization"><span class="label">Placeholder</span><input class="input" value="${ph}"></label>
    <label class="field" title="Shown when nothing matches; translated in Localization"><span class="label">No result</span><input class="input" value="${none}"></label>
  </div>`;

const SITE_PANEL = `${HEAD('site')}
  <label class="field" title="Pages searched: the whole site, one collection, or the pages under an address"><span class="label">Pages</span>
    <div class="select"><select class="input"><option>Whole site</option></select></div></label>
  <div class="field" title="What is read in each page"><span class="label">Content</span>
    <div class="chips"><button class="chip chip--choice is-on">Titles</button><button class="chip chip--choice is-on">Headings</button><button class="chip chip--choice is-on">Text</button><button class="chip chip--choice is-on">Descriptions</button><button class="chip chip--choice">Images</button></div></div>
  <div class="field-pair">
    <label class="field" title="Results shown at once; the next ones with “Show more”"><span class="label">Results</span><input class="input" type="number" value="8"></label>
    <label class="field" title="Letters typed before the first results"><span class="label">From</span><div class="select"><select class="input"><option>2 letters</option></select></div></label>
  </div>
  <label class="view-line" title="Under each page, the headings that contain the words, with a link to their place"><span>Sections</span><span class="switch"><input type="checkbox" checked><span class="switch-track"></span></span></label>
  <label class="view-line" title="A few words around the match, highlighted"><span>Excerpt</span><span class="switch"><input type="checkbox" checked><span class="switch-track"></span></span></label>
  <label class="view-line" title="Results grouped by collection or by section of the site"><span>Group by section</span><span class="switch"><input type="checkbox" checked><span class="switch-track"></span></span></label>
  <p class="mq-sub">Filters</p>
  <div class="mq-linked" title="Buttons that narrow the results; their values come from the field “Section” of the pages">${I.filter}<span>Section</span><span class="muted">· 3 buttons</span><span class="mq-x">${I.close}</span></div>
  <button type="button" class="mq-add" title="Buttons from a field of the pages, or a filter group already on the page">${I.plus}Add filter buttons</button>
  <p class="mq-sub">Keyboard and address</p>
  <div class="field" title="Key that puts the cursor in the search from anywhere on the page"><span class="label">Shortcut</span>
    <div class="segmented" role="radiogroup"><button type="button">None</button><button type="button">/</button><button type="button" class="is-on">Ctrl K</button></div></div>
  <label class="view-line" title="The words searched stay in the address (?q=…): a link opens the same results"><span>Keep in the address</span><span class="switch"><input type="checkbox" checked><span class="switch-track"></span></span></label>
  ${TEXTS('Search the docs', 'No page found')}
  <label class="field" title="Words searched in the canvas to see the results (on the published site, visitors type them)"><span class="label">Preview</span>
    <span class="mq-preview"><input class="input" value="deploy"><span class="mq-lang">EN</span></span></label>
</div>${LOOK('field')}`;

const LIST_PANEL = `${HEAD('list')}
  <label class="field" title="The list of this page whose items are searched"><span class="label">List</span>
    <div class="select"><select class="input"><option>List · Doc pages</option></select></div></label>
  <div class="field" title="Fields of the items read by the search"><span class="label">Fields</span>
    <div class="chips"><button class="chip chip--choice is-on">Title</button><button class="chip chip--choice is-on">Summary</button><button class="chip chip--choice is-on">Section</button><button class="chip chip--choice">Page text</button></div></div>
  <label class="view-line" title="Found words highlighted in the items"><span>Highlight in the items</span><span class="switch"><input type="checkbox" checked><span class="switch-track"></span></span></label>
  <p class="mq-sub">Filters</p>
  <div class="mq-linked" title="List filters of this page: an item is shown when it matches both the words and the chosen buttons">${I.link}<span>List filters</span><span class="muted">· Section</span><span class="mq-x">${I.close}</span></div>
  <div class="field" title="How the words and the buttons combine"><span class="label">Show items matching</span>
    <div class="segmented" role="radiogroup"><button type="button" class="is-on">Words and filter</button><button type="button">Words or filter</button></div></div>
  <label class="view-line" title="Number of items found, after each button (Guides 2)"><span>Counts on the buttons</span><span class="switch"><input type="checkbox" checked><span class="switch-track"></span></span></label>
  <p class="mq-sub">Keyboard and address</p>
  <div class="field"><span class="label">Shortcut</span>
    <div class="segmented" role="radiogroup"><button type="button">None</button><button type="button" class="is-on">/</button><button type="button">Ctrl K</button></div></div>
  <label class="view-line"><span>Keep in the address</span><span class="switch"><input type="checkbox" checked><span class="switch-track"></span></span></label>
  ${TEXTS('Filter the guides', 'No guide found')}
  <label class="field"><span class="label">Preview</span><span class="mq-preview"><input class="input" value="publish"><span class="mq-lang">EN</span></span></label>
</div>${LOOK('pill')}`;

const PAGE_PANEL = `${HEAD('page')}
  <label class="field" title="Part of the page searched (header and footer left out)"><span class="label">Area</span>
    <div class="select"><select class="input"><option>Main content</option></select></div></label>
  <div class="field" title="How words are matched"><span class="label">Match</span>
    <div class="chips"><button class="chip chip--choice">Case</button><button class="chip chip--choice">Whole words</button><button class="chip chip--choice is-on">Accents ignored</button></div></div>
  <label class="view-line" title="Number of the current match and of all matches, with previous / next (Enter, Shift Enter)"><span>Counter</span><span class="switch"><input type="checkbox" checked><span class="switch-track"></span></span></label>
  <label class="view-line" title="Closed accordions and tabs that contain a match are opened"><span>Open hidden parts</span><span class="switch"><input type="checkbox" checked><span class="switch-track"></span></span></label>
  <p class="mq-sub">Keyboard</p>
  <div class="field"><span class="label">Shortcut</span>
    <div class="segmented" role="radiogroup"><button type="button">None</button><button type="button">/</button><button type="button" class="is-on">Ctrl K</button></div></div>
  ${TEXTS('Find in this page', 'Not on this page')}
  <label class="field"><span class="label">Preview</span><span class="mq-preview"><input class="input" value="project"><span class="mq-lang">EN</span></span></label>
</div>${LOOK('line')}`;

// Résultats d'exemple (« deploy »), lus dans les pages du site Docs.
const RESULTS = `
<div class="rv-search__group">Guides</div>
<a class="rv-search__hit is-active"><b><mark>Deploy</mark>ment</b><p>Publish your project with the host of your choice.</p></a>
<a class="rv-search__sub"><span>#</span>Steps<span>— Follow these steps in order…</span></a>
<div class="rv-search__group">Basics</div>
<a class="rv-search__hit"><b>Get started</b><p>…create your first project, then <mark>deploy</mark> it in five minutes.</p></a>
<a class="rv-search__hit"><b>Configuration</b><p>The <mark>deploy</mark> folder and the other settings with their defaults.</p></a>
<div class="rv-search__foot"><span><kbd>↑</kbd> <kbd>↓</kbd> choose</span><span><kbd>↵</kbd> open</span><span><kbd>esc</kbd> close</span></div>`;

await run('recherche-1', async (page) => {
  // Insertion : outil « Search » dans le groupe Interactive (repéré), réglages « Site », résultats d'exemple.
  await page.click('.dock-tab[data-panel="insert"]'); await page.waitForTimeout(500);
  await page.evaluate(({ I }) => {
    const grp = document.querySelector('.insert-group[data-group="insert-group-interactive"]') || [...document.querySelectorAll('.insert-group')].find((g) => /Interactive/.test(g.textContent));
    const grid = grp.querySelector('.insert-grid');
    const b = grid.querySelector('.insert-item').cloneNode(true);
    b.dataset.item = 'insert-search'; b.title = 'Search field: in this page, in the site or in a CMS list, with filter buttons. Drag onto the page, or double-click.';
    b.innerHTML = I.search.replace('width="16" height="16"', 'width="16" height="16"') + '<span>Search</span>';
    b.classList.add('mq-hot');
    grid.prepend(b);
    grp.scrollIntoView({ block: 'center' });
    const r = b.getBoundingClientRect();
    const t = document.createElement('div'); t.className = 'mq-tip'; t.textContent = b.title;
    document.body.appendChild(t); t.style.left = Math.round(r.right + 8) + 'px'; t.style.top = Math.round(r.top + 4) + 'px';
  }, { I });
  await placeSearch(page, `<div class="rv-search__field is-focus rv-sel">@search@<span class="q">deploy</span><kbd>Ctrl K</kbd></div>
    <div class="rv-filters" style="margin-top:12px"><button class="is-active">All</button><button>Basics</button><button>Guides</button><button>Reference</button></div>
    <div class="rv-search__results" style="top:104px">${RESULTS}</div>`);
  await panel(page, SITE_PANEL);
  await shot(page, 'recherche-1');
});

await run('recherche-2', async (page) => {
  // Liste du CMS : les cartes qui ne correspondent pas sont masquées ; boutons de filtres associés, comptes.
  await placeSearch(page, `<div class="rv-search__field is-focus rv-sel" style="border-radius:999px">@search@<span class="q">publish</span><kbd>/</kbd></div>
    <div class="rv-filters"><button class="is-active">All<span>2</span></button><button>Basics<span>1</span></button><button>Guides<span>1</span></button><button>Reference<span>0</span></button></div>`);
  await frame(page).evaluate(() => {
    const cards = [...document.querySelectorAll('h3, h2, .card__title')].filter((h) => /Get started|Configuration|Deployment|API reference/.test(h.textContent));
    for (const h of cards) {
      const card = h.closest('.card, article') || h.parentElement.parentElement;
      if (/Configuration|API reference/.test(h.textContent)) card.classList.add('rv-dim');
      if (/Deployment/.test(h.textContent)) { const p = card.querySelector('p'); if (p) p.innerHTML = p.innerHTML.replace('Publish', '<mark class="rv-mark">Publish</mark>'); }
      if (/Get started/.test(h.textContent)) { const p = card.querySelector('p'); if (p) p.innerHTML = 'Install the tool, create your first project and <mark class="rv-mark">publish</mark> it in five minutes.'; }
    }
    window.scrollTo(0, 240);
  });
  await layers(page, [['Search', 0, true], ['Field', 1], ['Filter buttons', 1], ['No result', 1]]);
  await panel(page, LIST_PANEL);
  await shot(page, 'recherche-2');
});

await run('recherche-3', async (page) => {
  // Cette page : mots trouvés surlignés, compteur et précédent / suivant dans le champ.
  await placeSearch(page, `<div class="rv-search__field is-focus rv-sel" style="border:0;border-bottom:1.5px solid var(--text);border-radius:0;box-shadow:none;padding:0 2px">@search@<span class="q">project</span>
    <span class="rv-search__count">2 / 4<i>${I.up}</i><i>${I.down}</i></span></div>`);
  await frame(page).evaluate(() => {
    let n = 0;
    const mark = (re) => {
      for (const p of document.querySelectorAll('p')) {
        if (!re.test(p.textContent) || p.closest('.rv-search')) continue;
        p.innerHTML = p.innerHTML.replace(re, (m) => `<mark class="rv-mark ${++n === 2 ? 'is-current' : ''}">${m}</mark>`);
      }
    };
    for (const p of document.querySelectorAll('p')) if (/Install the tool and create your first/.test(p.textContent)) p.textContent = 'Install the tool and create your first project in five minutes.';
    for (const p of document.querySelectorAll('p')) if (/Publish your project/.test(p.textContent)) p.textContent = 'Publish your project with the host of your choice.';
    for (const p of document.querySelectorAll('p')) if (/main settings/.test(p.textContent)) p.textContent = 'The main project settings and their defaults.';
    mark(/project/gi);
    window.scrollTo(0, 120);
  });
  await layers(page, [['Search', 0, true], ['Field', 1], ['Counter', 1]]);
  await panel(page, PAGE_PANEL);
  await shot(page, 'recherche-3');
});

await run('recherche-4', async (page) => {
  // Allure « Window » : bouton dans l'en-tête, fenêtre au centre avec filtres et résultats groupés.
  await frame(page).evaluate(({ css, I, results }) => {
    const st = document.createElement('style'); st.textContent = css; document.head.appendChild(st);
    for (const b of document.querySelectorAll('revel-overlay')) b.style.display = 'none';
    const gh = [...document.querySelectorAll('a')].find((a) => /GitHub/.test(a.textContent));
    const btn = document.createElement('span');
    btn.innerHTML = `<span style="display:inline-flex;align-items:center;gap:8px;height:38px;padding:0 10px 0 12px;margin-right:12px;border:1px solid var(--line-strong);border-radius:var(--radius);color:var(--muted);font-size:14px">${I.search.replace('class="icon"', 'style="width:16px;height:16px"')}Search<kbd style="font:inherit;font-size:12px;padding:1px 6px;border-radius:6px;border:1px solid var(--line-strong)">Ctrl K</kbd></span>`;
    gh.before(btn.firstChild);
    const veil = document.createElement('div'); veil.className = 'rv-veil'; document.body.appendChild(veil);
    const w = document.createElement('div'); w.className = 'rv-window rv-search';
    w.style.maxWidth = 'none'; w.style.marginTop = '0';
    w.innerHTML = `<div class="rv-search__field">${I.search}<span class="q">deploy</span><kbd>esc</kbd></div>
      <div class="rv-filters"><button class="is-active">All<span>3</span></button><button>Basics<span>2</span></button><button>Guides<span>1</span></button><button>Reference<span>0</span></button></div>
      <div class="rv-list">${results}</div>`;
    document.body.appendChild(w);
  }, { css: SITE_CSS, I, results: RESULTS });
  await layers(page, [['Search', 0, true], ['Button', 1], ['Window', 1], ['Field', 2], ['Filter buttons', 2], ['Results', 2]]);
  await panel(page, SITE_PANEL.replace(LOOK('field'), LOOK('window')).replace('<div class="insp-group">\n  <p class="panel-title tool-head"><span>Look</span></p>', '<div class="insp-group" id="mq-look">\n  <p class="panel-title tool-head"><span>Look</span></p>'));
  await page.evaluate(() => document.querySelector('#mq-look').scrollIntoView({ block: 'start' }));
  await shot(page, 'recherche-4');
});

await run('recherche-5', async (page) => {
  // Réglages de la page : « Shown in site search », à côté de « Visible to search engines ».
  await page.locator('[data-panel="pages"] .page-row').first().hover();
  await page.locator('[data-panel="pages"] .page-row .row-action').first().click(); await page.waitForTimeout(1200);
  await page.evaluate(() => {
    const body = document.querySelector('.page-settings-body');
    const vis = [...body.querySelectorAll('label, .view-line, .field')].find((e) => /Visible to search engines/.test(e.textContent) && e.textContent.length < 60);
    const row = vis.cloneNode(true);
    row.querySelector('span').textContent = 'Shown in site search';
    row.title = 'Pages found by the Search element of this site; titles and descriptions above are used in its results';
    row.classList.add('mq-hot'); row.style.borderRadius = '6px'; row.style.padding = '4px 6px'; row.style.margin = '0 -6px';
    vis.after(row);
    body.scrollTo(0, 99999);
    const tip = document.createElement('div'); tip.className = 'mq-tip'; tip.textContent = row.title; document.body.appendChild(tip);
    const r = row.getBoundingClientRect(); tip.style.left = Math.round(r.right + 10) + 'px'; tip.style.top = Math.round(r.top - 6) + 'px';
  });
  await shot(page, 'recherche-5');
});

await browser.close();
