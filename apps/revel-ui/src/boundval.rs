//! Valeurs reliées montrées en clair (D-229) : l'image, le lien ou l'attribut d'un élément relié à
//! une donnée (champ d'un contenu, information du site, variable, propriété d'un composant) montre
//! la valeur réelle du contenu affiché dans le canevas, jamais l'expression. Une valeur qu'on peut
//! écrire se change ici et s'écrit là où elle est rangée (fiche du CMS, données, utilisation),
//! par la même commande qu'un texte relié modifié dans la page (`SetBound`).

use crate::editor::{BoundAttr, Ed};
use crate::{Ui, icons};
use leptos::prelude::*;
use revel_edit::canvas::{Binding, Seg, Source};
use revel_edit::{Command, Target};
use revel_protocol::MediaKind;

/// Attribut `name` de l'élément `at` relié à une donnée, avec sa valeur affichée (suivi).
pub fn bound_of(ed: Ed, at: &Target, name: &str) -> Option<BoundAttr> {
    ed.bound.with(|(id, b, _)| {
        (id.as_deref() == Some(at.node.as_str()))
            .then(|| b.iter().find(|x| x.name == name).cloned())
            .flatten()
    })
}

/// Valeur affichée dans le canevas de l'attribut `name` de l'élément `at` (suivi).
pub fn shown_of(ed: Ed, at: &Target, name: &str) -> Option<String> {
    ed.bound.with(|(id, _, v)| {
        (id.as_deref() == Some(at.node.as_str()))
            .then(|| v.iter().find(|(n, _)| n == name).map(|(_, x)| x.clone()))
            .flatten()
    })
}

/// Dernière clé d'un chemin (`hero.img` -> `img`).
fn last_key(path: &[Seg]) -> Option<&str> {
    path.iter().rev().find_map(|s| match s {
        Seg::Key(k) => Some(k.as_str()),
        Seg::Index(_) => None,
    })
}

fn pretty(k: &str) -> String {
    crate::site::capitalize(&k.replace(['_', '-'], " "))
}

/// Collection d'un dossier de contenus (schéma chargé par le CMS).
fn collection_of(folder: &str) -> Option<revel_protocol::CmsCollection> {
    crate::textfield::cached_cols()
        .into_iter()
        .find(|c| c.folder.trim_matches('/') == folder.trim_matches('/'))
}

/// Libellé d'une donnée reliée : champ du schéma du CMS, propriété du composant, sinon la clé
/// mise en forme.
pub fn label_of(ed: Ed, b: &Binding) -> String {
    let key = last_key(&b.path).unwrap_or("");
    match &b.source {
        Source::Entry { folder, .. } | Source::EntryItem { folder, .. } => collection_of(folder)
            .and_then(|c| c.fields.into_iter().find(|f| f.name == key))
            .map(|f| crate::cmsfields::label_of(&f))
            .unwrap_or_else(|| pretty(key)),
        Source::Prop { owner, node, name } => ed
            .doc
            .with_untracked(|d| {
                let d = d.as_ref()?;
                let at = Target {
                    owner: owner.clone(),
                    node: node.clone(),
                };
                let revel_model::Node::Use { component, .. } =
                    revel_edit::address::node(d, &at).ok()?
                else {
                    return None;
                };
                d.components
                    .iter()
                    .find(|c| &c.id == component)?
                    .props
                    .iter()
                    .find(|p| &p.name == name)
                    .map(|p| p.label().to_string())
            })
            .unwrap_or_else(|| pretty(name)),
        _ => pretty(key),
    }
}

/// Icône de l'origine : contenu du CMS, propriété de composant, information du site.
fn source_icon(b: &Binding) -> AnyView {
    match b.source {
        Source::Entry { .. } | Source::EntryItem { .. } => icons::database(),
        Source::Prop { .. } => icons::component(),
        _ => icons::globe(),
    }
}

/// Pastille violette d'une valeur reliée (libellé de la donnée).
pub fn pill(ed: Ed, b: &Binding) -> AnyView {
    let label = label_of(ed, b);
    let tip = label.clone();
    view! {
        <span class="bound-pill" title=tip>{source_icon(b)}<span class="bound-pill__text">{label}</span></span>
    }
    .into_any()
}

/// Pastille de l'adresse de la page d'un contenu (`{{ item.url }}`).
pub fn entry_page_pill(ui: Ui) -> AnyView {
    view! {
        <span class="bound-pill" title=ui.t("bound-entry-page-help")>{icons::database()}<span class="bound-pill__text">{ui.t("bound-entry-page")}</span></span>
    }
    .into_any()
}

/// Pastille d'une valeur calculée (expression) : pas d'écriture directe.
pub fn computed_pill(ui: Ui) -> AnyView {
    view! {
        <span class="bound-pill bound-pill--computed" title=ui.t("bound-computed-help")>
            <span class="bound-pill__fx">"ƒ"</span><span class="bound-pill__text">{ui.t("bound-computed")}</span>
        </span>
    }
    .into_any()
}

fn file_name(url: &str) -> String {
    url.rsplit('/')
        .next()
        .map(|n| n.split(['?', '#']).next().unwrap_or(n).to_string())
        .unwrap_or_default()
}

/// Champs d'un contenu du même genre de média (image, vidéo, son) : nom, libellé, valeur dans le
/// contenu affiché.
fn media_fields(b: &Binding, kind: MediaKind) -> Vec<(String, String, String)> {
    let (Source::Entry { folder, file } | Source::EntryItem { folder, file }) = &b.source else {
        return Vec::new();
    };
    let Some(c) = collection_of(folder) else {
        return Vec::new();
    };
    let data = c
        .entries
        .iter()
        .find(|e| &e.file == file)
        .map(|e| e.data.clone())
        .unwrap_or_default();
    c.fields
        .iter()
        .filter(|f| {
            !f.list
                && match f.kind.as_deref() {
                    Some("file") => true,
                    Some("image") => kind == MediaKind::Image,
                    Some("video") => kind == MediaKind::Video,
                    Some("audio") => kind == MediaKind::Audio,
                    _ => false,
                }
        })
        .map(|f| {
            let v = data
                .get(&f.name)
                .and_then(|v| v.as_str())
                .map(file_name)
                .unwrap_or_default();
            (f.name.clone(), crate::cmsfields::label_of(f), v)
        })
        .collect()
}

/// Image dont l'adresse est une donnée (D-229) : vignette du média réel du contenu affiché,
/// pastille de la donnée ; « Replace » écrit le média choisi là où la donnée est rangée (fiche du
/// CMS, données, utilisation) ; menu de la liaison : autre champ image du contenu, montrer dans
/// les médias, ouvrir le contenu dans le CMS, détacher en gardant l'image. Adresse calculée sans
/// origine : vignette et pastille « Computed », expression modifiable par le menu.
#[allow(clippy::too_many_arguments)]
pub fn image(
    ui: Ui,
    ed: Ed,
    at: Target,
    expr: String,
    set_expr: impl Fn(String) + Clone + Send + Sync + 'static,
    set_literal: impl Fn(String) + Clone + Send + Sync + 'static,
    optim: Option<AnyView>,
    bind: Option<AnyView>,
) -> AnyView {
    media(
        ui,
        ed,
        Media {
            at,
            kind: MediaKind::Image,
            attr: "src",
            label: "image-label",
            help: None,
        },
        expr,
        set_expr,
        set_literal,
        optim,
        bind,
    )
}

/// Média relié : élément, genre de média, attribut de l'adresse, libellé et son aide.
pub struct Media {
    pub at: Target,
    pub kind: MediaKind,
    pub attr: &'static str,
    pub label: &'static str,
    pub help: Option<&'static str>,
}

/// Média (image, vidéo, son) dont l'adresse est une donnée : comme [`image`] ; une vidéo montre
/// une image tirée du film, un son son icône.
#[allow(clippy::too_many_arguments)]
pub fn media(
    ui: Ui,
    ed: Ed,
    m: Media,
    expr: String,
    set_expr: impl Fn(String) + Clone + Send + Sync + 'static,
    set_literal: impl Fn(String) + Clone + Send + Sync + 'static,
    optim: Option<AnyView>,
    bind: Option<AnyView>,
) -> AnyView {
    let Media {
        at,
        kind,
        attr,
        label,
        help,
    } = m;
    let at = StoredValue::new(at);
    let expr = StoredValue::new(expr);
    let base = ed.base.get_untracked().unwrap_or_default();
    let reveal = crate::assets::media_revealer();
    // Donnée reliée et valeur affichée (adresse réelle du média) de l'image sélectionnée.
    let state = Memo::new(move |_| {
        let b = at.with_value(|a| bound_of(ed, a, attr));
        let value = b
            .as_ref()
            .map(|b| b.value.clone())
            .or_else(|| at.with_value(|a| shown_of(ed, a, attr)))
            .unwrap_or_default();
        (b, value)
    });
    // Menu de la liaison : autre champ image du contenu, montrer dans les médias, ouvrir le
    // contenu dans le CMS, détacher en gardant l'image, expression (avancé).
    let menu = move |e: leptos::ev::MouseEvent| {
        use crate::ctxmenu::{CtxItem, open};
        let (b, value) = state.get_untracked();
        let binding = b.map(|b| b.binding);
        let mut items = Vec::new();
        let cur = expr.get_value();
        if let Some(b) = &binding {
            let key = last_key(&b.path).unwrap_or("").to_string();
            let fields = media_fields(b, kind);
            // Autre champ image du même contenu : `….data.icon` -> `….data.icon_dark`.
            if fields.len() > 1 && cur.ends_with(&format!(".{key}")) {
                let stem = cur[..cur.len() - key.len()].to_string();
                for (i, (f, label, v)) in fields.into_iter().enumerate() {
                    let (stem, set_expr) = (stem.clone(), set_expr.clone());
                    let on = f == key;
                    let mut it = CtxItem::new(label, move || {
                        if !on {
                            set_expr(format!("{stem}{f}"))
                        }
                    })
                    .icon(icons::database)
                    .note(v)
                    .checked(on);
                    if i == 0 {
                        it = it.heading(ui.now("bound-field", &[]));
                    }
                    items.push(it);
                }
            }
        }
        let v1 = value.clone();
        let reveal = reveal.clone();
        let mut show = CtxItem::new(ui.now("image-show-in-media", &[]), move || reveal(&v1))
            .icon(icons::search)
            .disabled(value.is_empty() || value.starts_with("http"));
        if !items.is_empty() {
            show = show.sep();
        }
        items.push(show);
        if let Some(Binding {
            source: Source::Entry { folder, file } | Source::EntryItem { folder, file },
            ..
        }) = binding.clone()
        {
            items.push(
                CtxItem::new(ui.now("cms-open-entry", &[]), move || {
                    ui.goto_entry.set(Some((folder.clone(), file.clone())));
                    ui.tab(crate::Tab::Cms);
                })
                .icon(icons::external),
            );
        }
        let (v2, set_literal) = (value.clone(), set_literal.clone());
        items.push(
            CtxItem::new(ui.now(by_kind(kind, "bound-unlink-keep"), &[]), move || {
                set_literal(v2.clone())
            })
            .icon(icons::unlink)
            .disabled(value.is_empty())
            .sep(),
        );
        // Expression de l'adresse (avancé).
        let set_expr = set_expr.clone();
        items.push(
            CtxItem::new(ui.now("bound-edit-expr", &[]), move || {
                let set_expr = set_expr.clone();
                ui.ask.set(Some(crate::dialog::Ask::input(
                    ui.now("bound-edit-expr", &[]),
                    ui.now("bound-expr", &[]),
                    expr.get_value(),
                    ui.now("image-use-address-ok", &[]),
                    move |v: String| {
                        let v = v.trim().to_string();
                        if !v.is_empty() {
                            set_expr(v)
                        }
                    },
                )));
            })
            .icon(icons::code),
        );
        open(ui, &e, items);
    };
    let menu = std::sync::Arc::new(menu);
    let menu_b = menu.clone();
    view! {
        <div class="field image-tile-field is-bound" data-role=if kind == MediaKind::Image { "bound-image" } else { "bound-media" }>
            <div class="image-tile-head">
                <span class="label" title=help.map(|h| ui.t(h))>{ui.t(label)}</span>
                {optim}
            </div>
            <div class="image-tile-row">
                {move || {
                    let (b, value) = state.get();
                    let url = (!value.is_empty()).then(|| crate::library::thumb_src(&base, &value));
                    let name = if value.is_empty() { ui.now(by_kind(kind, "image-none"), &[]) } else { file_name(&value) };
                    let binding = b.as_ref().map(|b| b.binding.clone());
                    let writable = binding.is_some();
                    // Média choisi : écrit dans la donnée.
                    let pick = move || {
                        let Some(binding) = binding.clone() else { return };
                        let write = move |url: String| {
                            ed.apply(ui, Command::SetBound { binding: binding.clone(), value: url }, false);
                        };
                        if kind == MediaKind::Image {
                            crate::library::pick_image(ui, crate::library::media_shelf(ed), write);
                        } else {
                            crate::library::pick_kind(ui, kind, write);
                        }
                    };
                    let (pick1, pick2) = (pick.clone(), pick.clone());
                    let pill = match b.as_ref().map(|b| &b.binding) {
                        Some(b) => pill(ed, b),
                        None => computed_pill(ui),
                    };
                    let title = value.clone();
                    let m = menu.clone();
                    view! {
                        <button type="button" class="image-tile" title=ui.t(if writable { by_kind(kind, "bound-image-tile-help") } else { "bound-computed-help" })
                            aria-label=ui.t(choose_key(kind)) disabled=!writable
                            on:click=move |_| pick1()
                            on:contextmenu=move |e| { e.prevent_default(); m(e) }>
                            {media_thumb(kind, url, value.clone())}
                        </button>
                        <span class="image-tile-text">
                            <span class="image-tile-name" title=title>{name}</span>
                            {pill}
                        </span>
                        {writable.then(|| view! {
                            <button type="button" class="btn btn--small" data-action="bound-replace" on:click=move |_| pick2()>{ui.t("image-replace")}</button>
                        })}
                    }
                }}
                {bind}
                {move || {
                    let (b, _) = state.get();
                    let tip = b.as_ref().map(|b| ui.now("bound-linked-to", &[("label", label_of(ed, &b.binding))]))
                        .unwrap_or_else(|| ui.now("bound-computed-help", &[]));
                    let tip2 = tip.clone();
                    let m = menu_b.clone();
                    view! {
                        <button type="button" class="icon-btn icon-btn--small bind-btn is-on bound-link" data-action="bound-menu"
                            title=tip aria-label=tip2 on:click=move |e| m(e)>{icons::link()}</button>
                    }
                }}
            </div>
        </div>
    }
    .into_any()
}

/// Clé d'un texte propre au genre de média (« image » remplacé par « video » ou « audio » : clés
/// `bound-unlink-keep-video`, `video-none`…).
pub fn by_kind(kind: MediaKind, key: &'static str) -> &'static str {
    match (kind, key) {
        (MediaKind::Animation | MediaKind::Model, "bound-unlink-keep") => "bound-unlink-keep-file",
        (MediaKind::Animation | MediaKind::Model, "image-none") => "file-none",
        (MediaKind::Animation | MediaKind::Model, "bound-image-tile-help") => {
            "bound-file-tile-help"
        }
        (MediaKind::Video, "bound-unlink-keep") => "bound-unlink-keep-video",
        (MediaKind::Audio, "bound-unlink-keep") => "bound-unlink-keep-audio",
        (MediaKind::Video, "image-none") => "video-none",
        (MediaKind::Audio, "image-none") => "audio-none",
        (MediaKind::Video, "bound-image-tile-help") => "bound-video-tile-help",
        (MediaKind::Audio, "bound-image-tile-help") => "bound-audio-tile-help",
        (MediaKind::Video, "image-tile-help") => "video-tile-help",
        (MediaKind::Video, "image-remove") => "video-remove",
        _ => key,
    }
}

/// Libellé du choix d'un média de ce genre.
pub fn choose_key(kind: MediaKind) -> &'static str {
    match kind {
        MediaKind::Video => "picker-choose-video",
        MediaKind::Audio => "picker-choose-audio",
        MediaKind::Animation => "block-lottie-choose",
        MediaKind::Model => "model-choose",
        _ => "picker-choose-image",
    }
}

/// Vignette d'un média dans un réglage : l'image, une image tirée du film, l'icône d'un son.
pub fn media_thumb(kind: MediaKind, url: Option<String>, key: String) -> AnyView {
    match (kind, url) {
        (MediaKind::Video, Some(u)) => {
            view! { <crate::mediaplay::VideoThumb src=u key=key/> }.into_any()
        }
        (MediaKind::Video, None) => icons::video(),
        (MediaKind::Audio, _) => icons::audio(),
        (MediaKind::Animation, _) => icons::sparkle(),
        (MediaKind::Model, _) => icons::cube(),
        (_, Some(u)) => view! { <img src=u alt="" draggable="false"/> }.into_any(),
        (_, None) => icons::image(),
    }
}

/// Texte d'un attribut relié (texte alternatif, titre, adresse d'un cadre…), D-229 étendu le
/// 13/12/2026 : la valeur réelle du contenu affiché avec la pastille de sa donnée, jamais
/// l'expression. Reliée à un champ (ou une donnée, une propriété) : modifiable ici, écrite là où
/// elle est rangée (`SetBound`) ; calculée : en lecture, l'expression derrière le menu. Menu :
/// détacher en gardant le texte, modifier l'expression.
#[allow(clippy::too_many_arguments)]
pub fn text(
    ui: Ui,
    ed: Ed,
    at: Target,
    name: &'static str,
    label: String,
    expr: String,
    set_expr: impl Fn(String) + Clone + Send + Sync + 'static,
    set_literal: impl Fn(String) + Clone + Send + Sync + 'static,
) -> AnyView {
    let at = StoredValue::new(at);
    let expr = StoredValue::new(expr);
    let state = Memo::new(move |_| {
        let b = at.with_value(|a| bound_of(ed, a, name));
        let value = b
            .as_ref()
            .map(|b| b.value.clone())
            .or_else(|| at.with_value(|a| shown_of(ed, a, name)))
            .unwrap_or_default();
        (b, value)
    });
    let menu = move |e: leptos::ev::MouseEvent| {
        use crate::ctxmenu::{CtxItem, open};
        let (_, value) = state.get_untracked();
        let mut items = Vec::new();
        if let Some(Binding {
            source: Source::Entry { folder, file } | Source::EntryItem { folder, file },
            ..
        }) = state.get_untracked().0.map(|b| b.binding)
        {
            items.push(
                CtxItem::new(ui.now("cms-open-entry", &[]), move || {
                    ui.goto_entry.set(Some((folder.clone(), file.clone())));
                    ui.tab(crate::Tab::Cms);
                })
                .icon(icons::external),
            );
        }
        let set_literal = set_literal.clone();
        let v2 = value.clone();
        let mut unlink = CtxItem::new(ui.now("bound-unlink-keep-text", &[]), move || {
            set_literal(v2.clone())
        })
        .icon(icons::unlink);
        if !items.is_empty() {
            unlink = unlink.sep();
        }
        items.push(unlink);
        let set_expr = set_expr.clone();
        items.push(
            CtxItem::new(ui.now("bound-edit-expr", &[]), move || {
                let set_expr = set_expr.clone();
                ui.ask.set(Some(crate::dialog::Ask::input(
                    ui.now("bound-edit-expr", &[]),
                    ui.now("bound-expr", &[]),
                    expr.get_value(),
                    ui.now("image-use-address-ok", &[]),
                    move |v: String| {
                        let v = v.trim().to_string();
                        if !v.is_empty() {
                            set_expr(v)
                        }
                    },
                )));
            })
            .icon(icons::code),
        );
        open(ui, &e, items);
    };
    let menu = std::sync::Arc::new(menu);
    view! {
        <div class="field" data-role="bound-text" data-attr=name>
            <span class="label">{label.clone()}</span>
            <div class="bound-line">
                {move || {
                    let (b, value) = state.get();
                    let pill_v = match b.as_ref().map(|b| &b.binding) {
                        Some(x) => pill(ed, x),
                        None => computed_pill(ui),
                    };
                    let tip = value.clone();
                    match b.map(|b| b.binding) {
                        // Reliée : la valeur réelle, modifiée ici, écrite là où elle est rangée.
                        Some(binding) => view! {
                            {pill_v}
                            <input class="bound-input" prop:value=value aria-label=label.clone() title=ui.t("bound-text-help")
                                on:change=move |e| ed.apply(ui, Command::SetBound { binding: binding.clone(), value: event_target_value(&e) }, false)/>
                        }.into_any(),
                        None => view! {
                            {pill_v}
                            <span class="bound-resolved" title=tip>{value}</span>
                        }.into_any(),
                    }
                }}
                {move || {
                    let m = menu.clone();
                    view! {
                        <button type="button" class="icon-btn icon-btn--small bind-btn is-on bound-link" data-action="bound-menu"
                            title=ui.t("bound-text-menu") aria-label=ui.t("bound-text-menu") on:click=move |e| m(e)>{icons::link()}</button>
                    }
                }}
            </div>
        </div>
    }
    .into_any()
}

/// Expression entière d'une valeur (`{{ item.data.title }}` → `item.data.title`), sinon la valeur.
pub fn whole_expr(v: &str) -> String {
    v.trim()
        .strip_prefix("{{")
        .and_then(|r| r.strip_suffix("}}"))
        .map(|e| e.trim().to_string())
        .filter(|e| !e.contains("{{"))
        .unwrap_or_else(|| v.to_string())
}

/// Valeur écrite d'après une expression choisie (sans accolades : remise dans `{{ }}`).
pub fn braced(e: String) -> String {
    if e.contains("{{") || e.contains("{%") {
        e
    } else {
        format!("{{{{ {e} }}}}")
    }
}

/// Valeur affichée d'un attribut calculé (lien, attribut écrit avec des données) : en clair, sous
/// le réglage (D-229).
pub fn resolved(ed: Ed, at: Target, name: String) -> AnyView {
    view! {
        {move || shown_of(ed, &at, &name).filter(|v| !v.is_empty()).map(|v| {
            let tip = v.clone();
            view! { <span class="bound-resolved" title=tip>{v}</span> }
        })}
    }
    .into_any()
}
