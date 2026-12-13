//! Panneau Ressources (D-209, vocabulaire de Framer, audit 10.5) : composants, médias et styles du
//! site en trois vues d'un même panneau ; ou, réglage « Ressources séparées » du menu Panneaux,
//! trois panneaux : Composants, Ressources (médias), Styles.
//!
//! Vue Styles : styles de texte (clic : suivis par le calque choisi) et couleurs du site (clic :
//! couleur du texte du calque choisi ; clic droit : fond, bordure, copier). Leur gestion reste dans
//! Réglages › Styles.

use crate::dock::Dock;
use crate::editor::Ed;
use crate::{Ui, icons};
use leptos::prelude::*;
use revel_edit::Command;
use revel_edit::textstyles as ts;

/// Vue du panneau Ressources réuni.
#[derive(Clone, Copy, PartialEq, Eq)]
enum View {
    Components,
    Media,
    Styles,
}

impl View {
    const ALL: [View; 3] = [View::Components, View::Media, View::Styles];

    fn id(self) -> &'static str {
        match self {
            View::Components => "components",
            View::Media => "media",
            View::Styles => "styles",
        }
    }

    fn key(self) -> &'static str {
        match self {
            View::Components => "panel-components",
            View::Media => "panel-media",
            View::Styles => "panel-site-styles",
        }
    }

    fn parse(s: &str) -> View {
        View::ALL
            .into_iter()
            .find(|v| v.id() == s)
            .unwrap_or(View::Components)
    }
}

/// Montre un média dans le panneau Ressources (vue Médias), ligne mise en évidence. Contextes lus
/// à la création (le menu qui l'appelle n'a pas de propriétaire réactif).
pub fn media_revealer() -> impl Fn(&str) + Clone + Send + Sync + 'static {
    let dock = use_context::<Dock>();
    let view = use_context::<AssetsView>();
    let ask = use_context::<MediaReveal>();
    move |url: &str| reveal_media(dock, view, ask, url)
}

/// Média à montrer, demandé par « Show in media » (adresse, numéro de demande) : le panneau Médias
/// ouvre son dossier, retire la recherche et les filtres qui le cachent, puis le fait défiler
/// jusqu'à lui (demande du 13/12/2026 : rien ne se passait pour un fichier rangé dans un dossier).
#[derive(Clone, Copy)]
pub struct MediaReveal(pub RwSignal<Option<(String, u32)>>);

impl MediaReveal {
    pub fn provide() {
        provide_context(MediaReveal(RwSignal::new(None)));
    }
}

fn reveal_media(dock: Option<Dock>, view: Option<AssetsView>, ask: Option<MediaReveal>, url: &str) {
    if let Some(dock) = dock {
        dock.layout.update(|l| l.open(crate::dock::PanelId::Assets));
    }
    if let Some(v) = view {
        v.0.set(View::Media);
        crate::pref_set("assets.view", View::Media.id());
    }
    if let Some(a) = ask {
        let n = a.0.with_untracked(|r| r.as_ref().map_or(0, |r| r.1)) + 1;
        a.0.set(Some((url.to_string(), n)));
    } else {
        flash_media(url.to_string(), 0);
    }
}

/// Ligne du média dans la grille des médias : défilement jusqu'à elle, éclair ; la grille peut
/// n'être pas encore à jour (panneau ouvert, dossier changé, liste en lecture) : nouvel essai toutes
/// les 100 ms, 2 s au plus.
pub fn flash_media(url: String, tries: u32) {
    let sel = format!(
        ".assets-view[data-zone=\"assets\"] [data-url=\"{}\"]",
        url.replace('"', "\\\"")
    );
    set_timeout(
        move || {
            if let Ok(Some(el)) = document().query_selector(&sel) {
                let opts = web_sys::ScrollIntoViewOptions::new();
                opts.set_block(web_sys::ScrollLogicalPosition::Center);
                el.scroll_into_view_with_scroll_into_view_options(&opts);
                let _ = el.class_list().add_1("is-flash");
                set_timeout(
                    move || {
                        let _ = el.class_list().remove_1("is-flash");
                    },
                    std::time::Duration::from_millis(1200),
                );
            } else if tries < 20 {
                flash_media(url, tries + 1);
            }
        },
        std::time::Duration::from_millis(100),
    );
}

/// Vue choisie, partagée (menu, touche « . »).
#[derive(Clone, Copy)]
pub struct AssetsView(RwSignal<View>);

impl AssetsView {
    pub fn provide() {
        let v = View::parse(&crate::pref_get("assets.view").unwrap_or_default());
        provide_context(AssetsView(RwSignal::new(v)));
    }
}

/// Panneau Ressources : trois vues, ou médias seuls (ressources séparées).
#[component]
pub fn Assets() -> impl IntoView {
    let ui = expect_context::<Ui>();
    let dock = expect_context::<Dock>();
    let view = use_context::<AssetsView>()
        .map(|v| v.0)
        .unwrap_or_else(|| RwSignal::new(View::Components));
    let individual = Memo::new(move |_| dock.layout.with(|l| l.individual_assets));
    move || {
        if individual.get() {
            return view! { <div class="assets-view" data-zone="assets"><crate::library::Media/></div> }.into_any();
        }
        view! {
            <div class="assets">
                <div class="segmented segmented--fill assets-switch" role="tablist" aria-label=ui.t("panel-assets")>
                    {View::ALL.into_iter().map(|v| view! {
                        <button type="button" role="tab" data-view=v.id()
                            class:is-on=move || view.get() == v
                            aria-selected=move || (view.get() == v).to_string()
                            on:click=move |_| if view.get_untracked() != v { view.set(v); crate::pref_set("assets.view", v.id()); }>
                            {ui.t(v.key())}
                        </button>
                    }).collect_view()}
                </div>
                // Les trois vues restent montées (recherche, dossier, filtres gardés d'une vue à
                // l'autre), comme les panneaux.
                <div class="assets-view" data-zone="components" class:is-off=move || view.get() != View::Components><crate::library::Components/></div>
                <div class="assets-view" data-zone="assets" class:is-off=move || view.get() != View::Media><crate::library::Media/></div>
                <div class="assets-view" data-zone="site-styles" class:is-off=move || view.get() != View::Styles><SiteStyles/></div>
            </div>
        }
        .into_any()
    }
}

/// Panneau Composants (ressources séparées).
#[component]
pub fn ComponentsPanel() -> impl IntoView {
    view! { <div class="assets-view" data-zone="components"><crate::library::Components/></div> }
}

/// Panneau Styles du site (ressources séparées).
#[component]
pub fn SiteStylesPanel() -> impl IntoView {
    view! { <div class="assets-view" data-zone="site-styles"><SiteStyles/></div> }
}

/// Une ligne de style de texte : classe, nom, tailles par largeur, aperçu « Aa ».
#[derive(Clone, PartialEq)]
struct StyleRow {
    class: String,
    name: String,
    sizes: String,
    sample: String,
}

/// Taille lisible dans une ligne : `18px` → `18` ; `clamp(18px, 1.6vw, 21px)` → `18–21`.
fn short_size(v: &str) -> String {
    let v = v.trim();
    if let Some(inner) = v.strip_prefix("clamp(").and_then(|x| x.strip_suffix(')')) {
        let parts: Vec<&str> = inner.split(',').map(str::trim).collect();
        if let [min, _, max] = parts.as_slice() {
            return format!(
                "{}–{}",
                min.trim_end_matches("px"),
                max.trim_end_matches("px")
            );
        }
    }
    v.trim_end_matches("px").to_string()
}

/// Styles de texte et couleurs du site.
#[component]
fn SiteStyles() -> impl IntoView {
    let ui = expect_context::<Ui>();
    let ed = expect_context::<Ed>();
    let base = crate::library::canvas_base(ui, &ui.site_path().unwrap_or_default());
    let styles = Memo::new(move |_| {
        ed.doc.with(|d| {
            let Some(d) = d.as_ref() else {
                return Vec::new();
            };
            d.settings
                .text_styles
                .iter()
                .map(|t| {
                    let get = |p: &str| ts::effective(d, &t.class, None, p).map(|x| x.0);
                    // Aperçu : police, graisse, casse et style du site ; taille ramenée à la ligne.
                    let sample = [
                        "font-family",
                        "font-weight",
                        "font-style",
                        "text-transform",
                        "letter-spacing",
                    ]
                    .iter()
                    .filter_map(|p| get(p).map(|v| format!("{p}: {v};")))
                    .collect::<String>();
                    let px = get("font-size")
                        .and_then(|v| {
                            v.trim()
                                .strip_suffix("px")
                                .and_then(|n| n.parse::<f64>().ok())
                        })
                        .unwrap_or(16.0);
                    let shown = (px * 0.45).clamp(11.0, 22.0).round();
                    StyleRow {
                        class: t.class.clone(),
                        name: t.name.clone(),
                        sizes: ts::sizes(d, &t.class)
                            .iter()
                            .map(|s| short_size(s))
                            .collect::<Vec<_>>()
                            .join(" · "),
                        sample: format!("{sample} font-size: {shown}px;"),
                    }
                })
                .collect::<Vec<_>>()
        })
    });
    let colors = Memo::new(move |_| {
        ed.doc.with(|d| {
            d.as_ref()
                .map(crate::sitecolors::colors)
                .unwrap_or_default()
        })
    });
    // Style suivi par le calque choisi : ligne marquée.
    let current = Memo::new(move |_| {
        let (_, node) = ed.selected_node()?;
        ed.doc.with(|d| {
            let d = d.as_ref()?;
            ts::style_of(d, &ts::node_classes(&node)).map(|t| t.class.clone())
        })
    });
    let css = move || {
        let b = base.get().unwrap_or_default();
        ed.doc.with(|d| {
            d.as_ref()
                .map(|d| crate::textstyles::preview_css(d, &b))
                .unwrap_or_default()
        })
    };
    let need_layer = move || {
        ui.fail(revel_protocol::Failure::new("assets-select-layer"));
    };
    let follow = move |class: Option<String>| {
        let Some(t) = ed.selected_target() else {
            return need_layer();
        };
        let cmds = ed
            .doc
            .with_untracked(|d| d.as_ref().map(|d| ts::apply(d, &t, class.as_deref())))
            .unwrap_or_default();
        if !cmds.is_empty() {
            ed.apply(ui, Command::Batch { commands: cmds }, false);
        }
    };
    let paint = move |prop: &'static str, var: String| {
        let Some((at, node)) = ed.selected_node() else {
            return need_layer();
        };
        ed.set_props(
            ui,
            at,
            node,
            vec![(prop.to_string(), Some(format!("var({var})")))],
        );
    };
    let manage = move |part: &'static str| {
        ui.tab(crate::Tab::Settings(crate::Section::Styles));
        set_timeout(
            move || crate::site::scroll_to_part(part),
            std::time::Duration::from_millis(250),
        );
    };
    let style_menu = move |e: leptos::ev::MouseEvent, class: String| {
        use crate::ctxmenu::{CtxItem, open};
        e.prevent_default();
        let has = ed.selected_target().is_some();
        let c2 = class.clone();
        let followed = current.get_untracked().as_deref() == Some(class.as_str());
        let mut items = vec![
            CtxItem::new(ui.now("assets-style-apply", &[]), move || {
                follow(Some(c2.clone()))
            })
            .icon(icons::text)
            .disabled(!has),
        ];
        if followed {
            items.push(
                CtxItem::new(ui.now("textstyle-detach", &[]), move || follow(None)).disabled(!has),
            );
        }
        items.push(
            CtxItem::new(ui.now("assets-manage", &[]), move || manage("text-styles"))
                .icon(icons::settings)
                .sep(),
        );
        open(ui, &e, items);
    };
    let color_menu = move |e: leptos::ev::MouseEvent, var: String, value: String| {
        use crate::ctxmenu::{CtxItem, open};
        e.prevent_default();
        let has = ed.selected_target().is_some();
        let (a, b, c) = (var.clone(), var.clone(), var.clone());
        let v2 = var.clone();
        let items = vec![
            CtxItem::new(ui.now("assets-color-text", &[]), move || {
                paint("color", a.clone())
            })
            .icon(icons::text)
            .disabled(!has),
            CtxItem::new(ui.now("assets-color-background", &[]), move || {
                paint("background-color", b.clone())
            })
            .disabled(!has),
            CtxItem::new(ui.now("assets-color-border", &[]), move || {
                paint("border-color", c.clone())
            })
            .disabled(!has),
            CtxItem::new(ui.now("assets-copy-var", &[]), move || {
                crate::api::copy_text(&format!("var({v2})"))
            })
            .icon(icons::copy)
            .note(format!("var({var})"))
            .sep(),
            CtxItem::new(ui.now("assets-copy-value", &[]), move || {
                crate::api::copy_text(&value)
            })
            .icon(icons::copy),
            CtxItem::new(ui.now("assets-manage", &[]), move || manage("colors"))
                .icon(icons::settings)
                .sep(),
        ];
        open(ui, &e, items);
    };
    view! {
        <div class="panel-list site-styles">
            <style>{css}</style>
            <div class="list-scroll">
                <div class="assets-sub">
                    <span>{ui.t("textstyles-title")}</span>
                    <button type="button" class="assets-manage" title=ui.t("assets-manage-help") on:click=move |_| manage("text-styles")>
                        {ui.t("assets-manage")}{icons::external()}
                    </button>
                </div>
                {move || styles.with(Vec::is_empty).then(|| view! { <p class="assets-empty">{ui.t("assets-no-text-styles")}</p> })}
                <For each=move || styles.get() key=|r| (r.class.clone(), r.name.clone(), r.sizes.clone(), r.sample.clone()) let(r)>
                    {
                        let class = r.class.clone();
                        let c1 = class.clone();
                        let c2 = class.clone();
                        let on = Memo::new(move |_| current.with(|c| c.as_deref() == Some(c1.as_str())));
                        view! {
                            <button type="button" class="list-row asset-style" data-style=class.clone()
                                class:is-on=on
                                title=ui.t("assets-style-help")
                                on:click=move |_| follow(Some(class.clone()))
                                on:contextmenu=move |e| style_menu(e, c2.clone())>
                                <span class="asset-style-aa ts-sample" style=r.sample.clone() aria-hidden="true">"Aa"</span>
                                <span class="list-label">{r.name.clone()}</span>
                                <span class="asset-meta">{r.sizes.clone()}</span>
                            </button>
                        }
                    }
                </For>
                <div class="assets-sub">
                    <span>{ui.t("assets-colors")}</span>
                    <button type="button" class="assets-manage" title=ui.t("assets-manage-help") on:click=move |_| manage("colors")>
                        {ui.t("assets-manage")}{icons::external()}
                    </button>
                </div>
                {move || colors.with(Vec::is_empty).then(|| view! { <p class="assets-empty">{ui.t("assets-no-colors")}</p> })}
                <For each=move || colors.get() key=|c| c.clone() let((var, light, _dark))>
                    {
                        let (v1, v2) = (var.clone(), var.clone());
                        let value = light.clone();
                        let label = crate::sitecolors::label(&var);
                        let hex = crate::sitecolors::hex(&light);
                        view! {
                            <button type="button" class="list-row asset-color" data-color=var.clone()
                                title=ui.t("assets-color-help")
                                on:click=move |_| paint("color", v1.clone())
                                on:contextmenu=move |e| color_menu(e, v2.clone(), value.clone())>
                                <span class="asset-swatch ts-swatch" style=format!("background: var({var}, {light})") aria-hidden="true"></span>
                                <span class="list-label">{label}</span>
                                <span class="asset-meta">{hex}</span>
                            </button>
                        }
                    }
                </For>
            </div>
        </div>
    }
}
