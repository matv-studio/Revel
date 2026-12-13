  // Lecteur aux commandes de Revel (D-230, D-231), partagé par le site (`revel-actions.js`) et
  // l'aperçu du canevas de l'éditeur (`canvas.js`).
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
  // Feuille du lecteur, une fois par document (ou dans `into` : calque de l'éditeur).
  function plCss(into) {
    var at = into || document.head;
    if (at.querySelector ? at.querySelector("#rv-pl-css") : document.getElementById("rv-pl-css")) return;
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
      // Vidéo de la page (D-231) : sa boîte, ses commandes par-dessus.
      + ".rv-pl-host{position:relative;overflow:hidden}"
      + ".rv-pl-host>video{display:block;width:100%;height:100%}"
      + "@media (prefers-reduced-motion:reduce){.rv-pl-big,.rv-pl-bar,.rv-pl-line{transition:none}}";
    at.appendChild(s);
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
  // `ext` : vidéo de la page (D-231), gardée à sa place, commandes posées par-dessus ; `preview` :
  // commandes seules, sans effet (aperçu du canevas de l'éditeur).
  function skinned(box, url, label, o, ext, preview) {
    if (!preview) plCss();
    var fr = (document.documentElement.lang || "").toLowerCase().indexOf("fr") === 0;
    var t = function (en, f) { return fr ? f : en; };
    var root = document.createElement("div");
    root.className = "rv-pl rv-pl--" + o.name + " rv-pl--" + o.shape;
    root.setAttribute("tabindex", "-1");
    root.setAttribute("role", "group");
    root.setAttribute("aria-label", label);
    var v = ext;
    if (!v) {
      v = document.createElement("video");
      v.src = url;
      v.playsInline = true;
      v.preload = "metadata";
      v.className = "rv-video";
      root.appendChild(v);
    }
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
    var vol = o.show.volume ? btn("rv-pl-btn", v.muted ? "mute" : "vol", v.muted ? t("Unmute", "Rétablir le son") : t("Mute", "Couper le son")) : null;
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
    // Aperçu : état de la vidéo (durée, lecture automatique), sans rien brancher.
    if (preview) {
      var d0 = v && v.duration > 0 ? v.duration : 0;
      if (time) time.textContent = o.name === "cinema" ? plTime(0) + " / " + plTime(d0) : plTime(0);
      if (v && v.autoplay) root.classList.add("is-playing");
      return { root: root, video: v };
    }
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
    // Vidéo de la page : les commandes la couvrent, un appui à côté d'elles lit ou met en pause.
    var surface = ext ? root : v;
    surface.addEventListener("click", function (e) { if (e.target === surface) toggle(); });
    surface.addEventListener("dblclick", function (e) { if (e.target === surface && full) full.click(); });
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
    wake();
    return { root: root, video: v };
  }
