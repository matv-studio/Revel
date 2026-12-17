//! Réglages de l'élément sélectionné (étape 2.5), dans l'onglet Styles : en tête, son contenu
//! (lien, image, composant, condition, liste) ; en bas, rubrique « Paramètres avancés » (balise,
//! identifiant, attributs). Chaque changement validé (sortie du champ, Entrée) est une commande
//! d'édition.

use crate::editor::Ed;
use crate::{Ui, icons};
use leptos::prelude::*;
use revel_edit::{Command, Target};
use revel_model::{Attr, ImageNode, Node};
use revel_protocol::MediaKind;

/// Chaîne littérale d'une expression (`"/media/a.jpg"` -> `/media/a.jpg`) ; `None` si c'est une
/// vraie expression (variable, filtre…).
pub fn literal(expr: &str) -> Option<String> {
    let e = expr.trim();
    let q = e.chars().next()?;
    if (q != '"' && q != '\'') || e.len() < 2 || !e.ends_with(q) {
        return None;
    }
    let inner = &e[1..e.len() - 1];
    let mut out = String::new();
    let mut chars = inner.chars();
    while let Some(c) = chars.next() {
        match c {
            '\\' => out.push(chars.next()?),
            c if c == q => return None,
            c => out.push(c),
        }
    }
    Some(out)
}

/// Expression littérale d'un texte.
pub fn quote(text: &str) -> String {
    format!("\"{}\"", text.replace('\\', "\\\\").replace('"', "\\\""))
}

const TAGS: &[&str] = &[
    "div",
    "section",
    "article",
    "aside",
    "header",
    "footer",
    "main",
    "nav",
    "h1",
    "h2",
    "h3",
    "h4",
    "h5",
    "h6",
    "p",
    "span",
    "a",
    "ul",
    "ol",
    "li",
    "figure",
    "figcaption",
    "blockquote",
    "strong",
    "em",
    "button",
];

/// Titre `h1`…`h6`.
fn is_heading(t: &str) -> bool {
    matches!(t, "h1" | "h2" | "h3" | "h4" | "h5" | "h6")
}

fn attr<'a>(attrs: &'a [Attr], name: &str) -> Option<&'a Attr> {
    attrs.iter().find(|a| a.name == name)
}

/// Champ texte validé à la sortie ou par Entrée.
#[component]
pub(crate) fn Field(
    #[prop(into)] label: Signal<String>,
    #[prop(into)] value: Signal<String>,
    on_commit: impl Fn(String) + Send + Sync + Clone + 'static,
    #[prop(optional)] mono: bool,
    #[prop(optional, into)] placeholder: MaybeProp<String>,
    /// Boutons à droite du champ (choisir un média…).
    #[prop(optional)]
    children: Option<Children>,
) -> impl IntoView {
    // Valeur validée une seule fois (Entrée puis sortie du champ : une seule modification).
    let last = StoredValue::new(None::<String>);
    let commit = move |v: String| {
        if v == value.get_untracked() || last.with_value(|l| l.as_deref() == Some(v.as_str())) {
            return;
        }
        last.set_value(Some(v.clone()));
        on_commit(v);
    };
    let c2 = commit.clone();
    let input = view! {
        <input class="input" class:input--mono=mono prop:value=value placeholder=placeholder
            on:change=move |e| c2(event_target_value(&e))
            on:keydown=move |e: leptos::ev::KeyboardEvent| {
                if e.key() == "Enter" {
                    commit(event_target_value(&e));
                }
            }/>
    };
    match children {
        None => view! {
            <label class="field">
                {move || label.with(|l| (!l.is_empty()).then(|| view! { <span class="label">{l.clone()}</span> }))}
                {input}
            </label>
        }
        .into_any(),
        Some(extra) => view! {
            <div class="field">
                <span class="label">{label}</span>
                <span class="field-line">{input}{extra()}</span>
            </div>
        }
        .into_any(),
    }
}

/// Nœud sélectionné et son adresse.
fn current(ed: Ed) -> Memo<Option<(Target, Node)>> {
    Memo::new(move |_| {
        let target = ed.selected_target()?;
        let node = ed.doc.with(|d| {
            revel_edit::address::node(d.as_ref()?, &target)
                .ok()
                .cloned()
        })?;
        Some((target, node))
    })
}

/// Contenu de l'élément sélectionné, en tête de l'onglet Styles : lien, image ou média, utilisation
/// de composant (propriétés, variante), condition, liste, réglages propres à un bloc ; dans un
/// composant ouvert, ses propriétés et les liaisons de l'élément.
#[component]
pub fn ContentSettings() -> impl IntoView {
    let ui = expect_context::<Ui>();
    let ed = expect_context::<Ed>();
    let current = current(ed);
    let apply = move |cmd: Command| ed.apply(ui, cmd, false);
    let in_component = move || {
        current.get().and_then(|(at, node)| {
            let h = crate::components::Holder::of(&at)?;
            let bind = (!matches!(node, Node::Use { .. }))
                .then(|| crate::components::bindings(ui, ed, h.clone(), at.clone()));
            // Propriétés du composant ouvert ; celles d'un gabarit se règlent avec la page.
            // Liste complète : seulement sur l'élément qui contient tout le composant (sa racine).
            // Sur un sous-élément, seule sa propre liaison est montrée (retour du 24/11/2026 :
            // tout afficher partout perd l'utilisateur).
            let root = match &h {
                crate::components::Holder::Component(id) => ed.doc.with_untracked(|d| {
                    d.as_ref().and_then(|d| d.component(id)).is_some_and(|c| {
                        c.body
                            .iter()
                            .any(|n| revel_model::ids::node_id(n) == Some(at.node.as_str()))
                    })
                }),
                _ => false,
            };
            let section = root.then(|| crate::components::props_section(ui, ed, h));
            Some(view! {
                {bind}
                {section}
            })
        })
    };
    view! {
        <div class="content-settings">
            // Média (vidéo, son, image écrite) : sa source d'abord, ses réglages ensuite (D-124).
            {move || current.get().filter(|(_, n)| !is_media(n)).and_then(|(at, node)| crate::blocks::extra_settings(ui, ed, at, node))}
            {move || current.get().map(|(at, node)| match node {
                Node::Element { tag, attrs, children, .. } => {
                    let anchors = has_section_links(&children);
                    element_content(ui, ed, apply, at, tag, attrs, anchors).into_any()
                }
                Node::Image(img) => image(ui, ed, apply, at, img).into_any(),
                Node::If { id, cond, otherwise, .. } => {
                    // Affichage selon une condition (D-179) : réglée par des menus (champ, test,
                    // valeur) ; le code reste dans un volet replié pour les cas écrits à la main.
                    let readable = crate::blocks::readable_condition(ui, ed, at.clone(), cond.clone());
                    // Condition lue par les menus : pas de code (maquette F, D-182) ; écrite autrement,
                    // le volet « Code » reste pour la modifier.
                    let code = !(readable.is_some() && revel_edit::visibility::read(&cond).is_some());
                    let has_else = !otherwise.is_empty();
                    let show = id.map(|id| condition_preview(ui, ed, id, has_else));
                    view! {
                        <div class="stack cond-tool">
                            <p class="tool-head" title=ui.t("cond-tool-help")>
                                <span class="tool-icon">{crate::icons::branch()}</span>
                                <span>{ui.t("cond-tool")}</span>
                            </p>
                            {readable}
                            {show}
                            {code.then(|| view! {
                                <details class="cond-code">
                                    <summary title=ui.t("cond-code-help")>{ui.t("cond-code")}</summary>
                                    <Field label=ui.t("inspector-condition") value=cond mono=true
                                        on_commit=move |v| apply(Command::SetLogic { at: at.clone(), cond: Some(v), expr: None, item: None })/>
                                </details>
                            })}
                        </div>
                    }.into_any()
                }
                // Liste de collection lisible : réglée par ses menus (« Liste de collection »), sans
                // expression montrée (D-182).
                Node::Each { expr, .. } if revel_edit::collection::Query::parse(&expr).is_some() => ().into_any(),
                // Liste d'un menu du site : réglée par « Liens du menu », sans expression (D-210).
                Node::Each { expr, .. } if revel_edit::siteinfo::menu_of(&expr).is_some() && !ui.settings.with_untracked(|s| s.classes) => ().into_any(),
                Node::Each { expr, item, .. } => {
                    let (a1, a2) = (at.clone(), at.clone());
                    // Contenu désigné par une propriété du composant (D-245) : réglé par « Source ».
                    let by_prop = matches!(revel_edit::collection::FieldList::parse(&expr),
                        Some(revel_edit::collection::FieldList::Refs { field, collection })
                            if ed.doc.with_untracked(|d| match &at.owner {
                                revel_edit::Owner::Component(cid) => d.as_ref().and_then(|d| d.component(cid)).is_some_and(|c| {
                                    c.props.iter().any(|p| p.name == field && p.collection.as_deref() == Some(collection.as_str()))
                                }),
                                _ => false,
                            }));
                    view! {
                        <div class="stack">
                            {(!by_prop).then(|| view! { <Field label=ui.t("inspector-each-list") value=expr mono=true
                                on_commit=move |v| apply(Command::SetLogic { at: a1.clone(), cond: None, expr: Some(v), item: None })/> })}
                            <Field label=ui.t("inspector-each-item") value=item mono=true
                                on_commit=move |v| apply(Command::SetLogic { at: a2.clone(), cond: None, expr: None, item: Some(v) })/>
                        </div>
                    }.into_any()
                }
                Node::Use { component, args, .. } => crate::components::instance_settings(ui, ed, at, component, args),
                _ => ().into_any(),
            })}
            {move || current.get().filter(|(_, n)| is_media(n)).and_then(|(at, node)| crate::blocks::extra_settings(ui, ed, at, node))}
            {in_component}
        </div>
    }
}

/// Branche montrée dans le canevas (D-179) : selon la condition, « Si » ou « Sinon », pour
/// sélectionner et modifier les éléments d'une branche que la page n'affiche pas. Rien n'est
/// écrit dans le site.
fn condition_preview(ui: Ui, ed: Ed, id: String, has_else: bool) -> AnyView {
    let id = StoredValue::new(id);
    let cur = move || {
        ed.forced.with(|f| {
            f.iter()
                .find(|(x, _)| id.with_value(|i| x == i))
                .map(|(_, b)| *b)
        })
    };
    let set = move |v: Option<bool>| {
        ed.forced.update(|f| {
            f.retain(|(x, _)| id.with_value(|i| x != i));
            if let Some(b) = v {
                f.push((id.get_value(), b));
            }
        });
    };
    let opts: Vec<(Option<bool>, &'static str, &'static str)> = if has_else {
        vec![
            (None, "cond-show-auto", "cond-show-auto-help"),
            (Some(true), "cond-show-then", "cond-show-then-help"),
            (Some(false), "cond-show-else", "cond-show-else-help"),
        ]
    } else {
        vec![
            (None, "cond-show-auto", "cond-show-auto-help"),
            (Some(true), "cond-show-then", "cond-show-then-help"),
        ]
    };
    view! {
        <div class="style-row" data-row="cond-show">
            <span class="style-label" title=ui.t("cond-show-help")><span class="style-label-text">{ui.t("cond-show")}</span></span>
            <div class="style-control">
                <div class="segmented" role="radiogroup" aria-label=ui.t("cond-show")>
                    {opts.into_iter().map(|(v, label, help)| view! {
                        <button type="button" class="seg" role="radio" data-value=format!("{v:?}")
                            class:is-on=move || cur() == v
                            title=ui.t(help)
                            on:click=move |_| set(v)>{ui.t(label)}</button>
                    }).collect_view()}
                </div>
            </div>
        </div>
    }
    .into_any()
}

/// Paramètres avancés de l'élément (balise, identifiant, attributs), rubrique repliée en bas de
/// l'onglet Styles.
/// L'élément porte une classe selon le contenu (valeur d'un champ, ou condition).
fn has_content_classes(node: &Node) -> bool {
    if !matches!(node, Node::Element { .. } | Node::Image(_)) {
        return false;
    }
    crate::styles::class_text(node).as_deref().is_some_and(|v| {
        revel_edit::style::value_class(v).is_some()
            || revel_edit::style::cond_classes(v).is_some_and(|(_, c)| !c.is_empty())
    })
}

#[component]
pub fn AdvancedSettings() -> impl IntoView {
    let ui = expect_context::<Ui>();
    let ed = expect_context::<Ed>();
    let current = current(ed);
    let apply = move |cmd: Command| ed.apply(ui, cmd, false);
    view! {
        {move || current.get().and_then(|(at, node)| {
            // Classes selon le contenu (champ rempli, valeur d'un champ) : réglage avancé. Sans les
            // classes (audit § 3, D-210) : montré seulement si l'élément en a déjà.
            let shown = ui.settings.with_untracked(|s| s.classes) || has_content_classes(&node);
            let classes = shown.then(|| crate::blocks::content_classes(ui, ed, at.clone(), &node)).flatten().map(|c| view! {
                <div class="insp-group content-classes">
                    <p class="panel-title" title=ui.t("inspector-content-classes-help")>{ui.t("inspector-content-classes")}</p>
                    {c}
                </div>
            });
            match node {
                Node::Element { tag, attrs, .. } => {
                    let roles = crate::blocks::role_settings(ui, ed, &at, &tag, &attrs);
                    Some(view! {
                        <details class="style-section advanced-settings">
                            <summary><span>{ui.t("inspector-advanced")}</span></summary>
                            <div class="style-section-body">{element_advanced(ui, ed, apply, at, tag, attrs, false)}{roles}{classes}</div>
                        </details>
                    }.into_any())
                }
                // Image optimisée : mêmes réglages sur son `<img>` (D-223) ; ses classes sont
                // celles du raccourci, lues ici comme un attribut `class`.
                Node::Image(img) => {
                    let mut attrs: Vec<Attr> = img.attrs.iter().filter(|a| a.name != "class").cloned().collect();
                    if let Some(value) = revel_edit::canvas::image_class(&img) {
                        attrs.insert(0, Attr { name: "class".into(), value: Some(value), when: None });
                    }
                    Some(view! {
                        <details class="style-section advanced-settings">
                            <summary><span>{ui.t("inspector-advanced")}</span></summary>
                            <div class="style-section-body">{element_advanced(ui, ed, apply, at, "img".into(), attrs, true)}{classes}</div>
                        </details>
                    }.into_any())
                }
                _ => None,
            }
        })}
    }
}

/// Modifie ou retire un attribut (valeur vide : retiré).
fn setter(
    apply: impl Fn(Command) + Copy + Send + Sync + 'static,
    at: Target,
) -> impl Fn(&str, String) + Clone + Send + Sync + 'static {
    move |name: &str, v: String| {
        let at = at.clone();
        if v.trim().is_empty() {
            apply(Command::RemoveAttr {
                at,
                name: name.to_string(),
            });
        } else {
            apply(Command::SetAttr {
                at,
                name: name.to_string(),
                value: Some(v),
            });
        }
    }
}

/// Liens vers une section de la page (`#id`) parmi les descendants.
fn has_section_links(nodes: &[Node]) -> bool {
    nodes.iter().any(|n| match n {
        Node::Element {
            tag,
            attrs,
            children,
            ..
        } => {
            (tag == "a"
                && attr(attrs, "href")
                    .and_then(|a| a.value.as_deref())
                    .and_then(|h| h.split_once('#'))
                    .is_some_and(|(p, id)| matches!(p, "" | "./" | "/" | ".") && !id.is_empty()))
                || has_section_links(children)
        }
        Node::If {
            then, otherwise, ..
        } => has_section_links(then) || has_section_links(otherwise),
        Node::Each { children, .. } => has_section_links(children),
        _ => false,
    })
}

/// Contenu d'un élément : lien (adresse, nouvel onglet), source d'un média et texte alternatif.
fn element_content(
    ui: Ui,
    ed: Ed,
    apply: impl Fn(Command) + Copy + Send + Sync + 'static,
    at: Target,
    tag: String,
    attrs: Vec<Attr>,
    anchors: bool,
) -> impl IntoView {
    let set = setter(apply, at.clone());
    let lower = tag.to_ascii_lowercase();
    // Navigation vers les sections de la page : lien de la section affichée marqué « actif ».
    let spy = attr(&attrs, "data-revel-spy").is_some();
    let set_spy = set.clone();
    let is_link = lower == "a";
    let href = attr(&attrs, "href")
        .and_then(|a| a.value.clone())
        .unwrap_or_default();
    let blank = attr(&attrs, "target").and_then(|a| a.value.as_deref()) == Some("_blank");
    let blank_at = at.clone();
    let toggle_blank = move |on: bool| {
        let at = blank_at.clone();
        let cmd = if on {
            Command::Batch {
                commands: vec![
                    Command::SetAttr {
                        at: at.clone(),
                        name: "target".into(),
                        value: Some("_blank".into()),
                    },
                    Command::SetAttr {
                        at,
                        name: "rel".into(),
                        value: Some("noopener".into()),
                    },
                ],
            }
        } else {
            Command::RemoveAttr {
                at,
                name: "target".into(),
            }
        };
        apply(cmd);
    };
    let set_href = set.clone();
    // Lien marqué « page actuelle » aussi sur les pages dont l'adresse commence par la sienne.
    let section =
        attr(&attrs, "data-revel-current").and_then(|a| a.value.as_deref()) == Some("section");
    let set_section = set.clone();
    // Barre de progression : défilement suivi (colonne qui la contient ou page).
    let progress = attr(&attrs, "data-revel-progress").map(|a| {
        if a.value.as_deref() == Some("page") {
            "page"
        } else {
            "parent"
        }
    });
    let set_progress = set.clone();
    let media = matches!(lower.as_str(), "img" | "video" | "audio" | "source");
    // Média au survol : son adresse est celle de l'élément survolé (réglée plus haut).
    let hover_display = attr(&attrs, revel_edit::hover::DISPLAY).is_some();
    let is_img = lower == "img";
    let src = attr(&attrs, "src")
        .and_then(|a| a.value.clone())
        .unwrap_or_default();
    let dynamic_src = src.contains("{{") || src.contains("{%");
    let in_picture = is_img && in_written_picture(ed, &at);
    let alt = attr(&attrs, "alt")
        .and_then(|a| a.value.clone())
        .unwrap_or_default();
    let alt_empty = alt.trim().is_empty();
    let crop_at = at.clone();
    let crop_now = attr(&attrs, revel_model::CROP_ATTR)
        .and_then(|a| a.value.as_deref())
        .and_then(revel_model::Crop::parse);
    let (set_src, set_alt) = (set.clone(), set.clone());
    let at_pick = at.clone();
    let pick = move || {
        let at = at_pick.clone();
        crate::library::pick_media(ui, is_img, crate::library::media_shelf(ed), move |url| {
            let mut commands = vec![Command::SetAttr {
                at: at.clone(),
                name: "src".into(),
                value: Some(url.clone()),
            }];
            if is_img
                && alt_empty
                && let Some(a) = ed
                    .doc
                    .with_untracked(|d| d.as_ref().and_then(|d| d.library.alt.get(&url).cloned()))
            {
                commands.push(Command::SetAttr {
                    at: at.clone(),
                    name: "alt".into(),
                    value: Some(a),
                });
            }
            apply(if commands.len() == 1 {
                commands.remove(0)
            } else {
                Command::Batch { commands }
            });
        });
    };
    let key = if is_img {
        "picker-choose-image"
    } else {
        "picker-choose-media"
    };
    let level = (lower.len() == 2 && lower.starts_with('h'))
        .then(|| lower[1..].parse::<u8>().ok())
        .flatten()
        .filter(|l| (1..=6).contains(l));
    let level_at = at.clone();
    view! {
        // Niveau d'un titre (comme les boutons H1 à H6 de Webflow).
        {level.map(|cur| view! {
            <div class="stack insp-content">
                <div class="field">
                    <span class="label">{ui.t("inspector-heading-level")}</span>
                    <div class="seg seg--small" role="radiogroup" aria-label=ui.t("inspector-heading-level")>
                        {(1..=6u8).map(|l| {
                            let at = level_at.clone();
                            view! {
                                <button role="radio" class:is-on=l == cur aria-checked=(l == cur).to_string()
                                    on:click=move |_| if l != cur { apply(Command::SetTag { at: at.clone(), tag: format!("h{l}") }) }>
                                    <span>{format!("H{l}")}</span>
                                </button>
                            }
                        }).collect_view()}
                    </div>
                </div>
            </div>
        })}
        {progress.map(|cur| view! {
            <div class="stack insp-content">
                <div class="field">
                    <span class="label" title=ui.t("inspector-progress-help")>{ui.t("inspector-progress")}</span>
                    <div class="seg seg--small" role="radiogroup" aria-label=ui.t("inspector-progress")>
                        {[("parent", "inspector-progress-parent"), ("page", "inspector-progress-page")].into_iter().map(|(v, k)| {
                            let set = set_progress.clone();
                            view! {
                                <button role="radio" class:is-on=v == cur aria-checked=(v == cur).to_string()
                                    on:click=move |_| if v != cur { set("data-revel-progress", v.to_string()) }>
                                    <span>{ui.t(k)}</span>
                                </button>
                            }
                        }).collect_view()}
                    </div>
                </div>
            </div>
        })}
        {is_link.then(|| view! {
            <div class="stack insp-content">
                // Adresse reliée (contenu, information du site, menu) : réglée plus haut.
                // Contenu précédent ou suivant : réglé ici, comme une page.
                {(!href.contains("{{") || is_neighbor(&href)).then(|| view! {
                    <LinkTarget ed href=href.clone() on_commit=move |v: String| set_href("href", v)/>
                })}
                // Adresse reliée : en clair (donnée, page d'un contenu ou valeur calculée), la
                // valeur réelle dessous (D-229).
                {(href.contains("{{") && !is_neighbor(&href)).then(|| {
                    let at_h = at.clone();
                    let at_r = at.clone();
                    let whole = href.trim().strip_prefix("{{").and_then(|r| r.strip_suffix("}}"))
                        .map(|e| e.trim().to_string()).filter(|e| !e.contains("{{"));
                    let page = whole.as_deref().is_some_and(|e| e.ends_with(".url"));
                    view! {
                        <div class="field" data-role="bound-href">
                            <span class="label">{ui.t("inspector-href")}</span>
                            <div class="bound-line">
                                {move || match crate::boundval::bound_of(ed, &at_h, "href") {
                                    Some(b) => crate::boundval::pill(ed, &b.binding),
                                    None if page => crate::boundval::entry_page_pill(ui),
                                    None => crate::boundval::computed_pill(ui),
                                }}
                                {crate::boundval::resolved(ed, at_r, "href".into())}
                            </div>
                        </div>
                    }
                })}
                <label class="row-switch">
                    <span class="switch">
                        <input type="checkbox" id="insp-new-tab" prop:checked=blank on:change=move |e| toggle_blank(event_target_checked(&e))/>
                        <span class="switch-track"></span>
                    </span>
                    <span>{ui.t("inspector-new-tab")}</span>
                </label>
                <label class="row-switch" title=ui.t("inspector-current-section-help")>
                    <span class="switch">
                        <input type="checkbox" prop:checked=section on:change=move |e| {
                            set_section("data-revel-current", if event_target_checked(&e) { "section".into() } else { String::new() })
                        }/>
                        <span class="switch-track"></span>
                    </span>
                    <span>{ui.t("inspector-current-section")}</span>
                </label>
            </div>
        })}
        // Élément d'un composant : emplacement du contenu propre à chaque utilisation (D-118).
        // Seulement sur une boîte (pas un texte, une image) ou s'il est réglé (audit § 7, D-210).
        {(matches!(at.owner, revel_edit::Owner::Component(_))
            && (attr(&attrs, revel_model::SLOT_ATTR).is_some()
                || matches!(lower.as_str(), "div" | "section" | "article" | "aside" | "main" | "header" | "footer" | "nav" | "ul" | "ol" | "figure")))
        .then(|| {
            let slot = attr(&attrs, revel_model::SLOT_ATTR).is_some();
            let slot_at = at.clone();
            view! {
                <div class="stack insp-content">
                    <label class="row-switch" title=ui.t("inspector-slot-help")>
                        <span class="switch">
                            <input type="checkbox" id="insp-slot" prop:checked=slot on:change=move |e| {
                                let on = event_target_checked(&e);
                                let cmd = ed.doc.with_untracked(|d| revel_edit::make::set_slot(d.as_ref()?, &slot_at, on).ok());
                                if let Some(c) = cmd { apply(c) }
                            }/>
                            <span class="switch-track"></span>
                        </span>
                        <span>{ui.t("inspector-slot")}</span>
                    </label>
                </div>
            }
        })}
        {(anchors || spy).then(|| view! {
            <div class="stack insp-content">
                <label class="row-switch" title=ui.t("inspector-spy-help")>
                    <span class="switch">
                        <input type="checkbox" id="insp-spy" prop:checked=spy on:change=move |e| {
                            set_spy("data-revel-spy", if event_target_checked(&e) { "section".into() } else { String::new() })
                        }/>
                        <span class="switch-track"></span>
                    </span>
                    <span>{ui.t("inspector-spy")}</span>
                </label>
            </div>
        })}
        // Vidéo : rien ici, sa source est dans « Playback » (D-231).
        {(media && !hover_display && lower != "video").then(|| view! {
            <div class="stack insp-content">
                // Image du site : vignette, nom et dimensions (audit § 6, D-209) ; adresse écrite
                // par le menu. Vidéo, son, adresse reliée à un contenu : champ d'adresse.
                {if lower == "audio" && dynamic_src {
                    // Son relié à une donnée (D-231) : le fichier réel, en clair.
                    let (set_e, set_l) = (set_src.clone(), set_src.clone());
                    let expr = src.trim().strip_prefix("{{").and_then(|r| r.strip_suffix("}}"))
                        .map(|e| e.trim().to_string()).filter(|e| !e.contains("{{")).unwrap_or_else(|| src.clone());
                    crate::boundval::media(ui, ed, crate::boundval::Media {
                        at: crop_at.clone(), kind: MediaKind::Audio, attr: "src", label: "inspector-src-audio", help: None,
                    }, expr,
                        move |e: String| set_e("src", if e.contains("{{") || e.contains("{%") { e } else { format!("{{{{ {e} }}}}") }),
                        move |v: String| set_l("src", v), None, None)
                } else if is_img && !dynamic_src {
                    let set_src2 = set_src.clone();
                    let bind = crate::components::bind_button(ui, ed, &crop_at, crate::components::Bind::Src);
                    // Image d'un `<picture>` écrit : ses sources sont celles de l'auteur, publiée telle quelle.
                    let optim = (!in_picture).then(|| optim_button(ui, ed, apply, crop_at.clone(), &attrs, Some(src.clone()))).flatten();
                    image_tile(ui, ed, src.clone(), pick, move |v| set_src2("src", v), bind, optim).into_any()
                } else if is_img {
                    // Adresse reliée à une donnée (D-229) : le média réel du contenu affiché, en
                    // clair ; changé ici, écrit dans la donnée.
                    let (set_e, set_l) = (set_src.clone(), set_src.clone());
                    let whole = src.trim().strip_prefix("{{").and_then(|r| r.strip_suffix("}}"))
                        .map(|e| e.trim().to_string()).filter(|e| !e.contains("{{"));
                    let expr = whole.clone().unwrap_or_else(|| src.clone());
                    let bind = crate::components::bind_button(ui, ed, &crop_at, crate::components::Bind::Src);
                    let optim = (!in_picture).then(|| optim_button(ui, ed, apply, crop_at.clone(), &attrs, None)).flatten();
                    crate::boundval::image(ui, ed, crop_at.clone(), expr,
                        move |e: String| set_e("src", if e.contains("{{") || e.contains("{%") { e } else { format!("{{{{ {e} }}}}") }),
                        move |v: String| set_l("src", v), optim, bind)
                } else {
                    let set_src = set_src.clone();
                    view! {
                        <Field label=ui.t(match lower.as_str() { "video" => "inspector-src-video", "audio" => "inspector-src-audio", _ => "inspector-src" }) value=src.clone() mono=dynamic_src
                            on_commit=move |v| set_src("src", v)>
                            <button type="button" class="icon-btn icon-btn--small" title=ui.t(key) aria-label=ui.t(key)
                                disabled=dynamic_src on:click=move |_| pick()>{icons::image()}</button>
                        </Field>
                    }.into_any()
                }}
                {is_img.then(|| if alt.contains("{{") || alt.contains("{%") {
                    // Texte alternatif relié (13/12/2026) : valeur réelle, écrite là où elle est rangée.
                    let (set_e, set_l) = (set_alt.clone(), set_alt.clone());
                    crate::boundval::text(ui, ed, crop_at.clone(), "alt", ui.now("inspector-alt", &[]),
                        crate::boundval::whole_expr(&alt),
                        move |e: String| set_e("alt", crate::boundval::braced(e)),
                        move |v: String| set_l("alt", v))
                } else {
                    let set_alt = set_alt.clone();
                    view! {
                        <Field label=ui.t("inspector-alt") value=alt.clone() on_commit=move |v| set_alt("alt", v)/>
                    }.into_any()
                })}
                // Cadrage sans perte (D-180) : vignette (double-clic : recadrer), zoom, point.
                {is_img.then(|| crop_field(ui, ed, crop_at.clone(), src.clone(), crop_now))}
            </div>
        })}
    }
}

/// Image du site (audit § 6, D-209) : vignette (clic : remplacer depuis les médias), nom du fichier,
/// dimensions ; « Remplacer » ; menu : choisir dans les médias, écrire une adresse, montrer dans les
/// médias, retirer.
fn image_tile(
    ui: Ui,
    ed: Ed,
    src: String,
    pick: impl Fn() + Send + Sync + 'static,
    set: impl Fn(String) + Clone + Send + Sync + 'static,
    bind: Option<AnyView>,
    optim: Option<AnyView>,
) -> impl IntoView {
    media_tile(
        ui,
        ed,
        TileKind {
            kind: MediaKind::Image,
            label: "image-label",
            help: None,
        },
        src,
        pick,
        set,
        bind,
        optim,
    )
}

/// Genre d'une vignette de média dans un réglage : genre, libellé et son aide.
pub struct TileKind {
    pub kind: MediaKind,
    pub label: &'static str,
    pub help: Option<&'static str>,
}

/// Vignette d'un média (image, vidéo) dans un réglage, à la place d'un champ d'adresse (charte
/// § 6) : vignette (image tirée du film pour une vidéo), nom, dimensions (et durée), « Remplacer »
/// et menu (choisir, adresse, montrer dans les médias, retirer).
#[allow(clippy::too_many_arguments)]
pub fn media_tile(
    ui: Ui,
    ed: Ed,
    k: TileKind,
    src: String,
    pick: impl Fn() + Send + Sync + 'static,
    set: impl Fn(String) + Clone + Send + Sync + 'static,
    bind: Option<AnyView>,
    optim: Option<AnyView>,
) -> impl IntoView {
    use crate::boundval::by_kind;
    let TileKind { kind, label, help } = k;
    let pick = std::sync::Arc::new(pick);
    let (pick1, pick2, pick3) = (pick.clone(), pick.clone(), pick.clone());
    let src = src.trim().to_string();
    let empty = src.is_empty();
    let base = ed.base.get_untracked().unwrap_or_default();
    let url = (!empty).then(|| crate::library::thumb_src(&base, &src));
    let name = src
        .rsplit('/')
        .next()
        .map(|n| n.split(['?', '#']).next().unwrap_or(n).to_string())
        .filter(|n| !n.is_empty())
        .unwrap_or_else(|| ui.now(by_kind(kind, "image-none"), &[]));
    let size = RwSignal::new(None::<(u32, u32)>);
    let length = RwSignal::new(None::<f64>);
    let src2 = src.clone();
    let reveal = crate::assets::media_revealer();
    let menu = move |e: leptos::ev::MouseEvent| {
        use crate::ctxmenu::{CtxItem, open};
        let (set1, set2) = (set.clone(), set.clone());
        let cur = src2.clone();
        let cur2 = src2.clone();
        let reveal = reveal.clone();
        let p = pick1.clone();
        let items = vec![
            CtxItem::new(ui.now(crate::boundval::choose_key(kind), &[]), move || p()).icon(
                if kind == MediaKind::Video {
                    icons::video
                } else {
                    icons::image
                },
            ),
            CtxItem::new(ui.now("image-use-address", &[]), move || {
                let set = set1.clone();
                ui.ask.set(Some(crate::dialog::Ask::input(
                    ui.now("image-use-address", &[]),
                    ui.now(
                        if kind == MediaKind::Video {
                            "inspector-src-video"
                        } else {
                            "inspector-src"
                        },
                        &[],
                    ),
                    cur.clone(),
                    ui.now("image-use-address-ok", &[]),
                    move |v: String| set(v.trim().to_string()),
                )));
            })
            .icon(icons::link),
            CtxItem::new(ui.now("image-show-in-media", &[]), move || reveal(&cur2))
                .icon(icons::search)
                .disabled(empty || cur2_external(&src2)),
            CtxItem::new(ui.now(by_kind(kind, "image-remove"), &[]), move || {
                set2(String::new())
            })
            .icon(icons::trash)
            .disabled(empty)
            .danger()
            .sep(),
        ];
        open(ui, &e, items);
    };
    let menu2 = menu.clone();
    view! {
        <div class="field image-tile-field" data-role=if kind == MediaKind::Video { "media-tile" } else { "image-tile" }>
            // Éclair « optimisée » (D-226) sur la ligne du titre, à côté de la chaîne des
            // informations du site.
            <div class="image-tile-head">
                <span class="label" title=help.map(|h| ui.t(h))>{ui.t(label)}</span>
                {optim}
            </div>
            <div class="image-tile-row">
                <button type="button" class="image-tile" title=ui.t(by_kind(kind, "image-tile-help")) aria-label=ui.t(crate::boundval::choose_key(kind))
                    on:click=move |_| pick2() on:contextmenu=move |e| { e.prevent_default(); menu2(e) }>
                    {match (kind, url) {
                        // Vidéo : image tirée du film ; dimensions et durée lues dans le fichier.
                        (MediaKind::Video, Some(u)) => view! {
                            <crate::mediaplay::VideoThumb src=u.clone() key=src.clone()/>
                            <video class="is-hidden" src=u preload="metadata" prop:muted=true aria-hidden="true" on:loadedmetadata=move |e| {
                                if let Some(v) = e.target().and_then(|t| wasm_bindgen::JsCast::dyn_into::<web_sys::HtmlVideoElement>(t).ok()) {
                                    size.set((v.video_width() > 0).then(|| (v.video_width(), v.video_height())));
                                    length.set(v.duration().is_finite().then(|| v.duration()));
                                }
                            }></video>
                        }.into_any(),
                        (MediaKind::Video, None) => icons::video(),
                        (_, Some(u)) => view! {
                            <img src=u alt="" draggable="false" on:load=move |e| {
                                if let Some(i) = e.target().and_then(|t| wasm_bindgen::JsCast::dyn_into::<web_sys::HtmlImageElement>(t).ok()) {
                                    size.set(Some((i.natural_width(), i.natural_height())));
                                }
                            }/>
                        }.into_any(),
                        (_, None) => icons::image(),
                    }}
                </button>
                <span class="image-tile-text">
                    <span class="image-tile-name" title=src.clone()>{name}</span>
                    <span class="image-tile-meta">{move || {
                        let dims = size.get().map(|(w, h)| format!("{w} × {h}"));
                        let len = length.get().map(crate::mediaplay::clock);
                        [dims, len].into_iter().flatten().collect::<Vec<_>>().join(" · ")
                    }}</span>
                </span>
                <button type="button" class="btn btn--small" on:click=move |_| pick3()>{ui.t(if empty { "image-choose" } else { "image-replace" })}</button>
                {bind}
                <button type="button" class="icon-btn icon-btn--small" title=ui.t("image-more") aria-label=ui.t("image-more")
                    on:click=menu>{icons::more()}</button>
            </div>
        </div>
    }
}

/// « Do not optimize » d'une image, écrite ou optimisée (D-226) : éclair allumé = publiée en
/// plusieurs tailles (et formats), par défaut ; éteint = le fichier tel quel (attribut de l'outil
/// [`revel_model::NATIVE_ATTR`], même commande pour les deux sortes). Fichier marqué « Do not
/// optimize » dans les médias : éclair éteint pour toutes ses images, le clic montre le fichier dans
/// les médias. Rien pour un fichier que la publication ne traite pas (SVG, AVIF, adresse
/// extérieure) ; `src` absent : adresse calculée (champ d'un contenu), réglage de l'image seul.
fn optim_button(
    ui: Ui,
    ed: Ed,
    apply: impl Fn(Command) + Copy + Send + Sync + 'static,
    at: Target,
    attrs: &[Attr],
    src: Option<String>,
) -> Option<AnyView> {
    let file = src.map(|s| s.trim().to_string());
    if let Some(f) = &file
        && (f.is_empty() || cur2_external(f) || !crate::library::optimizable(f))
    {
        return None;
    }
    let file = file.unwrap_or_default();
    let native = attrs
        .iter()
        .any(|a| a.name == revel_model::NATIVE_ATTR && a.when.is_none());
    let by_file = {
        let file = file.clone();
        move || {
            !file.is_empty()
                && ed
                    .doc
                    .with(|d| d.as_ref().is_some_and(|d| d.library.native.contains(&file)))
        }
    };
    let reveal = crate::assets::media_revealer();
    Some(
        view! {
            {move || {
                let by_file = by_file();
                let on = !native && !by_file;
                let key = if by_file { "image-native-file" } else if on { "image-optimized" } else { "image-native" };
                let tip = ui.now(key, &[]);
                let (at, reveal, file) = (at.clone(), reveal.clone(), file.clone());
                view! {
                    <button type="button" class="icon-btn icon-btn--small optim-btn" class:is-on=on
                        class:is-file=by_file data-action="image-optimize"
                        aria-pressed=if on { "true" } else { "false" } title=tip.clone() aria-label=tip
                        on:click=move |_| {
                            if by_file {
                                reveal(&file);
                            } else if on {
                                apply(Command::SetAttr { at: at.clone(), name: revel_model::NATIVE_ATTR.into(), value: None });
                            } else {
                                apply(Command::RemoveAttr { at: at.clone(), name: revel_model::NATIVE_ATTR.into() });
                            }
                        }>
                        {if on { icons::bolt() } else { icons::bolt_off() }}
                    </button>
                }
            }}
        }
        .into_any(),
    )
}

/// Élément placé dans un `<picture>` écrit.
fn in_written_picture(ed: Ed, at: &Target) -> bool {
    ed.doc.with_untracked(|d| {
        d.as_ref().is_some_and(|d| {
            revel_edit::address::locate(d, at)
                .ok()
                .and_then(|(p, _)| {
                    let node = p.node?;
                    revel_edit::address::node(d, &Target { owner: p.owner, node }).ok().cloned()
                })
                .is_some_and(|n| matches!(n, Node::Element { tag, .. } if tag.eq_ignore_ascii_case("picture")))
        })
    })
}

/// Adresse hors du site (image en ligne) : absente des médias.
fn cur2_external(src: &str) -> bool {
    src.starts_with("http") || src.starts_with("data:")
}

/// Média (vidéo, son, image écrite ou optimisée) : sa source passe avant ses réglages (D-124),
/// dans le même ordre pour les deux sortes d'image (D-223).
fn is_media(n: &Node) -> bool {
    matches!(n, Node::Image(_))
        || matches!(n, Node::Element { tag, .. } if matches!(tag.to_ascii_lowercase().as_str(), "video" | "audio" | "img"))
}

/// Destination d'un lien : nature de l'adresse écrite (`mailto:`, `tel:`, page du site, autre).
#[derive(Clone, Copy, PartialEq)]
enum LinkKind {
    Page,
    Section,
    File,
    Url,
    Email,
    Phone,
}

/// Fichier du site ou à télécharger (PDF, archive, document…).
fn is_file_link(href: &str) -> bool {
    let path = href
        .split(['?', '#'])
        .next()
        .unwrap_or("")
        .to_ascii_lowercase();
    path.starts_with("/media/")
        || [
            ".pdf", ".zip", ".doc", ".docx", ".xls", ".xlsx", ".ppt", ".pptx", ".mp4", ".mp3",
            ".csv", ".txt",
        ]
        .iter()
        .any(|e| path.ends_with(e))
}

/// Adresse du contenu précédent ou suivant de la collection (`{{ (collections.x | …).url }}`).
fn is_neighbor(href: &str) -> bool {
    href.trim()
        .strip_prefix("{{")
        .and_then(|h| h.strip_suffix("}}"))
        .is_some_and(|e| revel_edit::collection::neighbor_link(e).is_some())
}

fn link_kind(href: &str, pages: &[String]) -> LinkKind {
    if href.starts_with("mailto:") {
        LinkKind::Email
    } else if href.starts_with("tel:") {
        LinkKind::Phone
    } else if href.len() > 1 && href.starts_with('#') {
        LinkKind::Section
    } else if href.is_empty() || href == "#" || pages.iter().any(|p| p == href) {
        LinkKind::Page
    } else if !href.contains("://") && is_file_link(href) {
        LinkKind::File
    } else {
        LinkKind::Url
    }
}

/// Identifiants des éléments de la page affichée et de ses gabarits (sections où mener un lien).
fn page_anchors(ed: Ed) -> Vec<String> {
    let page = ed.page.get_untracked();
    ed.doc.with_untracked(|d| {
        let Some(d) = d.as_ref() else {
            return Vec::new();
        };
        let mut ids: Vec<String> = Vec::new();
        let mut look = |nodes: &[Node]| {
            revel_model::ids::walk(nodes, &mut |n| {
                if let Node::Element { attrs, .. } = n
                    && let Some(v) = attrs
                        .iter()
                        .find(|a| a.name == "id")
                        .and_then(|a| a.value.as_deref())
                    && !v.is_empty()
                    && !v.contains("{{")
                    && !ids.iter().any(|x| x == v)
                {
                    ids.push(v.to_string());
                }
            });
        };
        if let Some(p) = d.pages.iter().find(|p| p.path == page) {
            look(&p.body);
        }
        for l in &d.layouts {
            look(&l.body);
        }
        ids
    })
}

/// Destination d'un lien, comme dans Webflow : une page du site choisie dans la liste, une
/// adresse, une adresse e-mail ou un numéro de téléphone (le préfixe s'écrit seul).
#[component]
fn LinkTarget(
    ed: Ed,
    href: String,
    on_commit: impl Fn(String) + Send + Sync + Clone + 'static,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    // Pages fixes du site (adresse, nom).
    let pages: Vec<(String, String)> = ed.pages.with_untracked(|ps| {
        ps.iter()
            .filter(|p| {
                p.page.is_some()
                    && !p.url.ends_with(".xml")
                    && !p.url.ends_with(".txt")
                    && !p.url.contains(".ht")
            })
            .map(|p| (p.url.clone(), crate::pagetree::title_of(p)))
            .collect()
    });
    // Pages des contenus du CMS (une par contenu), par collection.
    let entries: Vec<(String, Vec<(String, String)>)> = ed.pages.with_untracked(|ps| {
        let mut out: Vec<(String, Vec<(String, String)>)> = Vec::new();
        for p in ps.iter().filter(|p| p.collection.is_some() && !p.draft) {
            let c = p.collection.clone().unwrap_or_default();
            let item = (p.url.clone(), crate::pagetree::title_of(p));
            match out.iter_mut().find(|(k, _)| *k == c) {
                Some((_, v)) => v.push(item),
                None => out.push((c, vec![item])),
            }
        }
        out
    });
    // Élément du modèle des pages d'une collection : contenu précédent ou suivant de la
    // collection (du dernier au premier).
    let neighbors: Vec<(String, &'static str)> = ed
        .selected_target()
        .and_then(|at| {
            ed.doc
                .with_untracked(|d| crate::blocks::template_collection(d.as_ref()?, &at))
        })
        .map(|c| {
            [(false, "link-prev"), (true, "link-next")]
                .into_iter()
                .map(|(next, key)| {
                    (
                        format!(
                            "{{{{ {} }}}}",
                            revel_edit::collection::neighbor_expr(&c, next)
                        ),
                        key,
                    )
                })
                .collect()
        })
        .unwrap_or_default();
    let urls: Vec<String> = pages
        .iter()
        .map(|(u, _)| u.clone())
        .chain(neighbors.iter().map(|(u, _)| u.clone()))
        .chain(
            entries
                .iter()
                .flat_map(|(_, v)| v.iter().map(|(u, _)| u.clone())),
        )
        .collect();
    let kind = RwSignal::new(link_kind(&href, &urls));
    let href = StoredValue::new(href);
    let commit = StoredValue::new(on_commit);
    let run = move |v: String| commit.with_value(|f| f(v));
    let tabs = [
        (LinkKind::Page, "link-page"),
        (LinkKind::Section, "link-section"),
        (LinkKind::File, "link-file"),
        (LinkKind::Url, "link-url"),
        (LinkKind::Email, "link-email"),
        (LinkKind::Phone, "link-phone"),
    ];
    let value_of = move |k: LinkKind| {
        let h = href.get_value();
        match k {
            LinkKind::Email => h.strip_prefix("mailto:").unwrap_or_default().to_string(),
            LinkKind::Phone => h.strip_prefix("tel:").unwrap_or_default().to_string(),
            _ if link_kind(&h, &[]) == LinkKind::Url || k == LinkKind::Url => {
                if h == "#" {
                    String::new()
                } else {
                    h
                }
            }
            _ => h,
        }
    };
    view! {
        <div class="field link-target">
            <span class="label link-target-label">
                <span>{ui.t("inspector-href")}</span>
                {ed.selected_target().and_then(|at| crate::components::bind_button(ui, ed, &at, crate::components::Bind::Href))}
            </span>
            // Six destinations : liste plutôt que boutons (place de l'inspecteur).
            <div class="select link-kind">
                <select class="input" aria-label=ui.t("link-kind") on:change=move |e| {
                    let v = event_target_value(&e);
                    if let Some((k, _)) = tabs.iter().find(|(_, key)| *key == v) { kind.set(*k) }
                }>
                    {tabs.into_iter().map(|(k, key)| view! {
                        <option value=key prop:selected=move || kind.get() == k>{ui.t(key)}</option>
                    }).collect_view()}
                </select>
            </div>
            {move || match kind.get() {
                LinkKind::Page => {
                    let cur = href.get_value();
                    let known = urls.contains(&cur);
                    view! {
                        <div class="select">
                            <select class="input" aria-label=ui.t("link-page") on:change=move |e| run(event_target_value(&e))>
                                <option value="" hidden=true selected=!known>{ui.t("link-page-choose")}</option>
                                {(!neighbors.is_empty()).then(|| view! {
                                    <optgroup label=ui.t("link-neighbor")>
                                        {neighbors.iter().map(|(u, key)| view! {
                                            <option value=u.clone() selected=*u == cur>{ui.t(key)}</option>
                                        }).collect_view()}
                                    </optgroup>
                                })}
                                {pages.iter().map(|(u, name)| view! {
                                    <option value=u.clone() selected=*u == cur>{name.clone()}</option>
                                }).collect_view()}
                                {entries.iter().map(|(c, list)| view! {
                                    <optgroup label=crate::site::capitalize(c)>
                                        {list.iter().map(|(u, name)| view! { <option value=u.clone() selected=*u == cur>{name.clone()}</option> }).collect_view()}
                                    </optgroup>
                                }).collect_view()}
                            </select>
                        </div>
                    }.into_any()
                }
                LinkKind::Section => {
                    let cur = href.get_value();
                    let ids = page_anchors(ed);
                    let known = ids.iter().any(|i| format!("#{i}") == cur);
                    view! {
                        <div class="select">
                            <select class="input" aria-label=ui.t("link-section") title=ui.t("link-section-help")
                                on:change=move |e| run(event_target_value(&e))>
                                <option value="" hidden=true selected=!known>{ui.t(if ids.is_empty() { "link-section-none" } else { "link-section-choose" })}</option>
                                {(!known && cur.starts_with('#') && cur.len() > 1).then(|| view! { <option value=cur.clone() selected=true>{cur.clone()}</option> })}
                                {ids.iter().map(|i| { let v = format!("#{i}"); let on = v == cur; view! { <option value=v prop:selected=on>{i.clone()}</option> } }).collect_view()}
                            </select>
                        </div>
                    }.into_any()
                }
                LinkKind::File => {
                    let cur = if is_file_link(&href.get_value()) { href.get_value() } else { String::new() };
                    view! {
                        <span class="field-line">
                            <input class="input" type="text" spellcheck="false" prop:value=cur placeholder="/media/document.pdf"
                                on:change=move |e| run(event_target_value(&e).trim().to_string())/>
                            <button type="button" class="icon-btn icon-btn--small" title=ui.t("picker-choose-media") aria-label=ui.t("picker-choose-media")
                                on:click=move |_| crate::library::pick_media(ui, false, None, run)>{icons::file()}</button>
                        </span>
                    }.into_any()
                }
                k => {
                    let (ph, prefix) = match k {
                        LinkKind::Email => ("nom@exemple.fr", "mailto:"),
                        LinkKind::Phone => ("+33 4 72 27 03 74", "tel:"),
                        _ => ("https://…", ""),
                    };
                    view! {
                        <Field label=String::new() value=value_of(k) placeholder=ph
                            on_commit=move |v: String| {
                                let v = v.trim().to_string();
                                if v.is_empty() { run(String::new()); return; }
                                let v = match k {
                                    LinkKind::Phone => v.chars().filter(|c| !c.is_whitespace() && *c != '.').collect::<String>().replace("(0)", ""),
                                    _ => v,
                                };
                                run(format!("{prefix}{v}"))
                            }/>
                    }.into_any()
                }
            }}
        </div>
    }
}

/// Paramètres avancés d'un élément : balise, identifiant, classes calculées, autres attributs.
fn element_advanced(
    ui: Ui,
    ed: Ed,
    apply: impl Fn(Command) + Copy + Send + Sync + 'static,
    at: Target,
    tag: String,
    attrs: Vec<Attr>,
    // Image optimisée : toujours `<img>` (dans `<picture>`), balise sans choix.
    tag_fixed: bool,
) -> impl IntoView {
    let set = setter(apply, at.clone());
    let class_value = attr(&attrs, "class")
        .and_then(|a| a.value.clone())
        .unwrap_or_default();
    let dynamic_class = class_value.contains("{{") || class_value.contains("{%");
    let id_value = attr(&attrs, "id")
        .and_then(|a| a.value.clone())
        .unwrap_or_default();
    let scheme_only = attr(&attrs, revel_model::SCHEME_ONLY_ATTR)
        .and_then(|a| a.value.clone())
        .unwrap_or_default();
    let set_scheme = set.clone();
    let tag_at = at.clone();
    let tag_now = tag.clone();
    let lower = tag.to_ascii_lowercase();
    let had_link_attrs: Vec<&'static str> = ["href", "target", "rel"]
        .into_iter()
        .filter(|n| attrs.iter().any(|a| a.name == *n))
        .collect();
    let media = matches!(lower.as_str(), "img" | "video" | "audio" | "source");
    let is_link = lower == "a";
    let others: Vec<Attr> = attrs
        .iter()
        .filter(|a| {
            !matches!(a.name.as_str(), "id" | "class") && a.name != revel_model::SCHEME_ONLY_ATTR
        })
        // Lien et média : réglés en tête de l'onglet.
        .filter(|a| !(is_link && matches!(a.name.as_str(), "href" | "target")))
        .filter(|a| !(media && matches!(a.name.as_str(), "src" | "alt")))
        // Réglages de Revel qui ont leur propre contrôle (onglets, carrousel, lecteur, filtres,
        // consentement, interrupteurs, formulaire, média au survol, lien actif, interactions) :
        // montrés là, pas comme attributs bruts.
        .filter(|a| !MANAGED.contains(&a.name.as_str()))
        // Vidéo et champ de formulaire : réglés par leurs groupes (source, image d'attente,
        // lecture ; type, nom, obligatoire, exemple, saisie automatique).
        .filter(|a| !(lower == "video" && VIDEO_ATTRS.contains(&a.name.as_str())))
        .filter(|a| {
            !(FIELD_TAGS.contains(&lower.as_str()) && FIELD_ATTRS.contains(&a.name.as_str()))
        })
        // Animations : réglées dans le panneau Interactions.
        .filter(|a| {
            !crate::interactions::FAMILIES
                .iter()
                .any(|f| a.name == f.attr())
        })
        .cloned()
        .collect();
    let set_id = set.clone();
    let set_class_raw = set.clone();
    let new_attr_at = at.clone();
    let lang = ed.lang();
    view! {
        <div class="stack">
            // Nature de l'élément par son nom (« Navigation », « Pied de page »), la balise en
            // info-bulle ; une balise hors de la liste reste proposée telle quelle.
            <label class="field" hidden=tag_fixed>
                <span class="label">{ui.t("inspector-tag")}</span>
                <div class="select">
                    <select class="input" title=format!("<{lower}>")
                        on:change=move |e| {
                            let v = event_target_value(&e);
                            if !v.is_empty() && v != tag_now {
                                // Un lien qui devient autre chose perd son adresse et sa cible.
                                let mut commands = vec![Command::SetTag { at: tag_at.clone(), tag: v.clone() }];
                                if tag_now.eq_ignore_ascii_case("a") && v != "a" {
                                    for name in ["href", "target", "rel"] {
                                        if had_link_attrs.contains(&name) {
                                            commands.push(Command::RemoveAttr { at: tag_at.clone(), name: name.into() });
                                        }
                                    }
                                }
                                apply(if commands.len() == 1 { commands.remove(0) } else { Command::Batch { commands } });
                            }
                        }>
                        {(!TAGS.contains(&lower.as_str())).then(|| view! { <option value=lower.clone() selected=true>{crate::names::type_name(ui, &lower)}</option> })}
                        // Titres : une seule entrée « Titre » (niveau réglé par « Niveau » en tête,
                        // audit § 5, D-209) ; un autre élément devient un titre de niveau 2.
                        {TAGS.iter().filter(|t| !is_heading(t) || **t == "h2").map(|t| {
                            let heading = is_heading(t);
                            let value = if heading && is_heading(&lower) { lower.clone() } else { t.to_string() };
                            let on = if heading { is_heading(&lower) } else { *t == lower };
                            view! {
                                <option value=value selected=on>{if heading { ui.now("el-heading-any", &[]) } else { crate::names::type_name(ui, t) }}</option>
                            }
                        }).collect_view()}
                    </select>
                </div>
            </label>
            <Field label=ui.t("inspector-id") value=id_value mono=true on_commit=move |v| set_id("id", v)/>
            <label class="field" title=ui.t("inspector-scheme-only-help")>
                <span class="label">{ui.t("inspector-scheme-only")}</span>
                <div class="select">
                    <select class="input" data-role="scheme-only" on:change=move |e| set_scheme(revel_model::SCHEME_ONLY_ATTR, event_target_value(&e))>
                        <option value="" selected=scheme_only.is_empty()>{ui.t("inspector-scheme-both")}</option>
                        <option value="light" selected=scheme_only == "light">{ui.t("inspector-scheme-light")}</option>
                        <option value="dark" selected=scheme_only == "dark">{ui.t("inspector-scheme-dark")}</option>
                    </select>
                </div>
            </label>
            {dynamic_class.then(|| view! {
                // Classes calculées (expression) : modifiées comme du texte.
                <label class="field">
                    <span class="label">{ui.t("inspector-classes")}</span>
                    <input class="input input--mono" prop:value=class_value.clone()
                        on:change=move |e| set_class_raw("class", event_target_value(&e))/>
                </label>
            })}
            <div class="insp-group insp-attrs">
                <p class="panel-title">{ui.t("inspector-attributes")}</p>
                {others.into_iter().map(|a| {
                    let name = a.name.clone();
                    let name_rm = a.name.clone();
                    let attr_key = a.name.clone();
                    let at_set = at.clone();
                    let at_rm = at.clone();
                    let conditional = a.when.clone();
                    // Autre langue : texte lu par les visiteurs (`alt`, `title`…) traduit.
                    let source = a.value.clone().unwrap_or_default();
                    let translate = lang.clone().filter(|_| {
                        revel_edit::locale::TEXT_ATTRS.contains(&a.name.as_str())
                            && revel_edit::locale::translatable(&source)
                    });
                    let translate_none = translate.is_none();
                    let input = match translate {
                        Some(code) => {
                            let at_tr = at.clone();
                            let n_tr = a.name.clone();
                            view! {
                                <input class="input input--locale" prop:value=ed.translation(&code, &source).unwrap_or_default()
                                    placeholder=source.clone() title=ui.t("inspector-locale-help")
                                    on:change=move |e| {
                                        apply(Command::Translate {
                                            locale: code.clone(),
                                            place: revel_edit::locale::TextPlace::Attr { at: at_tr.clone(), name: n_tr.clone() },
                                            text: event_target_value(&e),
                                        });
                                    }/>
                            }.into_any()
                        }
                        None => view! {
                            <input class="input input--mono" prop:value=a.value.clone().unwrap_or_default()
                                placeholder=ui.t("inspector-attr-boolean")
                                on:change=move |e| {
                                    let v = event_target_value(&e);
                                    apply(Command::SetAttr { at: at_set.clone(), name: name.clone(), value: (!v.is_empty()).then_some(v) });
                                }/>
                        }.into_any(),
                    };
                    // Valeur reliée (champ, propriété, information du site) : réglée sans accolades.
                    let value = a.value.clone().unwrap_or_default();
                    let bound = (conditional.is_none())
                        .then(|| crate::boundattr::attr_editor(ui, ed, at.clone(), a.name.clone(), value.clone()))
                        .flatten();
                    let link = if bound.is_some() {
                        crate::boundattr::unlink_button(ui, ed, at.clone(), a.name.clone(), value.clone())
                    } else if conditional.is_none() && a.value.is_some() && !value.contains("{%") && !matches!(a.name.as_str(), "class" | "id") {
                        Some(crate::boundattr::link_button(ui, ed, at.clone(), a.name.clone(), value.clone()))
                    } else {
                        None
                    };
                    let has_bound = bound.is_some();
                    let templated = value.contains("{{") || value.contains("{%");
                    let computed = templated && !has_bound && conditional.is_none() && translate_none;
                    let (at_res, name_res) = (StoredValue::new(at.clone()), StoredValue::new(a.name.clone()));
                    let (at_res2, name_res2) = (at.clone(), a.name.clone());
                    // Attribut posé selon une condition (D-179) : condition réglée par les menus.
                    let when_editor = conditional.clone().and_then(|w| {
                        let fields = crate::blocks::condition_fields(ed, &at)?;
                        let (at_w, name_w) = (StoredValue::new(at.clone()), StoredValue::new(a.name.clone()));
                        let set = move |c: Option<String>| {
                            let (at_w, name_w) = (at_w.get_value(), name_w.get_value());
                            let Some(c) = c else { return };
                            let cmd = ed.doc.with_untracked(|d| {
                                let d = d.as_ref()?;
                                let Node::Element { attrs, .. } = revel_edit::address::node(d, &at_w).ok()? else {
                                    return None;
                                };
                                let index = attrs.iter().position(|x| x.name == name_w)?;
                                let mut attr = attrs[index].clone();
                                attr.when = Some(c.clone());
                                Some(Command::Batch {
                                    commands: vec![
                                        Command::RemoveAttrAt { at: at_w.clone(), index },
                                        Command::InsertAttr { at: at_w.clone(), index, attr },
                                    ],
                                })
                            });
                            if let Some(cmd) = cmd {
                                apply(cmd);
                            }
                        };
                        Some(view! {
                            <div class="attr-when" title=ui.t("attr-when-help")>
                                {crate::visibility::condition_editor(ui, fields, Some(w), false, set)}
                            </div>
                        })
                    });
                    view! {
                        {when_editor}
                        <div class="attr-row" class:attr-row--bound=has_bound data-attr=attr_key>
                            <span class="attr-name" title={
                                let tech = a.name.clone();
                                match conditional.clone() {
                                    Some(w) => format!("{tech} · {}", ui.now("inspector-attr-when", &[("cond", w)])),
                                    None => tech,
                                }
                            }>{attr_label(ui, &a.name)}{conditional.is_some().then_some(" ?")}</span>
                            {if computed {
                                // Valeur calculée (expression) : en clair, l'expression derrière
                                // le bouton de code (avancé, D-229).
                                let editing = RwSignal::new(false);
                                view! {
                                    <span class="attr-expr-input" class:is-hidden=move || !editing.get()>{input}</span>
                                    <span class="attr-computed" class:is-hidden=move || editing.get()>
                                        {crate::boundval::computed_pill(ui)}
                                        {crate::boundval::resolved(ed, at_res.get_value(), name_res.get_value())}
                                    </span>
                                    <button class="icon-btn icon-btn--small" data-action="attr-expr" title=ui.t("bound-edit-expr") aria-label=ui.t("bound-edit-expr")
                                        on:click=move |_| editing.update(|e| *e = !*e)>{icons::code()}</button>
                                }.into_any()
                            } else {
                                (!has_bound).then_some(input).into_any()
                            }}
                            <span class="attr-actions">
                                {link}
                                <button class="icon-btn" title=ui.t("inspector-attr-remove") aria-label=ui.t("inspector-attr-remove")
                                    on:click=move |_| apply(Command::RemoveAttr { at: at_rm.clone(), name: name_rm.clone() })>{icons::trash()}</button>
                            </span>
                        </div>
                        {bound}
                        // Valeur reliée : la valeur affichée dans la page, en clair (D-229).
                        {(has_bound && templated).then(|| crate::boundval::resolved(ed, at_res2.clone(), name_res2.clone()))}
                    }
                }).collect_view()}
                <input class="input input--mono" placeholder=ui.t("inspector-attr-add")
                    on:change=move |e| {
                        // `nom` ou `nom=valeur`.
                        let v = event_target_value(&e);
                        let (n, val) = match v.split_once('=') {
                            Some((n, val)) => (n.trim().to_string(), Some(val.trim().trim_matches('"').to_string())),
                            None => (v.trim().to_string(), None),
                        };
                        if !n.is_empty() {
                            apply(Command::SetAttr { at: new_attr_at.clone(), name: n, value: val });
                        }
                    }/>
            </div>
        </div>
    }
}

pub(crate) fn image(
    ui: Ui,
    ed: Ed,
    apply: impl Fn(Command) + Copy + Send + Sync + 'static,
    at: Target,
    img: ImageNode,
) -> impl IntoView {
    // Valeur affichée : texte littéral, sinon l'expression.
    let show = |e: &str| literal(e).unwrap_or_else(|| e.to_string());
    let src_expr = literal(&img.src).is_none();
    let alt_expr = img.alt.as_deref().is_some_and(|a| literal(a).is_none());
    let src = show(&img.src);
    let alt = img.alt.as_deref().map(show).unwrap_or_default();
    let (img1, img2, img3) = (img.clone(), img.clone(), img.clone());
    let lang = ed.lang();
    let (at1, at2, at3) = (at.clone(), at.clone(), at.clone());
    // Image choisie parmi les médias : texte alternatif par défaut du média si l'image n'en a pas.
    let choose = move || {
        let (img, at) = (img3.clone(), at3.clone());
        crate::library::pick_image(ui, crate::library::media_shelf(ed), move |url| {
            let mut i = img.clone();
            i.src = quote(&url);
            let empty_alt = i
                .alt
                .as_deref()
                .is_none_or(|a| literal(a).is_some_and(|t| t.trim().is_empty()));
            if empty_alt
                && let Some(a) = ed
                    .doc
                    .with_untracked(|d| d.as_ref().and_then(|d| d.library.alt.get(&url).cloned()))
            {
                i.alt = Some(quote(&a));
            }
            apply(Command::SetImage {
                at: at.clone(),
                image: i,
            });
        });
    };
    let crop_now = img
        .attrs
        .iter()
        .find(|a| a.name == revel_model::CROP_ATTR && a.when.is_none())
        .and_then(|a| a.value.as_deref())
        .and_then(revel_model::Crop::parse);
    let at_crop = at.clone();
    let src_crop = src.clone();
    let img4 = img.clone();
    let at4 = at.clone();
    let bind = crate::components::bind_button(ui, ed, &at, crate::components::Bind::Src);
    let optim = optim_button(
        ui,
        ed,
        apply,
        at.clone(),
        &img.attrs,
        (!src_expr).then(|| src.clone()),
    );
    view! {
        <div class="stack">
            // Même présentation qu'une image écrite (D-223) : vignette, nom, dimensions,
            // « Remplacer » et son menu ; une adresse calculée (champ d'un contenu) reste un champ.
            {if src_expr {
                // Adresse reliée à une donnée (D-229) : le média réel, en clair.
                let (img_l, at_l) = (img1.clone(), at1.clone());
                crate::boundval::image(ui, ed, at.clone(), src.clone(),
                    move |e: String| {
                        let mut i = img1.clone();
                        i.src = e;
                        apply(Command::SetImage { at: at1.clone(), image: i });
                    },
                    move |v: String| {
                        let mut i = img_l.clone();
                        i.src = quote(&v);
                        apply(Command::SetImage { at: at_l.clone(), image: i });
                    },
                    optim, bind)
            } else {
                let set = move |v: String| {
                    let mut i = img4.clone();
                    i.src = quote(&v);
                    apply(Command::SetImage { at: at4.clone(), image: i });
                };
                image_tile(ui, ed, src.clone(), choose, set, bind, optim).into_any()
            }}
            {match lang.filter(|_| !alt_expr && revel_edit::locale::translatable(&alt)) {
                // Autre langue : texte alternatif traduit.
                Some(code) => {
                    let value = ed.translation(&code, &alt).unwrap_or_default();
                    view! {
                        <Field label=ui.t("inspector-alt") value=value placeholder=alt.clone()
                            on_commit=move |v| apply(Command::Translate {
                                locale: code.clone(),
                                place: revel_edit::locale::TextPlace::Attr { at: at2.clone(), name: "alt".into() },
                                text: v,
                            })/>
                    }.into_any()
                }
                // Texte alternatif relié (13/12/2026) : valeur réelle, écrite là où elle est rangée.
                None if alt_expr => {
                    let (img_e, at_e, img_l, at_l) = (img2.clone(), at2.clone(), img2.clone(), at2.clone());
                    crate::boundval::text(ui, ed, at2.clone(), "alt", ui.now("inspector-alt", &[]), alt.clone(),
                        move |e: String| {
                            let mut i = img_e.clone();
                            i.alt = Some(crate::boundval::whole_expr(&e));
                            apply(Command::SetImage { at: at_e.clone(), image: i });
                        },
                        move |v: String| {
                            let mut i = img_l.clone();
                            i.alt = Some(quote(&v));
                            apply(Command::SetImage { at: at_l.clone(), image: i });
                        })
                }
                None => view! {
                    <Field label=ui.t("inspector-alt") value=alt
                        on_commit=move |v| {
                            let mut i = img2.clone();
                            i.alt = Some(quote(&v));
                            apply(Command::SetImage { at: at2.clone(), image: i });
                        }/>
                }.into_any(),
            }}
            // Cadrage sans perte (D-180), posé sur le `<img>` de l'image optimisée (D-223).
            {(!src_expr).then(|| crop_field(ui, ed, at_crop.clone(), src_crop.clone(), crop_now))}
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn litteraux() {
        assert_eq!(literal("\"/a b.jpg\""), Some("/a b.jpg".into()));
        assert_eq!(literal("'l\\'agence'"), Some("l'agence".into()));
        assert_eq!(literal("item.src"), None);
        assert_eq!(literal("\"a\" ~ b ~ \"c\""), None);
        for t in ["simple", "avec \"guillemets\"", "barre \\ oblique"] {
            assert_eq!(literal(&quote(t)).as_deref(), Some(t));
        }
    }
}

/// Nom lisible d'un attribut connu (le nom technique en info-bulle), sinon le nom lui-même.
pub(crate) fn attr_label(ui: Ui, name: &str) -> String {
    let key = match name {
        "placeholder" => "attr-placeholder",
        "aria-label" => "attr-aria-label",
        "aria-hidden" => "attr-aria-hidden",
        "aria-describedby" => "attr-aria-describedby",
        "role" => "attr-role",
        "title" => "attr-title",
        "data-src" => "attr-data-src",
        "src" => "attr-src",
        "srcset" => "attr-srcset",
        "loading" => "attr-loading",
        "rel" => "attr-rel",
        "download" => "attr-download",
        "tabindex" => "attr-tabindex",
        "type" => "attr-type",
        "name" => "attr-name",
        "value" => "attr-value",
        "width" => "attr-width",
        "height" => "attr-height",
        "lang" => "attr-lang",
        "datetime" => "attr-datetime",
        "for" => "attr-for",
        "action" => "attr-action",
        "method" => "attr-method",
        "allow" => "attr-allow",
        "frameborder" => "attr-frameborder",
        "viewBox" => "attr-viewbox",
        "decoding" => "attr-decoding",
        "fetchpriority" => "attr-fetchpriority",
        _ => return name.to_string(),
    };
    ui.now(key, &[])
}

/// Attributs d'une vidéo réglés par son groupe.
const VIDEO_ATTRS: &[&str] = &[
    "src",
    "data-src",
    "poster",
    "preload",
    "controls",
    "autoplay",
    "muted",
    "playsinline",
    "loop",
];
/// Champs de formulaire et leurs attributs réglés par le groupe « Champ ».
pub(crate) const FIELD_TAGS: &[&str] = &["input", "textarea", "select"];
const FIELD_ATTRS: &[&str] = &[
    "type",
    "name",
    "required",
    "placeholder",
    "autocomplete",
    "rows",
];

/// Attributs de Revel réglés par leurs propres contrôles.
const MANAGED: &[&str] = &[
    "data-revel-tabs",
    "data-revel-tab",
    "data-revel-panel",
    "data-revel-slider",
    "data-revel-track",
    "data-revel-prev",
    "data-revel-next",
    "data-revel-count",
    "data-revel-dots",
    "data-revel-video",
    "data-revel-play",
    "data-revel-filters",
    "data-revel-filter",
    "data-revel-filter-empty",
    "data-revel-tags",
    "data-revel-consent",
    "data-revel-consent-choice",
    "data-revel-consent-open",
    "data-revel-switch",
    "data-revel-switch-text",
    "data-revel-form",
    "data-revel-form-status",
    "data-revel-hover-media",
    "data-revel-media-for",
    "data-revel-media",
    "data-revel-media-poster",
    "data-revel-current",
    "data-revel-progress",
    "data-revel-masonry",
    "data-revel-clock",
    "data-revel-pixels",
    "data-revel-spy",
    "data-revel-slot",
    "data-revel-more",
    "data-revel-on",
    "data-revel-name",
    "data-revel-hidden",
    "data-revel-cart",
    "data-revel-cart-add",
    "data-revel-product",
    "data-revel-price",
    "data-revel-cart-count",
    "data-revel-cart-item",
    "data-revel-cart-name",
    "data-revel-cart-qty",
    "data-revel-cart-price",
    "data-revel-cart-plus",
    "data-revel-cart-minus",
    "data-revel-cart-remove",
    "data-revel-cart-total",
    "data-revel-cart-empty",
    "data-revel-cart-field",
];

/// Cadrage d'une image dans Styles (D-180) : vignette cadrée (double-clic : fenêtre de
/// recadrage), zoom, point de cadrage X et Y en %.
fn crop_field(ui: Ui, ed: Ed, at: Target, src: String, now: Option<revel_model::Crop>) -> AnyView {
    let c = now.unwrap_or(revel_model::Crop {
        x: 50.0,
        y: 50.0,
        zoom: 1.0,
        radius: 0.0,
    });
    let at = StoredValue::new(at);
    // Vignette : celle de la ligne Image au-dessus (D-209).
    let _ = src;
    let set = move |f: &dyn Fn(&mut revel_model::Crop)| {
        let mut n = at.with_value(|a| crate::crop::crop_of(ed, a));
        f(&mut n);
        at.with_value(|a| crate::crop::set_crop(ui, ed, a, Some(n)));
    };
    let open = move || at.with_value(|a| ed.crop.set(Some(a.clone())));
    let pct = |v: f64| format!("{}", v.round() as i64);
    view! {
        <div class="field crop-field crop-field--bare" data-role="crop-field">
            <div class="stack">
                <span class="crop-field__zoom" title=ui.t("crop-zoom-help")>
                    <span class="label">{ui.t("crop-zoom")}</span>
                    <input class="range" type="range" min="100" max="400" step="1" data-role="crop-zoom-panel" aria-label=ui.t("crop-zoom")
                        prop:value=pct(c.zoom * 100.0)
                        on:change=move |e| { if let Ok(v) = event_target_value(&e).parse::<f64>() { set(&|n| n.zoom = (v / 100.0).clamp(1.0, 4.0)) } }/>
                    <span class="crop-value">{format!("{} %", pct(c.zoom * 100.0))}</span>
                    <button type="button" class="icon-btn icon-btn--small" data-action="crop-open" title=ui.t("crop-title") aria-label=ui.t("crop-title")
                        on:click=move |_| open()>{icons::crop()}</button>
                </span>
                <span class="crop-xy" title=ui.t("crop-position-help")>
                    {[(0usize, "X", c.x), (1, "Y", c.y)].into_iter().map(|(i, n, v)| view! {
                        <label class="crop-num"><span class="muted">{n}</span>
                            <input class="input input--mono" type="number" min="0" max="100" step="1" aria-label=format!("{} {n}", ui.tx("crop-position", &[]))
                                data-role=format!("crop-panel-{}", n.to_lowercase()) prop:value=pct(v)
                                on:change=move |e| { if let Ok(v) = event_target_value(&e).parse::<f64>() {
                                    let v = v.clamp(0.0, 100.0);
                                    set(&|c| if i == 0 { c.x = v } else { c.y = v })
                                } }/>
                            <span class="muted">"%"</span></label>
                    }).collect_view()}
                </span>
            </div>
        </div>
    }
    .into_any()
}
