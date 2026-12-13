/* Interactions entre éléments (6.3) : attribut `data-revel-on` de l'élément déclencheur,
   « déclencheur action élément » séparés par des points-virgules (voir revel-edit, actions.rs) ;
   onglets (`data-revel-tabs`) : un bouton `data-revel-tab` par panneau `data-revel-panel` ;
   carrousels et diaporamas (`data-revel-slider`), lecteurs vidéo (`data-revel-video`), filtres de
   liste (`data-revel-filters`), bandeau de consentement (`data-revel-consent`), sons et musique
   (actions `sound:` et `music:`) coupés par les interrupteurs `data-revel-switch` ; média au
   survol (`data-revel-hover-media`) : vidéo ou image qui montre le média de l'élément survolé.
   Sans JavaScript, la page reste lisible : rien n'est masqué d'avance par le script. */
(function () {
  var css = document.createElement("style");
  css.textContent = ".rv-hide{display:none!important}.rv-video{display:block;width:100%;height:100%;border:0}[data-revel-consent]:not(.rv-open){display:none!important}[data-rv-ov]:not(.rv-ov-open){display:none!important}:where([data-rv-ov]){border:0;padding:0;color:inherit;background-color:transparent;max-width:calc(100vw - 32px);max-height:calc(100dvh - 32px);overflow:auto;overscroll-behavior:contain}.rv-ov-back{position:fixed;inset:0;width:auto;height:auto;max-width:none;max-height:none;margin:0;padding:0;border:0;z-index:2147483000}";
  document.head.appendChild(css);
  var store = {
    get: function (k) { try { return localStorage.getItem(k); } catch (_) { return null; } },
    set: function (k, v) { try { localStorage.setItem(k, v); } catch (_) { /* navigation privée */ } }
  };
  function targets(el, t) {
    if (t === "self") return [el];
    if (t === "parent") return el.parentElement ? [el.parentElement] : [];
    if (t === "next") return el.nextElementSibling ? [el.nextElementSibling] : [];
    if (t === "body") return [document.body];
    // `closest:.carte` : l'élément de la classe qui contient le déclencheur.
    if (t.indexOf("closest:") === 0) { var c = null; try { c = el.closest(t.slice(8)); } catch (_) { /* sélecteur invalide */ } return c ? [c] : []; }
    try { return Array.prototype.slice.call(document.querySelectorAll(t)); } catch (_) { return []; }
  }
  function shown(el) { return getComputedStyle(el).display !== "none"; }
  // Sons et musique : `sound:<adresse>|<adresse>~<volume %>` (une adresse au hasard). Les
  // interrupteurs `data-revel-switch="music"` ou `"sounds"` les coupent (choix gardé).
  var audio = { music: store.get("rv-switch:music") !== "off", sounds: store.get("rv-switch:sounds") !== "off" };
  var song = null, songWanted = null;
  function pickAudio(spec) {
    var vol = 100, list = spec;
    var t = spec.lastIndexOf("~");
    if (t > 0 && /^\d+$/.test(spec.slice(t + 1))) { vol = parseInt(spec.slice(t + 1), 10); list = spec.slice(0, t); }
    var urls = list.split("|").filter(Boolean);
    return { url: urls[Math.floor(Math.random() * urls.length)], vol: Math.min(100, vol) / 100 };
  }
  function playSound(spec) {
    if (!audio.sounds || !spec) return;
    var a = pickAudio(spec);
    if (!a.url) return;
    var s = new Audio(a.url);
    s.volume = a.vol;
    var p = s.play();
    if (p && p.catch) p.catch(function () {});
  }
  function playMusic(spec) {
    songWanted = spec;
    if (song) { song.pause(); song = null; }
    if (!audio.music) return;
    var a = pickAudio(spec);
    if (!a.url) return;
    song = new Audio(a.url);
    song.loop = true;
    song.volume = a.vol;
    var p = song.play();
    if (p && p.catch) p.catch(function () {});
  }
  function switches() {
    var sws = document.querySelectorAll("[data-revel-switch]");
    var paint = function () {
      for (var i = 0; i < sws.length; i++) {
        // Interrupteur clair / sombre : tenu par le script du thème.
        if (sws[i].getAttribute("data-revel-switch") === "theme") continue;
        var on = audio[sws[i].getAttribute("data-revel-switch")] !== false;
        sws[i].setAttribute("aria-pressed", String(on));
        sws[i].classList.toggle("is-active", on);
        var txt = sws[i].querySelectorAll("[data-revel-switch-text]");
        for (var j = 0; j < txt.length; j++) {
          var parts = (txt[j].getAttribute("data-revel-switch-text") || "On|Off").split("|");
          txt[j].textContent = on ? parts[0] : (parts[1] || "");
        }
      }
    };
    for (var i = 0; i < sws.length; i++) {
      (function (b) {
        b.addEventListener("click", function () {
          var name = b.getAttribute("data-revel-switch");
          if (!(name in audio)) return;
          audio[name] = !audio[name];
          store.set("rv-switch:" + name, audio[name] ? "on" : "off");
          if (name === "music") {
            if (!audio.music && song) { song.pause(); song = null; }
            else if (audio.music && songWanted && !song) playMusic(songWanted);
          }
          paint();
        });
      })(sws[i]);
    }
    paint();
  }
  function show(el, on) {
    if (on) {
      el.classList.remove("rv-hide");
      if (!shown(el)) el.style.display = el.getAttribute("data-revel-display") || "block";
    } else {
      el.style.display = "";
      if (shown(el)) el.classList.add("rv-hide");
    }
  }
  // Surimpressions (action `overlay:<place>:<animation>:<options>:<fond>`, D-212) : élément visé
  // posé au-dessus de la page, dans la couche supérieure (API popover ; sinon position fixe),
  // au centre ou à côté du déclencheur. Fond qui capte les clics (le fond natif des popovers les
  // laisse passer) ; Échap ferme la dernière ouverte ; clic à côté (option `outside`) ; page figée
  // (option `lock`) ; focus gardé dans une fenêtre figée, rendu au déclencheur à la fermeture ;
  // un lien suivi dans la surimpression la ferme. Sans couleur à elle, elle prend celle de la
  // page derrière (le fond par défaut des popovers est celui du navigateur).
  var ovStack = [], lockN = 0, lockSave = null;
  var hasPop = typeof HTMLElement !== "undefined" && "showPopover" in HTMLElement.prototype;
  function ovSpec(a) {
    var p = a.split(":"), next = p[1] === "next", f = p[3] === undefined ? null : p[3].split("+");
    return {
      next: next,
      anim: p[2] || (next ? "fade" : "rise"),
      outside: f ? f.indexOf("outside") >= 0 : true,
      lock: f ? f.indexOf("lock") >= 0 : !next,
      back: p[4] === undefined ? (next ? "none" : "000000@55") : p[4]
    };
  }
  function ovColor(b) {
    var m = /^([0-9a-fA-F]{6})@(\d+)$/.exec(b || "");
    if (!m) return "";
    var n = parseInt(m[1], 16);
    return "rgba(" + (n >> 16) + "," + ((n >> 8) & 255) + "," + (n & 255) + "," + Math.min(100, parseInt(m[2], 10)) / 100 + ")";
  }
  function ovPrep(t) {
    if (t.hasAttribute("data-rv-ov")) return;
    t.setAttribute("data-rv-ov", "");
    if (hasPop && !t.hasAttribute("popover")) t.setAttribute("popover", "manual");
  }
  // Style posé pendant l'ouverture (valeur d'avant rendue à la fermeture).
  function ovStyle(t, st, prop, v) {
    if (!(prop in st.saved)) st.saved[prop] = t.style.getPropertyValue(prop);
    t.style.setProperty(prop, v);
  }
  function opaque(c) { return c && c !== "transparent" && !/^rgba\(.*,\s*0\)$/.test(c); }
  function pageBack(t) {
    for (var p = t.parentElement; p; p = p.parentElement) {
      var c = getComputedStyle(p).backgroundColor;
      if (opaque(c)) return c;
    }
    return "Canvas";
  }
  function focusables(t) {
    return Array.prototype.filter.call(
      t.querySelectorAll("a[href],button,input,select,textarea,summary,[tabindex]:not([tabindex='-1']),[contenteditable='true']"),
      function (x) { return !x.disabled && x.getClientRects().length > 0; }
    );
  }
  function lockPage(on) {
    var d = document.documentElement;
    if (on) {
      if (lockN++ > 0) return;
      var sw = window.innerWidth - d.clientWidth;
      lockSave = [d.style.overflow, d.style.paddingRight];
      d.style.overflow = "hidden";
      if (sw > 0) d.style.paddingRight = sw + "px";
    } else if (lockN > 0 && --lockN === 0 && lockSave) {
      d.style.overflow = lockSave[0];
      d.style.paddingRight = lockSave[1];
    }
  }
  // À côté du déclencheur : dessous, ou dessus s'il manque la place ; bord gauche aligné sur le
  // déclencheur (bord droit s'il est dans la moitié droite), gardé dans la fenêtre.
  function ovPlace(t) {
    var st = t.__rvOv;
    if (!st || !st.o.next) return;
    var r = st.src.getBoundingClientRect(), vw = document.documentElement.clientWidth, vh = window.innerHeight, gap = 8;
    var w = t.offsetWidth, h = t.offsetHeight;
    var below = r.bottom + gap + h <= vh - gap || vh - r.bottom >= r.top;
    var top = below ? r.bottom + gap : r.top - gap - h;
    var left = r.left + r.width / 2 > vw / 2 ? r.right - w : r.left;
    ovStyle(t, st, "left", Math.max(gap, Math.min(left, vw - w - gap)) + "px");
    ovStyle(t, st, "top", Math.max(gap, Math.min(top, vh - h - gap)) + "px");
    st.below = below;
  }
  function ovFrames(st) {
    var d = st.o.next ? (st.below ? "0 -8px" : "0 8px") : "0 16px";
    if (st.o.anim === "rise") return [{ opacity: 0, translate: d }, { opacity: 1, translate: "0 0" }];
    if (st.o.anim === "scale") return [{ opacity: 0, scale: "0.95" }, { opacity: 1, scale: "1" }];
    if (st.o.anim === "fade") return [{ opacity: 0 }, { opacity: 1 }];
    return null;
  }
  function ovOpen(t, src, o, focus) {
    var prev = t.__rvOv;
    if (prev && prev.open) return;
    if (prev && prev.done) prev.done();
    ovPrep(t);
    var st = t.__rvOv = { open: true, src: src, o: o, saved: {}, back: null, back0: null, focus: document.activeElement };
    var col = ovColor(o.back);
    // Fond : toujours derrière une fenêtre au centre (il capte les clics), derrière un menu
    // seulement s'il a une couleur.
    if (!o.next || col) {
      var b = document.createElement("div");
      b.className = "rv-ov-back";
      b.style.background = col || "transparent";
      document.body.appendChild(b);
      if (hasPop) { b.setAttribute("popover", "manual"); try { b.showPopover(); } catch (_) { /* déjà ouvert */ } }
      b.addEventListener("click", function () { if (o.outside) ovClose(t); });
      st.back = b;
      if (!still && col) b.animate([{ opacity: 0 }, { opacity: 1 }], { duration: 200, easing: "ease-out" });
    }
    t.classList.add("rv-ov-open");
    if (hasPop) { try { t.showPopover(); } catch (_) { /* hors du document */ } }
    else ovStyle(t, st, "z-index", "2147483001");
    ovStyle(t, st, "position", "fixed");
    if (o.next) { ovStyle(t, st, "inset", "auto"); ovStyle(t, st, "margin", "0"); }
    else { ovStyle(t, st, "inset", "0"); ovStyle(t, st, "margin", "auto"); }
    var cs = getComputedStyle(t);
    if (!opaque(cs.backgroundColor) && cs.backgroundImage === "none") ovStyle(t, st, "background-color", pageBack(t));
    if (!o.next) {
      if (!t.hasAttribute("role")) { t.setAttribute("role", "dialog"); st.role = true; }
      if (o.lock) t.setAttribute("aria-modal", "true");
    }
    ovPlace(t);
    st.move = function () { ovPlace(t); };
    window.addEventListener("resize", st.move);
    window.addEventListener("scroll", st.move, { passive: true });
    if (o.lock) lockPage(true);
    ovStack.push(t);
    src.setAttribute("aria-expanded", "true");
    openLook(src, true);
    var k = ovFrames(st);
    if (k && !still) st.anim = t.animate(k, { duration: 240, easing: "cubic-bezier(.22,1,.36,1)" });
    if (focus) {
      var f = o.next ? [] : focusables(t);
      var go = f[0] || t;
      if (go === t && !t.hasAttribute("tabindex")) { t.setAttribute("tabindex", "-1"); st.tab = true; }
      try { go.focus({ preventScroll: true }); } catch (_) { go.focus(); }
    }
  }
  function ovClose(t) {
    var st = t.__rvOv;
    if (!st || !st.open) return;
    st.open = false;
    var at = ovStack.indexOf(t);
    if (at >= 0) ovStack.splice(at, 1);
    window.removeEventListener("resize", st.move);
    window.removeEventListener("scroll", st.move);
    if (st.o.lock) lockPage(false);
    st.src.setAttribute("aria-expanded", "false");
    openLook(st.src, false);
    // Focus rendu au déclencheur s'il était dans la surimpression (ou perdu).
    var a = document.activeElement;
    if (!a || a === document.body || t.contains(a)) {
      var back = st.src.isConnected ? st.src : st.focus;
      if (back && back.focus) { try { back.focus({ preventScroll: true }); } catch (_) { back.focus(); } }
    }
    st.done = function () {
      st.done = null;
      if (st.anim) st.anim.cancel();
      if (st.back0) st.back0.cancel();
      t.classList.remove("rv-ov-open");
      if (hasPop) { try { t.hidePopover(); } catch (_) { /* déjà fermé */ } }
      for (var p in st.saved) {
        if (st.saved[p]) t.style.setProperty(p, st.saved[p]);
        else t.style.removeProperty(p);
      }
      if (!t.getAttribute("style")) t.removeAttribute("style");
      if (st.role) t.removeAttribute("role");
      if (st.tab) t.removeAttribute("tabindex");
      t.removeAttribute("aria-modal");
      if (st.back) st.back.remove();
    };
    var k = ovFrames(st);
    if (!k || still) { st.done(); return; }
    if (st.anim) st.anim.cancel();
    st.anim = t.animate(k.slice().reverse(), { duration: 160, easing: "cubic-bezier(.4,0,1,1)", fill: "forwards" });
    if (st.back && st.back.style.background !== "transparent") st.back0 = st.back.animate([{ opacity: 1 }, { opacity: 0 }], { duration: 160, fill: "forwards" });
    st.anim.onfinish = function () { if (st.done) st.done(); };
  }
  // Texte et icône du déclencheur tant que la surimpression est ouverte (D-217) :
  // `data-revel-open-text` (« Menu » -> « Fermer ») et `data-revel-open-icon` (dessin de l'icône,
  // remplacé par un fondu tournant). Le premier texte écrit est changé, rien d'autre.
  function firstText(el) {
    var w = document.createTreeWalker(el, NodeFilter.SHOW_TEXT, null);
    for (var n = w.nextNode(); n; n = w.nextNode()) {
      if (n.nodeValue.trim() && !(n.parentElement && n.parentElement.closest("svg"))) return n;
    }
    return null;
  }
  function swapText(el, txt) {
    var n = firstText(el);
    if (!n) return;
    if (n.__rvText === undefined) n.__rvText = n.nodeValue;
    var lead = n.__rvText.match(/^\s*/)[0], tail = n.__rvText.match(/\s*$/)[0];
    n.nodeValue = txt === null ? n.__rvText : lead + txt + tail;
  }
  function swapIcon(svg, html) {
    if (svg.innerHTML === html) return;
    if (still || !svg.animate) { svg.innerHTML = html; return; }
    var out = svg.animate([{ opacity: 1, rotate: "0deg", scale: "1" }, { opacity: 0, rotate: "90deg", scale: "0.6" }], { duration: 110, easing: "ease-in", fill: "forwards" });
    out.onfinish = function () {
      svg.innerHTML = html;
      out.cancel();
      svg.animate([{ opacity: 0, rotate: "-90deg", scale: "0.6" }, { opacity: 1, rotate: "0deg", scale: "1" }], { duration: 180, easing: "cubic-bezier(.22,1,.36,1)" });
    };
  }
  function openLook(src, on) {
    if (!src || !src.getAttribute) return;
    var txt = src.getAttribute("data-revel-open-text");
    var ico = src.getAttribute("data-revel-open-icon");
    if (txt) swapText(src, on ? txt : null);
    if (ico) {
      var svg = src.querySelector("svg[data-icon]") || src.querySelector("svg");
      if (svg) {
        if (svg.__rvIcon === undefined) svg.__rvIcon = svg.innerHTML;
        swapIcon(svg, on ? ico : svg.__rvIcon);
      }
    }
  }
  function ovTop() { return ovStack[ovStack.length - 1]; }
  document.addEventListener("keydown", function (e) {
    var t = ovTop();
    if (!t) return;
    if (e.key === "Escape") { e.preventDefault(); ovClose(t); return; }
    // Fenêtre qui fige la page : la touche Tab tourne dans ses éléments.
    if (e.key !== "Tab" || !t.__rvOv.o.lock) return;
    var f = focusables(t);
    if (!f.length) { e.preventDefault(); return; }
    var first = f[0], last = f[f.length - 1], a = document.activeElement;
    if (e.shiftKey && (a === first || !t.contains(a))) { e.preventDefault(); last.focus(); }
    else if (!e.shiftKey && (a === last || !t.contains(a))) { e.preventDefault(); first.focus(); }
  });
  // Clic à côté : ferme les surimpressions ouvertes au-dessus de l'endroit cliqué (le fond d'une
  // fenêtre a son propre clic).
  document.addEventListener("pointerdown", function (e) {
    var x = e.target;
    if (x && x.classList && x.classList.contains("rv-ov-back")) return;
    for (var i = ovStack.length - 1; i >= 0; i--) {
      var t = ovStack[i], st = t.__rvOv;
      if (t.contains(x) || st.src.contains(x)) break;
      if (st.o.outside) ovClose(t);
    }
  }, true);
  document.addEventListener("click", function (e) {
    var l = e.target && e.target.closest ? e.target.closest("a[href]") : null;
    var t = l && l.closest(".rv-ov-open");
    if (t && !(l.getAttribute("href") || "").match(/^#?$/)) ovClose(t);
  });
  // Média agrandi au clic (action `zoom:<ouverture>:<parcours>:<options>:<fond>`, D-222) : image
  // ou vidéo posée au-dessus de la page (couche supérieure), à la plus grande taille qui tient ;
  // elle grandit depuis sa place (`zoom`, image recadrée comme dans la page), en fondu ou sans
  // animation. Galerie : flèches, touches ← →, glissement, vers les autres médias agrandis de la
  // même section ; légende (texte alternatif), rang (« 3 / 9 »). Échap, clic sur le fond ou × la
  // ferment ; focus gardé dedans, rendu au média ensuite ; page figée tant qu'elle est ouverte.
  var ZL = {
    en: ["Close", "Previous", "Next", "Enlarge"], fr: ["Fermer", "Précédent", "Suivant", "Agrandir"],
    de: ["Schließen", "Zurück", "Weiter", "Vergrößern"], es: ["Cerrar", "Anterior", "Siguiente", "Ampliar"],
    it: ["Chiudi", "Precedente", "Successivo", "Ingrandisci"], pt: ["Fechar", "Anterior", "Seguinte", "Ampliar"],
    nl: ["Sluiten", "Vorige", "Volgende", "Vergroten"], pl: ["Zamknij", "Poprzedni", "Następny", "Powiększ"],
    ru: ["Закрыть", "Назад", "Вперёд", "Увеличить"], tr: ["Kapat", "Önceki", "Sonraki", "Büyüt"],
    ja: ["閉じる", "前へ", "次へ", "拡大"], ko: ["닫기", "이전", "다음", "확대"], zh: ["关闭", "上一个", "下一个", "放大"],
    hi: ["बंद करें", "पिछला", "अगला", "बड़ा करें"], id: ["Tutup", "Sebelumnya", "Berikutnya", "Perbesar"]
  };
  function zText(i) { var l = (document.documentElement.lang || "en").slice(0, 2).toLowerCase(); return (ZL[l] || ZL.en)[i]; }
  function zSpec(a) {
    var p = a.split(":"), f = p[3] === undefined ? ["caption", "count"] : (p[3] === "-" ? [] : p[3].split("+"));
    return { open: p[1] || "zoom", gallery: (p[2] || "gallery") === "gallery", caption: f.indexOf("caption") >= 0, count: f.indexOf("count") >= 0, back: p[4] === undefined ? "0b0b0c@92" : p[4] };
  }
  function zRule(el) {
    var parts = (el.getAttribute("data-revel-on") || "").split(";");
    for (var i = 0; i < parts.length; i++) {
      var w = parts[i].trim().split(/\s+/);
      if (w.length === 3 && w[0] === "click" && w[2] === "self" && (w[1] === "zoom" || w[1].indexOf("zoom:") === 0)) return w[1];
    }
    return null;
  }
  // Média montré : l'image (dans sa `picture`) ou la vidéo de l'élément.
  function zMediaOf(el) {
    if (el.tagName === "IMG" || el.tagName === "VIDEO") return el;
    return el.querySelector("img,video") || el;
  }
  function zGroup(el, spec) {
    if (!spec.gallery) return [el];
    function list(box) {
      return Array.prototype.filter.call(box.querySelectorAll("[data-revel-on]"), function (x) {
        // `<picture>` peut être en `display: contents` : la visibilité se lit sur son média.
        return zRule(x) && zMediaOf(x).getClientRects().length > 0;
      });
    }
    // Galerie : les images du bloc (section, article, main) ; une carte qui n'en contient qu'une (une
    // fonction présentée en article, par exemple) prend celles du bloc qui la contient.
    var box = el.closest("section,article,main"), all;
    for (;;) {
      all = list(box || document.body);
      if (all.length > 1 || !box) break;
      box = box.parentElement && box.parentElement.closest("section,article,main");
    }
    return all.indexOf(el) >= 0 ? all : [el];
  }
  // Plus grande largeur proposée par `srcset` (image d'origine sinon).
  function zWidest(img) {
    var best = 0, sets = [img.getAttribute("srcset") || ""];
    var pic = img.parentElement && img.parentElement.tagName === "PICTURE" ? img.parentElement : null;
    if (pic) Array.prototype.forEach.call(pic.querySelectorAll("source"), function (s) { sets.push(s.getAttribute("srcset") || ""); });
    sets.forEach(function (s) { s.split(",").forEach(function (c) { var m = /\s(\d+)w\s*$/.exec(c.trim()); if (m) best = Math.max(best, parseInt(m[1], 10)); }); });
    return best || img.naturalWidth || 0;
  }
  function zCaption(m) {
    return (m.getAttribute("alt") || m.getAttribute("aria-label") || m.getAttribute("title") || "").trim();
  }
  // Copie du média pour la visionneuse (sources de la `picture` gardées, taille d'écran).
  function zCopy(m) {
    var n;
    if (m.tagName === "VIDEO") {
      n = document.createElement("video");
      n.src = m.currentSrc || m.src;
      if (m.poster) n.poster = m.poster;
      n.controls = true; n.playsInline = true; n.loop = m.loop; n.autoplay = true;
      return { box: n, media: n };
    }
    var pic = m.parentElement && m.parentElement.tagName === "PICTURE" ? m.parentElement : null;
    var img = m.cloneNode(false);
    ["class", "style", "width", "height", "loading", "data-revel-on", "tabindex", "role", "aria-haspopup", "data-rv-zoom"].forEach(function (a) { img.removeAttribute(a); });
    img.setAttribute("sizes", "100vw");
    img.decoding = "async";
    img.draggable = false;
    if (!pic) return { box: img, media: img };
    var p = document.createElement("picture");
    Array.prototype.forEach.call(pic.querySelectorAll("source"), function (s) {
      var c = s.cloneNode(false); c.removeAttribute("style"); c.setAttribute("sizes", "100vw"); p.appendChild(c);
    });
    p.appendChild(img);
    return { box: p, media: img };
  }
  // Taille qui tient dans la scène (sans dépasser deux fois la taille d'origine).
  function zFit(z, m) {
    var r = m.getBoundingClientRect();
    var ratio = m.tagName === "VIDEO" ? ((m.videoWidth / m.videoHeight) || (r.width / r.height)) : ((m.naturalWidth / m.naturalHeight) || (r.width / r.height));
    if (!ratio || !isFinite(ratio)) ratio = 1.5;
    var s = z.stage.getBoundingClientRect();
    var maxW = s.width, maxH = s.height;
    var big = m.tagName === "VIDEO" ? (m.videoWidth || 1920) : (zWidest(m) || 1600);
    var w = Math.min(maxW, maxH * ratio, big * 2);
    return { w: Math.round(w), h: Math.round(w / ratio) };
  }
  function zSize(z) {
    var f = zFit(z, z.src);
    z.media.style.width = f.w + "px";
    z.media.style.height = f.h + "px";
  }
  function zInk(back) {
    var m = /^([0-9a-fA-F]{6})@(\d+)$/.exec(back || "");
    if (!m) return "#fff";
    var n = parseInt(m[1], 16), a = parseInt(m[2], 10) / 100;
    var l = (0.2126 * (n >> 16) + 0.7152 * ((n >> 8) & 255) + 0.0722 * (n & 255)) / 255;
    return a > 0.4 && l > 0.6 ? "#111" : "#fff";
  }
  var zm = null;
  var zIcons = {
    close: '<svg viewBox="0 0 20 20" width="20" height="20" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round"><path d="m5 5 10 10M15 5 5 15"/></svg>',
    prev: '<svg viewBox="0 0 20 20" width="20" height="20" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round"><path d="M12.5 4.5 7 10l5.5 5.5"/></svg>',
    next: '<svg viewBox="0 0 20 20" width="20" height="20" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round"><path d="M7.5 4.5 13 10l-5.5 5.5"/></svg>'
  };
  function zCss() {
    if (document.getElementById("rv-zm-css")) return;
    var s = document.createElement("style");
    s.id = "rv-zm-css";
    s.textContent = "[data-rv-zoom]{cursor:zoom-in}"
      + ".rv-zm{position:fixed;inset:0;width:auto;height:auto;max-width:none;max-height:none;margin:0;padding:0;border:0;background:transparent;overflow:hidden;z-index:2147483000;color:var(--rv-zm-ink);font:14px/1.4 system-ui,-apple-system,'Segoe UI',sans-serif;display:grid;grid-template-rows:56px minmax(0,1fr) auto;grid-template-columns:minmax(0,1fr)}"
      + ".rv-zm:not(.rv-zm-open){display:none}"
      + ".rv-zm-back{position:absolute;inset:0;background:var(--rv-zm-back)}"
      + ".rv-zm-top{position:relative;display:flex;align-items:center;justify-content:space-between;gap:12px;padding:0 12px 0 20px}"
      + ".rv-zm-count{opacity:.72;font-variant-numeric:tabular-nums}"
      + ".rv-zm-btn{display:grid;place-items:center;width:40px;height:40px;padding:0;border:0;border-radius:50%;background:color-mix(in srgb,var(--rv-zm-ink) 10%,transparent);color:inherit;cursor:pointer;transition:background .15s}"
      // Flèches d'une image seule : cachées (sans cette règle, `display:grid` l'emporte sur `hidden`).
      + ".rv-zm-btn[hidden]{display:none}"
      + ".rv-zm-btn:hover{background:color-mix(in srgb,var(--rv-zm-ink) 18%,transparent)}"
      + ".rv-zm-btn:focus-visible{outline:2px solid currentColor;outline-offset:2px}"
      + ".rv-zm-stage{position:relative;display:flex;align-items:center;justify-content:center;margin:0 72px;min-height:0;min-width:0;touch-action:pan-y}"
      + ".rv-zm-stage picture{display:contents}"
      + ".rv-zm-stage img,.rv-zm-stage video{display:block;max-width:none;max-height:none;object-fit:contain;border-radius:6px;box-shadow:0 30px 80px rgba(0,0,0,.45);background:#000;user-select:none;-webkit-user-drag:none}"
      + ".rv-zm-stage img{background:transparent}"
      + ".rv-zm-prev,.rv-zm-next{position:absolute;top:50%;margin-top:12px}"
      + ".rv-zm-prev{left:16px}.rv-zm-next{right:16px}"
      + ".rv-zm-cap{position:relative;min-height:24px;padding:14px 72px 20px;text-align:center;opacity:.82}"
      + "@media (max-width:640px){.rv-zm-stage{margin:0 8px}.rv-zm-prev,.rv-zm-next{top:auto;bottom:12px;margin:0}.rv-zm-cap{padding:12px 64px 20px}}";
    document.head.appendChild(s);
  }
  function zBuild(spec) {
    zCss();
    var d = document.createElement("div");
    d.className = "rv-zm";
    d.setAttribute("role", "dialog");
    d.setAttribute("aria-modal", "true");
    d.style.setProperty("--rv-zm-back", ovColor(spec.back) || "transparent");
    d.style.setProperty("--rv-zm-ink", zInk(spec.back));
    d.innerHTML = '<div class="rv-zm-back"></div><div class="rv-zm-top"><span class="rv-zm-count"></span><button type="button" class="rv-zm-btn rv-zm-close"></button></div>'
      + '<div class="rv-zm-stage"></div><div class="rv-zm-cap"></div>'
      + '<button type="button" class="rv-zm-btn rv-zm-prev"></button><button type="button" class="rv-zm-btn rv-zm-next"></button>';
    var q = function (c) { return d.querySelector(c); };
    q(".rv-zm-close").innerHTML = zIcons.close; q(".rv-zm-close").setAttribute("aria-label", zText(0));
    q(".rv-zm-prev").innerHTML = zIcons.prev; q(".rv-zm-prev").setAttribute("aria-label", zText(1));
    q(".rv-zm-next").innerHTML = zIcons.next; q(".rv-zm-next").setAttribute("aria-label", zText(2));
    if (hasPop) d.setAttribute("popover", "manual");
    document.body.appendChild(d);
    return d;
  }
  // Transformation qui ramène le média agrandi sur sa place dans la page (image recadrée comme là).
  function zFrom(z, m) {
    var a = m.getBoundingClientRect(), b = z.media.getBoundingClientRect();
    if (!a.width || !b.width || a.bottom < 0 || a.top > innerHeight) return null;
    var s = Math.max(a.width / b.width, a.height / b.height);
    var cx = (b.width * s - a.width) / 2 / s, cy = (b.height * s - a.height) / 2 / s;
    var r = parseFloat(getComputedStyle(m).borderTopLeftRadius) || 0;
    return {
      transform: "translate(" + (a.left + a.width / 2 - (b.left + b.width / 2)) + "px," + (a.top + a.height / 2 - (b.top + b.height / 2)) + "px) scale(" + s + ")",
      clipPath: "inset(" + cy + "px " + cx + "px round " + (r / s) + "px)"
    };
  }
  function zShow(z, i, dir) {
    var el = z.items[i], m = zMediaOf(el);
    z.i = i; z.el = el; z.src = m;
    var c = zCopy(m);
    var old = z.box;
    z.box = c.box; z.media = c.media;
    z.stage.appendChild(c.box);
    zSize(z);
    if (old) {
      if (still || !dir) old.remove();
      else {
        var gone = old;
        gone.animate([{ opacity: 1 }, { opacity: 0 }], { duration: 160, easing: "ease-out" }).onfinish = function () { gone.remove(); };
        gone.style.position = "absolute";
        z.media.animate([{ opacity: 0, translate: (dir * 24) + "px 0" }, { opacity: 1, translate: "0 0" }], { duration: 220, easing: "cubic-bezier(.22,1,.36,1)" });
      }
      var ov = old.tagName === "VIDEO" ? old : old.querySelector("video");
      if (ov) ov.pause();
    }
    var cap = zCaption(m);
    z.d.setAttribute("aria-label", cap || zText(3));
    z.cap.textContent = z.spec.caption ? cap : "";
    z.cap.style.visibility = z.spec.caption && cap ? "" : "hidden";
    var n = z.items.length;
    z.count.textContent = z.spec.count && n > 1 ? (i + 1) + " / " + n : "";
    z.prev.hidden = z.next.hidden = n < 2;
    // Voisins chargés d'avance.
    [i - 1, i + 1].forEach(function (k) {
      var x = z.items[(k + n) % n]; if (!x || n < 2) return;
      var mm = zMediaOf(x); if (mm.tagName !== "IMG") return;
      var pre = zCopy(mm).media; pre.loading = "eager";
    });
  }
  function zGo(z, step) {
    var n = z.items.length;
    if (n < 2) return;
    zShow(z, (z.i + step + n) % n, step);
  }
  function zOpen(el, spec) {
    if (zm) return;
    var items = zGroup(el, spec);
    var d = zBuild(spec);
    var z = zm = {
      d: d, spec: spec, items: items, i: 0, focus: document.activeElement,
      stage: d.querySelector(".rv-zm-stage"), cap: d.querySelector(".rv-zm-cap"), count: d.querySelector(".rv-zm-count"),
      prev: d.querySelector(".rv-zm-prev"), next: d.querySelector(".rv-zm-next"), back: d.querySelector(".rv-zm-back")
    };
    d.classList.add("rv-zm-open");
    if (hasPop) { try { d.showPopover(); } catch (_) { /* déjà ouverte */ } }
    lockPage(true);
    zShow(z, Math.max(0, items.indexOf(el)), 0);
    var chrome = [z.back, d.querySelector(".rv-zm-top"), z.cap, z.prev, z.next];
    if (!still && spec.open !== "none") {
      chrome.forEach(function (x) { x.animate([{ opacity: 0 }, { opacity: 1 }], { duration: 220, easing: "ease-out" }); });
      var from = spec.open === "zoom" ? zFrom(z, z.src) : null;
      if (from) {
        z.src.style.visibility = "hidden";
        z.hidden = z.src;
        var a = z.media.animate([from, { transform: "none", clipPath: "inset(0 round 6px)" }], { duration: 340, easing: "cubic-bezier(.2,.8,.2,1)" });
        a.onfinish = a.oncancel = function () { if (z.hidden) { z.hidden.style.visibility = ""; z.hidden = null; } };
      } else {
        z.media.animate([{ opacity: 0, scale: "0.97" }, { opacity: 1, scale: "1" }], { duration: 220, easing: "ease-out" });
      }
    }
    d.querySelector(".rv-zm-close").addEventListener("click", zClose);
    z.back.addEventListener("click", zClose);
    z.stage.addEventListener("click", function (e) { if (e.target === z.stage) zClose(); });
    z.cap.addEventListener("click", zClose);
    d.querySelector(".rv-zm-top").addEventListener("click", function (e) { if (e.target === e.currentTarget) zClose(); });
    z.prev.addEventListener("click", function () { zGo(z, -1); });
    z.next.addEventListener("click", function () { zGo(z, 1); });
    // Glissement (écran tactile) : un geste horizontal change de média.
    var sx = null, sy = 0;
    z.stage.addEventListener("pointerdown", function (e) { sx = e.clientX; sy = e.clientY; });
    z.stage.addEventListener("pointerup", function (e) {
      if (sx === null) return;
      var dx = e.clientX - sx, dy = e.clientY - sy; sx = null;
      if (Math.abs(dx) > 50 && Math.abs(dx) > Math.abs(dy) * 1.5) zGo(z, dx < 0 ? 1 : -1);
    });
    z.key = function (e) {
      if (e.key === "Escape") { e.preventDefault(); zClose(); }
      else if (e.key === "ArrowLeft") { e.preventDefault(); zGo(z, -1); }
      else if (e.key === "ArrowRight") { e.preventDefault(); zGo(z, 1); }
      else if (e.key === "Tab") {
        var f = focusables(d);
        if (!f.length) return;
        var i = f.indexOf(document.activeElement);
        if (e.shiftKey && i <= 0) { e.preventDefault(); f[f.length - 1].focus(); }
        else if (!e.shiftKey && i === f.length - 1) { e.preventDefault(); f[0].focus(); }
      }
    };
    z.resize = function () { zSize(z); };
    document.addEventListener("keydown", z.key, true);
    window.addEventListener("resize", z.resize);
    d.querySelector(".rv-zm-close").focus({ preventScroll: true });
  }
  function zClose() {
    var z = zm;
    if (!z || z.closing) return;
    z.closing = true;
    document.removeEventListener("keydown", z.key, true);
    window.removeEventListener("resize", z.resize);
    var end = function () {
      if (z.hidden) { z.hidden.style.visibility = ""; z.hidden = null; }
      if (hasPop) { try { z.d.hidePopover(); } catch (_) { /* déjà fermée */ } }
      z.d.remove();
      lockPage(false);
      zm = null;
      var back = z.el && z.el.isConnected ? z.el : z.focus;
      if (back && back.focus) back.focus({ preventScroll: true });
    };
    var v = z.media && z.media.tagName === "VIDEO" ? z.media : null;
    if (v) v.pause();
    if (still || z.spec.open === "none") { end(); return; }
    var chrome = [z.back, z.d.querySelector(".rv-zm-top"), z.cap, z.prev, z.next];
    chrome.forEach(function (x) { x.animate([{ opacity: 1 }, { opacity: 0 }], { duration: 200, easing: "ease-in", fill: "forwards" }); });
    var to = z.spec.open === "zoom" ? zFrom(z, z.src) : null;
    var a;
    if (to) {
      z.src.style.visibility = "hidden";
      z.hidden = z.src;
      a = z.media.animate([{ transform: "none", clipPath: "inset(0 round 6px)" }, to], { duration: 280, easing: "cubic-bezier(.4,0,.2,1)", fill: "forwards" });
    } else {
      a = z.media.animate([{ opacity: 1 }, { opacity: 0, scale: "0.97" }], { duration: 180, easing: "ease-in", fill: "forwards" });
    }
    a.onfinish = a.oncancel = end;
  }
  // Fichier du média, à sa plus grande taille (action `open`, D-222).
  function zFile(el) {
    var m = zMediaOf(el);
    if (m.tagName === "VIDEO") return m.currentSrc || m.src;
    var best = { w: 0, u: m.currentSrc || m.src };
    var sets = [m.getAttribute("srcset") || ""];
    var pic = m.parentElement && m.parentElement.tagName === "PICTURE" ? m.parentElement : null;
    if (pic) Array.prototype.forEach.call(pic.querySelectorAll("source"), function (s) { sets.push(s.getAttribute("srcset") || ""); });
    sets.forEach(function (s) {
      s.split(",").forEach(function (c) {
        var p = c.trim().split(/\s+/), w = /^(\d+)w$/.exec(p[1] || "");
        if (p[0] && w && parseInt(w[1], 10) > best.w) best = { w: parseInt(w[1], 10), u: p[0] };
      });
    });
    return new URL(best.u, location.href).href;
  }
  // Média qui s'agrandit ou s'ouvre au clic : pointeur, touche Entrée ou Espace (média au clavier).
  function zBind(src, act) {
    var media = zMediaOf(src);
    zCss();
    src.setAttribute("data-rv-zoom", "");
    // Focus sur le média lui-même quand la source est un `<picture>` (sans boîte propre).
    var focus = src.tagName === "PICTURE" ? media : src;
    if (!focus.hasAttribute("tabindex") && focus.tagName !== "A" && focus.tagName !== "BUTTON") focus.setAttribute("tabindex", "0");
    if (act !== "open") src.setAttribute("aria-haspopup", "dialog");
    var go = function (e) {
      if (e) { e.preventDefault(); e.stopPropagation(); }
      if (act === "open") window.open(zFile(src), "_blank", "noopener");
      else zOpen(src, zSpec(act));
    };
    // Vidéo avec ses commandes : le clic sur les commandes reste au lecteur.
    src.addEventListener("click", function (e) {
      if (media.tagName === "VIDEO" && media.controls) {
        var r = media.getBoundingClientRect();
        if (e.clientY > r.bottom - 48) return;
      }
      go(e);
    });
    src.addEventListener("keydown", function (e) {
      if ((e.key === "Enter" || e.key === " ") && (e.target === src || e.target === focus)) go(e);
    });
  }
  // Action appliquée (`on`) ou défaite (`src` : déclencheur).
  function run(a, el, on, key, src) {
    // Bascule : inversée à chaque appel (survol : à l'entrée puis à la sortie).
    if (a === "toggle") show(el, !shown(el));
    else if (a === "show") show(el, on);
    else if (a === "hide") show(el, !on);
    else if (a === "play") {
      // Bandeau défilant (« Défilement ») : arrêté ou relancé.
      var t = el.__rvTrack;
      if (t) {
        t.stopped = on ? !t.stopped : true;
        t.anims.forEach(function (x) { if (t.stopped) x.pause(); else x.play(); });
        el.classList.toggle("is-paused", t.stopped);
        return;
      }
      // Onglets : vidéo du panneau affiché arrêtée ou relancée (vidéo de fond d'un en-tête).
      if (el.hasAttribute("data-revel-tabs")) {
        var stop = !el.classList.contains("is-paused");
        el.classList.toggle("is-paused", stop);
        var vids = el.querySelectorAll("[data-revel-panel] video");
        for (var q = 0; q < vids.length; q++) {
          if (stop) vids[q].pause();
          else if (!vids[q].closest(".rv-hide")) { var pr = vids[q].play(); if (pr && pr.catch) pr.catch(function () {}); }
        }
        return;
      }
      // Média au survol (vidéo de fond pilotée par une liste) : arrêté ou relancé ; un autre
      // élément survolé pendant l'arrêt reste arrêté.
      var hms = el.hasAttribute("data-revel-hover-media") ? [el] : el.querySelectorAll("[data-revel-hover-media]");
      if (hms.length) {
        var halt = !el.classList.contains("is-paused");
        el.classList.toggle("is-paused", halt);
        for (var h = 0; h < hms.length; h++) {
          hms[h].__rvPaused = halt;
          if (hms[h].tagName !== "VIDEO") continue;
          if (halt) hms[h].pause();
          else if (hms[h].__rvLoad) hms[h].__rvLoad();
        }
        return;
      }
      var v = el.tagName === "VIDEO" ? el : el.querySelector("video");
      if (v) { if (on && v.paused) v.play(); else if (!on || !v.paused) v.pause(); }
    } else if (a.indexOf("random:") === 0) {
      // Un enfant au hasard (autre que l'actuel), affiché seul après le délai.
      var kids = Array.prototype.slice.call(el.children);
      if (!kids.length) return;
      var cur = kids.findIndex(function (k) { return !k.hidden && !k.classList.contains("rv-hide"); });
      var next = cur;
      while (kids.length > 1 && next === cur) next = Math.floor(Math.random() * kids.length);
      var reveal = function () {
        kids.forEach(function (k, i) { k.hidden = i !== next; k.classList.toggle("is-active", i === next); });
      };
      var wait = still ? 0 : parseInt(a.slice(7), 10) || 0;
      if (wait) setTimeout(reveal, wait); else reveal();
    } else if (a.indexOf("spin:") === 0) {
      // Rotation ajoutée, plus un quart de tour au hasard (variable --turn et transformation).
      el.__rvTurn = (el.__rvTurn || 0) + (parseInt(a.slice(5), 10) || 0) + Math.floor(Math.random() * 4) * 90;
      el.style.setProperty("--turn", el.__rvTurn + "deg");
    } else if (a.indexOf("sound:") === 0) {
      if (on) playSound(a.slice(6));
    } else if (a.indexOf("music:") === 0) {
      if (on) playMusic(a.slice(6));
    } else if (a === "dismiss") {
      if (on) { el.classList.add("rv-hide"); store.set("rv-dismiss:" + key, "1"); }
    } else if (a.indexOf("overlay") === 0) {
      // Ouverte par l'arrivée à l'écran, au chargement, au défilement ; fermée par l'utilisateur.
      if (on) ovOpen(el, src || el, ovSpec(a), false);
    } else if (a === "close") {
      if (on) { var ov = el.closest(".rv-ov-open") || ovTop(); if (ov) ovClose(ov); }
    } else if (a === "more") {
      // Suite d'une liste à affichage progressif (script de `data-revel-more`).
      el.dispatchEvent(new CustomEvent("rv-more"));
    } else if (a.indexOf("class:") === 0) {
      el.classList.toggle(a.slice(6), on);
    }
  }
  function bind(src, rule) {
    var p = rule.split(/\s+/);
    if (p.length !== 3) return;
    var trig = p[0], act = p[1], key = p[2];
    var each = function (on) { targets(src, key).forEach(function (t) { run(act, t, on, key, src); }); };
    // Média agrandi ou ouvert au clic (D-222) : l'élément lui-même.
    if (trig === "click" && key === "self" && (act === "open" || act === "zoom" || act.indexOf("zoom:") === 0)) {
      zBind(src, act);
      return;
    }
    if (act.indexOf("overlay") === 0) {
      // Surimpression : cachée d'avance ; à l'appui, ouverte ou refermée ; au survol, ouverte
      // tant que le pointeur est sur le déclencheur ou sur elle.
      var spec = ovSpec(act);
      targets(src, key).forEach(ovPrep);
      src.setAttribute("aria-haspopup", spec.next ? "true" : "dialog");
      src.setAttribute("aria-expanded", "false");
      if (trig === "click") {
        src.addEventListener("click", function (e) {
          if (src.tagName === "A" && (src.getAttribute("href") || "#").charAt(0) === "#") e.preventDefault();
          targets(src, key).forEach(function (t) {
            if (t.__rvOv && t.__rvOv.open) ovClose(t); else ovOpen(t, src, spec, true);
          });
        });
        return;
      }
      if (trig === "hover") {
        var timer = 0;
        var enter = function () { clearTimeout(timer); targets(src, key).forEach(function (t) { ovOpen(t, src, spec, false); }); };
        var leave = function () {
          clearTimeout(timer);
          timer = setTimeout(function () { targets(src, key).forEach(ovClose); }, 150);
        };
        src.addEventListener("mouseenter", enter);
        src.addEventListener("mouseleave", leave);
        src.addEventListener("focusin", enter);
        targets(src, key).forEach(function (t) {
          t.addEventListener("mouseenter", function () { clearTimeout(timer); });
          t.addEventListener("mouseleave", leave);
        });
        return;
      }
    }
    if (act === "dismiss" && store.get("rv-dismiss:" + key)) {
      targets(src, key).forEach(function (t) { t.classList.add("rv-hide"); });
    }
    if (act === "more") {
      // La liste avance au bouton (plus au défilement) ; bouton masqué quand tout est montré.
      var rest = function () {
        var ts = targets(src, key), n = 0;
        ts.forEach(function (t) { n += t.__rvMoreRest === undefined ? 1 : t.__rvMoreRest; });
        src.hidden = ts.length > 0 && n === 0;
        // Nombre d'éléments encore cachés écrit dans le bouton (« +4 », D-172).
        var left = src.querySelectorAll("[data-revel-rest]");
        for (var r = 0; r < left.length; r++) left[r].textContent = String(n);
      };
      targets(src, key).forEach(function (t) {
        t.setAttribute("data-rv-more-manual", "");
        t.addEventListener("rv-more-rest", rest);
      });
      rest();
      src.addEventListener("click", function (e) {
        if (src.tagName === "A" && (src.getAttribute("href") || "#") === "#") e.preventDefault();
        each(true);
      });
      return;
    }
    if (act.indexOf("share:") === 0) {
      // Page partagée (D-172) : fenêtre du réseau, feuille de partage du téléphone (`native`,
      // sinon lien copié).
      var net = act.slice(6);
      src.addEventListener("click", function (e) {
        e.preventDefault();
        var url = location.href.split("#")[0], title = document.title, u = encodeURIComponent(url), t = encodeURIComponent(title);
        if (net === "native") {
          if (navigator.share) { navigator.share({ title: title, url: url }).catch(function () {}); return; }
          if (navigator.clipboard && navigator.clipboard.writeText) navigator.clipboard.writeText(url).then(function () {
            targets(src, key).forEach(function (x) {
              x.classList.add("is-copied");
              clearTimeout(x.__rvCopied);
              x.__rvCopied = setTimeout(function () { x.classList.remove("is-copied"); }, 2000);
            });
          }, function () {});
          return;
        }
        var to = {
          linkedin: "https://www.linkedin.com/sharing/share-offsite/?url=" + u,
          x: "https://x.com/intent/post?url=" + u + "&text=" + t,
          facebook: "https://www.facebook.com/sharer/sharer.php?u=" + u,
          whatsapp: "https://wa.me/?text=" + encodeURIComponent(title + " " + url),
          email: "mailto:?subject=" + t + "&body=" + u
        }[net];
        if (!to) return;
        if (net === "email") { location.href = to; return; }
        window.open(to, "_blank", "noopener,width=640,height=640");
      });
      return;
    }
    if (act === "copy") {
      // Adresse de la page copiée ; classe `is-copied` deux secondes sur l'élément visé.
      src.addEventListener(trig === "hover" ? "mouseenter" : "click", function (e) {
        if (src.tagName === "A" && (src.getAttribute("href") || "#") === "#") e.preventDefault();
        // Texte une fois copié (D-217) : `data-revel-copied`, pendant `data-revel-copied-for`
        // secondes (2 par défaut).
        var copied = src.getAttribute("data-revel-copied");
        var keep = (parseFloat(src.getAttribute("data-revel-copied-for")) || 2) * 1000;
        var done = function () {
          targets(src, key).forEach(function (t) {
            t.classList.add("is-copied");
            clearTimeout(t.__rvCopied);
            t.__rvCopied = setTimeout(function () { t.classList.remove("is-copied"); }, keep);
          });
          if (copied) {
            swapText(src, copied);
            clearTimeout(src.__rvCopiedText);
            src.__rvCopiedText = setTimeout(function () { swapText(src, null); }, keep);
          }
        };
        var url = location.href.split("#")[0];
        if (navigator.clipboard && navigator.clipboard.writeText) navigator.clipboard.writeText(url).then(done, function () {});
        else {
          var ta = document.createElement("textarea");
          ta.value = url; ta.setAttribute("readonly", ""); ta.style.position = "fixed"; ta.style.opacity = "0";
          document.body.appendChild(ta); ta.select();
          try { document.execCommand("copy"); done(); } catch (_) { /* copie refusée */ }
          ta.remove();
        }
      });
      return;
    }
    if (trig === "click") {
      var state = false;
      // « Lire ou mettre en pause » un média au survol, avec la préférence « réduire les
      // animations » : en pause dès le chargement (le bouton propose de lire).
      if (act === "play" && still) {
        targets(src, key).forEach(function (t) {
          var hm = t.hasAttribute("data-revel-hover-media") ? [t] : t.querySelectorAll("[data-revel-hover-media]");
          if (!hm.length) return;
          t.classList.add("is-paused");
          for (var h = 0; h < hm.length; h++) hm[h].__rvPaused = true;
          state = true;
          src.setAttribute("aria-pressed", "true");
        });
      }
      var hasClass = function () {
        var ts = targets(src, key);
        return ts.length > 0 && ts[0].classList.contains(act.slice(6));
      };
      src.addEventListener("click", function (e) {
        if (src.tagName === "A" && (src.getAttribute("href") || "#") === "#") e.preventDefault();
        // Classe : ajoutée puis retirée à l'appui suivant (d'après l'élément visé : plusieurs
        // boutons, « ouvrir » et « fermer », pilotent le même panneau) ; autres actions : à
        // chaque appui.
        state = act.indexOf("class:") === 0 ? !hasClass() : !state;
        each(act.indexOf("class:") === 0 ? state : true);
        if (act === "toggle" || act.indexOf("class:") === 0) src.setAttribute("aria-expanded", String(state));
        if (act === "play") src.setAttribute("aria-pressed", String(state));
      });
      // Menu ouvert à l'appui : refermé par Échap, le focus revient au bouton.
      if (act === "toggle" || act.indexOf("class:") === 0) {
        document.addEventListener("keydown", function (e) {
          if (e.key !== "Escape" || !(act.indexOf("class:") === 0 ? hasClass() : state)) return;
          state = false;
          if (act === "toggle") targets(src, key).forEach(function (t) { run("hide", t, true, key); });
          else each(false);
          src.setAttribute("aria-expanded", "false");
          if (src.focus) src.focus();
        });
      }
    } else if (trig === "hover") {
      src.addEventListener("mouseenter", function () { each(true); });
      src.addEventListener("mouseleave", function () { each(false); });
    } else if (trig.indexOf("scroll:") === 0) {
      var px = parseInt(trig.slice(7), 10) || 0, cur = null;
      var check = function () {
        var on = (window.scrollY || window.pageYOffset) > px;
        if (on !== cur) { cur = on; each(on); }
      };
      window.addEventListener("scroll", check, { passive: true });
      check();
    } else if (trig === "view") {
      if ("IntersectionObserver" in window) {
        new IntersectionObserver(function (es) { es.forEach(function (e) { each(e.isIntersecting); }); }, { threshold: 0.2 }).observe(src);
      } else each(true);
    } else if (trig === "load") {
      each(true);
    }
  }
  // Onglets (`data-revel-tabs`, réglage `hover` : au survol et au focus, sinon à l'appui) : un
  // bouton ou lien `data-revel-tab` par panneau `data-revel-panel` ; flèches du clavier entre les
  // boutons ; les vidéos du panneau affiché sont lancées, les autres arrêtées.
  var still = window.matchMedia && window.matchMedia("(prefers-reduced-motion: reduce)").matches;
  function tabs(box) {
    var opts = String(box.getAttribute("data-revel-tabs") || "").split(/\s+/);
    var hover = opts.indexOf("hover") >= 0;
    // `keys` : flèches et W/A/S/D n'importe où dans la page ; `sound=<adresse>` : son à chaque
    // changement.
    var keys = opts.indexOf("keys") >= 0;
    var sound = "";
    opts.forEach(function (o) { if (o.indexOf("sound=") === 0) sound = o.slice(6); });
    var btns = box.querySelectorAll("[data-revel-tab]");
    var panels = box.querySelectorAll("[data-revel-panel]");
    // Plusieurs séries de panneaux (texte, numéro…) : chacune suit les onglets dans l'ordre.
    var nb = btns.length || 1;
    var cur = -1;
    var pick = function (i) {
      if (i === cur) return;
      if (cur >= 0 && sound) playSound(sound);
      cur = i;
      for (var j = 0; j < btns.length; j++) {
        btns[j].classList.toggle("is-active", j === i);
        if (btns[j].tagName !== "A") btns[j].setAttribute("aria-selected", String(j === i));
      }
      for (var k = 0; k < panels.length; k++) {
        var off = k % nb !== i;
        panels[k].classList.toggle("rv-hide", off);
        // Panneaux masqués d'avance (`hidden`, sans attendre le script) : affichés à leur tour.
        if (panels[k].hasAttribute("hidden") || off) panels[k].hidden = off;
        var vs = panels[k].tagName === "VIDEO" ? [panels[k]] : panels[k].querySelectorAll("video");
        for (var v = 0; v < vs.length; v++) {
          if (!off && vs[v].hasAttribute("autoplay") && !still && !box.classList.contains("is-paused")) {
            var p = vs[v].play();
            if (p && p.catch) p.catch(function () {});
          } else if (off) {
            vs[v].pause();
          }
        }
      }
    };
    for (var i = 0; i < btns.length; i++) {
      (function (n) {
        var b = btns[n];
        if (b.tagName !== "A") b.setAttribute("role", "tab");
        b.addEventListener("click", function () { pick(n); });
        if (hover) {
          b.addEventListener("mouseenter", function () { pick(n); });
          b.addEventListener("focus", function () { pick(n); });
        }
        b.addEventListener("keydown", function (e) {
          var d = e.key === "ArrowRight" || e.key === "ArrowDown" ? 1 : e.key === "ArrowLeft" || e.key === "ArrowUp" ? -1 : 0;
          if (!d || b.tagName === "A") return;
          e.preventDefault();
          var m = (n + d + btns.length) % btns.length;
          btns[m].focus();
          pick(m);
        });
      })(i);
    }
    if (keys && btns.length) {
      document.addEventListener("keydown", function (e) {
        var t = e.target, tag = t && t.tagName;
        if (e.altKey || e.ctrlKey || e.metaKey || tag === "INPUT" || tag === "TEXTAREA" || tag === "SELECT" || (t && t.isContentEditable)) return;
        if (!box.offsetParent && getComputedStyle(box).position !== "fixed") return;
        var k = e.key.length === 1 ? e.key.toLowerCase() : e.key;
        var d = k === "ArrowDown" || k === "ArrowRight" || k === "s" || k === "d" ? 1
          : k === "ArrowUp" || k === "ArrowLeft" || k === "w" || k === "a" ? -1 : 0;
        if (!d) return;
        e.preventDefault();
        pick((Math.max(cur, 0) + d + btns.length) % btns.length);
      });
    }
    // `start=<n>` : onglet ouvert au départ (le premier par défaut).
    var start = 0;
    opts.forEach(function (o) { if (o.indexOf("start=") === 0) start = Math.max(0, Math.min(btns.length - 1, (parseInt(o.slice(6), 10) || 1) - 1)); });
    for (var a = 0; a < btns.length; a++) if (btns[a].classList.contains("is-active")) { start = a; break; }
    if (btns.length) pick(start);
  }
  // Média au survol (`data-revel-hover-media="<nom>"`, sur une vidéo ou une image) : montre le
  // média de l'élément survolé ou atteint au clavier parmi ceux `data-revel-media-for="<nom>"`
  // (adresse `data-revel-media`, image d'attente `data-revel-media-poster`), le premier au
  // chargement ; classe `is-active` sur l'élément montré, `is-ready` sur le média une fois lancé
  // (vidéo) ou chargé (image). Vidéo lancée seulement si elle a la lecture automatique, sans
  // préférence « réduire les animations » ; rien n'est chargé d'avance avec cette préférence.
  function hoverMedia(disp) {
    var name = disp.getAttribute("data-revel-hover-media");
    if (!name) return;
    var items = Array.prototype.filter.call(document.querySelectorAll("[data-revel-media-for]"), function (x) {
      return x.getAttribute("data-revel-media-for") === name;
    });
    if (!items.length) return;
    var isVideo = disp.tagName === "VIDEO";
    // Lecture automatique gérée ici (une vidéo arrêtée ne repart pas à chaque changement).
    var auto = isVideo && disp.hasAttribute("autoplay");
    if (auto) { disp.autoplay = false; disp.removeAttribute("autoplay"); }
    disp.addEventListener(isVideo ? "playing" : "load", function () { disp.classList.add("is-ready"); });
    var cur = -1;
    var run = function () {
      if (!auto || still || disp.__rvPaused) return;
      var p = disp.play();
      if (p && p.catch) p.catch(function () {});
    };
    var load = function (start) {
      var it = items[cur];
      var src = it ? (it.getAttribute("data-revel-media") || "").trim() : "";
      if (!src) return;
      if (start && isVideo && still) return;
      if (disp.getAttribute("src") === src) { if (isVideo && disp.paused) run(); return; }
      var poster = (it.getAttribute("data-revel-media-poster") || "").trim();
      disp.classList.remove("is-ready");
      if (isVideo) {
        if (poster) disp.setAttribute("poster", poster);
        disp.setAttribute("src", src);
        run();
      } else {
        disp.removeAttribute("srcset");
        disp.setAttribute("src", src);
      }
    };
    // Relancée par le bouton « Lire ou mettre en pause », même avec « réduire les animations ».
    disp.__rvLoad = function () {
      load(false);
      if (isVideo && disp.getAttribute("src")) { var p = disp.play(); if (p && p.catch) p.catch(function () {}); }
    };
    var show = function (i, start) {
      if (i === cur) return;
      cur = i;
      for (var j = 0; j < items.length; j++) items[j].classList.toggle("is-active", j === i);
      load(start);
    };
    items.forEach(function (it, i) {
      it.addEventListener("mouseenter", function () { show(i, false); });
      it.addEventListener("focusin", function () { show(i, false); });
    });
    var first = 0;
    for (var a = 0; a < items.length; a++) if (items[a].classList.contains("is-active")) { first = a; break; }
    show(first, true);
  }
  // Carrousel et diaporama (`data-revel-slider`) : piste `data-revel-track` défilante (accroche
  // par diapositive), boutons `data-revel-prev` / `data-revel-next`, compteur `data-revel-count`,
  // points `data-revel-dots` (créés ici) ; réglages `autoplay=<s>`, `loop`, `fade[=<s>]` (fondu
  // enchaîné) et `hold=off` (lecture non suspendue sous le pointeur).
  function slider(box) {
    var track = box.querySelector("[data-revel-track]");
    if (!track) return;
    var opts = {};
    String(box.getAttribute("data-revel-slider") || "").split(/\s+/).forEach(function (p) {
      if (!p) return;
      var i = p.indexOf("=");
      opts[i < 0 ? p : p.slice(0, i)] = i < 0 ? true : p.slice(i + 1);
    });
    // Mosaïque (D-174) : toutes les images en grille ; au-delà de `more` (6 par défaut), la
    // dernière case montrée devient « +N », qui affiche la suite.
    if (box.getAttribute("data-revel-layout") === "mosaic") {
      var cells = Array.prototype.slice.call(track.children);
      var max = parseInt(opts.more, 10) || 6;
      track.style.overflow = "visible";
      if (cells.length > max) {
        var rest = cells.slice(max - 1);
        rest.forEach(function (c) { c.__rvDisplay = c.style.display; c.style.display = "none"; });
        var more = document.createElement("button");
        more.type = "button";
        more.className = "rv-more-tile";
        more.textContent = "+" + rest.length;
        more.setAttribute("aria-label", "+" + rest.length);
        more.addEventListener("click", function () {
          rest.forEach(function (c) { c.style.display = c.__rvDisplay || ""; });
          more.remove();
        });
        track.appendChild(more);
      }
      return;
    }
    // Diapositive sans boîte (`<picture>` d'une image responsive, `display:contents`) : sa
    // position est celle de l'image qu'elle contient (D-173).
    var boxOf = function (el) {
      return getComputedStyle(el).display === "contents" ? (el.querySelector("img,video") || el.firstElementChild || el) : el;
    };
    var slides = function () {
      // Piste remplacée sous le script (canevas de l'éditeur après le choix des images) : la
      // nouvelle est reprise, sinon le compteur annonce « 1 / 0 » (audit P6).
      if (!box.contains(track)) {
        var fresh = box.querySelector("[data-revel-track]");
        if (fresh) track = fresh;
      }
      return Array.prototype.map.call(track.children, boxOf);
    };
    var reduce = window.matchMedia && matchMedia("(prefers-reduced-motion: reduce)").matches;
    // Fondu enchaîné (`fade`) : diapositives superposées, la courante seule visible ; pas de
    // défilement de la piste ni de glisser.
    var fade = opts.fade !== undefined, at = 0;
    if (fade) {
      track.style.display = "grid";
      track.style.overflow = "hidden";
      Array.prototype.forEach.call(track.children, function (c, k) {
        c.style.gridArea = "1 / 1";
        c.style.transition = reduce ? "none" : "opacity " + (Number(opts.fade) || 1.2) + "s ease";
        c.style.opacity = k ? "0" : "1";
        if (k) c.setAttribute("aria-hidden", "true");
      });
      opts.drag = "off";
    }
    var current = function () {
      if (fade) return at;
      var s = slides(), left = track.scrollLeft, best = 0, d = Infinity;
      for (var i = 0; i < s.length; i++) {
        var x = Math.abs(s[i].offsetLeft - s[0].offsetLeft - left);
        if (x < d) { d = x; best = i; }
      }
      // Fin de piste atteinte : dernière diapositive (pas tant que la piste n'a pas de taille :
      // élément encore caché par son animation d'apparition).
      if (track.clientWidth > 0 && track.scrollWidth > track.clientWidth + 2 && left + track.clientWidth >= track.scrollWidth - 2) best = s.length - 1;
      return best;
    };
    var go = function (i) {
      var s = slides();
      if (!s.length) return;
      if (opts.loop !== undefined) i = (i + s.length) % s.length;
      i = Math.max(0, Math.min(s.length - 1, i));
      if (fade) {
        at = i;
        Array.prototype.forEach.call(track.children, function (c, k) {
          c.style.opacity = k === i ? "1" : "0";
          if (k === i) c.removeAttribute("aria-hidden"); else c.setAttribute("aria-hidden", "true");
        });
        update();
        return;
      }
      track.scrollTo({ left: s[i].offsetLeft - s[0].offsetLeft, behavior: reduce ? "auto" : "smooth" });
    };
    var count = box.querySelector("[data-revel-count]");
    var dots = box.querySelector("[data-revel-dots]");
    var prev = box.querySelector("[data-revel-prev]");
    var next = box.querySelector("[data-revel-next]");
    if (dots) {
      dots.innerHTML = "";
      slides().forEach(function (_, i) {
        var b = document.createElement("button");
        b.type = "button";
        b.setAttribute("aria-label", String(i + 1));
        b.addEventListener("click", function () { go(i); });
        dots.appendChild(b);
      });
    }
    var update = function () {
      var i = current(), n = slides().length;
      if (count) count.textContent = (i + 1) + " / " + n;
      if (dots) Array.prototype.forEach.call(dots.children, function (b, j) {
        b.classList.toggle("is-active", j === i);
        b.setAttribute("aria-current", String(j === i));
      });
      if (opts.loop === undefined) {
        if (prev) prev.disabled = i === 0;
        if (next) next.disabled = i === n - 1;
      }
    };
    // Glisser à la souris (D-173) : la piste suit le pointeur, puis s'arrête sur la diapositive
    // la plus proche (la suivante ou la précédente après un geste court) ; le clic qui termine un
    // glisser n'ouvre pas de lien. Au doigt, le défilement du navigateur fait déjà ce travail.
    var drag = null;
    track.addEventListener("dragstart", function (e) { e.preventDefault(); });
    track.addEventListener("pointerdown", function (e) {
      if (opts.drag === "off" || e.pointerType !== "mouse" || e.button !== 0 || track.scrollWidth <= track.clientWidth + 1) return;
      drag = { x: e.clientX, left: track.scrollLeft, from: current(), moved: false };
    });
    window.addEventListener("pointermove", function (e) {
      if (!drag) return;
      var dx = e.clientX - drag.x;
      if (!drag.moved && Math.abs(dx) < 5) return;
      if (!drag.moved) {
        drag.moved = true;
        track.style.scrollSnapType = "none";
        track.style.cursor = "grabbing";
        track.style.userSelect = "none";
      }
      track.scrollLeft = drag.left - dx;
    });
    var drop = function (e) {
      if (!drag) return;
      var d = drag;
      drag = null;
      if (!d.moved) return;
      var dx = e.clientX - d.x, to = current();
      if (to === d.from && Math.abs(dx) > 40) to = d.from + (dx < 0 ? 1 : -1);
      track.style.cursor = "";
      track.style.userSelect = "";
      go(to);
      setTimeout(function () { track.style.scrollSnapType = ""; }, reduce ? 0 : 450);
      var stop = function (c) { c.preventDefault(); c.stopPropagation(); };
      track.addEventListener("click", stop, { capture: true, once: true });
      setTimeout(function () { track.removeEventListener("click", stop, true); }, 50);
    };
    window.addEventListener("pointerup", drop);
    window.addEventListener("pointercancel", drop);
    if (opts.drag !== "off" && track.scrollWidth > track.clientWidth + 1) track.style.cursor = "grab";
    if (prev) prev.addEventListener("click", function () { go(current() - 1); });
    if (next) next.addEventListener("click", function () { go(current() + 1); });
    track.addEventListener("scroll", update, { passive: true });
    track.addEventListener("keydown", function (e) {
      if (e.key === "ArrowRight") { e.preventDefault(); go(current() + 1); }
      if (e.key === "ArrowLeft") { e.preventDefault(); go(current() - 1); }
    });
    if (!track.hasAttribute("tabindex")) track.setAttribute("tabindex", "0");
    update();
    // Taille de la piste changée (apparition, fenêtre redimensionnée) : compteur et flèches relus.
    if (window.ResizeObserver) new ResizeObserver(function () {
      update();
      if (opts.drag !== "off") track.style.cursor = track.scrollWidth > track.clientWidth + 1 ? "grab" : "";
    }).observe(track);
    var secs = Number(opts.autoplay) || 0;
    if (secs > 0 && !reduce) {
      var held = false;
      // `hold=off` : la lecture continue sous le pointeur (fond de page, Hero).
      if (opts.hold !== "off") {
        box.addEventListener("pointerenter", function () { held = true; });
        box.addEventListener("pointerleave", function () { held = false; });
      }
      box.addEventListener("focusin", function () { held = true; });
      box.addEventListener("focusout", function () { held = false; });
      setInterval(function () {
        if (held || document.hidden) return;
        var i = current(), n = slides().length;
        go(i >= n - 1 ? 0 : i + 1);
      }, secs * 1000);
    }
  }
  // Lecteur vidéo (`data-revel-video="<adresse>"`) : l'appui sur `data-revel-play` (couverture)
  // met la vidéo à sa place, lancée : YouTube (sans cookies), Vimeo (sans suivi) ou fichier.
  function player(url, label) {
    // Fichier vidéo (lien direct, « progressive_redirect » de Vimeo) : lu tel quel.
    var file = /\.(mp4|webm|ogv|ogg|mov|m4v)(\?|#|$)/i.test(url) || url.indexOf("progressive_redirect") >= 0;
    var yt = file ? null : url.match(/(?:youtu\.be\/|youtube(?:-nocookie)?\.com\/(?:watch\?(?:.*&)?v=|embed\/|shorts\/|live\/))([\w-]{11})/);
    var vm = file ? null : url.match(/vimeo\.com\/(?:.*\/)?(\d+)/);
    var el;
    if (yt || vm) {
      el = document.createElement("iframe");
      el.src = yt
        ? "https://www.youtube-nocookie.com/embed/" + yt[1] + "?autoplay=1&rel=0"
        : "https://player.vimeo.com/video/" + vm[1] + "?autoplay=1&dnt=1";
      el.setAttribute("allow", "autoplay; fullscreen; picture-in-picture");
      el.setAttribute("allowfullscreen", "");
      el.title = label;
    } else {
      el = document.createElement("video");
      el.src = url;
      el.controls = true;
      el.autoplay = true;
      el.playsInline = true;
    }
    el.className = "rv-video";
    // Le lecteur remplit la place de la couverture (boîte positionnée : par-dessus).
    el.style.cssText = "display:block;width:100%;height:100%;border:0";
    return el;
  }
  // Allure du lecteur (D-230) : `data-revel-skin="minimal|cinema"`, réglages avancés
  // `data-revel-skin-opts` (`clé:valeur;…`, voir revel-model, player.rs). Fichier vidéo seulement :
  // YouTube et Vimeo gardent leur lecteur.
  function skinOf(box) {
    var name = (box.getAttribute("data-revel-skin") || "").trim();
    if (name !== "minimal" && name !== "cinema") return null;
    var c = name === "cinema";
    var o = { name: name, accent: "#ffffff", bar: c ? "#10101099" : "#00000000", icons: "#ffffff", solid: false,
      play: c ? "round" : "none", size: c ? 64 : 56, shape: c ? "pill" : "wide",
      show: { time: true, volume: true, fullscreen: true, speed: false }, hide: 2 };
    var ok = function (v) { return /^[#(),.%\w -]{1,64}$/.test(v); };
    (box.getAttribute("data-revel-skin-opts") || "").split(";").forEach(function (p) {
      var i = p.indexOf(":");
      if (i < 0) return;
      var k = p.slice(0, i).trim(), v = p.slice(i + 1).trim();
      if ((k === "accent" || k === "bar" || k === "icons") && ok(v)) o[k] = v;
      else if (k === "icon") o.solid = v === "solid";
      else if (k === "play") o.play = v === "square" || v === "none" ? v : "round";
      else if (k === "size" && isFinite(parseInt(v, 10))) o.size = Math.min(160, Math.max(24, parseInt(v, 10)));
      else if (k === "shape") o.shape = v === "square" || v === "wide" ? v : "pill";
      else if (k === "show") { var l = v.split(","); o.show = { time: l.indexOf("time") >= 0, volume: l.indexOf("volume") >= 0, fullscreen: l.indexOf("fullscreen") >= 0, speed: l.indexOf("speed") >= 0 }; }
      else if (k === "hide" && isFinite(parseFloat(v))) o.hide = Math.min(60, Math.max(0, parseFloat(v)));
    });
    return o;
  }
  var plIcons = {
    play: ["M7 4.5v15l12-7.5z", 1], pause: ["M7 5h3.5v14H7zM13.5 5H17v14h-3.5z", 1],
    vol: ["M4 9.5h3.5L12 5.5v13l-4.5-4H4zM15.5 9a4 4 0 0 1 0 6M18 6.5a7.5 7.5 0 0 1 0 11", 0],
    mute: ["M4 9.5h3.5L12 5.5v13l-4.5-4H4zM16 9.5l5 5M21 9.5l-5 5", 0],
    full: ["M4 9V4h5M15 4h5v5M20 15v5h-5M9 20H4v-5", 0],
    exit: ["M9 4v5H4M20 9h-5V4M15 20v-5h5M4 15h5v5", 0]
  };
  function plIcon(k, solid) {
    var d = plIcons[k], fill = d[1] && solid;
    return '<svg viewBox="0 0 24 24" width="20" height="20" aria-hidden="true" fill="' + (fill ? "currentColor" : "none")
      + '" stroke="currentColor" stroke-width="' + (fill ? "0" : "1.8") + '" stroke-linecap="round" stroke-linejoin="round"><path d="' + d[0] + '"/></svg>';
  }
  function plCss() {
    if (document.getElementById("rv-pl-css")) return;
    var s = document.createElement("style");
    s.id = "rv-pl-css";
    s.textContent = ".rv-pl{position:absolute;inset:0;color:var(--rv-pl-icons);font:13px/1 system-ui,-apple-system,'Segoe UI',sans-serif;user-select:none}"
      + ".rv-pl video{position:absolute;inset:0;display:block;width:100%;height:100%;object-fit:contain;background:#000}"
      + ".rv-pl-big{position:absolute;left:50%;top:50%;display:var(--rv-pl-play);place-items:center;width:var(--rv-pl-size);height:var(--rv-pl-size);margin:calc(var(--rv-pl-size) / -2) 0 0 calc(var(--rv-pl-size) / -2);padding:0;border:0;border-radius:var(--rv-pl-radius);background:var(--rv-pl-bar);color:var(--rv-pl-icons);-webkit-backdrop-filter:blur(10px);backdrop-filter:blur(10px);cursor:pointer;transition:opacity .2s}"
      + ".rv-pl-big svg{width:40%;height:40%}"
      + ".rv-pl.is-playing .rv-pl-big{opacity:0;pointer-events:none}"
      + ".rv-pl-bar{position:absolute;left:0;right:0;bottom:0;display:flex;align-items:center;gap:6px;padding:10px 12px;background:var(--rv-pl-bar);transition:opacity .25s}"
      + ".rv-pl--wide .rv-pl-bar{background:linear-gradient(transparent,rgba(0,0,0,.55));padding-bottom:12px}"
      + ".rv-pl--pill .rv-pl-bar{left:16px;right:16px;bottom:16px;border-radius:999px;-webkit-backdrop-filter:blur(12px);backdrop-filter:blur(12px)}"
      + ".rv-pl--square .rv-pl-bar{left:16px;right:16px;bottom:16px;border-radius:8px;-webkit-backdrop-filter:blur(12px);backdrop-filter:blur(12px)}"
      + ".rv-pl.is-idle .rv-pl-bar,.rv-pl.is-idle .rv-pl-line{opacity:0;pointer-events:none}.rv-pl.is-idle{cursor:none}"
      + ".rv-pl-btn{display:grid;place-items:center;width:32px;height:32px;padding:0;border:0;border-radius:50%;background:none;color:inherit;cursor:pointer}"
      + ".rv-pl-btn:hover{background:color-mix(in srgb,currentColor 16%,transparent)}"
      + ".rv-pl-btn:focus-visible,.rv-pl-big:focus-visible,.rv-pl-seek:focus-visible{outline:2px solid var(--rv-pl-accent);outline-offset:2px}"
      + ".rv-pl-speed{width:auto;min-width:32px;padding:0 6px;border-radius:16px;font-weight:600;font-variant-numeric:tabular-nums}"
      + ".rv-pl-time{padding:0 4px;font-variant-numeric:tabular-nums;white-space:nowrap}"
      + ".rv-pl-gap{flex:1}"
      + ".rv-pl-seek{flex:1;min-width:40px;height:16px;margin:0 6px;-webkit-appearance:none;appearance:none;background:transparent;cursor:pointer}"
      + ".rv-pl-seek::-webkit-slider-runnable-track{height:3px;border-radius:2px;background:linear-gradient(var(--rv-pl-accent),var(--rv-pl-accent)) 0/var(--rv-pl-p,0%) 100% no-repeat,color-mix(in srgb,var(--rv-pl-icons) 30%,transparent)}"
      + ".rv-pl-seek::-moz-range-track{height:3px;border-radius:2px;background:color-mix(in srgb,var(--rv-pl-icons) 30%,transparent)}"
      + ".rv-pl-seek::-moz-range-progress{height:3px;border-radius:2px;background:var(--rv-pl-accent)}"
      + ".rv-pl-seek::-webkit-slider-thumb{-webkit-appearance:none;width:12px;height:12px;margin-top:-4.5px;border:0;border-radius:50%;background:var(--rv-pl-accent)}"
      + ".rv-pl-seek::-moz-range-thumb{width:12px;height:12px;border:0;border-radius:50%;background:var(--rv-pl-accent)}"
      + ".rv-pl-line{position:absolute;left:0;right:0;bottom:0;height:3px;background:color-mix(in srgb,var(--rv-pl-icons) 25%,transparent);cursor:pointer;transition:opacity .25s}"
      + ".rv-pl-line span{display:block;height:100%;width:0;background:var(--rv-pl-accent)}"
      + ".rv-pl--wide .rv-pl-bar{bottom:3px}"
      + "@media (prefers-reduced-motion:reduce){.rv-pl-big,.rv-pl-bar,.rv-pl-line{transition:none}}";
    document.head.appendChild(s);
  }
  function plTime(t) {
    if (!isFinite(t)) t = 0;
    t = Math.floor(t);
    var h = Math.floor(t / 3600), m = Math.floor(t / 60) % 60, sec = ("0" + (t % 60)).slice(-2);
    return h ? h + ":" + ("0" + m).slice(-2) + ":" + sec : m + ":" + sec;
  }
  // Lecteur aux commandes de Revel : vidéo sans commandes du navigateur, bouton central, barre
  // (lecture, avancement, temps, son, vitesse, plein écran), cachée après quelques secondes sans
  // mouvement ; clavier : Espace ou K, flèches (±5 s), M (son), F (plein écran).
  function skinned(box, url, label, o) {
    plCss();
    var fr = (document.documentElement.lang || "").toLowerCase().indexOf("fr") === 0;
    var t = function (en, f) { return fr ? f : en; };
    var root = document.createElement("div");
    root.className = "rv-pl rv-pl--" + o.name + " rv-pl--" + o.shape;
    root.setAttribute("tabindex", "-1");
    root.setAttribute("role", "group");
    root.setAttribute("aria-label", label);
    var v = document.createElement("video");
    v.src = url;
    v.playsInline = true;
    v.preload = "metadata";
    v.className = "rv-video";
    root.appendChild(v);
    var btn = function (cls, k, aria) {
      var b = document.createElement("button");
      b.type = "button";
      b.className = cls;
      b.setAttribute("aria-label", aria);
      if (k) b.innerHTML = plIcon(k, o.solid);
      return b;
    };
    var big = btn("rv-pl-big", "play", t("Play", "Lire"));
    root.appendChild(big);
    var bar = document.createElement("div");
    bar.className = "rv-pl-bar";
    var pp = btn("rv-pl-btn", "play", t("Play", "Lire"));
    bar.appendChild(pp);
    var seek = null, line = null, fill = null;
    if (o.name === "cinema") {
      seek = document.createElement("input");
      seek.type = "range";
      seek.className = "rv-pl-seek";
      seek.min = "0"; seek.max = "1000"; seek.step = "1"; seek.value = "0";
      seek.setAttribute("aria-label", t("Position", "Position"));
    }
    var time = null;
    if (o.show.time) { time = document.createElement("span"); time.className = "rv-pl-time"; }
    if (o.name === "cinema") { bar.appendChild(seek); if (time) bar.appendChild(time); }
    else { if (time) bar.appendChild(time); var gap = document.createElement("span"); gap.className = "rv-pl-gap"; bar.appendChild(gap); }
    var vol = o.show.volume ? btn("rv-pl-btn", "vol", t("Mute", "Couper le son")) : null;
    var speeds = [1, 1.25, 1.5, 2, 0.5], si = 0;
    var spd = o.show.speed ? btn("rv-pl-btn rv-pl-speed", null, t("Speed", "Vitesse")) : null;
    if (spd) spd.textContent = "1×";
    var full = o.show.fullscreen ? btn("rv-pl-btn", "full", t("Full screen", "Plein écran")) : null;
    [vol, spd, full].forEach(function (b) { if (b) bar.appendChild(b); });
    root.appendChild(bar);
    if (o.name === "minimal") {
      line = document.createElement("div");
      line.className = "rv-pl-line";
      fill = document.createElement("span");
      line.appendChild(fill);
      root.appendChild(line);
    }
    var vars = { "--rv-pl-accent": o.accent, "--rv-pl-bar": o.bar, "--rv-pl-icons": o.icons, "--rv-pl-size": o.size + "px",
      "--rv-pl-radius": o.play === "square" ? "14px" : "50%", "--rv-pl-play": o.play === "none" ? "none" : "grid" };
    for (var k in vars) root.style.setProperty(k, vars[k]);
    var toggle = function () { if (v.paused || v.ended) { var p = v.play(); if (p && p.catch) p.catch(function () {}); } else v.pause(); };
    var sync = function () {
      var playing = !v.paused && !v.ended;
      root.classList.toggle("is-playing", playing);
      pp.innerHTML = plIcon(playing ? "pause" : "play", o.solid);
      pp.setAttribute("aria-label", playing ? t("Pause", "Pause") : t("Play", "Lire"));
    };
    var progress = function () {
      var d = v.duration, f = d > 0 ? v.currentTime / d : 0;
      if (seek && !seek.__rvDrag) { seek.value = String(Math.round(f * 1000)); seek.style.setProperty("--rv-pl-p", f * 100 + "%"); }
      if (fill) fill.style.width = f * 100 + "%";
      if (time) time.textContent = o.name === "cinema" ? plTime(v.currentTime) + " / " + plTime(d) : plTime(v.currentTime);
    };
    var idle = null;
    var wake = function () {
      root.classList.remove("is-idle");
      clearTimeout(idle);
      if (o.hide > 0 && !v.paused) idle = setTimeout(function () { root.classList.add("is-idle"); }, o.hide * 1000);
    };
    v.addEventListener("play", function () { sync(); wake(); });
    v.addEventListener("pause", function () { sync(); wake(); });
    v.addEventListener("ended", sync);
    v.addEventListener("timeupdate", progress);
    v.addEventListener("loadedmetadata", progress);
    v.addEventListener("click", toggle);
    v.addEventListener("dblclick", function () { if (full) full.click(); });
    big.addEventListener("click", toggle);
    pp.addEventListener("click", toggle);
    if (seek) {
      seek.addEventListener("input", function () {
        seek.__rvDrag = true;
        var f = Number(seek.value) / 1000;
        seek.style.setProperty("--rv-pl-p", f * 100 + "%");
        if (v.duration > 0) v.currentTime = f * v.duration;
      });
      seek.addEventListener("change", function () { seek.__rvDrag = false; });
    }
    if (line) line.addEventListener("click", function (e) {
      var r = line.getBoundingClientRect();
      if (v.duration > 0 && r.width > 0) v.currentTime = Math.max(0, Math.min(1, (e.clientX - r.left) / r.width)) * v.duration;
    });
    if (vol) vol.addEventListener("click", function () {
      v.muted = !v.muted;
      vol.innerHTML = plIcon(v.muted ? "mute" : "vol", o.solid);
      vol.setAttribute("aria-label", v.muted ? t("Unmute", "Rétablir le son") : t("Mute", "Couper le son"));
    });
    if (spd) spd.addEventListener("click", function () {
      si = (si + 1) % speeds.length;
      v.playbackRate = speeds[si];
      spd.textContent = String(speeds[si]).replace(".", fr ? "," : ".") + "×";
    });
    if (full) {
      full.addEventListener("click", function () {
        var doc = document;
        if (doc.fullscreenElement === box || doc.webkitFullscreenElement === box) (doc.exitFullscreen || doc.webkitExitFullscreen).call(doc);
        else if (box.requestFullscreen) box.requestFullscreen();
        else if (box.webkitRequestFullscreen) box.webkitRequestFullscreen();
        else if (v.webkitEnterFullscreen) v.webkitEnterFullscreen();
      });
      var fsChange = function () {
        var on = (document.fullscreenElement || document.webkitFullscreenElement) === box;
        full.innerHTML = plIcon(on ? "exit" : "full", o.solid);
        full.setAttribute("aria-label", on ? t("Exit full screen", "Quitter le plein écran") : t("Full screen", "Plein écran"));
      };
      document.addEventListener("fullscreenchange", fsChange);
      document.addEventListener("webkitfullscreenchange", fsChange);
    }
    root.addEventListener("mousemove", wake);
    root.addEventListener("focusin", wake);
    root.addEventListener("keydown", function (e) {
      if (e.target === seek && (e.key === "ArrowLeft" || e.key === "ArrowRight")) return;
      var key = e.key.toLowerCase();
      if (key === " " || key === "k") { if (e.target.tagName === "BUTTON" && key === " ") return; e.preventDefault(); toggle(); }
      else if (key === "arrowleft" || key === "arrowright") { e.preventDefault(); v.currentTime = Math.max(0, v.currentTime + (key === "arrowleft" ? -5 : 5)); }
      else if (key === "m" && vol) { e.preventDefault(); vol.click(); }
      else if (key === "f" && full) { e.preventDefault(); full.click(); }
      wake();
    });
    sync();
    progress();
    return { root: root, video: v };
  }
  function video(box) {
    var btn = box.querySelector("[data-revel-play]");
    var url = (box.getAttribute("data-revel-video") || "").trim();
    if (!btn || !url) return;
    btn.addEventListener("click", function () {
      var o = skinOf(box);
      var file = /\.(mp4|webm|ogv|ogg|mov|m4v)(\?|#|$)/i.test(url) || url.indexOf("progressive_redirect") >= 0;
      if (o && file) {
        var sk = skinned(box, url, btn.getAttribute("aria-label") || "Video", o);
        if (getComputedStyle(box).position === "static") box.style.position = "relative";
        btn.parentNode.replaceChild(sk.root, btn);
        box.classList.add("is-playing");
        var p = sk.video.play();
        if (p && p.catch) p.catch(function () {});
        sk.root.focus({ preventScroll: true });
        return;
      }
      var el = player(url, btn.getAttribute("aria-label") || "Video");
      if (getComputedStyle(box).position !== "static") el.style.cssText += ";position:absolute;inset:0";
      btn.parentNode.replaceChild(el, btn);
      box.classList.add("is-playing");
      if (el.focus) el.focus();
    });
  }
  // Filtres de liste (`data-revel-filters="<paramètre>"`) : boutons `data-revel-filter="<valeur>"`
  // (vide : tout) ; éléments filtrés `data-revel-tags="a b"`, dans la liste marquée
  // `data-revel-filter-scope="<paramètre>"` (sinon toute la page) ; message
  // `data-revel-filter-empty` sans résultat ; valeur gardée dans l'adresse (`?<paramètre>=`) ;
  // bouton sans aucun élément correspondant masqué. `data-revel-filter-multi` : plusieurs valeurs
  // à la fois (un contenu qui porte l'une d'elles), séparées par des virgules dans l'adresse.
  function filters(group) {
    var param = (group.getAttribute("data-revel-filters") || "").trim();
    var multi = group.hasAttribute("data-revel-filter-multi");
    var buttons = group.querySelectorAll("[data-revel-filter]");
    var scope = null;
    if (param) {
      var scopes = document.querySelectorAll("[data-revel-filter-scope]");
      for (var s = 0; s < scopes.length && !scope; s++) if (scopes[s].getAttribute("data-revel-filter-scope") === param) scope = scopes[s];
    }
    var root = scope || document;
    var has = function (el, v) { return (" " + (el.getAttribute("data-revel-tags") || "") + " ").indexOf(" " + v + " ") >= 0; };
    var chosen = [];
    var apply = function (values, push) {
      chosen = values;
      var items = root.querySelectorAll("[data-revel-tags]");
      var visible = 0;
      for (var i = 0; i < items.length; i++) {
        var ok = !values.length;
        for (var k = 0; k < values.length && !ok; k++) ok = has(items[i], values[k]);
        items[i].classList.toggle("rv-hide", !ok);
        if (ok) visible++;
      }
      for (var b = 0; b < buttons.length; b++) {
        var v = buttons[b].getAttribute("data-revel-filter") || "";
        var on = v ? values.indexOf(v) >= 0 : !values.length;
        buttons[b].classList.toggle("is-active", on);
        buttons[b].setAttribute("aria-pressed", String(on));
      }
      var empty = document.querySelectorAll("[data-revel-filter-empty]");
      for (var e = 0; e < empty.length; e++) {
        empty[e].classList.toggle("rv-hide", visible > 0);
        empty[e].hidden = visible > 0;
      }
      if (push && param && window.URL && history.replaceState) {
        var url = new URL(location.href);
        if (values.length) url.searchParams.set(param, values.join(",")); else url.searchParams.delete(param);
        history.replaceState(null, "", url);
      }
    };
    for (var i = 0; i < buttons.length; i++) {
      (function (btn) {
        btn.addEventListener("click", function () {
          var v = btn.getAttribute("data-revel-filter") || "";
          if (!v) return apply([], true);
          if (!multi) return apply([v], true);
          var next = chosen.filter(function (x) { return x !== v; });
          if (next.length === chosen.length) next.push(v);
          apply(next, true);
        });
      })(buttons[i]);
    }
    // Bouton dont la valeur ne correspond à aucun élément de la liste : masqué.
    var all = root.querySelectorAll("[data-revel-tags]");
    for (var f = 0; f < buttons.length; f++) {
      var bv = buttons[f].getAttribute("data-revel-filter") || "";
      if (!bv) continue;
      var any = false;
      for (var j = 0; j < all.length && !any; j++) any = has(all[j], bv);
      if (!any) buttons[f].classList.add("rv-hide");
    }
    var empty0 = document.querySelectorAll("[data-revel-filter-empty]");
    for (var k = 0; k < empty0.length; k++) empty0[k].classList.add("rv-hide");
    var initial = param && window.URL ? new URL(location.href).searchParams.get(param) : null;
    if (initial) apply(initial.split(",").filter(Boolean).slice(0, multi ? 50 : 1), false);
    else apply([], false);
  }
  // Consentement (`data-revel-consent="G-…"`, identifiant Google Analytics 4 facultatif) : le
  // bandeau s'affiche tant que le visiteur n'a pas choisi ; `data-revel-consent-choice="accept"`
  // ou `"refuse"` ; `data-revel-consent-open` le rouvre. Mesure chargée après l'accord seulement.
  var KEY = "revel-consent";
  function analytics(id) {
    if (!id || window.__rvGa) return;
    window.__rvGa = true;
    var sc = document.createElement("script");
    sc.async = true;
    sc.src = "https://www.googletagmanager.com/gtag/js?id=" + encodeURIComponent(id);
    document.head.appendChild(sc);
    window.dataLayer = window.dataLayer || [];
    window.gtag = function () { window.dataLayer.push(arguments); };
    window.gtag("js", new Date());
    window.gtag("config", id, { anonymize_ip: true });
  }
  function consent(box) {
    var id = (box.getAttribute("data-revel-consent") || "").trim();
    var choice = store.get(KEY);
    if (choice === "accept") analytics(id);
    box.classList.toggle("rv-open", !choice);
    var btns = box.querySelectorAll("[data-revel-consent-choice]");
    for (var i = 0; i < btns.length; i++) {
      (function (b) {
        b.addEventListener("click", function () {
          var v = b.getAttribute("data-revel-consent-choice");
          store.set(KEY, v);
          box.classList.remove("rv-open");
          if (v === "accept") { analytics(id); return; }
          // Refus : cookies de mesure retirés (accord précédent).
          document.cookie.split(";").map(function (c) { return c.trim().split("=")[0]; })
            .filter(function (n) { return /^_ga/.test(n); })
            .forEach(function (n) {
              var host = location.hostname.replace(/^www\./, "");
              document.cookie = n + "=; Max-Age=0; path=/; domain=." + host;
              document.cookie = n + "=; Max-Age=0; path=/";
            });
          if (window.__rvGa) location.reload();
        });
      })(btns[i]);
    }
    var opens = document.querySelectorAll("[data-revel-consent-open]");
    for (var j = 0; j < opens.length; j++) {
      opens[j].addEventListener("click", function (e) {
        e.preventDefault();
        box.classList.add("rv-open");
        var f = box.querySelector("button, a");
        if (f) f.focus();
      });
    }
  }
  // Image révélée au survol (`data-revel-reveal="spot radius=140 soft=40"`, D-125) : la dernière
  // image de l'élément se montre au survol, en entier (`fade`), jusqu'au pointeur (`wipe`, un volet
  // qui le suit) ou autour de lui (`spot`, un halo de `radius` px aux bords adoucis de `soft` px).
  // Au toucher, le doigt la déplace de même.
  function reveal(box) {
    var imgs = box.querySelectorAll("img");
    var top = imgs[imgs.length - 1];
    if (!top || imgs.length < 2) return;
    var parts = (box.getAttribute("data-revel-reveal") || "fade").split(/\s+/);
    var mode = parts[0] || "fade", radius = 140, soft = 40;
    parts.forEach(function (p) {
      if (p.indexOf("radius=") === 0) radius = parseFloat(p.slice(7)) || radius;
      if (p.indexOf("soft=") === 0) soft = Math.max(0, parseFloat(p.slice(5)) || 0);
    });
    var on = false;
    var set = function (x, y) {
      if (mode === "fade") {
        top.style.opacity = on ? "1" : "0";
      } else if (mode === "wipe") {
        top.style.transition = "none";
        top.style.opacity = "1";
        top.style.clipPath = "inset(0 " + (on ? 100 - x : 100) + "% 0 0)";
      } else {
        top.style.transition = "none";
        top.style.opacity = "1";
        var r = on ? radius : 0;
        var m = "radial-gradient(circle at " + x + "% " + y + "%, #000 " + Math.max(0, r - soft) + "px, transparent " + r + "px)";
        top.style.webkitMaskImage = m;
        top.style.maskImage = m;
      }
    };
    var at = function (e) {
      var b = box.getBoundingClientRect();
      set(Math.min(100, Math.max(0, (e.clientX - b.left) / b.width * 100)), Math.min(100, Math.max(0, (e.clientY - b.top) / b.height * 100)));
    };
    set(0, 0);
    box.addEventListener("pointerenter", function (e) { on = true; at(e); });
    box.addEventListener("pointermove", at);
    box.addEventListener("pointerleave", function () { on = false; set(0, 0); });
  }
  // Panier (D-129) : commande envoyée par un formulaire du site, sans service de paiement.
  // Boutons `data-revel-cart-add` (produit `data-revel-product`, prix `data-revel-price`),
  // compteurs `data-revel-cart-count`, panier `data-revel-cart="EUR"` (devise) : ligne modèle
  // `data-revel-cart-item` (nom `-name`, quantité `-qty`, prix `-price`, boutons `-plus`,
  // `-minus`, `-remove`), total `data-revel-cart-total`, message `data-revel-cart-empty`, champ
  // `data-revel-cart-field` (texte de la commande envoyé avec le formulaire). Gardé dans le
  // navigateur du visiteur ; vidé quand le formulaire est envoyé.
  var CART = "revel-cart";
  function cartLoad() {
    try { return JSON.parse(localStorage.getItem(CART)) || []; } catch (e) { return []; }
  }
  function cartSave(list) {
    try { localStorage.setItem(CART, JSON.stringify(list)); } catch (e) {}
    cartRender();
  }
  function cartPrice(v) {
    var n = parseFloat(String(v || "").replace(/\s/g, "").replace(/[^0-9,.-]/g, "").replace(",", "."));
    return isNaN(n) ? 0 : n;
  }
  function cartMoney(n, cur) {
    try {
      return new Intl.NumberFormat(document.documentElement.lang || undefined, { style: "currency", currency: cur || "EUR" }).format(n);
    } catch (e) { return n.toFixed(2) + " " + (cur || ""); }
  }
  function cartRender() {
    var list = cartLoad(), count = 0, total = 0;
    list.forEach(function (l) { count += l.qty; total += l.qty * l.price; });
    [].forEach.call(document.querySelectorAll("[data-revel-cart-count]"), function (e) {
      e.textContent = String(count);
      e.classList.toggle("is-empty", count === 0);
    });
    [].forEach.call(document.querySelectorAll("[data-revel-cart]"), function (box) {
      var cur = box.getAttribute("data-revel-cart") || "EUR";
      if (!box.__row) {
        var model = box.querySelector("[data-revel-cart-item]");
        if (!model) return;
        box.__row = model;
        box.__list = model.parentNode;
        model.parentNode.removeChild(model);
      }
      [].forEach.call(box.querySelectorAll("[data-revel-cart-line]"), function (e) { e.parentNode.removeChild(e); });
      list.forEach(function (l, i) {
        var row = box.__row.cloneNode(true);
        row.removeAttribute("data-revel-cart-item");
        row.setAttribute("data-revel-cart-line", String(i));
        var put = function (sel, t) { var e = row.querySelector(sel); if (e) e.textContent = t; };
        put("[data-revel-cart-name]", l.name);
        put("[data-revel-cart-qty]", String(l.qty));
        put("[data-revel-cart-price]", cartMoney(l.qty * l.price, cur));
        var on = function (sel, f) {
          var e = row.querySelector(sel);
          if (e) e.addEventListener("click", function () { var d = cartLoad(); if (d[i]) { f(d); cartSave(d); } });
        };
        on("[data-revel-cart-plus]", function (d) { d[i].qty++; });
        on("[data-revel-cart-minus]", function (d) { d[i].qty--; if (d[i].qty <= 0) d.splice(i, 1); });
        on("[data-revel-cart-remove]", function (d) { d.splice(i, 1); });
        box.__list.appendChild(row);
      });
      [].forEach.call(box.querySelectorAll("[data-revel-cart-total]"), function (e) { e.textContent = cartMoney(total, cur); });
      [].forEach.call(box.querySelectorAll("[data-revel-cart-empty]"), function (e) { e.hidden = list.length > 0; });
      box.classList.toggle("is-empty", list.length === 0);
      var text = list.map(function (l) { return l.qty + " × " + l.name + " — " + cartMoney(l.qty * l.price, cur); }).join("\n")
        + (/^fr/.test(document.documentElement.lang) ? "\nTotal : " : "\nTotal: ") + cartMoney(total, cur);
      [].forEach.call(box.querySelectorAll("[data-revel-cart-field]"), function (e) {
        e.value = list.length ? text : "";
        var form = e.form;
        if (form && !form.__cart) {
          form.__cart = true;
          // Envoi réussi (classe `is-sent` posée par le script des formulaires) : panier vidé.
          new MutationObserver(function () {
            if (form.classList.contains("is-sent")) { form.classList.remove("is-sent"); cartSave([]); }
          }).observe(form, { attributes: true, attributeFilter: ["class"] });
        }
      });
    });
  }
  function cart() {
    document.addEventListener("click", function (e) {
      var b = e.target.closest && e.target.closest("[data-revel-cart-add]");
      if (!b) return;
      e.preventDefault();
      var name = (b.getAttribute("data-revel-product") || b.textContent || "").trim();
      var list = cartLoad();
      var line = list.filter(function (l) { return l.name === name; })[0];
      if (line) line.qty++;
      else list.push({ name: name, price: cartPrice(b.getAttribute("data-revel-price")), qty: 1 });
      cartSave(list);
      b.classList.add("is-added");
      setTimeout(function () { b.classList.remove("is-added"); }, 1400);
    });
    cartRender();
    // Autre onglet du site : panier relu.
    window.addEventListener("storage", function (e) { if (e.key === CART) cartRender(); });
  }
  // Élément à glisser (`data-revel-drag`, D-154) : déplacé au pointeur (souris, doigt, stylet).
  // Réglages : `axis=x|y` (un seul sens), `bounds[=parent|section|page]` (zone où il reste),
  // `elastic=0..100` (bord élastique), `back` (revient à sa place au lâcher), `momentum` (élan au
  // lâcher, freiné), `collide` (les éléments à glisser d'un même conteneur se poussent au lieu de
  // se chevaucher). Le déplacement passe par la propriété `translate`, qui s'ajoute à la
  // transformation réglée dans Styles.
  var dragged = [];
  function words(v, o) {
    String(v || "").split(/\s+/).forEach(function (p) {
      if (!p) return;
      var i = p.indexOf("=");
      o[i < 0 ? p : p.slice(0, i)] = i < 0 ? true : p.slice(i + 1);
    });
    return o;
  }
  // Zone de glisser (`data-revel-dragzone`, D-217) : ses réglages valent pour chacun de ses
  // éléments (qui reste dans la zone) ; un élément change les siens par son `data-revel-drag`
  // (`momentum=off` retire un réglage de la zone).
  function dragZone(el) {
    var z = el.parentElement;
    return z && z.hasAttribute && z.hasAttribute("data-revel-dragzone") ? z : null;
  }
  function dragOpts(el) {
    var z = dragZone(el);
    var o = z ? words(z.getAttribute("data-revel-dragzone"), { bounds: "parent" }) : {};
    words(el.getAttribute("data-revel-drag"), o);
    Object.keys(o).forEach(function (k) { if (o[k] === "off") delete o[k]; });
    return o;
  }
  var dragTop = 1;
  // Zone où l'élément reste (D-212) : `bounds` ou `bounds=parent` (son conteneur),
  // `bounds=section` (la section qui le contient), `bounds=page` (la page).
  function dragBox(st) {
    var b = st.o.bounds;
    if (!b) return null;
    if (b === "page") {
      var se = document.scrollingElement || document.documentElement;
      return { left: -scrollX, top: -scrollY, right: se.scrollWidth - scrollX, bottom: se.scrollHeight - scrollY };
    }
    var box = b === "section" ? (st.el.parentElement && st.el.parentElement.closest("section")) || st.el.parentElement : st.el.parentElement;
    return box ? box.getBoundingClientRect() : null;
  }
  // Position permise ; `elastic` (0 à 100) : au-delà du bord pendant le geste, l'élément suit
  // de moins en moins, puis revient au bord au lâcher.
  function dragLimit(st, x, y, soft) {
    var b = dragBox(st);
    if (!b) return [x, y];
    var r = st.el.getBoundingClientRect();
    var bx = r.left - st.x, by = r.top - st.y;
    var lim = [[b.left - bx, b.right - r.width - bx], [b.top - by, b.bottom - r.height - by]];
    var e = soft ? Math.max(0, Math.min(100, Number(st.o.elastic) || 0)) / 100 : 0;
    return [x, y].map(function (v, i) {
      var lo = lim[i][0], hi = Math.max(lo, lim[i][1]);
      if (v < lo) return lo - (lo - v) * e;
      if (v > hi) return hi + (v - hi) * e;
      return v;
    });
  }
  function dragSet(st, x, y, soft) {
    var p = dragLimit(st, x, y, soft);
    x = p[0]; y = p[1];
    if (st.o.axis === "x") y = st.y;
    if (st.o.axis === "y") x = st.x;
    st.x = x; st.y = y;
    st.el.style.translate = x + "px " + y + "px";
  }
  // Retour animé vers (tx, ty) : bord après un dépassement élastique, ou place d'origine.
  function dragTo(st, tx, ty) {
    var x0 = st.x, y0 = st.y, t0 = performance.now(), d = 320;
    cancelAnimationFrame(st.raf);
    var step = function (now) {
      var k = Math.min(1, (now - t0) / d), e = 1 - Math.pow(1 - k, 3);
      st.x = x0 + (tx - x0) * e; st.y = y0 + (ty - y0) * e;
      st.el.style.translate = st.x + "px " + st.y + "px";
      if (k < 1) st.raf = requestAnimationFrame(step);
    };
    st.raf = requestAnimationFrame(step);
  }
  function dragCollide(st) {
    for (var pass = 0; pass < 3; pass++) {
      var moved = false;
      dragged.forEach(function (a) {
        if (!a.o.collide || a.el.parentElement !== st.el.parentElement) return;
        dragged.forEach(function (b) {
          if (a === b || !b.o.collide || b.el.parentElement !== a.el.parentElement || b.active) return;
          var ra = a.el.getBoundingClientRect(), rb = b.el.getBoundingClientRect();
          var ox = Math.min(ra.right, rb.right) - Math.max(ra.left, rb.left);
          var oy = Math.min(ra.bottom, rb.bottom) - Math.max(ra.top, rb.top);
          if (ox <= 0 || oy <= 0) return;
          var cx = (rb.left + rb.right - ra.left - ra.right) / 2, cy = (rb.top + rb.bottom - ra.top - ra.bottom) / 2;
          if (ox < oy) dragSet(b, b.x + (cx < 0 ? -ox : ox), b.y);
          else dragSet(b, b.x, b.y + (cy < 0 ? -oy : oy));
          moved = true;
        });
      });
      if (!moved) break;
    }
  }
  function drag(el) {
    if (el.__rvDrag) return;
    var st = { el: el, o: dragOpts(el), x: 0, y: 0, active: false, raf: 0 };
    el.__rvDrag = st;
    // Inclinaison au hasard (zone, `tilt=8`) : chaque élément part un peu tourné, sauf s'il a
    // déjà une rotation à lui.
    var tilt = Number(st.o.tilt) || 0;
    if (tilt > 0 && !el.style.rotate && (getComputedStyle(el).rotate || "none") === "none") {
      el.style.rotate = ((Math.random() * 2 - 1) * tilt).toFixed(1) + "deg";
    }
    var still = window.matchMedia && matchMedia("(prefers-reduced-motion: reduce)").matches;
    dragged.push(st);
    el.style.touchAction = st.o.axis === "x" ? "pan-y" : st.o.axis === "y" ? "pan-x" : "none";
    el.style.userSelect = el.style.webkitUserSelect = el.style.webkitTouchCallout = "none";
    if (!el.style.cursor) el.style.cursor = "grab";
    el.setAttribute("draggable", "false");
    var px = 0, py = 0, sx = 0, sy = 0, trail = [];
    el.addEventListener("dragstart", function (e) { e.preventDefault(); });
    el.addEventListener("pointerdown", function (e) {
      if (e.button) return;
      e.preventDefault();
      if (el.setPointerCapture) el.setPointerCapture(e.pointerId);
      cancelAnimationFrame(st.raf);
      st.active = true; px = e.clientX; py = e.clientY; sx = st.x; sy = st.y;
      // Premier plan (zone) : l'élément saisi passe devant les autres.
      if (st.o.front) { if (!el.style.position || el.style.position === "static") { if (getComputedStyle(el).position === "static") el.style.position = "relative"; } el.style.zIndex = String(++dragTop); }
      trail = [[e.clientX, e.clientY, Date.now()]];
      el.style.cursor = "grabbing";
      el.classList.add("is-active");
    });
    el.addEventListener("pointermove", function (e) {
      if (!st.active) return;
      dragSet(st, sx + e.clientX - px, sy + e.clientY - py, true);
      trail.push([e.clientX, e.clientY, Date.now()]);
      if (trail.length > 6) trail.shift();
      if (st.o.collide) dragCollide(st);
    });
    var end = function () {
      if (!st.active) return;
      st.active = false;
      el.style.cursor = "grab";
      el.classList.remove("is-active");
      // Retour à sa place au lâcher (D-212).
      if (st.o.back) { dragTo(st, 0, 0); return; }
      // Hors de sa zone après un geste élastique : ramené au bord.
      var lim = dragLimit(st, st.x, st.y, false);
      if (lim[0] !== st.x || lim[1] !== st.y) {
        if (still) dragSet(st, lim[0], lim[1]); else dragTo(st, lim[0], lim[1]);
        return;
      }
      if (!st.o.momentum || still || trail.length < 2) return;
      var a = trail[0], b = trail[trail.length - 1], dt = Math.max(16, b[2] - a[2]);
      var vx = (b[0] - a[0]) / dt, vy = (b[1] - a[1]) / dt, t = Date.now();
      var step = function () {
        var now = Date.now(), d = Math.min(32, now - t);
        t = now;
        vx *= Math.pow(0.995, d); vy *= Math.pow(0.995, d);
        dragSet(st, st.x + vx * d, st.y + vy * d);
        if (st.o.collide) dragCollide(st);
        if (Math.abs(vx) + Math.abs(vy) > 0.02) st.raf = requestAnimationFrame(step);
      };
      st.raf = requestAnimationFrame(step);
    };
    el.addEventListener("pointerup", end);
    el.addEventListener("pointercancel", end);
  }
  // Sommaire (`data-revel-toc="h2 h3 in:.zone"`, D-172) : un lien par titre de la zone (par
  // défaut <main>, sinon la page), sur le modèle du premier lien du sommaire (son élément de
  // liste s'il en a un) ; titres sans identifiant nommés d'après leur texte ; lien de la partie
  // lue : `is-active` et `aria-current`. Sans titre, le sommaire est masqué.
  function toc(nav) {
    var opts = (nav.getAttribute("data-revel-toc") || "").split(/\s+/);
    var levels = opts.filter(function (o) { return /^h[1-6]$/.test(o); });
    if (!levels.length) levels = ["h2"];
    var zone = null;
    opts.forEach(function (o) {
      if (o.indexOf("in:") === 0) { try { zone = document.querySelector(o.slice(3)); } catch (_) { zone = null; } }
    });
    zone = zone || document.querySelector("main") || document.body;
    var model = nav.querySelector("a");
    if (!model) return;
    var li = model.closest("li");
    var item = li && nav.contains(li) ? li : model;
    var box = item.parentNode;
    var heads = Array.prototype.filter.call(zone.querySelectorAll(levels.join(",")), function (h) {
      return !nav.contains(h) && h.textContent.trim() && !h.closest("[hidden],.rv-hide");
    });
    if (!heads.length) { nav.hidden = true; return; }
    var slug = function (t) {
      return t.normalize("NFD").replace(/[\u0300-\u036f]/g, "").toLowerCase().replace(/[^a-z0-9]+/g, "-").replace(/^-+|-+$/g, "").slice(0, 60) || "partie";
    };
    var links = heads.map(function (h) {
      if (!h.id) {
        var base = slug(h.textContent), id = base, n = 2;
        while (document.getElementById(id)) id = base + "-" + n++;
        h.id = id;
      }
      var it = item.cloneNode(true);
      var a = it.tagName === "A" ? it : it.querySelector("a");
      a.textContent = h.textContent.trim();
      a.setAttribute("href", "#" + h.id);
      a.classList.remove("is-active");
      a.removeAttribute("aria-current");
      it.setAttribute("data-revel-level", h.tagName.toLowerCase());
      box.insertBefore(it, item);
      return [h, a];
    });
    item.parentNode.removeChild(item);
    var spy = function () {
      var line = innerHeight * 0.3, cur = links[0];
      links.forEach(function (l) { if (l[0].getBoundingClientRect().top - line <= 0) cur = l; });
      links.forEach(function (l) {
        var on = l === cur;
        l[1].classList.toggle("is-active", on);
        if (on) l[1].setAttribute("aria-current", "true"); else l[1].removeAttribute("aria-current");
      });
    };
    var queued = false;
    addEventListener("scroll", function () {
      if (queued) return;
      queued = true;
      requestAnimationFrame(function () { queued = false; spy(); });
    }, { passive: true });
    spy();
  }
  // Défilement de côté (`data-revel-hscroll`, D-217) : l'élément reste épinglé pendant que ses
  // éléments avancent de côté avec le défilement de la page. Réglages : `dir=right` (les
  // éléments arrivent par la gauche), `len=300vh` (défilement nécessaire, sinon la largeur du
  // contenu), `top=64|center` (position épinglée), `smooth=0.2` (lissage, s), `snap` (arrêt sur
  // un élément), `progress` (barre), `phone=swipe|same|stack` (téléphones : balayage, comme
  // l'ordinateur, éléments empilés). Sans script, au mouvement réduit ou au balayage : rangée
  // qui défile au doigt (styles de `toolcss.rs`).
  var hs = [], hsTick = false, hsTimer = 0;
  function hsOpts(e) { return words(e.getAttribute("data-revel-hscroll"), {}); }
  function hsPhone() { return matchMedia("(max-width: 767px)").matches; }
  function hsMeasure(s) {
    var e = s.e, o = s.o, vh = innerHeight;
    var top = o.top === "center" ? Math.max(0, (vh - e.offsetHeight) / 2) : (parseFloat(o.top) || 0);
    e.style.top = top + "px";
    s.dist = Math.max(0, s.track.scrollWidth - e.clientWidth);
    var len = s.dist, m = /^([\d.]+)(vh|px)?$/.exec(o.len || "");
    if (m) len = parseFloat(m[1]) * (m[2] === "vh" ? vh / 100 : 1);
    s.top = top; s.len = Math.max(1, len);
    s.outer.style.height = (e.offsetHeight + s.len) + "px";
    s.start = s.outer.getBoundingClientRect().top + scrollY - top;
  }
  function hsFrame() {
    hsTick = false;
    var again = false;
    hs.forEach(function (s) {
      var p = Math.min(1, Math.max(0, (scrollY - s.start) / s.len));
      var k = parseFloat(s.o.smooth) || 0;
      s.cur = k > 0 ? s.cur + (p - s.cur) * Math.min(1, 1 / (k * 60)) : p;
      if (Math.abs(p - s.cur) < 0.0005) s.cur = p; else again = true;
      var x = s.o.dir === "right" ? -(1 - s.cur) * s.dist : -s.cur * s.dist;
      s.track.style.transform = "translate3d(" + x.toFixed(2) + "px,0,0)";
      if (s.bar) s.bar.style.transform = "scaleX(" + s.cur.toFixed(4) + ")";
    });
    if (again) hsReq();
  }
  function hsReq() { if (!hsTick) { hsTick = true; requestAnimationFrame(hsFrame); } }
  // Arrêt sur un élément (`snap`) : à la fin du défilement, l'élément le plus proche est amené.
  function hsSnap() {
    hs.forEach(function (s) {
      if (!s.o.snap || s.dist <= 0) return;
      var p = (scrollY - s.start) / s.len;
      if (p <= 0 || p >= 1) return;
      var best = p, gap = 2;
      Array.prototype.forEach.call(s.track.children, function (c) {
        var q = Math.min(1, c.offsetLeft / s.dist);
        if (s.o.dir === "right") q = 1 - q;
        if (Math.abs(q - p) < gap) { gap = Math.abs(q - p); best = q; }
      });
      var y = s.start + best * s.len;
      if (Math.abs(y - scrollY) > 2) scrollTo({ top: y, behavior: "smooth" });
    });
  }
  function hscroll(e) {
    var o = hsOpts(e);
    var still = matchMedia("(prefers-reduced-motion: reduce)").matches;
    if (still || (hsPhone() && (o.phone || "swipe") !== "same")) return;
    var cs = getComputedStyle(e);
    var outer = document.createElement("div");
    outer.className = "rv-hs";
    e.parentNode.insertBefore(outer, e);
    outer.appendChild(e);
    var track = document.createElement("div");
    track.className = "rv-hs-track";
    track.style.cssText = "display:flex;flex-wrap:nowrap;width:max-content;gap:" + (parseFloat(cs.columnGap) || 0) + "px;align-items:" + cs.alignItems + ";will-change:transform";
    while (e.firstChild) track.appendChild(e.firstChild);
    e.appendChild(track);
    e.style.overflow = "hidden";
    e.style.position = "sticky";
    e.style.gap = "0";
    var bar = null;
    if (o.progress) {
      bar = document.createElement("div");
      bar.className = "rv-hs-bar";
      bar.setAttribute("aria-hidden", "true");
      bar.style.cssText = "position:absolute;left:0;right:0;bottom:0;height:2px;transform-origin:0 50%;transform:scaleX(0);background:currentColor;opacity:.5;pointer-events:none";
      e.appendChild(bar);
    }
    var s = { e: e, o: o, outer: outer, track: track, bar: bar, cur: 0 };
    hs.push(s);
    hsMeasure(s);
  }
  function hscrolls() {
    var list = document.querySelectorAll("[data-revel-hscroll]");
    for (var i = 0; i < list.length; i++) hscroll(list[i]);
    if (!hs.length) return;
    addEventListener("scroll", function () {
      hsReq();
      clearTimeout(hsTimer);
      hsTimer = setTimeout(hsSnap, 160);
    }, { passive: true });
    addEventListener("resize", function () { hs.forEach(hsMeasure); hsReq(); });
    addEventListener("load", function () { hs.forEach(hsMeasure); hsReq(); });
    hsReq();
  }
  function all() {
    var dr = document.querySelectorAll("[data-revel-drag]");
    for (var g = 0; g < dr.length; g++) if (dr[g].getAttribute("data-revel-drag") !== "off") drag(dr[g]);
    var zs = document.querySelectorAll("[data-revel-dragzone]");
    for (var zi = 0; zi < zs.length; zi++) {
      for (var ki = 0; ki < zs[zi].children.length; ki++) {
        var kid = zs[zi].children[ki];
        if (/^(SCRIPT|TEMPLATE|STYLE)$/.test(kid.tagName) || kid.getAttribute("data-revel-drag") === "off" || kid.hasAttribute("data-revel-static")) continue;
        drag(kid);
      }
    }
    hscrolls();
    var els = document.querySelectorAll("[data-revel-on]");
    for (var i = 0; i < els.length; i++) {
      var rules = els[i].getAttribute("data-revel-on").split(";");
      for (var r = 0; r < rules.length; r++) if (rules[r].trim()) bind(els[i], rules[r].trim());
    }
    var t = document.querySelectorAll("[data-revel-tabs]");
    for (var j = 0; j < t.length; j++) tabs(t[j]);
    var sl = document.querySelectorAll("[data-revel-slider]");
    for (var k = 0; k < sl.length; k++) slider(sl[k]);
    var cs = document.querySelectorAll("[data-revel-consent]");
    for (var c = 0; c < cs.length; c++) consent(cs[c]);
    var fs = document.querySelectorAll("[data-revel-filters]");
    for (var f = 0; f < fs.length; f++) filters(fs[f]);
    var vs = document.querySelectorAll("[data-revel-video]");
    for (var v = 0; v < vs.length; v++) video(vs[v]);
    var hm = document.querySelectorAll("[data-revel-hover-media]");
    for (var m = 0; m < hm.length; m++) hoverMedia(hm[m]);
    var tc = document.querySelectorAll("[data-revel-toc]");
    for (var o = 0; o < tc.length; o++) toc(tc[o]);
    var rv = document.querySelectorAll("[data-revel-reveal]");
    for (var q = 0; q < rv.length; q++) reveal(rv[q]);
    switches();
    if (document.querySelector("[data-revel-cart],[data-revel-cart-add],[data-revel-cart-count]")) cart();
  }
  if (document.readyState === "loading") document.addEventListener("DOMContentLoaded", all);
  else all();
})();
