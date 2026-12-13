//! Barre de mise en forme au-dessus des lettres choisies dans le canevas (D-233) : style de
//! texte, police, graisse, taille, couleur | gras, italique, souligné, lien | plus (interlettrage,
//! casse, exposant, indice, surlignage, barré, créer un style de texte, effacer la mise en forme).
//! Mêmes réglages que le panneau Styles (même contexte : les valeurs se posent sur les lettres).

use super::color::ColorField;
use super::controls::{Choice, FONT_UNITS, LETTER_UNITS, Pop, PropNum, Seg};
use super::ctx::{Sx, menu_id};
use super::sections::{CASE, font_options, weight_options};
use crate::editor::Ed;
use crate::{Ui, icons};
use leptos::ev;
use leptos::prelude::*;
use revel_edit::textstyles as ts;
use wasm_bindgen::JsCast;

/// Hauteur de la barre (px), écart avec les lettres.
const BAR_H: f64 = 36.0;
const GAP: f64 = 10.0;

#[component]
pub fn TextBar() -> impl IntoView {
    let ui = expect_context::<Ui>();
    let ed = expect_context::<Ed>();
    let sx = Sx {
        bar: true,
        ..Sx::new(ui, ed)
    };
    let shown = Memo::new(move |_| {
        ed.text_sel.with(|t| {
            t.as_ref()
                .is_some_and(|t| t.count > 0 && (t.styles || t.rich))
                && t.as_ref().is_some_and(|t| t.rect.is_some())
        })
    });
    let styles = Memo::new(move |_| {
        ed.text_sel
            .with(|t| t.as_ref().is_some_and(|t| t.styles && t.count > 0))
    });
    let bar = NodeRef::<leptos::html::Div>::new();
    // Place : au-dessus des lettres (au-dessous s'il n'y a pas la place), dans la zone du canevas.
    let place = move || {
        let r = ed.text_sel.with(|t| t.as_ref().and_then(|t| t.rect))?;
        let f = ed.frame_el()?;
        // Zoom et déplacement de la vue suivis : la barre reste sur les lettres.
        let s = ed.geo().s;
        let fr = f.get_bounding_client_rect();
        let area = f
            .closest(".canvas-area")
            .ok()
            .flatten()?
            .get_bounding_client_rect();
        let w = bar
            .get()
            .map(|b| b.get_bounding_client_rect().width())
            .filter(|w| *w > 0.0)
            .unwrap_or(420.0);
        let (x, y, h) = (fr.left() + r.x * s, fr.top() + r.y * s, r.h * s);
        let mut top = y - BAR_H - GAP;
        if top < area.top() + 4.0 {
            top = y + h + GAP;
        }
        let left = (x + r.w * s / 2.0 - w / 2.0).clamp(
            area.left() + 6.0,
            (area.right() - w - 6.0).max(area.left() + 6.0),
        );
        Some(format!("left:{left:.0}px;top:{top:.0}px"))
    };
    let on = move |k: &str| {
        ed.text_sel
            .with(|t| t.as_ref().is_some_and(|t| t.on.iter().any(|o| o == k)))
    };
    let tag = move |kind: &'static str| {
        ed.post(serde_json::json!({ "type": "format-tag", "kind": kind, "focus": true }));
    };
    let link_open = RwSignal::new(false);
    let link_input = NodeRef::<leptos::html::Input>::new();
    let more = menu_id();
    let ts_menu = menu_id();
    // Menus : fermés par un clic ailleurs, Échap.
    let on_down = window_event_listener(ev::pointerdown, move |e: web_sys::PointerEvent| {
        let inside = e
            .target()
            .and_then(|t| t.dyn_into::<web_sys::Element>().ok())
            .and_then(|el| el.closest(".text-bar, .pop").ok().flatten())
            .is_some();
        if !inside {
            sx.menu.set(None);
            link_open.set(false);
        }
    });
    on_cleanup(move || on_down.remove());
    let ts_list = Memo::new(move |_| {
        ed.doc.with(|d| {
            d.as_ref()
                .map(|d| {
                    d.settings
                        .text_styles
                        .iter()
                        .map(|t| {
                            (
                                t.class.clone(),
                                t.name.clone(),
                                ts::sizes(d, &t.class).join(" · "),
                            )
                        })
                        .collect::<Vec<_>>()
                })
                .unwrap_or_default()
        })
    });
    let ts_name = move || {
        ed.text_sel.with(|t| {
            let t = t.as_ref()?;
            Some(match &t.ts {
                None => ui.tx("styles-mixed", &[]),
                Some(c) if c.is_empty() => ui.tx("textstyle-none", &[]),
                Some(c) => ts_list.with(|l| {
                    l.iter()
                        .find(|(x, _, _)| x == c)
                        .map(|(_, n, _)| n.clone())
                        .unwrap_or_else(|| ui.tx("textstyle-none", &[]))
                }),
            })
        })
    };
    let follow = move |class: String| {
        sx.menu.set(None);
        ed.post(serde_json::json!({ "type": "format-ts", "cls": class, "focus": true }));
    };
    let commit_link = move || {
        let v = link_input
            .get_untracked()
            .map(|i| i.value().trim().to_string())
            .unwrap_or_default();
        link_open.set(false);
        ed.post(serde_json::json!({ "type": "format-link", "href": v, "focus": true }));
    };
    let btn = move |kind: &'static str, key: &'static str, icon: fn() -> AnyView| {
        view! {
            <button type="button" class="tb-btn" class:is-on=move || on(kind) data-format=kind
                aria-pressed=move || on(kind).to_string() title=ui.t(key) aria-label=ui.t(key)
                on:mousedown=|e: ev::MouseEvent| e.prevent_default()
                on:click=move |_| tag(kind)>{icon()}</button>
        }
    };
    view! {
        <Show when=move || shown.get()>
            <div class="text-bar" role="toolbar" aria-label=ui.t("text-bar") node_ref=bar style=move || place().unwrap_or_default()
                on:keydown=move |e: ev::KeyboardEvent| if e.key() == "Escape" {
                    sx.menu.set(None);
                    link_open.set(false);
                    ed.post(serde_json::json!({ "type": "format", "props": [], "focus": true }));
                }>
                <Show when=move || styles.get()>
                    <div class="tb-group">
                        <button type="button" class="tb-pick tb-ts pop-trigger" data-action="text-style"
                            title=ui.t("textstyle-label") aria-label=ui.t("textstyle-label") aria-haspopup="menu"
                            on:click=move |_| sx.toggle_menu(ts_menu)>
                            <span class="ts-aa" aria-hidden="true">"Aa"</span>
                            <span class="tb-pick-name">{ts_name}</span>
                            {icons::chevron_down()}
                        </button>
                        <Pop sx id=ts_menu wide=true>
                            <div class="pop-menu ts-pop" role="menu" aria-label=ui.t("textstyle-label")>
                                <button class="menu-item ts-item" role="menuitemradio" data-style="" on:click=move |_| follow(String::new())>
                                    <span class="ts-item-icon"></span>
                                    <span class="ts-item-name">{ui.t("textstyle-none")}</span>
                                    <span class="ts-item-sizes"></span>
                                </button>
                                <div class="menu-sep" role="separator"></div>
                                <For each=move || ts_list.get() key=|t| t.clone() let((class, name, sizes))>
                                    {
                                        let c2 = class.clone();
                                        let c3 = class.clone();
                                        let is = Memo::new(move |_| ed.text_sel.with(|t| t.as_ref().and_then(|t| t.ts.clone()) == Some(class.clone())));
                                        view! {
                                            <button class="menu-item ts-item" role="menuitemradio" data-style=c3 class:is-on=is
                                                aria-checked=move || is.get().to_string()
                                                on:click=move |_| follow(c2.clone())>
                                                <span class="ts-item-icon">{move || if is.get() { icons::check() } else { icons::text() }}</span>
                                                <span class="ts-item-name">{name}</span>
                                                <span class="ts-item-sizes">{sizes}</span>
                                            </button>
                                        }
                                    }
                                </For>
                                <div class="menu-sep" role="separator"></div>
                                <button class="menu-item ts-action" role="menuitem" data-action="new"
                                    on:click=move |_| { sx.menu.set(None); super::textstyle::style_from_selection(ui, ed) }>
                                    <span class="ts-item-icon">{icons::plus()}</span>
                                    <span class="ts-item-name">{ui.t("text-make-style")}</span>
                                </button>
                            </div>
                        </Pop>
                    </div>
                    <span class="tb-sep" aria-hidden="true"></span>
                    <div class="tb-group tb-font" data-prop="font-family" title=ui.t("styles-font-family")>
                        <Choice sx prop="font-family" options=font_options(sx)/>
                    </div>
                    <div class="tb-group tb-weight" data-prop="font-weight" title=ui.t("styles-font-weight")
                        class:is-here=move || sx.get("font-weight").here.is_some()>
                        <Choice sx prop="font-weight" options=weight_options(sx)/>
                    </div>
                    <div class="tb-group tb-size" data-prop="font-size" title=ui.t("styles-font-size")>
                        <PropNum sx prop="font-size" units=FONT_UNITS zero="16px" label="styles-font-size"/>
                    </div>
                    <div class="tb-group tb-color" data-prop="color" title=ui.t("styles-color")>
                        <ColorField sx prop="color"/>
                    </div>
                    <span class="tb-sep" aria-hidden="true"></span>
                </Show>
                {btn("bold", "format-bold", icons::bold)}
                {btn("italic", "format-italic", icons::italic)}
                {btn("underline", "text-underline", icons::underline)}
                <div class="tb-group tb-link">
                    <button type="button" class="tb-btn pop-trigger" class:is-on=move || on("link") data-format="link"
                        title=ui.t("format-link") aria-label=ui.t("format-link")
                        on:mousedown=|e: ev::MouseEvent| e.prevent_default()
                        on:click=move |_| {
                            link_open.update(|o| *o = !*o);
                            sx.menu.set(None);
                            let href = ed.text_sel.with_untracked(|t| t.as_ref().and_then(|t| t.href.clone())).unwrap_or_default();
                            request_animation_frame(move || if let Some(i) = link_input.get_untracked() {
                                i.set_value(&href);
                                let _ = i.focus();
                                i.select();
                            });
                        }>{icons::link()}</button>
                    <Show when=move || link_open.get()>
                        <div class="pop tb-link-pop" role="dialog" aria-label=ui.t("format-link")>
                            <input class="input" type="text" spellcheck="false" node_ref=link_input
                                placeholder=ui.t("format-url") aria-label=ui.t("format-link")
                                on:keydown=move |e: ev::KeyboardEvent| {
                                    if e.key() == "Enter" { e.prevent_default(); commit_link(); }
                                }/>
                            <Show when=move || on("link")>
                                <button type="button" class="icon-btn icon-btn--small" title=ui.t("text-unlink") aria-label=ui.t("text-unlink")
                                    on:click=move |_| { link_open.set(false); ed.post(serde_json::json!({ "type": "format-link", "href": "", "focus": true })); }>
                                    {icons::unlink()}
                                </button>
                            </Show>
                        </div>
                    </Show>
                </div>
                <Show when=move || styles.get()>
                    <span class="tb-sep" aria-hidden="true"></span>
                    <div class="tb-group">
                        <button type="button" class="tb-btn pop-trigger" data-action="text-more"
                            title=ui.t("text-more") aria-label=ui.t("text-more") aria-haspopup="menu"
                            on:click=move |_| { link_open.set(false); sx.toggle_menu(more) }>{icons::more()}</button>
                        <Pop sx id=more>
                            <div class="tb-more" role="menu" aria-label=ui.t("text-more")>
                                <div class="tb-more-row" data-prop="letter-spacing">
                                    <span class="tb-more-label">{icons::letter_spacing()}<span>{ui.t("styles-letter-spacing")}</span></span>
                                    <PropNum sx prop="letter-spacing" units=LETTER_UNITS step=0.1 zero="0px" label="styles-letter-spacing"/>
                                </div>
                                <div class="tb-more-row" data-prop="text-transform">
                                    <span class="tb-more-label"><span>{ui.t("styles-text-transform")}</span></span>
                                    <Seg sx prop="text-transform" options=CASE small=true/>
                                </div>
                                <div class="tb-more-row tb-more-toggles">
                                    {btn("sup", "text-sup", icons::superscript)}
                                    {btn("sub", "text-sub", icons::subscript)}
                                    {btn("strike", "text-strike", icons::strike)}
                                </div>
                                <div class="tb-more-row" data-prop="background-color">
                                    <span class="tb-more-label">{icons::highlight()}<span>{ui.t("text-highlight")}</span></span>
                                    <ColorField sx prop="background-color"/>
                                </div>
                                <div class="menu-sep" role="separator"></div>
                                <button class="menu-item" role="menuitem" data-action="text-make-style"
                                    on:click=move |_| { sx.menu.set(None); super::textstyle::style_from_selection(ui, ed) }>
                                    {icons::plus()}<span>{ui.t("text-make-style")}</span>
                                </button>
                                <button class="menu-item is-danger" role="menuitem" data-action="text-clear-format"
                                    on:click=move |_| { sx.menu.set(None); ed.post(serde_json::json!({ "type": "format-clear", "focus": true })); }>
                                    {icons::clear_format()}<span>{ui.t("text-clear-format")}</span>
                                </button>
                            </div>
                        </Pop>
                    </div>
                </Show>
            </div>
        </Show>
    }
}
