//! Panneau de styles (étapes 2.6, 2.8 ; D-18, D-20) : styles détenus par Revel, modèle Webflow,
//! contrôles visuels et noms simples.
//!
//! On règle une **classe** de l'élément (ou leur combinaison), éventuellement un **état**
//! (survol…), au **point de rupture** affiché. La règle correspondante est modifiée ; si elle
//! n'existe pas, la première valeur la crée à sa place dans la cascade. Chaque valeur indique son
//! origine (réglée ici, héritée d'un écran plus large ou de l'état de base) ; la valeur effective
//! de l'élément (calculée dans le canevas) sert d'indication.

mod background;
mod color;
mod controls;
mod ctx;
mod fx;
mod layout;
mod sections;
mod textbar;
mod textstyle;

pub(crate) use color::{ColorInput, site_color_css};
pub use ctx::watched;
pub(crate) use ctx::{bp_name, find_rule, style_command};

use crate::editor::Ed;
use crate::{Ui, icons};
pub(crate) use ctx::Sx;
use layout::{ChildSection, LayoutSection};
use leptos::ev;
use leptos::prelude::*;
use revel_edit::Command;
use revel_model::Node;
use sections::*;
pub(crate) use sections::{font_items, font_label, weight_items};
pub(crate) use textbar::TextBar;
use wasm_bindgen::JsCast;

/// États proposés (pseudo-classes ajoutées au sélecteur).
const STATES: &[(&str, &str)] = &[
    ("", "styles-state-none"),
    (":hover", "styles-state-hover"),
    (":active", "styles-state-active"),
    (":focus-visible", "styles-state-focus"),
    // Champ ou bouton sélectionné, à la souris comme au clavier.
    (":focus", "styles-state-focus-any"),
    // Bouton ou champ désactivé (flèche d'un carrousel arrivé au bout).
    (":disabled", "styles-state-disabled"),
    // Lien vers la page affichée (marqué à la génération).
    ("[aria-current=\"page\"]", "styles-state-current"),
    // Onglet, filtre, élément pris au hasard : classe posée par le script du site.
    (".is-active", "styles-state-is-active"),
    // Élément placé dans un élément actif (le texte d'un onglet actif…).
    ("^.is-active", "styles-state-in-active"),
    // Interrupteur éteint (son, musique), et ce qu'il contient.
    // Accordéon ouvert (`details`), et ce qu'il contient : le canevas l'ouvre pendant le réglage.
    ("[open]", "styles-state-open"),
    ("^[open]", "styles-state-in-open"),
    ("[aria-pressed=\"false\"]", "styles-state-off"),
    ("^[aria-pressed=\"false\"]", "styles-state-in-off"),
    // Média au survol lancé (vidéo) ou chargé (image) : classe posée par le script du site.
    (".is-ready", "styles-state-ready"),
    // Élément arrêté par « Lire ou mettre en pause » (en-tête dont la vidéo est en pause) : ce
    // qu'il contient (texte « Lire la vidéo » du bouton).
    ("^.is-paused", "styles-state-in-paused"),
    // Lecteur vidéo lancé : ce qu'il contient (image de couverture cachée…).
    ("^.is-playing", "styles-state-in-playing"),
    // Menu ouvert (barre de navigation sur téléphone) : ce qu'il contient.
    ("^.is-open", "styles-state-in-open-menu"),
    // Panier vide (outil Panier) : ce qu'il contient (total, bouton de commande).
    ("^.is-empty", "styles-state-in-empty-cart"),
    // Bouton « Copier le lien » qui vient de copier, et ce qu'il contient (D-172).
    (".is-copied", "styles-state-copied"),
    ("^.is-copied", "styles-state-in-copied"),
    // Parties ajoutées avant et après le contenu (trait, pastille, guillemet…) (D-169).
    ("::before", "styles-state-before"),
    ("::after", "styles-state-after"),
];

/// État « ancêtre survolé » ou « ancêtre atteint au clavier » (`^.carte:hover`) : (classe, clé du
/// libellé). Proposé par le canevas pour chaque ancêtre qui porte une classe (D-169).
pub(crate) fn ancestor_state(st: &str) -> Option<(String, &'static str)> {
    let rest = st.strip_prefix("^.")?;
    let (cls, key) = match rest.strip_suffix(":hover") {
        Some(c) => (c, "styles-state-in-hover"),
        None => (
            rest.strip_suffix(":focus-visible")?,
            "styles-state-in-focus",
        ),
    };
    (!cls.is_empty() && !cls.contains([' ', ':', '.', '['])).then(|| (format!(".{cls}"), key))
}

/// Nom de l'élément englobant l'élément sélectionné qui porte la classe `cls` (nom de calque,
/// sinon nom d'après son rôle).
fn ancestor_name(ui: Ui, ed: Ed, cls: &str) -> Option<String> {
    let at = ed.selected_target()?;
    ed.doc.with_untracked(|d| {
        let d = d.as_ref()?;
        let mut cur = at.clone();
        for _ in 0..64 {
            let (parent, _) = revel_edit::address::locate(d, &cur).ok()?;
            cur = revel_edit::Target {
                owner: cur.owner.clone(),
                node: parent.node?,
            };
            let n = revel_edit::address::node(d, &cur).ok()?;
            if classes_of(n).iter().any(|c| c == cls) {
                if let Some(name) = revel_model::layer_name(n) {
                    return Some(name.to_string());
                }
                // Racine d'un composant (D-221) : « Survol de <composant> », comme Framer nomme
                // la variante du composant.
                if let revel_edit::address::Owner::Component(id) = &cur.owner
                    && revel_edit::address::locate(d, &cur)
                        .ok()
                        .is_some_and(|(p, _)| p.node.is_none())
                    && let Some(name) = d.component(id).and_then(|c| c.name.clone())
                {
                    return Some(name);
                }
                if let Node::Element { tag, attrs, .. } = n {
                    return Some(crate::names::element_name(
                        ui,
                        tag,
                        &crate::names::with_base(classes_of(n).join(" "), attrs),
                    ));
                }
                return None;
            }
        }
        None
    })
}

/// Texte d'une partie « avant » ou « après » (`content`) : montré dans ces deux états seulement.
/// Un texte est écrit entre guillemets ; `counter(…)`, `attr(…)`, `url(…)` et les mots-clés sont
/// gardés tels quels (D-169).
#[component]
fn PartContent(sx: Sx) -> impl IntoView {
    let ui = sx.ui;
    let on = move || {
        let s = sx.state.get();
        s.ends_with("::before") || s.ends_with("::after")
    };
    let raw = |v: &str| {
        ["counter(", "counters(", "attr(", "url("]
            .iter()
            .any(|f| v.starts_with(f))
            || matches!(v, "none" | "normal" | "open-quote" | "close-quote")
    };
    let text = move || {
        let v = sx.get("content").here.unwrap_or_default();
        let v = v.trim();
        match v.strip_prefix('"').and_then(|x| x.strip_suffix('"')) {
            Some(x) => x.replace("\\\"", "\"").replace("\\\\", "\\"),
            None => v.to_string(),
        }
    };
    view! {
        <Show when=on>
            <div class="part-content">
                <controls::Row sx props=&["content"] key="styles-content">
                    <input class="input" spellcheck="false" aria-label=ui.t("styles-content") prop:value=text
                        on:change=move |e| {
                            let v = event_target_value(&e);
                            let css = if raw(v.trim()) {
                                v.trim().to_string()
                            } else {
                                format!("\"{}\"", v.replace('\\', "\\\\").replace('"', "\\\""))
                            };
                            sx.set("content", Some(css));
                        }/>
                </controls::Row>
            </div>
        </Show>
    }
}

/// Champ « Ajouter une classe » des pastilles : propose les classes du site d'après la place de
/// l'élément (voisins, classe du parent, même balise), filtrées par la saisie ; ↑ ↓ pour choisir,
/// Entrée pour ajouter (la classe proposée ou celle saisie), Échap pour fermer.
#[component]
fn ClassAdd(
    add: Callback<String>,
    has_classes: Signal<bool>,
    /// Autres sélecteurs proposés en fin de liste (sélecteur, libellé) : toutes les balises de ce
    /// type, balises dans une classe.
    extras: Signal<Vec<(String, String)>>,
    choose_sel: Callback<String>,
) -> impl IntoView {
    use revel_edit::classes::Why;
    let ui = expect_context::<Ui>();
    let ed = expect_context::<Ed>();
    let typed = RwSignal::new(String::new());
    let open = RwSignal::new(false);
    let hl = RwSignal::new(None::<usize>);
    let focused = RwSignal::new(false);
    let input = NodeRef::<leptos::html::Input>::new();
    let list = Memo::new(move |_| {
        if !open.get() {
            return Vec::new();
        }
        let Some(at) = ed.selected_target() else {
            return Vec::new();
        };
        let q = typed.get().trim().trim_start_matches('.').to_lowercase();
        ed.doc.with(|d| {
            d.as_ref()
                .map(|d| {
                    revel_edit::classes::suggest(d, &at)
                        .into_iter()
                        .filter(|(n, _)| q.is_empty() || n.to_lowercase().contains(&q))
                        .take(8)
                        .collect::<Vec<_>>()
                })
                .unwrap_or_default()
        })
    });
    // Nom saisi absent des classes proposées : « Créer ».
    let create = Memo::new(move |_| {
        let q = typed.get().trim().trim_start_matches('.').to_string();
        (!q.is_empty()
            && revel_edit::classes::valid_name(&q)
            && !list.with(|l| l.iter().any(|(n, _)| *n == q)))
        .then_some(q)
    });
    let more = Memo::new(move |_| {
        if !open.get() {
            return Vec::new();
        }
        let q = typed.get().trim().to_lowercase();
        extras
            .get()
            .into_iter()
            .filter(|(sel, label)| {
                q.is_empty() || label.to_lowercase().contains(&q) || sel.to_lowercase().contains(&q)
            })
            .collect::<Vec<_>>()
    });
    let count = move || {
        list.with(Vec::len) + usize::from(create.with(Option::is_some)) + more.with(Vec::len)
    };
    let pick = move |name: String| {
        add.run(name);
        typed.set(String::new());
        hl.set(None);
        if let Some(i) = input.get_untracked() {
            i.set_value("");
        }
    };
    let leave = move || {
        typed.set(String::new());
        hl.set(None);
        open.set(false);
        if let Some(i) = input.get_untracked() {
            i.set_value("");
            let _ = i.blur();
        }
    };
    let choose = move |i: usize| {
        let n = list.with_untracked(Vec::len);
        let c = usize::from(create.with_untracked(Option::is_some));
        if i < n {
            pick(list.with_untracked(|l| l[i].0.clone()));
        } else if i < n + c {
            if let Some(c) = create.get_untracked() {
                pick(c);
            }
        } else if let Some((sel, _)) = more.with_untracked(|m| m.get(i - n - c).cloned()) {
            choose_sel.run(sel);
            leave();
        }
    };
    let why_key = |w: Why| match w {
        Why::Sibling => "class-why-sibling",
        Why::Family => "class-why-family",
        Why::Neighbour => "class-why-neighbour",
        Why::SameTag => "class-why-tag",
        Why::Other => "class-why-other",
    };
    let keydown = move |e: ev::KeyboardEvent| {
        let n = count();
        match e.key().as_str() {
            "ArrowDown" if n > 0 => {
                e.prevent_default();
                open.set(true);
                hl.update(|h| *h = Some(h.map_or(0, |h| (h + 1) % n)));
            }
            "ArrowUp" if n > 0 => {
                e.prevent_default();
                hl.update(|h| *h = Some(h.map_or(n - 1, |h| (h + n - 1) % n)));
            }
            "Enter" => {
                e.prevent_default();
                match hl.get_untracked() {
                    Some(i) => choose(i),
                    None => {
                        let q = typed.get_untracked();
                        if !q.trim().is_empty() {
                            pick(q);
                        }
                    }
                }
            }
            "Escape" if open.get_untracked() => {
                e.stop_propagation();
                open.set(false);
                hl.set(None);
            }
            _ => {}
        }
    };
    let visible = move || open.get() && count() > 0;
    view! {
        <input class="selector-add" node_ref=input autocomplete="off" spellcheck="false"
            // Sans saisie : un simple « + » ; le champ s'ouvre au clic.
            class:is-idle=move || !focused.get()
            placeholder=move || if !focused.get() { "+".to_string() } else if has_classes.get() { ui.tx("styles-class-new", &[]) } else { ui.tx("styles-class-first", &[]) }
            title=ui.t("styles-class-new")
            aria-label=ui.t("styles-class-new") role="combobox" aria-autocomplete="list"
            aria-expanded=move || (open.get() && count() > 0).to_string()
            on:focus=move |_| { focused.set(true); open.set(true); }
            on:blur=move |_| { focused.set(false); open.set(false); hl.set(None); }
            on:input=move |e| { typed.set(event_target_value(&e)); open.set(true); hl.set(None); }
            on:keydown=keydown/>
        <Show when=visible>
            <div class="class-suggest" role="listbox" aria-label=ui.t("styles-class-suggest")>
                {move || {
                    let mut prev: Option<Why> = None;
                    list.get().into_iter().enumerate().map(|(i, (name, why))| {
                        let sep = prev.is_some_and(|p| p != why);
                        prev = Some(why);
                        let n2 = name.clone();
                        let n3 = name.clone();
                        view! {
                            {sep.then(|| view! { <div class="menu-sep" role="separator"></div> })}
                            <button class="menu-item class-suggest-item" role="option" data-class=n3
                                class:is-hl=move || hl.get() == Some(i) aria-selected=move || (hl.get() == Some(i)).to_string()
                                title=ui.t(why_key(why))
                                on:mousedown=move |e| { e.prevent_default(); pick(n2.clone()); }
                                on:mouseenter=move |_| hl.set(Some(i))>
                                <span class="class-suggest-dot"></span><span class="class-suggest-name">{name}</span>
                            </button>
                        }
                    }).collect_view()
                }}
                {move || create.get().map(|c| {
                    let i = list.with(Vec::len);
                    let c2 = c.clone();
                    view! {
                        {(i > 0).then(|| view! { <div class="menu-sep" role="separator"></div> })}
                        <button class="menu-item class-suggest-item is-create" role="option" data-create=c.clone()
                            class:is-hl=move || hl.get() == Some(i) aria-selected=move || (hl.get() == Some(i)).to_string()
                            on:mousedown=move |e| { e.prevent_default(); pick(c2.clone()); }
                            on:mouseenter=move |_| hl.set(Some(i))>
                            {icons::plus()}<span class="class-suggest-name">{ui.tx("styles-class-create", &[("name", c.clone())])}</span>
                        </button>
                    }
                })}
                // Autres sélecteurs : toutes les balises de ce type, balises dans la classe.
                {move || {
                    let base = list.with(Vec::len) + usize::from(create.with(Option::is_some));
                    let m = more.get();
                    let sep = base > 0 && !m.is_empty();
                    view! {
                        {sep.then(|| view! { <div class="menu-sep" role="separator"></div> })}
                        {m.into_iter().enumerate().map(|(j, (sel, label))| {
                            let i = base + j;
                            let s2 = sel.clone();
                            view! {
                                <button class="menu-item class-suggest-item is-sel" role="option" data-sel=sel.clone()
                                    class:is-hl=move || hl.get() == Some(i) aria-selected=move || (hl.get() == Some(i)).to_string()
                                    on:mousedown=move |e| { e.prevent_default(); choose_sel.run(s2.clone()); leave(); }
                                    on:mouseenter=move |_| hl.set(Some(i))>
                                    {icons::tag()}<span class="class-suggest-name">{label}</span>
                                </button>
                            }
                        }).collect_view()}
                    }
                }}
            </div>
        </Show>
    }
}

/// États toujours proposés (tout élément se survole) ; les autres le sont d'après l'élément
/// (canevas : `--rv-states`) ou s'ils ont déjà des styles pour la classe.
const ALWAYS: &[&str] = &["", ":hover"];
/// États des éléments qui réagissent au clic et au clavier, en tête du menu.
const BASIC: &[&str] = &["", ":hover", ":active", ":focus-visible"];

/// Menu « État » du panneau de styles : Normal et Survol, puis les états utiles à l'élément
/// (appui, focus, page actuelle, onglet actif, accordéon ouvert…), un point devant ceux qui ont
/// des styles pour la classe choisie.
#[component]
fn StateMenu(sx: Sx) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let ed = sx.ed;
    let id = ctx::menu_id();
    let state = sx.state;
    // États réglés pour la classe (tous écrans confondus).
    let styled = Memo::new(move |_| {
        let sel = sx.selector.get();
        if sel.is_empty() {
            return Vec::new();
        }
        let scope = sx.scope.get();
        let root = sx.root_selected();
        ed.doc.with(|d| {
            let Some(d) = d.as_ref() else {
                return Vec::new();
            };
            STATES
                .iter()
                .map(|(st, _)| *st)
                .filter(|st| {
                    let full = ctx::scoped(&scope, root, &sel, st);
                    d.style_rules()
                        .any(|r| r.selector == full && !r.decls.is_empty())
                })
                .collect()
        })
    });
    let shown = Memo::new(move |_| {
        let ctx_states = sx.computed("--rv-states");
        let useful: Vec<&str> = ctx_states.lines().collect();
        let set = styled.get();
        let cur = state.get();
        STATES
            .iter()
            .filter(|(st, _)| {
                ALWAYS.contains(st) || useful.contains(st) || set.contains(st) || *st == cur
            })
            .map(|(st, k)| (*st, *k))
            .collect::<Vec<_>>()
    });
    // États d'un ancêtre proposés par le canevas, plus celui en cours ; un point devant ceux qui
    // ont des styles.
    let around = Memo::new(move |_| {
        let ctx_states = sx.computed("--rv-states");
        let cur = state.get();
        let mut list: Vec<String> = ctx_states
            .lines()
            .filter(|l| ancestor_state(l).is_some())
            .map(str::to_string)
            .collect();
        // Sans les classes (D-207) : les deux éléments englobants les plus proches seulement (le
        // parent et le suivant), nommés comme dans les calques.
        if !ui.settings.with(|s| s.classes) {
            let mut seen: Vec<String> = Vec::new();
            list.retain(|st| {
                let Some((cls, _)) = ancestor_state(st) else {
                    return true;
                };
                if seen.len() >= 2 && !seen.contains(&cls) {
                    return false;
                }
                if !seen.contains(&cls) {
                    seen.push(cls);
                }
                true
            });
        }
        if ancestor_state(&cur).is_some() && !list.contains(&cur) {
            list.push(cur);
        }
        let sel = sx.selector.get();
        let scope = sx.scope.get();
        let root = sx.root_selected();
        ed.doc.with(|d| {
            list.into_iter()
                .map(|st| {
                    let full = ctx::scoped(&scope, root, &sel, &st);
                    let set = d.as_ref().is_some_and(|d| {
                        d.style_rules()
                            .any(|r| r.selector == full && !r.decls.is_empty())
                    });
                    (st, set)
                })
                .collect::<Vec<_>>()
        })
    });
    // Sans les classes (D-207) : l'élément englobant est nommé comme dans les calques.
    let named = move |cls: String| -> String {
        if ui.settings.with_untracked(|s| s.classes) {
            return cls;
        }
        ancestor_name(ui, ed, cls.trim_start_matches('.')).unwrap_or(cls)
    };
    let label = move || {
        let cur = state.get();
        if let Some((name, key)) = ancestor_state(&cur) {
            return ui.tx(key, &[("name", named(name))]);
        }
        STATES
            .iter()
            .find(|(st, _)| *st == cur)
            .map(|(_, k)| ui.tx(k, &[]))
            .unwrap_or(cur)
    };
    let around_item = move |st: String, set: bool| {
        let (name, key) = ancestor_state(&st).unwrap_or_default();
        let name = named(name);
        let help = format!("{key}-help");
        let (s1, s2, s3, s4) = (st.clone(), st.clone(), st.clone(), st.clone());
        let n2 = name.clone();
        view! {
            <button class="menu-item state-item" role="menuitemradio" data-state=st
                class:is-on=move || state.get() == s1
                aria-checked=move || (state.get() == s2).to_string()
                title=move || ui.tx(&help, &[("name", n2.clone())])
                on:click=move |_| { state.set(s3.clone()); sx.menu.set(None); }>
                <span class="state-dot" class:is-set=set></span>
                <span>{ui.tx(key, &[("name", name)])}</span>
                <span class="state-check">{move || (state.get() == s4).then(icons::check)}</span>
            </button>
        }
    };
    let item = move |st: &'static str, key: &'static str| {
        let help = format!("{key}-help");
        view! {
            <button class="menu-item state-item" role="menuitemradio" data-state=st
                class:is-on=move || state.get() == st
                aria-checked=move || (state.get() == st).to_string()
                title=move || ui.tx(&help, &[])
                on:click=move |_| { state.set(st.to_string()); sx.menu.set(None); }>
                <span class="state-dot" class:is-set=move || styled.with(|v| v.contains(&st))></span>
                <span>{ui.t(key)}</span>
                <span class="state-check">{move || (state.get() == st).then(icons::check)}</span>
            </button>
        }
    };
    view! {
        <div class="state-menu">
            <button class="state-btn pop-trigger" class:is-active=move || !state.get().is_empty()
                class:is-set=move || { let c = state.get(); !c.is_empty() && styled.with(|v| v.contains(&c.as_str())) }
                aria-haspopup="menu" aria-expanded=move || (sx.menu.get() == Some(id)).to_string()
                title=ui.t("styles-state") aria-label=ui.t("styles-state")
                on:click=move |_| sx.menu.update(|m| *m = if *m == Some(id) { None } else { Some(id) })>
                <span class="state-btn-label">{label}</span>{icons::chevron_down()}
            </button>
            <controls::Pop sx id narrow=true>
                <div class="pop-menu state-pop" role="menu" aria-label=ui.t("styles-state")>
                    {move || {
                        let list = shown.get();
                        let (basic, more): (Vec<_>, Vec<_>) = list.into_iter().partition(|(st, _)| BASIC.contains(st));
                        let sep = !more.is_empty();
                        view! {
                            {basic.into_iter().map(|(st, k)| item(st, k)).collect_view()}
                            {sep.then(|| view! { <div class="menu-sep" role="separator"></div> })}
                            {more.into_iter().map(|(st, k)| item(st, k)).collect_view()}
                        }
                    }}
                    {move || {
                        let list = around.get();
                        (!list.is_empty()).then(|| view! {
                            <div class="menu-sep" role="separator"></div>
                            {list.into_iter().map(|(st, set)| around_item(st, set)).collect_view()}
                        })
                    }}
                </div>
            </controls::Pop>
        </div>
    }
}

/// Sélecteur d'une classe dans un état : ajouté à la classe (`.onglet:hover`), ou, commençant par
/// `^`, porté par un élément qui la contient (`.is-active .onglet-texte`).
pub(crate) fn with_state(sel: &str, state: &str) -> String {
    match state.strip_prefix('^') {
        Some(outer) => format!("{outer} {sel}"),
        None => format!("{sel}{state}"),
    }
}

/// Classes littérales de l'élément ou de l'image (pas d'expression). Les champs d'une image
/// sont des expressions : sa classe est un texte entre guillemets (`"carte__image"`).
/// Classes réglées par le panneau Styles : celles de l'élément sans celles des styles de texte
/// (D-207), qui se règlent dans Settings › Styles et ne doivent pas entrer dans une combinaison.
pub(crate) fn set_classes(d: Option<&revel_model::Site>, n: &Node) -> Vec<String> {
    let all = classes_of(n);
    match d {
        Some(d) => revel_edit::textstyles::without_styles(d, &all),
        None => all,
    }
}

pub(crate) fn classes_of(n: &Node) -> Vec<String> {
    // Utilisation de composant : ses classes vont sur la racine du composant, pour cette
    // utilisation seulement (position, taille, marges propres, comme dans Framer).
    let value = class_text(n);
    let Some(v) = value else {
        return Vec::new();
    };
    // Classes ajoutées selon un champ : avec les autres (réglables en classes combinées).
    if v.contains("{%") {
        return revel_edit::style::cond_classes(&v)
            .map(|(base, conds)| {
                base.split_whitespace()
                    .map(str::to_string)
                    .chain(conds.into_iter().flat_map(|(_, c)| {
                        c.split_whitespace().map(str::to_string).collect::<Vec<_>>()
                    }))
                    .collect()
            })
            .unwrap_or_default();
    }
    if v.contains("{{") {
        return Vec::new();
    }
    v.split_whitespace().map(str::to_string).collect()
}

/// Attribut `class` d'un nœud, quelle que soit sa sorte (élément, utilisation, image optimisée :
/// classe de son raccourci ou classes calculées, D-223).
pub(crate) fn class_text(n: &Node) -> Option<String> {
    match n {
        Node::Image(img) => revel_edit::canvas::image_class(img),
        _ => n.attr("class").flatten().map(str::to_string),
    }
}

/// Commande qui remplace les classes d'un élément ou d'une image (`None` : plus de classe).
pub(crate) fn class_command(at: revel_edit::Target, n: &Node, list: &[String]) -> Option<Command> {
    // Classes ajoutées selon un champ gardées telles quelles ; les autres réécrites.
    let conds = class_text(n)
        .filter(|v| v.contains("{%"))
        .as_deref()
        .and_then(revel_edit::style::cond_classes)
        .map(|(_, c)| c)
        .unwrap_or_default();
    let base: Vec<&str> = list
        .iter()
        .map(String::as_str)
        .filter(|c| {
            !conds
                .iter()
                .any(|(_, x)| x.split_whitespace().any(|y| y == *c))
        })
        .collect();
    let mut value = base.join(" ");
    for (cond, cls) in &conds {
        value.push_str(&format!("{{% if {cond} %}} {cls}{{% endif %}}"));
    }
    let value = (!value.trim().is_empty()).then_some(value);
    // Image optimisée : la commande mène la valeur à la classe de son raccourci (D-223).
    n.attrs()?;
    Some(Command::SetAttr {
        at,
        name: "class".into(),
        value,
    })
}

/// Classe à créer pour un élément qui n'en a pas (comme Webflow : d'après sa nature,
/// numérotée si elle est déjà prise). Prise : portée par un élément, ou réglée (déclarations)
/// dans la feuille de style ; un nom laissé sans élément ni réglage (élément supprimé, valeurs
/// retirées) est repris plutôt que d'en créer un double (D-159).
pub(crate) fn new_class(d: &revel_model::Site, n: &Node) -> String {
    // Élément ajouté depuis le panneau Ajouter : sa nature (`grid`, `switch`…).
    let kind = match n {
        Node::Element { attrs, .. } => attrs
            .iter()
            .find(|a| a.name == revel_model::BASE_ATTR)
            .and_then(|a| a.value.clone()),
        _ => None,
    };
    // Utilisation de composant : d'après le nom du composant (`en-tete-instance`).
    let use_base = match n {
        Node::Use { component, .. } => Some(format!(
            "{}-instance",
            d.component(component)
                .map(|c| revel_model::slugify(&crate::names::component_name(c)))
                .filter(|s| !s.is_empty())
                .unwrap_or_else(|| "component".into())
        )),
        _ => None,
    };
    let base = match n {
        _ if use_base.is_some() => use_base.as_deref().unwrap_or("block"),
        _ if kind.is_some() => kind.as_deref().unwrap_or("block"),
        Node::Image(_) => "image",
        Node::Element { tag, .. } => match tag.to_ascii_lowercase().as_str() {
            "div" => "div-block",
            "img" | "picture" => "image",
            "h1" | "h2" | "h3" | "h4" | "h5" | "h6" => "heading",
            "p" => "paragraph",
            "a" => "link",
            "ul" | "ol" => "list",
            "li" => "list-item",
            "span" => "text-span",
            "strong" | "b" => "bold-text",
            "em" | "i" => "italic-text",
            "blockquote" => "block-quote",
            "main" => "main",
            "article" => "article",
            "aside" => "aside",
            "label" => "label",
            "section" => "section",
            "button" => "button",
            "nav" => "nav",
            "header" => "header",
            "footer" => "footer",
            "figure" => "figure",
            "video" => "video",
            "form" => "form",
            "input" => "input",
            _ => "block",
        },
        _ => "block",
    };
    let mut taken = std::collections::HashSet::new();
    for r in d.style_rules().filter(|r| !r.decls.is_empty()) {
        for part in r
            .selector
            .split(|c: char| !(c.is_alphanumeric() || c == '-' || c == '_' || c == '.'))
        {
            for c in part.split('.').skip(1) {
                taken.insert(c.to_string());
            }
        }
    }
    for (_, _, body) in d.owners() {
        revel_model::ids::walk(body, &mut |n| {
            for c in classes_of(n) {
                taken.insert(c);
            }
        });
    }
    (1..)
        .map(|i| {
            if i == 1 {
                base.to_string()
            } else {
                format!("{base}-{i}")
            }
        })
        .find(|c| !taken.contains(c))
        .unwrap_or_else(|| base.to_string())
}

/// Balises qu'on peut régler toutes ensemble (sélecteur de balise, comme « All Paragraphs »
/// et « Body (All Pages) » de Webflow), avec le libellé du choix.
const TAGS: &[(&str, &str)] = &[
    ("body", "styles-tag-body"),
    ("p", "styles-tag-p"),
    ("h1", "styles-tag-h1"),
    ("h2", "styles-tag-h2"),
    ("h3", "styles-tag-h3"),
    ("h4", "styles-tag-h4"),
    ("h5", "styles-tag-h5"),
    ("h6", "styles-tag-h6"),
    ("a", "styles-tag-a"),
    ("img", "styles-tag-img"),
    ("ul", "styles-tag-ul"),
    ("ol", "styles-tag-ol"),
    ("li", "styles-tag-li"),
    ("blockquote", "styles-tag-blockquote"),
    ("strong", "styles-tag-strong"),
    ("em", "styles-tag-em"),
    ("figure", "styles-tag-figure"),
    ("section", "styles-tag-section"),
    ("button", "styles-tag-button"),
    ("video", "styles-tag-video"),
    ("svg", "styles-tag-svg"),
    ("pre", "styles-tag-pre"),
    ("code", "styles-tag-code"),
];

/// Sélecteur de balise proposé pour l'élément (`p`, `body`…) et la clé de son libellé.
pub(crate) fn tag_selector(n: &Node) -> Option<(&'static str, &'static str)> {
    let tag = match n {
        Node::Element { tag, .. } => tag.to_ascii_lowercase(),
        Node::Image(_) => "img".into(),
        _ => return None,
    };
    TAGS.iter().find(|(t, _)| *t == tag).copied()
}

/// Balise réglable dans une classe ([`revel_edit::styleaudit::NESTED_TAGS`]).
pub(crate) fn nested_tag(n: &Node) -> Option<&'static str> {
    let tag = match n {
        Node::Element { tag, .. } => tag.to_ascii_lowercase(),
        Node::Image(_) => "img".into(),
        _ => return None,
    };
    revel_edit::styleaudit::NESTED_TAGS
        .iter()
        .find(|t| **t == tag)
        .copied()
}

/// `.classe balise` -> (classe, balise).
pub(crate) fn nested_of(sel: &str) -> Option<(&str, &str)> {
    let (cls, tag) = sel.split_once(' ')?;
    let cls = cls.strip_prefix('.')?;
    (!cls.contains('.') && revel_edit::styleaudit::NESTED_TAGS.contains(&tag)).then_some((cls, tag))
}

/// Libellé d'une balise (« Tous les paragraphes »).
pub(crate) fn tag_label_key(tag: &str) -> &'static str {
    TAGS.iter()
        .find(|(t, _)| *t == tag)
        .map(|(_, k)| *k)
        .unwrap_or("styles-tag-small")
}

/// Sélecteurs proposés : chaque classe, puis la combinaison de toutes (classe combinée).
/// Mode simple (D-178) : la combinaison de classes de l'élément `at` est aussi portée par un
/// autre élément du site (une règle écrite pour elle les toucherait tous les deux).
pub(crate) fn combination_shared(
    d: &revel_model::Site,
    at: &revel_edit::Target,
    classes: &[String],
) -> bool {
    if classes.is_empty() {
        return false;
    }
    let mut others = 0usize;
    let mut look = |nodes: &[Node]| {
        revel_model::ids::walk(nodes, &mut |n| {
            if revel_model::ids::node_id(n) == Some(at.node.as_str()) {
                return;
            }
            let own = classes_of(n);
            if classes.iter().all(|c| own.contains(c)) {
                others += 1;
            }
        });
    };
    for p in &d.pages {
        look(&p.body);
    }
    for l in &d.layouts {
        look(&l.body);
    }
    for c in &d.components {
        look(&c.body);
    }
    others > 0
}

pub(crate) fn candidates(classes: &[String]) -> Vec<String> {
    let mut v: Vec<String> = classes.iter().map(|c| format!(".{c}")).collect();
    if classes.len() > 1 {
        v.push(classes.iter().map(|c| format!(".{c}")).collect());
    }
    v
}

#[component]
pub fn Styles() -> impl IntoView {
    let ui = expect_context::<Ui>();
    let ed = expect_context::<Ed>();
    let sx = Sx::new(ui, ed);
    let selector = sx.selector;
    let state = sx.state;
    // État réglé montré dans le canevas quand il peut l'être (accordéon ouvert).
    Effect::new(move |_| {
        let st = state.get();
        ed.selected.track();
        ed.post(serde_json::json!({ "type": "state-preview", "state": st }));
    });
    on_cleanup(move || ed.post(serde_json::json!({ "type": "state-preview", "state": "" })));
    // Autre élément ou autre classe : plus de valeur de geste en cours.
    Effect::new(move |_| {
        ed.selected.track();
        selector.track();
        sx.live.set(Vec::new());
    });

    let node = Memo::new(move |_| {
        let t = ed.selected_target()?;
        ed.doc
            .with(|d| revel_edit::address::node(d.as_ref()?, &t).ok().cloned())
    });
    let classes = Memo::new(move |_| match node.get() {
        Some(n) => ed.doc.with(|d| set_classes(d.as_ref(), &n)),
        None => Vec::new(),
    });
    let is_use = Memo::new(move |_| matches!(node.get(), Some(Node::Use { .. })));
    // Choix « toutes les balises » : proposé pour un élément sans classe.
    let tag_sel = Memo::new(move |_| {
        node.get()
            .filter(|_| classes.with(Vec::is_empty))
            .and_then(|n| tag_selector(&n))
    });
    // Élément sans classe dans un élément qui en a une : « Tous les … dans .classe » (balises
    // dans une classe, D-151 : mots mis en valeur d'un titre, texte riche).
    let nested_sel = Memo::new(move |_| {
        let n = node.get()?;
        if !classes.with(Vec::is_empty) {
            return None;
        }
        let tag = nested_tag(&n)?;
        let at = ed.selected_target()?;
        let cls = ed
            .doc
            .with(|d| revel_edit::address::class_ancestor(d.as_ref()?, &at))?;
        Some((format!(".{cls} {tag}"), cls, tag))
    });
    // Classe par défaut : la combinaison (gardée tant qu'elle reste proposée). Sans classe : le
    // corps de page se règle pour toutes les pages ; un autre élément reçoit une classe à la
    // première valeur réglée (comme Webflow), sauf choix « toutes les balises ».
    Effect::new(move |_| {
        let c = candidates(&classes.get());
        let tag = tag_sel.get();
        let nested = nested_sel.get();
        let cur = selector.get_untracked();
        // Balises dans une classe : celle de l'élément, ou choisie dans « Contenu » d'un
        // élément à classe.
        if nested.as_ref().is_some_and(|(s, _, _)| *s == cur)
            || classes
                .get_untracked()
                .iter()
                .any(|cl| nested_of(&cur).is_some_and(|(p, _)| p == cl))
        {
            return;
        }
        if c.contains(&cur) || (cur.is_empty() && c.is_empty()) {
            if cur.is_empty() && tag.is_some_and(|(t, _)| t == "body") {
                selector.set("body".into());
            }
            return;
        }
        if tag.is_some_and(|(t, _)| t == cur) {
            return;
        }
        // Plusieurs classes : leur combinaison, comme Webflow (la classe seule se choisit dans
        // les pastilles).
        selector.set(match (c.last(), tag) {
            (Some(all), _) => all.clone(),
            (None, Some(("body", _))) => "body".into(),
            _ => String::new(),
        });
    });
    // Nombre d'éléments de la page qui portent la classe (demandé au canevas).
    Effect::new(move |_| {
        let sel = selector.get();
        let _ = ed.load.get();
        // Redemandé à chaque modification, puis une fois le canevas redessiné : juste après
        // l'ajout d'une classe, aucun élément ne la porte encore (audit P13, « 0 élément »).
        ed.doc.track();
        if ed
            .count
            .with_untracked(|c| c.as_ref().is_none_or(|(s, _)| *s != sel))
        {
            ed.count.set(None);
        }
        if !sel.is_empty() {
            ed.post(serde_json::json!({ "type": "count", "selector": sel }));
            let later = sel.clone();
            set_timeout(
                move || {
                    // Éditeur fermé entre-temps : rien à demander.
                    if ed.doc.try_with_untracked(|_| ()).is_some() {
                        ed.post(serde_json::json!({ "type": "count", "selector": later }));
                    }
                },
                std::time::Duration::from_millis(450),
            );
        }
    });
    // Nom court du point de rupture (« Ordinateur », « ≤ 900 px »), le nom complet en info-bulle.
    let bp_label = move || {
        let id = ed.breakpoint.get();
        ed.doc.with(|d| {
            let b = d.as_ref()?.breakpoints.iter().find(|b| b.id == id)?.clone();
            Some(match (b.max_width, b.min_width) {
                (Some(w), _) => format!("≤ {w} px"),
                (_, Some(w)) => format!("≥ {w} px"),
                _ => ui.tx("editor-bp-desktop-short", &[]),
            })
        })
    };
    let bp_full = move || {
        let id = ed.breakpoint.get();
        ed.doc.with(|d| {
            let b = d.as_ref()?.breakpoints.iter().find(|b| b.id == id)?.clone();
            Some(bp_name(ui, &b))
        })
    };

    // Ce qui est affiché : rien de sélectionné (0), pas un élément (1), pas de feuille de style (2),
    // panneau (3). Le panneau reste en place d'un élément à l'autre (sections ouvertes gardées).
    let kind = Memo::new(move |_| match node.get() {
        None => 0u8,
        Some(n) if !matches!(n, Node::Element { .. } | Node::Image(_) | Node::Use { .. }) => 1,
        Some(_) => 3,
    });

    // Menus : fermés par un clic ailleurs ou par Échap.
    let on_down = window_event_listener(ev::pointerdown, move |e: web_sys::PointerEvent| {
        if sx.menu.get_untracked().is_none() {
            return;
        }
        let inside = e
            .target()
            .and_then(|t| t.dyn_into::<web_sys::Element>().ok())
            .and_then(|el| el.closest(".pop, .pop-trigger").ok().flatten())
            .is_some();
        if !inside {
            sx.menu.set(None);
        }
    });
    let on_key = window_event_listener(ev::keydown, move |e: web_sys::KeyboardEvent| {
        if e.key() == "Escape" && sx.menu.get_untracked().is_some() {
            sx.menu.set(None);
        }
    });
    let on_blur = window_event_listener(ev::blur, move |_| sx.menu.set(None));
    on_cleanup(move || {
        on_down.remove();
        on_key.remove();
        on_blur.remove();
        sx.clear_preview();
    });

    // Ajout d'une classe à l'élément.
    let add_class = move |name: String| {
        let name = name.trim().trim_start_matches('.').to_string();
        if name.is_empty() || name.contains(char::is_whitespace) {
            return;
        }
        let (Some(at), Some(n)) = (ed.selected_target(), node.get_untracked()) else {
            return;
        };
        let mut list = classes.get_untracked();
        if !list.contains(&name) {
            list.push(name.clone());
        }
        // Classe ajoutée à côté d'autres : la combinaison est réglée (classe combinée de
        // Webflow), pour ne pas modifier tous les éléments qui portent la nouvelle classe seule.
        selector.set(
            candidates(&list)
                .pop()
                .unwrap_or_else(|| format!(".{name}")),
        );
        if let Some(cmd) = class_command(at, &n, &list) {
            ed.apply(ui, cmd, false);
        }
    };

    // Retrait d'une classe de l'élément.
    let remove_class = move |name: String| {
        let (Some(at), Some(n)) = (ed.selected_target(), node.get_untracked()) else {
            return;
        };
        let list: Vec<String> = classes
            .get_untracked()
            .into_iter()
            .filter(|c| *c != name)
            .collect();
        if let Some(cmd) = class_command(at, &n, &list) {
            ed.apply(ui, cmd, false);
        }
    };

    // Barre du calque, tout en haut : nom et bouton Masquer (élément, image, composant).
    let layer_bar = move || {
        let n = node.get()?;
        if !revel_edit::layer::supported(&n) {
            return None;
        }
        let at = ed.selected_target()?;
        // Même nom que dans les calques : nom du calque, sinon classe lisible ou nature (D-124).
        let name = revel_model::layer_name(&n)
            .map(str::to_string)
            .or_else(|| crate::names::prev_next_name(ui, &n))
            .or_else(|| match &n {
                Node::Element { tag, attrs, .. } => Some(crate::names::element_name(
                    ui,
                    tag,
                    &crate::names::with_base(classes_of(&n).join(" "), attrs),
                )),
                Node::Use { component, .. } => ed.doc.with_untracked(|d| {
                    d.as_ref()?
                        .component(component)
                        .map(crate::names::component_name)
                }),
                // Image optimisée : nommée par ses classes, comme une image écrite (D-223).
                Node::Image(_) => Some(crate::names::element_name(
                    ui,
                    "img",
                    &classes_of(&n).join(" "),
                )),
                _ => None,
            })
            .or_else(|| ed.selected.with(|s| s.as_ref().map(|s| s.label.clone())))
            .unwrap_or_default();
        let hidden = revel_model::is_hidden(&n);
        let at = StoredValue::new(at);
        let is_use_node = matches!(n, Node::Use { .. });
        let comp_name = match &n {
            Node::Use { component, .. } => ed
                .doc
                .with_untracked(|d| {
                    d.as_ref()?
                        .component(component)
                        .map(crate::names::component_name)
                })
                .unwrap_or_default(),
            _ => String::new(),
        };
        Some(view! {
            <div class="style-layerbar" class:is-hidden=hidden>
                <span class="style-layerbar-name" title=name.clone()>{name.clone()}</span>
                // Sans classes (D-207) : état du calque (survol, appui, page actuelle…) à droite de
                // son nom ; avec les classes, il reste à côté de la classe réglée.
                {(!is_use_node).then(|| view! {
                    <Show when=move || !ui.settings.with(|s| s.classes)><StateMenu sx/></Show>
                })}
                // Utilisation d'un composant (D-181) : composant, « Modifier » et « Détacher » à
                // droite du nom.
                {is_use_node.then(|| view! {
                    <span class="instance-actions">
                        <button class="icon-btn icon-btn--small instance-head" data-action="component-show"
                            title=format!("{} : {}", ui.tx("component-of", &[]), comp_name.clone()) aria-label=ui.t("component-of")
                            on:click=move |_| crate::components::open_component(ed, &at.get_value())>
                            <span class="instance-icon">{icons::component()}</span></button>
                        <button class="icon-btn icon-btn--small" data-action="component-edit"
                            title=ui.t("component-edit") aria-label=ui.t("component-edit")
                            on:click=move |_| crate::components::open_component(ed, &at.get_value())>{icons::edit()}</button>
                        <button class="icon-btn icon-btn--small" data-action="component-detach"
                            title=format!("{} — {}", ui.tx("component-detach", &[]), ui.tx("component-detach-help", &[])) aria-label=ui.t("component-detach")
                            on:click=move |_| crate::components::detach(ui, ed, at.get_value())>{icons::unlink()}</button>
                    </span>
                })}
                <button class="icon-btn icon-btn--small style-hide" class:is-on=hidden
                    aria-pressed=hidden.to_string()
                    title=move || format!("{} ({})", ui.tx(if hidden { "style-show" } else { "style-hide" }, &[]), ui.tx("key-hide", &[]))
                    aria-label=ui.t(if hidden { "style-show" } else { "style-hide" })
                    on:click=move |_| crate::layers::toggle_hidden(ui, ed, at.get_value())>
                    {if hidden { icons::eye_off() } else { icons::eye() }}
                </button>
            </div>
        })
    };

    // Éléments réglés ensemble (D-217) : pastille tant qu'un d'eux est choisi ; quitter la
    // sélection la retire.
    Effect::new(move |_| {
        let id = ed.selected.with(|s| s.as_ref().map(|s| s.id.clone()));
        if ed.group.with_untracked(|g| {
            g.as_ref()
                .is_some_and(|(_, ids)| id.as_ref().is_none_or(|i| !ids.contains(i)))
        }) {
            ed.group.set(None);
        }
    });
    // Lettres choisies dans le texte en cours de modification (D-233) : seule la section Texte
    // reste, ses réglages posés sur elles.
    let sel_mode = Memo::new(move |_| sx.sel_mode());
    let sel_row = move || {
        sel_mode.get().then(|| {
            let text = ed
                .text_sel
                .with(|t| t.as_ref().map(|t| t.text.clone()))
                .unwrap_or_default();
            let short: String = if text.chars().count() > 24 {
                format!("{}…", text.chars().take(24).collect::<String>())
            } else {
                text
            };
            view! {
                <div class="sel-scope" role="status" title=ui.t("text-sel-help")>
                    <span class="sel-scope-icon">{icons::text_select()}</span>
                    <span class="sel-scope-name">{ui.t("text-sel")}</span>
                    <span class="sel-scope-text">{format!("“{short}”")}</span>
                    <button class="icon-btn icon-btn--small sel-scope-x" data-action="text-sel-leave"
                        title=ui.t("text-sel-leave") aria-label=ui.t("text-sel-leave")
                        on:click=move |_| ed.post(serde_json::json!({ "type": "edit-end", "commit": true }))>{icons::close()}</button>
                </div>
            }
        })
    };
    let group_chip = move || {
        ed.group.get().map(|(class, ids)| {
            let n = ids.len();
            view! {
                <div class="group-chip" title=ui.t("ticker-all-items-help")>
                    <span>{ui.tx("ticker-all-items", &[("n", n.to_string())])}</span>
                    <button class="icon-btn icon-btn--small" aria-label=ui.t("ticker-all-items-off") title=ui.t("ticker-all-items-off")
                        on:click=move |_| { ed.group.set(None); let _ = class.clone(); }>{icons::close()}</button>
                </div>
            }
        })
    };
    view! {
        <div class="styles" class:is-selection=move || sel_mode.get()>
            {layer_bar}
            {sel_row}
            {group_chip}
            // Contenu de l'élément (lien, image, composant, condition, liste) en tête, avec ses
            // textes (ceux d'une utilisation de composant après son nom) ; ses paramètres avancés
            // en bas (onglet Réglages fondu dans Styles).
            // (Élément ou image : sous les classes, qui restent tout en haut.)
            {move || (kind.get() != 3).then(|| if is_use.get() {
                view! { <crate::inspector::ContentSettings/><crate::textfield::SelectedTexts/><crate::textfield::CmsFields/> }.into_any()
            } else {
                view! { <crate::textfield::SelectedTexts/><crate::textfield::CmsFields/><crate::inspector::ContentSettings/> }.into_any()
            })}
            {move || match kind.get() {
                0 => view! { <div class="inspector-empty">{icons::empty_tip(ui.tx("editor-no-selection", &[]), ui.tx("inspector-none", &[]))}</div> }.into_any(),
                1 => ().into_any(),
                _ => view! {
                    <Show when=move || !sel_mode.get()>
                    <div class="style-target">
                        // Classes de l'élément (pastilles, comme le champ de sélecteur de Webflow) :
                        // clic = classe réglée ; × = retirée de l'élément ; champ = nouvelle classe.
                        <span class="label style-target-label" title=ui.t("styles-classes-help")>{ui.t("inspector-classes")}</span>
                        <div class="selector-box" role="listbox" aria-label=ui.t("styles-selector")>
                            {move || {
                                let list = classes.get();
                                let mut chips: Vec<(String, String, Option<String>)> = list.iter()
                                    .map(|c| (format!(".{c}"), c.clone(), Some(c.clone()))).collect();
                                if list.len() > 1 {
                                    chips.push((candidates(&list).pop().unwrap_or_default(), list.join(" + "), None));
                                }
                                chips.into_iter().map(|(sel, label, class)| {
                                    let s2 = sel.clone();
                                    let s3 = sel.clone();
                                    let combo = class.is_none();
                                    let title = if combo { ui.tx("styles-combo", &[]) } else { ui.tx("styles-class-title", &[("name", sel.clone())]) };
                                    let rename_name = class.clone();
                                    view! {
                                        <span class="sel-chip" class:is-on=move || selector.get() == s2 class:is-combo=combo
                                            role="option" aria-selected=move || (selector.get() == s3).to_string()
                                            title=title>
                                            // Double-clic : renommer la classe partout (D-113).
                                            <button class="sel-chip-name" on:click=move |_| selector.set(sel.clone())
                                                on:dblclick=move |_| if let Some(c) = rename_name.clone() { crate::classes::rename(ui, ed, c) }>{label}</button>
                                            {class.map(|c| view! {
                                                <button class="sel-chip-x" title=ui.t("styles-class-remove") aria-label=ui.t("styles-class-remove")
                                                    on:click=move |_| remove_class(c.clone())>{icons::close()}</button>
                                            })}
                                        </span>
                                    }
                                }).collect_view()
                            }}
                            // Toutes les balises de ce type, ou balises dans la classe d'un ancêtre
                            // (élément sans classe) : pastille seulement une fois choisies dans « + ».
                            {move || {
                                let cur = selector.get();
                                let tag = tag_sel.get().filter(|(t, _)| *t == cur && *t != "body").map(|(t, key)| (t.to_string(), ui.tx(key, &[])));
                                let nested = nested_sel.get().filter(|(sel, _, _)| *sel == cur).map(|(sel, cls, tag)| (sel, ui.tx("styles-nested", &[("tag", ui.now(tag_label_key(tag), &[])), ("parent", format!(".{cls}"))])));
                                tag.or(nested).map(|(_, label)| view! {
                                    <span class="sel-chip is-tag is-on" role="option" aria-selected="true" title=ui.t("styles-tag-help")>
                                        <span class="sel-chip-name">{icons::tag()}{label}</span>
                                        <button class="sel-chip-x" title=ui.t("styles-nested-leave") aria-label=ui.t("styles-nested-leave")
                                            on:click=move |_| selector.set(String::new())>{icons::close()}</button>
                                    </span>
                                })
                            }}
                            // Élément à classe : balises qu'il contient (texte riche, mots mis en
                            // valeur), réglées dans sa classe ; choisies dans « + ».
                            {move || {
                                let list = classes.get();
                                let cur = selector.get();
                                let (p, t) = nested_of(&cur).filter(|(p, _)| list.iter().any(|c| c == p)).map(|(p, t)| (p.to_string(), t.to_string()))?;
                                Some(view! {
                                    <span class="sel-chip is-tag is-nested is-on" title=ui.t("styles-nested-help")>
                                        <span class="sel-chip-name">{icons::tag()}{ui.tx("styles-nested", &[("tag", ui.now(tag_label_key(&t), &[])), ("parent", format!(".{p}"))])}</span>
                                        <button class="sel-chip-x" title=ui.t("styles-nested-leave") aria-label=ui.t("styles-nested-leave")
                                            on:click=move |_| selector.set(format!(".{p}"))>{icons::close()}</button>
                                    </span>
                                })
                            }}
                            <ClassAdd add=Callback::new(add_class) has_classes=Signal::derive(move || !classes.get().is_empty())
                                extras=Signal::derive(move || {
                                    let list = classes.get();
                                    let mut v: Vec<(String, String)> = Vec::new();
                                    if let Some((t, key)) = tag_sel.get().filter(|(t, _)| *t != "body") {
                                        v.push((t.to_string(), ui.tx(key, &[])));
                                    }
                                    if let Some((sel, cls, tag)) = nested_sel.get() {
                                        v.push((sel, ui.tx("styles-nested", &[("tag", ui.now(tag_label_key(tag), &[])), ("parent", format!(".{cls}"))])));
                                    }
                                    if let Some(first) = list.first() {
                                        for t in revel_edit::styleaudit::NESTED_TAGS {
                                            v.push((format!(".{first} {t}"), ui.tx("styles-nested", &[("tag", ui.now(tag_label_key(t), &[])), ("parent", format!(".{first}"))])));
                                        }
                                    }
                                    v
                                })
                                choose_sel=Callback::new(move |sel: String| selector.set(sel))/>
                        </div>
                        <div class="target-meta">
                            // Menu d'état : seulement avec les classes activées (D-181).
                            <Show when=move || ui.settings.with(|s| s.classes)><StateMenu sx/></Show>
                            <span class="target-where muted" title=move || format!("{} — {}", sx.full_selector(), bp_full().unwrap_or_default())>
                                {move || bp_label().unwrap_or_default()}
                                <span class="target-count">{move || ed.count.get().filter(|(s, _)| *s == selector.get()).map(|(_, n)| format!(" · {}", ui.tx("styles-count", &[("count", n.to_string())])))}</span>
                            </span>
                            // Variante du composant ouvert : styles écrits pour elle.
                            {move || sx.scope.get().map(|(_, _, _, name)| view! {
                                <span class="chip chip--variant" title=ui.tx("variant-scope", &[("name", name.clone())])>{icons::component()}{name.clone()}</span>
                            })}
                            {move || (sx.rule.get().is_none() && !selector.get().is_empty()).then(|| view! {
                                <span class="chip chip--new" title=ui.t("styles-new-rule")>{ui.t("styles-new")}</span>
                            })}
                        </div>
                    </div>
                    </Show>
                    <crate::textfield::SelectedTexts/>
                    <Show when=move || !sel_mode.get()>
                        <crate::textfield::CmsFields/>
                        <crate::inspector::ContentSettings/>
                        // Sans classe ni balise choisie : la première valeur crée la classe.
                        <PartContent sx/>
                        // Image ou vidéo : comportement au clic (D-222).
                        <crate::mediaclick::ClickSection/>
                        <LayoutSection sx/>
                        <ChildSection sx/>
                        <SpacingSection sx/>
                        <SizeSection sx/>
                        <PositionSection sx/>
                    </Show>
                    // Médias (image, vidéo, cadre) : pas de texte à régler.
                    <Show when=move || !ed.selected.with(|s| s.as_ref().is_some_and(|s| matches!(s.tag.to_ascii_lowercase().as_str(), "img" | "video" | "audio" | "iframe" | "hr" | "picture" | "canvas")))>
                        <TextSection sx/>
                    </Show>
                    <Show when=move || sel_mode.get()>
                        <div class="sel-actions">
                            <button class="btn btn--small" data-action="text-clear-format"
                                title=ui.t("text-clear-format-help")
                                on:click=move |_| ed.post(serde_json::json!({ "type": "format-clear", "focus": true }))>
                                {icons::clear_format()}<span>{ui.t("text-clear-format")}</span>
                            </button>
                            <button class="btn btn--small" data-action="text-make-style"
                                title=ui.t("textstyle-new")
                                on:click=move |_| textstyle::style_from_selection(ui, ed)>
                                {icons::plus()}<span>{ui.t("text-make-style")}</span>
                            </button>
                        </div>
                    </Show>
                    <Show when=move || !sel_mode.get()>
                        <BackgroundSection sx/>
                        <BorderSection sx/>
                        <EffectsSection sx/>
                        // Sans les classes (D-207, audit § 3) : pas de code CSS écrit à la main.
                        <Show when=move || ui.settings.with(|s| s.classes)><CodeSection sx/></Show>
                        <crate::inspector::AdvancedSettings/>
                    </Show>
                }.into_any(),
            }}
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Balises et états du panneau : ceux que le relevé des styles reconnaît (D-151).
    #[test]
    fn panneau_et_releve_des_styles() {
        let tags: Vec<&str> = TAGS.iter().map(|(t, _)| *t).collect();
        assert_eq!(tags, revel_edit::styleaudit::TAG_SELECTORS);
        for (st, _) in STATES.iter().filter(|(s, _)| !s.is_empty()) {
            let ok = match st.strip_prefix('^') {
                Some(outer) => revel_edit::styleaudit::OUTER_STATES.contains(&outer),
                None => st.starts_with('.') || revel_edit::styleaudit::STATE_SUFFIXES.contains(st),
            };
            assert!(ok, "{st}");
        }
    }

    /// Nom repris quand il n'est porté par aucun élément ni réglé ; numéroté sinon (D-159).
    #[test]
    fn classe_creee_sans_double() {
        let img = Node::Image(revel_model::ImageNode::default());
        let mut site = revel_model::Site::new("Essai", "fr");
        let rule = |site: &mut revel_model::Site, sel: &str, decls: Vec<revel_model::Decl>| {
            site.stylesheet
                .get_or_insert_with(Default::default)
                .items
                .push(revel_model::StyleItem::Rule(revel_model::StyleRule {
                    selector: sel.into(),
                    media: None,
                    decls,
                    ..Default::default()
                }));
        };
        rule(&mut site, ".image", vec![]);
        assert_eq!(new_class(&site, &img), "image");
        rule(
            &mut site,
            ".image",
            vec![revel_model::Decl {
                prop: "width".into(),
                value: "10px".into(),
                important: false,
            }],
        );
        assert_eq!(new_class(&site, &img), "image-2");
        let grid = Node::Element {
            id: None,
            tag: "div".into(),
            attrs: vec![revel_model::Attr {
                name: revel_model::BASE_ATTR.into(),
                value: Some("grid".into()),
                when: None,
            }],
            children: vec![],
        };
        assert_eq!(new_class(&site, &grid), "grid");
    }

    #[test]
    fn classe_d_une_image_ecrite_en_expression() {
        let img = Node::Image(revel_model::ImageNode {
            id: Some("i".into()),
            src: "\"/media/a.jpg\"".into(),
            class: Some("\"carte__image grande\"".into()),
            ..Default::default()
        });
        assert_eq!(classes_of(&img), vec!["carte__image", "grande"]);
        let at = revel_edit::Target {
            owner: revel_edit::Owner::Page("p".into()),
            node: "i".into(),
        };
        // Même commande que pour un élément ; l'édition la mène au raccourci (D-223).
        let Some(Command::SetAttr { name, value, .. }) =
            class_command(at, &img, &["hero__img".to_string()])
        else {
            panic!("commande attendue");
        };
        assert_eq!(
            (name.as_str(), value.as_deref()),
            ("class", Some("hero__img"))
        );
        // Classe calculée : pas de pastille.
        let dynamic = Node::Image(revel_model::ImageNode {
            class: Some("cls".into()),
            ..Default::default()
        });
        assert!(classes_of(&dynamic).is_empty());
    }
}
