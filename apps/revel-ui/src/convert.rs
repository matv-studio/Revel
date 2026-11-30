//! Passage aux styles par calque et retour aux classes (D-207) : fenêtres de bilan et de choix.
//!
//! « Switch to per-layer styles » : proposée une fois à l'ouverture d'un site à classes quand les
//! classes sont désactivées dans les réglages de Revel, et toujours depuis Settings › Styles ›
//! Classes. « Group layers into classes » : depuis Settings. Une étape d'annulation chacune.

use crate::{Ui, icons};
use leptos::prelude::*;
use revel_edit::Command;
use revel_edit::convert::{self as cv, Kept, Tolerance};
use revel_model::Site;

fn why_key(k: Kept) -> &'static str {
    match k {
        Kept::Parent => "convert-why-parent",
        Kept::Neighbour => "convert-why-neighbour",
        Kept::State => "convert-why-state",
        Kept::Condition => "convert-why-condition",
    }
}

/// Fenêtre du passage aux styles par calque.
#[component]
pub fn ToLayers(
    #[prop(into)] doc: Signal<Option<Site>>,
    apply: Callback<Command>,
    on_close: Callback<()>,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let plan = Memo::new(move |_| {
        doc.with(|d| d.as_ref().map(cv::plan_layers))
            .unwrap_or_default()
    });
    // Noms des styles proposés (vide : celui proposé) et choix.
    let names = RwSignal::new(Vec::<(String, bool)>::new());
    Effect::new(move |_| {
        let p = plan.get();
        if names.with_untracked(Vec::len) != p.text_styles.len() {
            names.set(
                p.text_styles
                    .iter()
                    .map(|t| (t.name.clone(), true))
                    .collect(),
            );
        }
    });
    let go = move |_| {
        let chosen: Vec<Option<String>> = names
            .get_untracked()
            .into_iter()
            .map(|(n, on)| on.then_some(n))
            .collect();
        let cmds = doc
            .with_untracked(|d| d.as_ref().map(|d| cv::to_layers(d, &chosen)))
            .unwrap_or_default();
        if !cmds.is_empty() {
            apply.run(Command::Batch { commands: cmds });
        }
        on_close.run(());
    };
    let on_key = window_event_listener(leptos::ev::keydown, move |e: web_sys::KeyboardEvent| {
        if e.key() == "Escape" {
            on_close.run(());
        }
    });
    on_cleanup(move || on_key.remove());
    view! {
        <leptos::portal::Portal>
            <div class="overlay convert-overlay" on:mousedown=move |e| if e.target() == e.current_target() { on_close.run(()) }>
                <div class="dialog convert-dialog" role="dialog" aria-modal="true" aria-labelledby="convert-title">
                    <h2 id="convert-title">{ui.t("convert-layers-title")}</h2>
                    <div class="convert-stats">
                        <div class="convert-stat" title=ui.t("convert-stat-rules-help")>
                            <strong>{move || plan.with(|p| p.rules)}</strong>
                            <span>{move || ui.tx("convert-stat-rules", &[("layers", plan.with(|p| p.layers).to_string())])}</span>
                        </div>
                        <div class="convert-stat">
                            <strong>{move || names.with(|n| n.iter().filter(|x| x.1).count())}</strong>
                            <span>{ui.t("convert-stat-styles")}</span>
                        </div>
                        <div class="convert-stat">
                            <strong>{move || plan.with(|p| p.kept.len())}</strong>
                            <span>{ui.t("convert-stat-kept")}</span>
                        </div>
                    </div>
                    {move || (!plan.with(|p| p.text_styles.is_empty())).then(|| view! {
                        <span class="label convert-label">{ui.t("textstyles-title")}</span>
                        <div class="convert-list" role="list">
                            {plan.get().text_styles.into_iter().enumerate().map(|(i, t)| view! {
                                <div class="convert-row" role="listitem" data-style=t.name.clone()>
                                    <input type="checkbox" aria-label=t.name.clone()
                                        prop:checked=move || names.with(|n| n.get(i).is_some_and(|x| x.1))
                                        on:change=move |e| names.update(|n| if let Some(x) = n.get_mut(i) { x.1 = event_target_checked(&e) })/>
                                    <input class="input convert-name" aria-label=ui.t("textstyle-name")
                                        prop:value=move || names.with(|n| n.get(i).map(|x| x.0.clone()).unwrap_or_default())
                                        on:change=move |e| names.update(|n| if let Some(x) = n.get_mut(i) { x.0 = event_target_value(&e) })/>
                                    <span class="convert-src">{t.sources.join(", ")}</span>
                                    <span class="convert-count">{ui.tx("textstyle-layers", &[("count", t.layers.to_string())])}</span>
                                </div>
                            }).collect_view()}
                        </div>
                    })}
                    {move || (!plan.with(|p| p.kept.is_empty())).then(|| view! {
                        <span class="label convert-label" title=ui.t("convert-kept-help")>{ui.t("convert-kept")}</span>
                        <div class="convert-list convert-list--kept" role="list">
                            {plan.get().kept.into_iter().map(|k| view! {
                                <div class="convert-row convert-row--kept" role="listitem">
                                    <span class="convert-warn">{icons::warning()}</span>
                                    <span class="convert-sel">{k.selector}</span>
                                    <span class="convert-why">{ui.t(why_key(k.why))}</span>
                                </div>
                            }).collect_view()}
                        </div>
                    })}
                    {move || {
                        let p = plan.get();
                        let ok = p.differences == 0;
                        view! {
                            <p class="convert-check" class:is-warn=!ok title=ui.t("convert-check-help")>
                                {if ok { icons::check() } else { icons::warning() }}
                                <span>{if ok {
                                    ui.tx("convert-check-ok", &[("layers", p.checked.to_string()), ("widths", p.widths.to_string())])
                                } else {
                                    ui.tx("convert-check-diff", &[("count", p.differences.to_string())])
                                }}</span>
                            </p>
                        }
                    }}
                    <div class="dialog-actions convert-actions">
                        <span class="convert-foot" title=ui.t("convert-undo-help")>{icons::info()}<span>{ui.t("convert-undo")}</span></span>
                        <button type="button" class="btn" on:click=move |_| on_close.run(())>{ui.t("convert-not-now")}</button>
                        <button type="button" class="btn btn--primary" data-action="switch-layers"
                            disabled=move || plan.with(cv::LayersPlan::is_empty)
                            on:click=go>{ui.t("convert-switch")}</button>
                    </div>
                </div>
            </div>
        </leptos::portal::Portal>
    }
}

/// Fenêtre du passage aux classes.
#[component]
pub fn ToClasses(
    #[prop(into)] doc: Signal<Option<Site>>,
    apply: Callback<Command>,
    on_close: Callback<()>,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tol = RwSignal::new(Tolerance::Close);
    let plan = Memo::new(move |_| {
        let t = tol.get();
        doc.with(|d| d.as_ref().map(|d| cv::plan_classes(d, t)))
            .unwrap_or_default()
    });
    let names = RwSignal::new(Vec::<(String, bool)>::new());
    Effect::new(move |_| {
        let p = plan.get();
        names.set(p.groups.iter().map(|g| (g.class.clone(), true)).collect());
    });
    let count = move || names.with(|n| n.iter().filter(|x| x.1).count());
    let layers = move || {
        plan.with(|p| {
            names.with(|n| {
                p.groups
                    .iter()
                    .zip(n)
                    .filter(|(_, x)| x.1)
                    .map(|(g, _)| g.layers)
                    .sum::<usize>()
            })
        })
    };
    let go = move |_| {
        let chosen: Vec<Option<String>> = names
            .get_untracked()
            .into_iter()
            .map(|(n, on)| on.then_some(n))
            .collect();
        let t = tol.get_untracked();
        let cmds = doc
            .with_untracked(|d| d.as_ref().map(|d| cv::to_classes(d, t, &chosen)))
            .unwrap_or_default();
        if !cmds.is_empty() {
            apply.run(Command::Batch { commands: cmds });
        }
        on_close.run(());
    };
    let on_key = window_event_listener(leptos::ev::keydown, move |e: web_sys::KeyboardEvent| {
        if e.key() == "Escape" {
            on_close.run(());
        }
    });
    on_cleanup(move || on_key.remove());
    let tols = [
        (Tolerance::Exact, "convert-tol-exact"),
        (Tolerance::Close, "convert-tol-close"),
        (Tolerance::Loose, "convert-tol-loose"),
    ];
    view! {
        <leptos::portal::Portal>
            <div class="overlay convert-overlay" on:mousedown=move |e| if e.target() == e.current_target() { on_close.run(()) }>
                <div class="dialog convert-dialog" role="dialog" aria-modal="true" aria-labelledby="group-title">
                    <h2 id="group-title">{ui.t("convert-classes-title")}</h2>
                    <div class="convert-tol">
                        <span class="label" title=ui.t("convert-tol-help")>{ui.t("convert-tol")}</span>
                        <span class="segmented" role="radiogroup" aria-label=ui.t("convert-tol")>
                            {tols.into_iter().map(|(t, k)| view! {
                                <button type="button" role="radio" data-tol=k class:is-on=move || tol.get() == t
                                    aria-checked=move || (tol.get() == t).to_string()
                                    on:click=move |_| tol.set(t)>{ui.t(k)}</button>
                            }).collect_view()}
                        </span>
                    </div>
                    <div class="convert-list convert-list--groups" role="list">
                        {move || plan.get().groups.into_iter().enumerate().map(|(i, g)| {
                            let note = (!g.adjusted.is_empty()).then(|| {
                                let a = &g.adjusted[0];
                                let more = if g.adjusted.len() > 1 { format!(" +{}", g.adjusted.len() - 1) } else { String::new() };
                                ui.tx("convert-adjusted", &[
                                    ("count", g.adjusted_layers.to_string()),
                                    ("detail", format!("{} {} → {}{more}", a.prop, a.from, a.to)),
                                ])
                            });
                            view! {
                                <div class="convert-row convert-row--group" role="listitem" data-class=g.class.clone()>
                                    <input type="checkbox" aria-label=g.label.clone()
                                        prop:checked=move || names.with(|n| n.get(i).is_some_and(|x| x.1))
                                        on:change=move |e| names.update(|n| if let Some(x) = n.get_mut(i) { x.1 = event_target_checked(&e) })/>
                                    <span class="convert-group-name">
                                        <span>{g.label.clone()}</span>
                                        {note.map(|n| view! { <span class="convert-adjusted">{n}</span> })}
                                    </span>
                                    <input class="input input--mono convert-class" aria-label=ui.t("convert-class-name")
                                        prop:value=move || names.with(|n| n.get(i).map(|x| format!(".{}", x.0)).unwrap_or_default())
                                        on:change=move |e| {
                                            let v = event_target_value(&e).trim().trim_start_matches('.').to_string();
                                            names.update(|n| if let Some(x) = n.get_mut(i) { x.0 = v })
                                        }/>
                                    <span class="convert-count">{ui.tx("textstyle-layers", &[("count", g.layers.to_string())])}</span>
                                </div>
                            }
                        }).collect_view()}
                        {move || plan.with(|p| p.groups.is_empty()).then(|| view! { <p class="muted small convert-empty">{ui.t("convert-no-group")}</p> })}
                    </div>
                    {move || (plan.with(|p| p.alone) > 0).then(|| view! {
                        <p class="convert-alone" title=ui.t("convert-alone-help")>
                            {icons::layout()}<span>{ui.tx("convert-alone", &[("count", plan.with(|p| p.alone).to_string())])}</span>
                        </p>
                    })}
                    <div class="dialog-actions convert-actions">
                        <span class="convert-foot">{move || ui.tx("convert-summary", &[("classes", count().to_string()), ("layers", layers().to_string())])}</span>
                        <button type="button" class="btn" on:click=move |_| on_close.run(())>{ui.t("action-cancel")}</button>
                        <button type="button" class="btn btn--primary" data-action="create-classes"
                            disabled=move || count() == 0
                            on:click=go>{move || ui.tx("convert-create", &[("count", count().to_string())])}</button>
                    </div>
                </div>
            </div>
        </leptos::portal::Portal>
    }
}

/// Partie « Classes » de Settings › Styles : les deux passages.
#[component]
pub fn ClassesPart(s: crate::site::DocSession) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let open = RwSignal::new(0u8);
    let doc = Signal::derive(move || s.doc.get());
    let layers = Memo::new(move |_| {
        s.doc
            .with(|d| d.as_ref().map(|d| cv::plan_layers(d).rules))
            .unwrap_or(0)
    });
    view! {
        <section class="section settings-card convert-part" data-section="classes">
            <div class="convert-part-row">
                <span title=ui.t("convert-layers-help")>{ui.t("convert-layers-title")}</span>
                <button class="btn btn--small" data-action="open-to-layers" disabled=move || layers.get() == 0
                    on:click=move |_| open.set(1)>{ui.t("convert-open")}</button>
            </div>
            <div class="convert-part-row">
                <span title=ui.t("convert-classes-help")>{ui.t("convert-classes-title")}</span>
                <button class="btn btn--small" data-action="open-to-classes" on:click=move |_| open.set(2)>{ui.t("convert-open")}</button>
            </div>
            <Show when=move || open.get() == 1>
                <ToLayers doc apply=s.apply on_close=Callback::new(move |_| open.set(0))/>
            </Show>
            <Show when=move || open.get() == 2>
                <ToClasses doc apply=s.apply on_close=Callback::new(move |_| open.set(0))/>
            </Show>
        </section>
    }
}

/// Passage aux styles par calque proposé une fois à l'ouverture d'un site à classes, quand les
/// classes sont désactivées dans les réglages de Revel (D-207).
#[component]
pub fn Offer() -> impl IntoView {
    let ui = expect_context::<Ui>();
    let ed = expect_context::<crate::editor::Ed>();
    let show = RwSignal::new(false);
    let done = StoredValue::new(false);
    let key = move || format!("convert-offer:{}", ed.path.get_value());
    Effect::new(move |_| {
        if done.get_value() || ed.doc.with(Option::is_none) {
            return;
        }
        done.set_value(true);
        if ui.settings.with_untracked(|s| s.classes) || crate::pref_get(&key()).is_some() {
            return;
        }
        let rules = ed
            .doc
            .with_untracked(|d| d.as_ref().map(|d| cv::plan_layers(d).rules))
            .unwrap_or(0);
        if rules > 0 {
            show.set(true);
        }
    });
    let doc = Signal::derive(move || ed.doc.get());
    view! {
        <Show when=move || show.get()>
            <ToLayers doc apply=Callback::new(move |c| ed.apply(ui, c, false))
                on_close=Callback::new(move |_| { show.set(false); crate::pref_set(&key(), "1") })/>
        </Show>
    }
}
