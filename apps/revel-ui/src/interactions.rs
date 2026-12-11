//! Panneau Interactions (6.1) : animations prêtes à l'emploi de l'élément sélectionné, à l'image
//! des effets de Framer. Un attribut par moment (`data-revel-appear`, `-text`, `-hover`, `-press`,
//! `-loop`, `-scroll`) : l'animation choisie puis les réglages qui diffèrent des valeurs par
//! défaut (`up dur=0.8 replay`). Le script du site (`revel-render/src/animations.js`) les lit ;
//! le même script, chargé dans l'interface, anime les vignettes des animations au survol, et dans
//! le canevas joue l'aperçu.

use crate::editor::Ed;
use crate::{Ui, icons};
use leptos::prelude::*;
use revel_edit::{Command, Target, statefx};
use revel_model::Node;

/// Moment d'animation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Family {
    Appear,
    Text,
    Hover,
    Press,
    Loop,
    Scroll,
    /// Devenu actif (onglet, filtre, interrupteur).
    Active,
}

pub const FAMILIES: [Family; 7] = [
    Family::Appear,
    Family::Text,
    Family::Hover,
    Family::Press,
    Family::Loop,
    Family::Scroll,
    Family::Active,
];

/// Réglage proposé.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Setting {
    Trigger,
    Split,
    Dur,
    Delay,
    Ease,
    Dist,
    Stagger,
    Amount,
    Mirror,
    Dir,
    Pause,
    Replay,
    /// Suivre le curseur : à l'opposé du pointeur (second halo en miroir).
    Opposite,
    /// Défilement : vitesse (px/s).
    Speed,
    /// Défilement : bords estompés (px).
    Fade,
    /// Palettes (horloge de gare) : texte affiché avant de tourner (D-172).
    From,
}

impl Family {
    pub fn id(self) -> &'static str {
        match self {
            Family::Appear => "appear",
            Family::Text => "text",
            Family::Hover => "hover",
            Family::Press => "press",
            Family::Loop => "loop",
            Family::Scroll => "scroll",
            Family::Active => "active",
        }
    }
    pub fn attr(self) -> String {
        format!("data-revel-{}", self.id())
    }
    fn key(self) -> &'static str {
        match self {
            Family::Appear => "anim-appear",
            Family::Text => "anim-text",
            Family::Hover => "anim-hover",
            Family::Press => "anim-press",
            Family::Loop => "anim-loop",
            Family::Scroll => "anim-scroll",
            Family::Active => "anim-active",
        }
    }
    fn help(self) -> &'static str {
        match self {
            Family::Appear => "anim-appear-help",
            Family::Text => "anim-text-help",
            Family::Hover => "anim-hover-help",
            Family::Press => "anim-press-help",
            Family::Loop => "anim-loop-help",
            Family::Scroll => "anim-scroll-help",
            Family::Active => "anim-active-help",
        }
    }
    /// Animations proposées, dans l'ordre de la grille.
    pub fn presets(self) -> &'static [&'static str] {
        match self {
            Family::Appear => &[
                "fade", "up", "down", "left", "right", "zoom-in", "zoom-out", "blur", "pop",
                "flip", "rotate", "reveal", "unveil",
            ],
            Family::Text => &["fade", "up", "blur", "pop", "flip", "typewriter", "flap"],
            Family::Hover => &[
                "grow",
                "shrink",
                "lift",
                "shadow",
                "dim",
                "tilt",
                "brighten",
                "underline",
                "follow",
            ],
            Family::Press => &["press", "squish", "push"],
            Family::Loop => &[
                "spin",
                "pulse",
                "float",
                "swing",
                "shake",
                "blink",
                "bounce",
                "heartbeat",
                "ticker",
            ],
            Family::Scroll => &[
                "parallax", "fade-in", "zoom-in", "rotate", "slide-x", "fade-out", "drops",
                "custom",
            ],
            Family::Active => &["pop", "jump", "shake", "flash", "spin"],
        }
    }
    /// Réglages montrés pour une animation.
    fn settings(self, preset: &str) -> Vec<Setting> {
        use Setting::*;
        match self {
            Family::Appear => {
                let mut v = vec![Trigger, Dur, Delay, Ease];
                if matches!(preset, "up" | "down" | "left" | "right" | "rotate") {
                    v.push(Dist);
                }
                v.extend([Stagger, Replay]);
                v
            }
            Family::Text if preset == "typewriter" => vec![Trigger, Stagger, Delay, Replay],
            Family::Text if preset == "flap" => vec![From, Trigger, Dur, Stagger, Delay, Replay],
            Family::Text => vec![Split, Trigger, Dur, Stagger, Delay, Ease, Replay],
            Family::Hover if preset == "follow" => vec![Dur, Ease, Opposite],
            Family::Hover => vec![Dur, Ease, Amount],
            Family::Press => vec![Dur, Amount],
            Family::Loop => match preset {
                "ticker" => vec![Speed, Dir, Pause, Fade],
                "spin" => vec![Dur, Delay, Mirror],
                "pulse" | "float" | "swing" | "blink" => vec![Dur, Delay, Ease, Amount, Mirror],
                _ => vec![Dur, Delay, Amount],
            },
            Family::Scroll if preset == "drops" => vec![Dur],
            // Défilement libre : réglages propres (`custom_scroll`, D-212).
            Family::Scroll if preset == "custom" => Vec::new(),
            Family::Scroll => vec![Amount],
            Family::Active => vec![Dur, Ease, Amount],
        }
    }
}

/// Valeur par défaut d'un réglage (comme le script du site).
fn default_of(f: Family, preset: &str, key: &str) -> Option<&'static str> {
    let special = match (f, preset, key) {
        (Family::Appear | Family::Text, "pop", "ease") => Some("bounce"),
        (Family::Text, "typewriter", "split") => Some("chars"),
        (Family::Text, "typewriter", "stagger") => Some("0.05"),
        (Family::Text, "flap", "split") => Some("chars"),
        (Family::Text, "flap", "stagger") => Some("0.06"),
        (Family::Text, "flap", "dur") => Some("0.6"),
        (Family::Loop, "spin", "dur") => Some("4"),
        (Family::Loop, "spin", "ease") => Some("linear"),
        (Family::Loop, "shake", "dur") => Some("0.8"),
        (Family::Loop, "blink" | "bounce", "dur") => Some("1.2"),
        (Family::Loop, "heartbeat", "dur") => Some("1.6"),
        (Family::Loop, "ticker", "dur") => Some("20"),
        (Family::Loop, "ticker", "dir") => Some("left"),
        (Family::Loop, "ticker", "speed") => Some("60"),
        (Family::Loop, "ticker", "fade") => Some("0"),
        (Family::Loop, "pulse" | "float" | "swing" | "blink", "mirror") => Some("on"),
        (Family::Loop, _, "mirror") => Some("off"),
        (Family::Hover, "follow", "dur") => Some("1.2"),
        (Family::Scroll, "drops", "dur") => Some("1"),
        _ => None,
    };
    if special.is_some() {
        return special;
    }
    match (f, key) {
        (Family::Appear, "dur") => Some("0.6"),
        (Family::Appear, "dist") => Some("32"),
        (Family::Appear, "stagger") => Some("0"),
        (Family::Text, "dur") => Some("0.5"),
        (Family::Text, "split") => Some("words"),
        (Family::Hover, "dur") => Some("0.25"),
        (Family::Press, "dur") => Some("0.12"),
        (Family::Active, "dur") => Some("0.25"),
        (Family::Active, "ease") => Some("bounce"),
        (Family::Loop, "dur") => Some("2"),
        (Family::Loop, "ease") => Some("ease"),
        (_, "delay") => Some("0"),
        (_, "ease") => Some("smooth"),
        (_, "trigger") => Some("view"),
        (_, "amount") => Some("100"),
        _ => None,
    }
}

/// Décalage par défaut d'un texte selon sa découpe.
fn text_stagger(split: &str) -> &'static str {
    match split {
        "chars" => "0.03",
        "lines" => "0.12",
        _ => "0.06",
    }
}

/// Valeur d'un attribut : animation, réglages (`clé=valeur`) et drapeaux (`replay`).
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Anim {
    pub preset: String,
    pub opts: Vec<(String, Option<String>)>,
}

impl Anim {
    pub fn parse(v: &str) -> Anim {
        let mut it = v.split_whitespace();
        let preset = it.next().unwrap_or_default().to_string();
        let opts = it
            .map(|t| match t.split_once('=') {
                Some((k, v)) => (k.to_string(), Some(v.to_string())),
                None => (t.to_string(), None),
            })
            .collect();
        Anim { preset, opts }
    }
    pub fn write(&self) -> String {
        let mut s = self.preset.clone();
        for (k, v) in &self.opts {
            s.push(' ');
            s.push_str(k);
            if let Some(v) = v {
                s.push('=');
                s.push_str(v);
            }
        }
        s
    }
    fn get(&self, k: &str) -> Option<&str> {
        self.opts
            .iter()
            .find(|(x, _)| x == k)
            .map(|(_, v)| v.as_deref().unwrap_or(""))
    }
    fn has(&self, k: &str) -> bool {
        self.opts.iter().any(|(x, _)| x == k)
    }
    /// Réglage écrit, ou retiré (`None`, ou valeur par défaut).
    fn set(&mut self, f: Family, k: &str, v: Option<String>) {
        let v = v.filter(|v| Some(v.as_str()) != self.fallback(f, k).as_deref());
        match self.opts.iter().position(|(x, _)| x == k) {
            Some(i) => match v {
                Some(v) => self.opts[i].1 = Some(v),
                None => {
                    self.opts.remove(i);
                }
            },
            None => {
                if let Some(v) = v {
                    self.opts.push((k.to_string(), Some(v)));
                }
            }
        }
    }
    fn flag(&mut self, k: &str, on: bool) {
        self.opts.retain(|(x, _)| x != k);
        if on {
            self.opts.push((k.to_string(), None));
        }
    }
    fn fallback(&self, f: Family, k: &str) -> Option<String> {
        if f == Family::Text
            && k == "stagger"
            && !matches!(self.preset.as_str(), "typewriter" | "flap")
        {
            return Some(text_stagger(self.get("split").unwrap_or("words")).to_string());
        }
        default_of(f, &self.preset, k).map(str::to_string)
    }
    /// Animation changée : réglages qui ne s'y appliquent plus retirés.
    fn with_preset(&self, f: Family, preset: &str) -> Anim {
        let keep: Vec<&str> = f.settings(preset).iter().map(|s| setting_key(*s)).collect();
        let mut a = Anim {
            preset: preset.to_string(),
            opts: self
                .opts
                .iter()
                .filter(|(k, _)| keep.contains(&k.as_str()))
                .cloned()
                .collect(),
        };
        // Valeurs devenues celles par défaut de la nouvelle animation : retirées.
        let opts = a.opts.clone();
        for (k, v) in opts {
            if v.is_some() {
                a.set(f, &k, v);
            }
        }
        a
    }
}

/// Valeur d'une propriété à l'état normal venue des classes partagées de l'élément (toutes sauf
/// sa combinaison, ou sa classe propre).
fn inherited_value(ed: Ed, node: &Node, prop: &str) -> Option<String> {
    let classes = ed
        .doc
        .with_untracked(|d| crate::styles::set_classes(d.as_ref(), node));
    let cands = crate::styles::candidates(&classes);
    let shared = &cands[..cands.len().saturating_sub(1)];
    ed.doc.with_untracked(|d| {
        let d = d.as_ref()?;
        shared.iter().rev().find_map(|sel| {
            crate::styles::find_rule(d, sel, &None).and_then(|r| {
                r.decls
                    .iter()
                    .rev()
                    .find(|x| x.prop == prop)
                    .map(|x| x.value.clone())
            })
        })
    })
}

/// Effet écrit en CSS vu comme une animation d'Interactions (réglages par défaut omis).
fn anim_of(f: Family, fx: &statefx::Fx) -> Anim {
    let mut a = Anim {
        preset: fx.preset.clone(),
        opts: Vec::new(),
    };
    let num = |v: f64| {
        let r = (v * 1000.0).round() / 1000.0;
        format!("{r}")
    };
    a.set(f, "dur", Some(num(fx.dur)));
    a.set(f, "ease", Some(fx.ease.clone()));
    a.set(f, "amount", Some(num(fx.amount)));
    a
}

/// Animation d'Interactions écrite en CSS.
fn fx_of(f: Family, a: &Anim) -> statefx::Fx {
    let mut fx = statefx::Fx::new(f.id(), &a.preset);
    let n = |k: &str| a.get(k).and_then(|v| v.parse::<f64>().ok());
    if let Some(v) = n("amount") {
        fx.amount = v;
    }
    if let Some(v) = n("dur") {
        fx.dur = v;
    }
    if let Some(e) = a.get("ease").filter(|e| !e.is_empty()) {
        fx.ease = e.to_string();
    }
    fx
}

fn setting_key(s: Setting) -> &'static str {
    match s {
        Setting::Trigger => "trigger",
        Setting::Split => "split",
        Setting::Dur => "dur",
        Setting::Delay => "delay",
        Setting::Ease => "ease",
        Setting::Dist => "dist",
        Setting::Stagger => "stagger",
        Setting::Amount => "amount",
        Setting::Mirror => "mirror",
        Setting::Dir => "dir",
        Setting::Pause => "pause",
        Setting::Replay => "replay",
        Setting::Opposite => "opposite",
        Setting::Speed => "speed",
        Setting::Fade => "fade",
        Setting::From => "from",
    }
}

/// Libellé d'une animation.
pub fn preset_key(f: Family, preset: &str) -> String {
    match (f, preset) {
        (Family::Scroll, "zoom-in") => "anim-p-zoom-in-scroll".into(),
        (Family::Scroll, "rotate") => "anim-p-rotate-scroll".into(),
        _ => format!("anim-p-{preset}"),
    }
}

// ------------------------------------------------------------------------------------------------

/// Panneau « Interactions ».
#[component]
pub fn Interactions() -> impl IntoView {
    let ui = expect_context::<Ui>();
    let ed = expect_context::<Ed>();
    // Élément sélectionné : recréé seulement quand la sélection change.
    let target = Memo::new(move |_| ed.selected_target());
    let kind = Memo::new(move |_| {
        let at = target.get()?;
        ed.doc.with(|d| {
            let n = revel_edit::address::node(d.as_ref()?, &at).ok()?;
            Some(match n {
                // Utilisation de composant : animation posée sur son élément racine, sans
                // l'envelopper.
                Node::Element { .. } | Node::Use { .. } => 0u8,
                Node::Image(_) => 1,
                _ => 2,
            })
        })
    });
    view! {
        <div class="interactions panel-pad">
            {move || match (target.get(), kind.get()) {
                (Some(at), Some(0)) => view! { <Families at=at/> }.into_any(),
                (Some(at), Some(1)) => view! {
                    <div class="anim-wrap">
                        <button class="btn btn--small" title=ui.t("anim-wrap-help")
                            on:click=move |_| ed.wrap(ui, at.clone())>{icons::wrap()}{ui.t("anim-wrap")}</button>
                    </div>
                }.into_any(),
                _ => view! { <div class="inspector-empty">{icons::empty_tip(ui.tx("editor-no-selection", &[]), ui.tx("inspector-none", &[]))}</div> }.into_any(),
            }}
        </div>
    }
}

#[component]
fn Families(at: Target) -> impl IntoView {
    let at = StoredValue::new(at);
    view! {
        {FAMILIES.into_iter().map(|f| view! { <FamilySection f=f at=at/> }).collect_view()}
        <DragSection at=at/>
        <ActionsSection at=at/>
    }
}

const TRIGGERS: &[(&str, &str)] = &[
    ("click", "act-trigger-click"),
    ("hover", "act-trigger-hover"),
    ("scroll", "act-trigger-scroll"),
    ("view", "act-trigger-view"),
    ("load", "act-trigger-load"),
];
const ACTS: &[(&str, &str)] = &[
    ("toggle", "act-toggle"),
    ("show", "act-show"),
    ("hide", "act-hide"),
    // Surimpression (D-212) : fenêtre, menu, info-bulle.
    ("overlay", "act-overlay"),
    ("close", "act-close"),
    ("play", "act-play"),
    ("dismiss", "act-dismiss"),
    ("more", "act-more"),
    ("copy", "act-copy"),
    ("share", "act-share"),
    ("random", "act-random"),
    ("spin", "act-spin"),
    ("sound", "act-sound"),
    ("music", "act-music"),
    // Média agrandi ou son fichier ouvert (D-222), aussi dans Styles › Au clic.
    ("zoom", "act-zoom"),
    ("open", "act-open"),
    // Ajouter une classe : en dernier, pas proposé d'abord (audit § 3, D-210).
    ("class", "act-class"),
];

/// Classes et identifiants du site (éléments visés).
/// Classes des éléments qui contiennent `at`, du plus proche au plus lointain.
fn ancestor_classes(d: &revel_model::Site, at: &revel_edit::address::Target) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut cur = at.clone();
    while let Ok((parent, _)) = revel_edit::address::locate(d, &cur) {
        let Some(id) = parent.node else { break };
        cur = revel_edit::address::Target {
            owner: parent.owner,
            node: id,
        };
        if let Ok(Node::Element { attrs, .. }) = revel_edit::address::node(d, &cur) {
            for c in attrs
                .iter()
                .find(|a| a.name == "class")
                .and_then(|a| a.value.as_deref())
                .unwrap_or("")
                .split_whitespace()
            {
                if revel_edit::actions::target_ok(&format!(".{c}")) && !out.iter().any(|x| x == c) {
                    out.push(c.to_string());
                }
            }
        }
    }
    out
}

fn site_targets(d: &revel_model::Site) -> (Vec<String>, Vec<String>) {
    let mut classes: Vec<String> = d
        .style_rules()
        .filter_map(|r| {
            let s = r.selector.trim();
            let c = s.strip_prefix('.')?;
            c.chars()
                .all(|x| x.is_alphanumeric() || x == '-' || x == '_')
                .then(|| c.to_string())
        })
        .collect();
    classes.sort();
    classes.dedup();
    let mut ids = Vec::new();
    for (_, _, body) in d.owners() {
        revel_model::ids::walk(body, &mut |n| {
            if let Node::Element { attrs, .. } = n
                && let Some(v) = attrs
                    .iter()
                    .find(|a| a.name == "id")
                    .and_then(|a| a.value.clone())
                && revel_edit::actions::target_ok(&format!("#{v}"))
            {
                ids.push(v);
            }
        });
    }
    ids.sort();
    ids.dedup();
    (classes, ids)
}

/// Interactions entre éléments (6.3) : déclencheur, action, élément visé (`data-revel-on`).
#[component]
fn ActionsSection(at: StoredValue<Target>) -> impl IntoView {
    use revel_edit::actions::{Act, Rule, Trigger};
    let ui = expect_context::<Ui>();
    let ed = expect_context::<Ed>();
    let value = Memo::new(move |_| {
        let at = at.get_value();
        ed.doc.with(
            |d| match revel_edit::address::node(d.as_ref()?, &at).ok()? {
                Node::Element { attrs, .. } | Node::Use { attrs, .. } => attrs
                    .iter()
                    .find(|a| a.name == "data-revel-on")
                    .and_then(|a| a.value.clone()),
                _ => None,
            },
        )
    });
    let rules = Memo::new(move |_| value.get().map(|v| revel_edit::actions::parse(&v)));
    let write = move |list: Vec<Rule>| {
        let at = at.get_value();
        let cmd = if list.is_empty() {
            Command::RemoveAttr {
                at,
                name: "data-revel-on".into(),
            }
        } else {
            Command::SetAttr {
                at,
                name: "data-revel-on".into(),
                value: Some(revel_edit::actions::write(&list)),
            }
        };
        ed.apply(ui, cmd, false);
    };
    let edit = move |i: usize, f: Box<dyn Fn(&mut Rule)>| {
        let mut l = rules.get_untracked().flatten().unwrap_or_default();
        if let Some(r) = l.get_mut(i) {
            f(r);
        }
        write(l);
    };
    let add = move |_| {
        let mut l = rules.get_untracked().flatten().unwrap_or_default();
        // Nouvelle action : montrer ou cacher (sans classe à écrire, audit § 3, D-210).
        l.push(Rule {
            trigger: Trigger::Click,
            act: Act::Toggle,
            target: "self".into(),
        });
        write(l);
    };
    let targets = Memo::new(move |_| {
        ed.doc
            .with(|d| d.as_ref().map(site_targets).unwrap_or_default())
    });
    // Sans les classes (D-207) : calques de la page visés par leur nom (identifiant posé au choix).
    let layers = Memo::new(move |_| {
        if ui.settings.with(|s| s.classes) {
            return Vec::new();
        }
        crate::layers::named_targets(ui, ed, false)
    });
    // Classes des éléments qui contiennent celui-ci (cible « … qui le contient »).
    let enclosing = Memo::new(move |_| {
        let at = at.get_value();
        ed.doc.with(|d| {
            d.as_ref()
                .map(|d| ancestor_classes(d, &at))
                .unwrap_or_default()
        })
    });
    view! {
        <section class="anim-family act-family" class:is-on=move || value.with(Option::is_some) data-family="actions">
            <header class="anim-head">
                <span class="anim-title" title=ui.t("act-help")>{ui.t("act-title")}</span>
                <button class="icon-btn icon-btn--small anim-add" title=ui.t("act-add") aria-label=ui.t("act-add") on:click=add>{icons::plus()}</button>
            </header>
            {move || match rules.get() {
                None => ().into_any(),
                // Forme écrite à la main : modifiable en texte.
                Some(None) => view! {
                    <input class="input input--mono" prop:value=value.get().unwrap_or_default() on:change=move |e| {
                        let v = event_target_value(&e);
                        let at = at.get_value();
                        ed.apply(ui, if v.trim().is_empty() {
                            Command::RemoveAttr { at, name: "data-revel-on".into() }
                        } else {
                            Command::SetAttr { at, name: "data-revel-on".into(), value: Some(v) }
                        }, false);
                    }/>
                }.into_any(),
                Some(Some(list)) => list.into_iter().enumerate().map(|(i, r)| {
                    let trig = match r.trigger { Trigger::Click => "click", Trigger::Hover => "hover", Trigger::Scroll(_) => "scroll", Trigger::View => "view", Trigger::Load => "load" };
                    let px = match r.trigger { Trigger::Scroll(px) => Some(px), _ => None };
                    let (act, class) = match &r.act {
                        Act::Class(c) => ("class", Some(c.clone())),
                        Act::Toggle => ("toggle", None),
                        Act::Show => ("show", None),
                        Act::Hide => ("hide", None),
                        Act::Play => ("play", None),
                        Act::Dismiss => ("dismiss", None),
                        Act::More => ("more", None),
                        Act::Copy => ("copy", None),
                        Act::Share(_) => ("share", None),
                        Act::Random(_) => ("random", None),
                        Act::Spin(_) => ("spin", None),
                        Act::Sound(_) => ("sound", None),
                        Act::Music(_) => ("music", None),
                        Act::Overlay(_) => ("overlay", None),
                        Act::Close => ("close", None),
                        Act::Zoom(_) => ("zoom", None),
                        Act::Open => ("open", None),
                    };
                    let zoom = match &r.act { Act::Zoom(z) => Some(z.clone()), _ => None };
                    let overlay = match &r.act { Act::Overlay(o) => Some(o.clone()), _ => None };
                    // Déclencheur une fois ouvert ou une fois copié (D-217).
                    let look = match &r.act {
                        Act::Overlay(_) => Some(false),
                        Act::Copy => Some(true),
                        _ => None,
                    };
                    // Sons : fichiers (un pris au hasard) et volume.
                    let sounds = match &r.act {
                        Act::Sound(a) | Act::Music(a) => Some(a.clone()),
                        _ => None,
                    };
                    // Délai (au hasard) ou angle (rotation) réglables.
                    let amount = match &r.act {
                        Act::Random(ms) => Some(("act-random-delay", *ms)),
                        Act::Spin(deg) => Some(("act-spin-deg", *deg)),
                        _ => None,
                    };
                    let target = r.target.clone();
                    let target2 = target.clone();
                    view! {
                        <div class="shadow-card act-card">
                            <div class="ctl-line">
                                <div class="select">
                                    <select class="input" aria-label=ui.t("act-trigger") title=ui.t("act-trigger") on:change=move |e| {
                                        let v = event_target_value(&e);
                                        edit(i, Box::new(move |r| r.trigger = match v.as_str() {
                                            "hover" => Trigger::Hover,
                                            "scroll" => Trigger::Scroll(80),
                                            "view" => Trigger::View,
                                            "load" => Trigger::Load,
                                            _ => Trigger::Click,
                                        }));
                                    }>
                                        {TRIGGERS.iter().map(|(v, k)| view! { <option value=*v selected=*v == trig>{ui.t(k)}</option> }).collect_view()}
                                    </select>
                                </div>
                                <button class="icon-btn icon-btn--small" title=ui.t("act-remove") aria-label=ui.t("act-remove")
                                    on:click=move |_| { let mut l = rules.get_untracked().flatten().unwrap_or_default(); if i < l.len() { l.remove(i); } write(l); }>
                                    {icons::trash()}
                                </button>
                            </div>
                            {px.map(|px| view! {
                                <label class="field">
                                    <span class="label">{ui.t("act-scroll-px")}</span>
                                    <input class="input" type="number" min="0" step="10" prop:value=px.to_string() on:change=move |e| {
                                        let n = event_target_value(&e).trim().parse::<u32>().unwrap_or(0);
                                        edit(i, Box::new(move |r| r.trigger = Trigger::Scroll(n)));
                                    }/>
                                </label>
                            })}
                            <div class="select">
                                <select class="input" aria-label=ui.t("act-action") title=ui.t("act-action") on:change=move |e| {
                                    let v = event_target_value(&e);
                                    edit(i, Box::new(move |r| r.act = match v.as_str() {
                                        "overlay" => {
                                            // Pas l'élément lui-même : le suivant (bouton puis son panneau).
                                            if r.target == "self" { r.target = "next".into(); }
                                            Act::Overlay(revel_edit::actions::Overlay::new(revel_edit::actions::Place::Center))
                                        }
                                        "close" => Act::Close,
                                        // Le média lui-même, agrandi ou ouvert.
                                        "zoom" => { r.target = "self".into(); Act::Zoom(revel_edit::actions::Zoom::default()) }
                                        "open" => { r.target = "self".into(); Act::Open }
                                        "toggle" => Act::Toggle,
                                        "show" => Act::Show,
                                        "hide" => Act::Hide,
                                        "play" => Act::Play,
                                        "dismiss" => Act::Dismiss,
                                        "more" => Act::More,
                                        "copy" => Act::Copy,
                                        "share" => Act::Share("linkedin".into()),
                                        "random" => Act::Random(0),
                                        "spin" => Act::Spin(360),
                                        "sound" => Act::Sound(revel_edit::actions::Audio { urls: Vec::new(), volume: 100 }),
                                        "music" => Act::Music(revel_edit::actions::Audio { urls: Vec::new(), volume: 100 }),
                                        _ => Act::Class("is-open".into()),
                                    }));
                                }>
                                    {ACTS.iter().map(|(v, k)| view! { <option value=*v selected=*v == act title=ui.tx(&format!("{k}-help"), &[])>{ui.t(k)}</option> }).collect_view()}
                                </select>
                            </div>
                            {amount.map(|(k, n)| view! {
                                <label class="field">
                                    <span class="label">{ui.t(k)}</span>
                                    <input class="input" type="number" min="0" step="10" prop:value=n.to_string() on:change=move |e| {
                                        let n = event_target_value(&e).trim().parse::<u32>().unwrap_or(0);
                                        edit(i, Box::new(move |r| r.act = match r.act {
                                            Act::Random(_) => Act::Random(n),
                                            _ => Act::Spin(n),
                                        }));
                                    }/>
                                </label>
                            })}
                            // Réseau du partage.
                            {match &r.act { Act::Share(n) => Some(n.clone()), _ => None }.map(|net| view! {
                                <label class="field">
                                    <span class="label">{ui.t("act-share-net")}</span>
                                    <div class="select">
                                        <select class="input" title=ui.t("act-share-net-help") on:change=move |e| {
                                            let v = event_target_value(&e);
                                            edit(i, Box::new(move |r| r.act = Act::Share(v.clone())));
                                        }>
                                            {revel_edit::actions::NETWORKS.iter().map(|n| view! {
                                                <option value=*n selected=*n == net>{ui.tx(&format!("act-share-{n}"), &[])}</option>
                                            }).collect_view()}
                                        </select>
                                    </div>
                                </label>
                            })}
                            {sounds.map(|a| audio_settings(ui, ed, i, a, edit))}
                            {overlay.map(|o| overlay_settings(ui, ed, i, o, edit))}
                            {zoom.map(|z| crate::mediaclick::zoom_rows(ui, ed, z, move |f| edit(i, Box::new(move |r| {
                                if let Act::Zoom(x) = &mut r.act { f(x) }
                            }))))}
                            {class.map(|c| {
                                // Classes du site proposées (états `is-…` d'abord) ; nom refusé : dit pourquoi.
                                let bad = RwSignal::new(false);
                                let mut names: Vec<String> = ed.doc.with_untracked(|d| {
                                    d.as_ref().map(|d| revel_edit::classes::inventory(d).into_iter().map(|c| c.name).collect()).unwrap_or_default()
                                });
                                names.sort_by_key(|n| (!n.starts_with("is-"), n.clone()));
                                let list_id = format!("act-classes-{i}");
                                view! {
                                <label class="field" class:is-invalid=move || bad.get()>
                                    <span class="label">{ui.t("act-class-name")}</span>
                                    <input class="input input--mono" prop:value=c spellcheck="false" list=list_id.clone()
                                        on:input=move |_| bad.set(false)
                                        on:change=move |e| {
                                        let v = event_target_value(&e).trim().trim_start_matches('.').to_string();
                                        if !v.is_empty() && v.chars().all(|x| x.is_alphanumeric() || x == '-' || x == '_') {
                                            bad.set(false);
                                            edit(i, Box::new(move |r| r.act = Act::Class(v.clone())));
                                        } else {
                                            bad.set(true);
                                        }
                                    }/>
                                    <datalist id=list_id>{names.into_iter().map(|n| view! { <option value=n></option> }).collect_view()}</datalist>
                                    {move || bad.get().then(|| view! { <span class="field-error" role="alert">{ui.t("act-class-invalid")}</span> })}
                                </label>
                                }
                            })}
                            <label class="field">
                                <span class="label">{ui.t("act-target")}</span>
                                <div class="select">
                                    <select class="input" on:change=move |e| {
                                        let v = event_target_value(&e);
                                        // Calque choisi : visé par son identifiant, posé s'il n'en a pas.
                                        if let Some(k) = v.strip_prefix("layer:").and_then(|k| k.parse::<usize>().ok()) {
                                            let Some((hid, set_id)) = layers.with_untracked(|l| crate::layers::target_id(l, k)) else { return };
                                            let mut cmds: Vec<Command> = set_id.into_iter().collect();
                                            let mut l = rules.get_untracked().flatten().unwrap_or_default();
                                            if let Some(r) = l.get_mut(i) { r.target = format!("#{hid}"); }
                                            cmds.push(Command::SetAttr { at: at.get_value(), name: "data-revel-on".into(), value: Some(revel_edit::actions::write(&l)) });
                                            ed.apply(ui, Command::Batch { commands: cmds }, false);
                                            return;
                                        }
                                        edit(i, Box::new(move |r| r.target = v.clone()));
                                    }>
                                        {[("self", "act-target-self"), ("parent", "act-target-parent"), ("next", "act-target-next"), ("body", "act-target-body")]
                                            .into_iter().map(|(v, k)| view! { <option value=v selected=v == target>{ui.t(k)}</option> }).collect_view()}
                                        {move || {
                                            let (classes, ids) = targets.get();
                                            let around = enclosing.get();
                                            let cur = target2.clone();
                                            let known = matches!(cur.as_str(), "self" | "parent" | "next" | "body")
                                                || classes.iter().any(|c| format!(".{c}") == cur)
                                                || around.iter().any(|c| format!("closest:.{c}") == cur)
                                                || ids.iter().any(|x| format!("#{x}") == cur);
                                            // Sans les classes (D-207) : calques de la page, par leur nom.
                                            let simple = !ui.settings.with(|s| s.classes);
                                            if simple {
                                                let list = layers.get();
                                                let named = list.iter().any(|(_, _, h, _)| h.as_ref().is_some_and(|h| format!("#{h}") == cur));
                                                let extra = (!known && !named).then(|| view! { <option value=cur.clone() selected=true>{cur.clone()}</option> });
                                                return view! {
                                                    {extra}
                                                    <optgroup label=ui.t("layers-title")>
                                                        {list.into_iter().enumerate().map(|(k, (_, name, hid, depth))| {
                                                            let on = hid.as_ref().is_some_and(|h| format!("#{h}") == cur);
                                                            let pad = "\u{2003}".repeat(depth.saturating_sub(2).min(6));
                                                            view! { <option value=format!("layer:{k}") selected=on>{format!("{pad}{name}")}</option> }
                                                        }).collect_view()}
                                                    </optgroup>
                                                }.into_any();
                                            }
                                            let extra = (!known).then(|| view! { <option value=cur.clone() selected=true>{cur.clone()}</option> });
                                            view! {
                                                {extra}
                                                {around.into_iter().map(|c| {
                                                    let v = format!("closest:.{c}");
                                                    let on = v == cur;
                                                    view! { <option value=v.clone() selected=on>{ui.tx("act-target-closest", &[("class", c.clone())])}</option> }
                                                }).collect_view()}
                                                {ids.into_iter().map(|x| {
                                                    let v = format!("#{x}");
                                                    let on = v == cur;
                                                    view! { <option value=v.clone() selected=on>{ui.tx("act-target-id", &[("id", x.clone())])}</option> }
                                                }).collect_view()}
                                                {classes.into_iter().map(|c| {
                                                    let v = format!(".{c}");
                                                    let on = v == cur;
                                                    view! { <option value=v.clone() selected=on>{ui.tx("act-target-class", &[("class", c.clone())])}</option> }
                                                }).collect_view()}
                                            }.into_any()
                                        }}
                                    </select>
                                </div>
                            </label>
                            {look.map(|copy| source_look(ui, ed, at.get_value(), copy))}
                        </div>
                    }
                }).collect_view().into_any(),
            }}
        </section>
    }
}

/// Déclencheur une fois ouvert ou copié (D-217) : texte (« Menu » -> « Close », « Link copied »)
/// et, à l'ouverture, icône (menu -> croix) ; attributs du déclencheur lus par le script du site.
fn source_look(ui: Ui, ed: Ed, at: Target, copy: bool) -> AnyView {
    let at = StoredValue::new(at);
    let attr_of = move |name: &'static str| {
        ed.doc.with(
            |d| match revel_edit::address::node(d.as_ref()?, &at.get_value()).ok()? {
                Node::Element { attrs, .. } => attrs
                    .iter()
                    .find(|a| a.name == name)
                    .and_then(|a| a.value.clone()),
                _ => None,
            },
        )
    };
    let set = move |name: &'static str, v: Option<String>| {
        let at = at.get_value();
        let cmd = match v.map(|v| v.trim().to_string()).filter(|v| !v.is_empty()) {
            Some(v) => Command::SetAttr {
                at,
                name: name.into(),
                value: Some(v),
            },
            None => Command::RemoveAttr {
                at,
                name: name.into(),
            },
        };
        ed.apply(ui, cmd, false);
    };
    let row = move |key: &'static str, help: &'static str, here: Signal<bool>, control: AnyView| {
        view! {
            <div class="style-row" data-setting=key>
                <span class="style-label" class:is-here=move || here.get() title=ui.t(help)><span class="style-label-text">{ui.t(key)}</span></span>
                <div class="style-control">{control}</div>
            </div>
        }
    };
    if copy {
        let txt = Signal::derive(move || attr_of("data-revel-copied"));
        let dur = Signal::derive(move || attr_of("data-revel-copied-for"));
        return view! {
            <div class="act-look">
                {row("act-copied-text", "act-copied-text-help", Signal::derive(move || txt.get().is_some()), view! {
                    <input class="input" data-opt="copied" aria-label=ui.t("act-copied-text") placeholder=ui.t("act-copied-text-placeholder")
                        prop:value=move || txt.get().unwrap_or_default()
                        on:change=move |e| set("data-revel-copied", Some(event_target_value(&e)))/>
                }.into_any())}
                {row("act-copied-for", "act-copied-for-help", Signal::derive(move || dur.get().is_some()), view! {
                    <div class="nbox has-units">
                        <input class="nbox-input" inputmode="decimal" placeholder="2" aria-label=ui.t("act-copied-for")
                            prop:value=move || dur.get().unwrap_or_default()
                            on:change=move |e| {
                                let v = event_target_value(&e).trim().replace(',', ".");
                                set("data-revel-copied-for", v.parse::<f64>().ok().filter(|n| *n > 0.0 && (*n - 2.0).abs() > f64::EPSILON).map(|n| revel_style::values::fmt_num(n.min(30.0))));
                            }/>
                        <span class="nbox-suffix">"s"</span>
                    </div>
                }.into_any())}
            </div>
        }
        .into_any();
    }
    let txt = Signal::derive(move || attr_of("data-revel-open-text"));
    let ico = Signal::derive(move || attr_of("data-revel-open-icon"));
    // Icône du bouton (dessin actuel) : la ligne n'a de sens que s'il en a une.
    let own_icon = Signal::derive(move || {
        ed.doc.with(|d| {
            let n = revel_edit::address::node(d.as_ref()?, &at.get_value()).ok()?;
            let mut found = None;
            revel_model::ids::walk(std::slice::from_ref(n), &mut |c| {
                if found.is_none()
                    && let Node::Element { tag, attrs, .. } = c
                    && tag == "svg"
                {
                    found = attrs
                        .iter()
                        .find(|a| a.name == "data-icon")
                        .and_then(|a| a.value.clone())
                        .or(Some(String::new()));
                }
            });
            found
        })
    });
    // Nom d'une icône de la bibliothèque d'après son dessin.
    let name_of = move |markup: &str| {
        revel_edit::icons::GROUPS
            .iter()
            .flat_map(|(_, l)| l.iter())
            .find(|n| revel_edit::icons::icon(n) == Some(markup))
            .map(|n| crate::names::icon_label(ui, n))
    };
    let picking = RwSignal::new(false);
    view! {
        <div class="act-look">
            {row("act-open-text", "act-open-text-help", Signal::derive(move || txt.get().is_some()), view! {
                <input class="input" data-opt="open-text" aria-label=ui.t("act-open-text") placeholder=ui.t("act-open-text-placeholder")
                    prop:value=move || txt.get().unwrap_or_default()
                    on:change=move |e| set("data-revel-open-text", Some(event_target_value(&e)))/>
            }.into_any())}
            {move || own_icon.get().map(|cur| {
                let from = cur.clone();
                view! {
                    {row("act-open-icon", "act-open-icon-help", Signal::derive(move || ico.get().is_some()), view! {
                        <div class="act-icon-swap">
                            <span class="act-icon-tile" title=crate::names::icon_label(ui, &from)>{icon_markup(from.as_str())}</span>
                            <span class="act-icon-arrow">"→"</span>
                            <span class="act-icon-tile" class:is-empty=move || ico.get().is_none()
                                title=move || ico.get().and_then(|m| name_of(&m)).unwrap_or_default()>
                                {move || ico.get().map(|m| svg_of(&m))}
                            </span>
                            <button class="btn btn--small" data-action="open-icon" class:is-on=move || picking.get()
                                on:click=move |_| picking.update(|p| *p = !*p)>{ui.t("ticker-sep-change")}</button>
                        </div>
                    }.into_any())}
                    {move || picking.get().then(|| view! {
                        <div class="act-icon-grid" role="listbox" aria-label=ui.t("act-open-icon")>
                            // Sans icône à l'ouverture : celle du bouton reste.
                            <button class="act-icon-pick" role="option" data-icon-pick="none" title=ui.t("act-open-icon-remove")
                                class:is-on=move || ico.get().is_none()
                                on:click=move |_| { set("data-revel-open-icon", None); picking.set(false); }>
                                {icons::close()}
                            </button>
                            {revel_edit::icons::GROUPS.iter().flat_map(|(_, l)| l.iter()).filter(|n| revel_edit::icons::icon(n).is_some()).map(|n| {
                                let markup = revel_edit::icons::icon(n).unwrap_or_default();
                                view! {
                                    <button class="act-icon-pick" role="option" title=crate::names::icon_label(ui, n)
                                        class:is-on=move || ico.get().as_deref() == Some(markup)
                                        on:click=move |_| { set("data-revel-open-icon", Some(markup.to_string())); picking.set(false); }>
                                        {svg_of(markup)}
                                    </button>
                                }
                            }).collect_view()}
                        </div>
                    })}
                }
            })}
        </div>
    }
    .into_any()
}

/// Dessin d'icône de la bibliothèque (24 × 24, trait) en `svg`.
fn svg_of(markup: &str) -> AnyView {
    view! {
        <svg viewBox="0 0 24 24" width="16" height="16" fill="none" stroke="currentColor" stroke-width="2"
            stroke-linecap="round" stroke-linejoin="round" aria-hidden="true" inner_html=markup.to_string()></svg>
    }
    .into_any()
}

/// Icône de la bibliothèque par son nom (vide si inconnue).
fn icon_markup(name: &str) -> AnyView {
    svg_of(revel_edit::icons::icon(name).unwrap_or_default())
}

/// Réglages d'une surimpression (D-212) : place, fond, animation, fermeture par un clic à côté,
/// page figée.
fn overlay_settings(
    ui: Ui,
    ed: Ed,
    i: usize,
    o: revel_edit::actions::Overlay,
    edit: impl Fn(usize, Box<dyn Fn(&mut revel_edit::actions::Rule)>) + Copy + Send + Sync + 'static,
) -> AnyView {
    use revel_edit::actions::{Act, OVERLAY_ANIMS, Overlay, Place};
    use revel_style::values::Rgba;
    let change = move |f: Box<dyn Fn(&mut Overlay)>| {
        edit(
            i,
            Box::new(move |r| {
                if let Act::Overlay(x) = &mut r.act {
                    f(x)
                }
            }),
        )
    };
    let sx = crate::styles::Sx::new(ui, ed);
    // Fond écrit en hexadécimal à huit chiffres (couleur puis opacité) : tient dans le champ, l'opacité
    // en % à côté.
    let back = o
        .backdrop
        .as_ref()
        .map(|(c, n)| format!("#{c}{:02x}", ((*n as f64) * 255.0 / 100.0).round() as u8));
    let back2 = back.clone();
    let place = o.place;
    let anim = o.anim.clone();
    let switch = move |key: &'static str,
                       help: &'static str,
                       on: bool,
                       f: fn(&mut Overlay, bool)| {
        view! {
            <label class="view-line" title=ui.t(help)>
                <span>{ui.t(key)}</span>
                <span class="switch">
                    <input type="checkbox" data-overlay=key prop:checked=on
                        on:change=move |e| { let v = event_target_checked(&e); change(Box::new(move |x| f(x, v))) }/>
                    <span class="switch-track"></span>
                </span>
            </label>
        }
    };
    view! {
        <div class="act-overlay">
            <div class="style-row">
                <span class="style-label" title=ui.t("ov-place-help")><span class="style-label-text">{ui.t("ov-place")}</span></span>
                <div class="style-control">
                    <div class="seg seg--small" role="radiogroup" aria-label=ui.t("ov-place") data-overlay="place">
                        {[(Place::Center, "center", "ov-center"), (Place::Next, "next", "ov-next")].into_iter().map(|(p, v, k)| {
                            let on = p == place;
                            view! {
                                <button role="radio" data-place=v class:is-on=on aria-checked=on.to_string()
                                    on:click=move |_| if !on {
                                        // Autre place : réglages de cette place (fond, page figée), animation gardée.
                                        change(Box::new(move |x| { let a = x.anim.clone(); *x = Overlay::new(p); x.anim = a; }))
                                    }>
                                    <span>{ui.t(k)}</span>
                                </button>
                            }
                        }).collect_view()}
                    </div>
                </div>
            </div>
            <div class="style-row" data-overlay="backdrop">
                <span class="style-label" title=ui.t("ov-backdrop-help")><span class="style-label-text">{ui.t("ov-backdrop")}</span></span>
                <div class="style-control">
                    <crate::styles::ColorInput sx
                        value=Signal::derive(move || back.clone())
                        hint=Signal::derive(|| "transparent".to_string())
                        resolved=Signal::derive(move || back2.clone().unwrap_or_else(|| "transparent".into()))
                        on_preview=Callback::new(|_: String| {})
                        on_commit=Callback::new(move |v: Option<String>| {
                            let b = v.as_deref().and_then(Rgba::parse).filter(|c| c.a > 0.0)
                                .map(|c| (c.hex6().trim_start_matches('#').to_string(), (c.a * 100.0).round() as u32));
                            change(Box::new(move |x| x.backdrop = b.clone()))
                        })
                        label="ov-backdrop"/>
                </div>
            </div>
            <div class="style-row">
                <span class="style-label"><span class="style-label-text">{ui.t("ov-anim")}</span></span>
                <div class="style-control">
                    <div class="select">
                        <select class="input" data-overlay="anim" aria-label=ui.t("ov-anim") on:change=move |e| {
                            let v = event_target_value(&e);
                            change(Box::new(move |x| x.anim = v.clone()))
                        }>
                            {OVERLAY_ANIMS.iter().map(|a| view! {
                                <option value=*a selected=*a == anim>{ui.tx(&format!("ov-anim-{a}"), &[])}</option>
                            }).collect_view()}
                        </select>
                    </div>
                </div>
            </div>
            {switch("ov-outside", "ov-outside-help", o.outside, |x, v| x.outside = v)}
            {switch("ov-lock", "ov-lock-help", o.lock, |x, v| x.lock = v)}
        </div>
    }
    .into_any()
}

/// Sons d'une action « Son » ou « Musique » : fichiers (un pris au hasard à chaque fois) et
/// volume.
fn audio_settings(
    ui: Ui,
    ed: Ed,
    i: usize,
    a: revel_edit::actions::Audio,
    edit: impl Fn(usize, Box<dyn Fn(&mut revel_edit::actions::Rule)>) + Copy + Send + Sync + 'static,
) -> AnyView {
    use revel_edit::actions::{Act, Audio};
    let change = move |f: Box<dyn Fn(&mut Audio)>| {
        edit(
            i,
            Box::new(move |r| match &mut r.act {
                Act::Sound(x) | Act::Music(x) => f(x),
                _ => {}
            }),
        )
    };
    let name = |u: &str| {
        u.rsplit('/')
            .next()
            .unwrap_or(u)
            .replace("%20", " ")
            .to_string()
    };
    let vol = a.volume;
    view! {
        <div class="act-sounds">
            {a.urls.iter().enumerate().map(|(k, u)| view! {
                <div class="ctl-line act-sound">
                    <span class="act-sound-name" title=u.clone()>{icons::audio()}<span>{name(u)}</span></span>
                    <button class="icon-btn icon-btn--small" title=ui.t("act-sound-remove") aria-label=ui.t("act-sound-remove")
                        on:click=move |_| change(Box::new(move |x| { if k < x.urls.len() { x.urls.remove(k); } }))>
                        {icons::close()}</button>
                </div>
            }).collect_view()}
            <button class="link-btn" on:click=move |_| {
                crate::library::pick_audio(ui, crate::library::media_shelf(ed), move |url| {
                    change(Box::new(move |x| x.urls.push(url.clone())));
                })
            }>{ui.t("act-sound-add")}</button>
            <label class="field">
                <span class="label">{ui.t("act-sound-volume")}</span>
                <input class="input" type="number" min="0" max="100" step="5" prop:value=vol.to_string()
                    on:change=move |e| {
                        let n = event_target_value(&e).trim().parse::<u32>().unwrap_or(100).min(100);
                        change(Box::new(move |x| x.volume = n));
                    }/>
            </label>
        </div>
    }
    .into_any()
}

/// Réglages de l'élément « Défilement » (animation en boucle `ticker`), en tête de l'onglet
/// Styles : vitesse, sens, arrêt au survol, bords estompés.
/// Glisser à la souris ou au doigt (D-154) : `data-revel-drag` et ses réglages (sens, rester dans
/// le conteneur, élan, collisions entre les éléments à glisser d'un même conteneur).
#[component]
fn DragSection(at: StoredValue<Target>) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let ed = expect_context::<Ed>();
    let value = Memo::new(move |_| {
        let at = at.get_value();
        ed.doc.with(
            |d| match revel_edit::address::node(d.as_ref()?, &at).ok()? {
                Node::Element { attrs, .. } => attrs
                    .iter()
                    .find(|a| a.name == "data-revel-drag")
                    .map(|a| a.value.clone().unwrap_or_default()),
                _ => None,
            },
        )
    });
    // Zone de glisser qui contient l'élément (D-217) : ses réglages valent ici tant que l'élément
    // ne les change pas (orange : repris de la zone ; bleu : réglé sur l'élément).
    let zone_val = Memo::new(move |_| {
        let at = at.get_value();
        ed.doc.with(|d| {
            let d = d.as_ref()?;
            let (parent, _) = revel_edit::address::locate(d, &at).ok()?;
            let id = parent.node?;
            let pt = Target {
                owner: parent.owner,
                node: id,
            };
            match revel_edit::address::node(d, &pt).ok()? {
                Node::Element { attrs, .. } => attrs
                    .iter()
                    .find(|a| a.name == revel_model::DRAGZONE_ATTR)
                    .map(|a| a.value.clone().unwrap_or_default()),
                _ => None,
            }
        })
    });
    let in_zone = move || zone_val.with(Option::is_some);
    let pairs = |v: &str| -> Vec<(String, String)> {
        v.split_whitespace()
            .map(|o| match o.split_once('=') {
                Some((a, b)) => (a.to_string(), b.to_string()),
                None => (o.to_string(), String::new()),
            })
            .collect()
    };
    let own_of = move |k: &str| {
        value.with(|v| {
            v.as_deref()
                .and_then(|v| pairs(v).into_iter().find(|(a, _)| a == k).map(|(_, b)| b))
        })
    };
    let zone_of = move |k: &str| {
        zone_val.with(|v| {
            v.as_deref()
                .and_then(|v| pairs(v).into_iter().find(|(a, _)| a == k).map(|(_, b)| b))
        })
    };
    // Valeur effective (drapeau : `Some("")`) ; `off` sur l'élément retire celle de la zone.
    let opt = move |k: &str| match own_of(k) {
        Some(v) if v == "off" => None,
        Some(v) => Some(v),
        None => zone_of(k),
    };
    let has = move |k: &str| opt(k).is_some();
    let here = move |k: &str| own_of(k).is_some();
    let inherited = move |k: &str| own_of(k).is_none() && zone_of(k).is_some();
    let axis = move || opt("axis").unwrap_or_default();
    let write = move |v: Option<String>| {
        let at = at.get_value();
        let cmd = match v.filter(|v| !v.trim().is_empty() || !in_zone()) {
            Some(v) => Command::SetAttr {
                at,
                name: "data-revel-drag".into(),
                value: Some(v),
            },
            None => Command::RemoveAttr {
                at,
                name: "data-revel-drag".into(),
            },
        };
        ed.apply(ui, cmd, false);
    };
    // Réglage `k` (valeur ; drapeau seul : `Some("")`) ; `None` : retiré. Réglages réécrits
    // dans un ordre fixe. Dans une zone : seul ce qui diffère de la zone est écrit.
    let set_opt = move |k: &'static str, v: Option<String>| {
        let cur = value.get_untracked().unwrap_or_default();
        let mut opts: Vec<(String, String)> =
            pairs(&cur).into_iter().filter(|(a, _)| a != k).collect();
        if in_zone() {
            let z = untrack(|| zone_of(k));
            match (v, z) {
                (v, z) if v == z => {}
                (None, Some(_)) => opts.push((k.to_string(), "off".into())),
                (Some(v), _) => opts.push((k.to_string(), v)),
                (None, None) => {}
            }
        } else {
            if let Some(v) = v {
                opts.push((k.to_string(), v));
            }
            // Sans zone, pas de bord élastique.
            if !opts.iter().any(|(a, _)| a == "bounds") {
                opts.retain(|(a, _)| a != "elastic");
            }
        }
        const ORDER: [&str; 8] = [
            "axis", "bounds", "elastic", "back", "momentum", "collide", "front", "tilt",
        ];
        opts.sort_by_key(|(a, _)| ORDER.iter().position(|o| o == a).unwrap_or(ORDER.len()));
        let parts: Vec<String> = opts
            .into_iter()
            .map(|(a, b)| if b.is_empty() { a } else { format!("{a}={b}") })
            .collect();
        write(Some(parts.join(" ")));
    };
    let set = move |axis_v: Option<String>, flag: Option<(&'static str, bool)>| {
        if let Some(ax) = axis_v {
            set_opt("axis", (!ax.is_empty()).then_some(ax));
        }
        if let Some((k, on)) = flag {
            set_opt(k, on.then(String::new));
        }
    };
    // Zone : aucune, le conteneur (`bounds`, D-154), la section, la page (D-212).
    let zone = move || match opt("bounds").as_deref() {
        None => "none".to_string(),
        Some("") | Some("parent") => "parent".to_string(),
        Some(z) => z.to_string(),
    };
    let toggle_row = move |k: &'static str, label: &'static str, help: &'static str| {
        view! {
            <label class="view-line" title=ui.t(help)>
                <span class="drag-label" class:is-here=move || here(k) class:is-inherited=move || inherited(k)>{ui.t(label)}</span>
                <span class="switch">
                    <input type="checkbox" data-drag=k prop:checked=move || has(k)
                        on:change=move |e| set(None, Some((k, event_target_checked(&e))))/>
                    <span class="switch-track"></span>
                </span>
            </label>
        }
    };
    let on = move || value.with(Option::is_some) || in_zone();
    view! {
        <section class="anim-family drag-section" class:is-on=on data-family="drag">
            <header class="anim-head">
                <span class="anim-title" title=move || ui.tx(if in_zone() { "drag-in-zone-help" } else { "drag-help" }, &[])>{ui.t("drag-title")}</span>
                {move || match (value.get(), in_zone()) {
                    (None, false) => view! {
                        <button class="icon-btn icon-btn--small anim-add" data-drag="add"
                            title=move || ui.tx("anim-add", &[("name", ui.tx("drag-title", &[]))])
                            aria-label=move || ui.tx("anim-add", &[("name", ui.tx("drag-title", &[]))])
                            on:click=move |_| write(Some("momentum".into()))>{icons::plus()}</button>
                    }.into_any(),
                    (None, true) => ().into_any(),
                    (Some(_), z) => view! {
                        <button class="icon-btn icon-btn--small anim-remove"
                            title=move || ui.tx(if z { "drag-zone-reset" } else { "anim-remove" }, &[])
                            aria-label=move || ui.tx(if z { "drag-zone-reset" } else { "anim-remove" }, &[])
                            on:click=move |_| write(None)>{if z { icons::reset() } else { icons::trash() }}</button>
                    }.into_any(),
                }}
            </header>
            <Show when=on>
                <div class="seg drag-axis" role="radiogroup" aria-label=ui.t("drag-axis")>
                    {[("", "drag-axis-free"), ("x", "drag-axis-x"), ("y", "drag-axis-y")].into_iter().map(|(v, k)| {
                        let is = move || axis() == v;
                        view! {
                            <button role="radio" data-axis=v class:is-on=move || is() && !inherited("axis") && (here("axis") || !in_zone())
                                class:is-implied=move || is() && (inherited("axis") || (in_zone() && !here("axis")))
                                class:is-inherited=move || is() && in_zone() && !here("axis")
                                aria-checked=move || is().to_string()
                                on:click=move |_| set(Some(v.to_string()), None)>{ui.t(k)}</button>
                        }
                    }).collect_view()}
                </div>
                <Show when=move || !in_zone()>
                    <div class="style-row drag-row" data-drag-row="bounds">
                        <span class="style-label" class:is-here=move || zone() != "none" title=ui.t("drag-bounds-help")><span class="style-label-text">{ui.t("drag-zone")}</span></span>
                        <div class="style-control">
                            <div class="select">
                                <select class="input" data-drag="bounds" aria-label=ui.t("drag-zone")
                                    on:change=move |e| {
                                        let v = event_target_value(&e);
                                        set_opt("bounds", match v.as_str() { "none" => None, "parent" => Some(String::new()), z => Some(z.to_string()) });
                                    }>
                                    {[("none", "drag-zone-none"), ("parent", "drag-zone-parent"), ("section", "drag-zone-section"), ("page", "drag-zone-page")].into_iter().map(|(v, k)| {
                                        view! { <option value=v selected=move || zone() == v>{ui.t(k)}</option> }
                                    }).collect_view()}
                                </select>
                            </div>
                        </div>
                    </div>
                </Show>
                {toggle_row("back", "drag-back", "drag-back-help")}
                <Show when=move || zone() != "none" || in_zone()>
                    <div class="style-row drag-row" data-drag-row="elastic">
                        <span class="style-label" class:is-here=move || here("elastic") class:is-inherited=move || inherited("elastic") title=ui.t("drag-elastic-help")><span class="style-label-text">{ui.t("drag-elastic")}</span></span>
                        <div class="style-control">
                            <div class="nbox has-units" class:is-inherited=move || inherited("elastic")>
                                <input class="nbox-input" inputmode="numeric" data-drag="elastic" placeholder="0" aria-label=ui.t("drag-elastic")
                                    prop:value=move || opt("elastic").unwrap_or_default()
                                    on:change=move |e| {
                                        let v = event_target_value(&e).trim().to_string();
                                        let n = v.parse::<f64>().ok().map(|n| n.clamp(0.0, 100.0).round() as i64);
                                        set_opt("elastic", n.filter(|n| *n > 0).map(|n| n.to_string()));
                                    }/>
                                <span class="nbox-suffix">"%"</span>
                            </div>
                        </div>
                    </div>
                </Show>
                {toggle_row("momentum", "drag-momentum", "drag-momentum-help")}
                {toggle_row("collide", "drag-collide", "drag-collide-help")}
            </Show>
        </section>
    }
}

#[component]
pub fn TickerSettings(at: Target) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let ed = expect_context::<Ed>();
    let f = Family::Loop;
    let at = StoredValue::new(at);
    let anim = Memo::new(move |_| {
        let at = at.get_value();
        ed.doc.with(
            |d| match revel_edit::address::node(d.as_ref()?, &at).ok()? {
                Node::Element { attrs, .. } | Node::Use { attrs, .. } => attrs
                    .iter()
                    .find(|a| a.name == f.attr())
                    .and_then(|a| a.value.as_deref())
                    .map(Anim::parse)
                    .filter(|a| a.preset == "ticker"),
                _ => None,
            },
        )
    });
    let write = StoredValue::new(move |a: Option<Anim>| {
        let Some(a) = a else { return };
        ed.apply(
            ui,
            Command::SetAttr {
                at: at.get_value(),
                name: f.attr(),
                value: Some(a.write()),
            },
            false,
        );
        let id = at.get_value().node;
        let v = a.write();
        set_timeout(
            move || {
                ed.post(serde_json::json!({ "type": "animate", "id": id, "family": "loop", "value": v }))
            },
            std::time::Duration::from_millis(350),
        );
    });
    // Séparateur (D-217) : posé par l'outil entre les éléments, une seule fois dans le document.
    let node = Memo::new(move |_| {
        let at = at.get_value();
        ed.doc
            .with(|d| revel_edit::address::node(d.as_ref()?, &at).ok().cloned())
    });
    let sep = Memo::new(move |_| {
        node.with(|n| {
            n.as_ref()
                .map(revel_edit::make::separator_of)
                .unwrap_or(revel_edit::make::Separator::None)
        })
    });
    let sep_id = Memo::new(move |_| {
        node.with(|n| {
            let n = n.as_ref()?;
            revel_model::ids::child_lists(n)
                .into_iter()
                .next()?
                .iter()
                .find(|c| revel_model::is_separator(c))
                .and_then(revel_model::ids::node_id)
                .map(str::to_string)
        })
    });
    let set_sep = move |v: revel_edit::make::Separator| {
        let cmd = ed.doc.with_untracked(|d| {
            revel_edit::make::set_separator(d.as_ref()?, &at.get_value(), &v).ok()
        });
        if let Some(commands) = cmd.filter(|c| !c.is_empty()) {
            ed.apply_keep(ui, Command::Batch { commands });
        }
    };
    let sep_kind = move || match sep.get() {
        revel_edit::make::Separator::None => "none",
        revel_edit::make::Separator::Text(_) => "text",
        revel_edit::make::Separator::Icon(_) => "icon",
    };
    let choose_kind = move |k: &str| {
        use revel_edit::make::Separator;
        let next = match (k, sep.get_untracked()) {
            ("none", _) => Separator::None,
            ("text", Separator::Text(t)) => Separator::Text(t),
            ("text", _) => Separator::Text("•".into()),
            ("icon", Separator::Icon(i)) => Separator::Icon(i),
            _ => Separator::Icon("etoile".into()),
        };
        if next != sep.get_untracked() {
            set_sep(next);
        }
    };
    // Écart entre un élément et le séparateur (ou l'élément suivant) : `gap` du défilement.
    let gap = Memo::new(move |_| {
        ed.doc.track();
        node.with(|n| n.as_ref().and_then(|n| ed.base_value(n, "gap")))
    });
    let set_gap = move |v: String| {
        let Some(n) = node.get_untracked() else {
            return;
        };
        let v = v.trim().trim_end_matches("px").trim().to_string();
        let value = v
            .parse::<f64>()
            .ok()
            .filter(|n| *n >= 0.0)
            .map(|n| format!("{n}px"));
        ed.set_props(ui, at.get_value(), n, vec![("gap".to_string(), value)]);
    };
    // « Edit items » : classe commune posée au besoin, premier élément choisi, Styles réglé
    // sur la classe commune (tous les éléments ensemble).
    let edit_items = move |_| {
        let r = ed.doc.with_untracked(|d| {
            revel_edit::make::ticker_items_class(d.as_ref()?, &at.get_value()).ok()
        });
        let Some((cmd, class, ids)) = r else { return };
        let Some(first) = ids.first().cloned() else {
            return;
        };
        if let Some(c) = cmd {
            ed.apply_keep(ui, c);
        }
        ed.style_sel.set(format!(".{class}"));
        ed.group.set(Some((class, ids)));
        ed.select_and_reveal(&first);
    };
    let edit_sep = move |_| {
        if let Some(id) = sep_id.get_untracked() {
            ed.select_and_reveal(&id);
        }
    };
    let picking = RwSignal::new(false);
    view! {
        <div class="insp-group ticker-settings">
            <p class="panel-title tool-head">{icons::ticker()}<span>{ui.t("ticker-title")}</span></p>
            {[Setting::Speed, Setting::Dir, Setting::Pause, Setting::Fade]
                .into_iter()
                .map(|s| setting_row(ui, f, s, anim, write))
                .collect_view()}
            // Éléments qui défilent : texte, image ou icône ; ajouter, ranger, retirer (D-123,
            // D-217).
            <crate::items::ItemsList at=at.get_value() ticker=true/>
            <p class="panel-title" title=ui.t("ticker-separator-help")>{ui.t("ticker-separator")}</p>
            <div class="style-row" data-setting="separator">
                <span class="style-label" class:is-here=move || sep_kind() != "none"><span class="style-label-text">{ui.t("ticker-sep-type")}</span></span>
                <div class="style-control">
                    <div class="seg seg--small" role="radiogroup" aria-label=ui.t("ticker-sep-type")>
                        {[("none", "ticker-sep-none"), ("text", "ticker-sep-text"), ("icon", "ticker-sep-icon")].into_iter().map(|(k, key)| {
                            view! {
                                <button role="radio" data-sep=k class:is-on=move || sep_kind() == k aria-checked=move || (sep_kind() == k).to_string()
                                    on:click=move |_| choose_kind(k)><span>{ui.t(key)}</span></button>
                            }
                        }).collect_view()}
                    </div>
                </div>
            </div>
            {move || match sep.get() {
                revel_edit::make::Separator::Text(t) => view! {
                    <div class="style-row" data-setting="separator-text">
                        <span class="style-label is-here"><span class="style-label-text">{ui.t("ticker-sep-value")}</span></span>
                        <div class="style-control">
                            <input class="input ticker-sep-input" aria-label=ui.t("ticker-sep-value") prop:value=t
                                on:change=move |e| {
                                    let v = event_target_value(&e);
                                    if !v.trim().is_empty() { set_sep(revel_edit::make::Separator::Text(v)); }
                                }/>
                        </div>
                    </div>
                }.into_any(),
                revel_edit::make::Separator::Icon(name) => {
                    let label = crate::names::icon_label(ui, name.rsplit(['/', ':']).next().unwrap_or(&name));
                    view! {
                        <div class="style-row" data-setting="separator-icon">
                            <span class="style-label is-here"><span class="style-label-text">{ui.t("ticker-sep-icon")}</span></span>
                            <div class="style-control ticker-sep-icon">
                                <span class="ticker-sep-name">{label}</span>
                                <button class="btn btn--small" data-action="ticker-sep-change" class:is-on=move || picking.get()
                                    on:click=move |_| picking.update(|p| *p = !*p)>{ui.t("ticker-sep-change")}</button>
                            </div>
                        </div>
                        {move || picking.get().then(|| sep_id.get().map(|id| {
                            let t = Target { owner: at.get_value().owner, node: id };
                            view! { <crate::blocks::IconPicker at=t current=name.clone()/> }
                        })).flatten()}
                    }.into_any()
                }
                revel_edit::make::Separator::None => ().into_any(),
            }}
            <div class="style-row" data-setting="gap">
                <span class="style-label" class:is-here=move || gap.get().is_some() title=ui.t("ticker-spacing-help")><span class="style-label-text">{ui.t("ticker-spacing")}</span></span>
                <div class="style-control">
                    <div class="nbox has-units">
                        <input class="nbox-input" inputmode="decimal" placeholder="48" aria-label=ui.t("ticker-spacing")
                            prop:value=move || gap.get().map(|g| g.trim_end_matches("px").to_string()).unwrap_or_default()
                            on:change=move |e| set_gap(event_target_value(&e))/>
                        <span class="nbox-suffix">"px"</span>
                    </div>
                </div>
            </div>
            <div class="style-row">
                <span class="style-label"><span class="style-label-text">{ui.t("ticker-item-style")}</span></span>
                <div class="style-control">
                    <button class="btn btn--small ticker-edit" data-action="ticker-edit-items" title=ui.t("ticker-edit-items-help")
                        on:click=edit_items>{ui.t("ticker-edit-items")}</button>
                </div>
            </div>
            <Show when=move || sep_id.get().is_some()>
                <div class="style-row">
                    <span class="style-label"><span class="style-label-text">{ui.t("ticker-sep-style")}</span></span>
                    <div class="style-control">
                        <button class="btn btn--small ticker-edit" data-action="ticker-edit-separator" title=ui.t("ticker-edit-sep-help")
                            on:click=edit_sep>{ui.t("ticker-edit-sep")}</button>
                    </div>
                </div>
            </Show>
        </div>
    }
}

#[component]
fn FamilySection(f: Family, at: StoredValue<Target>) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let ed = expect_context::<Ed>();
    let name = f.attr();
    let value = Memo::new(move |_| {
        let at = at.get_value();
        ed.doc.with(
            |d| match revel_edit::address::node(d.as_ref()?, &at).ok()? {
                Node::Element { attrs, .. } | Node::Use { attrs, .. } => attrs
                    .iter()
                    .find(|a| a.name == f.attr())
                    .and_then(|a| a.value.clone()),
                _ => None,
            },
        )
    });
    // Survol et appui (D-207) : effet écrit dans l'état du calque, relu dans ses règles.
    let state = statefx::state_of(f.id());
    let css_fx = Memo::new(move |_| {
        let state = state?;
        let at = at.get_value();
        ed.style_sel.track();
        let node = ed
            .doc
            .with(|d| revel_edit::address::node(d.as_ref()?, &at).ok().cloned())?;
        let classes = ed
            .doc
            .with_untracked(|d| crate::styles::set_classes(d.as_ref(), &node));
        let cands = crate::styles::candidates(&classes);
        let cur = ed.style_sel.get_untracked();
        let sel = if cands.contains(&cur) {
            cur
        } else {
            cands.last()?.clone()
        };
        let decls = ed.doc.with(|d| {
            crate::styles::find_rule(d.as_ref()?, &crate::styles::with_state(&sel, state), &None)
                .map(|r| r.decls.clone())
        })?;
        let transition = ed.base_value(&node, "transition");
        statefx::read(f.id(), &decls, transition.as_deref())
    });
    let anim = Memo::new(move |_| match value.get() {
        Some(v) => Some(Anim::parse(&v)),
        None => css_fx.get().map(|fx| anim_of(f, &fx)),
    });
    // Appelé en différé : le panneau peut avoir disparu entre-temps (élément désélectionné), d'où
    // les lectures qui tolèrent un signal déjà détruit.
    let preview = move || {
        let Some(at) = at.try_get_value() else { return };
        // Effet écrit en CSS : état montré un instant dans le canevas.
        if let (Some(state), Some(Some(_))) = (state, css_fx.try_get_untracked()) {
            ed.post(serde_json::json!({ "type": "state-preview", "state": state }));
            set_timeout(
                move || ed.post(serde_json::json!({ "type": "state-preview", "state": "" })),
                std::time::Duration::from_millis(900),
            );
            return;
        }
        let Some(Some(v)) = value.try_get_untracked() else {
            return;
        };
        ed.post(
            serde_json::json!({ "type": "animate", "id": at.node, "family": f.id(), "value": v }),
        );
    };
    let write = move |a: Option<Anim>| {
        let at = at.get_value();
        let attr_set = value.get_untracked().is_some();
        let old = css_fx.get_untracked();
        let css_new = a
            .as_ref()
            .filter(|a| statefx::css_preset(f.id(), &a.preset))
            .map(|a| fx_of(f, a));
        if let Some(state) = state
            && (css_new.is_some() || old.is_some())
            && let Some(node) = ed
                .doc
                .with_untracked(|d| revel_edit::address::node(d.as_ref()?, &at).ok().cloned())
        {
            // Ancien attribut (animation du script) : retiré, ou remplacé (« Suivre le curseur »).
            let mut extra = Vec::new();
            match (&a, &css_new) {
                (Some(a), None) => extra.push(Command::SetAttr {
                    at: at.clone(),
                    name: name.clone(),
                    value: Some(a.write()),
                }),
                _ if attr_set => extra.push(Command::RemoveAttr {
                    at: at.clone(),
                    name: name.clone(),
                }),
                _ => {}
            }
            let new_props = css_new.as_ref().map(statefx::props_of).unwrap_or_default();
            let old_props = old.as_ref().map(statefx::props_of).unwrap_or_default();
            let mut state_list: Vec<(String, Option<String>)> = css_new
                .as_ref()
                .map(|fx| {
                    statefx::state_decls(fx)
                        .into_iter()
                        .map(|d| (d.prop, Some(d.value)))
                        .collect()
                })
                .unwrap_or_default();
            for p in &old_props {
                if !new_props.contains(p) {
                    state_list.push((p.clone(), None));
                }
            }
            let existing = ed.base_value(&node, "transition");
            let cleared = statefx::merge_transition(existing.as_deref(), &old_props, None);
            let transition = match &css_new {
                Some(fx) => statefx::merge_transition(cleared.as_deref(), &new_props, Some(fx)),
                // Effet retiré : ce qui reste est la transition héritée des classes partagées (copiée
                // à la pose) → retirée, la transition d'origine reprend.
                None => {
                    let inherited = inherited_value(ed, &node, "transition");
                    let parts = |v: &str| {
                        v.split(',')
                            .map(|p| p.split_whitespace().collect::<Vec<_>>().join(" "))
                            .collect::<Vec<_>>()
                    };
                    match (&cleared, &inherited) {
                        (Some(c), Some(i)) if parts(c).iter().all(|p| parts(i).contains(p)) => None,
                        _ => cleared,
                    }
                }
            };
            let mut base_list = vec![("transition".to_string(), transition)];
            let new_base: Vec<_> = css_new
                .as_ref()
                .map(statefx::base_decls)
                .unwrap_or_default();
            for d in old.as_ref().map(statefx::base_decls).unwrap_or_default() {
                if !new_base.iter().any(|x| x.prop == d.prop) {
                    base_list.push((d.prop, None));
                }
            }
            base_list.extend(new_base.into_iter().map(|d| (d.prop, Some(d.value))));
            ed.set_state_rules(
                ui,
                at,
                node,
                vec![
                    (String::new(), None, base_list),
                    (state.to_string(), None, state_list),
                ],
                extra,
            );
            set_timeout(preview, std::time::Duration::from_millis(350));
            return;
        }
        let cmd = match a {
            Some(a) => Command::SetAttr {
                at,
                name: name.clone(),
                value: Some(a.write()),
            },
            None => Command::RemoveAttr {
                at,
                name: name.clone(),
            },
        };
        ed.apply(ui, cmd, false);
        // Aperçu après l'écriture (canevas rechargé si besoin).
        set_timeout(preview, std::time::Duration::from_millis(350));
    };
    let write = StoredValue::new(write);
    let add = move |_| {
        let p = f.presets()[0];
        write.with_value(|w| {
            w(Some(Anim {
                preset: p.into(),
                opts: Vec::new(),
            }))
        });
    };
    view! {
        <section class="anim-family" class:is-on=move || anim.with(Option::is_some) data-family=f.id()>
            <header class="anim-head">
                <span class="anim-title" title=ui.t(f.help())>{ui.t(f.key())}</span>
                {move || match anim.get() {
                    None => view! {
                        <button class="icon-btn icon-btn--small anim-add"
                            title=move || ui.tx("anim-add", &[("name", ui.tx(f.key(), &[]))])
                            aria-label=move || ui.tx("anim-add", &[("name", ui.tx(f.key(), &[]))])
                            on:click=add>{icons::plus()}</button>
                    }.into_any(),
                    Some(a) => view! {
                        <span class="anim-current">{ui.tx(&preset_key(f, &a.preset), &[])}</span>
                        <button class="icon-btn icon-btn--small anim-play" title=ui.t("anim-preview") aria-label=ui.t("anim-preview")
                            on:click=move |_| preview()>{icons::play()}</button>
                        <button class="icon-btn icon-btn--small anim-remove" title=ui.t("anim-remove") aria-label=ui.t("anim-remove")
                            on:click=move |_| write.with_value(|w| w(None))>{icons::trash()}</button>
                    }.into_any(),
                }}
            </header>
            <Show when=move || anim.with(Option::is_some)>
                <div class="anim-presets" role="radiogroup" aria-label=ui.t(f.key())>
                    {f.presets().iter().map(|p| {
                        let p: &'static str = p;
                        let on = move || anim.with(|a| a.as_ref().is_some_and(|a| a.preset == p));
                        // Boucle « Bandeau » : l'outil Ticker la remplace ; gardée si elle est réglée
                        // (audit § 7, D-210).
                        let shown = move || !(f == Family::Loop && p == "ticker") || on();
                        view! {
                            <button class="anim-tile" class:is-hidden=move || !shown() role="radio" class:is-on=on aria-checked=move || on().to_string()
                                data-preset=p title=move || ui.tx(&format!("anim-d-{}-{p}", f.id()), &[])
                                on:click=move |_| {
                                    let a = anim.get_untracked().unwrap_or_default();
                                    if a.preset != p {
                                        let mut next = a.with_preset(f, p);
                                        // Défilement libre : apparaît en montant (valeurs à changer).
                                        if f == Family::Scroll && p == "custom" {
                                            next.opts = vec![("opacity".into(), Some("0:100".into())), ("y".into(), Some("60:0".into()))];
                                        }
                                        write.with_value(|w| w(Some(next)));
                                    } else {
                                        preview();
                                    }
                                }>
                                // Dessin du mouvement, joué lentement au survol.
                                <span class="anim-stage" inner_html=crate::animicons::icon(f.id(), p)></span>
                                <span class="anim-tile-name">{move || ui.tx(&preset_key(f, p), &[])}</span>
                            </button>
                        }
                    }).collect_view()}
                </div>
                <div class="anim-settings">
                    {move || anim.get().map(|a| {
                        // Ressort : sa durée se règle dans la courbe (D-211).
                        let spring = a.get("ease").is_some_and(|e| e.starts_with("spring("));
                        if f == Family::Scroll && a.preset == "custom" {
                            return custom_scroll(ui, anim, write).into_any();
                        }
                        f.settings(&a.preset).into_iter().filter(|s| !(spring && *s == Setting::Dur)).map(|s| setting_row(ui, f, s, anim, write)).collect_view().into_any()
                    })}
                </div>
            </Show>
        </section>
    }
}

/// Propriétés d'un défilement libre : clé, libellé, unité, valeurs à l'ajout (D-212).
const SCROLL_PROPS: &[(&str, &str, &str, &str)] = &[
    ("opacity", "scroll-prop-opacity", "%", "0:100"),
    ("scale", "scroll-prop-scale", "×", "0.8:1"),
    ("x", "scroll-prop-x", "px", "60:0"),
    ("y", "scroll-prop-y", "px", "60:0"),
    ("rotate", "scroll-prop-rotate", "°", "-10:0"),
    ("blur", "scroll-prop-blur", "px", "8:0"),
];

/// Repères de début et de fin : bord du calque, bord de la fenêtre.
const SCROLL_EDGES: &[(&str, &str)] = &[
    ("top-bottom", "scroll-edge-top-bottom"),
    ("center-bottom", "scroll-edge-center-bottom"),
    ("bottom-bottom", "scroll-edge-bottom-bottom"),
    ("center-center", "scroll-edge-center-center"),
    ("top-top", "scroll-edge-top-top"),
    ("bottom-top", "scroll-edge-bottom-top"),
];

/// Défilement libre (audit § 8, D-212, maquette validée le 30/11/2026) : ce que l'effet suit
/// (calque, section, page), début et fin, valeurs de départ et d'arrivée de chaque propriété,
/// lissage, vitesse.
fn custom_scroll(
    ui: Ui,
    anim: Memo<Option<Anim>>,
    write: StoredValue<impl Fn(Option<Anim>) + Send + Sync + 'static>,
) -> impl IntoView {
    let f = Family::Scroll;
    let get = move |k: &str| anim.with(|a| a.as_ref().and_then(|a| a.get(k).map(str::to_string)));
    let put = move |k: &str, v: Option<String>| {
        let mut a = anim.get_untracked().unwrap_or_default();
        a.set(f, k, v);
        write.with_value(|w| w(Some(a)));
    };
    let follow = move || get("follow").unwrap_or_else(|| "layer".into());
    let edge_row = move |key: &'static str, label: &'static str, dflt: &'static str| {
        view! {
            <div class="style-row" data-scroll=key>
                <span class="style-label" class:is-here=move || get(key).is_some() title=ui.tx(&format!("{label}-help"), &[])><span class="style-label-text">{ui.t(label)}</span></span>
                <div class="style-control">
                    <div class="select">
                        <select class="input" aria-label=ui.t(label)
                            on:change=move |e| { let v = event_target_value(&e); put(key, (v != dflt).then_some(v)) }>
                            {SCROLL_EDGES.iter().map(|(v, k)| {
                                view! { <option value=*v selected=move || get(key).as_deref().unwrap_or(dflt) == *v>{ui.t(k)}</option> }
                            }).collect_view()}
                        </select>
                    </div>
                </div>
            </div>
        }
    };
    let num = move |key: &'static str,
                    label: &'static str,
                    unit: &'static str,
                    placeholder: &'static str| {
        view! {
            <div class="style-row" data-scroll=key>
                <span class="style-label" class:is-here=move || get(key).is_some() title=ui.tx(&format!("{label}-help"), &[])><span class="style-label-text">{ui.t(label)}</span></span>
                <div class="style-control">
                    <div class="nbox has-units">
                        <input class="nbox-input" inputmode="decimal" placeholder=placeholder aria-label=ui.t(label)
                            prop:value=move || get(key).unwrap_or_default()
                            on:change=move |e| {
                                let v = event_target_value(&e).trim().replace(',', ".");
                                put(key, v.parse::<f64>().ok().map(fmt_num));
                            }/>
                        <span class="nbox-suffix">{unit}</span>
                    </div>
                </div>
            </div>
        }
    };
    // Valeurs « départ:arrivée » d'une propriété.
    let pair = move |k: &str| -> Option<(String, String)> {
        get(k).and_then(|v| {
            v.split_once(':')
                .map(|(a, b)| (a.to_string(), b.to_string()))
        })
    };
    // Déplacements (x, y) : en px, ou en % de la taille du calque (D-215). Un nombre seul garde
    // l'unité affichée ; « % » ou « px » tapé la change.
    let set_end = move |k: &'static str, from: bool, v: String| {
        let v = v.trim().replace(',', ".").to_lowercase();
        let (a, b) = pair(k).unwrap_or_default();
        let was = if from { &a } else { &b }.ends_with('%');
        let pct = matches!(k, "x" | "y") && (v.ends_with('%') || (was && !v.ends_with("px")));
        let Ok(n) = v
            .trim_end_matches('%')
            .trim_end_matches("px")
            .trim()
            .parse::<f64>()
        else {
            return;
        };
        let n = format!("{}{}", fmt_num(n), if pct { "%" } else { "" });
        let s = if from {
            format!("{n}:{b}")
        } else {
            format!("{a}:{n}")
        };
        put(k, Some(s));
    };
    // Unité affichée d'une valeur : % tapé, sinon celle de la propriété.
    let unit_of =
        |v: &str, dflt: &'static str| -> &'static str { if v.ends_with('%') { "%" } else { dflt } };
    let add = move |e: leptos::ev::MouseEvent| {
        use crate::ctxmenu::{CtxItem, open};
        let items: Vec<CtxItem> = SCROLL_PROPS
            .iter()
            .filter(|(k, ..)| pair(k).is_none())
            .map(|(k, label, _, d)| {
                let (k, d) = (*k, *d);
                CtxItem::new(ui.now(label, &[]), move || put(k, Some(d.to_string())))
            })
            .collect();
        open(ui, &e, items);
    };
    view! {
        <div class="scroll-custom">
            <div class="style-row" data-scroll="follow">
                <span class="style-label" class:is-here=move || get("follow").is_some() title=ui.t("scroll-follow-help")><span class="style-label-text">{ui.t("scroll-follow")}</span></span>
                <div class="style-control">
                    <div class="seg seg--small" role="radiogroup" aria-label=ui.t("scroll-follow")>
                        {[("layer", "scroll-follow-layer"), ("section", "scroll-follow-section"), ("page", "scroll-follow-page")].into_iter().map(|(v, k)| {
                            let on = move || follow() == v;
                            view! {
                                <button role="radio" data-follow=v class:is-on=on aria-checked=move || on().to_string() title=ui.tx(&format!("{k}-help"), &[])
                                    on:click=move |_| put("follow", (v != "layer").then(|| v.to_string()))>{ui.t(k)}</button>
                            }
                        }).collect_view()}
                    </div>
                </div>
            </div>
            <Show when=move || follow() != "page">
                {edge_row("start", "scroll-start", "top-bottom")}
                {edge_row("end", "scroll-end", "bottom-top")}
            </Show>
            <div class="scroll-kf-head" aria-hidden="true"><span></span><span>{ui.t("scroll-from")}</span><span></span><span>{ui.t("scroll-to")}</span><span></span></div>
            {move || SCROLL_PROPS.iter().filter_map(|(k, label, unit, _)| {
                let (a, b) = pair(k)?;
                let k: &'static str = k;
                Some(view! {
                    <div class="scroll-kf" data-prop=k>
                        <span>{ui.t(label)}</span>
                        <div class="nbox has-units"><input class="nbox-input is-set" inputmode="decimal" data-end="from" prop:value=a.trim_end_matches('%').to_string() aria-label=ui.tx("scroll-from-of", &[("name", ui.tx(label, &[]))])
                            title=matches!(k, "x" | "y").then(|| ui.tx("scroll-move-help", &[]))
                            on:change=move |e| set_end(k, true, event_target_value(&e))/><span class="nbox-suffix">{unit_of(&a, unit)}</span></div>
                        <span class="scroll-arrow" aria-hidden="true">"→"</span>
                        <div class="nbox has-units"><input class="nbox-input" inputmode="decimal" data-end="to" prop:value=b.trim_end_matches('%').to_string() aria-label=ui.tx("scroll-to-of", &[("name", ui.tx(label, &[]))])
                            title=matches!(k, "x" | "y").then(|| ui.tx("scroll-move-help", &[]))
                            on:change=move |e| set_end(k, false, event_target_value(&e))/><span class="nbox-suffix">{unit_of(&b, unit)}</span></div>
                        <button class="icon-btn icon-btn--small" data-action="scroll-prop-remove" title=ui.t("action-remove") aria-label=ui.t("action-remove")
                            on:click=move |_| put(k, None)>{icons::close()}</button>
                    </div>
                })
            }).collect_view()}
            <button class="btn btn--small scroll-add" data-action="scroll-prop-add"
                prop:disabled=move || SCROLL_PROPS.iter().all(|(k, ..)| pair(k).is_some())
                on:click=add>{icons::plus()}<span>{ui.t("scroll-add-prop")}</span></button>
            {num("smooth", "scroll-smooth", "s", "0")}
            {num("speed", "scroll-speed", "%", "100")}
        </div>
    }
}

/// Nombre écrit sans zéros inutiles (`0.8`, `60`).
fn fmt_num(n: f64) -> String {
    let s = format!("{:.2}", n);
    let s = s.trim_end_matches('0').trim_end_matches('.');
    if s == "-0" { "0".into() } else { s.to_string() }
}

/// Ligne d'un réglage : libellé (bleu si réglé ici), contrôle.
pub(crate) fn setting_row(
    ui: Ui,
    f: Family,
    s: Setting,
    anim: Memo<Option<Anim>>,
    write: StoredValue<impl Fn(Option<Anim>) + Send + Sync + 'static>,
) -> AnyView {
    let key = setting_key(s);
    let current = move || anim.get().unwrap_or_default();
    let is_here = move || anim.with(|a| a.as_ref().is_some_and(|a| a.has(key)));
    let update = move |g: &dyn Fn(&mut Anim)| {
        let mut a = anim.get_untracked().unwrap_or_default();
        g(&mut a);
        write.with_value(|w| w(Some(a)));
    };
    let (label, help) = match s {
        Setting::Trigger => ("anim-trigger", None),
        Setting::Split => ("anim-split", None),
        Setting::Dur => (
            "anim-dur",
            Some(match f {
                Family::Loop => "anim-dur-loop-help",
                Family::Text => "anim-dur-text-help",
                _ => "anim-dur-help",
            }),
        ),
        Setting::Delay => ("anim-delay", Some("anim-delay-help")),
        Setting::Ease => ("anim-ease", None),
        Setting::Dist => ("anim-dist", Some("anim-dist-help")),
        Setting::Stagger => (
            "anim-stagger",
            Some(if f == Family::Text {
                "anim-stagger-text-help"
            } else {
                "anim-stagger-help"
            }),
        ),
        Setting::Amount => ("anim-amount", Some("anim-amount-help")),
        Setting::Mirror => ("anim-mirror", Some("anim-mirror-help")),
        Setting::Dir => ("anim-dir", None),
        Setting::Pause => ("anim-pause", None),
        Setting::Replay => ("anim-replay", Some("anim-replay-help")),
        Setting::Opposite => ("anim-opposite", Some("anim-opposite-help")),
        Setting::Speed => ("anim-speed", Some("anim-speed-help")),
        Setting::Fade => ("anim-fade", Some("anim-fade-help")),
        Setting::From => ("anim-from", Some("anim-from-help")),
    };
    let label_view = view! {
        <span class="style-label" class:is-here=is_here title=move || help.map(|h| ui.tx(h, &[])).unwrap_or_default()>
            <span class="style-label-text">{ui.t(label)}</span>
        </span>
    };
    let control = match s {
        Setting::Trigger | Setting::Split | Setting::Dir => {
            let options: &'static [(&'static str, &'static str)] = match s {
                Setting::Trigger => &[("view", "anim-trigger-view"), ("load", "anim-trigger-load")],
                Setting::Split => &[
                    ("chars", "anim-split-chars"),
                    ("words", "anim-split-words"),
                    ("lines", "anim-split-lines"),
                ],
                _ => &[
                    ("left", "anim-dir-left"),
                    ("right", "anim-dir-right"),
                    ("up", "anim-dir-up"),
                    ("down", "anim-dir-down"),
                ],
            };
            view! {
                <div class="seg" role="radiogroup">
                    {options.iter().map(|(v, k)| {
                        let v: &'static str = v;
                        let shown = move || {
                            let a = current();
                            a.get(key).map(str::to_string).or_else(|| a.fallback(f, key)).unwrap_or_default()
                        };
                        let on = move || is_here() && shown() == v;
                        let implied = move || !is_here() && shown() == v;
                        view! {
                            <button role="radio" class:is-on=on class:is-implied=implied aria-checked=move || (shown() == v).to_string()
                                title=move || match key {
                                    "trigger" => ui.tx(&format!("{k}-help"), &[]),
                                    "dir" => ui.tx(k, &[]),
                                    _ => String::new(),
                                }
                                aria-label=move || ui.tx(k, &[])
                                on:click=move |_| update(&|a| {
                                    a.set(f, key, Some(v.to_string()));
                                    // Découpe changée : décalage par défaut de la nouvelle découpe.
                                    if key == "split" {
                                        a.set(f, "stagger", None);
                                    }
                                })>{
                                    // Sens : flèches (libellé en info-bulle).
                                    match (key, v) {
                                        ("dir", "left") => icons::arrow_left(),
                                        ("dir", "right") => icons::arrow_right(),
                                        ("dir", "up") => icons::arrow_up(),
                                        ("dir", "down") => icons::arrow_down(),
                                        _ => view! { <span>{ui.t(k)}</span> }.into_any(),
                                    }
                                }</button>
                        }
                    }).collect_view()}
                </div>
            }
            .into_any()
        }
        // Courbe : bouton et fenêtre Ease / Spring (D-211).
        Setting::Ease => {
            let value = Signal::derive(move || {
                let a = current();
                a.get(key)
                    .map(str::to_string)
                    .or_else(|| a.fallback(f, key))
                    .unwrap_or_else(|| "smooth".into())
            });
            view! {
                <crate::curve::CurveField value=value field_key=f.id()
                    set=Callback::new(move |v: String| update(&|a| a.set(f, key, Some(v.clone()))))
                    on_preview=Callback::new(move |_| {
                        // Joue l'animation comme le bouton de lecture de son moment.
                        let doc = web_sys::window().and_then(|w| w.document());
                        if let Some(b) = doc.and_then(|d| d.query_selector(&format!(".dock-panel[data-panel=\"interactions\"] .anim-family[data-family=\"{}\"] .anim-play", f.id())).ok().flatten()) {
                            use wasm_bindgen::JsCast;
                            if let Ok(b) = b.dyn_into::<web_sys::HtmlElement>() {
                                b.click();
                            }
                        }
                    })/>
            }
            .into_any()
        }
        Setting::Mirror => view! {
            <label class="switch">
                <input type="checkbox"
                    prop:checked=move || { let a = current(); a.get(key).map(str::to_string).or_else(|| a.fallback(f, key)).as_deref() == Some("on") }
                    on:change=move |e| { let on = event_target_checked(&e); update(&|a| a.set(f, key, Some(if on { "on" } else { "off" }.into()))) }/>
                <span class="switch-track"></span>
            </label>
        }
        .into_any(),
        Setting::Pause | Setting::Replay | Setting::Opposite => view! {
            <label class="switch">
                <input type="checkbox" prop:checked=move || current().has(key)
                    on:change=move |e| { let on = event_target_checked(&e); update(&|a| a.flag(key, on)) }/>
                <span class="switch-track"></span>
            </label>
        }
        .into_any(),
        // Texte de départ (espaces écrits %20 dans la valeur de l'attribut).
        Setting::From => {
            let shown = move || {
                anim.with(|a| a.as_ref().and_then(|a| a.get(key).map(|v| v.replace("%20", " "))))
                    .unwrap_or_default()
            };
            let commit = move |v: String| {
                let v = v.trim().replace(' ', "%20");
                update(&|a| a.set(f, key, (!v.is_empty()).then(|| v.clone())));
            };
            view! {
                <input class="input" type="text" spellcheck="false" class:is-here=is_here
                    prop:value=shown aria-label=ui.t(label)
                    on:change=move |e| commit(event_target_value(&e))
                    on:keydown=move |e: leptos::ev::KeyboardEvent| if e.key() == "Enter" { commit(event_target_value(&e)) }/>
            }
            .into_any()
        }
        Setting::Dur
        | Setting::Delay
        | Setting::Dist
        | Setting::Stagger
        | Setting::Amount
        | Setting::Speed
        | Setting::Fade => {
            let unit = match s {
                Setting::Dist | Setting::Fade => "px",
                Setting::Speed => "px/s",
                Setting::Amount => "%",
                _ => "s",
            };
            let shown = move || anim.with(|a| a.as_ref().and_then(|a| a.get(key).map(str::to_string)).unwrap_or_default());
            let placeholder = move || current().fallback(f, key).unwrap_or_default();
            let commit = move |v: String| {
                let v = v.trim().replace(',', ".");
                let v = v.trim_end_matches(unit).trim().to_string();
                if !v.is_empty() && v.parse::<f64>().map_or(true, |n| !n.is_finite() || n < 0.0) {
                    return;
                }
                update(&|a| a.set(f, key, (!v.is_empty()).then(|| v.clone())));
            };
            view! {
                <div class="nbox has-units" class:is-here=is_here>
                    <input class="nbox-input" type="text" inputmode="decimal" spellcheck="false"
                        prop:value=shown placeholder=placeholder aria-label=ui.t(label)
                        on:change=move |e| commit(event_target_value(&e))
                        on:keydown=move |e: leptos::ev::KeyboardEvent| if e.key() == "Enter" { commit(event_target_value(&e)) }/>
                    <span class="nbox-suffix" aria-hidden="true">{unit}</span>
                </div>
            }
            .into_any()
        }
    };
    view! {
        <div class="style-row" data-setting=key>
            {label_view}
            <div class="style-control">{control}</div>
        </div>
    }
    .into_any()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn valeur_lue_et_ecrite() {
        let mut a = Anim::parse("up dur=0.8 replay");
        assert_eq!(a.preset, "up");
        assert_eq!(a.get("dur"), Some("0.8"));
        assert!(a.has("replay"));
        // Valeur par défaut : retirée.
        a.set(Family::Appear, "dur", Some("0.6".into()));
        a.set(Family::Appear, "delay", Some("0.2".into()));
        assert_eq!(a.write(), "up replay delay=0.2");
        a.flag("replay", false);
        assert_eq!(a.write(), "up delay=0.2");
        // Changement d'animation : réglages qui ne s'appliquent plus retirés.
        let mut b = Anim::parse("up dist=48 delay=0.2");
        b = b.with_preset(Family::Appear, "fade");
        assert_eq!(b.write(), "fade delay=0.2");
        // Boucle : aller-retour par défaut selon l'animation.
        let mut c = Anim::parse("pulse");
        c.set(Family::Loop, "mirror", Some("on".into()));
        assert_eq!(c.write(), "pulse");
        c = c.with_preset(Family::Loop, "spin");
        c.set(Family::Loop, "mirror", Some("on".into()));
        assert_eq!(c.write(), "spin mirror=on");
        // Texte : décalage par défaut selon la découpe.
        let t = Anim::parse("fade split=chars");
        assert_eq!(t.fallback(Family::Text, "stagger").as_deref(), Some("0.03"));
    }

    #[test]
    fn animations_et_libelles() {
        for f in FAMILIES {
            assert!(!f.presets().is_empty());
            for p in f.presets() {
                assert!(!preset_key(f, p).is_empty());
                for s in f.settings(p) {
                    let k = setting_key(s);
                    // Texte de départ des palettes : vide par défaut (lettres au hasard).
                    if !matches!(
                        s,
                        Setting::Replay | Setting::Pause | Setting::Opposite | Setting::From
                    ) {
                        assert!(
                            Anim::parse(p).fallback(f, k).is_some(),
                            "{} {p} {k}",
                            f.id()
                        );
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod act_keys {
    /// Chaque action a son libellé et son info-bulle (`act-copy-help` manquait, D-217).
    #[test]
    fn libelles_et_aides_des_actions() {
        let en = include_str!("../../../crates/revel-i18n/locales/en/revel.ftl");
        for (_, k) in super::ACTS {
            assert!(en.contains(&format!("\n{k} = ")), "{k}");
            assert!(en.contains(&format!("\n{k}-help = ")), "{k}-help");
        }
    }
}
