//! Défilement (D-110) : défilement doux du site et barres de progression.
//!
//! - **Défilement doux** (`settings.smooth_scroll`, comme Lenis ; sauf appareils Apple) : la molette fixe une cible ;
//!   la page, ou le conteneur qui défile sous le pointeur (colonnes à défilement propre), glisse
//!   vers elle image après image. Clavier, barre de défilement et toucher gardent leur
//!   comportement ; un élément `data-revel-no-smooth` (carte, liste à défilement propre) est
//!   laissé au navigateur ; coupé pour les visiteurs qui demandent moins de mouvement.
//! - **Barre de progression** (`data-revel-progress`) : la largeur de ses enfants (le
//!   remplissage) suit, de 0 à 100 %, le défilement de la page (`page`) ou du premier conteneur
//!   qui défile autour de lui (`parent`, par défaut ; la page s'il n'y en a pas). Aucune variable
//!   CSS : couleur, hauteur, arrondi et transition du remplissage se règlent dans Styles.
//!
//! - **Section affichée** (`data-revel-spy`, D-111) : dans l'élément (navigation), le lien vers
//!   la section de la page en cours de lecture reçoit la classe `is-active` (état « Actif » des
//!   styles), et l'élément l'attribut `data-revel-section="<id de la section>"`. La section en
//!   cours est la dernière dont le haut a passé les 40 % de la fenêtre (la première sinon) ;
//!   suit aussi les colonnes à défilement propre.
//!
//! Scripts courts, écrits dans la page ; pas dans le canevas de l'éditeur (barre à 0).

/// Script du défilement doux (comme Lenis) : position animée gardée en nombre décimal (jamais relue
/// arrondie, sinon la fin du mouvement rampe pixel par pixel), amortissement selon le temps écoulé
/// (même vitesse à 60, 120 ou 144 images par seconde, images sautées comprises), limites relues à
/// chaque image (contenu qui grandit). Liens vers une section de la page : même glissement, dans la colonne à défilement propre qui la contient le cas échéant. Pavé tactile (petits pas décimaux, déjà amortis par le
/// système) : laissé au navigateur, pour ne pas ajouter une seconde inertie. Un défilement venu
/// d'ailleurs (barre, clavier, ancre) arrête l'animation.
const SMOOTH: &str = concat!(
    "<style>html.rv-smooth,html.rv-smooth *{scroll-behavior:auto!important}</style>",
    "<script>(function(w,d){if(w.matchMedia&&matchMedia(\"(prefers-reduced-motion: reduce)\").matches)return;",
    // Appareils Apple : pavé tactile et Magic Mouse donnent déjà un défilement amorti, et Chrome
    // y envoie des pas entiers, indiscernables d'une molette (inertie ajoutée, sauts) : navigateur.
    "var N=navigator,P=(N.userAgentData&&N.userAgentData.platform)||N.platform||\"\";if(/Mac|iPhone|iPad|iPod/i.test(P))return;",
    "d.documentElement.classList.add(\"rv-smooth\");var M=new Map(),run=false,prev=0,K=7.5;",
    "function max(e){return e.scrollHeight-e.clientHeight}",
    "function scrolls(e){var o=getComputedStyle(e).overflowY;return(o===\"auto\"||o===\"scroll\")&&max(e)>1}",
    "function can(e,y){var o=getComputedStyle(e).overflowY;return(o===\"auto\"||o===\"scroll\")&&max(e)>1&&(y>0?e.scrollTop<max(e)-1:e.scrollTop>0)}",
    "function find(t,y){for(var e=t&&t.nodeType===1?t:t&&t.parentElement;e&&e!==d.body&&e!==d.documentElement;e=e.parentElement){",
    "if(e.hasAttribute(\"data-revel-no-smooth\")||/^(TEXTAREA|SELECT)$/.test(e.tagName))return null;if(can(e,y))return e}",
    "return d.scrollingElement||d.documentElement}",
    "function step(now){var dt=Math.min(.05,Math.max(.001,(now-prev)/1000));prev=now;var a=1-Math.exp(-K*dt);",
    "M.forEach(function(s,e){if(Math.abs(e.scrollTop-s.set)>2){M.delete(e);return}",
    "s.t=Math.max(0,Math.min(max(e),s.t));s.c+=(s.t-s.c)*a;if(Math.abs(s.t-s.c)<.4)s.c=s.t;",
    "e.scrollTop=s.c;s.set=e.scrollTop;if(s.c===s.t)M.delete(e)});",
    "if(M.size)requestAnimationFrame(step);else run=false}",
    "w.addEventListener(\"wheel\",function(v){if(v.ctrlKey||v.defaultPrevented||Math.abs(v.deltaX)>Math.abs(v.deltaY))return;",
    "var y=v.deltaY*(v.deltaMode===1?40:v.deltaMode===2?innerHeight:1);",
    // Pavé tactile : pas décimaux et petits ; défilement du navigateur, état oublié.
    "if(v.deltaMode===0&&y%1!==0&&Math.abs(y)<50){M.clear();return}",
    "var e=find(v.target,y);if(!e)return;",
    "var s=M.get(e);if(!s){s={t:e.scrollTop,c:e.scrollTop,set:e.scrollTop};M.set(e,s)}",
    "s.t=Math.max(0,Math.min(max(e),s.t+y));v.preventDefault();",
    "go()},{passive:false});",
    "function go(){if(!run){run=true;prev=performance.now();requestAnimationFrame(step)}}",
    // Liens vers une section de la page : même glissement (sinon le saut serait sec).
    "d.addEventListener(\"click\",function(v){if(v.defaultPrevented||v.button||v.metaKey||v.ctrlKey||v.shiftKey||v.altKey)return;",
    "var a=v.target.closest&&v.target.closest(\"a[href*='#']\");if(!a||a.target===\"_blank\")return;var u=new URL(a.href,location.href);",
    "if(u.origin!==location.origin||u.pathname!==location.pathname||u.search!==location.search||u.hash.length<2)return;",
    "var t=d.getElementById(decodeURIComponent(u.hash.slice(1)));if(!t)return;var R=d.scrollingElement||d.documentElement,e=R,y;",
    // Cible dans une colonne à défilement propre : c'est la colonne qui glisse (la page ne bouge
    // pas) ; cible qui défile elle-même (la colonne visée par son identifiant) : remise en haut.
    "if(t!==R&&t!==d.body&&scrolls(t)){e=t;y=0}else{for(var p=t.parentElement;p&&p!==d.body&&p!==R;p=p.parentElement)if(scrolls(p)){e=p;break}",
    "y=e.scrollTop+t.getBoundingClientRect().top-(e===R?0:e.getBoundingClientRect().top+e.clientTop)-(parseFloat(getComputedStyle(t).scrollMarginTop)||0)}",
    "var s=M.get(e);if(!s){s={t:e.scrollTop,c:e.scrollTop,set:e.scrollTop};M.set(e,s)}",
    "s.t=Math.max(0,Math.min(max(e),y));v.preventDefault();",
    "if(location.hash!==u.hash)history.pushState(null,\"\",u.hash);go()})})(window,document)</script>",
);

/// Script des barres de progression.
const PROGRESS: &str = concat!(
    "<script>(function(w,d){function box(el){if(el.getAttribute(\"data-revel-progress\")!==\"page\")",
    "for(var e=el.parentElement;e&&e!==d.body;e=e.parentElement){var o=getComputedStyle(e).overflowY;",
    "if(o===\"auto\"||o===\"scroll\")return e}return null}",
    "function init(){[].forEach.call(d.querySelectorAll(\"[data-revel-progress]\"),function(el){",
    "var c=box(el),p=-1,q=false;function u(){q=false;var r=d.documentElement,",
    "top=c?c.scrollTop:w.scrollY,max=c?c.scrollHeight-c.clientHeight:r.scrollHeight-w.innerHeight,",
    "v=max>0?Math.min(1,Math.max(0,top/max)):0;if(v!==p){p=v;for(var k=el.children,i=0;i<k.length;i++)k[i].style.width=(v*100).toFixed(2)+\"%\"}}",
    "function o(){if(!q){q=true;requestAnimationFrame(u)}}(c||w).addEventListener(\"scroll\",o,{passive:true});",
    "w.addEventListener(\"resize\",o);u()})}",
    "if(d.readyState===\"loading\")d.addEventListener(\"DOMContentLoaded\",init);else init()})(window,document)</script>",
);

/// Script des navigations qui suivent la section affichée.
const SPY: &str = concat!(
    "<script>(function(w,d){function init(){[].forEach.call(d.querySelectorAll(\"[data-revel-spy]\"),function(el){",
    "var L=[].filter.call(el.querySelectorAll(\"a[href*='#']\"),function(a){var u=new URL(a.href,location.href);",
    "return u.pathname===location.pathname&&u.hash.length>1&&d.getElementById(decodeURIComponent(u.hash.slice(1)))});",
    "if(!L.length)return;var S=L.map(function(a){return d.getElementById(decodeURIComponent(new URL(a.href,location.href).hash.slice(1)))}),",
    "cur=null,q=false;function u(){q=false;var i=0,lim=w.innerHeight*.4;S.forEach(function(s,k){var r=s.getBoundingClientRect();",
    "if(r.height&&r.top<=lim)i=k});if(i===cur)return;cur=i;L.forEach(function(a,k){a.classList.toggle(\"is-active\",S[k]===S[i])});",
    "el.setAttribute(\"data-revel-section\",S[i].id)}function o(){if(!q){q=true;requestAnimationFrame(u)}}",
    "d.addEventListener(\"scroll\",o,{passive:true,capture:true});w.addEventListener(\"resize\",o);u()})}",
    "if(d.readyState===\"loading\")d.addEventListener(\"DOMContentLoaded\",init);else init()})(window,document)</script>",
);

/// Script du sélecteur de langue (outil « Sélecteur de langue », liens `hreflang`) : en changeant de
/// langue, la page reprend au même endroit (demande du 12/12/2026). Au clic, chaque zone qui défile (la
/// page, une colonne à défilement propre) note l'élément visible en haut — chemin d'éléments depuis la zone,
/// même gabarit dans toutes les langues — et la part de sa hauteur déjà passée ; la page de l'autre langue
/// remet cet élément au même endroit (textes traduits de hauteurs différentes), à défaut la même
/// proportion. Rien si le visiteur a déjà défilé, après 15 s, ou vers une autre page. `sessionStorage` :
/// rien ne quitte le navigateur. Un seul exemplaire par page (`__rvLangKeep`).
const KEEP: &str = concat!(
    "<script>(function(w,d){if(w.__rvLangKeep)return;w.__rvLangKeep=1;var K=\"rv-lang-keep\",ss;try{ss=w.sessionStorage;ss.getItem(K)}catch(e){return}",
    "function R(){return d.scrollingElement||d.documentElement}",
    "function scr(e){var o=getComputedStyle(e).overflowY;return(o===\"auto\"||o===\"scroll\")&&e.scrollHeight-e.clientHeight>1}",
    "function top0(s){return s===R()?0:s.getBoundingClientRect().top+s.clientTop}",
    "function path(e,root){var p=[];while(e&&e!==root){var i=0,s=e;while((s=s.previousElementSibling))i++;p.unshift(i);e=e.parentElement}return e===root?p:null}",
    "function at(root,p){var e=root;for(var i=0;i<p.length&&e;i++)e=e.children[p[i]];return e||null}",
    "function base(s){return s===R()?d.body:s}",
    // Élément en haut de la zone visible (descente dans les enfants qui couvrent la ligne du haut ;
    // éléments fixés ou collés ignorés).
    "function anchor(s){var y=top0(s)+1,e=base(s),best=null;for(var g=0;g<64&&e;g++){var n=null;",
    "for(var c=e.firstElementChild;c;c=c.nextElementSibling){var q=getComputedStyle(c).position;if(q===\"fixed\"||q===\"sticky\")continue;",
    "var r=c.getBoundingClientRect();if(r.height>0&&r.top<=y&&r.bottom>y){n=c;break}}if(!n)break;best=n;e=n}return best}",
    "function save(){var Z=[R()].concat([].filter.call(d.querySelectorAll(\"body *\"),function(e){return e.scrollTop>0&&scr(e)}));",
    "return Z.map(function(s){var a=anchor(s),r=a&&a.getBoundingClientRect(),m=s.scrollHeight-s.clientHeight;",
    "return{s:s===R()?null:path(s,d.documentElement),a:a?path(a,base(s)):null,f:a&&r.height?(top0(s)+1-r.top)/r.height:0,m:m>0?s.scrollTop/m:0}})}",
    "d.addEventListener(\"click\",function(v){if(v.button||v.metaKey||v.ctrlKey||v.shiftKey||v.altKey)return;",
    "var a=v.target.closest&&v.target.closest(\"a[hreflang]\");if(!a||a.target===\"_blank\")return;var u=new URL(a.href,location.href);",
    "if(u.origin!==location.origin||u.pathname===location.pathname)return;try{ss.setItem(K,JSON.stringify({to:u.pathname,at:Date.now(),L:save()}))}catch(e){}},true);",
    "var st=null;try{st=JSON.parse(ss.getItem(K)||\"null\")}catch(e){}if(!st)return;ss.removeItem(K);",
    "if(st.to!==location.pathname||Date.now()-st.at>15000||location.hash.length>1)return;if(\"scrollRestoration\"in history)history.scrollRestoration=\"manual\";",
    "var moved=false;[\"wheel\",\"touchstart\",\"keydown\",\"mousedown\"].forEach(function(t){w.addEventListener(t,function(){moved=true},{passive:true,capture:true})});",
    "function put(){if(moved)return;st.L.forEach(function(x){var s=x.s?at(d.documentElement,x.s):R();if(!s)return;",
    "var a=x.a&&at(base(s),x.a),m=s.scrollHeight-s.clientHeight,v;if(a){var r=a.getBoundingClientRect();v=s.scrollTop+r.top+x.f*r.height-top0(s)-1}else v=x.m*m;",
    "v=Math.max(0,Math.min(m,Math.round(v)));if(s.scrollTo)s.scrollTo({top:v,behavior:\"instant\"});else s.scrollTop=v})}",
    "if(d.readyState===\"loading\")d.addEventListener(\"DOMContentLoaded\",put);else put();",
    "w.addEventListener(\"load\",function(){put();setTimeout(put,250)})})(window,document)</script>",
);

/// La page contient un sélecteur de langue (lien `hreflang` vers la même page dans une autre langue).
pub fn uses_locale_switch(html: &str) -> bool {
    static LINK: std::sync::LazyLock<regex::Regex> = std::sync::LazyLock::new(|| {
        regex::Regex::new(r#"(?i)<a\b[^>]*\shreflang\s*="#).expect("regex")
    });
    let body = html.find("<body").map_or(html, |i| &html[i..]);
    LINK.is_match(body)
}

/// La page contient une navigation qui suit la section affichée.
pub fn uses_spy(html: &str) -> bool {
    html.contains(" data-revel-spy")
}

/// La page contient une barre de progression.
pub fn uses_progress(html: &str) -> bool {
    html.contains(" data-revel-progress")
}

/// Page du site : scripts du défilement doux (`smooth`), des barres de progression, des navigations
/// qui suivent la section et du sélecteur de langue (position gardée) ajoutés
/// avant `</head>` (pas dans le canevas : `scripts` faux).
pub fn wire(html: String, smooth: bool, scripts: bool) -> String {
    if !scripts {
        return html;
    }
    let mut code = String::new();
    if smooth {
        code.push_str(SMOOTH);
    }
    if uses_progress(&html) {
        code.push_str(PROGRESS);
    }
    if uses_spy(&html) {
        code.push_str(SPY);
    }
    if uses_locale_switch(&html) {
        code.push_str(KEEP);
    }
    if code.is_empty() {
        html
    } else {
        crate::insert_before(&html, "</head>", &code, false)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defilement_doux_et_progression() {
        let page = "<html><head></head><body><p>a</p></body></html>".to_string();
        assert_eq!(wire(page.clone(), false, true), page);
        let out = wire(page.clone(), true, true);
        assert!(out.contains("prefers-reduced-motion") && out.contains("\"wheel\""));
        // Appareils Apple : défilement du navigateur.
        assert!(out.contains("Mac|iPhone|iPad|iPod"));
        assert!(!out.contains("--revel-progress"));
        assert_eq!(wire(page.clone(), true, false), page);
        let bar = "<html><head></head><body><div data-revel-progress=\"parent\"><div></div></div></body></html>"
            .to_string();
        let out = wire(bar.clone(), false, true);
        assert!(out.contains("style.width") && !out.contains("\"wheel\""));
        assert!(out.find("<script>").unwrap() < out.find("</head>").unwrap());
        assert_eq!(wire(bar.clone(), true, false), bar);
        let nav = "<html><head></head><body><nav data-revel-spy=\"section\"><a href=\"#a\">A</a></nav><section id=\"a\"></section></body></html>"
            .to_string();
        let out = wire(nav.clone(), false, true);
        assert!(
            out.contains("data-revel-section")
                && out.contains("is-active")
                && !out.contains("--revel-progress")
        );
        assert_eq!(wire(nav.clone(), false, false), nav);
        // Sélecteur de langue : position gardée ; les liens `hreflang` de l'en-tête n'y suffisent pas.
        let langs = "<html><head><link rel=\"alternate\" hreflang=\"fr\" href=\"/fr/\"></head><body><nav><a href=\"/fr/\" hreflang=\"fr\">FR</a></nav></body></html>"
            .to_string();
        let out = wire(langs.clone(), false, true);
        assert!(
            out.contains("__rvLangKeep")
                && out.contains("a[hreflang]")
                && out.contains("sessionStorage")
        );
        assert_eq!(out.matches("__rvLangKeep=1").count(), 1);
        let head_only = "<html><head><link rel=\"alternate\" hreflang=\"fr\" href=\"/fr/\"></head><body><p>a</p></body></html>"
            .to_string();
        assert_eq!(wire(head_only.clone(), false, true), head_only);
        assert_eq!(wire(langs.clone(), false, false), langs);
    }
}
