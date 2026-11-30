//! Thèmes de couleurs du site (D-207) : Settings › Styles › Colors, sous-partie « Themes ».
//!
//! Une ligne par thème : bande de ses couleurs, nom, luminance et contraste (appliqués à toutes
//! ses couleurs, sans perte), quand les visiteurs le voient, menu (renommer, dupliquer, proposer
//! ou non dans le sélecteur de thème, supprimer). « New theme » ouvre la fenêtre de création :
//! nom, thème de départ, teinte, intensité, couleur principale, luminance, palette calculée dont
//! chaque couleur se règle une à une, aperçu et contrastes. « Visitors see » : thème de la
//! première visite (celui de l'appareil par défaut).

use crate::site::DocSession;
use crate::{Ui, icons};
use leptos::prelude::*;
use revel_edit::Command;
use revel_edit::themes::{self as th, Info, Params};
use revel_style::values::color::Rgba;

/// Nom affiché d'un thème.
pub(crate) fn theme_name(ui: Ui, t: &Info) -> String {
    if !t.name.is_empty() {
        return t.name.clone();
    }
    match t.id.as_str() {
        "light" => ui.tx("inspector-scheme-light", &[]),
        "dark" => ui.tx("inspector-scheme-dark", &[]),
        x => x.to_string(),
    }
}

/// Bande des couleurs d'un thème : fond, surface, texte, texte atténué, couleur principale.
fn strip(colors: &[(String, String)], dark: bool) -> Vec<String> {
    let r = th::roles(colors, dark);
    let get = |k: &Option<String>| {
        k.as_deref()
            .and_then(|k| colors.iter().find(|(x, _)| x == k))
            .map(|(_, v)| v.clone())
    };
    [&r.bg, &r.surface, &r.text, &r.muted, &r.accent]
        .into_iter()
        .filter_map(get)
        .collect()
}

fn hex(v: &str) -> String {
    Rgba::parse(v)
        .map(|c| c.hex6())
        .unwrap_or_else(|| "#000000".into())
}

/// Sous-partie « Themes » de Colors.
#[component]
pub fn ThemesPart(s: DocSession) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let themes = Memo::new(move |_| s.doc.with(|d| d.as_ref().map(th::list).unwrap_or_default()));
    let has_dark = Memo::new(move |_| s.doc.with(|d| d.as_ref().is_some_and(th::has_dark)));
    let default = Memo::new(move |_| {
        s.doc
            .with(|d| d.as_ref().and_then(|d| d.settings.default_scheme.clone()))
            .unwrap_or_default()
    });
    let creating = RwSignal::new(false);
    let menu = RwSignal::new(None::<String>);
    let run = move |cmds: Vec<Command>| {
        menu.set(None);
        if !cmds.is_empty() {
            s.apply.run(Command::Batch { commands: cmds });
        }
    };
    let with_doc = move |f: &dyn Fn(&revel_model::Site) -> Vec<Command>| {
        s.doc
            .with_untracked(|d| d.as_ref().map(f))
            .unwrap_or_default()
    };
    // Glissière en cours : valeur montrée à côté avant d'être écrite.
    let live = RwSignal::new(None::<(String, &'static str, i32)>);
    let shown_val = move |id: &str, which: &'static str, saved: i32| {
        live.with(|l| match l {
            Some((x, w, v)) if x == id && *w == which => *v,
            _ => saved,
        })
    };
    let when = move |t: &Info| -> (&'static str, bool) {
        let d = default.get();
        if !d.is_empty() && d == t.id {
            return ("theme-when-default", true);
        }
        match t.id.as_str() {
            "light" => ("theme-when-light", true),
            "dark" => ("theme-when-dark", true),
            _ if t.offered => ("theme-when-switch", true),
            _ => ("theme-when-hidden", false),
        }
    };
    let rename = move |id: String, name: String| {
        menu.set(None);
        ui.ask.set(Some(crate::dialog::Ask::input(
            ui.now("theme-rename", &[]),
            ui.now("theme-name", &[]),
            name,
            ui.now("action-rename", &[]),
            move |n: String| run(with_doc(&|d| th::rename(d, &id, &n))),
        )));
    };
    let duplicate = move |id: String, name: String| {
        let n = ui.now("theme-copy-name", &[("name", name)]);
        run(with_doc(&|d| th::duplicate(d, &id, &n).1));
    };
    let remove = move |id: String, name: String| {
        menu.set(None);
        let dark = id == "dark";
        ui.ask.set(Some(
            crate::dialog::Ask::confirm(
                if dark {
                    ui.now("colors-dark-off-title", &[])
                } else {
                    ui.now("theme-delete-title", &[("name", name)])
                },
                None,
                ui.now("action-remove", &[]),
                move || {
                    run(with_doc(&|d| {
                        if dark {
                            th::remove_dark(d)
                        } else {
                            th::delete(d, &id)
                        }
                    }))
                },
            )
            .danger(),
        ));
    };
    let on_down =
        window_event_listener(leptos::ev::pointerdown, move |e: web_sys::PointerEvent| {
            use wasm_bindgen::JsCast;
            if menu.get_untracked().is_none() {
                return;
            }
            let inside = e
                .target()
                .and_then(|t| t.dyn_into::<web_sys::Element>().ok())
                .and_then(|el| el.closest(".theme-more").ok().flatten())
                .is_some();
            if !inside {
                menu.set(None);
            }
        });
    on_cleanup(move || on_down.remove());
    let slider = move |id: String, which: &'static str, saved: i32, other: i32| {
        let (id1, id2, id3) = (id.clone(), id.clone(), id.clone());
        let (min, max) = if which == "lum" { (-30, 30) } else { (-50, 50) };
        let key = if which == "lum" {
            "theme-luminance"
        } else {
            "theme-contrast"
        };
        view! {
            <span class="theme-slider" data-slider=which>
                <span class="label">{ui.t(key)}</span>
                <input type="range" class="range range--plain" min=min max=max step="1" aria-label=ui.t(key)
                    prop:value=move || shown_val(&id1, which, saved).to_string()
                    on:input=move |e| { if let Ok(v) = event_target_value(&e).parse::<i32>() { live.set(Some((id2.clone(), which, v))) } }
                    on:change=move |e| {
                        live.set(None);
                        let Ok(v) = event_target_value(&e).parse::<i32>() else { return };
                        let (l, c) = if which == "lum" { (v, other) } else { (other, v) };
                        let id = id3.clone();
                        run(with_doc(&|d| th::set_adjust(d, &id, l, c)));
                    }/>
                <span class="theme-val">{
                    let id = id.clone();
                    move || {
                        let v = shown_val(&id, which, saved);
                        if v > 0 { format!("+{v}%") } else { format!("{v}%") }
                    }
                }</span>
            </span>
        }
    };
    view! {
        <div class="themes" data-part="themes">
            <div class="themes-head">
                <h3 class="themes-title" title=ui.t("themes-help")>{ui.t("themes-title")}</h3>
            </div>
            {move || themes.get().into_iter().map(|t| {
                let colors = s.doc.with_untracked(|d| d.as_ref().map(|d| th::values(d, &t.id)).unwrap_or_default());
                let bands = strip(&colors, t.from == "dark");
                let name = theme_name(ui, &t);
                let meta = if t.base {
                    ui.now("theme-base", &[])
                } else {
                    let from = themes.with_untracked(|l| l.iter().find(|x| x.id == t.from).map(|x| theme_name(ui, x))).unwrap_or_default();
                    ui.now("theme-from", &[("name", from)])
                };
                let (wk, on) = when(&t);
                let id = t.id.clone();
                let (m1, m2) = (id.clone(), id.clone());
                let (lum, con) = (t.luminance, t.contrast);
                let (r_id, r_name) = (id.clone(), t.name.clone());
                let (d_id, d_name) = (id.clone(), name.clone());
                let (x_id, x_name) = (id.clone(), name.clone());
                let (o_id, offered) = (id.clone(), t.offered);
                let base = t.base;
                let is_dark = t.id == "dark";
                view! {
                    <div class="theme-row" data-theme=id.clone()>
                        <span class="theme-strip" aria-hidden="true">
                            {bands.into_iter().map(|c| view! { <span style=format!("--swatch:{c}")></span> }).collect_view()}
                        </span>
                        <span class="theme-name">
                            <span class="theme-name-text">{name.clone()}</span>
                            <span class="theme-meta">{meta}</span>
                        </span>
                        {slider(id.clone(), "lum", lum, con)}
                        {slider(id.clone(), "con", con, lum)}
                        <span class="theme-when" class:is-off=!on><span class="theme-when-dot"></span>{ui.t(wk)}</span>
                        <span class="theme-more">
                            <button class="icon-btn icon-btn--small" title=ui.t("textstyle-more") aria-label=ui.t("textstyle-more")
                                aria-haspopup="menu" aria-expanded=move || menu.with(|m| m.as_deref() == Some(m1.as_str())).to_string()
                                on:click=move |_| menu.update(|m| *m = if m.as_deref() == Some(m2.as_str()) { None } else { Some(m2.clone()) })>
                                {icons::more()}
                            </button>
                            <Show when={let id = id.clone(); move || menu.with(|m| m.as_deref() == Some(id.as_str()))}>
                                {
                                    let (r_id, r_name, d_id, d_name, x_id, x_name, o_id) = (r_id.clone(), r_name.clone(), d_id.clone(), d_name.clone(), x_id.clone(), x_name.clone(), o_id.clone());
                                    view! {
                                        <div class="menu theme-menu-pop" role="menu">
                                            <button class="menu-item" role="menuitem" data-action="rename" on:click={let (i, n) = (r_id.clone(), r_name.clone()); move |_| rename(i.clone(), n.clone())}>
                                                {icons::edit()}<span class="menu-label">{ui.t("theme-rename")}</span>
                                            </button>
                                            <button class="menu-item" role="menuitem" data-action="duplicate" on:click={let (i, n) = (d_id.clone(), d_name.clone()); move |_| duplicate(i.clone(), n.clone())}>
                                                {icons::copy()}<span class="menu-label">{ui.t("theme-duplicate")}</span>
                                            </button>
                                            {(!base).then(|| {
                                                let i = o_id.clone();
                                                view! {
                                                    <button class="menu-item" role="menuitemcheckbox" data-action="offer" aria-checked=offered.to_string()
                                                        on:click=move |_| { let i = i.clone(); run(with_doc(&move |d| th::set_offered(d, &i, !offered))) }>
                                                        {if offered { icons::check() } else { icons::blank() }}<span class="menu-label">{ui.t("theme-offer")}</span>
                                                    </button>
                                                }
                                            })}
                                            {(!base || is_dark).then(|| {
                                                let (i, n) = (x_id.clone(), x_name.clone());
                                                view! {
                                                    <div class="menu-sep" role="separator"></div>
                                                    <button class="menu-item is-danger" role="menuitem" data-action="delete" on:click=move |_| remove(i.clone(), n.clone())>
                                                        {icons::trash()}<span class="menu-label">{ui.t(if is_dark { "theme-remove-dark" } else { "theme-delete" })}</span>
                                                    </button>
                                                }
                                            })}
                                        </div>
                                    }
                                }
                            </Show>
                        </span>
                    </div>
                }
            }).collect_view()}
            {move || (!has_dark.get()).then(|| view! {
                <div class="theme-row is-missing" data-theme="dark">
                    <span class="theme-strip is-empty" aria-hidden="true"></span>
                    <span class="theme-name"><span class="theme-name-text">{ui.t("inspector-scheme-dark")}</span></span>
                    <button class="btn btn--small" data-action="add-dark" title=ui.t("colors-dark-help")
                        on:click=move |_| run(with_doc(&th::add_dark))>{icons::plus()}<span>{ui.t("theme-add-dark")}</span></button>
                </div>
            })}
            <div class="themes-foot">
                <button class="btn btn--small" data-action="new-theme" on:click=move |_| creating.set(true)>{icons::plus()}<span>{ui.t("theme-new")}</span></button>
                <span class="themes-visitors">
                    <span class="label" title=ui.t("colors-default-help")>{ui.t("theme-visitors")}</span>
                    <span class="segmented" role="radiogroup" aria-label=ui.t("theme-visitors") data-role="default-scheme">
                        {move || {
                            let cur = default.get();
                            let mut opts: Vec<(String, String)> = vec![(String::new(), ui.tx("theme-device", &[]))];
                            opts.extend(themes.get().iter().map(|t| (t.id.clone(), theme_name(ui, t))));
                            opts.into_iter().map(|(v, label)| {
                                let on = cur == v;
                                view! {
                                    <button type="button" role="radio" aria-checked=on.to_string() class:is-on=on data-scheme=v.clone()
                                        on:click=move |_| s.apply.run(Command::SetDefaultScheme { scheme: (!v.is_empty()).then(|| v.clone()) })>
                                        {label}
                                    </button>
                                }
                            }).collect_view()
                        }}
                    </span>
                </span>
            </div>
            <Show when=move || creating.get()>
                <NewTheme s on_close=Callback::new(move |_| creating.set(false))/>
            </Show>
        </div>
    }
}

/// Fenêtre « New theme » : palette calculée d'après le thème de départ, chaque couleur réglable
/// une à une (réglée à la main, elle ne suit plus les réglages), aperçu et contrastes.
#[component]
fn NewTheme(s: DocSession, on_close: Callback<()>) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let has_dark = s
        .doc
        .with_untracked(|d| d.as_ref().is_some_and(th::has_dark));
    let n = s
        .doc
        .with_untracked(|d| d.as_ref().map(|d| th::list(d).len()).unwrap_or(1));
    let name = RwSignal::new(ui.now("theme-default-name", &[("n", n.to_string())]));
    let from = RwSignal::new("light".to_string());
    let hue = RwSignal::new(340.0f64);
    let strength = RwSignal::new(60.0f64);
    let main = RwSignal::new("#e11d74".to_string());
    let luminance = RwSignal::new(0i32);
    // Couleurs réglées à la main (variable -> valeur).
    let manual = RwSignal::new(Vec::<(String, String)>::new());
    let editing = RwSignal::new(None::<String>);
    let site_name = s
        .doc
        .with_untracked(|d| d.as_ref().map(|d| d.name.clone()))
        .unwrap_or_default();
    let palette = Memo::new(move |_| {
        let p = Params {
            from: from.get(),
            hue: hue.get(),
            strength: strength.get(),
            main: main.get(),
            luminance: luminance.get(),
        };
        let mut pal = s
            .doc
            .with(|d| d.as_ref().map(|d| th::palette(d, &p)))
            .unwrap_or_default();
        manual.with(|m| {
            for (k, v) in m {
                if let Some(x) = pal.iter_mut().find(|(x, _)| x == k) {
                    x.1 = v.clone();
                }
            }
        });
        pal
    });
    let dark = move || from.get() == "dark";
    let role = move |which: fn(&th::Roles) -> &Option<String>| {
        palette.with(|p| {
            let r = th::roles(p, from.get_untracked() == "dark");
            which(&r)
                .as_deref()
                .and_then(|k| p.iter().find(|(x, _)| x == k))
                .map(|(_, v)| v.clone())
                .unwrap_or_else(|| "transparent".into())
        })
    };
    let contrasts = Memo::new(move |_| palette.with(|p| th::contrasts(p, dark())));
    // Texte des boutons : la couleur du site prévue pour lui, sinon la plus lisible.
    let on_accent = move || {
        let v = role(|r| &r.on_accent);
        if v != "transparent" {
            return v;
        }
        Rgba::parse(&role(|r| &r.accent))
            .map(|c| th::on_color(c).hex6())
            .unwrap_or_else(|| "#ffffff".into())
    };
    let create = move |_| {
        let nm = name.get_untracked();
        if nm.trim().is_empty() {
            return;
        }
        let pal = palette.get_untracked();
        let f = from.get_untracked();
        let cmds = s
            .doc
            .with_untracked(|d| d.as_ref().map(|d| th::create(d, &nm, &f, &pal).1))
            .unwrap_or_default();
        if !cmds.is_empty() {
            s.apply.run(Command::Batch { commands: cmds });
        }
        on_close.run(());
    };
    let on_key = window_event_listener(leptos::ev::keydown, move |e: web_sys::KeyboardEvent| {
        if e.key() == "Escape" {
            if editing.get_untracked().is_some() {
                editing.set(None);
            } else {
                on_close.run(());
            }
        }
    });
    on_cleanup(move || on_key.remove());
    let ratio = move |i: usize, key: &'static str| {
        let v = contrasts.with(|c| c[i]);
        let need = if i == 2 { 3.0 } else { 4.5 };
        v.map(|r| {
            let ok = r >= need;
            view! { <span class="theme-ratio" class:is-low=!ok title=ui.t("theme-contrast-help")>{ui.tx(key, &[("ratio", format!("{r:.1}"))])}</span> }
        })
    };
    view! {
        <leptos::portal::Portal>
            <div class="overlay theme-overlay" on:mousedown=move |e| if e.target() == e.current_target() { on_close.run(()) }>
                <form class="dialog theme-dialog" role="dialog" aria-modal="true" aria-labelledby="theme-new-title"
                    on:submit=move |e| { e.prevent_default(); create(()) }>
                    <h2 id="theme-new-title">{ui.t("theme-new")}</h2>
                    <div class="theme-dialog-col">
                        <label class="theme-field">
                            <span class="label">{ui.t("theme-name")}</span>
                            <input class="input" type="text" prop:value=move || name.get() autofocus=true
                                on:input=move |e| name.set(event_target_value(&e))/>
                        </label>
                        <div class="theme-field">
                            <span class="label" title=ui.t("theme-start-help")>{ui.t("theme-start")}</span>
                            <span class="segmented" role="radiogroup" aria-label=ui.t("theme-start")>
                                <button type="button" role="radio" class:is-on=move || !dark() aria-checked=move || (!dark()).to_string()
                                    on:click=move |_| from.set("light".into())>{ui.t("inspector-scheme-light")}</button>
                                <button type="button" role="radio" class:is-on=dark aria-checked=move || dark().to_string()
                                    disabled=!has_dark title=move || (!has_dark).then(|| ui.tx("theme-start-no-dark", &[]))
                                    on:click=move |_| from.set("dark".into())>{ui.t("inspector-scheme-dark")}</button>
                            </span>
                        </div>
                        <label class="theme-field">
                            <span class="label" title=ui.t("theme-tint-help")>{ui.t("theme-tint")}</span>
                            <input type="range" class="range range--plain theme-hue" min="0" max="360" step="1"
                                aria-label=ui.t("theme-tint") style=move || format!("--hue-at: oklch(0.7 0.15 {})", hue.get())
                                prop:value=move || hue.get().to_string()
                                on:input=move |e| { if let Ok(v) = event_target_value(&e).parse() { hue.set(v) } }/>
                        </label>
                        <label class="theme-field">
                            <span class="label" title=ui.t("theme-strength-help")>{ui.t("theme-strength")}</span>
                            <input type="range" class="range range--plain" min="0" max="100" step="1" aria-label=ui.t("theme-strength")
                                prop:value=move || strength.get().to_string()
                                on:input=move |e| { if let Ok(v) = event_target_value(&e).parse() { strength.set(v) } }/>
                        </label>
                        <div class="theme-field">
                            <span class="label" title=ui.t("theme-main-help")>{ui.t("theme-main")}</span>
                            <span class="theme-color-in">
                                <label class="color-cell__swatch" style=move || format!("--swatch:{}", main.get()) title=ui.t("colors-pick")>
                                    <input type="color" class="color-swatch-input" aria-label=ui.t("theme-main")
                                        prop:value=move || hex(&main.get())
                                        on:input=move |e| main.set(event_target_value(&e))/>
                                </label>
                                <input class="input input--mono" aria-label=ui.t("theme-main") prop:value=move || main.get()
                                    on:keydown=move |e: web_sys::KeyboardEvent| if e.key() == "Enter" {
                                        e.prevent_default();
                                        let v = event_target_value(&e);
                                        if Rgba::parse(&v).is_some() { main.set(v.trim().to_string()) }
                                    }
                                    on:change=move |e| { let v = event_target_value(&e); if Rgba::parse(&v).is_some() { main.set(v.trim().to_string()) } }/>
                            </span>
                        </div>
                        <label class="theme-field">
                            <span class="label">{ui.t("theme-luminance")}</span>
                            <input type="range" class="range range--plain" min="-30" max="30" step="1" aria-label=ui.t("theme-luminance")
                                prop:value=move || luminance.get().to_string()
                                on:input=move |e| { if let Ok(v) = event_target_value(&e).parse() { luminance.set(v) } }/>
                        </label>
                        <div class="theme-field theme-field--top">
                            <span class="label">{ui.t("theme-colors")}</span>
                            <div class="theme-palette" role="list">
                                {move || palette.get().into_iter().map(|(k, v)| {
                                    let (k1, k2, k3, k4, k5, k6) = (k.clone(), k.clone(), k.clone(), k.clone(), k.clone(), k.clone());
                                    let set_by_hand = manual.with(|m| m.iter().any(|(x, _)| *x == k));
                                    let open = editing.with(|e| e.as_deref() == Some(k.as_str()));
                                    let label = k.trim_start_matches("--").replace(['-', '_'], " ");
                                    let v2 = v.clone();
                                    let swatch_style = format!("--swatch:{v}");
                                    let hex_now = hex(&v);
                                    let put = move |k: String, val: String| manual.update(|m| {
                                        m.retain(|(x, _)| *x != k);
                                        m.push((k, val));
                                    });
                                    view! {
                                        <div class="theme-pal-row" role="listitem" class:is-open=open class:is-manual=set_by_hand data-var=k.clone()>
                                            <button type="button" class="theme-pal-line" title=ui.t("theme-color-edit")
                                                aria-expanded=open.to_string()
                                                on:click=move |_| editing.update(|e| *e = if e.as_deref() == Some(k1.as_str()) { None } else { Some(k1.clone()) })>
                                                <span class="theme-pal-swatch" style=format!("--swatch:{v}")></span>
                                                <span class="theme-pal-name">{label}</span>
                                                {set_by_hand.then(|| view! { <span class="theme-pal-dot" title=ui.t("theme-color-manual")></span> })}
                                                <span class="theme-pal-value">{v.clone()}</span>
                                            </button>
                                            {open.then(|| view! {
                                                <div class="theme-pal-edit">
                                                    <label class="color-cell__swatch" style=swatch_style.clone() title=ui.t("colors-pick")>
                                                        <input type="color" class="color-swatch-input" prop:value=hex_now.clone() aria-label=ui.t("theme-color-edit")
                                                            on:input=move |e| {
                                                                // Transparence gardée : seule la teinte change.
                                                                let picked = event_target_value(&e);
                                                                let keep = Rgba::parse(&v2).filter(|c| c.a < 1.0);
                                                                let out = match (Rgba::parse(&picked), keep) {
                                                                    (Some(mut p), Some(old)) => { p.a = old.a; p.to_css() }
                                                                    _ => picked,
                                                                };
                                                                put(k2.clone(), out)
                                                            }/>
                                                    </label>
                                                    <input class="input input--mono" prop:value=v.clone() aria-label=ui.t("theme-color-edit")
                                                        on:keydown=move |e: web_sys::KeyboardEvent| if e.key() == "Enter" {
                                                            // Entrée : couleur gardée, la fenêtre reste ouverte.
                                                            e.prevent_default();
                                                            let x = event_target_value(&e);
                                                            if Rgba::parse(&x).is_some() { put(k6.clone(), x.trim().to_string()) }
                                                        }
                                                        on:change=move |e| { let x = event_target_value(&e); if Rgba::parse(&x).is_some() { put(k3.clone(), x.trim().to_string()) } }/>
                                                    {set_by_hand.then(|| view! {
                                                        <button type="button" class="icon-btn icon-btn--small" title=ui.t("theme-color-reset") aria-label=ui.t("theme-color-reset")
                                                            on:click=move |_| manual.update(|m| m.retain(|(x, _)| *x != k4))>{icons::reset()}</button>
                                                    })}
                                                    <button type="button" class="icon-btn icon-btn--small" title=ui.t("theme-color-done") aria-label=ui.t("theme-color-done")
                                                        on:click=move |_| { let _ = &k5; editing.set(None) }>{icons::check()}</button>
                                                </div>
                                            })}
                                        </div>
                                    }
                                }).collect_view()}
                            </div>
                        </div>
                    </div>
                    <div class="theme-dialog-col theme-dialog-col--preview">
                        <span class="label">{ui.t("theme-preview")}</span>
                        <div class="theme-preview" style=move || format!(
                            "--p-bg:{};--p-surface:{};--p-text:{};--p-muted:{};--p-line:{};--p-accent:{};--p-on:{}",
                            role(|r| &r.bg), role(|r| &r.surface), role(|r| &r.text), role(|r| &r.muted),
                            role(|r| &r.line), role(|r| &r.accent), on_accent())>
                            <div class="tp-bar"><span>{site_name.clone()}</span><span class="tp-nav">{ui.t("theme-sample-nav")}</span></div>
                            <div class="tp-hero">
                                <div class="tp-eyebrow">{ui.t("theme-sample-eyebrow")}</div>
                                <div class="tp-title">{ui.t("theme-sample-title")}</div>
                                <p class="tp-text">{ui.t("theme-sample-text")}</p>
                                <div class="tp-btns">
                                    <span class="tp-b1">{ui.t("theme-sample-primary")}</span>
                                    <span class="tp-b2">{ui.t("theme-sample-secondary")}</span>
                                </div>
                            </div>
                            <div class="tp-card">{ui.t("theme-sample-card")}</div>
                        </div>
                        <div class="theme-ratios">
                            {move || ratio(0, "theme-contrast-text")}
                            {move || ratio(1, "theme-contrast-muted")}
                            {move || ratio(2, "theme-contrast-button")}
                        </div>
                    </div>
                    <div class="dialog-actions theme-dialog-actions">
                        <button type="button" class="btn" on:click=move |_| on_close.run(())>{ui.t("action-cancel")}</button>
                        <button type="submit" class="btn btn--primary" data-action="create-theme"
                            disabled=move || name.with(|n| n.trim().is_empty())>{ui.t("theme-create")}</button>
                    </div>
                </form>
            </div>
        </leptos::portal::Portal>
    }
}

/// Réglages d'un sélecteur de thème (outil du site, D-207) : allure (bouton, menu, icônes),
/// thèmes proposés, noms écrits ou non, choix gardé. Chaque changement refait l'élément (une
/// étape d'annulation).
pub fn switch_settings(
    ui: Ui,
    ed: crate::editor::Ed,
    at: &revel_edit::Target,
    node: &revel_model::Node,
) -> Option<AnyView> {
    use th::{Look, Switch};
    let sw = th::read_switch(node)?;
    let at = StoredValue::new(at.clone());
    let sw = StoredValue::new(sw);
    let themes = Memo::new(move |_| {
        ed.doc
            .with(|d| d.as_ref().map(th::list).unwrap_or_default())
    });
    let labels = move || {
        let mut v = vec![("auto".to_string(), ui.now("theme-device-short", &[]))];
        v.extend(
            themes
                .get_untracked()
                .iter()
                .map(|t| (t.id.clone(), theme_name(ui, t))),
        );
        v
    };
    let write = move |next: Switch| {
        let cmd = ed.doc.with_untracked(|d| {
            th::switch_command(
                d.as_ref()?,
                &at.get_value(),
                &next,
                &labels(),
                &ui.now("theme-switch-title", &[]),
            )
        });
        if let Some(c) = cmd {
            ed.apply(ui, c, false);
        }
    };
    let cur = sw.get_value();
    let look = cur.look;
    let looks = [
        (Look::Button, "theme-look-button"),
        (Look::Menu, "theme-look-menu"),
        (Look::Icons, "theme-look-icons"),
    ];
    let mut offered: Vec<(String, String)> =
        vec![("auto".into(), ui.now("theme-device-short", &[]))];
    offered.extend(
        themes
            .get_untracked()
            .iter()
            .map(|t| (t.id.clone(), theme_name(ui, t))),
    );
    // Menu : liste montrée ouverte dans le canevas tant que les réglages sont visibles.
    if look == Look::Menu {
        let id = at.get_value().node;
        ed.post(
            serde_json::json!({ "type": "tool-preview", "on": true, "id": id, "cls": "is-open" }),
        );
        on_cleanup(move || {
            ed.post(serde_json::json!({ "type": "tool-preview", "on": false }));
        });
    }
    Some(
        view! {
            <div class="insp-group theme-switch-settings" data-role="theme-switch">
                <p class="panel-title" title=ui.t("theme-switch-help")>{ui.t("theme-switch-title")}</p>
                <div class="ts-set-row">
                    <span class="label">{ui.t("theme-look")}</span>
                    <div class="seg seg--small" role="radiogroup" aria-label=ui.t("theme-look")>
                        {looks.into_iter().map(|(l, k)| {
                            let on = look == l;
                            view! {
                                <button role="radio" data-look=k class:is-on=on aria-checked=on.to_string()
                                    on:click=move |_| if !on {
                                        let mut n = sw.get_value();
                                        n.look = l;
                                        if l == Look::Icons { n.names = false } else if look == Look::Icons { n.names = true }
                                        write(n)
                                    }>
                                    <span>{ui.t(k)}</span>
                                </button>
                            }
                        }).collect_view()}
                    </div>
                </div>
                <div class="ts-set-row ts-set-row--top">
                    <span class="label">{ui.t("theme-offered")}</span>
                    <div class="ts-set-checks">
                        {offered.into_iter().map(|(id, name)| {
                            let on = cur.themes.contains(&id);
                            let id2 = id.clone();
                            view! {
                                <label class="check" data-theme=id.clone()>
                                    <input type="checkbox" prop:checked=on on:change=move |e| {
                                        let mut n = sw.get_value();
                                        if event_target_checked(&e) {
                                            if !n.themes.contains(&id2) {
                                                // Ordre de la liste des thèmes gardé.
                                                n.themes.push(id2.clone());
                                                let order: Vec<String> = std::iter::once("auto".to_string())
                                                    .chain(themes.get_untracked().iter().map(|t| t.id.clone()))
                                                    .collect();
                                                n.themes.sort_by_key(|t| order.iter().position(|x| x == t).unwrap_or(usize::MAX));
                                            }
                                        } else {
                                            n.themes.retain(|t| *t != id2);
                                        }
                                        if n.themes.len() >= 2 { write(n) }
                                    }/>
                                    <span>{name}</span>
                                </label>
                            }
                        }).collect_view()}
                    </div>
                </div>
                {(look != Look::Icons).then(|| view! {
                    <div class="ts-set-row">
                        <span class="label" title=ui.t("theme-names-help")>{ui.t("theme-names")}</span>
                        <div class="select">
                            <select class="input" on:change=move |e| {
                                let mut n = sw.get_value();
                                n.names = event_target_value(&e) == "names";
                                write(n)
                            }>
                                <option value="names" selected=cur.names>{ui.t("theme-names-shown")}</option>
                                <option value="hidden" selected=!cur.names>{ui.t("theme-names-hidden")}</option>
                            </select>
                        </div>
                    </div>
                })}
                <label class="ts-set-row" title=ui.t("theme-remember-help")>
                    <span class="label">{ui.t("theme-remember")}</span>
                    <span class="switch">
                        <input type="checkbox" prop:checked=cur.remember on:change=move |e| {
                            let mut n = sw.get_value();
                            n.remember = event_target_checked(&e);
                            write(n)
                        }/>
                        <span class="switch-track"></span>
                    </span>
                </label>
            </div>
        }
        .into_any(),
    )
}
