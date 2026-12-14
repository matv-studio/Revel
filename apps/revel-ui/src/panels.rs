//! Éléments communs des panneaux (recherche) et panneau CMS (collections et contenus, fermé par
//! défaut).

use crate::editor::Ed;
use crate::{Ui, icons};
use leptos::prelude::*;

/// Champ de recherche d'un panneau.
#[component]
pub(crate) fn Search(value: RwSignal<String>, key: &'static str) -> impl IntoView {
    let ui = expect_context::<Ui>();
    view! {
        <label class="panel-search">
            {icons::search()}
            <input type="search" placeholder=ui.t(key) aria-label=ui.t(key) prop:value=move || value.get()
                on:input=move |e| value.set(event_target_value(&e))/>
        </label>
    }
}

/// Ouvre une page dans le canevas.
fn open_page(ed: Ed, url: String) {
    if ed.page.get_untracked() != url {
        ed.page.set(url);
        ed.scroll.set((0.0, 0.0));
        ed.selected.set(None);
    }
}

/// Collections du site et leurs entrées (lecture ; édition à l'étape 3).
#[component]
pub fn Cms() -> impl IntoView {
    let ui = expect_context::<Ui>();
    let ed = expect_context::<Ed>();
    let schema = crate::blocks::collections(ed);
    let open = RwSignal::new(None::<String>);
    let list = move || {
        ed.doc.with(|d| {
            d.as_ref()
                .map(|d| {
                    d.collections
                        .iter()
                        .map(|c| (c.id.clone(), c.folder.clone()))
                        .collect::<Vec<_>>()
                })
                .unwrap_or_default()
        })
    };
    view! {
        <div class="panel-list">
            <div class="list-scroll">
                {move || {
                    let l = list();
                    if l.is_empty() {
                        return view! { <p class="panel-empty muted">{ui.t("cms-none")}</p> }.into_any();
                    }
                    l.into_iter().map(|(id, folder)| {
                        let entries = ed.pages.with(|ps| ps.iter().filter(|p| p.collection.as_deref() == Some(id.as_str())).cloned().collect::<Vec<_>>());
                        let n = entries.len();
                        let (i2, i3) = (id.clone(), id.clone());
                        view! {
                            <button class="list-row list-folder" title=folder.clone()
                                on:click=move |_| open.update(|o| *o = if o.as_deref() == Some(i2.as_str()) { None } else { Some(i2.clone()) })>
                                <span class="list-chevron">{move || if open.get().as_deref() == Some(i3.as_str()) { icons::chevron_down() } else { icons::chevron_right() }}</span>
                                <span class="list-icon">{icons::database()}</span>
                                <span class="list-label">{
                                    // Nom donné à la collection, pas son identifiant (audit P8).
                                    let id = id.clone();
                                    move || schema.with(|cs| cs.iter().find(|c| c.id == id).map(crate::blocks::label_of)).unwrap_or_else(|| id.clone())
                                }</span>
                                <span class="list-count">{n}</span>
                            </button>
                            <Show when={let id = id.clone(); move || open.get().as_deref() == Some(id.as_str())}>
                                {entries.clone().into_iter().map(|p| {
                                    let url = p.url.clone();
                                    let u2 = url.clone();
                                    view! {
                                        <button class="list-row is-nested" class:is-on=move || ed.page.get() == u2 title=p.url.clone()
                                            on:click=move |_| open_page(ed, url.clone())>
                                            <span class="list-icon">{icons::text()}</span>
                                            <span class="list-label">{if p.title.is_empty() { p.url.clone() } else { p.title.clone() }}</span>
                                        </button>
                                    }
                                }).collect_view()}
                            </Show>
                        }
                    }).collect_view().into_any()
                }}
            </div>
            <footer class="panel-foot">
                <span class="panel-foot-text muted"></span>
                // Contenus créés et modifiés dans la vue CMS.
                <button class="icon-btn icon-btn--small" title=ui.t("cms-open-view") aria-label=ui.t("cms-open-view")
                    on:click=move |_| ui.tab(crate::Tab::Cms)>{icons::database()}</button>
            </footer>
        </div>
    }
}

/// Panneau posé par-dessus sa colonne (paramètres d'une page, détails d'un média) : suit la
/// place de la colonne ou de la fenêtre flottante qui le porte (largeur changée à la poignée,
/// fenêtre redimensionnée), tant qu'il est ouvert (D-221). `rect` : gauche, haut, largeur, hauteur.
/// Posé sur une colonne, il en est un état (`kind`) : la colonne prend la largeur retenue pour lui
/// et reprend la sienne à la fermeture, en glissant (D-239).
pub(crate) fn follow_host(
    el: &web_sys::Element,
    rect: RwSignal<Option<(f64, f64, f64, f64)>>,
    kind: &'static str,
) {
    use wasm_bindgen::JsCast;
    let Some(host) = el.closest(".dock-col, .dock-float").ok().flatten() else {
        return;
    };
    if let Some(dock) = use_context::<crate::dock::Dock>() {
        match host.get_attribute("data-col").as_deref() {
            Some("left") => dock.overlay(crate::dock::Side::Left, kind),
            Some("right") => dock.overlay(crate::dock::Side::Right, kind),
            _ => {}
        }
    }
    let measure = {
        let host = host.clone();
        move || {
            let b = host.get_bounding_client_rect();
            let _ = rect.try_set(Some((b.left(), b.top(), b.width(), b.height())));
        }
    };
    measure();
    let cb = wasm_bindgen::closure::Closure::<dyn Fn()>::new(measure.clone());
    let Ok(ro) = web_sys::ResizeObserver::new(cb.as_ref().unchecked_ref()) else {
        return;
    };
    ro.observe(&host);
    let on_resize = window_event_listener(leptos::ev::resize, move |_| measure());
    // Observateur et rappel gardés sur ce fil (interface en wasm), libérés à la fermeture.
    let kept = StoredValue::new_local(Some((ro, cb)));
    on_cleanup(move || {
        if let Some(Some((ro, cb))) = kept.try_update_value(|k| k.take()) {
            ro.disconnect();
            drop(cb);
        }
        on_resize.remove();
    });
}
