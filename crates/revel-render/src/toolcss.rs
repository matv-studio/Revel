//! Styles propres aux outils de Revel (D-151) : ce qu'un outil exige pour fonctionner (piste d'un
//! carrousel qui défile de côté), écrit par Revel dans la page qui l'emploie, sur le site comme dans
//! le canevas, avec une priorité nulle (`:where`) : les styles du site, réglés dans le panneau,
//! passent toujours devant. L'utilisateur n'a jamais à les écrire.

/// (attribut qui signale l'outil, règles).
const TOOLS: &[(&str, &str)] = &[
    // Élément montré dans un seul thème (D-168) ; l'interrupteur de thème réécrit ces requêtes.
    (
        " data-revel-scheme-only",
        "@media (prefers-color-scheme: dark){[data-revel-scheme-only=light]{display:none!important}}\
@media not (prefers-color-scheme: dark){[data-revel-scheme-only=dark]{display:none!important}}",
    ),
    // Horloge : chiffres de même largeur (l'heure ne bouge pas à chaque seconde), sur une ligne.
    (
        " data-revel-clock",
        ":where([data-revel-clock]){font-variant-numeric:tabular-nums;white-space:nowrap}",
    ),
    // Défilement de côté (D-217) : sans script, au mouvement réduit ou au balayage sur téléphone,
    // une rangée qui défile au doigt ; « empilés » sur téléphone : les uns sous les autres.
    (
        " data-revel-hscroll",
        ":where([data-revel-hscroll]){display:flex;gap:24px;overflow-x:auto;scrollbar-width:none;overscroll-behavior-x:contain}\
:where([data-revel-hscroll])::-webkit-scrollbar{display:none}:where([data-revel-hscroll]>*){flex:none;scroll-snap-align:start}\
:where([data-revel-hscroll~=\"snap\"]){scroll-snap-type:x proximity}\
:where(.rv-hs>[data-revel-hscroll]){scroll-snap-type:none}\
@media (max-width:767px){:where([data-revel-hscroll~=\"phone=stack\"]){flex-direction:column;overflow-x:visible}}",
    ),
    // Recherche (D-237) : apparition des résultats ; mouvement réduit respecté.
    (
        " data-revel-search=",
        "@keyframes rv-search-in{from{opacity:0;transform:translateY(-4px)}}\
@media (prefers-reduced-motion:reduce){[data-revel-search] *{animation:none!important}}",
    ),
    // Zone de glisser (D-217) : ses éléments se placent librement dedans.
    (
        " data-revel-dragzone",
        ":where([data-revel-dragzone]){position:relative;touch-action:pan-y}",
    ),
    (
        " data-revel-track",
        ":where([data-revel-track]){overflow-x:auto;scroll-snap-type:x mandatory;scrollbar-width:none;overscroll-behavior-x:contain}\
:where([data-revel-track])::-webkit-scrollbar{display:none}\
:where([data-revel-track]>*,[data-revel-track]>picture>img){scroll-snap-align:start}",
    ),
    // Points réglés dans le panneau du diaporama (D-247) : variables `--rv-dot*` du carrousel ;
    // zone de 24 px, pastille dessinée dedans, plus large et d'une autre couleur quand active.
    (
        " data-revel-dots",
        ":where([style*=\"--rv-dot\"] [data-revel-dots]){display:flex;gap:var(--rv-dot-gap,2px)}\
:where([style*=\"--rv-dot\"] [data-revel-dots]>button){display:grid;place-items:center;min-width:24px;min-height:24px;padding:0;border:0;background:none;color:inherit;cursor:pointer}\
:where([style*=\"--rv-dot\"] [data-revel-dots]>button)::after{content:\"\";width:var(--rv-dot,8px);height:var(--rv-dot,8px);border-radius:999px;\
background-color:var(--rv-dot-color,currentColor);transition:width .35s,background-color .35s}\
:where([style*=\"--rv-dot\"] [data-revel-dots]>button.is-active)::after{width:var(--rv-dot-on,var(--rv-dot,8px));background-color:var(--rv-dot-on-color,currentColor)}",
    ),
    // Diaporama en fondu enchaîné (`fade`, D-244) : diapositives superposées et la première seule
    // visible dès l'affichage, avant le script (qui reprend ensuite la main).
    (
        " data-revel-slider",
        ":where([data-revel-slider*=\"fade\"] [data-revel-track]){display:grid;grid-template:100%/100%;overflow:hidden}\
:where([data-revel-slider*=\"fade\"] [data-revel-track]>*){grid-area:1/1}\
:where([data-revel-slider*=\"fade\"] [data-revel-track]>:not(:first-child)){opacity:0}",
    ),
];

/// Allure propre des éléments ajoutés (D-159), par nature (`data-revel-base`) : ce que l'élément
/// montre tant que l'utilisateur ne lui a pas donné ses classes. Couleurs tirées du texte
/// (`currentColor`) : l'élément suit les couleurs du site, clair ou sombre.
const BASES: &[(&str, &str)] = &[
    (
        "grid",
        "B{display:grid;grid-template-columns:repeat(2,minmax(0,1fr));gap:24px}",
    ),
    (
        "columns",
        "B{display:flex;flex-wrap:wrap;gap:24px}B>*{flex:1 1 240px;min-width:0}",
    ),
    (
        "button",
        "B{display:inline-flex;align-items:center;justify-content:center;gap:8px;padding:12px 22px;\
border:1px solid currentColor;border-radius:999px;background:none;color:inherit;font:inherit;font-weight:600;\
text-decoration:none;cursor:pointer}",
    ),
    ("video", "B{display:block;width:100%;height:auto}"),
    // Défilement de côté (D-217) : images de même proportion, coins arrondis.
    (
        "hscroll",
        "B{padding:8px 0}B>img,B>picture>img{width:clamp(240px,36vw,520px);height:auto;aspect-ratio:4/3;object-fit:cover;border-radius:12px}",
    ),
    // Zone de glisser (D-217) : zone bordée en pointillés, pastilles à lancer.
    (
        "dragzone",
        "B{display:flex;flex-wrap:wrap;align-content:flex-start;gap:16px;min-height:360px;padding:32px;\
border:1px dashed color-mix(in srgb,currentColor 30%,transparent);border-radius:16px;overflow:hidden}\
B>span{padding:10px 22px;border:1px solid currentColor;border-radius:999px;font-weight:600;\
background:color-mix(in srgb,currentColor 8%,transparent);user-select:none}",
    ),
    (
        "pixels",
        "B{position:relative;width:100%;min-height:320px;overflow:hidden}",
    ),
    (
        "cart-add",
        "B{display:inline-flex;align-items:center;padding:12px 22px;border:1px solid currentColor;\
border-radius:999px;background:none;color:inherit;font:inherit;font-weight:600;cursor:pointer}B.is-added{opacity:.7}",
    ),
    // Pastille de panier (D-209) : icône et nombre en haut à droite, masqué tant que le panier est
    // vide ; fond pris sur la couleur du texte (lisible en clair et en sombre).
    (
        "cart-badge",
        "B{position:relative;display:inline-grid;place-items:center;width:40px;height:40px;color:inherit;text-decoration:none}\
B svg{width:22px;height:22px}\
B [data-revel-cart-count]{position:absolute;top:0;right:-2px;min-width:18px;height:18px;padding:0 5px;border-radius:9px;\
background-color:color-mix(in srgb,currentColor 16%,transparent);font-size:11px;font-weight:700;line-height:18px;\
text-align:center;font-variant-numeric:tabular-nums}\
B [data-revel-cart-count].is-empty{display:none}",
    ),
    (
        "hover-media",
        "B{display:block;width:100%;aspect-ratio:16/9;object-fit:cover}",
    ),
    ("lottie", "B{display:block;width:100%;max-width:480px}"),
    // Sommaire (D-172) : liens les uns sous les autres, filet à gauche, partie lue soulignée.
    (
        "toc",
        "B ol{list-style:none;margin:0;padding:0;display:flex;flex-direction:column}\
B a{display:block;padding:8px 0 8px 14px;border-left:2px solid color-mix(in srgb,currentColor 20%,transparent);\
color:inherit;text-decoration:none;opacity:.7}B a.is-active{border-left-color:currentColor;opacity:1;font-weight:600}",
    ),
    // Modèle 3D (D-160) : forme réglée dans Styles (proportions par point de rupture) ; boutons
    // (parties) en bas à droite ; compteur (`data-model-stats`, icônes) en bas à gauche ; calques
    // (traits, noms des bandes, nom de la vue montrée seule) ; plein écran : tout l'écran.
    (
        "model",
        "B{position:relative;display:block;width:100%;aspect-ratio:4/3;overflow:hidden}\
B:fullscreen{width:100%;height:100%;aspect-ratio:auto}\
B [data-revel-part=controls]{position:absolute;right:12px;bottom:12px;z-index:1;display:flex;gap:6px}\
B [data-revel-part=button]{display:grid;place-items:center;width:36px;height:36px;padding:0;border:0;border-radius:8px;\
background-color:color-mix(in srgb,currentColor 12%,transparent);color:inherit;cursor:pointer}\
B [data-revel-part=button].is-active{background-color:color-mix(in srgb,currentColor 30%,transparent)}\
B [data-revel-part=button] svg{width:18px;height:18px}\
B [data-revel-part=views]{position:absolute;top:12px;left:12px;z-index:1;display:flex;flex-wrap:wrap;gap:4px}\
B [data-revel-part=views] [data-revel-part=button]{width:auto;height:28px;padding:0 10px;font:inherit;font-size:12px}\
B [data-rv-stats]{position:absolute;left:12px;bottom:12px;z-index:1;display:flex;align-items:center;gap:14px;height:36px;\
font-size:12px;line-height:1;font-variant-numeric:tabular-nums;opacity:.75}\
B [data-rv-stat]{display:flex;align-items:center;gap:6px}\
B [data-rv-layers]{position:absolute;inset:0;z-index:1;overflow:hidden;pointer-events:none;font-size:12px;line-height:1;letter-spacing:.02em}\
B [data-rv-layer-line]{position:absolute;top:0;left:0;width:1px;background-color:currentColor;opacity:.35;transform-origin:0 0}\
B [data-rv-layer]{position:absolute;top:0;left:0;margin:0;padding:8px 14px 8px 0;border:0;background:none;color:inherit;font:inherit;\
letter-spacing:inherit;white-space:nowrap;cursor:pointer;pointer-events:auto;opacity:.65;transform-origin:0 0;transition:opacity .15s}\
B [data-rv-layer]:hover,B [data-rv-layer].is-hover,B [data-rv-layer]:focus-visible{opacity:1}\
B [data-rv-layer-name]{position:absolute;top:14px;left:50%;transform:translateX(-50%);display:grid;place-items:center;height:32px;\
padding:0 12px;border-radius:8px;background-color:color-mix(in srgb,currentColor 12%,transparent);white-space:nowrap;opacity:0;\
transition:opacity .2s}\
B [data-rv-layer-name].is-on{opacity:1}",
    ),
    (
        "mview",
        "B{position:relative;display:block;width:100%;aspect-ratio:4/3;overflow:hidden}",
    ),
    (
        "collection",
        "B{display:grid;grid-template-columns:repeat(auto-fill,minmax(240px,1fr));gap:24px}",
    ),
    (
        "reveal",
        "B{position:relative;display:block;overflow:hidden}B>img{display:block;width:100%;height:auto}\
B>img:last-child:not(:first-child){position:absolute;inset:0;height:100%;object-fit:cover;opacity:0;transition:opacity .35s ease}\
B:hover>img:last-child:not(:first-child){opacity:1}",
    ),
    (
        "progress",
        "B{position:relative;width:100%;height:4px;overflow:hidden;border-radius:2px;\
background-color:color-mix(in srgb,currentColor 20%,transparent)}\
B [data-revel-part=fill]{width:0%;height:100%;border-radius:inherit;background-color:currentColor;\
transition:width .45s cubic-bezier(.33,1,.68,1)}",
    ),
    (
        "tabs",
        // `data-revel-own` (D-178) : outil repris d'un site importé, qui garde l'allure donnée
        // par ses classes ; l'allure de Revel ne s'ajoute pas.
        "B:not([data-revel-own]) [data-revel-part=tablist]{display:flex;flex-wrap:wrap;gap:4px;\
border-bottom:1px solid color-mix(in srgb,currentColor 30%,transparent)}\
B [data-revel-part=tab]{cursor:pointer}\
B:not([data-revel-own]) [data-revel-part=tab]{padding:10px 16px;border:0;border-bottom:2px solid transparent;margin-bottom:-1px;\
background:none;color:inherit;font:inherit}B:not([data-revel-own]) [data-revel-part=tab].is-active{border-bottom-color:currentColor}\
B:not([data-revel-own])>[data-revel-panel]{padding:16px 0}",
    ),
    (
        "accordion",
        "B{border-bottom:1px solid color-mix(in srgb,currentColor 30%,transparent)}\
B>[data-revel-part=summary]{padding:14px 0;font-weight:600;cursor:pointer}B>:not([data-revel-part]){padding-bottom:14px}",
    ),
    (
        "switch",
        "B{display:inline-flex;align-items:center;gap:10px;padding:6px 6px 6px 14px;border:1px solid currentColor;\
border-radius:999px;background:none;color:inherit;font:inherit;cursor:pointer}\
B [data-revel-part=state]{min-width:48px;padding:2px 10px;border-radius:999px;text-align:center;\
background-color:color-mix(in srgb,currentColor 18%,transparent)}B[aria-pressed=false] [data-revel-part=state]{opacity:.55}",
    ),
    // Sélecteur de thème (D-207) : liste ouverte par son bouton, ou un bouton par thème.
    (
        "theme-menu",
        "B{position:relative;display:inline-block}B>[data-revel-part=button]{display:inline-flex;align-items:center;gap:8px;\
padding:7px 12px;border:1px solid color-mix(in srgb,currentColor 25%,transparent);border-radius:999px;background:none;color:inherit;\
font:inherit;cursor:pointer}B>[data-revel-part=list]{position:absolute;top:calc(100% + 8px);left:0;z-index:50;display:none;\
flex-direction:column;gap:2px;min-width:170px;padding:6px;background:Canvas;color:CanvasText;\
border:1px solid color-mix(in srgb,currentColor 15%,transparent);border-radius:12px;box-shadow:0 12px 30px rgb(0 0 0/.16)}\
B.is-open>[data-revel-part=list]{display:flex}B [data-revel-part=item]{display:flex;align-items:center;gap:10px;padding:8px 10px;\
border:0;border-radius:8px;background:none;color:inherit;font:inherit;text-align:left;cursor:pointer}\
B [data-revel-part=item]:hover,B [data-revel-part=item].is-active{background:color-mix(in srgb,currentColor 10%,transparent)}\
B [data-revel-part=dot]{flex:none;width:14px;height:14px;border-radius:50%;box-shadow:inset 0 0 0 1px color-mix(in srgb,currentColor 30%,transparent)}",
    ),
    (
        "theme-icons",
        "B{display:inline-flex;align-items:center;gap:2px;padding:3px;border:1px solid color-mix(in srgb,currentColor 20%,transparent);\
border-radius:999px}B [data-revel-part=icon]{display:grid;place-items:center;width:32px;height:32px;padding:0;border:0;\
border-radius:999px;background:none;color:inherit;cursor:pointer;opacity:.6}B [data-revel-part=icon].is-active{opacity:1;\
background:color-mix(in srgb,currentColor 12%,transparent)}B [data-revel-part=dot]{display:block;width:14px;height:14px;\
border-radius:50%;box-shadow:inset 0 0 0 1px color-mix(in srgb,currentColor 30%,transparent)}",
    ),
    (
        "consent",
        "B{position:fixed;right:16px;bottom:16px;left:16px;z-index:60;max-width:480px;margin-left:auto;padding:20px;\
border-radius:12px;background-color:#212328;color:#fff}B p{margin:0}\
B [data-revel-part=actions]{display:flex;gap:8px;margin-top:12px}\
B [data-revel-consent-choice]{padding:8px 16px;border:1px solid currentColor;border-radius:999px;background:none;\
color:inherit;font:inherit;cursor:pointer}B [data-revel-consent-choice=accept]{border-color:#fff;background-color:#fff;color:#111}",
    ),
    (
        "filters",
        "B{display:flex;flex-wrap:wrap;gap:8px}\
B [data-revel-part=filter]{padding:8px 16px;border:1px solid currentColor;border-radius:999px;background:none;\
color:inherit;font:inherit;cursor:pointer}B [data-revel-part=filter].is-active{background-color:color-mix(in srgb,currentColor 15%,transparent)}",
    ),
    (
        "video-player",
        "B{position:relative;margin:0;aspect-ratio:16/9;overflow:hidden;background-color:#000}\
B [data-revel-part=cover]{display:block;position:relative;width:100%;height:100%;padding:0;border:0;background:none;\
color:#fff;cursor:pointer}B [data-revel-part=cover] img{display:block;width:100%;height:100%;object-fit:cover}\
B [data-revel-part=play]{position:absolute;top:50%;left:50%;display:grid;place-items:center;width:72px;height:72px;\
border-radius:50%;background-color:rgba(0,0,0,.6);transform:translate(-50%,-50%)}B [data-revel-part=play] svg{width:32px;height:32px}\
B[data-revel-skin] [data-revel-part=play]{display:var(--rv-pl-play,grid);width:var(--rv-pl-size,64px);height:var(--rv-pl-size,64px);\
border-radius:var(--rv-pl-radius,50%);background-color:var(--rv-pl-bar,rgba(16,16,16,.6));color:var(--rv-pl-icons,#fff);\
-webkit-backdrop-filter:blur(10px);backdrop-filter:blur(10px)}B[data-revel-skin] [data-revel-part=play] svg{width:40%;height:40%}\
B[data-revel-skin=minimal] [data-revel-part=cover]::after{content:\"\";position:absolute;left:0;right:0;bottom:0;height:3px;\
background-color:color-mix(in srgb,var(--rv-pl-icons,#fff) 25%,transparent)}",
    ),
    (
        "ticker",
        "B{display:flex;align-items:center;gap:48px;overflow:hidden}B>*{flex:none;white-space:nowrap}\
B>img,B>picture>img{width:auto;height:48px;min-width:96px;object-fit:contain}",
    ),
    (
        "carousel",
        // D-174 : largeur des diapositives selon le nombre montré (`--rv-show`), écart, proportions
        // des images ; commandes dessous, dessus ou sur les côtés ; mosaïque ; compteur écrit par
        // un compteur CSS tant que le script ne l'a pas rempli (canevas).
        "B{position:relative;display:flex;flex-direction:column;gap:12px;counter-reset:rv-slide;--rv-gap:12px;--rv-show:1}\
B [data-revel-part=track]{display:flex;gap:var(--rv-gap)}\
B [data-revel-part=track]>*{flex:none;min-width:0;counter-increment:rv-slide}\
B [data-revel-part=track]>*,B [data-revel-part=track]>picture>img{width:calc((100% - var(--rv-gap) * (var(--rv-show) - 1)) / var(--rv-show))}\
B [data-revel-part=track]>img,B [data-revel-part=track]>picture>img{height:auto;aspect-ratio:var(--rv-ratio,4 / 3);object-fit:cover}\
B [data-revel-part=track]>*,B [data-revel-part=track]>picture>img,B .rv-more-tile{border-radius:var(--rv-radius,0)}\
B:not([data-revel-own]) [data-revel-part=track]>div{min-height:240px}\
B [data-revel-part=controls]{display:flex;align-items:center;justify-content:flex-end;gap:12px}\
B [data-revel-part=title]{order:-2;margin:0 auto 0 0}\
B [data-revel-part=count]{order:-1;margin:0;font-variant-numeric:tabular-nums}\
B [data-revel-part=count]:empty::before{content:\"1 / \" counter(rv-slide)}\
B [data-revel-part=arrow]{width:44px;height:44px;flex:none;display:grid;place-items:center;padding:0;border:1px solid currentColor;border-radius:50%;background:none;\
color:inherit;font:inherit;cursor:pointer}B [data-revel-part=arrow]:disabled{opacity:.35;cursor:default}\
B [data-revel-part=arrow] svg{width:18px;height:18px}\
B [data-revel-part=dots]{display:flex;gap:var(--rv-dot-gap,8px)}B:not([style*=\"--rv-dot\"]) [data-revel-part=dots] button{width:8px;height:8px;padding:0;border:0;\
border-radius:50%;background:currentColor;opacity:.3;cursor:pointer}B:not([style*=\"--rv-dot\"]) [data-revel-part=dots] button.is-active{opacity:1}\
B[data-revel-controls=top] [data-revel-part=controls]{order:-1}\
B[data-revel-controls=sides] [data-revel-part=controls]{position:absolute;inset:0;justify-content:space-between;padding:0 12px;pointer-events:none}\
B[data-revel-controls=sides] [data-revel-part=arrow]{pointer-events:auto;background-color:color-mix(in srgb,Canvas 70%,transparent)}\
B[data-revel-controls=sides] [data-revel-part=title]{display:none}\
B[data-revel-controls=sides] [data-revel-part=count],B[data-revel-controls=sides] [data-revel-part=dots]{position:absolute;left:50%;bottom:12px;transform:translateX(-50%)}\
B[data-revel-layout=mosaic] [data-revel-part=track]{display:grid;grid-template-columns:repeat(var(--rv-cols,3),minmax(0,1fr))}\
B[data-revel-layout=mosaic] [data-revel-part=track]>*,B[data-revel-layout=mosaic] [data-revel-part=track]>picture>img{width:100%;aspect-ratio:var(--rv-ratio,1)}\
B[data-revel-layout=mosaic] [data-revel-part=controls]{display:none}\
B .rv-more-tile{aspect-ratio:var(--rv-ratio,1);display:grid;place-items:center;padding:0;border:1px solid color-mix(in srgb,currentColor 20%,transparent);\
background:color-mix(in srgb,currentColor 8%,transparent);color:inherit;font:inherit;font-weight:600;font-size:1.25em;cursor:pointer}\
B [hidden]{display:none}",
    ),
    (
        "slideshow",
        "B{position:relative}B [data-revel-part=track]>*{flex:0 0 100%;min-height:240px;padding:24px;\
background-color:color-mix(in srgb,currentColor 8%,transparent)}\
B [data-revel-part=controls]{display:flex;align-items:center;justify-content:center;gap:12px;margin-top:12px}\
B [data-revel-part=arrow]{width:40px;height:40px;border:1px solid currentColor;border-radius:50%;background:none;\
color:inherit;font:inherit;cursor:pointer}B [data-revel-part=arrow]:disabled{opacity:.35;cursor:default}\
B [data-revel-part=dots]{display:flex;gap:var(--rv-dot-gap,8px)}B:not([style*=\"--rv-dot\"]) [data-revel-part=dots] button{width:8px;height:8px;padding:0;border:0;\
border-radius:50%;background-color:currentColor;opacity:.3;cursor:pointer}B:not([style*=\"--rv-dot\"]) [data-revel-part=dots] button.is-active{opacity:1}",
    ),
    (
        "accordion-group",
        // D-176 : volets `details`, titre avec icône d'ouverture (à droite, ou à gauche avec
        // `data-revel-icon="start"`), qui tourne de `--rv-turn` quand le volet est ouvert.
        // D-220 : le contenu d'un volet (un seul calque sous le titre, comme l'ajoute Revel)
        // s'ouvre et se ferme en glissant (rangée de grille 0fr → 1fr sur `::details-content`,
        // tous navigateurs récents) ; aucun mouvement si le système le demande.
        "B:not([data-revel-own])>details{border-bottom:1px solid color-mix(in srgb,currentColor 30%,transparent)}\
B [data-revel-part=summary]{display:flex;align-items:center;justify-content:space-between;gap:16px;\
cursor:pointer;list-style:none}B:not([data-revel-own]) [data-revel-part=summary]{padding:14px 0;font-weight:600}\
B [data-revel-part=summary]::-webkit-details-marker{display:none}\
B [data-revel-part=summary] svg{width:18px;height:18px;flex:none;transition:transform .2s}\
B details[open]>[data-revel-part=summary] svg{transform:rotate(var(--rv-turn,180deg))}\
B[data-revel-icon=start] [data-revel-part=summary]{flex-direction:row-reverse;justify-content:flex-end}\
B:not([data-revel-own]) details>:not([data-revel-part]){padding-bottom:14px}B details>:not([data-revel-part]):empty{min-height:24px}\
B [hidden]{display:none}\
@media (prefers-reduced-motion:no-preference){B>details:not(:has(>:not(summary)~:not(summary)))::details-content{display:grid;\
grid-template-rows:0fr;overflow:clip;transition:grid-template-rows .45s cubic-bezier(.33,1,.68,1),content-visibility .45s allow-discrete}\
B>details[open]:not(:has(>:not(summary)~:not(summary)))::details-content{grid-template-rows:1fr}\
B>details>:not(summary){min-height:0}}",
    ),
    (
        "navbar",
        // Menu replié derrière son bouton sur téléphone (767 px) ; `data-revel-collapse` :
        // `tablet` (991 px), `small` (479 px), `always`, `never` (D-176).
        "B{position:relative;display:flex;align-items:center;justify-content:space-between;gap:24px}\
B:not([data-revel-own]){padding:16px 24px}B:not([data-revel-own])>a{font-weight:700}\
B>a{color:inherit;text-decoration:none}\
B [data-revel-part=menu]{display:flex;align-items:center;gap:24px}B [data-revel-part=menu] a{color:inherit;text-decoration:none}\
B [data-revel-part=toggle]{display:none;padding:8px 12px;border:1px solid currentColor;border-radius:6px;background:none;\
color:inherit;font:inherit;cursor:pointer}\
B [data-revel-part=toggle]:has(svg){padding:6px;border:0}B [data-revel-part=toggle] svg{display:block;width:24px;height:24px}\
B>a img{display:block;height:32px;width:auto}\
@media (max-width:991px){B[data-revel-collapse=tablet] [data-revel-part=toggle]{display:block}B[data-revel-collapse=tablet] [data-revel-part=menu]{display:none;position:absolute;top:100%;left:0;right:0;flex-direction:column;align-items:flex-start;gap:16px;padding:16px 24px 24px;background-color:inherit}B[data-revel-collapse=tablet].is-open [data-revel-part=menu]{display:flex}}\
@media (max-width:767px){B:not([data-revel-collapse]) [data-revel-part=toggle]{display:block}B:not([data-revel-collapse]) [data-revel-part=menu]{display:none;position:absolute;top:100%;left:0;right:0;flex-direction:column;align-items:flex-start;gap:16px;padding:16px 24px 24px;background-color:inherit}B:not([data-revel-collapse]).is-open [data-revel-part=menu]{display:flex}}\
@media (max-width:479px){B[data-revel-collapse=small] [data-revel-part=toggle]{display:block}B[data-revel-collapse=small] [data-revel-part=menu]{display:none;position:absolute;top:100%;left:0;right:0;flex-direction:column;align-items:flex-start;gap:16px;padding:16px 24px 24px;background-color:inherit}B[data-revel-collapse=small].is-open [data-revel-part=menu]{display:flex}}\
B[data-revel-collapse=always] [data-revel-part=toggle]{display:block}B[data-revel-collapse=always] [data-revel-part=menu]{display:none;position:absolute;top:100%;left:0;right:0;flex-direction:column;align-items:flex-start;gap:16px;padding:16px 24px 24px;background-color:inherit}B[data-revel-collapse=always].is-open [data-revel-part=menu]{display:flex}",
    ),
    // Recherche (D-237) : allures Field, Line, Pill et Window ; résultats sous le champ ou dans la
    // fenêtre ; mots trouvés surlignés (couleur réglable, `--rv-search-mark`) ; fond des résultats
    // pris sur la page par le script (`--rv-search-bg`).
    (
        "search",
        "B{position:relative;width:100%;max-width:560px}\
B [data-revel-part=field]{display:flex;align-items:center;gap:10px;height:44px;padding:0 12px;\
border:1px solid color-mix(in srgb,currentColor 22%,transparent);border-radius:10px;cursor:text;\
transition:border-color .15s,box-shadow .15s}\
B [data-revel-part=field]:focus-within{border-color:color-mix(in srgb,currentColor 55%,transparent);\
box-shadow:0 0 0 3px color-mix(in srgb,currentColor 10%,transparent)}\
B [data-revel-part=field]>svg{flex:none;width:18px;height:18px;opacity:.6}\
B [data-revel-part=input]{flex:1;min-width:0;height:100%;padding:0;border:0;background:none;color:inherit;font:inherit;outline:none}\
B [data-revel-part=input]::-webkit-search-cancel-button{-webkit-appearance:none}\
B [data-revel-part=key]{flex:none;padding:1px 6px;border:1px solid color-mix(in srgb,currentColor 22%,transparent);\
border-radius:6px;font:inherit;font-size:12px;opacity:.65}\
B [data-revel-part=count]{flex:none;font-size:14px;opacity:.65;white-space:nowrap;font-variant-numeric:tabular-nums}\
B [data-revel-part=prev],B [data-revel-part=next]{flex:none;display:grid;place-items:center;width:26px;height:26px;padding:0;\
border:0;border-radius:6px;background:none;color:inherit;cursor:pointer}\
B [data-revel-part=prev]:hover,B [data-revel-part=next]:hover{background-color:color-mix(in srgb,currentColor 8%,transparent)}\
B [data-revel-part=prev] svg,B [data-revel-part=next] svg{width:16px;height:16px}\
B [data-revel-part=results]{display:none;position:absolute;left:0;right:0;top:calc(100% + 8px);z-index:40;max-height:min(70vh,520px);\
overflow:auto;padding:6px;border:1px solid color-mix(in srgb,currentColor 12%,transparent);border-radius:14px;\
background-color:var(--rv-search-bg,Canvas);box-shadow:0 18px 40px rgba(15,23,42,.16)}\
B.is-searching [data-revel-part=results]{display:block;animation:rv-search-in .16s cubic-bezier(.22,1,.36,1)}\
B [data-revel-part=group]{margin:0;padding:8px 10px 4px;font-size:12px;font-weight:600;letter-spacing:.04em;text-transform:uppercase;opacity:.6}\
B [data-revel-part=result]{display:grid;gap:2px;padding:9px 10px;border-radius:10px;color:inherit;text-decoration:none}\
B [data-revel-part=result].is-active,B [data-revel-part=section].is-active{background-color:var(--rv-search-active,color-mix(in srgb,currentColor 7%,transparent))}\
B [data-revel-part=result-title]{font-weight:600}\
B [data-revel-part=result-excerpt]{font-size:.9em;opacity:.72}\
B [data-revel-part=section]{display:block;margin:0 0 0 12px;padding:6px 10px;border-left:1px solid color-mix(in srgb,currentColor 14%,transparent);\
border-radius:0 8px 8px 0;color:inherit;text-decoration:none;font-size:.92em}\
B [data-revel-part=empty]{display:none;margin:0;padding:12px 10px;opacity:.7}\
B.is-empty [data-revel-part=empty]{display:block}\
B [data-revel-search-count]{margin-left:6px;opacity:.6;font-variant-numeric:tabular-nums}\
B [data-revel-filters]{gap:6px;margin-top:10px}\
B [data-revel-filters] [data-revel-part=filter]{padding:4px 12px;font-size:13px;line-height:20px;\
border-color:color-mix(in srgb,currentColor 22%,transparent)}\
B [data-revel-filters] [data-revel-part=filter].is-active{border-color:currentColor;\
background-color:color-mix(in srgb,currentColor 12%,transparent)}\
B mark,mark[data-revel-search-mark]{background-color:color-mix(in srgb,var(--rv-search-mark,#facc15) 35%,transparent);color:inherit;border-radius:3px}\
mark[data-revel-search-mark].is-current{background-color:var(--rv-search-mark,#facc15)}\
B[data-revel-search-look=line] [data-revel-part=field]{padding:0 2px;border-width:0 0 1.5px;border-radius:0;box-shadow:none}\
B[data-revel-search-look=pill] [data-revel-part=field]{border-color:transparent;border-radius:999px;\
background-color:color-mix(in srgb,currentColor 6%,transparent)}\
B [data-revel-part=open]{display:none}\
B[data-revel-search-look=window]{width:auto}\
B[data-revel-search-look=window] [data-revel-part=open]{display:inline-flex;align-items:center;gap:8px;height:38px;padding:0 10px 0 12px;\
border:1px solid color-mix(in srgb,currentColor 22%,transparent);border-radius:10px;background:none;color:inherit;font:inherit;\
font-size:14px;cursor:pointer}\
B[data-revel-search-look=window] [data-revel-part=open] svg{width:16px;height:16px;opacity:.7}\
B[data-revel-search-look=window] [data-revel-part=panel]{display:none}\
B[data-revel-search-look=window].is-open [data-revel-part=panel]{display:block;position:fixed;left:50%;top:12vh;z-index:2147483001;\
width:min(640px,calc(100vw - 32px));transform:translateX(-50%);border-radius:16px;background-color:var(--rv-search-bg,Canvas);\
box-shadow:0 30px 80px rgba(15,23,42,.35);overflow:hidden;animation:rv-search-in .18s cubic-bezier(.22,1,.36,1)}\
B[data-revel-search-look=window].is-open::before{content:\"\";position:fixed;inset:0;z-index:2147483000;background-color:rgba(15,23,42,.45)}\
B[data-revel-search-look=window] [data-revel-part=field]{height:56px;border-width:0 0 1px;border-radius:0;box-shadow:none}\
B[data-revel-search-look=window] [data-revel-part=results]{position:static;max-height:60vh;border:0;border-radius:0;box-shadow:none;animation:none}\
B[data-revel-search-look=window] [data-revel-filters]{padding:12px 14px 4px}",
    ),
    (
        "locales",
        "B{display:flex;align-items:center;gap:12px}B [data-revel-part=link]{color:inherit;text-decoration:none;opacity:.6}\
B [data-revel-part=link][aria-current=page]{opacity:1;font-weight:600}",
    ),
];

/// Règles d'une nature d'élément : chaque sélecteur (séparé par `}`) mis à priorité nulle.
fn base_css(kind: &str, rules: &str) -> String {
    let root = format!("[data-revel-base=\"{kind}\"]");
    let mut out = String::new();
    // `@media (…){…}` : sélecteurs intérieurs traités de même.
    let mut rest = rules;
    while !rest.is_empty() {
        if let Some(r) = rest.strip_prefix("@media") {
            let open = r.find('{').unwrap_or(0);
            let cond = &r[..open];
            // Fin du bloc : l'accolade qui ferme `@media` (deux accolades de suite).
            let body_end = r.find("}}").map(|i| i + 1).unwrap_or(r.len());
            let inner = &r[open + 1..body_end];
            out.push_str(&format!("@media{cond}{{{}}}", base_css(kind, inner)));
            rest = r.get(body_end + 1..).unwrap_or("");
            continue;
        }
        let Some(end) = rest.find('}') else { break };
        let rule = &rest[..=end];
        if let Some(open) = rule.find('{') {
            let sel = rule[..open].replace('B', &root);
            // Partie ajoutée (`::before`, `::after`, `::-webkit-…`) : hors de `:where()`, qui ne
            // l'accepte pas.
            let (sel, pseudo) = match sel.rfind("::") {
                Some(i) if !sel[i..].contains(',') => (sel[..i].to_string(), sel[i..].to_string()),
                _ => (sel, String::new()),
            };
            out.push_str(&format!(":where({sel}){pseudo}{}", &rule[open..]));
        }
        rest = &rest[end + 1..];
    }
    out
}

/// Règles des outils employés par la page.
fn css(html: &str) -> String {
    let mut out: String = TOOLS
        .iter()
        .filter(|(attr, _)| html.contains(attr))
        .map(|(_, css)| *css)
        .collect();
    for (kind, rules) in BASES {
        if html.contains(&format!("data-revel-base=\"{kind}\"")) {
            out.push_str(&base_css(kind, rules));
        }
    }
    out
}

/// Feuille ajoutée au début de `<head>` (avant celles du site).
pub fn wire(html: String) -> String {
    let rules = css(&html);
    put(html, rules)
}

fn put(html: String, rules: String) -> String {
    if rules.is_empty() {
        return html;
    }
    let tag = format!("<style data-revel-tools>{rules}</style>");
    // `<head>` peut porter des attributs (repères du canevas).
    let open = html
        .find("<head>")
        .or_else(|| html.find("<head "))
        .and_then(|i| html[i..].find('>').map(|j| i + j + 1));
    match open {
        Some(i) => format!("{}{tag}{}", &html[..i], &html[i..]),
        None => html,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn styles_des_outils() {
        let page = "<html><head><link rel=\"stylesheet\" href=\"/s.css\"></head><body><div data-revel-track>x</div></body></html>".to_string();
        let out = wire(page);
        let s = out.find("data-revel-tools").unwrap();
        assert!(s < out.find("/s.css").unwrap() && out.contains(":where([data-revel-track])"));
        let plain = "<html><head></head><body></body></html>".to_string();
        assert_eq!(wire(plain.clone()), plain);
        let canvas = wire(
            "<html><head data-rv=\"h\"></head><body><div data-revel-track></div></body></html>"
                .into(),
        );
        assert!(canvas.starts_with("<html><head data-rv=\"h\"><style data-revel-tools>"));
        // Diaporama en fondu (D-244) : diapositives superposées avant le script ; sans fondu, la
        // règle ne vise rien.
        let fade = wire(
            "<html><head></head><body><section data-revel-slider=\"autoplay=6 fade=1.4\"><div data-revel-track><img><img></div></section></body></html>".into(),
        );
        assert!(fade.contains(
            ":where([data-revel-slider*=\"fade\"] [data-revel-track]>:not(:first-child)){opacity:0}"
        ));
        let t = fade.find("[data-revel-track]){overflow-x").unwrap();
        assert!(
            t < fade.find("grid-template:100%/100%").unwrap(),
            "après la piste"
        );
        // Points réglés (D-247) : règle des variables seulement là où il y a des points.
        let dots = wire(
            "<html><head></head><body><section data-revel-slider style=\"--rv-dot: 8px\"><div data-revel-dots></div></section></body></html>".into(),
        );
        assert!(dots.contains("width:var(--rv-dot-on,var(--rv-dot,8px))"));
        assert!(!fade.contains("--rv-dot-on"));
    }

    #[test]
    fn allure_propre_des_elements_ajoutes() {
        let css = base_css(
            "navbar",
            BASES.iter().find(|(k, _)| *k == "navbar").unwrap().1,
        );
        assert!(css.starts_with(":where([data-revel-base=\"navbar\"]){position:relative"));
        assert!(css.contains("@media (max-width:767px){:where([data-revel-base=\"navbar\"]:not([data-revel-collapse]) [data-revel-part=toggle]){display:block}"));
        assert!(css.contains(
            ":where([data-revel-base=\"navbar\"]:not([data-revel-collapse]).is-open [data-revel-part=menu]){display:flex}}"
        ));
        // Chaque nature : des règles bien formées, rien hors de `:where`.
        for (kind, rules) in BASES {
            let c = base_css(kind, rules);
            assert_eq!(c.matches('{').count(), c.matches('}').count(), "{kind}");
            assert!(
                !c.contains("B{") && !c.contains("B ") && !c.contains("B>"),
                "{kind}"
            );
        }
        // Volet d'accordéon : contenu qui glisse, hors de `:where` pour la partie ajoutée.
        let acc = base_css(
            "accordion-group",
            BASES
                .iter()
                .find(|(k, _)| *k == "accordion-group")
                .unwrap()
                .1,
        );
        assert!(acc.contains("@media (prefers-reduced-motion:no-preference){:where([data-revel-base=\"accordion-group\"]>details:not(:has(>:not(summary)~:not(summary))))::details-content{display:grid;"));
        assert!(acc.contains(")::details-content{grid-template-rows:1fr}"));
        let page = "<html><head></head><body><div data-revel-base=\"grid\">x</div></body></html>"
            .to_string();
        assert!(wire(page).contains(":where([data-revel-base=\"grid\"]){display:grid"));
    }
}
