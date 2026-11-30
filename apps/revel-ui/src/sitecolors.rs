//! Couleurs du site et mode sombre (D-115) : Paramètres › Général › Couleurs.
//!
//! Les couleurs du site sont des variables CSS déclarées dans `:root` (`--texte: #0a0a0a`), que
//! les styles utilisent (`color: var(--texte)`). Chacune peut avoir une valeur pour le mode sombre,
//! écrite dans `@media (prefers-color-scheme: dark) { :root { … } }` : le site suit alors le
//! thème de l'appareil du visiteur. Ajouter, régler en clair et en sombre, retirer.

use crate::site::DocSession;
use crate::{Ui, icons};
use leptos::prelude::*;
use revel_edit::Command;
use revel_edit::style::{remove_root_var, root_vars};
use revel_model::Site;
use revel_style::values::color::Rgba;

/// Requête média du mode sombre.
pub const DARK: &str = "(prefers-color-scheme: dark)";

/// Couleurs du site : (variable, valeur claire, valeur sombre). Toutes les règles `:root` sont
/// lues (D-179).
pub(crate) fn colors(d: &Site) -> Vec<(String, String, Option<String>)> {
    let dark = root_vars(d, &Some(DARK.into()));
    root_vars(d, &None)
        .into_iter()
        .filter(|x| Rgba::parse(&x.value).is_some())
        .map(|x| {
            let dv = dark
                .iter()
                .find(|y| y.prop == x.prop)
                .map(|y| y.value.clone());
            (x.prop, x.value, dv)
        })
        .collect()
}

/// Nombre d'utilisations d'une couleur du site : styles, attributs des pages, gabarits et
/// composants (`style="color: var(--x)"`), propriétés « Couleur » des composants (valeur par
/// défaut, valeur d'une utilisation). Une couleur lue par un attribut relié à un champ
/// (`var(--{{ champ }})`) n'est pas comptée : son nom vient du contenu (D-185).
fn uses(d: &Site, var: &str) -> usize {
    let needle = format!("var({var}");
    let rules = d
        .style_rules()
        .flat_map(|r| r.decls.iter())
        .filter(|x| x.value.contains(&needle))
        .count();
    let name = var.trim_start_matches("--");
    let defaults = d
        .components
        .iter()
        .flat_map(|c| c.props.iter())
        .filter(|p| {
            p.kind == revel_model::PropKind::Color
                && p.default.as_ref().and_then(|v| v.as_str()) == Some(name)
        })
        .count();
    // Arbres des pages, gabarits et composants, lus comme texte : `var(--x` dans un attribut,
    // `"x"` comme valeur d'une utilisation.
    let trees = serde_json::to_string(&(&d.pages, &d.layouts, &d.components)).unwrap_or_default();
    let arg = serde_json::to_string(&format!("\"{name}\"")).unwrap_or_default();
    rules + defaults + trees.matches(&needle).count() + trees.matches(&arg).count()
}

/// Commande qui renomme une variable du site partout (`None` : nom vide ou inchangé).
pub fn rename_command(from: &str, to: &str) -> Option<Command> {
    let to = revel_model::slugify(to);
    (!to.is_empty() && to != from).then(|| Command::RenameVariable {
        from: from.to_string(),
        to,
    })
}

/// Nom lisible d'une variable (`--texte-doux` → « texte doux »).
pub(crate) fn label(var: &str) -> String {
    var.trim_start_matches("--").replace(['-', '_'], " ")
}

pub(crate) fn hex(v: &str) -> String {
    Rgba::parse(v)
        .map(|c| c.hex6())
        .unwrap_or_else(|| "#000000".into())
}

#[component]
pub fn SiteColors(s: DocSession) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let list = Memo::new(move |_| s.doc.with(|d| d.as_ref().map(colors).unwrap_or_default()));
    let themes = Memo::new(move |_| {
        s.doc
            .with(|d| d.as_ref().map(revel_edit::themes::list).unwrap_or_default())
    });
    // Valeur d'une couleur dans un thème (`None` : retirée, le thème reprend celle dont il part).
    let set = move |var: String, theme: String, value: Option<String>| {
        let cmds = s
            .doc
            .with_untracked(|d| {
                d.as_ref()
                    .map(|d| revel_edit::themes::set_color(d, &theme, &var, value.clone()))
            })
            .unwrap_or_default();
        if !cmds.is_empty() {
            s.apply.run(Command::Batch { commands: cmds });
        }
    };
    let add = move |_| {
        let n = list.with_untracked(Vec::len) + 1;
        ui.ask.set(Some(crate::dialog::Ask::input(
            ui.now("color-site-add", &[]),
            ui.now("color-site-name", &[]),
            ui.now("color-site-default", &[("n", n.to_string())]),
            ui.now("color-site-create", &[]),
            move |name: String| {
                let base = revel_model::slugify(&name);
                let base = if base.is_empty() {
                    "couleur".to_string()
                } else {
                    base
                };
                let taken: Vec<String> = s.doc.with_untracked(|d| {
                    d.as_ref()
                        .map(|d| {
                            d.style_rules()
                                .flat_map(|r| r.decls.iter().map(|x| x.prop.clone()))
                                .filter(|p| p.starts_with("--"))
                                .collect()
                        })
                        .unwrap_or_default()
                });
                let var = (1..)
                    .map(|i| {
                        if i == 1 {
                            format!("--{base}")
                        } else {
                            format!("--{base}-{i}")
                        }
                    })
                    .find(|v| !taken.contains(v))
                    .unwrap_or_else(|| format!("--{base}"));
                set(var, "light".into(), Some("#808080".into()));
            },
        )));
    };
    let remove = move |var: String| {
        let n = s
            .doc
            .with_untracked(|d| d.as_ref().map(|d| uses(d, &var)).unwrap_or(0));
        let v2 = var.clone();
        ui.ask.set(Some(
            crate::dialog::Ask::confirm(
                ui.now("colors-remove-title", &[("name", label(&var))]),
                (n > 0).then(|| ui.now("colors-remove-used", &[("count", n.to_string())])),
                ui.now("action-remove", &[]),
                move || {
                    let cmds: Vec<Command> = s.doc.with_untracked(|d| {
                        let Some(d) = d.as_ref() else {
                            return Vec::new();
                        };
                        // Toutes les règles qui la portent : clair, sombre, thèmes ajoutés.
                        let mut out: Vec<Command> = [None, Some(DARK.to_string())]
                            .into_iter()
                            .flat_map(|m| remove_root_var(d, &m, &v2))
                            .collect();
                        for t in revel_edit::themes::list(d).iter().filter(|t| !t.base) {
                            if revel_edit::themes::written(d, &t.id, &v2).is_some() {
                                out.extend(revel_edit::themes::set_color(d, &t.id, &v2, None));
                            }
                        }
                        out
                    });
                    if !cmds.is_empty() {
                        s.apply.run(Command::Batch { commands: cmds });
                    }
                },
            )
            .danger(),
        ));
    };
    // Case d'une couleur dans un thème : pastille (choix natif, opacité gardée), valeur.
    let cell = move |var: String, theme: String, value: String, placeholder: String| {
        let shown = if value.is_empty() {
            placeholder.clone()
        } else {
            value.clone()
        };
        let (v1, t1, v2, t2) = (var.clone(), theme.clone(), var.clone(), theme.clone());
        let named = format!("{} · {theme}", label(&var));
        let shown2 = shown.clone();
        view! {
            <span class="color-cell" data-theme=theme.clone()>
                <label class="color-cell__swatch" style=format!("--swatch:{}", if shown.is_empty() { "transparent".to_string() } else { shown.clone() })
                    title=ui.t("colors-pick")>
                    <input type="color" class="color-swatch-input" prop:value=hex(&shown)
                        aria-label=named.clone()
                        on:change=move |e| {
                            let picked = Rgba::parse(&event_target_value(&e));
                            let out = match (picked, Rgba::parse(&shown2)) {
                                (Some(mut p), Some(old)) if old.a < 1.0 => { p.a = old.a; p.to_css() }
                                _ => event_target_value(&e),
                            };
                            set(v1.clone(), t1.clone(), Some(out))
                        }/>
                </label>
                <input class="input input--mono color-value" class:is-inherited=value.is_empty() aria-label=named prop:value=value spellcheck="false"
                    placeholder=placeholder
                    on:change=move |e| {
                        let v = event_target_value(&e).trim().to_string();
                        let ok = v.is_empty() || Rgba::parse(&v).is_some();
                        if ok { set(v2.clone(), t2.clone(), (!v.is_empty()).then_some(v)) }
                    }/>
            </span>
        }
    };
    let cols = move || format!("--theme-cols: {}", themes.with(Vec::len));
    view! {
        <section class="section settings-card site-colors" data-section="colors" style=cols>
            <crate::themes::ThemesPart s/>
            <div class="colors-sub">
                <h3 class="themes-title">{ui.t("colors-title")}</h3>
                <div class="colors-head">
                    <span></span>
                    <span class="label">{ui.t("colors-name")}</span>
                    {move || themes.get().iter().map(|t| view! { <span class="label">{crate::themes::theme_name(ui, t)}</span> }).collect_view()}
                    <span class="label colors-uses" title=ui.t("colors-uses-help")>{ui.t("colors-uses")}</span>
                    <span></span>
                </div>
                {move || {
                    let ts = themes.get();
                    list.get().into_iter().map(|(var, _, _)| {
                        let rm = var.clone();
                        let values: Vec<(String, String, String)> = s.doc.with_untracked(|d| {
                            let Some(d) = d.as_ref() else { return Vec::new() };
                            ts.iter().map(|t| {
                                let w = revel_edit::themes::written(d, &t.id, &var).unwrap_or_default();
                                let shown = revel_edit::themes::shown(d, &t.id, &var).unwrap_or_default();
                                (t.id.clone(), w, shown)
                            }).collect()
                        });
                        let n = s.doc.with_untracked(|d| d.as_ref().map(|d| uses(d, &var)).unwrap_or(0));
                        let bands: Vec<String> = values.iter().map(|(_, w, sh)| if w.is_empty() { sh.clone() } else { w.clone() }).collect();
                        view! {
                            <div class="colors-row" data-var=var.clone()>
                                <span class="colors-strip" aria-hidden="true">
                                    {bands.into_iter().map(|c| view! { <span style=format!("--swatch:{c}")></span> }).collect_view()}
                                </span>
                                <input class="input input--mono colors-label" prop:value=var.trim_start_matches("--").to_string()
                                    spellcheck="false" title=ui.t("colors-rename") aria-label=label(&var)
                                    on:change={let from = var.trim_start_matches("--").to_string(); move |e| {
                                        if let Some(c) = rename_command(&from, &event_target_value(&e)) { s.apply.run(c) }
                                    }}/>
                                {values.into_iter().map(|(t, w, sh)| {
                                    // Valeur reprise d'ailleurs : montrée en indication.
                                    let ph = if w.is_empty() { sh } else { String::new() };
                                    cell(var.clone(), t, w, ph)
                                }).collect_view()}
                                <span class="colors-uses muted">{n}</span>
                                <button class="icon-btn icon-btn--small" title=ui.t("action-remove") aria-label=ui.t("action-remove")
                                    on:click=move |_| remove(rm.clone())>{icons::trash()}</button>
                            </div>
                        }
                    }).collect_view()
                }}
                {move || list.with(Vec::is_empty).then(|| view! { <p class="muted small">{ui.t("colors-none")}</p> })}
                <div class="colors-foot">
                    <button class="btn btn--small" data-action="add-color" on:click=add>{icons::plus()}<span>{ui.t("color-site-add")}</span></button>
                </div>
            </div>
        </section>
    }
}
