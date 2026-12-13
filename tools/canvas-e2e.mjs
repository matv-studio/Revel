#!/usr/bin/env node
// Essais de bout en bout du canevas de l'éditeur (étape 2.2), dans Chromium (Playwright).
//
// Le canevas est servi par `revel canvas-serve` (même réponses que le protocole de l'application) ;
// il est chargé dans un cadre d'une autre origine, comme dans l'application, et les messages
// échangés avec la page parente sont vérifiés.
//
// Usage : node tools/canvas-e2e.mjs http://127.0.0.1:8160 [/agence/]
// Code de sortie 1 si un essai échoue.

import { createServer } from 'node:http';
import { createRequire } from 'node:module';

const { chromium } = createRequire(import.meta.url)('playwright');
const [base, page = '/agence/'] = process.argv.slice(2);
if (!base) {
  console.error('usage : canvas-e2e.mjs ADRESSE_DU_CANEVAS [PAGE]');
  process.exit(2);
}
const canvasUrl = base.replace(/\/$/, '') + page;

// Page parente : reçoit les messages du canevas.
const harness = `<!doctype html><meta charset="utf-8"><title>essai</title>
<style>html,body{margin:0}iframe{border:0;width:1280px;height:900px}</style>
<iframe id="c" src="${canvasUrl}"></iframe>
<script>
  window.messages = [];
  addEventListener('message', (e) => { if (e.data && e.data.revel === 1) messages.push(e.data); });
  window.send = (m) => document.getElementById('c').contentWindow.postMessage(Object.assign({ revel: 1 }, m), '*');
</script>`;
const server = createServer((_, res) => {
  res.writeHead(200, { 'content-type': 'text/html; charset=utf-8' });
  res.end(harness);
});
await new Promise((ok) => server.listen(0, '127.0.0.1', ok));
const harnessUrl = `http://127.0.0.1:${server.address().port}/`;

const results = [];
const check = (name, ok, detail = '') => {
  results.push({ name, ok });
  console.log(`${ok ? 'ok ' : 'ÉCHEC'} ${name}${detail ? ' — ' + detail : ''}`);
};

const browser = await chromium.launch();
try {
  const parent = await browser.newPage({ viewport: { width: 1280, height: 900 } });
  await parent.goto(harnessUrl);
  const frame = parent.frameLocator('#c');
  const messages = () => parent.evaluate(() => window.messages);
  const waitFor = async (pred, what) => {
    for (let i = 0; i < 100; i++) {
      const m = (await messages()).find(pred);
      if (m) return m;
      await parent.waitForTimeout(100);
    }
    throw new Error(`message attendu : ${what}`);
  };

  const ready = await waitFor((m) => m.type === 'ready', 'ready');
  check('page prête, repères transmis', ready.slots > 0 && ready.path === page, `${ready.slots} repères`);

  const f = parent.frames().find((x) => x.url().startsWith(base));
  const dom = await f.evaluate(() => {
    const it = document.createTreeWalker(document.documentElement, NodeFilter.SHOW_COMMENT);
    let marks = 0;
    while (it.nextNode()) if (/^\/?rv:\d+$/.test(it.currentNode.data)) marks++;
    return {
      marks,
      slotsScript: !!document.getElementById('rv-slots'),
      ownScript: !!document.querySelector('script[src="/__revel/canvas.js"]'),
      elements: document.querySelectorAll('[data-rv]').length,
      firstText: (() => {
        for (let n = 0; n < 2000; n++) {
          const s = window.__revelSlot(n);
          if (!s.slot) return null;
          if (s.slot.slot === 'text' && s.range) return s.range.toString();
        }
        return null;
      })(),
      ranges: (() => {
        // Un attribut relié (D-229) n'a pas de plage : son élément porte `data-rv-a`.
        let ok = 0, missing = 0, attrs = 0;
        const marked = new Set([...document.querySelectorAll('[data-rv-a]')]
          .flatMap((e) => e.getAttribute('data-rv-a').split(',').map(Number)));
        for (let n = 0; ; n++) {
          const s = window.__revelSlot(n);
          if (!s.slot) break;
          if (s.slot.slot === 'attr') { if (marked.has(n)) attrs++; else missing++; } else if (s.range) ok++; else missing++;
        }
        return { ok, missing, attrs };
      })(),
    };
  });
  check('repères retirés de la page (commentaires, liste, script)', dom.marks === 0 && !dom.slotsScript && !dom.ownScript);
  check('plages des repères retrouvées', dom.ranges.missing === 0 && dom.ranges.ok + dom.ranges.attrs === ready.slots,
    `${dom.ranges.ok} plages, ${dom.ranges.attrs} attributs reliés, premier texte « ${(dom.firstText || '').trim().slice(0, 40)} »`);

  // Clic : sélection de l'élément, sans action du site.
  const h1 = frame.locator('h1').first();
  const h1Id = await h1.getAttribute('data-rv');
  await h1.click();
  // L'élément sélectionné est le plus proche repéré sous le pointeur : le titre ou un de ses enfants.
  const sel = await waitFor((m) => m.type === 'select' && m.id, 'select titre');
  const inTitle = await f.evaluate(([id, hid]) => {
    const t = document.querySelector('h1[data-rv="' + CSS.escape(hid) + '"]');
    return t.getAttribute('data-rv') === id || !!t.querySelector('[data-rv="' + CSS.escape(id) + '"]');
  }, [sel.id, h1Id]);
  // Titre dans un composant (en-tête d'un contenu) : l'utilisation entière est sélectionnée.
  check('clic sur un titre : sélection transmise', (inTitle || !!sel.component) && sel.rect && sel.rect.width > 0, sel.label);

  const link = frame.locator('footer a[href^="/"]').first();
  const linkId = await link.getAttribute('data-rv');
  await link.click();
  const linkSel = await waitFor((m) => m.type === 'select' && m.id && m.id !== sel.id, 'select lien');
  await parent.waitForTimeout(300);
  // Un composant utilisé deux fois (logo de l'en-tête et du pied de page) a les mêmes
  // identifiants dans les deux : l'élément cliqué est cherché dans le lien lui-même.
  const inLink = (id) => f.evaluate(([id, lid]) => {
    const l = [...document.querySelectorAll('footer [data-rv="' + CSS.escape(lid) + '"]')][0];
    return !!l && (l.getAttribute('data-rv') === id || !!l.querySelector('[data-rv="' + CSS.escape(id) + '"]'));
  }, [id, linkId]);
  if (linkSel.component) {
    // Lien dans un composant (pied de page) : un clic sélectionne l'utilisation entière, un
    // double-clic ouvre le canevas du composant sur l'élément cliqué (D-68), ou modifie sur
    // place un texte écrit dans le composant.
    check('clic dans un composant : utilisation sélectionnée, pas de navigation',
      f.url().endsWith(page) && linkSel.rect && linkSel.rect.height > 0, `${linkSel.label} ; ${f.url()}`);
    await link.dblclick();
    const inner = await waitFor((m) => (m.type === 'open_component' && m.component && m.node)
      || (m.type === 'editing' && m.slot)
      || (m.type === 'select' && m.id && m.id !== sel.id && m.id !== linkSel.id), 'composant ouvert sur l\'élément cliqué');
    await parent.waitForTimeout(300);
    if (inner.type === 'editing') {
      // Texte écrit dans le composant : modifié aussitôt, sur place (D-182), dans le lien cliqué.
      const editing = await f.evaluate(([lid]) => {
        const l = document.querySelector('footer [data-rv="' + CSS.escape(lid) + '"]');
        return !!l && !!(l.isContentEditable || l.querySelector('[contenteditable]'));
      }, [linkId]);
      check('double-clic dans un composant : texte du lien modifié sur place, pas de navigation',
        editing && f.url().endsWith(page), `${JSON.stringify(inner.slot).slice(0, 80)} ; ${f.url()}`);
      await frame.locator('body').press('Escape');
      await parent.waitForTimeout(300);
    } else {
      const innerId = inner.type === 'open_component' ? inner.node : inner.id;
      check('double-clic dans un composant : composant ouvert sur l\'élément cliqué, pas de navigation',
        (await inLink(innerId)) && f.url().endsWith(page), `${inner.type} ${inner.component || inner.label || ''} ; ${f.url()}`);
    }
  } else {
    check('clic sur un lien : sélection, pas de navigation', (await inLink(linkSel.id)) && f.url().endsWith(page),
      `${linkSel.label} ; ${f.url()}`);
  }

  await frame.locator('main p').first().hover();
  const hov = await waitFor((m) => m.type === 'hover' && m.id, 'hover');
  check('survol transmis', !!hov.id);

  // Sélection depuis l'interface, puis feuille de style rechargée sans recharger la page.
  const target = await frame.locator('footer [data-rv]').last().getAttribute('data-rv');
  await parent.evaluate((id) => window.send({ type: 'select', id, reveal: true }), target);
  await parent.waitForTimeout(300);
  const scrolled = await f.evaluate(() => window.scrollY);
  check("sélection demandée par l'interface : élément montré", scrolled > 0, `défilement ${scrolled}px`);
  const sheet = await f.evaluate(() => {
    const l = document.querySelector('link[rel~="stylesheet"]');
    return l ? new URL(l.href).pathname : null;
  });
  await parent.evaluate((url) => window.send({ type: 'stylesheet', url }), sheet);
  await parent.waitForTimeout(800);
  const reloaded = await f.evaluate((url) => [...document.querySelectorAll('link[rel~="stylesheet"]')]
    .filter((l) => new URL(l.href).pathname === url).map((l) => new URL(l.href).searchParams.has('rv')), sheet);
  check('feuille de style rechargée sur demande', reloaded.length === 1 && reloaded[0] === true);

  // Appui et Échap signalés à l'interface, qui ferme ses menus puis retire la sélection (D-169) :
  // le canevas ne désélectionne plus de lui-même, il attend le message de l'interface.
  await frame.locator('main p').first().click();
  await waitFor((m) => m.type === 'down', 'appui signalé');
  await parent.keyboard.press('Escape');
  await waitFor((m) => m.type === 'escape', 'Échap signalé');
  await parent.evaluate(() => window.send({ type: 'select', id: null }));
  await parent.waitForTimeout(200);
  check('appui et Échap signalés à l\'interface ; désélection sur son message', true);
} catch (e) {
  check('déroulement', false, e.message);
} finally {
  await browser.close();
  server.close();
}
const failed = results.filter((r) => !r.ok).length;
console.log(`${results.length - failed}/${results.length} essais réussis`);
process.exit(failed ? 1 : 0);
