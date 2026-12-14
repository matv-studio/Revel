// Mouvement de l'interface de Revel (D-240, charte des apps 10.1), commun à tous les écrans :
// - choix exclusifs (`.segmented`) : le fond de l'option choisie glisse vers la nouvelle ;
// - éléments qui apparaissent à la suite d'un geste (pli ouvert, réglage qui ajoute des lignes,
//   élément ajouté à une liste) : entrée en fondu, 4 px plus haut. Les éléments refaits à
//   l'identique (mise à jour d'un panneau après une modification) ne bougent pas ; rien à
//   l'ouverture, pendant une saisie ni dans une liste qui se met à jour seule.
// Coupé par le réglage « Animations » du système (`prefers-reduced-motion`).
(function () {
  "use strict";
  var reduce = window.matchMedia ? window.matchMedia("(prefers-reduced-motion: reduce)") : { matches: false };
  // Essais et captures (API simulée) : sans animation, sauf demande (charte 9).
  var quiet = function () { return !!window.__REVEL_NO_MOTION__; };
  var off = function () { return reduce.matches || quiet(); };

  // --- Choix exclusifs -----------------------------------------------------------------------
  var segs = new Set();
  var place = function (seg, animate) {
    var on = seg.querySelector(":scope > button.is-on, :scope > [role=radio][aria-checked=true]");
    if (!on || !seg.isConnected || seg.offsetParent === null) { seg.style.setProperty("--seg-on", "0"); return; }
    var still = !animate || off();
    if (still) seg.classList.remove("rv-seg-ready");
    seg.style.setProperty("--seg-x", on.offsetLeft + "px");
    seg.style.setProperty("--seg-y", on.offsetTop + "px");
    seg.style.setProperty("--seg-w", on.offsetWidth + "px");
    seg.style.setProperty("--seg-h", on.offsetHeight + "px");
    seg.style.setProperty("--seg-on", "1");
    if (still && !off() && !seg.__rvReady) {
      // Placé sans glisser ; les changements suivants glissent.
      seg.__rvReady = true;
      requestAnimationFrame(function () { requestAnimationFrame(function () { seg.__rvReady = false; seg.classList.add("rv-seg-ready"); }); });
    }
  };
  var ro = window.ResizeObserver ? new ResizeObserver(function (entries) {
    entries.forEach(function (e) { place(e.target, false); });
  }) : null;
  var adopt = function (seg) {
    if (segs.has(seg)) return;
    segs.add(seg);
    seg.classList.add("rv-seg");
    if (ro) ro.observe(seg);
    place(seg, false);
  };
  var scanSegs = function (root) {
    if (root.nodeType !== 1) return;
    if (root.matches && root.matches(".segmented")) adopt(root);
    var list = root.querySelectorAll ? root.querySelectorAll(".segmented") : [];
    for (var i = 0; i < list.length; i++) adopt(list[i]);
  };

  // --- Gestes et entrées ----------------------------------------------------------------------
  var intent = { at: 0, scope: null };
  var SCOPES = ".dock-panel, .dock-float, .page-settings-overlay, .dialog, .menu, .pop, .settings-content, .cms, .view-pane, .preview-pane";
  var typing = function (t) {
    return !!(t && (t.isContentEditable || /^(INPUT|TEXTAREA|SELECT)$/.test(t.tagName)));
  };
  var mark = function (e) {
    var t = e.target && e.target.nodeType === 1 ? e.target : null;
    if (!t || typing(t)) return;
    if (e.type === "keydown" && !/^(Enter| |Delete|Backspace|ArrowUp|ArrowDown)$/.test(e.key)) return;
    intent.at = performance.now();
    intent.scope = t.closest ? t.closest(SCOPES) : null;
  };
  document.addEventListener("pointerdown", mark, true);
  document.addEventListener("keydown", mark, true);
  // Signature d'un élément : il est « le même » s'il est refait avec la même sorte et le même nom.
  var sig = function (el) {
    var key = el.getAttribute("data-row") || el.getAttribute("data-node") || el.getAttribute("data-key") ||
      el.getAttribute("data-part") || el.getAttribute("data-value") || el.getAttribute("data-panel") || "";
    return el.tagName + "." + (typeof el.className === "string" ? el.className.replace(/\b(is|rv)-[\w-]+/g, "").trim() : "") +
      "#" + key + ":" + (key ? "" : (el.textContent || "").trim().slice(0, 40));
  };
  var SKIP = /^(SCRIPT|STYLE|LINK|META|svg|path|SVG|TEMPLATE|IFRAME|OPTION|BR)$/;
  var enter = function (el) {
    el.classList.remove("rv-enter");
    void el.offsetWidth;
    el.classList.add("rv-enter");
    el.addEventListener("animationend", function done(ev) {
      if (ev.target !== el) return;
      el.classList.remove("rv-enter");
      el.removeEventListener("animationend", done);
    });
  };
  var mo = new MutationObserver(function (records) {
    var recent = performance.now() - intent.at < 400;
    var added = [], removed = new Map();
    records.forEach(function (r) {
      if (r.type === "attributes") {
        // Option choisie changée (pas les classes posées ici sur le choix lui-même).
        var seg = r.target.parentElement;
        if (seg && segs.has(seg) && r.target !== seg) place(seg, true);
        return;
      }
      r.addedNodes.forEach(function (n) { if (n.nodeType === 1) { scanSegs(n); added.push(n); } });
      r.removedNodes.forEach(function (n) {
        if (n.nodeType !== 1) return;
        var k = sig(n);
        removed.set(k, (removed.get(k) || 0) + 1);
        if (n.classList && n.classList.contains("segmented")) segs.delete(n);
      });
    });
    if (!recent || off() || !added.length) return;
    var fresh = added.filter(function (n) {
      if (!n.isConnected || SKIP.test(n.tagName) || n.closest("[data-no-motion], .canvas-area, .tooltip")) return false;
      // Le plus haut des éléments ajoutés seulement.
      if (added.some(function (o) { return o !== n && o.contains(n); })) return false;
      if (intent.scope && !intent.scope.contains(n) && !n.matches(SCOPES)) return false;
      // Refait à l'identique : pas une entrée.
      var k = sig(n), c = removed.get(k) || 0;
      if (c > 0) { removed.set(k, c - 1); return false; }
      var r = n.getBoundingClientRect();
      return r.height > 0 && r.height < 480 && r.width > 0;
    });
    // Un panneau refait en entier n'est pas une suite d'entrées.
    if (fresh.length > 24) return;
    fresh.forEach(enter);
  });
  var start = function () {
    // Pas d'animation à l'ouverture de l'application (charte 10.1).
    setTimeout(function () {
      if (!quiet()) document.documentElement.classList.add("rv-motion");
    }, 900);
    scanSegs(document.body);
    mo.observe(document.body, { childList: true, subtree: true, attributes: true, attributeFilter: ["class", "aria-checked"] });
  };
  if (document.body) start(); else document.addEventListener("DOMContentLoaded", start);
  window.addEventListener("resize", function () { segs.forEach(function (s) { place(s, false); }); });
})();
