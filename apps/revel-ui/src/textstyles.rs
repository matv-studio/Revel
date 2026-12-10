//! Styles de texte du site (D-207) : Settings › Styles › Text styles.
//!
//! Un tableau des styles (nom, police et graisse, aperçu dans le style, taille à chaque largeur,
//! nombre de calques qui le suivent) ; une ligne cliquée se déplie pour régler le style : taille et
//! interligne par largeur, police, graisse, espacement, casse et couleur. Menu d'une ligne :
//! renommer, dupliquer, supprimer. Les valeurs vont dans les règles de la classe du style
//! (`revel_edit::textstyles`), une étape d'annulation par changement.

use crate::site::DocSession;
use crate::{Ui, icons};
use leptos::prelude::*;
use revel_edit::Command;
use revel_edit::textstyles as ts;
use revel_model::{Node, Site, StyleItem};

/// Libellé court d'une largeur (« Desktop », « ≤ 991 », « ≥ 1440 »).
pub(crate) fn media_label(ui: Ui, m: &Option<String>) -> String {
    let num = |m: &str| m.chars().filter(char::is_ascii_digit).collect::<String>();
    match m.as_deref() {
        None => ui.tx("editor-bp-desktop-short", &[]),
        Some(m) if m.contains("max-width") => format!("≤ {}", num(m)),
        Some(m) => format!("≥ {}", num(m)),
    }
}

/// Texte d'un nœud (premiers mots), pour l'aperçu d'un style.
fn text_of(n: &Node, out: &mut String) {
    revel_model::ids::walk(std::slice::from_ref(n), &mut |x| {
        if let Node::Text { text } = x
            && out.len() < 80
        {
            let t = text.split_whitespace().collect::<Vec<_>>().join(" ");
            if !t.is_empty() {
                if !out.is_empty() {
                    out.push(' ');
                }
                out.push_str(&t);
            }
        }
    });
}

/// Règles `@font-face` du site, adresses des fichiers rapportées au serveur du canevas, et
/// variables de `:root` portées par les aperçus seuls (leurs noms, `--text`…, sont aussi ceux de
/// l'interface) : les aperçus s'affichent dans les polices et
/// couleurs du site.
pub(crate) fn preview_css(d: &Site, base: &str) -> String {
    let base = base.trim_end_matches('/');
    let mut css = String::new();
    if let Some(sheet) = d.stylesheet.as_ref() {
        for item in &sheet.items {
            if let StyleItem::Raw { css: c } = item
                && c.trim_start().starts_with("@font-face")
            {
                let c = c
                    .replace("url(\"/", &format!("url(\"{base}/"))
                    .replace("url('/", &format!("url('{base}/"))
                    .replace("url(/", &format!("url({base}/"));
                css.push_str(&c);
                css.push('\n');
            }
        }
    }
    let vars: String = revel_edit::style::root_vars(d, &None)
        .iter()
        .map(|v| format!("{}: {};", v.prop, v.value))
        .collect();
    css.push_str(&format!(".ts-sample, .ts-swatch {{ {vars} }}"));
    css
}

/// Valeur tapée complétée de son unité (`20` → `20px`) ; vide : retirée.
fn with_unit(v: &str, unit: &str) -> Option<String> {
    let v = v.trim();
    if v.is_empty() {
        return None;
    }
    Some(if !unit.is_empty() && v.parse::<f64>().is_ok() {
        format!("{v}{unit}")
    } else {
        v.to_string()
    })
}

/// Nombre affiché sans l'unité attendue (`20px` → `20`).
fn shown(v: &str, unit: &str) -> String {
    if unit.is_empty() {
        return v.to_string();
    }
    v.strip_suffix(unit)
        .filter(|n| n.parse::<f64>().is_ok())
        .unwrap_or(v)
        .to_string()
}

/// Largeur d'écran d'une colonne : ordinateur 1280 px (largeur de base du canevas), sinon celle
/// de son point de rupture.
fn column_width(media: Option<&str>) -> f64 {
    media
        .and_then(|m| {
            m.split(':')
                .nth(1)?
                .trim()
                .trim_end_matches(')')
                .trim_end_matches("px")
                .trim()
                .parse::<f64>()
                .ok()
        })
        .unwrap_or(1280.0)
}

/// Un style : classe, nom, valeurs pour l'en-tête de sa ligne.
#[derive(Clone, PartialEq)]
struct Row {
    class: String,
    name: String,
    meta: String,
    sample_style: String,
    /// Taille à chaque largeur : (valeur montrée, écrite à cette largeur, formule en info-bulle).
    sizes: Vec<(String, bool, String)>,
    uses: usize,
    sample: String,
}

#[component]
pub fn TextStyles(s: DocSession) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let base = crate::library::canvas_base(ui, &ui.site_path().unwrap_or_default());
    let open = RwSignal::new(None::<String>);
    let menu = RwSignal::new(None::<String>);
    let medias = Memo::new(move |_| {
        s.doc
            .with(|d| d.as_ref().map(ts::media_order).unwrap_or_default())
    });
    let rows = Memo::new(move |_| {
        s.doc.with(|d| {
            let Some(d) = d.as_ref() else {
                return Vec::new();
            };
            let inv = revel_edit::classes::inventory(d);
            let order = ts::media_order(d);
            let sheet = d.stylesheet.clone().unwrap_or_default();
            d.settings
                .text_styles
                .iter()
                .map(|t| {
                    let get = |p: &str| ts::effective(d, &t.class, None, p).map(|x| x.0);
                    let family = get("font-family").map(|f| crate::styles::font_label(&sheet, &f));
                    let weight = get("font-weight");
                    let caps = get("text-transform").is_some_and(|v| v == "uppercase");
                    let meta = [family, weight, caps.then(|| ui.tx("textstyle-caps", &[]))]
                        .into_iter()
                        .flatten()
                        .collect::<Vec<_>>()
                        .join(" · ");
                    let sample_style: String = ts::PROPS
                        .iter()
                        .filter_map(|p| {
                            let v = get(p)?;
                            Some(if *p == "font-size" {
                                format!("font-size: min({v}, 34px);")
                            } else if *p == "line-height" || *p == "color" {
                                // Couleur de l'interface : celle du site serait illisible sur
                                // l'autre thème.
                                String::new()
                            } else {
                                format!("{p}: {v};")
                            })
                        })
                        .collect();
                    // Taille calculée à la largeur de la colonne (D-218) : `clamp()`, `vw`,
                    // variables ; la formule en info-bulle.
                    let sizes = order
                        .iter()
                        .map(|m| {
                            let (raw, here) =
                                match ts::value(d, &t.class, m.as_deref(), "font-size") {
                                    Some(v) => (v, true),
                                    None => (
                                        ts::effective(d, &t.class, m.as_deref(), "font-size")
                                            .map(|x| x.0)
                                            .unwrap_or_default(),
                                        false,
                                    ),
                                };
                            let width = column_width(m.as_deref());
                            let var = |name: &str| {
                                let find = |media: &Option<String>| {
                                    revel_edit::style::root_vars(d, media)
                                        .into_iter()
                                        .find(|v| v.prop == name)
                                        .map(|v| v.value)
                                };
                                find(m).or_else(|| find(&None))
                            };
                            // Nombre écrit tel quel (`20px`, `20`) : montré sans calcul.
                            let plain = shown(&raw, "px").parse::<f64>().is_ok();
                            match revel_edit::cssnum::px(&raw, width, &var) {
                                Some(n) if !plain => {
                                    let n = (n * 10.0).round() / 10.0;
                                    (format!("{n}"), here, raw.split_whitespace().collect())
                                }
                                _ => (shown(&raw, "px"), here, String::new()),
                            }
                        })
                        .collect();
                    let info = inv.iter().find(|i| i.name == t.class);
                    let mut sample = String::new();
                    if let Some(u) = info.and_then(|i| i.uses.first())
                        && let Ok(n) = revel_edit::address::node(d, &u.at)
                    {
                        text_of(n, &mut sample);
                    }
                    Row {
                        class: t.class.clone(),
                        name: t.name.clone(),
                        meta,
                        sample_style,
                        sizes,
                        uses: info.map(|i| i.uses.len()).unwrap_or(0),
                        sample: sample.trim().to_string(),
                    }
                })
                .collect::<Vec<_>>()
        })
    });
    let reorder = move |from: usize, to: usize| {
        let styles = s.doc.with_untracked(|d| {
            d.as_ref()
                .map(|d| crate::sortable::moved(d.settings.text_styles.clone(), from, to))
        });
        if let Some(styles) = styles {
            s.apply.run(Command::SetTextStyles { styles });
        }
    };
    let run = move |cmds: Vec<Command>| {
        if !cmds.is_empty() {
            s.apply.run(Command::Batch { commands: cmds });
        }
    };
    let add = move |_| {
        let n = rows.with_untracked(Vec::len) + 1;
        let initial = ui.now("textstyle-default-name", &[("n", n.to_string())]);
        let initial = s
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
                    let made = s.doc.with_untracked(|d| {
                        d.as_ref().map(|d| {
                            ts::create(
                                d,
                                &name,
                                &vec![(
                                    None,
                                    vec![
                                        ("font-size".into(), "16px".into()),
                                        ("line-height".into(), "1.5".into()),
                                    ],
                                )],
                            )
                        })
                    });
                    if let Some((class, cmds)) = made {
                        run(cmds);
                        open.set(Some(class));
                    }
                },
            )
            .with_check(move |v| {
                s.doc
                    .with_untracked(|d| d.as_ref().is_some_and(|d| ts::name_taken(d, v, None)))
                    .then(|| taken.clone())
            }),
        ));
    };
    let rename = move |class: String, name: String| {
        menu.set(None);
        let taken = ui.now("textstyle-name-taken", &[]);
        let own = class.clone();
        ui.ask.set(Some(
            crate::dialog::Ask::input(
                ui.now("textstyle-rename", &[]),
                ui.now("textstyle-name", &[]),
                name,
                ui.now("action-rename", &[]),
                move |name: String| {
                    if let Some(c) = s
                        .doc
                        .with_untracked(|d| ts::rename(d.as_ref()?, &class, &name))
                    {
                        s.apply.run(c);
                    }
                },
            )
            .with_check(move |v| {
                s.doc
                    .with_untracked(|d| {
                        d.as_ref().is_some_and(|d| ts::name_taken(d, v, Some(&own)))
                    })
                    .then(|| taken.clone())
            }),
        ));
    };
    let duplicate = move |class: String, name: String| {
        menu.set(None);
        let made = s.doc.with_untracked(|d| {
            d.as_ref().map(|d| {
                ts::duplicate(d, &class, &ui.now("textstyle-copy-name", &[("name", name)]))
            })
        });
        if let Some((c, cmds)) = made {
            run(cmds);
            open.set(Some(c));
        }
    };
    let remove = move |class: String, name: String, uses: usize| {
        menu.set(None);
        ui.ask.set(Some(
            crate::dialog::Ask::confirm(
                ui.now("textstyle-delete-title", &[("name", name)]),
                (uses > 0).then(|| ui.now("textstyle-delete-used", &[("count", uses.to_string())])),
                ui.now("action-remove", &[]),
                move || {
                    let cmds = s
                        .doc
                        .with_untracked(|d| d.as_ref().map(|d| ts::delete(d, &class)))
                        .unwrap_or_default();
                    run(cmds);
                },
            )
            .danger(),
        ));
    };
    // Menu d'une ligne fermé par un clic ailleurs ou Échap.
    let on_down =
        window_event_listener(leptos::ev::pointerdown, move |e: web_sys::PointerEvent| {
            use wasm_bindgen::JsCast;
            if menu.get_untracked().is_none() {
                return;
            }
            let inside = e
                .target()
                .and_then(|t| t.dyn_into::<web_sys::Element>().ok())
                .and_then(|el| el.closest(".ts-row-menu").ok().flatten())
                .is_some();
            if !inside {
                menu.set(None);
            }
        });
    let on_key = window_event_listener(leptos::ev::keydown, move |e: web_sys::KeyboardEvent| {
        if e.key() == "Escape" {
            menu.set(None);
        }
    });
    on_cleanup(move || {
        on_down.remove();
        on_key.remove();
    });
    let css = move || {
        let b = base.get().unwrap_or_default();
        s.doc
            .with(|d| d.as_ref().map(|d| preview_css(d, &b)).unwrap_or_default())
    };
    let cols = move || format!("--ts-cols: {}", medias.with(Vec::len));
    view! {
        <section class="section settings-card ts-settings" data-section="text-styles" style=cols>
            <style>{css}</style>
            {move || (!rows.with(Vec::is_empty)).then(|| view! {
                <div class="ts-table" role="table" aria-label=ui.t("textstyles-title") data-sort-list="">
                    <div class="ts-head" role="row">
                        <span></span>
                        <span class="label" role="columnheader">{ui.t("textstyle-name")}</span>
                        <span class="label" role="columnheader">{ui.t("textstyle-preview")}</span>
                        {move || medias.get().into_iter().map(|m| view! {
                            <span class="label ts-num" role="columnheader">{media_label(ui, &m)}</span>
                        }).collect_view()}
                        <span class="label ts-num" role="columnheader">{ui.t("textstyle-layers-col")}</span>
                        <span></span>
                    </div>
                    <For each=move || rows.get() key=|r| (r.class.clone(), r.name.clone(), r.meta.clone(), r.sample_style.clone(), r.sizes.clone(), r.uses, r.sample.clone()) let(r)>
                        {
                            let class = r.class.clone();
                            let for_editor = class.clone();
                            let data_style = class.clone();
                            let (c1, c2, c3, c4, c5) = (class.clone(), class.clone(), class.clone(), class.clone(), class.clone());
                            let (n1, n2, n3) = (r.name.clone(), r.name.clone(), r.name.clone());
                            let uses = r.uses;
                            let is_open = Memo::new(move |_| open.with(|o| o.as_deref() == Some(c1.as_str())));
                            let sample = if r.sample.is_empty() { r.name.clone() } else { r.sample.clone() };
                            view! {
                                <div class="ts-item" class:is-open=is_open data-style=data_style data-sort-row="">
                                    <div class="ts-line" role="row" tabindex="0" aria-expanded=move || is_open.get().to_string()
                                        on:click=move |_| open.update(|o| *o = if o.as_deref() == Some(c2.as_str()) { None } else { Some(c2.clone()) })
                                        on:keydown=move |e: web_sys::KeyboardEvent| if e.key() == "Enter" || e.key() == " " {
                                            e.prevent_default();
                                            open.update(|o| *o = if o.as_deref() == Some(c3.as_str()) { None } else { Some(c3.clone()) });
                                        }>
                                        // Rangés par glisser (D-218) : l'ordre des menus de styles.
                                        <span class="ts-grip" role="cell" on:click=|e| e.stop_propagation()
                                            on:keydown=|e: web_sys::KeyboardEvent| e.stop_propagation()>
                                            {crate::sortable::grip(ui, Callback::new(move |(from, to): (usize, usize)| reorder(from, to)))}
                                        </span>
                                        <span class="ts-name" role="cell">
                                            <span class="ts-name-text">{r.name.clone()}</span>
                                            <span class="ts-meta">{r.meta.clone()}</span>
                                        </span>
                                        <span class="ts-sample" role="cell" style=r.sample_style.clone()>{sample}</span>
                                        {r.sizes.iter().map(|(v, here, formula)| view! {
                                            <span class="ts-num ts-size" class:is-inherited=!here class:is-computed=!formula.is_empty()
                                                title=(!formula.is_empty()).then(|| formula.clone()) role="cell">{v.clone()}</span>
                                        }).collect_view()}
                                        <span class="ts-num ts-uses" role="cell">{uses}</span>
                                        <span class="ts-row-menu" role="cell" on:click=|e| e.stop_propagation()>
                                            <button class="icon-btn icon-btn--small" title=ui.t("textstyle-more") aria-label=ui.t("textstyle-more")
                                                aria-haspopup="menu" aria-expanded=move || menu.with(|m| m.as_deref() == Some(c4.as_str())).to_string()
                                                on:click=move |_| menu.update(|m| *m = if m.as_deref() == Some(c5.as_str()) { None } else { Some(c5.clone()) })>
                                                {icons::more()}
                                            </button>
                                            {
                                                let (k1, k2, k3, k4) = (class.clone(), class.clone(), class.clone(), class.clone());
                                                move || menu.with(|m| m.as_deref() == Some(k1.as_str())).then(|| {
                                                    let (k2, k3, k4) = (k2.clone(), k3.clone(), k4.clone());
                                                    let (n1, n2, n3) = (n1.clone(), n2.clone(), n3.clone());
                                                    view! {
                                                        <div class="menu ts-menu-pop" role="menu">
                                                            <button class="menu-item" role="menuitem" data-action="rename" on:click=move |_| rename(k2.clone(), n1.clone())>
                                                                {icons::edit()}<span class="menu-label">{ui.t("textstyle-rename")}</span>
                                                            </button>
                                                            <button class="menu-item" role="menuitem" data-action="duplicate" on:click=move |_| duplicate(k3.clone(), n2.clone())>
                                                                {icons::copy()}<span class="menu-label">{ui.t("textstyle-duplicate")}</span>
                                                            </button>
                                                            <div class="menu-sep" role="separator"></div>
                                                            <button class="menu-item is-danger" role="menuitem" data-action="delete" on:click=move |_| remove(k4.clone(), n3.clone(), uses)>
                                                                {icons::trash()}<span class="menu-label">{ui.t("textstyle-delete")}</span>
                                                            </button>
                                                        </div>
                                                    }
                                                })
                                            }
                                        </span>
                                    </div>
                                    <Show when=move || is_open.get()>
                                        <Editor s class=for_editor.clone()/>
                                    </Show>
                                </div>
                            }
                        }
                    </For>
                </div>
            })}
            {move || rows.with(Vec::is_empty).then(|| view! { <p class="muted small">{ui.t("textstyle-none-yet")}</p> })}
            <div class="colors-foot">
                <button class="btn btn--small" data-action="add-text-style" on:click=add>{icons::plus()}<span>{ui.t("textstyle-new")}</span></button>
            </div>
        </section>
    }
}

/// Réglages d'un style déplié : taille et interligne par largeur ; police, graisse, espacement,
/// casse, couleur.
#[component]
fn Editor(s: DocSession, class: String) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let class = StoredValue::new(class);
    let medias = Memo::new(move |_| {
        s.doc
            .with(|d| d.as_ref().map(ts::media_order).unwrap_or_default())
    });
    let set = move |media: Option<String>, prop: &'static str, value: Option<String>| {
        let cmds = s
            .doc
            .with_untracked(|d| {
                d.as_ref().map(|d| {
                    ts::set(
                        d,
                        &class.get_value(),
                        media.as_deref(),
                        &[(prop.to_string(), value)],
                    )
                })
            })
            .unwrap_or_default();
        if !cmds.is_empty() {
            s.apply.run(Command::Batch { commands: cmds });
        }
    };
    // Valeur écrite à cette largeur, et valeur en vigueur (héritée) sinon.
    let value = move |media: Option<String>, prop: &'static str| {
        s.doc
            .with(|d| {
                let d = d.as_ref()?;
                let c = class.get_value();
                Some((
                    ts::value(d, &c, media.as_deref(), prop),
                    ts::effective(d, &c, media.as_deref(), prop).map(|x| x.0),
                ))
            })
            .unwrap_or_default()
    };
    // Champ de nombre d'une largeur : valeur écrite, sinon la valeur héritée en indication.
    let field = move |media: Option<String>, prop: &'static str, unit: &'static str| {
        let (m1, m2, m3) = (media.clone(), media.clone(), media.clone());
        let label = format!(
            "{} · {}",
            ui.now(&format!("textstyle-{prop}"), &[]),
            media_label(ui, &media)
        );
        view! {
            <span class="nbox ts-field">
                <input class="nbox-input" aria-label=label data-prop=prop
                    prop:value=move || value(m1.clone(), prop).0.map(|v| shown(&v, unit)).unwrap_or_default()
                    placeholder=move || value(m2.clone(), prop).1.map(|v| shown(&v, unit)).unwrap_or_default()
                    on:change=move |e| set(m3.clone(), prop, with_unit(&event_target_value(&e), unit))/>
                {(!unit.is_empty()).then(|| view! { <span class="nbox-unit">{unit}</span> })}
            </span>
        }
    };
    let fonts = Memo::new(move |_| {
        s.doc.with(|d| {
            d.as_ref()
                .map(|d| crate::styles::font_items(ui, d))
                .unwrap_or_default()
        })
    });
    let family = Memo::new(move |_| {
        value(None, "font-family")
            .1
            .map(|f| revel_style::values::first_family(&f))
            .unwrap_or_default()
    });
    let weights = Memo::new(move |_| {
        let fam = family.get();
        s.doc.with(|d| {
            d.as_ref()
                .map(|d| crate::styles::weight_items(ui, d, &fam))
                .unwrap_or_default()
        })
    });
    let colors = Memo::new(move |_| {
        s.doc.with(|d| {
            d.as_ref()
                .map(crate::sitecolors::colors)
                .unwrap_or_default()
        })
    });
    // Liste déroulante d'une propriété (toutes largeurs) : première ligne « — » (non réglée).
    let select = move |prop: &'static str, items: Signal<Vec<(String, String)>>| {
        let cur = move || value(None, prop).0.unwrap_or_default();
        view! {
            <span class="select ts-field">
                <select class="input" data-prop=prop aria-label=ui.t(match prop {
                    "font-family" => "textstyle-font-family",
                    "font-weight" => "textstyle-font-weight",
                    "text-transform" => "textstyle-text-transform",
                    _ => "textstyle-color",
                })
                    on:change=move |e| { let v = event_target_value(&e); set(None, prop, (!v.is_empty()).then_some(v)) }>
                    <option value="" selected=move || cur().is_empty()>"—"</option>
                    {move || {
                        let c = cur();
                        let mut list = items.get();
                        if !c.is_empty() && !list.iter().any(|(v, _)| *v == c) {
                            // Valeur écrite absente de la liste : nommée comme les autres (police par
                            // sa première famille), à la place de la ligne de même nom.
                            let label = if prop == "font-family" {
                                s.doc.with(|d| {
                                    d.as_ref()
                                        .and_then(|d| d.stylesheet.as_ref())
                                        .map(|sh| crate::styles::font_label(sh, &c))
                                })
                                .unwrap_or_else(|| c.clone())
                            } else {
                                c.clone()
                            };
                            list.retain(|(_, l)| *l != label);
                            list.insert(0, (c.clone(), label));
                        }
                        list.into_iter().map(|(v, l)| {
                            let on = v == c;
                            view! { <option value=v selected=on>{l}</option> }
                        }).collect_view()
                    }}
                </select>
            </span>
        }
    };
    let font_list =
        Signal::derive(move || fonts.get().into_iter().map(|(v, l, _)| (v, l)).collect());
    let weight_list =
        Signal::derive(move || weights.get().into_iter().map(|(v, l, _)| (v, l)).collect());
    let case_list = Signal::derive(move || {
        [
            ("none", "case-none"),
            ("uppercase", "case-upper"),
            ("lowercase", "case-lower"),
            ("capitalize", "case-capitalize"),
        ]
        .iter()
        .map(|(v, k)| (v.to_string(), ui.tx(k, &[])))
        .collect()
    });
    let color_list = Signal::derive(move || {
        colors
            .get()
            .into_iter()
            .map(|(var, _, _)| {
                (
                    format!("var({var})"),
                    var.trim_start_matches("--").replace(['-', '_'], " "),
                )
            })
            .collect()
    });
    let swatch = move || {
        value(None, "color")
            .1
            .unwrap_or_else(|| "transparent".into())
    };
    view! {
        <div class="ts-editor">
            <div class="ts-grid ts-grid--media">
                <span></span>
                {move || medias.get().into_iter().map(|m| view! { <span class="label">{media_label(ui, &m)}</span> }).collect_view()}
                <span class="label">{ui.t("textstyle-font-size")}</span>
                {move || medias.get().into_iter().map(|m| field(m, "font-size", "px")).collect_view()}
                <span class="label">{ui.t("textstyle-line-height")}</span>
                {move || medias.get().into_iter().map(|m| field(m, "line-height", "")).collect_view()}
            </div>
            <div class="ts-grid ts-grid--pairs">
                <span class="label">{ui.t("textstyle-font-family")}</span>
                {select("font-family", font_list)}
                <span class="label">{ui.t("textstyle-font-weight")}</span>
                {select("font-weight", weight_list)}
                <span class="label">{ui.t("textstyle-letter-spacing")}</span>
                {field(None, "letter-spacing", "em")}
                <span class="label">{ui.t("textstyle-text-transform")}</span>
                {select("text-transform", case_list)}
                <span class="label">{ui.t("textstyle-color")}</span>
                <span class="ts-color">
                    <span class="ts-swatch" style=move || format!("--swatch: {}", swatch())></span>
                    {select("color", color_list)}
                </span>
            </div>
        </div>
    }
}
