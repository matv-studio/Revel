//! Site ouvert : vues (éditeur, CMS, localisation, paramètres) et rubriques des paramètres.

use crate::{Route, Section, Tab, Ui, api, icons};
use leptos::prelude::*;
use leptos::task::spawn_local;
use revel_protocol::{BuildEvent, BuildPhase, BuildSummary, Failure, SiteSummary};
use wasm_bindgen::JsCast;

/// Vues d'un site. L'éditeur, une fois ouvert, reste en place (caché) pendant que les autres
/// vues sont affichées : on y revient sans recharger le canevas.
#[component]
pub fn SiteView(site: SiteSummary) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tab = Memo::new(move |_| match ui.route.get() {
        Route::Site { tab, .. } => tab,
        _ => Tab::Editor,
    });
    // Sens du passage d'un espace à l'autre (ordre des onglets) : animation de la vue.
    let order = |t: Tab| match t {
        Tab::Editor => 0,
        Tab::Cms => 1,
        Tab::Locales => 2,
        Tab::Map => 3,
        Tab::Settings(_) => 4,
    };
    let dir = Memo::new(move |prev: Option<&(i32, i32, bool)>| {
        let now = order(tab.get());
        let before = prev.map_or(now, |p| p.0);
        (now, if now < before { -1 } else { 1 }, now != before)
    });
    // Rubrique des paramètres changée : sans animation (même espace).
    let quiet = move || !dir.with_untracked(|d| d.2);
    // Aperçu fermé quand on change d'espace.
    Effect::new(move |prev: Option<i32>| {
        let now = order(tab.get());
        if prev.is_some_and(|p| p != now) {
            ui.preview.set(None);
        }
        now
    });
    on_cleanup(move || ui.preview.set(None));
    let editor_seen = RwSignal::new(false);
    Effect::new(move |_| {
        if tab.get() == Tab::Editor {
            editor_seen.set(true);
        }
    });
    let s_editor = site.clone();
    let site = StoredValue::new(site);
    view! {
        <div class="site-view" style=move || format!("--view-dir:{}", dir.get().1)>
            <Show when=move || editor_seen.get()>
                <div class="view-pane view-pane--editor" class:is-hidden=move || tab.get() != Tab::Editor>
                    <crate::editor::Editor site=s_editor.clone()/>
                </div>
            </Show>
            <Show when=move || ui.preview.with(Option::is_some)>
                <PreviewPane site=site.get_value()/>
            </Show>
            {move || match tab.get() {
                Tab::Editor => ().into_any(),
                Tab::Cms => view! { <div class="view-pane"><crate::cms::CmsView site=site.get_value()/></div> }.into_any(),
                Tab::Locales => view! { <div class="view-pane view-pane--scroll"><crate::locales::Locales site=site.get_value()/></div> }.into_any(),
                Tab::Map => view! { <div class="view-pane"><crate::sitemap::SiteMap site=site.get_value()/></div> }.into_any(),
                Tab::Settings(sec) => view! { <div class="view-pane" class:is-quiet=quiet()><SiteSettings site=site.get_value() section=sec/></div> }.into_any(),
            }}
        </div>
    }
}

/// Largeur de l'aperçu (`None` : toute la place), libellé, icône.
type PreviewSize = (Option<u32>, &'static str, fn() -> AnyView);

/// Aperçu du site dans l'espace de travail : la page comme elle sera publiée (scripts actifs),
/// largeur d'écran au choix, rechargement, ouverture dans une fenêtre, fermeture (Échap).
#[component]
fn PreviewPane(site: SiteSummary) -> impl IntoView {
    let ui = expect_context::<Ui>();
    // Largeur : `None` toute la place, sinon tablette ou mobile.
    let width = RwSignal::new(None::<u32>);
    let reload = RwSignal::new(0u32);
    // Composant seul (D-143) : comme sur son canevas (largeur du cadre, zoom), centré ; hauteur
    // envoyée par la page de l'aperçu.
    let comp = move || {
        ui.preview.with(|p| {
            p.as_ref()
                .is_some_and(|p| p.1.starts_with("/__revel/component/"))
        })
    };
    let comp_h = RwSignal::new(240.0f64);
    let url = move || {
        ui.preview
            .get()
            .map(|(base, page)| format!("{base}{}", page.trim_start_matches('/')))
            .unwrap_or_default()
    };
    // Adresse montrée : la page, ou « Composant · nom » pour un composant seul.
    let page = move || {
        let p = ui.preview.get().map(|p| p.1).unwrap_or_default();
        match p.strip_prefix("/__revel/component/?component=") {
            Some(rest) => {
                let id = rest.split('&').next().unwrap_or_default();
                let id = js_sys::decode_uri_component(id)
                    .ok()
                    .and_then(|v| v.as_string())
                    .unwrap_or_default();
                ui.now("preview-component", &[("name", id)])
            }
            None => p,
        }
    };
    let on_key = window_event_listener(leptos::ev::keydown, move |e: web_sys::KeyboardEvent| {
        if e.key() == "Escape" && ui.ask.with_untracked(Option::is_none) {
            ui.preview.set(None);
        }
    });
    on_cleanup(move || on_key.remove());
    // Lien vers un autre site en nouvel onglet (cadre de l'aperçu) : navigateur du système.
    let on_msg = window_event_listener(leptos::ev::message, move |e: web_sys::MessageEvent| {
        let d = e.data();
        let get = |k: &str| {
            js_sys::Reflect::get(&d, &k.into())
                .ok()
                .and_then(|v| v.as_string())
        };
        if get("type").as_deref() == Some("stage")
            && let Some(h) = js_sys::Reflect::get(&d, &"h".into())
                .ok()
                .and_then(|v| v.as_f64())
        {
            comp_h.set(h.max(40.0));
            return;
        }
        if get("type").as_deref() == Some("open-external")
            && let Some(url) =
                get("url").filter(|u| u.starts_with("https://") || u.starts_with("http://"))
        {
            leptos::task::spawn_local(async move {
                if let Err(err) = api::open_external(&url).await {
                    ui.fail(err);
                }
            });
        }
    });
    on_cleanup(move || on_msg.remove());
    let site = StoredValue::new(site);
    let in_window = move |_| {
        let s = site.get_value();
        let env = ui.preview_environment(&s);
        let p = page();
        leptos::task::spawn_local(async move {
            match api::preview(&s.path, &env, Some(&p)).await {
                Ok(_) => ui.preview.set(None),
                Err(e) => ui.fail(e),
            }
        });
    };
    let sizes: [PreviewSize; 3] = [
        (None, "editor-bp-desktop-short", icons::desktop),
        (Some(768), "preview-tablet", icons::tablet),
        (Some(390), "preview-mobile", icons::mobile),
    ];
    view! {
        <div class="preview-pane" role="region" aria-label=ui.t("preview-open")>
            <div class="preview-bar">
                <span class="preview-title">{icons::play()}<span>{ui.t("preview-open")}</span><span class="muted path">{move || {
                    let p = page();
                    match revel_model::template_of(&p) {
                        Some(id) => ui.now("cms-template-page", &[("name", crate::pagetree::label_of(id))]),
                        None => p,
                    }
                }}</span></span>
                <div class="segmented" role="group">
                    {sizes.into_iter().map(|(w, key, icon)| view! {
                        <button class:is-on=move || width.get() == w title=move || match w {
                                Some(px) => format!("{} · {px} px", ui.tx(key, &[])),
                                None => ui.tx(key, &[]),
                            }
                            aria-label=ui.t(key) on:click=move |_| width.set(w)>{icon()}</button>
                    }).collect_view()}
                </div>
                <span class="toolbar-spacer"></span>
                <button class="icon-btn" data-action="preview-reload" title=ui.t("preview-reload") aria-label=ui.t("preview-reload")
                    on:click=move |_| reload_frame(reload)>{icons::reset()}</button>
                <button class="icon-btn" title=move || format!("{} ({})", ui.tx("preview-window", &[]), ui.tx("key-preview-window", &[]))
                    aria-label=ui.t("preview-window") on:click=in_window>{icons::external()}</button>
                <button class="btn" title=ui.t("preview-close-help") on:click=move |_| ui.preview.set(None)>{icons::close()}{ui.t("preview-close")}</button>
            </div>
            <div class="preview-stage" class:is-device=move || width.get().is_some() && !comp() class:is-comp=comp>
                {move || {
                    let _ = reload.get();
                    if comp() {
                        let (w0, k) = ui.comp_view.get_untracked().unwrap_or((1280.0, 0.75));
                        let w = width.get().map(f64::from).unwrap_or(w0);
                        return view! {
                            <div class="preview-comp" style=move || format!("width:{:.0}px;height:{:.0}px", w * k, comp_h.get() * k)>
                                <iframe class="preview-frame preview-frame--comp" title=ui.t("preview-open") src=url()
                                    style=move || format!("width:{w:.0}px;height:{:.0}px;transform:scale({k})", comp_h.get())></iframe>
                            </div>
                        }.into_any();
                    }
                    view! {
                        <iframe class="preview-frame" title=ui.t("preview-open") src=url()
                            style=move || width.get().map(|w| format!("width:{w}px")).unwrap_or_default()></iframe>
                    }.into_any()
                }}
            </div>
        </div>
    }
}

/// « Recharger » de l'aperçu : la page affichée dans le cadre (celle où l'on a navigué) se recharge
/// elle-même à la demande ; un cadre qui ne répond pas (page sans le script de l'aperçu) est
/// recréé. Un cadre refait par l'interface avec la même adresse ne se rechargeait pas (l'élément
/// était réutilisé, rien ne bougeait).
fn reload_frame(reload: RwSignal<u32>) {
    use wasm_bindgen::JsCast;
    let frame = document()
        .query_selector(".preview-stage iframe")
        .ok()
        .flatten()
        .and_then(|f| f.dyn_into::<web_sys::HtmlIFrameElement>().ok());
    let Some(f) = frame else {
        reload.update(|n| *n += 1);
        return;
    };
    match f.content_window() {
        Some(w) => {
            let msg = js_sys::Object::new();
            let _ = js_sys::Reflect::set(&msg, &"revel".into(), &1.into());
            let _ = js_sys::Reflect::set(&msg, &"type".into(), &"reload".into());
            let _ = w.post_message(&msg, "*");
        }
        None => {
            if let Some(src) = f.get_attribute("src") {
                let _ = f.set_attribute("src", &src);
            }
        }
    }
}

/// Rubriques des paramètres : (rubrique, libellé, étape prévue si pas encore disponible).
/// Cinq rubriques : les réglages proches sur une même page (polices dans Général).
pub(crate) const SECTIONS: &[(Section, &str, Option<u8>)] = &[
    (Section::General, "settings-general", None),
    (Section::Styles, "settings-styles", None),
    (Section::Publish, "settings-publish", None),
    (Section::Menus, "settings-navigation", None),
    (Section::Versions, "settings-versions", None),
];

/// Rubrique qui affiche une partie des réglages : général avec référencement et formulaires,
/// publication avec export, navigation (menus) avec redirections.
fn group_of(s: Section) -> Section {
    match s {
        // Code du site : réglage du site, pas de la publication (audit § 5, D-210).
        Section::Seo | Section::Forms | Section::SiteInfo | Section::Code => Section::General,
        Section::Export => Section::Publish,
        Section::Redirects => Section::Menus,
        x => x,
    }
}

/// Parties de chaque rubrique : (clé, titre, présentation).
fn parts_of(group: Section) -> &'static [(&'static str, &'static str, &'static str)] {
    match group {
        Section::General => &[
            ("general", "settings-general", "settings-general-lead"),
            ("site-info", "siteinfo-title", "siteinfo-help"),
            ("seo", "settings-seo", "settings-seo-lead"),
            ("forms", "settings-forms", "forms-help"),
            ("code", "settings-code", "code-help"),
        ],
        // Tailles retirées (D-207) : les styles de texte en tiennent lieu.
        Section::Styles => &[
            ("text-styles", "textstyles-title", "textstyles-help"),
            ("colors", "colors-title", "colors-help"),
            ("fonts", "settings-fonts", "fonts-help"),
            ("classes", "convert-part-title", "convert-part-help"),
        ],
        Section::Publish => &[
            ("publish", "settings-publish", "settings-publish-lead"),
            ("export", "export-title", "export-lead"),
            ("template", "template-save-title", "template-save-lead"),
        ],
        Section::Versions => &[("versions", "settings-versions", "versions-help")],
        _ => &[
            ("site-menus", "sitemenus-title", "sitemenus-help"),
            ("menus", "settings-menus", "menus-help"),
            ("redirects", "settings-redirects", "redirects-help"),
        ],
    }
}

/// Une partie des paramètres : titre et présentation à gauche, réglages à droite (D-104).
pub(crate) fn settings_part(
    ui: Ui,
    key: &'static str,
    title: &'static str,
    lead: &'static str,
    body: AnyView,
) -> AnyView {
    view! {
        <section class="settings-sub" data-sub=key id=format!("set-{key}")>
            // Présentation de la partie en info-bulle (aucune phrase d'explication affichée, D-124).
            <header class="settings-sub-head">
                <h2>{ui.t(title)}<span class="settings-sub-info" title=ui.t(lead) aria-label=ui.t(lead) role="img">{crate::icons::info()}</span></h2>
            </header>
            <div class="settings-sub-body">{body}</div>
        </section>
    }
    .into_any()
}

/// Partie des paramètres montrée en haut de la zone qui défile (rubrique en cours d'un rail) ;
/// parties vides (rien à régler) retirées du rail.
pub(crate) fn scroll_spy(
    content: NodeRef<leptos::html::Div>,
    current: RwSignal<String>,
    shown: RwSignal<Vec<String>>,
) {
    // Défilement lancé par un clic du rail : la partie choisie reste allumée jusqu'à l'arrêt
    // (sinon la surbrillance passe par chaque partie traversée).
    let going = GOTO.with(|g| {
        let mut g = g.borrow_mut();
        g.as_mut().map(|(k, t)| {
            *t = now();
            k.clone()
        })
    });
    if let Some(k) = going {
        if current.get_untracked() != k {
            current.set(k);
        }
        return;
    }
    let Some(el) = content.get_untracked() else {
        return;
    };
    let top = el.get_bounding_client_rect().top();
    let Ok(list) = el.query_selector_all(".settings-sub") else {
        return;
    };
    let mut on = None;
    let mut keys = Vec::new();
    // Bas de la zone atteint : la dernière partie est celle montrée.
    let end = el.scroll_top() + el.client_height() >= el.scroll_height() - 4;
    for i in 0..list.length() {
        let Some(n) = list
            .item(i)
            .and_then(|n| n.dyn_into::<web_sys::HtmlElement>().ok())
        else {
            continue;
        };
        let empty = n
            .query_selector(".settings-sub-body")
            .ok()
            .flatten()
            .is_some_and(|b| {
                b.child_element_count() == 0 || b.text_content().is_none_or(|t| t.trim().is_empty())
            });
        if empty || n.offset_height() == 0 {
            continue;
        }
        let key = n.get_attribute("data-sub").unwrap_or_default();
        if on.is_none() || n.get_bounding_client_rect().top() - top <= 96.0 || end {
            on = Some(key.clone());
        }
        keys.push(key);
    }
    if shown.get_untracked() != keys {
        shown.set(keys);
    }
    if let Some(k) = on
        && current.get_untracked() != k
    {
        current.set(k);
    }
}

thread_local! {
    /// Partie visée par un clic du rail et heure du dernier défilement vers elle.
    static GOTO: std::cell::RefCell<Option<(String, f64)>> = const { std::cell::RefCell::new(None) };
}

fn now() -> f64 {
    js_sys::Date::now()
}

/// Fin du défilement vers la partie visée (plus de défilement depuis 150 ms) : le suivi reprend
/// et le rail est recalculé une fois.
fn release_goto() {
    set_timeout(
        || {
            let done = GOTO.with(|g| {
                let mut g = g.borrow_mut();
                match g.as_ref() {
                    Some((_, t)) if now() - *t >= 150.0 => {
                        *g = None;
                        true
                    }
                    Some(_) => false,
                    None => true,
                }
            });
            if done {
                if let Ok(Some(el)) = document().query_selector(".settings-content")
                    && let Ok(ev) = web_sys::Event::new("scroll")
                {
                    let _ = el.dispatch_event(&ev);
                }
            } else {
                release_goto();
            }
        },
        std::time::Duration::from_millis(80),
    );
}

/// Va à une partie des paramètres (défilement doux, sauf mouvement réduit).
pub(crate) fn scroll_to_part(key: &str) {
    GOTO.with(|g| *g.borrow_mut() = Some((key.to_string(), now())));
    release_goto();
    if let Ok(Some(el)) = document().query_selector(&format!(".settings-sub[data-sub=\"{key}\"]")) {
        let opts = web_sys::ScrollIntoViewOptions::new();
        let reduce = window()
            .match_media("(prefers-reduced-motion: reduce)")
            .ok()
            .flatten()
            .is_some_and(|m| m.matches());
        opts.set_behavior(if reduce {
            web_sys::ScrollBehavior::Instant
        } else {
            web_sys::ScrollBehavior::Smooth
        });
        opts.set_block(web_sys::ScrollLogicalPosition::Start);
        el.scroll_into_view_with_scroll_into_view_options(&opts);
    }
}

/// Paramètres du site : rubriques dans un rail à gauche ; la rubrique ouverte, raccordée à la
/// page comme un onglet, liste ses parties (D-104). Chaque partie : titre et présentation à
/// gauche, réglages à droite.
#[component]
fn SiteSettings(site: SiteSummary, section: Section) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let group = group_of(section);
    let part = |key: &'static str, v: AnyView| {
        let (_, title, lead) = parts_of(group)
            .iter()
            .find(|p| p.0 == key)
            .copied()
            .unwrap_or((key, "settings-general", "settings-general-lead"));
        settings_part(ui, key, title, lead, v)
    };
    let body = match group {
        Section::General => view! {
            {part("general", view! { <crate::sitesettings::General site=site.clone()/> }.into_any())}
            {part("site-info", view! { <crate::siteinfo::SiteInfo s=doc_session(ui, site.path.clone()) path=site.path.clone()/> }.into_any())}
            {part("seo", view! { <Seo site=site.clone()/> }.into_any())}
            {part("forms", view! { <Forms site=site.clone()/> }.into_any())}
            {part("code", view! { <crate::sitesettings::Code site=site.clone()/> }.into_any())}
        }
        .into_any(),
        Section::Styles => {
            let s = doc_session(ui, site.path.clone());
            view! {
                {part("text-styles", view! { <crate::textstyles::TextStyles s/> }.into_any())}
                {part("colors", view! { <crate::sitecolors::SiteColors s/> }.into_any())}
                {part("fonts", view! { <crate::sitesettings::Fonts site=site.clone()/> }.into_any())}
                {part("classes", view! { <crate::convert::ClassesPart s/> }.into_any())}
            }
            .into_any()
        }
        Section::Versions => part("versions", view! { <crate::versions::Versions site=site.clone()/> }.into_any()),
        Section::Publish => view! {
            {part("publish", view! { <crate::publish::Publish site=site.clone()/> }.into_any())}
            {part("export", view! { <Export site=site.clone()/> }.into_any())}
            {part("template", view! { <crate::templates::SaveTemplate site=site.clone()/> }.into_any())}
        }
        .into_any(),
        _ => view! {
            {part("site-menus", view! { <crate::siteinfo::SiteMenus s=doc_session(ui, site.path.clone()) path=site.path.clone()/> }.into_any())}
            {part("menus", view! { <crate::readable::Menus s=doc_session(ui, site.path.clone())/> }.into_any())}
            {part("redirects", view! { <Redirects site=site.clone()/> }.into_any())}
        }
        .into_any(),
    };
    // Partie demandée (lien vers les formulaires, l'export…) : montrée.
    let wanted = match section {
        Section::Seo => Some("seo"),
        Section::Forms => Some("forms"),
        Section::SiteInfo => Some("site-info"),
        Section::Export => Some("export"),
        Section::Code => Some("code"),
        Section::Redirects => Some("redirects"),
        _ => None,
    };
    let content = NodeRef::<leptos::html::Div>::new();
    let current = RwSignal::new(wanted.unwrap_or(parts_of(group)[0].0).to_string());
    let shown = RwSignal::new(
        parts_of(group)
            .iter()
            .map(|p| p.0.to_string())
            .collect::<Vec<_>>(),
    );
    let spy = move || scroll_spy(content, current, shown);
    // Parties chargées après l'ouverture : rail mis à jour.
    for ms in [150u64, 600, 1500] {
        set_timeout(
            move || {
                if !current.is_disposed() {
                    spy()
                }
            },
            std::time::Duration::from_millis(ms),
        );
    }
    if let Some(key) = wanted {
        request_animation_frame(move || {
            if let Ok(Some(el)) =
                document().query_selector(&format!(".settings-sub[data-sub=\"{key}\"]"))
            {
                el.scroll_into_view();
            }
        });
    }
    view! {
        <div class="settings-layout">
            <nav class="settings-nav" aria-label=ui.t("view-settings")>
                {SECTIONS.iter().map(|(sec, key, step)| {
                    let sec = *sec;
                    let on = group == sec;
                    let title = step.map(|n| ui.tx("planned-step", &[("step", n.to_string())]));
                    let parts = parts_of(sec);
                    view! {
                        <div class="settings-nav-group" class:is-on=on class:is-single={parts.len() < 2}>
                            <button class="settings-nav-item" class:is-on=on class:is-planned=step.is_some()
                                data-section=*key title=title aria-current=on.then_some("page")
                                on:click=move |_| if on { scroll_to_part(parts[0].0) } else { ui.tab(Tab::Settings(sec)) }>
                                <span>{ui.t(key)}</span>
                                {step.map(|n| view! { <span class="settings-nav-step">{n}</span> })}
                            </button>
                            {(on && parts.len() > 1).then(|| view! {
                                <ul class="settings-nav-parts">
                                    {parts.iter().map(|(k, title, _)| {
                                        let k: &'static str = k;
                                        view! {
                                            <li class:is-gone=move || shown.with(|s| !s.iter().any(|x| x == k))>
                                                <button class="settings-nav-part" data-part=k
                                                    class:is-on=move || current.with(|c| c == k)
                                                    on:click=move |_| { current.set(k.to_string()); scroll_to_part(k) }>
                                                    {ui.t(title)}
                                                </button>
                                            </li>
                                        }
                                    }).collect_view()}
                                </ul>
                            })}
                        </div>
                    }
                }).collect_view()}
            </nav>
            <div class="settings-content" node_ref=content on:scroll=move |_| spy()>
                {body}
            </div>
        </div>
    }
}

/// Première lettre en capitale (identifiants de collection affichés comme noms).
pub fn capitalize(s: &str) -> String {
    let mut c = s.chars();
    c.next()
        .map(|f| f.to_uppercase().collect::<String>() + c.as_str())
        .unwrap_or_default()
}

/// Document du site pour une rubrique des paramètres : relu à l'ouverture, modifié par des
/// commandes (même historique que l'éditeur ; l'éditeur relit le document modifié).
#[derive(Clone, Copy)]
pub(crate) struct DocSession {
    pub doc: RwSignal<Option<revel_model::Site>>,
    pub apply: Callback<revel_edit::Command>,
}

pub(crate) fn doc_session(ui: Ui, path: String) -> DocSession {
    let doc = RwSignal::new(None::<revel_model::Site>);
    let path = StoredValue::new(path);
    let reload = move || {
        let p = path.get_value();
        spawn_local(async move {
            if let Ok(o) = api::edit_open(&p).await
                && !doc.is_disposed()
            {
                ui.site_identity(&o.site);
                doc.set(Some(o.site));
            }
        });
    };
    reload();
    // Annulé ou rétabli depuis la barre du haut, ou changé par une autre partie de la page
    // (Général reporté sur les informations du site et le référencement, D-210) : document relu.
    // Chaque partie a sa session ; le numéro de révision les garde d'accord.
    Effect::new(move |prev: Option<(u32, u32)>| {
        let n = (ui.undo_rev.get(), ui.doc_rev.get());
        if prev.is_some_and(|p| p != n) {
            reload();
        }
        n
    });
    let apply = Callback::new(move |cmd: revel_edit::Command| {
        let p = path.get_value();
        spawn_local(async move {
            if let Err(e) = api::edit_apply(&p, &cmd, false).await {
                ui.fail(e);
            }
            // Relecture de toutes les sessions ouvertes, celle-ci comprise.
            ui.doc_rev.update(|n| *n += 1);
        });
    });
    DocSession { doc, apply }
}

/// Redirections permanentes (301) du site : ajout, modification, retrait. Les changements
/// d'adresse d'une page en ajoutent (paramètres de la page).
#[component]
fn Redirects(site: SiteSummary) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let s = doc_session(ui, site.path.clone());
    let list = move || {
        s.doc
            .with(|d| d.as_ref().map(|d| d.redirects.clone()).unwrap_or_default())
    };
    let set = move |l: Vec<revel_model::Redirect>| {
        s.apply
            .run(revel_edit::Command::SetRedirects { redirects: l })
    };
    let from = RwSignal::new(String::new());
    let to = RwSignal::new(String::new());
    let add = move || {
        let (f, t) = (
            from.get_untracked().trim().to_string(),
            to.get_untracked().trim().to_string(),
        );
        if f.is_empty() || t.is_empty() {
            return;
        }
        let f = if f.starts_with('/') {
            f
        } else {
            format!("/{f}")
        };
        let mut l = list();
        l.retain(|r| r.from != f);
        l.push(revel_model::Redirect { from: f, to: t });
        set(l);
        from.set(String::new());
        to.set(String::new());
    };
    view! {
        <section class="page settings-page">
            <header class="page-head">
                <h1 title=ui.t("redirects-help")>{ui.t("settings-redirects")}</h1>
            </header>
            <div class="section section--flush">
                <table class="table table--compact redirects">
                    <thead><tr><th>{ui.t("redirects-from")}</th><th></th><th>{ui.t("redirects-to")}</th><th></th></tr></thead>
                    <tbody>
                        {move || list().into_iter().enumerate().map(|(i, r)| view! {
                            <tr>
                                <td class="path">{r.from.clone()}</td>
                                <td class="muted col-arrow">{icons::arrow_right()}</td>
                                <td class="path">{r.to.clone()}</td>
                                <td class="col-actions">
                                    <button class="icon-btn icon-btn--small" title=ui.t("redirects-remove") aria-label=ui.t("redirects-remove")
                                        on:click=move |_| { let mut l = list(); if i < l.len() { l.remove(i); } set(l) }>{icons::trash()}</button>
                                </td>
                            </tr>
                        }).collect_view()}
                        <tr class="redirect-new">
                            <td><input class="input input--mono" placeholder="/ancienne-adresse/" aria-label=ui.t("redirects-from")
                                prop:value=move || from.get() on:input=move |e| from.set(event_target_value(&e))
                                on:keydown=move |e: leptos::ev::KeyboardEvent| if e.key() == "Enter" { add() }/></td>
                            <td class="muted col-arrow">{icons::arrow_right()}</td>
                            <td><input class="input input--mono" placeholder="/nouvelle-adresse/" aria-label=ui.t("redirects-to")
                                prop:value=move || to.get() on:input=move |e| to.set(event_target_value(&e))
                                on:keydown=move |e: leptos::ev::KeyboardEvent| if e.key() == "Enter" { add() }/></td>
                            <td class="col-actions">
                                <button class="icon-btn icon-btn--small" title=ui.t("redirects-add") aria-label=ui.t("redirects-add")
                                    on:click=move |_| add()>{icons::plus()}</button>
                            </td>
                        </tr>
                    </tbody>
                </table>
            </div>
        </section>
    }
}

/// Aperçu du référencement (D-217) : une page du site choisie, comme Google la montre et comme
/// son lien s'affiche une fois partagé ; « Modifier dans les réglages de la page » ouvre ses
/// réglages dans l'éditeur.
fn seo_preview(ui: Ui, s: DocSession) -> impl IntoView {
    let base = crate::library::canvas_base(ui, &ui.site_path().unwrap_or_default());
    let pages = Memo::new(move |_| {
        s.doc.with(|d| {
            d.as_ref()
                .map(|d| {
                    d.pages
                        .iter()
                        .filter(|p| {
                            !p.path.contains("{{") && !revel_edit::textfile::is_server_file(&p.path)
                        })
                        .map(|p| (p.id.clone(), crate::seoview::page_seo(p).0, p.path.clone()))
                        .collect::<Vec<_>>()
                })
                .unwrap_or_default()
        })
    });
    let chosen = RwSignal::new(None::<String>);
    let current = Memo::new(move |_| {
        let list = pages.get();
        let id = chosen.get();
        id.and_then(|i| list.iter().find(|(p, _, _)| *p == i).cloned())
            .or_else(|| list.iter().find(|(_, _, path)| path == "/").cloned())
            .or_else(|| list.first().cloned())
    });
    let data = Signal::derive(move || {
        let Some((id, _, path)) = current.get() else {
            return crate::seoview::SeoData::default();
        };
        let b = base.get().unwrap_or_default();
        s.doc.with(|d| {
            let d = d.as_ref();
            let (t, desc, img) = d
                .and_then(|d| d.pages.iter().find(|p| p.id == id))
                .map(crate::seoview::page_seo)
                .unwrap_or_default();
            crate::seoview::page_data(d, &b, &path, &t, &desc, &img)
        })
    });
    let open = move |_| {
        if let Some((id, _, _)) = current.get_untracked() {
            ui.page_settings_req.set(Some(id));
            ui.tab(crate::Tab::Editor);
        }
    };
    view! {
        <div class="section seo-preview-section" data-section="seo-preview">
            <div class="seo-preview-top">
                <h2 title=ui.t("seo-preview-help")>{ui.t("seo-preview")}</h2>
                <div class="select seo-preview-page">
                    <select class="input" aria-label=ui.t("seo-preview-page") on:change=move |e| chosen.set(Some(event_target_value(&e)))>
                        {move || {
                            let cur = current.get().map(|c| c.0);
                            pages.get().into_iter().map(|(id, title, path)| {
                                let on = cur.as_deref() == Some(id.as_str());
                                view! { <option value=id prop:selected=on title=path>{title}</option> }
                            }).collect_view()
                        }}
                    </select>
                </div>
            </div>
            <crate::seoview::SeoPreview data=data wide=true/>
            <div>
                <button class="btn btn--small" data-action="seo-edit-page" title=ui.t("seo-preview-edit-help") on:click=open>
                    {icons::link()}<span>{ui.t("seo-preview-edit")}</span></button>
            </div>
        </div>
    }
}

/// Référencement du site : plan du site et robots.txt produits par Revel (sauf si le site a ses
/// propres pages à ces adresses).
#[component]
fn Seo(site: SiteSummary) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let s = doc_session(ui, site.path.clone());
    let seo = move || {
        s.doc.with(|d| {
            d.as_ref()
                .map(|d| d.settings.seo.clone())
                .unwrap_or_default()
        })
    };
    let own = move |path: &str| {
        s.doc.with(|d| {
            d.as_ref()
                .is_some_and(|d| d.pages.iter().any(|p| p.path == path))
        })
    };
    let no_url = move || {
        s.doc.with(|d| {
            d.as_ref()
                .is_some_and(|d| d.base_url.as_deref().unwrap_or_default().is_empty())
        })
    };
    let set = move |f: &dyn Fn(&mut revel_model::SeoSettings)| {
        let mut v = seo();
        f(&mut v);
        s.apply
            .run(revel_edit::Command::SetSeoSettings { seo: Box::new(v) });
    };
    let readable_share = move || {
        s.doc.with(|d| {
            d.as_ref()
                .is_some_and(|d| revel_edit::readable::share_image(d).is_some())
        })
    };
    // Organisation ouverte quand elle est réglée (ou après « + »).
    let org_open = RwSignal::new(false);
    Effect::new(move |_| {
        if seo().organization.is_some() {
            org_open.set(true);
        }
    });
    view! {
        <section class="page settings-page">
            <header class="page-head"><h1 title=ui.t("seo-pages-help")>{ui.t("settings-seo")}</h1></header>
            {seo_preview(ui, s)}
            <crate::readable::SeoReadable s=s path=site.path.clone()/>
            <div class="section">
                <label class="view-line" title=move || ui.tx(if own("/sitemap.xml") { "seo-sitemap-own" } else if no_url() { "seo-sitemap-no-url" } else { "seo-sitemap-help" }, &[])>
                    <span>
                        {ui.t("seo-sitemap")}
                        {move || (own("/sitemap.xml") || no_url()).then(|| view! { <span class="seo-warn">{icons::warning()}</span> })}
                    </span>
                    <span class="switch">
                        <input type="checkbox" prop:checked=move || !seo().no_sitemap disabled=move || own("/sitemap.xml")
                            on:change=move |e| { let on = event_target_checked(&e); set(&|v| v.no_sitemap = !on) }/>
                        <span class="switch-track"></span>
                    </span>
                </label>
                <label class="view-line" title=ui.t("seo-sitemap-lastmod-help")>
                    <span>{ui.t("seo-sitemap-lastmod")}</span>
                    <span class="switch">
                        <input type="checkbox" prop:checked=move || seo().sitemap_lastmod
                            disabled=move || own("/sitemap.xml") || seo().no_sitemap
                            on:change=move |e| { let on = event_target_checked(&e); set(&|v| v.sitemap_lastmod = on) }/>
                        <span class="switch-track"></span>
                    </span>
                </label>
            </div>
            <div class="section">
                <h2 title=ui.t("seo-share-help")>{ui.t("seo-share")}</h2>
                <div class="form-grid">
                    // Nom et description : réglés dans Général (audit § 5, D-210) ; ici, le nom ajouté
                    // ou non aux titres des pages.
                    <span class="label" title=ui.t("seo-site-title-on-help")>{ui.t("seo-site-title-on")}</span>
                    <span class="switch">
                        <input type="checkbox" aria-label=ui.t("seo-site-title-on") data-role="seo-site-title"
                            prop:checked=move || seo().site_title.is_some()
                            on:change=move |e| {
                                let on = event_target_checked(&e);
                                let name = s.doc.with_untracked(|d| d.as_ref().map(|d| d.name.clone())).unwrap_or_default();
                                set(&|x| x.site_title = on.then(|| name.clone()).filter(|n| !n.trim().is_empty()))
                            }/>
                        <span class="switch-track"></span>
                    </span>
                    // Image de partage : réglée ici sauf si le site la lit déjà ailleurs (« Titre et
                    // partage », sites importés).
                    {move || (!readable_share()).then(|| image_row(ui, "seo-share-image", "seo-share-image-help", Signal::derive(move || seo().share_image.unwrap_or_default()),
                        Callback::new(move |v: String| set(&|x| x.share_image = some(&v)))))}
                    {color_row(ui, "seo-theme-color", "seo-theme-color-help", Signal::derive(move || seo().theme_color.unwrap_or_default()),
                        Callback::new(move |v: String| set(&|x| x.theme_color = some(&v))))}
                    // Icône du site : thème clair et thème sombre sur une ligne (D-180).
                    {icon_pair_row(ui, "seo-favicon", "seo-favicon-help",
                        Signal::derive(move || seo().favicon.unwrap_or_default()),
                        Callback::new(move |v: String| set(&|x| x.favicon = some(&v))),
                        Signal::derive(move || seo().favicon_dark.unwrap_or_default()),
                        Callback::new(move |v: String| set(&|x| x.favicon_dark = some(&v))))}
                    {icon_pair_row(ui, "seo-favicon-png", "seo-favicon-png-help",
                        Signal::derive(move || seo().favicon_png.unwrap_or_default()),
                        Callback::new(move |v: String| set(&|x| x.favicon_png = some(&v))),
                        Signal::derive(move || seo().favicon_png_dark.unwrap_or_default()),
                        Callback::new(move |v: String| set(&|x| x.favicon_png_dark = some(&v))))}
                    {icon_pair_row(ui, "seo-touch-icon", "seo-touch-icon-help",
                        Signal::derive(move || seo().touch_icon.unwrap_or_default()),
                        Callback::new(move |v: String| set(&|x| x.touch_icon = some(&v))),
                        Signal::derive(move || seo().touch_icon_dark.unwrap_or_default()),
                        Callback::new(move |v: String| set(&|x| x.touch_icon_dark = some(&v))))}
                </div>
            </div>
            // Organisation : titre et « + » tant que rien n'est réglé ; « Retirer » efface tout.
            <div class="section section--optional">
                <div class="section-head">
                    <h2 title=ui.t("seo-org-help")>{ui.t("seo-org")}</h2>
                    {move || if org_open.get() {
                        view! {
                            <button type="button" class="icon-btn icon-btn--small" title=ui.t("seo-org-remove") aria-label=ui.t("seo-org-remove")
                                on:click=move |_| { org_open.set(false); set(&|x| x.organization = None) }>{icons::trash()}</button>
                        }.into_any()
                    } else {
                        view! {
                            <button type="button" class="icon-btn icon-btn--small seo-org-add" title=ui.t("seo-org-add") aria-label=ui.t("seo-org-add")
                                on:click=move |_| org_open.set(true)>{icons::plus()}</button>
                        }.into_any()
                    }}
                </div>
                <Show when=move || org_open.get()>
                    <div class="form-grid">
                        {org_rows(ui, Signal::derive(move || seo().organization.unwrap_or_default()),
                            Callback::new(move |o: revel_model::Organization| set(&|x| x.organization = (o != revel_model::Organization::default()).then(|| o.clone()))))}
                    </div>
                </Show>
            </div>
            <div class="section">
                <label class="field">
                    <span class="label" title=move || ui.tx(if own("/robots.txt") { "seo-robots-own" } else { "seo-robots-help" }, &[])>
                        "robots.txt"
                        {move || own("/robots.txt").then(|| view! { <span class="seo-warn">{icons::warning()}</span> })}
                    </span>
                    <textarea class="input input--mono code-input robots-input" rows="6" disabled=move || own("/robots.txt")
                        placeholder="User-agent: *\nAllow: /"
                        prop:value=move || seo().robots.unwrap_or_default()
                        on:change=move |e| {
                            let t = event_target_value(&e);
                            set(&|v| v.robots = (!t.trim().is_empty()).then(|| t.clone()))
                        }></textarea>
                </label>
            </div>
        </section>
    }
}

/// Texte réglé (vide : retiré).
fn some(v: &str) -> Option<String> {
    let v = v.trim();
    (!v.is_empty()).then(|| v.to_string())
}

/// Image du site (partage, icônes, logo) : vignette, adresse, choix parmi les médias, retrait.
fn image_row(
    ui: Ui,
    label: &'static str,
    help: &'static str,
    value: Signal<String>,
    on_change: Callback<String>,
) -> impl IntoView {
    let base = crate::library::canvas_base(ui, &ui.site_path().unwrap_or_default());
    let thumb = move || {
        let v = value.get();
        (!v.trim().is_empty())
            .then(|| base.get().map(|b| crate::library::thumb_src(&b, v.trim())))
            .flatten()
    };
    view! {
        <span class="label" title=ui.t(help)>{ui.t(label)}</span>
        <span class="field-line image-row">
            <button type="button" class="image-row__thumb" title=ui.t("picker-choose-image") aria-label=ui.t("picker-choose-image")
                on:click=move |_| crate::library::pick_media(ui, true, None, move |u| on_change.run(u))>
                {move || match thumb() {
                    Some(src) => view! { <img src=src alt=""/> }.into_any(),
                    None => icons::image(),
                }}
            </button>
            <input class="input" spellcheck="false" aria-label=ui.t(label) prop:value=move || value.get()
                on:change=move |e| on_change.run(event_target_value(&e))/>
            {move || (!value.get().is_empty()).then(|| view! {
                <button type="button" class="icon-btn icon-btn--small" title=ui.t("action-remove") aria-label=ui.t("action-remove")
                    on:click=move |_| on_change.run(String::new())>{icons::close()}</button>
            })}
        </span>
    }
}

/// Icône du site, thèmes clair et sombre côte à côte (D-180) : vignette (choix parmi les médias),
/// nom du fichier, retrait.
fn icon_pair_row(
    ui: Ui,
    label: &'static str,
    help: &'static str,
    light: Signal<String>,
    on_light: Callback<String>,
    dark: Signal<String>,
    on_dark: Callback<String>,
) -> impl IntoView {
    let base = crate::library::canvas_base(ui, &ui.site_path().unwrap_or_default());
    let one = move |key: &'static str,
                    help: &'static str,
                    value: Signal<String>,
                    on_change: Callback<String>| {
        let thumb = move || {
            let v = value.get();
            (!v.trim().is_empty())
                .then(|| base.get().map(|b| crate::library::thumb_src(&b, v.trim())))
                .flatten()
        };
        let name = move || {
            let v = value.get();
            v.rsplit('/').next().unwrap_or_default().to_string()
        };
        view! {
            <span class="icon-pair__item" data-theme-icon=key title=move || format!("{}\n{}", ui.tx(help, &[]), value.get())>
                <button type="button" class="image-row__thumb" class:is-dark=key == "seo-favicon-dark"
                    aria-label=ui.t(key)
                    on:click=move |_| crate::library::pick_media(ui, true, None, move |u| on_change.run(u))>
                    {move || match thumb() {
                        Some(src) => view! { <img src=src alt=""/> }.into_any(),
                        None => icons::image(),
                    }}
                </button>
                <span class="icon-pair__text">
                    <span class="icon-pair__label">{ui.t(key)}</span>
                    <span class="icon-pair__file muted">{name}</span>
                </span>
                {move || (!value.get().is_empty()).then(|| view! {
                    <button type="button" class="icon-btn icon-btn--small" title=ui.t("action-remove") aria-label=ui.t("action-remove")
                        on:click=move |_| on_change.run(String::new())>{icons::close()}</button>
                })}
            </span>
        }
    };
    view! {
        <span class="label" title=ui.t(help)>{ui.t(label)}</span>
        <span class="field-line icon-pair" data-icons=label>
            {one("seo-favicon-light", "seo-favicon-light-help", light, on_light)}
            {one("seo-favicon-dark", "seo-favicon-dark-help", dark, on_dark)}
        </span>
    }
}

/// Couleur (navigateur) : pastille qui ouvre le choix de couleur, valeur écrite à côté.
fn color_row(
    ui: Ui,
    label: &'static str,
    help: &'static str,
    value: Signal<String>,
    on_change: Callback<String>,
) -> impl IntoView {
    let hex = move || {
        let v = value.get();
        let v = v.trim();
        if v.len() == 7 && v.starts_with('#') {
            v.to_lowercase()
        } else {
            "#000000".into()
        }
    };
    view! {
        <span class="label" title=ui.t(help)>{ui.t(label)}</span>
        <span class="field-line color-row">
            <label class="color-row__swatch" style=move || format!("--swatch:{}", if value.get().trim().is_empty() { "transparent".to_string() } else { value.get() })
                title=ui.t("colors-pick")>
                <input type="color" prop:value=hex on:change=move |e| on_change.run(event_target_value(&e))/>
            </label>
            <input class="input input--mono" spellcheck="false" placeholder="#16171b" prop:value=move || value.get()
                on:change=move |e| on_change.run(event_target_value(&e))/>
        </span>
    }
}

/// Codes de pays proposés (ISO 3166-1) ; noms lus dans la langue de l'interface.
const COUNTRIES: &[&str] = &[
    "FR", "BE", "CH", "LU", "MC", "CA", "DE", "ES", "IT", "PT", "NL", "GB", "IE", "US", "AT", "DK",
    "SE", "NO", "FI", "PL", "CZ", "GR", "MA", "TN", "SN", "CI", "JP", "AU", "BR", "MX",
];

/// Nom d'un pays dans une langue (`Intl.DisplayNames`), sinon son code.
fn country_name(lang: &str, code: &str) -> String {
    (|| {
        let intl = js_sys::Reflect::get(&js_sys::global(), &"Intl".into()).ok()?;
        let ctor: js_sys::Function = js_sys::Reflect::get(&intl, &"DisplayNames".into())
            .ok()?
            .dyn_into()
            .ok()?;
        let opts = js_sys::Object::new();
        js_sys::Reflect::set(&opts, &"type".into(), &"region".into()).ok()?;
        let args = js_sys::Array::of2(&js_sys::Array::of1(&lang.into()), &opts);
        let dn = js_sys::Reflect::construct(&ctor, &args).ok()?;
        let of: js_sys::Function = js_sys::Reflect::get(&dn, &"of".into())
            .ok()?
            .dyn_into()
            .ok()?;
        of.call1(&dn, &code.into()).ok()?.as_string()
    })()
    .unwrap_or_else(|| code.to_string())
}

/// Fiche de l'organisation : nom, autre nom, logo, contact, adresse, réseaux (un lien par ligne).
fn org_rows(
    ui: Ui,
    org: Signal<revel_model::Organization>,
    set: Callback<revel_model::Organization>,
) -> impl IntoView {
    type Get = fn(&revel_model::Organization) -> String;
    type Put = fn(&mut revel_model::Organization, String);
    let fields: [(&'static str, &'static str, Get, Put); 8] = [
        ("seo-org-name", "", |o| o.name.clone(), |o, v| o.name = v),
        (
            "seo-org-alt",
            "",
            |o| o.alternate_name.clone(),
            |o, v| o.alternate_name = v,
        ),
        ("seo-org-email", "", |o| o.email.clone(), |o, v| o.email = v),
        (
            "seo-org-phone",
            "",
            |o| o.telephone.clone(),
            |o, v| o.telephone = v,
        ),
        (
            "seo-org-founded",
            "",
            |o| o.founding_date.clone(),
            |o, v| o.founding_date = v,
        ),
        (
            "seo-org-street",
            "",
            |o| o.street.clone(),
            |o, v| o.street = v,
        ),
        (
            "seo-org-postcode",
            "",
            |o| o.postcode.clone(),
            |o, v| o.postcode = v,
        ),
        ("seo-org-city", "", |o| o.city.clone(), |o, v| o.city = v),
    ];
    view! {
        {fields.into_iter().map(|(label, ph, get, put)| view! {
            <span class="label">{ui.t(label)}</span>
            <input class="input" spellcheck="false" placeholder=ph prop:value=move || get(&org.get())
                on:change=move |e| {
                    let mut o = org.get_untracked();
                    put(&mut o, event_target_value(&e).trim().to_string());
                    set.run(o);
                }/>
        }).collect_view()}
        {image_row(ui, "seo-org-logo", "seo-org-logo-help", Signal::derive(move || org.get().logo),
            Callback::new(move |v: String| { let mut o = org.get_untracked(); o.logo = v.trim().to_string(); set.run(o) }))}
        <span class="label">{ui.t("seo-org-country")}</span>
        <div class="select">
            <select class="input" on:change=move |e| { let mut o = org.get_untracked(); o.country = event_target_value(&e); set.run(o) }>
                <option value="" prop:selected=move || org.get().country.is_empty()>"—"</option>
                {move || {
                    let cur = org.get().country.to_uppercase();
                    let lang = ui.lang();
                    let mut codes: Vec<String> = COUNTRIES.iter().map(|c| c.to_string()).collect();
                    if !cur.is_empty() && !codes.contains(&cur) { codes.insert(0, cur.clone()); }
                    let mut list: Vec<(String, String)> = codes.into_iter().map(|c| { let n = country_name(&lang, &c); (c, n) }).collect();
                    list.sort_by(|a, b| a.1.cmp(&b.1));
                    list.into_iter().map(|(c, n)| { let on = c == cur; view! { <option value=c prop:selected=on>{n}</option> } }).collect_view()
                }}
            </select>
        </div>
        <span class="label" title=ui.t("seo-org-social-help")>{ui.t("seo-org-social")}</span>
        <div class="link-list" data-sort-list>
            {move || {
                let links = org.get().same_as;
                links.into_iter().enumerate().map(|(i, l)| view! {
                    <span class="field-line link-list__row" data-sort-row>
                        {crate::sortable::grip(ui, Callback::new(move |(from, to): (usize, usize)| { let mut o = org.get_untracked(); o.same_as = crate::sortable::moved(o.same_as, from, to); set.run(o) }))}
                        <input class="input" type="url" spellcheck="false" prop:value=l
                            on:change=move |e| { let mut o = org.get_untracked(); let v = event_target_value(&e).trim().to_string();
                                if i < o.same_as.len() { if v.is_empty() { o.same_as.remove(i); } else { o.same_as[i] = v; } } set.run(o) }/>
                        <button type="button" class="icon-btn icon-btn--small" title=ui.t("action-remove") aria-label=ui.t("action-remove")
                            on:click=move |_| { let mut o = org.get_untracked(); if i < o.same_as.len() { o.same_as.remove(i); set.run(o) } }>{icons::close()}</button>
                    </span>
                }).collect_view()
            }}
            <input class="input" type="url" spellcheck="false" placeholder=ui.t("seo-org-social-add")
                on:change=move |e| {
                    let v = event_target_value(&e).trim().to_string();
                    if v.is_empty() { return; }
                    event_target::<web_sys::HtmlInputElement>(&e).set_value("");
                    let mut o = org.get_untracked();
                    o.same_as.push(v);
                    set.run(o);
                }/>
        </div>
    }
}

/// Paramètres › Formulaires (5.8) : adresse qui reçoit les messages des formulaires du site,
/// objet, message après l'envoi ; hébergements qui les reçoivent (PHP) ou non.
#[component]
fn Forms(site: SiteSummary) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let s = doc_session(ui, site.path.clone());
    let forms = move || {
        s.doc.with(|d| {
            d.as_ref()
                .map(|d| d.settings.forms.clone())
                .unwrap_or_default()
        })
    };
    let site_name = move || {
        s.doc
            .with(|d| d.as_ref().map(|d| d.name.clone()).unwrap_or_default())
    };
    let set = move |f: &dyn Fn(&mut revel_model::FormSettings)| {
        let mut v = forms();
        f(&mut v);
        s.apply
            .run(revel_edit::Command::SetFormSettings { forms: v });
    };
    let hosts = RwSignal::new(Vec::<revel_protocol::HostingProfile>::new());
    let path = site.path.clone();
    spawn_local(async move {
        if let Ok(l) = api::profiles(&path).await {
            hosts.set(l.into_iter().map(|(p, _)| p).collect());
        }
    });
    let email_ok = move || {
        let r = forms().recipient;
        let r = r.trim();
        r.is_empty() || (r.contains('@') && r.rsplit('@').next().is_some_and(|d| d.contains('.')))
    };
    view! {
        <section class="page settings-page">
            <header class="page-head"><h1 title=ui.t("forms-help")>{ui.t("settings-forms")}</h1></header>
            <div class="section stack">
                <label class="field">
                    <span class="label">{ui.t("forms-recipient")}</span>
                    <input class="input forms-recipient" type="email" autocomplete="email" spellcheck="false"
                        placeholder="bonjour@exemple.fr" class:is-invalid=move || !email_ok()
                        prop:value=move || forms().recipient
                        on:change=move |e| { let v = event_target_value(&e); set(&|f| f.recipient = v.trim().to_string()) }/>
                </label>
                // Destinataire selon la valeur d'un champ (D-170).
                <div class="forms-routes stack">
                    <label class="field">
                        <span class="label">{ui.t("forms-route-field")}{icons::info_tip(ui.tx("forms-route-help", &[]))}</span>
                        <input class="input input--mono forms-route-field" type="text" spellcheck="false" autocomplete="off"
                            placeholder="besoin"
                            prop:value=move || forms().route_field
                            on:change=move |e| { let v = event_target_value(&e); set(&|f| f.route_field = v.trim().to_string()) }/>
                    </label>
                    <Show when=move || !forms().route_field.trim().is_empty()>
                        <ul class="forms-route-list">
                            {move || forms().routes.into_iter().enumerate().map(|(i, r)| view! {
                                <li class="forms-route">
                                    <input class="input forms-route-value" type="text" aria-label=ui.t("forms-route-value") placeholder=ui.t("forms-route-value")
                                        prop:value=r.value.clone()
                                        on:change=move |e| { let v = event_target_value(&e); set(&|f| if let Some(x) = f.routes.get_mut(i) { x.value = v.trim().to_string() }) }/>
                                    <input class="input forms-route-recipient" type="email" spellcheck="false" autocomplete="off"
                                        aria-label=ui.t("forms-recipient") placeholder=ui.t("forms-recipient")
                                        prop:value=r.recipient.clone()
                                        on:change=move |e| { let v = event_target_value(&e); set(&|f| if let Some(x) = f.routes.get_mut(i) { x.recipient = v.trim().to_string() }) }/>
                                    <button class="icon-btn" aria-label=ui.t("forms-route-remove") title=ui.t("forms-route-remove")
                                        on:click=move |_| set(&|f| { if i < f.routes.len() { f.routes.remove(i); } })>{icons::trash()}</button>
                                </li>
                            }).collect_view()}
                        </ul>
                        <button class="btn btn--sm forms-route-add" on:click=move |_| set(&|f| f.routes.push(Default::default()))>
                            {icons::plus()}<span>{ui.t("forms-route-add")}</span>
                        </button>
                    </Show>
                </div>
                <div class="form-cols">
                    <label class="field">
                        <span class="label">{ui.t("forms-subject")}</span>
                        <input class="input" type="text"
                            placeholder=move || ui.tx("forms-subject-default", &[("site", site_name())])
                            prop:value=move || forms().subject.unwrap_or_default()
                            on:change=move |e| { let v = event_target_value(&e); set(&|f| f.subject = (!v.trim().is_empty()).then(|| v.trim().to_string())) }/>
                    </label>
                    <label class="field">
                        <span class="label">{ui.t("forms-success")}</span>
                        <input class="input" type="text" placeholder=ui.t("forms-success-default")
                            prop:value=move || forms().success.unwrap_or_default()
                            on:change=move |e| { let v = event_target_value(&e); set(&|f| f.success = (!v.trim().is_empty()).then(|| v.trim().to_string())) }/>
                    </label>
                </div>
            </div>
            <Show when=move || !hosts.with(Vec::is_empty)>
                <div class="section">
                    <ul class="domain-lines forms-hosts">
                        {move || hosts.get().into_iter().map(|p| {
                            let github = matches!(p.target, revel_protocol::HostingTarget::GithubPages { .. });
                            let note = match p.preset.as_deref() {
                                Some("infomaniak") => Some("forms-infomaniak"),
                                Some("ovh") | Some("ionos") => Some("forms-from-domain"),
                                _ => None,
                            };
                            let text = if github {
                                ui.tx("forms-host-no", &[("name", p.name.clone())])
                            } else {
                                ui.tx("forms-host-yes", &[("name", p.name.clone())])
                            };
                            view! {
                                <li class="domain-line" class:is-ok=!github class:is-ko=github
                                    title=note.map(|k| ui.tx(k, &[])).unwrap_or_default()>
                                    {if github { icons::warning() } else { icons::check() }}
                                    <span>{text}</span>
                                    {note.map(|_| view! { <span class="forms-note">{icons::info()}</span> })}
                                </li>
                            }
                        }).collect_view()}
                    </ul>
                </div>
            </Show>
        </section>
    }
}

/// Export du site : fichiers finaux (pages, styles, images optimisées) copiés dans un nouveau
/// dossier choisi, pour héberger le site ailleurs ou l'archiver. L'aperçu et la publication n'en
/// ont pas besoin (D-26).
#[component]
pub fn Export(site: SiteSummary) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let env = RwSignal::new(ui.preview_environment(&site));
    let images = RwSignal::new(true);
    let parent = RwSignal::new(String::new());
    let running = RwSignal::new(false);
    let progress = RwSignal::new(None::<(BuildPhase, usize, usize)>);
    let result = RwSignal::new(None::<Result<BuildSummary, Failure>>);
    let path = StoredValue::new(site.path.clone());
    // Dossier proposé : celui des sites (Documents/Revel).
    spawn_local(async move {
        if let Ok(d) = api::default_sites_dir().await
            && parent.get_untracked().is_empty()
        {
            parent.set(d);
        }
    });
    let change = move |_| {
        spawn_local(async move {
            let start = parent.get_untracked();
            match api::pick_folder_at(Some(start.as_str()).filter(|s| !s.is_empty())).await {
                Ok(Some(p)) => parent.set(p),
                Ok(None) => {}
                Err(e) => ui.fail(e),
            }
        })
    };
    // Fin de l'export. Les événements du canal peuvent arriver après la réponse de la commande :
    // l'état final est fixé par le premier signal de fin, la progression qui suit est ignorée.
    let finish = move |r: Result<BuildSummary, Failure>| {
        result.set(Some(r));
        progress.set(None);
        running.set(false);
        ui.activity.set(None);
    };
    let run = move |_| {
        running.set(true);
        result.set(None);
        ui.activity.set(Some(0.02));
        spawn_local(async move {
            let r = api::export(
                &path.get_value(),
                &env.get_untracked(),
                images.get_untracked(),
                &parent.get_untracked(),
                move |e| match e {
                    BuildEvent::Progress { .. } if result.with_untracked(|r| r.is_some()) => {}
                    BuildEvent::Progress { phase, done, total } => {
                        progress.set(Some((phase, done, total)));
                        let f = match phase {
                            BuildPhase::Pages => 0.05,
                            BuildPhase::Copies => 0.1,
                            BuildPhase::Images if total > 0 => {
                                0.1 + 0.85 * done as f32 / total as f32
                            }
                            BuildPhase::Images => 0.1,
                        };
                        ui.activity.set(Some(f));
                    }
                    BuildEvent::Finished(s) => finish(Ok(s)),
                    BuildEvent::Failed(f) => finish(Err(f)),
                },
            )
            .await;
            if let Err(e) = r
                && result.with_untracked(|r| r.is_none())
            {
                finish(Err(e));
            }
        });
    };
    let envs = site.environments.clone();
    let phase_text = move || {
        progress.get().map(|(phase, done, total)| match phase {
            BuildPhase::Pages => ui.now("build-phase-pages", &[]),
            BuildPhase::Copies => ui.now("build-phase-copies", &[]),
            BuildPhase::Images => ui.now(
                "build-phase-images",
                &[
                    ("done", crate::num(done as f64, 0)),
                    ("total", crate::num(total as f64, 0)),
                ],
            ),
        })
    };
    view! {
        <section class="page settings-page">
            <header class="page-head">
                <div>
                    <h1 title=ui.t("export-lead")>{ui.t("export-title")}</h1>
                </div>
            </header>
            <div class="section">
                <div class="form-grid">
                    <span class="label" title=ui.t("export-env-help")>{ui.t("build-env")}</span>
                    <div class="segmented" role="radiogroup">
                        {envs.into_iter().map(|e| {
                            let v = e.clone();
                            let v2 = e.clone();
                            view! {
                                <button role="radio" class:is-on=move || env.get() == v aria-checked=move || (env.get() == v2).to_string()
                                    on:click=move |_| env.set(e.clone())>{e.clone()}</button>
                            }
                        }).collect_view()}
                    </div>
                    <span class="label" title=ui.t("export-images-help")>{ui.t("build-images")}</span>
                    <label class="switch">
                        <input type="checkbox" prop:checked=move || images.get() on:change=move |ev| images.set(event_target_checked(&ev))/>
                        <span class="switch-track"></span>
                    </label>
                    <span class="label">{ui.t("export-where")}</span>
                    <div class="path-field">
                        <span class="path-value" title=move || parent.get()>{move || crate::ltr(&parent.get())}</span>
                        <button type="button" class="btn btn--small" on:click=change>{ui.t("new-site-change")}</button>
                    </div>
                </div>
                <div class="toolbar toolbar--start">
                    <button class="btn btn--primary" on:click=run disabled=move || running.get() || parent.with(String::is_empty)>
                        {icons::upload()}
                        {move || if running.get() { ui.tx("export-running", &[]) } else { ui.tx("export-run", &[]) }}
                    </button>
                    <span class="muted">{phase_text}</span>
                </div>
            </div>
            {move || result.get().map(|r| match r {
                Ok(s) => {
                    let n = s.warnings.len();
                    let dir = s.out_dir.clone();
                    let msg = ui.tx("build-done", &[
                        ("generated", crate::num(s.generated as f64, 0)),
                        ("copied", crate::num(s.copied as f64, 0)),
                        ("produced", crate::num(s.images_produced as f64, 0)),
                        ("cached", crate::num(s.images_cached as f64, 0)),
                        ("seconds", crate::num(s.seconds as f64, 1)),
                    ]);
                    view! {
                        <div class="section" aria-live="polite">
                            <div class="section-head">
                                <p class="status status--ok">{icons::check()}<span>{msg}</span></p>
                                <button class="btn" on:click=move |_| {
                                    let d = dir.clone();
                                    spawn_local(async move { if let Err(e) = api::reveal(&d).await { ui.fail(e) } });
                                }>{icons::folder()}{ui.t("export-reveal")}</button>
                            </div>
                            <p class="muted path">{s.out_dir.clone()}</p>
                            <Show when=move || { n > 0 }>
                                <h3>{ui.t("build-warnings")}</h3>
                                <ul class="list-plain">{s.warnings.iter().map(|w| view! { <li>{w.clone()}</li> }).collect_view()}</ul>
                            </Show>
                        </div>
                    }.into_any()
                }
                Err(f) => view! { <div class="notice notice--error" role="alert">{ui.tx("export-failed", &[("message", ui.failure(&f))])}</div> }.into_any(),
            })}
        </section>
    }
}
