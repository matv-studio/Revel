//! Rangée « Style de texte » en tête de Styles › Texte (D-207) : style suivi par le calque, menu
//! des styles du site (tailles par largeur), détacher, mettre le style à jour avec les valeurs du
//! calque, nouveau style d'après le calque, gestion dans Settings › Styles.

use super::controls::Pop;
use super::ctx::{Sx, menu_id};
use crate::{Section, Tab, icons};
use leptos::prelude::*;
use revel_edit::Command;
use revel_edit::textstyles as ts;
use revel_model::Node;

/// Nœud dont la liste de classes est remplacée par `value`.
fn with_class(node: &Node, value: Option<String>) -> Node {
    let mut n = node.clone();
    match &mut n {
        Node::Element { attrs, .. } | Node::Use { attrs, .. } => {
            attrs.retain(|a| a.name != "class");
            if let Some(v) = value {
                attrs.push(revel_model::Attr {
                    name: "class".into(),
                    value: Some(v),
                    when: None,
                });
            }
        }
        Node::Image(img) => img.class = value.map(|v| revel_edit::canvas::quote(&v)),
        _ => {}
    }
    n
}

/// Liste écrite des classes d'un nœud.
fn raw_classes(node: &Node) -> String {
    match node {
        Node::Element { attrs, .. } | Node::Use { attrs, .. } => attrs
            .iter()
            .find(|a| a.name == "class")
            .and_then(|a| a.value.clone())
            .unwrap_or_default(),
        Node::Image(img) => img
            .class
            .as_deref()
            .and_then(revel_edit::canvas::literal)
            .unwrap_or_default(),
        _ => String::new(),
    }
}

/// Ouvre Settings › Styles › Text styles.
pub(crate) fn manage(ui: crate::Ui) {
    ui.tab(Tab::Settings(Section::Styles));
    set_timeout(
        || crate::site::scroll_to_part("text-styles"),
        std::time::Duration::from_millis(250),
    );
}

#[component]
pub fn TextStyleRow(sx: Sx) -> impl IntoView {
    let ui = sx.ui;
    let ed = sx.ed;
    let id = menu_id();
    let cur = sx.text_style;
    // Styles du site : (classe, nom, tailles par largeur).
    let list = Memo::new(move |_| {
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
    let used = Memo::new(move |_| {
        let (class, _) = cur.get()?;
        ed.doc.with(|d| d.as_ref().map(|d| ts::uses(d, &class)))
    });
    // Valeurs de texte réglées sur le calque lui-même (« Mettre à jour le style »).
    let own = Memo::new(move |_| {
        let Some(t) = ed.selected_target() else {
            return false;
        };
        ed.doc.with(|d| {
            d.as_ref()
                .is_some_and(|d| !ts::own_values(d, &t).is_empty())
        })
    });
    let run = move |cmds: Vec<Command>| {
        sx.menu.set(None);
        if !cmds.is_empty() {
            ed.apply(ui, Command::Batch { commands: cmds }, false);
        }
    };
    let follow = move |class: Option<String>| {
        // Lettres choisies (D-233) : le style se pose sur elles.
        if untrack(|| sx.sel_mode()) {
            sx.menu.set(None);
            ed.post(serde_json::json!({ "type": "format-ts", "cls": class.unwrap_or_default(), "focus": true }));
            return;
        }
        let Some(t) = ed.selected_target() else {
            return;
        };
        let cmds = ed
            .doc
            .with_untracked(|d| d.as_ref().map(|d| ts::apply(d, &t, class.as_deref())))
            .unwrap_or_default();
        run(cmds);
    };
    // Détacher : le calque garde son apparence, les valeurs du style écrites sur lui.
    let detach = move |_| {
        let Some((at, node)) = ed.selected_node() else {
            return;
        };
        let Some((class, _)) = cur.get_untracked() else {
            return;
        };
        let prepared = ed.doc.with_untracked(|d| {
            let d = d.as_ref()?;
            let order = ts::media_order(d);
            let rank =
                |m: &Option<String>| order.iter().position(|x| x == m).unwrap_or(order.len());
            let own = ts::own_values(d, &at);
            // Propriété réglée sur le calque à cette largeur ou à une plus large : gardée.
            let mine = |p: &str, m: &Option<String>| {
                own.iter()
                    .any(|(om, l)| rank(om) <= rank(m) && l.iter().any(|(q, _)| q == p))
            };
            let groups: Vec<crate::editor::StateProps> = ts::values_of(d, &class)
                .into_iter()
                .map(|(m, l)| {
                    let list = l
                        .into_iter()
                        .filter(|(p, _)| !mine(p, &m))
                        .map(|(p, v)| (p, Some(v)))
                        .collect();
                    (String::new(), m, list)
                })
                .collect();
            let value = ts::with_style(d, &raw_classes(&node), None);
            let strip = ts::class_command(&at, &node, value.clone())?;
            Some((groups, strip, with_class(&node, value)))
        });
        if let Some((groups, strip, node)) = prepared {
            sx.menu.set(None);
            ed.set_state_rules(ui, at, node, groups, vec![strip]);
        }
    };
    let update = move |_| {
        let (Some(t), Some((class, _))) = (ed.selected_target(), cur.get_untracked()) else {
            return;
        };
        let cmds = ed
            .doc
            .with_untracked(|d| d.as_ref().map(|d| ts::update_from(d, &t, &class)))
            .unwrap_or_default();
        run(cmds);
    };
    let create = move |_| {
        sx.menu.set(None);
        if untrack(|| sx.sel_mode()) {
            style_from_selection(ui, ed);
            return;
        }
        // Valeurs effectives à l'ordinateur pour ce que la feuille ne donne pas.
        let desktop = sx.media.get_untracked().is_none();
        // Valeurs par défaut du navigateur laissées de côté ; interligne en pixels ramené à un
        // rapport à la taille (il suit alors la taille à chaque largeur).
        let px = |v: &str| {
            v.trim()
                .strip_suffix("px")
                .and_then(|n| n.parse::<f64>().ok())
        };
        let size = px(&sx.computed("font-size"));
        let base: Vec<(String, String)> = if desktop {
            ts::PROPS
                .iter()
                .filter(|p| **p != "color")
                .filter_map(|p| {
                    let v = sx.computed(p);
                    let v = match (*p, v.trim()) {
                        (_, "")
                        | ("letter-spacing" | "font-style", "normal")
                        | ("text-transform", "none") => {
                            return None;
                        }
                        ("line-height", x) => match (px(x), size) {
                            (Some(lh), Some(fs)) if fs > 0.0 => {
                                format!("{}", (lh / fs * 100.0).round() / 100.0)
                            }
                            _ => x.to_string(),
                        },
                        (_, x) => x.to_string(),
                    };
                    Some((p.to_string(), v))
                })
                .collect()
        } else {
            Vec::new()
        };
        let n = list.with_untracked(Vec::len) + 1;
        let initial = ui.now("textstyle-default-name", &[("n", n.to_string())]);
        let initial = ed
            .doc
            .with_untracked(|d| d.as_ref().map(|d| ts::free_name(d, &initial)))
            .unwrap_or(initial);
        let taken = ui.now("textstyle-name-taken", &[]);
        ui.ask.set(Some(
            crate::dialog::Ask::input(
                ui.now("textstyle-new", &[]),
                ui.now("textstyle-name", &[]),
                initial,
                ui.now("textstyle-create", &[]),
                move |name: String| {
                    let Some(t) = ed.selected_target() else {
                        return;
                    };
                    let cmds = ed
                        .doc
                        .with_untracked(|d| {
                            d.as_ref().map(|d| ts::create_from(d, &t, &name, &base).1)
                        })
                        .unwrap_or_default();
                    if !cmds.is_empty() {
                        ed.apply(ui, Command::Batch { commands: cmds }, false);
                    }
                },
            )
            .with_check(move |v| {
                ed.doc
                    .with_untracked(|d| d.as_ref().is_some_and(|d| ts::name_taken(d, v, None)))
                    .then(|| taken.clone())
            }),
        ));
    };
    let mixed = move || {
        sx.sel_mode()
            && ed
                .text_sel
                .with(|t| t.as_ref().is_some_and(|t| t.ts.is_none()))
    };
    let label = move || match cur.get() {
        Some((_, name)) => name,
        None if mixed() => ui.tx("styles-mixed", &[]),
        None => ui.tx("textstyle-none", &[]),
    };
    view! {
        <div class="style-row ts-row" data-prop="text-style">
            <span class="style-label ts-label" class:is-style=move || cur.with(Option::is_some)
                title=ui.t("textstyle-help")>
                <span class="style-label-text">{ui.t("textstyle-label")}</span>
            </span>
            <div class="style-control ts-control">
                <div class="ts-menu">
                    <button class="ts-pick pop-trigger" class:is-set=move || cur.with(Option::is_some)
                        aria-haspopup="menu" aria-expanded=move || (sx.menu.get() == Some(id)).to_string()
                        aria-label=ui.t("textstyle-label")
                        on:click=move |_| sx.toggle_menu(id)>
                        <span class="ts-aa" aria-hidden="true">"Aa"</span>
                        <span class="ts-pick-name">{label}</span>
                        {icons::chevron_down()}
                    </button>
                    <Pop sx id wide=true>
                        <div class="pop-menu ts-pop" role="menu" aria-label=ui.t("textstyle-label")>
                            <button class="menu-item ts-item" role="menuitemradio" data-style=""
                                class:is-on=move || cur.with(Option::is_none)
                                aria-checked=move || cur.with(Option::is_none).to_string()
                                on:click=move |_| follow(None)>
                                <span class="ts-item-icon"></span>
                                <span class="ts-item-name">{ui.t("textstyle-none")}</span>
                                <span class="ts-item-sizes"></span>
                            </button>
                            <div class="menu-sep" role="separator"></div>
                            <For each=move || list.get() key=|t| t.clone() let((class, name, sizes))>
                                {
                                    let c1 = class.clone();
                                    let c2 = class.clone();
                                    let c3 = class.clone();
                                    let on = Memo::new(move |_| cur.with(|c| c.as_ref().is_some_and(|(x, _)| *x == c1)));
                                    view! {
                                        <button class="menu-item ts-item" role="menuitemradio" data-style=c3
                                            class:is-on=on
                                            aria-checked=move || on.get().to_string()
                                            on:click=move |_| follow(Some(c2.clone()))>
                                            <span class="ts-item-icon">{move || if on.get() { icons::check() } else { icons::text() }}</span>
                                            <span class="ts-item-name">{name}</span>
                                            <span class="ts-item-sizes">{sizes}</span>
                                        </button>
                                    }
                                }
                            </For>
                            {move || list.with(|l| !l.is_empty()).then(|| view! { <div class="menu-sep" role="separator"></div> })}
                            {move || (cur.with(Option::is_some) && own.get() && !sx.sel_mode()).then(|| view! {
                                <button class="menu-item ts-action" role="menuitem" data-action="update" on:click=update>
                                    <span class="ts-item-icon">{icons::sync()}</span>
                                    <span class="ts-item-name">{move || ui.tx("textstyle-update", &[("name", cur.get().map(|c| c.1).unwrap_or_default())])}</span>
                                </button>
                            })}
                            <button class="menu-item ts-action" role="menuitem" data-action="new" on:click=create>
                                <span class="ts-item-icon">{icons::plus()}</span>
                                <span class="ts-item-name">{ui.t("textstyle-new-from-layer")}</span>
                            </button>
                            <button class="menu-item ts-action" role="menuitem" data-action="manage"
                                on:click=move |_| { sx.menu.set(None); manage(ui) }>
                                <span class="ts-item-icon">{icons::settings()}</span>
                                <span class="ts-item-name">{ui.t("textstyle-manage")}</span>
                            </button>
                        </div>
                    </Pop>
                </div>
                <button class="icon-btn icon-btn--small ts-detach" title=ui.t("textstyle-detach") aria-label=ui.t("textstyle-detach")
                    disabled=move || cur.with(Option::is_none) || sx.sel_mode()
                    on:click=detach>
                    {icons::unlink()}
                </button>
            </div>
        </div>
        <Show when=move || used.get().is_some() && !sx.sel_mode()>
            <div class="style-row ts-used-row">
                <span class="style-label ts-label"><span class="style-label-text">{ui.t("textstyle-used-by")}</span></span>
                <div class="style-control">
                    <button class="ts-used" title=ui.t("textstyle-manage") on:click=move |_| manage(ui)>
                        {move || ui.tx("textstyle-layers", &[("count", used.get().unwrap_or(0).to_string())])}
                    </button>
                </div>
            </div>
        </Show>
    }
}

/// Style de texte créé d'après les lettres choisies (D-233) : nom demandé ; valeurs écrites du
/// texte (style qu'il suit, réglages du calque, style des lettres) puis celles réglées sur les
/// lettres, la couleur seulement si elle l'est ; le style est écrit avec la fin de la
/// modification et les lettres le suivent.
pub(crate) fn style_from_selection(ui: crate::Ui, ed: crate::editor::Ed) {
    let media = ed.current_media();
    let (here, part_ts) = ed
        .text_sel
        .with_untracked(|t| {
            t.as_ref().map(|t| {
                let here: Vec<(String, String)> = ts::PROPS
                    .iter()
                    .filter(|p| !t.mixed.iter().any(|m| m == *p))
                    .filter_map(|p| Some((p.to_string(), t.here.get(*p)?.clone())))
                    .collect();
                (here, t.ts.clone().filter(|c| !c.is_empty()))
            })
        })
        .unwrap_or_default();
    let host = ed.selected_target();
    let values: ts::ByMedia = ed
        .doc
        .with_untracked(|d| {
            let d = d.as_ref()?;
            let put = |vals: &mut ts::ByMedia, m: &Option<String>, p: &str, v: &str| {
                let i = match vals.iter().position(|(x, _)| x == m) {
                    Some(i) => i,
                    None => {
                        vals.push((m.clone(), Vec::new()));
                        vals.len() - 1
                    }
                };
                let l = &mut vals[i].1;
                match l.iter_mut().find(|(q, _)| q == p) {
                    Some(x) => x.1 = v.to_string(),
                    None => l.push((p.to_string(), v.to_string())),
                }
            };
            let mut vals: ts::ByMedia = Vec::new();
            let mut layer: Vec<ts::ByMedia> = Vec::new();
            if let Some(at) = &host
                && let Ok(n) = revel_edit::address::node(d, at)
            {
                if let Some(st) = ts::style_of(d, &ts::node_classes(n)) {
                    layer.push(ts::values_of(d, &st.class));
                }
                layer.push(ts::layer_values(d, at));
            }
            if let Some(c) = &part_ts {
                layer.push(ts::values_of(d, c));
            }
            for by in layer {
                for (m, l) in by {
                    for (p, v) in l.iter().filter(|(p, _)| p != "color") {
                        put(&mut vals, &m, p, v);
                    }
                }
            }
            for (p, v) in &here {
                put(&mut vals, &media, p, v);
            }
            Some(vals)
        })
        .unwrap_or_default();
    let n = ed
        .doc
        .with_untracked(|d| d.as_ref().map(|d| d.settings.text_styles.len()))
        .unwrap_or(0)
        + 1;
    let initial = ui.now("textstyle-default-name", &[("n", n.to_string())]);
    let initial = ed
        .doc
        .with_untracked(|d| d.as_ref().map(|d| ts::free_name(d, &initial)))
        .unwrap_or(initial);
    let taken = ui.now("textstyle-name-taken", &[]);
    ui.ask.set(Some(
        crate::dialog::Ask::input(
            ui.now("textstyle-new", &[]),
            ui.now("textstyle-name", &[]),
            initial,
            ui.now("textstyle-create", &[]),
            move |name: String| {
                let made = ed
                    .doc
                    .with_untracked(|d| d.as_ref().map(|d| ts::create(d, &name, &values)));
                let Some((class, cmds)) = made else {
                    return;
                };
                ed.pending_style.set(cmds);
                ed.post(serde_json::json!({ "type": "format-ts", "cls": class, "focus": true }));
            },
        )
        .with_check(move |v| {
            ed.doc
                .with_untracked(|d| d.as_ref().is_some_and(|d| ts::name_taken(d, v, None)))
                .then(|| taken.clone())
        }),
    ));
}
