// Thèmes du site (D-149, D-168, D-207). Placé à la fin de <head>, après les feuilles de style :
// les requêtes `prefers-color-scheme` des feuilles sont réécrites avant le premier affichage
// (pas de flash du mauvais thème). D : thème par défaut du site (`null` : l'appareil) ; T :
// thèmes ajoutés (identifiant -> thème de départ, `light` ou `dark`), valeurs portées par
// `:root[data-revel-theme="…"]`. Choix du visiteur gardé par le navigateur, sauf si un sélecteur
// porte `data-revel-theme-remember="false"`.
(function (w, d) {
  var K = "rv-theme", D = null, T = {}, v = null;
  var m = w.matchMedia ? w.matchMedia("(prefers-color-scheme: dark)") : null;
  function ok(x) { return x === "dark" || x === "light" || Object.prototype.hasOwnProperty.call(T, x); }
  try { v = w.localStorage.getItem(K); } catch (e) {}
  if (!ok(v)) v = null;
  var ON = "(min-width: 0px)", OFF = "(max-width: 0px)", R = /\(\s*prefers-color-scheme\s*:\s*(dark|light)\s*\)/g;
  function each(l, f) { for (var i = 0; i < l.length; i++) { var r = l[i]; if (r.media && r.cssRules) f(r); if (r.cssRules) each(r.cssRules, f); } }
  // Thème en vigueur (identifiant, ou `null` : l'appareil) et son mode clair ou sombre.
  function current() { return v || D; }
  function mode(e) { return e ? (T[e] || e) : null; }
  function label(b) { return (b.getAttribute("aria-label") || b.textContent || "").trim(); }
  function apply() {
    var e = current(), s = mode(e), dk = s ? s === "dark" : !!(m && m.matches), h = d.documentElement;
    h.setAttribute("data-revel-scheme", dk ? "dark" : "light");
    h.style.colorScheme = dk ? "dark" : "light";
    if (e && T[e]) h.setAttribute("data-revel-theme", e); else h.removeAttribute("data-revel-theme");
    for (var n = 0; n < d.styleSheets.length; n++) {
      var l; try { l = d.styleSheets[n].cssRules; } catch (x) { continue; }
      each(l, function (r) {
        var t = r.__rv;
        if (t === undefined) { t = r.media.mediaText; if (!/prefers-color-scheme/.test(t)) return; r.__rv = t; }
        var nt = s ? t.replace(R, function (_, x) { return x === s ? ON : OFF; }) : t;
        if (r.media.mediaText !== nt) r.media.mediaText = nt;
      });
    }
    var b = d.querySelectorAll("[data-revel-switch=\"theme\"]");
    for (var i = 0; i < b.length; i++) {
      b[i].setAttribute("aria-pressed", String(dk));
      b[i].classList.toggle("is-active", dk);
      var x = b[i].querySelectorAll("[data-revel-switch-text]");
      for (var j = 0; j < x.length; j++) {
        var p = (x[j].getAttribute("data-revel-switch-text") || "On|Off").split("|");
        x[j].textContent = dk ? p[0] : (p[1] || "");
      }
    }
    // Choix : thème choisi, sinon « appareil » (`auto`).
    var c = e || "auto", picks = d.querySelectorAll("[data-revel-theme-pick]");
    for (var k = 0; k < picks.length; k++) {
      var on = picks[k].getAttribute("data-revel-theme-pick") === c;
      picks[k].setAttribute("aria-checked", String(on));
      picks[k].classList.toggle("is-active", on);
    }
    var cur = d.querySelectorAll("[data-revel-theme-current]");
    for (var q = 0; q < cur.length; q++) {
      var box = cur[q].closest("[data-revel-theme-menu]") || d;
      var hit = box.querySelector("[data-revel-theme-pick=\"" + c + "\"]");
      if (hit) cur[q].textContent = label(hit);
      else {
        // Bouton : noms écrits sur l'élément (`light:Clair|dark:Sombre`).
        var lb = (cur[q].getAttribute("data-revel-theme-labels") || "").split("|");
        for (var z = 0; z < lb.length; z++) {
          var at = lb[z].indexOf(":");
          if (at > 0 && lb[z].slice(0, at) === (e || (dk ? "dark" : "light"))) cur[q].textContent = lb[z].slice(at + 1);
          if (at > 0 && !e && lb[z].slice(0, at) === "auto") cur[q].textContent = lb[z].slice(at + 1);
        }
      }
      cur[q].setAttribute("data-revel-theme-current", c);
    }
  }
  function remember() { return !d.querySelector("[data-revel-theme-remember=\"false\"]"); }
  w.RevelTheme = {
    set: function (x) {
      v = ok(x) ? x : null;
      if (remember()) { try { if (v) w.localStorage.setItem(K, v); else w.localStorage.removeItem(K); } catch (e) {} }
      apply();
    },
    get: function () { return current(); },
    scheme: function () { return d.documentElement.getAttribute("data-revel-scheme"); }
  };
  function close(except) {
    var open = d.querySelectorAll("[data-revel-theme-menu].is-open");
    for (var i = 0; i < open.length; i++) {
      if (open[i] === except) continue;
      open[i].classList.remove("is-open");
      var t = open[i].querySelector("[data-revel-theme-toggle]");
      if (t) t.setAttribute("aria-expanded", "false");
    }
  }
  d.addEventListener("click", function (e) {
    var el = e.target.closest ? e.target : e.target.parentElement;
    if (!el) return;
    var pick = el.closest("[data-revel-theme-pick]");
    if (pick) {
      e.preventDefault();
      var x = pick.getAttribute("data-revel-theme-pick");
      w.RevelTheme.set(x === "auto" ? null : x);
      close();
      return;
    }
    var tog = el.closest("[data-revel-theme-toggle]");
    if (tog) {
      e.preventDefault();
      var menu = tog.closest("[data-revel-theme-menu]");
      if (!menu) return;
      var open = !menu.classList.contains("is-open");
      close(menu);
      menu.classList.toggle("is-open", open);
      tog.setAttribute("aria-expanded", String(open));
      // Liste gardée dans la fenêtre : alignée à droite du bouton si elle dépasse.
      var list = menu.querySelector("[data-revel-theme-list]");
      if (open && list) {
        list.style.left = ""; list.style.right = "";
        var r = list.getBoundingClientRect();
        if (r.right > (w.innerWidth || d.documentElement.clientWidth) - 8) { list.style.left = "auto"; list.style.right = "0"; }
      }
      return;
    }
    close();
    var b = el.closest("[data-revel-switch=\"theme\"]");
    if (!b) return;
    e.preventDefault();
    // Bouton : thème suivant de sa liste (clair et sombre par défaut).
    var list = (b.getAttribute("data-revel-themes") || "light dark").split(/\s+/).filter(function (t) { return t === "auto" || ok(t); });
    if (list.length < 2) list = ["light", "dark"];
    var now = current() || (list.indexOf("auto") >= 0 ? "auto" : w.RevelTheme.scheme());
    var next = list[(list.indexOf(now) + 1) % list.length];
    w.RevelTheme.set(next === "auto" ? null : next);
  });
  d.addEventListener("keydown", function (e) { if (e.key === "Escape") close(); });
  if (m) {
    var c = function () { if (!current()) apply(); };
    if (m.addEventListener) m.addEventListener("change", c); else if (m.addListener) m.addListener(c);
  }
  apply();
  d.addEventListener("DOMContentLoaded", apply);
  w.addEventListener("load", apply);
})(window, document);
