  // Outil « Search » (D-237) : recherche dans la page, dans le site (index `/assets/search-<langue>.json`
  // écrit à la publication) ou dans une liste du CMS de la page ; boutons de filtres associés.
  // Réglages : attributs `data-revel-search*` (voir revel-model, search.rs). Parties :
  // `data-revel-part` (champ, résultats ; les premiers « group », « result », « section » servent de
  // modèles). Partagé avec l'aperçu du canevas de l'éditeur (`window.__revelSearch`).
  var SR = {};
  // Texte replié et table des positions d'origine (minuscules, accents retirés sauf `accents`).
  function foldMap(text, accents) {
    var s = "", map = [], space = false;
    for (var i = 0; i < text.length; i++) {
      var ch = text.charAt(i);
      if (/\s/.test(ch)) {
        if (!space && s.length) { s += " "; map.push(i); }
        space = true;
        continue;
      }
      space = false;
      var f = accents ? ch.toLowerCase() : ch.normalize("NFD").replace(/[̀-ͯ]/g, "").toLowerCase();
      if (f === "ß") f = "ss"; else if (f === "æ") f = "ae"; else if (f === "œ") f = "oe";
      for (var k = 0; k < f.length; k++) { s += f.charAt(k); map.push(i); }
    }
    return { s: s, map: map };
  }
  function fold(text, accents) { return foldMap(text || "", accents).s.trim(); }
  SR.fold = fold;
  function words(q, accents) { return fold(q, accents).split(" ").filter(Boolean); }
  function esc(t) { return String(t).replace(/[&<>"']/g, function (c) { return { "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;", "'": "&#39;" }[c]; }); }
  // Plages (début, fin) des mots trouvés dans `text`, en positions d'origine, réunies et triées.
  function ranges(text, ws, o) {
    var fm = foldMap(text, o && o.accents), out = [];
    ws.forEach(function (w) {
      var from = 0, at;
      while ((at = fm.s.indexOf(w, from)) >= 0) {
        var ok = true;
        if (o && o.words) {
          var before = fm.s.charAt(at - 1), after = fm.s.charAt(at + w.length);
          ok = !/[\p{L}\p{N}]/u.test(before) && !/[\p{L}\p{N}]/u.test(after);
        }
        if (ok) out.push([fm.map[at], fm.map[at + w.length - 1] + 1]);
        from = at + Math.max(1, w.length);
      }
    });
    out.sort(function (a, b) { return a[0] - b[0]; });
    var merged = [];
    out.forEach(function (r) { var l = merged[merged.length - 1]; if (l && r[0] <= l[1]) l[1] = Math.max(l[1], r[1]); else merged.push(r.slice()); });
    return merged;
  }
  SR.ranges = ranges;
  // Texte échappé, mots trouvés dans `<mark>`.
  function marked(text, ws) {
    var rs = ranges(text, ws), out = "", at = 0;
    rs.forEach(function (r) { out += esc(text.slice(at, r[0])) + "<mark data-revel-search-mark>" + esc(text.slice(r[0], r[1])) + "</mark>"; at = r[1]; });
    return out + esc(text.slice(at));
  }
  SR.marked = marked;
  function opts(root) {
    var a = function (n) { return root.getAttribute(n); };
    var scope = a("data-revel-search");
    var list = function (v) { return (v || "").split(",").map(function (x) { return x.trim(); }).filter(Boolean); };
    var defaults = { site: ["sections", "excerpt"], list: ["highlight", "counts"], page: ["counter", "open"] }[scope] || [];
    var options = a("data-revel-search-options") === null ? defaults : list(a("data-revel-search-options"));
    var match = list(a("data-revel-search-match"));
    var key = a("data-revel-search-key");
    var pages = a("data-revel-search-pages") || "";
    return {
      scope: scope,
      pages: pages.indexOf("collections:") === 0 ? { cols: list(pages.slice(12)) } : pages.indexOf("path:") === 0 ? { path: pages.slice(5).trim() } : {},
      content: a("data-revel-search-content") === null ? ["title", "headings", "text", "description"] : list(a("data-revel-search-content")),
      max: Math.min(50, Math.max(1, parseInt(a("data-revel-search-max"), 10) || 8)),
      min: Math.min(4, Math.max(1, parseInt(a("data-revel-search-min"), 10) || (scope === "site" ? 2 : 1))),
      has: function (x) { return options.indexOf(x) >= 0; },
      key: key === null ? (scope === "list" ? "/" : "k") : key === "none" ? "" : key,
      param: a("data-revel-search-param"),
      list: a("data-revel-search-list"),
      filters: a("data-revel-search-filters"),
      field: a("data-revel-search-filter-field"),
      or: a("data-revel-search-combine") === "or",
      area: a("data-revel-search-area") || "main",
      case: match.indexOf("case") >= 0,
      words: match.indexOf("words") >= 0,
      accents: match.indexOf("accents") >= 0,
      look: a("data-revel-search-look") || (scope === "page" ? "line" : "field"),
    };
  }
  SR.opts = opts;
  function part(root, name) { return root.querySelector('[data-revel-part="' + name + '"]'); }
  // Fond opaque de la page derrière l'élément : celui des résultats et de la fenêtre.
  function backOf(el) {
    for (var e = el; e && e.nodeType === 1; e = e.parentElement) {
      var c = getComputedStyle(e).backgroundColor;
      var m = /rgba?\(([^)]+)\)/.exec(c);
      if (m) { var v = m[1].split(",").map(parseFloat); if (v.length < 4 || v[3] > 0.95) return c; }
    }
    return document.documentElement.style.colorScheme === "dark" || matchMedia("(prefers-color-scheme: dark)").matches ? "#121212" : "#ffffff";
  }
  // Index du site (`/assets/search-<langue>.json`), chargé une fois.
  var indexes = {};
  function indexFor(lang) {
    var url = "/assets/search-" + (lang || "x").toLowerCase().replace(/[^a-z0-9-]/g, "") + ".json";
    if (!indexes[url]) indexes[url] = fetch(url).then(function (r) { return r.ok ? r.json() : { pages: [] }; }).catch(function () { return { pages: [] }; });
    return indexes[url];
  }
  SR.indexFor = indexFor;
  // Pages du site qui correspondent : tous les mots trouvés (titre, intertitres, texte,
  // description, textes alternatifs) ; classées (titre d'abord) ; sections et extrait.
  function siteResults(index, q, o, chosen) {
    var ws = words(q, false);
    if (!ws.length) return [];
    var c = o.content, want = function (k) { return c.indexOf(k) >= 0; };
    var out = [];
    (index.pages || []).forEach(function (p) {
      if (o.pages.cols && o.pages.cols.indexOf(p.c || "") < 0) return;
      if (o.pages.path && p.u.indexOf(o.pages.path) !== 0) return;
      if (chosen && chosen.length && o.field) {
        var tags = (p.f && p.f[o.field]) || [];
        if (!chosen.some(function (v) { return tags.indexOf(v) >= 0; })) return;
      }
      var t = want("title") ? fold(p.t) : "", d = want("description") ? fold(p.d) : "";
      var x = want("text") ? fold(p.x) : "", al = want("alt") ? fold(p.a) : "";
      var hs = want("headings") ? (p.h || []).map(function (h) { return [h[0], h[1], fold(h[1])]; }) : [];
      var score = 0;
      for (var i = 0; i < ws.length; i++) {
        var w = ws[i], s = 0;
        if (t.indexOf(w) >= 0) s += t.indexOf(w) === 0 || t.indexOf(" " + w) >= 0 ? 12 : 8;
        if (hs.some(function (h) { return h[2].indexOf(w) >= 0; })) s += 5;
        if (d.indexOf(w) >= 0) s += 3;
        if (x.indexOf(w) >= 0) s += 1;
        if (al.indexOf(w) >= 0) s += 1;
        if (!s) return;
        score += s;
      }
      // Sections : intertitres qui ont les mots absents du titre (« mise en etapes » → « Étapes » de
      // la page « Mise en ligne ») ; tous les mots dans le titre : intertitres qui en ont un.
      var tf = fold(p.t);
      var rest = ws.filter(function (w) { return tf.indexOf(w) < 0; });
      var subs = hs.filter(function (h) {
        return rest.length ? rest.every(function (w) { return h[2].indexOf(w) >= 0; }) : ws.some(function (w) { return h[2].indexOf(w) >= 0; });
      }).slice(0, 3);
      var ex = "";
      // Extrait pris après le titre de la page (déjà montré au-dessus), sinon dans la description.
      var fx = want("text") ? foldMap(p.x || "", false) : null, after = 0;
      if (fx && tf) { var tp = fx.s.indexOf(tf); if (tp >= 0 && tp < 200) after = tp + tf.length; }
      var inText = fx && fx.s.indexOf(ws[0], after) >= 0;
      var src = inText ? p.x : want("description") && p.d ? p.d : want("text") ? p.x : "";
      if (src) {
        var fm = foldMap(src, false), at = fm.s.indexOf(ws[0], src === p.x ? after : 0);
        if (at < 0 && src === p.x) { at = -1; src = src.slice(after < fm.map.length ? fm.map[after] : src.length).trim(); fm = foldMap(src, false); }
        if (at < 0) ex = src.slice(0, 140);
        else {
          var base = src === p.x ? (after < fm.map.length ? fm.map[after] : src.length) : 0;
          var i0 = fm.map[at], st = Math.max(base, i0 - 50), en = Math.min(src.length, i0 + 110);
          var sp = src.lastIndexOf(" ", st); if (st > base && sp > st - 20) st = sp + 1;
          ex = (st > 0 ? "…" : "") + src.slice(st, en).trim() + (en < src.length ? "…" : "");
        }
      }
      out.push({ p: p, score: score, subs: subs, ex: ex });
    });
    out.sort(function (a, b) { return b.score - a.score || (a.p.t || "").localeCompare(b.p.t || ""); });
    return out;
  }
  SR.siteResults = siteResults;
  // Modèles des résultats (premiers éléments de leur sorte), retirés de la liste.
  function templates(root) {
    var box = part(root, "results");
    if (!box) return null;
    if (box.__rvTpl) return box.__rvTpl;
    var pick = function (n) { var e = box.querySelector('[data-revel-part="' + n + '"]'); return e ? e.cloneNode(true) : null; };
    var t = { box: box, group: pick("group"), result: pick("result"), section: pick("section"), empty: part(box, "empty") };
    Array.prototype.slice.call(box.children).forEach(function (c) { if (c !== t.empty) c.remove(); });
    box.__rvTpl = t;
    return t;
  }
  SR.templates = templates;
  // Résultats dessinés dans la boîte des résultats.
  function draw(root, list, q, o, index) {
    var t = templates(root);
    if (!t) return [];
    var ws = words(q, false);
    Array.prototype.slice.call(t.box.children).forEach(function (c) { if (c !== t.empty) c.remove(); });
    var shown = list.slice(0, o.max), links = [], last = null;
    shown.forEach(function (r, n) {
      if (o.has("group") && t.group) {
        var g = r.p.c ? ((index.cols || {})[r.p.c] || r.p.c) : (index.pagesLabel || "Pages");
        if (g !== last) { var ge = t.group.cloneNode(true); ge.textContent = g; t.box.insertBefore(ge, t.empty); last = g; }
      }
      if (!t.result) return;
      var a = t.result.cloneNode(true);
      a.setAttribute("href", r.p.u);
      a.setAttribute("role", "option");
      a.id = (root.id || "rv-search") + "-r" + n;
      var title = a.querySelector('[data-revel-part="result-title"]'), ex = a.querySelector('[data-revel-part="result-excerpt"]');
      if (title) title.innerHTML = marked(r.p.t || r.p.u, ws); else a.innerHTML = marked(r.p.t || r.p.u, ws);
      if (ex) { if (o.has("excerpt") && r.ex) ex.innerHTML = marked(r.ex, ws); else ex.remove(); }
      t.box.insertBefore(a, t.empty);
      links.push(a);
      if (o.has("sections") && t.section) r.subs.forEach(function (h) {
        var s = t.section.cloneNode(true);
        s.setAttribute("href", r.p.u + "#" + h[0]);
        s.setAttribute("role", "option");
        s.innerHTML = marked(h[1], ws);
        t.box.insertBefore(s, t.empty);
        links.push(s);
      });
    });
    root.classList.toggle("is-empty", !shown.length);
    return links;
  }
  SR.draw = draw;
  // Groupe de filtres associé : valeurs choisies.
  function filterGroup(name) { return name ? document.querySelector('[data-revel-filters="' + name + '"]') : null; }
  function chosenOf(group) {
    if (!group) return [];
    return Array.prototype.slice.call(group.querySelectorAll("[data-revel-filter].is-active")).map(function (b) { return b.getAttribute("data-revel-filter") || ""; }).filter(Boolean);
  }
  // Nombre affiché après chaque bouton (`counts`).
  function counts(group, of, on) {
    if (!group) return;
    Array.prototype.slice.call(group.querySelectorAll("[data-revel-filter]")).forEach(function (b) {
      var c = b.querySelector("[data-revel-search-count]");
      if (!on) { if (c) c.remove(); return; }
      if (!c) { c = document.createElement("span"); c.setAttribute("data-revel-search-count", ""); c.setAttribute("aria-hidden", "true"); b.appendChild(c); }
      c.textContent = String(of(b.getAttribute("data-revel-filter") || ""));
    });
  }
  // Adresse : mots gardés (`?q=`).
  function keep(o, q) {
    if (!o.param || !window.URL || !history.replaceState) return;
    var u = new URL(location.href);
    if (q) u.searchParams.set(o.param, q); else u.searchParams.delete(o.param);
    history.replaceState(null, "", u);
  }
  function shortcut(o, input, open) {
    if (!o.key) return;
    var mac = /Mac|iPhone|iPad/.test(navigator.platform || navigator.userAgent);
    Array.prototype.slice.call(input.closest("[data-revel-search]").querySelectorAll('[data-revel-part="key"]')).forEach(function (k) {
      k.textContent = o.key === "/" ? "/" : mac ? "⌘K" : "Ctrl K";
    });
    document.addEventListener("keydown", function (e) {
      var typing = /^(INPUT|TEXTAREA|SELECT)$/.test((e.target && e.target.tagName) || "") || (e.target && e.target.isContentEditable);
      var hit = o.key === "k" ? (e.key === "k" || e.key === "K") && (e.ctrlKey || e.metaKey) && !e.altKey : e.key === "/" && !typing && !e.ctrlKey && !e.metaKey;
      if (!hit) return;
      e.preventDefault();
      if (open) open();
      input.focus();
      input.select();
    });
  }
  // Mots trouvés marqués dans un élément (texte seulement) ; `unmark` les retire.
  function unmark(el) {
    Array.prototype.slice.call(el.querySelectorAll("mark[data-revel-search-mark]")).forEach(function (m) {
      var p = m.parentNode; p.replaceChild(document.createTextNode(m.textContent), m); p.normalize();
    });
  }
  function mark(el, ws, o, skip) {
    var found = [];
    if (!ws.length) return found;
    var walker = document.createTreeWalker(el, NodeFilter.SHOW_TEXT, {
      acceptNode: function (n) {
        var p = n.parentElement;
        if (!p || !n.nodeValue.trim()) return NodeFilter.FILTER_REJECT;
        if (p.closest("script,style,noscript,textarea,svg,template,[data-revel-search],[data-revel-search-skip],[aria-hidden=true]")) return NodeFilter.FILTER_REJECT;
        if (skip && skip(p)) return NodeFilter.FILTER_REJECT;
        return NodeFilter.FILTER_ACCEPT;
      },
    });
    var nodes = [];
    while (walker.nextNode()) nodes.push(walker.currentNode);
    nodes.forEach(function (n) {
      var text = n.nodeValue, rs = ranges(text, ws, o);
      if (o.case) rs = rs.filter(function (r) { var orig = text.slice(r[0], r[1]); return ws.some(function (w) { return orig.indexOf(w) >= 0; }); });
      if (!rs.length) return;
      var frag = document.createDocumentFragment(), at = 0;
      rs.forEach(function (r) {
        frag.appendChild(document.createTextNode(text.slice(at, r[0])));
        var m = document.createElement("mark");
        m.setAttribute("data-revel-search-mark", "");
        m.textContent = text.slice(r[0], r[1]);
        frag.appendChild(m); found.push(m);
        at = r[1];
      });
      frag.appendChild(document.createTextNode(text.slice(at)));
      n.parentNode.replaceChild(frag, n);
    });
    return found;
  }
  // Portée Site : liste déroulante (ou fenêtre) des pages trouvées, clavier, filtres.
  function siteMode(root, o) {
    var input = part(root, "input"), t = templates(root);
    if (!input || !t) return;
    var group = filterGroup(o.filters), active = -1, links = [], q = "", index = null, timer = 0;
    var lang = document.documentElement.lang || "x";
    var box = t.box;
    box.id = box.id || (root.id || "rv-search") + "-results";
    box.setAttribute("role", "listbox");
    input.setAttribute("role", "combobox");
    input.setAttribute("aria-controls", box.id);
    input.setAttribute("aria-autocomplete", "list");
    input.setAttribute("autocomplete", "off");
    var window_ = o.look === "window";
    var show = function (on) {
      input.setAttribute("aria-expanded", String(on));
      root.classList.toggle("is-searching", on);
    };
    var open = function () { if (window_) { root.classList.add("is-open"); document.documentElement.classList.add("rv-search-lock"); } };
    var close = function () {
      show(false);
      if (window_ && root.classList.contains("is-open")) {
        root.classList.remove("is-open");
        document.documentElement.classList.remove("rv-search-lock");
        var b = part(root, "open"); if (b) b.focus();
      }
    };
    var setActive = function (n) {
      links.forEach(function (l, i) { l.classList.toggle("is-active", i === n); l.setAttribute("aria-selected", String(i === n)); });
      active = n;
      if (links[n]) { input.setAttribute("aria-activedescendant", links[n].id || ""); links[n].scrollIntoView({ block: "nearest" }); }
      else input.removeAttribute("aria-activedescendant");
    };
    var run = function () {
      q = input.value.trim();
      keep(o, q);
      if (fold(q).length < o.min) { show(false); counts(group, function () { return ""; }, false); return; }
      (index ? Promise.resolve(index) : indexFor(lang)).then(function (ix) {
        index = ix;
        var chosen = chosenOf(group);
        var list = siteResults(ix, q, o, chosen);
        links = draw(root, list, q, o, ix);
        links.forEach(function (l, i) { if (!l.id) l.id = box.id + "-" + i; });
        setActive(links.length ? 0 : -1);
        show(true);
        if (group && o.has("counts")) {
          var all = siteResults(ix, q, o, []);
          counts(group, function (v) { return v ? all.filter(function (r) { return ((r.p.f && r.p.f[o.field]) || []).indexOf(v) >= 0; }).length : all.length; }, true);
        }
      });
    };
    input.addEventListener("input", function () { clearTimeout(timer); timer = setTimeout(run, 80); });
    input.addEventListener("focus", function () { if (!index) indexFor(lang).then(function (ix) { index = ix; }); if (fold(input.value).length >= o.min) run(); });
    input.addEventListener("keydown", function (e) {
      if (e.key === "ArrowDown" && links.length) { e.preventDefault(); setActive((active + 1) % links.length); }
      else if (e.key === "ArrowUp" && links.length) { e.preventDefault(); setActive((active - 1 + links.length) % links.length); }
      else if (e.key === "Enter" && links[active]) { e.preventDefault(); location.href = links[active].href; }
      else if (e.key === "Escape") { if (input.value && root.classList.contains("is-searching")) { show(false); } else { input.value = ""; keep(o, ""); close(); } }
    });
    box.addEventListener("mousemove", function (e) { var a = e.target.closest && e.target.closest('[role="option"]'); var i = links.indexOf(a); if (i >= 0 && i !== active) setActive(i); });
    document.addEventListener("pointerdown", function (e) {
      if (root.contains(e.target)) return;
      if (window_) { if (root.classList.contains("is-open")) close(); } else show(false);
    });
    if (window_) {
      var b = part(root, "open");
      if (b) b.addEventListener("click", function () { open(); setTimeout(function () { input.focus(); }, 0); });
      var panel = part(root, "panel");
      if (panel) { panel.setAttribute("role", "dialog"); panel.setAttribute("aria-modal", "true"); }
    }
    if (group) group.addEventListener("revel:filter", function () { if (q) run(); });
    shortcut(o, input, open);
    show(false);
    // Lien partagé (`?q=`) : résultats montrés à l'ouverture (fenêtre ouverte pour l'allure Window).
    var initial = o.param && window.URL ? new URL(location.href).searchParams.get(o.param) : null;
    if (initial) { input.value = initial; open(); run(); }
  }
  // Portée Liste : contenus de la liste masqués pendant la frappe ; filtres associés.
  function listMode(root, o) {
    var input = part(root, "input");
    var scope = o.list ? document.querySelector('[data-revel-search-scope="' + o.list + '"]') : null;
    if (!input || !scope) return;
    var items = Array.prototype.slice.call(scope.querySelectorAll("[data-revel-search-text]"));
    var group = filterGroup(o.filters);
    var tagsOf = function (el) { return (" " + (el.getAttribute("data-revel-tags") || "") + " "); };
    var apply = function () {
      var q = input.value.trim(), ws = fold(q).length >= o.min ? words(q, false) : [];
      var chosen = chosenOf(group), visible = 0;
      var wordOk = function (el) { var t = el.getAttribute("data-revel-search-text") || ""; return ws.every(function (w) { return t.indexOf(w) >= 0; }); };
      var tagOk = function (el) { return !chosen.length || chosen.some(function (v) { return tagsOf(el).indexOf(" " + v + " ") >= 0; }); };
      items.forEach(function (el) {
        var w = wordOk(el), f = tagOk(el);
        var on = o.or && ws.length && chosen.length ? w || f : w && f;
        if (group) el.classList.remove("rv-hide");
        el.classList.toggle("rv-hide-q", !on);
        if (o.has("highlight")) { unmark(el); if (on && ws.length) mark(el, ws, o); }
        if (on) visible++;
      });
      root.classList.toggle("is-empty", !visible);
      var fe = document.querySelectorAll("[data-revel-filter-empty]");
      for (var i = 0; i < fe.length; i++) { fe[i].hidden = visible > 0; fe[i].classList.toggle("rv-hide", visible > 0); }
      if (group) counts(group, function (v) { return items.filter(function (el) { return wordOk(el) && (!v || tagsOf(el).indexOf(" " + v + " ") >= 0); }).length; }, o.has("counts"));
      keep(o, q);
    };
    var timer = 0;
    input.addEventListener("input", function () { clearTimeout(timer); timer = setTimeout(apply, 60); });
    input.addEventListener("keydown", function (e) { if (e.key === "Escape") { input.value = ""; apply(); } });
    if (group) group.addEventListener("revel:filter", apply);
    shortcut(o, input, null);
    var initial = o.param && window.URL ? new URL(location.href).searchParams.get(o.param) : null;
    if (initial) input.value = initial;
    apply();
  }
  // Portée Page : comme Ctrl F ; compteur, précédent / suivant, parties fermées ouvertes.
  function pageMode(root, o) {
    var input = part(root, "input");
    if (!input) return;
    var area = o.area === "body" ? document.body : o.area.charAt(0) === "#" ? document.getElementById(o.area.slice(1)) : document.querySelector("main") || document.body;
    if (!area) return;
    var count = part(root, "count"), marks = [], cur = -1, timer = 0;
    var reveal = function (m) {
      if (!o.has("open")) return;
      for (var e = m.parentElement; e; e = e.parentElement) {
        if (e.tagName === "DETAILS" && !e.open) e.open = true;
        var tab = e.getAttribute && e.getAttribute("role") === "tabpanel" && e.id ? document.querySelector('[aria-controls="' + e.id + '"]') : null;
        if (tab && tab.getAttribute("aria-selected") !== "true") tab.click();
      }
    };
    var go = function (n) {
      if (!marks.length) { cur = -1; return; }
      cur = (n + marks.length) % marks.length;
      marks.forEach(function (m, i) { m.classList.toggle("is-current", i === cur); });
      reveal(marks[cur]);
      marks[cur].scrollIntoView({ block: "center", behavior: matchMedia("(prefers-reduced-motion: reduce)").matches ? "auto" : "smooth" });
      if (count && o.has("counter")) count.textContent = (cur + 1) + " / " + marks.length;
    };
    var run = function () {
      unmark(area);
      var q = input.value.trim();
      var ws = fold(q, o.accents).length >= o.min ? (o.case ? q.split(/\s+/).filter(Boolean).map(function (w) { return o.accents ? w : w.normalize("NFD").replace(/[̀-ͯ]/g, ""); }) : words(q, o.accents)) : [];
      marks = ws.length ? mark(area, o.case ? ws.map(function (w) { return w.toLowerCase(); }) : ws, o, function (p) { return root.contains(p); }) : [];
      if (o.case && ws.length) {
        marks = marks.filter(function (m) {
          var t = o.accents ? m.textContent : m.textContent.normalize("NFD").replace(/[̀-ͯ]/g, "");
          if (ws.some(function (w) { return t === w; })) return true;
          var p = m.parentNode; p.replaceChild(document.createTextNode(m.textContent), m); p.normalize(); return false;
        });
      }
      if (count) count.textContent = ws.length && o.has("counter") ? (marks.length ? "1 / " + marks.length : "0") : "";
      root.classList.toggle("is-empty", !!ws.length && !marks.length);
      cur = -1;
      if (marks.length) go(0);
    };
    input.addEventListener("input", function () { clearTimeout(timer); timer = setTimeout(run, 120); });
    input.addEventListener("keydown", function (e) {
      if (e.key === "Enter") { e.preventDefault(); go(e.shiftKey ? cur - 1 : cur + 1); }
      else if (e.key === "Escape") { input.value = ""; run(); }
    });
    var prev = part(root, "prev"), next = part(root, "next");
    if (prev) prev.addEventListener("click", function () { go(cur - 1); });
    if (next) next.addEventListener("click", function () { go(cur + 1); });
    shortcut(o, input, null);
  }
  SR.init = function (root) {
    if (root.__rvSearch) return;
    root.__rvSearch = true;
    var o = opts(root);
    root.style.setProperty("--rv-search-bg", backOf(root.parentElement || root));
    if (o.scope === "site") siteMode(root, o);
    else if (o.scope === "list") listMode(root, o);
    else if (o.scope === "page") pageMode(root, o);
  };
  // Aperçu du canevas de l'éditeur : résultats des mots de `data-revel-search-preview`, sans effet.
  SR.preview = function (root) {
    var o = opts(root), q = root.getAttribute("data-revel-search-preview") || "";
    root.style.setProperty("--rv-search-bg", backOf(root.parentElement || root));
    if (o.scope === "site") {
      var t = templates(root);
      if (!t) return Promise.resolve();
      // Classes d'affichage posées par le canevas (outil choisi ou mots d'aperçu).
      if (!q) return Promise.resolve();
      return indexFor(document.documentElement.lang || "x").then(function (ix) {
        var links = draw(root, siteResults(ix, q, o, []), q, o, ix);
        if (links[0]) links[0].classList.add("is-active");
      });
    }
    var input = part(root, "input");
    if (input) input.value = q;
    if (o.scope === "page" && q) {
      var area = o.area === "body" ? document.body : o.area.charAt(0) === "#" ? document.getElementById(o.area.slice(1)) : document.querySelector("main") || document.body;
      if (area) { unmark(area); var ms = mark(area, words(q, o.accents), o, function (p) { return root.contains(p); }); if (ms[0]) ms[0].classList.add("is-current"); var c = part(root, "count"); if (c && o.has("counter")) c.textContent = ms.length ? "1 / " + ms.length : "0"; }
    }
    return Promise.resolve();
  };
